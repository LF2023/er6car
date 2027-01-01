# OpenHC 协议与 ER6 v26 HelloCar 对齐设计（2026-12-31）

静态对照 [GGBondLab/OpenHC](https://github.com/GGBondLab/OpenHC/tree/eb719c87f0409334a74463dae04b3dd0f9514835) 提交 `eb719c87f0409334a74463dae04b3dd0f9514835`（v0.3.1 预发布后的 main，2026-12-28，GPL-3.0）与 [ER6 v26 HiCar 接收端](v26/src/receiver/src/hicar/)（上游 [Aki894/HelloCar](https://github.com/Aki894/HelloCar)，MIT；v26 为车主确认投屏正常的现役基线，包 `er6-hellocar-m3-v26.tar.gz`）。

范围为无线 HiCar 协议与接收端行为对照、最小改动建议和验证方法。**本文未修改 v26 源码，未编译，未连接手机或车机，未触碰 `/data/hellocar`。**

**许可边界**：OpenHC 为 GPL-3.0，v26 上游为 MIT。不得把 OpenHC 源码、测试向量（`hisight-vectors.json`、`session-vectors.json`）或身份密钥资产复制进 v26。下文只记录协议事实与行为差异；后续改动应在 v26 内独立实现，经车主审核后再决定是否动源码、打包或上车。

标记：`[v26已验]` 本车 v26 实机正常或回归测试通过；`[v26代码]` v26 源码事实；`[OHC]` OpenHC 文档/源码事实；`[待验]` 需台架或真机确认。

## 1. 总体结论

核心无线链路已高度同构：BLE 广播载荷、Nearby `0x7F` 帧/TLV/CRC16-ARC、通道管理 TLV 1～6、资源层命令 1/2/3/4/7、WiFi 组网层 33、连接串框架、认证 JSON 信封、DMSDP 业务 20 与控制帧、加密切换、服务发现 101/102/103/104、扬声器/麦克风数据会话、HiSight RTSP/视频/UIBC、音频 RTP 与 `0xAB` 帧封装均能一一对应。

主要差异分三类：

1. **协议精确度或健壮性缺口（低风险，建议先做）**：连接串热点信道号在 v26 硬编码 `2`（OpenHC 按频率换算为 `149` 等并校验相等）；`(4,1)` 能力检查只认信道位图 bit 16（信道 149）；重配时手机连发两遍 `oper_type=1` 设备握手会被 v26 拒绝并清空认证状态（OpenHC #9/#21/#36 已修）；DMSDP/HiSight 文本解析比 OpenHC 严格，遇到旧鸿蒙/荣耀的非标准格式或非文本控制载荷会断会话；控制帧长度上限 1497 字节；DMSDP 出站 `CSeq` 未在 OPTIONS/保活/SETUP 间共用；不回应消息层探活 `(2,1)`；不发送 `connectId` TLV 15；音频未剥 12 字节载荷头。
2. **必须 A/B 真机验证才能对齐的项**：服务/设备属性 `2102` 与 101 显示属性；OPTIONS 的 `UdpKA`/`KaRetry`/`LowDelay`；HiSight `1.1`、`source_device_type 7` 完整键码、`Date` 头、PLAY `client_port=-1`、TEARDOWN 空目标；多音频总线（还涉及消费端混音与声道路由）；麦克风 TCP 流程（OpenHC 自述未真机验证）；Nearby 帧加密（v26 无密钥材料来源）。
3. **v26 已领先或本车特有，必须保留**：`oper_type=4` 后认证通知（OpenHC 主线只认 1/3）；103/107 服务状态回控、106 序号确认与 `display_status` 镜像（OpenHC 主线未实现 106/107）；ER6 厂家 P2P-GO 5 GHz 热点读取与校验；用户态 RFCOMM/SDP FE35/FE36（通道 23/24）；BLE 广播暂停/恢复与回连；v26 已在真机走通的 UDP/AAC 音频与麦克风上行流程；消费端按键透传、原厂音频共存、私有 IPC 与日志脱敏。

## 2. 分层流程对照

| 阶段 | v26（位置） | OpenHC（位置） | 状态与差异 |
|---|---|---|---|
| BLE 广播 | [radio.rs](v26/src/receiver/src/hicar/radio.rs#L39) `beacon()`：`01 01 01 03 <m0..2> 04 <m3> 10 <seq>`，经 BlueZ/raw HCI 广播 FDEE ServiceData `[v26已验]` | [BleAdvertisement](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/README.md) 同 11 字节载荷；另实现 GATT 应答器 `[OHC]` | 载荷逐字节同构；v26 无 GATT 服务（2A00~2A03/046C） |
| 经典蓝牙控制 | [radio.rs](v26/src/receiver/src/hicar/radio.rs#L851-L860) 注册 FE35（23）/FE36（24）SDP 与用户态 RFCOMM `[v26已验]` | [NearbyLink](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/NearbyLink.kt) RFCOMM FE35；认证子通道按请求 UUID（缺省 FE36）动态开 `[OHC]` | UUID/业务一致；v26 通道号静态 23/24，OpenHC 动态 1～30 |
| Nearby 握手 | [session.rs](v26/src/receiver/src/hicar/session.rs#L106-L145) `Negotiator`：TLV1/2 版本、3/4 摘要、5/6 加密 `[v26代码]` | [NearbySession](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/NearbySession.kt#L96-L115) `start()`/`handleChannelManagement` `[OHC]` | 明文握手字段一致；v26 不发明文 connectId TLV15，WiFi 通道不当发起方；TLV6 固定回 0（不加密） |
| 认证子通道 | [session.rs](v26/src/receiver/src/hicar/session.rs#L122-L135) 消息层 `(2,3)`→`(2,4)` 回通道 24+FE36；RFCOMM 上裸 JSON 流 `[v26已验]` | [NearbySession](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/NearbySession.kt#L390-L407) 同命令；[HiCarAuthSession](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/auth/src/main/kotlin/io/github/gcbond/openhc/core/auth/HiCarAuthSession.kt#L98-L123) `[OHC]` | 命令与应答结构一致；v26 拒绝通道字段 0（OpenHC 按 2 处理）；v26 拒绝重发 `oper_type=1` |
| WiFi 数据协商 | [session.rs](v26/src/receiver/src/hicar/session.rs#L64-L93) `(4,1)`→`(4,2)`，`(4,7)`→队列 `(33,1)` `[v26已验]` | [DataChannel.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/DataChannel.kt#L109-L180) `[OHC]` | 帧字段一致；v26 只查 bit16(149)，未按实际热点频率查信道位图 |
| WiFi 组网 | [session.rs](v26/src/receiver/src/hicar/session.rs#L86-L93) 33 tag1→2 busy、tag2/4→3 连接串、tag5→6 `[v26已验]` | [WifiConnectionInfo.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/WifiConnectionInfo.kt#L116-L152) `[OHC]` | 连接串热点信道号 v26 写死 `2`；OpenHC 要求等于频率换算信道 |
| WiFi 控制 TCP | [backend.rs](v26/src/receiver/src/hicar/backend.rs#L681-L691) 监听 `base+0`(Nearby)/`base+1`(Data)/`base+2`(Control)，Kind::Nearby 以应答方打开 `[v26已验]` | [core/session/README](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/session/README.md) WiFi 通道先发 connectId 再当一次发起方 `[OHC]` | 端口拓扑一致（v26 固定 4005/4006/4007）；v26 不发 connectId/发起方请求，真机可用 |
| DMSDP 业务 20 | [backend.rs](v26/src/receiver/src/hicar/backend.rs#L741) `Format::Module` 16 字节全 0 → 回 `[0][controlPort BE16][0×13]` `[v26已验]` | [Framing.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/Framing.kt) `SessionFrames` 只校 `payload[0]==0` `[OHC]` | 应答字节一致；v26 重复协商上限 3 次 |
| DMSDP 控制 | [dmsdp.rs](v26/src/receiver/src/hicar/dmsdp.rs#L177-L282)：明文 OPTIONS→手机密码切换→明文 200→AES-128-CTR 控制连接 `[v26已验]` | [DmsdpSession.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/DmsdpSession.kt#L506-L550) 同流程 `[OHC]` | 切换流程与 `Platform:0` 应答一致；控制帧上限、保活/OPTIONS 头、容错策略不同 |
| 设备/服务消息 | [dmsdp.rs](v26/src/receiver/src/hicar/dmsdp.rs#L216-L262) 单条 `$` 记录，101/103/104/107，106 确认 `[v26已验]` | [DeviceMessageHandler.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/DeviceMessageHandler.kt#L51-L180) 支持同载荷多条 `$`，101～105 `[OHC]` | 101/102/103/104 语义一致；v26 多 106/107 与菜单回控，OpenHC 多 105 与同载荷多记录 |
| HiSight 投屏 | [hisight.rs](v26/src/receiver/src/hicar/hisight.rs#L63-L160) + [media.rs](v26/src/receiver/src/hicar/media.rs#L97-L122)：RTSP 1.0、960×1280、单指 UIBC `[v26已验]` | [HiSightReceiver.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/hisight/src/main/kotlin/io/github/gcbond/openhc/core/hisight/HiSightReceiver.kt#L257-L330) / [Capabilities.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/hisight/src/main/kotlin/io/github/gcbond/openhc/core/hisight/control/Capabilities.kt#L51-L85) `[OHC]` | 帧封装一致；能力 1.1 vs 1.0、按键源设备类型 7、触摸正文格式、视频缺包重同步、非标准 RTSP 容错有差异 |
| 音频/麦克风 | [dmsdp.rs](v26/src/receiver/src/hicar/dmsdp.rs#L50-L175) + [live.rs](v26/src/receiver/src/hicar/live.rs#L400-L433) + [uplink.rs](v26/src/receiver/src/hicar/uplink.rs) UDP/AAC `[v26已验]` | [SpeakerSession.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/SpeakerSession.kt#L676-L705) / [AudioDepacketizer.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/audio/AudioDepacketizer.kt#L10-L22) `[OHC]` | `0xAB+IV16+AES-CTR(RTP)` 与 AAC/SSRC 一致；v26 仅 UDP/AAC/无 12 字节剥头；麦克风 OpenHC 流程自述未真机验证 |

## 3. 各层字段与帧格式对照

### 3.1 封装格式

| 通道 | v26（[wire.rs](v26/src/receiver/src/hicar/wire.rs#L52-L135)） | OpenHC | 兼容判断 |
|---|---|---|---|
| Nearby/控制通道 | `0x7F` `EA(kind)` `EA(flags)` `EA(options_len)` `options` `EA(payload_len)` `payload` `CRC16-ARC LE`；`flags&1!=0` 直接忽略 `[v26代码]` | `0x7F` `EA(outerType)` `TLV(flag, flagValue)` `EA(payload_len)` `payload` `CRC16-ARC LE`；明文 `80 80`，加密 `81 8A 81 88 <8B seed>`（AES-128-CFB，密钥由种子派生）`[OHC]` | 明文线格式逐字节一致；v26 不实现加密帧 |
| Module / 业务 20 | `0x7F` `EA(kind)` `EA(len)` `payload` `CRC16 LE`，无 flags/options `[v26代码]` | `0x7F` `EA(module)` `EA(len)` `payload` `CRC16 LE`，module=1 `[OHC]` | 一致；v26 上限 64 KiB，OpenHC 自限 10 KiB |
| DMSDP 控制 | `0x00\|0xAB` `BE16 len` `payload`；`len` 仅允许 `1..=1497`（编码/解码）；加密载荷 `IV16 \| AES-128-CTR(明文)` 且总载荷要求 `17..=1499` `[v26代码]` | `0x00\|0xAB` `BE16 len` `payload`；`len` `1..=65535`；每帧独立 IV，切换后禁明文 `[OHC]` | 线格式一致；v26 长度上限过紧，且协商后仍接受明文帧/协商前接受 `$` 记录（OpenHC 拒绝） |
| HiSight 控制 | `BE32 len` `payload`，`len` `1..=65000`；加密由会话状态决定（`IV16 \| cipher`）`[v26代码]` | `BE32 len` `payload`（明文或 `IV16 \| AES-CTR`），`1..=65000` `[OHC]` | 一致；文本解析严格度不同（见 3.9） |
| HiSight 视频 | TCP 上 `BE32 len` `RTP`；RTP v2、PT 96～98（实际只解 96）、禁 padding；PES 起始码 `00 00 01`、`pes[6]==0x84`、ES 为 `IV16 \| cipher`，PES 上限 2 MiB `[v26代码]` | 同 `BE32 \| RTP`；PT 必须 96；扩展长度单位为字节；PES 要求 PTS 位并支持 `0x8e` 扩展头；序号在 64999 回绕；缺包后从下一 PES 头重同步；上限 10 MiB `[OHC]` | PT96 常规路径一致；容错与回绕处理有差异 |
| UIBC 回控 | `00 00 \| BE16(总长) \| IV16 \| AES-CTR(FF×6 \| body)` `[v26代码]` | `00 \| cat(0/2) \| BE16(总长) \| IV16 \| AES-CTR(FF×6 \| body)` `[OHC]` | 封装一致；v26 仅通用类别 0 |
| 音频/麦克风 | UDP 包 `0xAB \| BE16(16+RTP) \| IV16 \| AES-CTR(RTP)`；RTP v2 PT96 + ADTS（偏移 0）；v26 麦克风上行同封装发往手机 UDP 端口 `[v26已验]` | 数据连接可 UDP 或 TCP；TCP 尝试 4 种帧头；RTP 解出后可剥 12 字节载荷头（`00 01 \| 8B \| BE16 len`），区分 AAC/ADTS 与 PCM；控制通道兜底放 `#`+流号+`FE DC BA`+服务的 18 字节分片 PCM `[OHC]` | `0xAB` 封装、麦克风 SSRC 1100 一致；v26 仅 UDP/AAC/无剥头/无控制通道音频 |

### 3.2 Nearby 通道管理与资源/消息命令

| 项目 | v26 | OpenHC | 差异 |
|---|---|---|---|
| TLV 1/2 版本 | 1→回 2 `[2]`；2 要求单字节 ≥2 置 seen=1 `[v26代码]` | 同；车机固定回 2 `[OHC]` | 一致 |
| TLV 3/4 摘要/deviceId | 3 要求 1..256 字节→回 4 本机 64 位大写 deviceId；4 置 seen=2 | 同；文本去尾部 NUL `[OHC]` | 一致 |
| TLV 5/6 加密 | 5 值 ≤2 字节→回 6 `[0]`；6 非 `[0]` 报错 `[v26代码]` | 双向切换加密；发起方请求 `1` `[OHC]` | 手机接受 v26 明文协商；加密未实现 |
| TLV 7/8 蓝牙地址 | 不发送、忽略 `[v26代码]` | 蓝牙/WiFi 不发送；仅 USB 路径报地址 `[OHC]` | 无线场景相同 |
| TLV 15 connectId | 不发送、忽略 `[v26代码]` | 连接建立首帧发明文 6 位十进制 `[OHC]` | v26 缺首帧；真机仍可用 `[v26已验]` |
| `(2,1)` 探活 | 不处理 `[v26代码]` | 回 `(2,2)` 空值 `[OHC]` | v26 建议补 |
| `(2,3)`/`(4,3)` 建 socket | 校验通道 2/3、业务 19/20、协议 0/1；回状态 0、端口、请求回显、UUID FE36（仅蓝牙）`[v26代码]` | 同；蓝牙请求通道 0 按 2 处理；OpenHC 要求带 TCP 位才开 TCP `[OHC]` | 结构一致；v26 不兼容通道字段 0 |
| `(4,1)` 数据通道请求 | 通道必须 3；能力串 TLV3 内 `EA(tag) EA(value)`；接受条件 `tag2==1 && tag4==1 && tag5&16!=0`；回 `(4,2)` `[3][1][TLV3: 角色1 + EA(freq)]` `[v26代码]` | `WifiCapability`：1 组主、2 组成员、3 2.4G、4 5G、5 5G 信道位图（位序 36,40,44,48,149,153,157,161,165）、6 双频、7 当前频率；接受另需 `canUse(freq)`（目标信道在位图）`[OHC]` | v26 硬编码查信道 149，若热点改其他 5G 信道会误判 |
| `(4,7)` 协商结果 | 要求已协商、通道 3、结果 1、TLV3 `[角色 2, EA(freq==offer.freq)]`，随后排队 `(33,1)` 要 MAC `[v26代码]` | 同字段校验；之后调 `requestWifiPeerAddress()` `[OHC]` | 一致 |
| `(33,1/2/4)` MAC | 1→回 2 `"busy"`；2/4 校验 MAC→回 3 连接串 `[v26代码]` | 1 由车机发；2 手机回 MAC 或 busy→3 连接串；4 仅车机当组成员用 `[OHC]` | 主流 1→2→3 路径一致；v26 把 4 也当 MAC |
| `(33,5/6)` 断开 | 5→回 6 空 `[v26代码]` | 5→回 6 并通知上层 `[OHC]` | 一致 |

### 3.3 WiFi 热点与连接串

OpenHC 热点连接串格式（[WifiConnectionInfo.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/WifiConnectionInfo.kt#L31-L152)）：
`<手机IP>##<SSID>\n<BSSID>\n<密码>\n<频率MHz>\n1##version:3##<端口>##<信道号>##hicarApIp:<车机IP>`。信道号必须等于由频率换算出的信道（5 GHz `(freq-5000)/5`，如 5745→149；2.4 GHz `(freq-2407)/5`，2484→14），解析时严格校验相等。

| 字段 | v26（[session.rs](v26/src/receiver/src/hicar/session.rs#L37-L53)、[radio.rs](v26/src/receiver/src/hicar/radio.rs#L752-L820)） | OpenHC | 对齐建议 |
|---|---|---|---|
| 信道号 | `Offer::credentials()` 硬编码 `##2##`，与频率无关 `[v26代码]` | 由频率换算，5745→`149`、5180→`36`，解析不等即拒 `[OHC]` | 必改：按频率换算；实机未因 `2` 失败，说明手机可能忽略该段 `[待验]` |
| 频率 | `resolve_hotspot_freq` 允许 4900..=5900；`Offer::parse` 同范围 `[v26代码]` | `channelOf()` 要求合法信道中心（5G 5160..5885 且 %5=0）`[OHC]` | 收紧为可换算信道的频率 |
| BSSID | `radio.rs::mac()` 转大写后输出 `[v26代码]` | 文档要求小写冒号分隔，解析大小写均可并转小写 `[OHC]` | 输出小写 |
| SSID/密码 | SSID 1..32、密码 8..63；仅禁 `0`、`\n`、`\r`、`#`；不处理引号/反斜杠 `[v26代码]` | SSID 去首尾引号、`\` 转义 `\\`、禁控制字符和 `##`；密码 8..63 可打印 ASCII 或 64 位十六进制 `[OHC]` | 对齐校验与转义 |
| 热点来源 | ER6 厂家 P2P-GO（nettoold/wpa_supplicant，WPA2-PSK），只读 `iw`/`iwconfig`/`wpa_ctrl` 等实际频率；默认 149/5745；`HELLOCAR_AP_PASSWORD` `[v26已验]` | Android `StartWifiNetwork`（热点或直连组），认证成功后开热点 `[OHC]` | 保留 v26 本车实现，不换成 Android 热点逻辑 |

### 3.4 认证（HiChain 外层 JSON）

| 项目 | v26（[json.rs](v26/src/receiver/src/hicar/json.rs#L105-L135)、[session.rs](v26/src/receiver/src/hicar/session.rs#L221-L250)） | OpenHC（[HiCarAuthSession.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/auth/src/main/kotlin/io/github/gcbond/openhc/core/auth/HiCarAuthSession.kt#L98-L123)） | 判断 |
|---|---|---|---|
| `oper_type` | 允许 `1\|3\|4`；非 1 必须先见过 op1；4 为 HarmonyOS 14.2 后认证通知（无 data/JSON 对象均可）`[v26已验]` | 只允许 `1\|3`；其他抛协议错误（不认 4）`[OHC]` | **保留 v26 op4 支持**，不要照搬 OpenHC |
| 外层元数据 | `version` 可省略（Harmony 4.2 发 `14.2.0.400`）或 1..32 字母数字 `._-`；`discover_type` 若存在 ≤255；`usb_connection` 若存在必须为 false | `version` 可选字符串；请求只看 `oper_type` 整数与 `data` 字符串；应答 `version` 由调用方配置，`discover_type:1` | v26 对 Harmony 4.2 元数据容错更完整 |
| op1 握手 | `usb_connection` 必须 false；`deviceId` 1..64；**`identity_seen` 后再次 op1 直接报错**并清空认证/资源状态 `[v26代码]` | 允许 op3 前重复 op1（同一连接最多 3 次，`deviceId` 必须相同，沿用首个 PIN，重新应答）；op3 后再来则拒绝 `[OHC]` | **必改**：OpenHC #9/#21/#36（[CHANGELOG 0.2.5](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/CHANGELOG.md)）记录重配时手机 ~150 ms 内连发两遍握手导致「第二次连不上、扫码输码失败」 |
| op1 应答 | `{"version":"A_0","discover_type":1,"oper_type":1,"data":"{\"deviceId\":...,\"devicename\":\"ER6Car\",\"has_pin\":true,\"usb_connection\":false,\"CONNECT_ABILITY_KEY\":\"1\",\"CAR_MODE_ID\":\"<model>\"}","usb_connection":false}` `[v26已验]` | 应答字段顺序固定，data 由调用方提供（全字符串 map），无线不下发 `pin_code` `[OHC]` | 字段名/值保持 v26 真机验证值 |
| op3 认证 | 收 HiChain JSON，交错回包封装 `oper_type=3`；成功后提供 16/32 字节会话密钥；失败报错并清空状态 `[v26已验]` | 同格式，紧凑 JSON；原生算法为自研 Kotlin 移植 `[OHC]` | 信封兼容；实现各自独立 |
| 重发握手后的状态 | 当前 `auth` 出错路径 `business.close` + `Resource::reset()` 会撤掉 `authenticated`/`negotiated`/`credentials_sent` `[v26代码]` | 重复握手是正常路径，不结束连接 `[OHC]` | 修复重发握手时必须避免走撤销路径 |

### 3.5 DMSDP 控制会话

| 项目 | v26（[dmsdp.rs](v26/src/receiver/src/hicar/dmsdp.rs#L177-L282)） | OpenHC（[DmsdpSession.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/DmsdpSession.kt#L506-L735)） | 判断 |
|---|---|---|---|
| 明文 OPTIONS | `CryptoVer:1`、`CryptoAbility:222`、`CryptoAlg:aes128-ctr\|null`、`UdpKA:0`、`LowDelay:0`、`CSeq:1` `[v26已验]` | 同字段但 `UdpKA:1`、`KaRetry:160`、`LowDelay:1`、`CSeq:1` `[OHC]` | 结构一致；数值差异可 A/B，非必需 |
| 加密切换 | 手机 `SET_PARAMETER` 校验 `CryptoVer=1`、`CryptoSwitch=222`、`CryptoAlg` 匹配、空正文、`CSeq` 数字→先明文 200（`CSeq,CryptoVer,CryptoSwitch,CryptoAlg,Platform:0`）再切加密 `[v26已验]` | 同；另解析 `UdpKA`（0/1）与 `UdpKAport` `[OHC]` | v26 核心流程一致；不支持手机选 UDP 保活 |
| 保活与失活 | 协商后每秒发一次加密 `GET_PARAMETER`；收到手机合法 `GET_PARAMETER` 仅要求单头部 `CSeq`（多头部会不置 keepalive 事件，但 `metadata` 事件仍刷新后端 `last_valid`）；后端协商后静默 8 s 判死 `[v26代码]` | 1 s 一轮，连续 10 轮无有效 `GET_PARAMETER` 判死；收到首个手机 GET 后才主动发 GET；手机 `GET_PARAMETER` 不回 200；接受额外头部只要 CSeq 合法、空正文、无重名 `[OHC]` | 对齐：放宽 keepalive 判定；UDP 保活可选 |
| 时间同步 | 收 `SET_PARAMETER` + `TimeServerPort/TimeUsHigh/TimeUsLow`（允许 `-`、`_`、32 位回绕），回只含 `CSeq` 的 200 `[v26已验]` | 同，回 `CSeq` 200，并记录手机时钟给麦克风打时间戳 `[OHC]` | 一致 |
| CSeq 计数 | 保活 `heartbeat_sequence`（1 起）与各 Speaker 的 `sequence`（各自 0 起）分开 `[v26代码]` | OPTIONS=1，保活 GET、SETUP 请求共用同一计数器 `[OHC]` | 建议改为统一计数器，避免与手机应答按 CSeq 匹配撞号 |
| 文本解析 | `wire::Messages` 严格要求 `\r\n\r\n`、`\r\n`、`Content-Length` 精确、禁重名头；任何非 ASCII 头部报错 `[v26代码]` | `DmsdpMessage` 容许纯 LF、缺头部结束空行、无 `Content-Length`；解析失败只跳过并记录诊断，不断开 `[OHC]`（[CHANGELOG 0.2.6](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/CHANGELOG.md)） | 建议放宽解析并隔离单条坏消息 |
| 非文本载荷 | 不以 `$` 开头则当文本喂 `Messages`，失败令 `dmsdp::receive` 置 `failed` 并清密钥 `[v26代码]` | 加密载荷先试 `$` 记录；再试控制通道分片音频；其余未知二进制跳过并记诊断，不断会话 `[OHC]` | 建议改为跳过未知二进制，避免单个异常包拆掉整个投屏 |
| 加密后状态 | 协商后仍接受 `kind=0` 明文帧；协商前也接受 `$` 记录 `[v26代码]` | 切换后收到明文帧或切换前收到 `$` 记录即判协议错误 `[OHC]` | 安全严格度差异；注意 v26 单元测试在空密钥模式下依赖明文，修改需同步调整测试 |

### 3.6 `$` 设备记录与服务声明

记录格式：`'$'(0x24) | module BE32 | type BE32 | 数据长度 BE16 | 数据`；module 3/type -1 为设备命令（`EA(命令号) + JSON/参数`），module 4 为音频焦点等，module 5 为显示端口。OpenHC `DeviceRecords.parseAll()` 支持一个控制载荷内多条记录；v26 `binary()` 要求 `data.len()-11 == 声明长度`，多条记录会报错 `[v26代码][OHC]`。

| 命令 | v26 | OpenHC | 说明 |
|---|---|---|---|
| 101 设备信息 | 首次收到回本机 101（`businessId` 取对端或 1）`[v26已验]` | 首次收到回本机 101，之后只更新，同连接 deviceId 不可变 `[OHC]` | 行为一致 |
| 102 服务信息 | 未解析（仅记录事件）`[v26代码]` | 记录事件 `[OHC]` | 无回复，均兼容 |
| 103 服务状态 | 解析 BE32 action + 服务 JSON；display1 的 202/203 回发 `display_status(action)`，202 打开菜单时触发 `return_to_car` `[v26已验]` | 记录 `ServiceStatusChanged`，不自动回发 `[OHC]` | **保留 v26 行为** |
| 104 服务请求 | 须已交换 101 且 4 字节掩码；按 `[8,4,2,256,512]` 顺序逐条回 102 `[v26已验]` | 按本机服务列表顺序回掩码命中的 102 `[OHC]` | 顺序一致；v26 的 5002 门控见下 |
| 105 断开类型 | 忽略 | 解析 BE32 事件 `[OHC]` | 低优先 |
| 106 序号确认 | 回复 107 时发 `BE32(106)+seq` `[v26已验]` | 未实现 | **保留 v26** |
| 107 服务更新 | 解析 seq + action + JSON，发 106 确认、seq 去重，display1 同 103 处理 `[v26已验]` | 未实现 | **保留 v26** |

属性对照（v26 用 `serde_json` 默认 map，键序按字典序；OpenHC 注释声称键序是线上格式一部分，但 v26 写法已真机可用，改动需 A/B）：

| 对象 | v26 | OpenHC | 差异 |
|---|---|---|---|
| 101 本机设备 | `deviceId, deviceName:"ER6Car", deviceType:4, bluetoothMac, btName, localIp, remoteIp, port:0, properties:{2003:model, 5002:true, 5003:true, 5004:true, 5014:false}`；回 101 时补 `businessId` `[v26代码]` | `deviceId, deviceName, deviceType:4, bluetoothMac, btName, localIp, remoteIp, port:-1, businessId:1, properties:{1005,1006,1012,1013,1011,1015,1014,[1016,1017],2003}` `[OHC]` | v26 缺 101 显示/码流属性；OpenHC 无 5002 系列；`port` 0 vs -1 |
| 102 显示 `display1` (8) | `properties:{4001:1.0,1009:960,1010:1280}` | `properties:{4001:density,1009:width,1010:height}` | 同键；v26 密度固定 1.0、960×1280 竖屏 `[v26已验]` |
| 102 扬声器 `speaker1` (4→数据会话 3) | `properties:{2003:"48000,44100",2004:"1",2005:"12"}`，无 2102 | `properties:{2005:"",2004:"",2003:"",2102:"{codecs,currentVolume,extendInfo,profiles,soundEffect}"}`，默认 AAC、可 PCM、可 `MultiAudioBusPolicy:"8:4096:1"` `[OHC]` | 语义与键值都不同；OpenHC 用 2102 决定编码/多总线 |
| 102 麦克风 `mic1` (2) | `properties:{2003:"48000",2004:"1",2005:"12"}` | `properties:{2005:"",2004:"",2003:"",[2102:MicProfile]}` 默认 16 kHz 单声道 PCM `[OHC]` | v26 实际要求 48 kHz 立体声 AAC（[uplink.rs](v26/src/receiver/src/hicar/uplink.rs#L11-L13)） |
| 102 虚拟 Modem (256/512) | `modemMic` / `modemSpeaker`，属性 `2003` 列采样率、`2004:"1"`、`2005:"12"`；数据会话 ServiceType 9/10 `[v26已验]` | `virmodemmic1` / `virmodemspeaker1`，三属性空串、无 2102；数据会话 ServiceType 9/10 `[OHC]` | 类型映射一致；ID 字符串不同但各自与声明一致 |
| 音频焦点 module 4 | 仅 type 1～4（1~3 位十进制 ASCII 用途码）与 type 5（空/放弃）`[v26代码]` | 另支持 14/15/16 JSON（分流焦点/多路策略）、57 放弃全部；module 1/4 的 504 通话状态、505 语音状态 `[OHC]` | v26 忽略未知类型不报错；多总线/通话状态需要时再补 |

### 3.7 音频与麦克风数据会话

| 环节 | v26 | OpenHC | 说明 |
|---|---|---|---|
| 扬声器触发 | 手机 `SET_PARAMETER`，正文 `msdp_trigger_method: OPTIONS`，头 `ServiceID:speaker1, ServiceType:3, DataSessionID, Simple:1`；触发路径不先回 200；忽略 `ParaAudio`，另需带 `AudioParameter` 的 SET_PARAMETER 才解析采样参数 `[v26已验]` | 触发后先回 200（ServiceID/ServiceType/DataSessionID/手机 CSeq），解析 `ParaAudio`，再开数据端口并发 SETUP；`AudioParameter` 参数更新另回 200 `[OHC]` | v26 现流程真机可用，不盲改；但 v26 对缺少 `AudioParameter` 的额外 SET_PARAMETER 会报错并杀 DMSDP 会话（应改为忽略/容错） |
| 车机 SETUP | `SETUP * DMSDP/1.0`，头顺序 `ServiceID,ServiceType:3,DataSessionID,CSeq,Transport: RTP/AVP/UDP;unicast;client_port=P--1,Simple:1,CryptoVer:1,CryptoAbility:222,CryptoAlg:aes128-ctr,Fillp:0,TCP:0,Codec:0` `[v26代码]` | 头顺序 `ServiceID,ServiceType:3,DataSessionID,CSeq,Simple:1,CryptoVer:1,CryptoAbility:222,CryptoAlg:aes128-ctr,Fillp:0,[仅 TCP 时 TCP:1],Codec:0/1,Transport:...client_port=P--1`；UDP 不写 `TCP: 0` `[OHC]` | 字段集合基本同，顺序/TCP:0 为真机兼容值 `[待验]` 是否需对齐 |
| 手机应答与推流 | 必须 `DMSDP/1.0 200 ...` 且 `Transport` 为 `...client_port={本机P}--1;server_port={手机S}--1`；随后 UDP 推流 `[v26已验]` | 手机按 CSeq 回 200 后连数据端口；支持 TCP（HiCar≥15 默认）或 UDP（旧鸿蒙/荣耀回退）；IPv4 端口 20000～59998 偶数 `[OHC]` | v26 用 UDP/AAC 对旧机反而直接可用，符合 OpenHC「旧机用 UDP 正常」记录 |
| 音频分帧与编码 | UDP `0xAB+BE16+IV16+AES-CTR(RTP)`；RTP PT96 + ADTS（每包可多帧）；不认 12 字节头、不认 PCM；8 路流按 `stream&0xfff` 管理，4 个 ffmpeg 解码器混音 `[v26代码]` | 同 `0xAB` 外壳；TCP 尝试 4 种帧头；识别 AAC（ADTS）或 PCM；剥离 12 字节载荷头（`00 01\|8B\|BE16 len`）；控制通道分片 PCM 兜底（`#`+流号+`FEDCBA`+服务，组头 14/18 字节）`[OHC]` | 12 字节头（OpenHC #21/CHANGELOG 0.2.3）和旧机控制通道音频（0.2.6/0.2.7）是 v26 未覆盖场景 |
| SSRC 与分路 | `id=stream&0xfff`；`usage=(stream>>16)\|((stream&0xc000)<<2)`；`call()` = `id∈{1000,1006}\|\|usage==2`；`audio_port_allowed` 按 `role` 与 `speaker1/modemSpeaker` 端口过滤 `[v26代码]` | SSRC 低 12 位 = `1000+路号`（第 0 路=1000，第 8 路=1008），高 16 位 = `usage`；多音频总线时音乐固定路 8、导航路 0，按 usage 与分流焦点分到媒体/导航/提示语音/通话/铃声 `[OHC]` | 未声明多总线时 v26 单总线可用；一旦启用 2102 multiBus，`id==1000` 会被 v26 误判为 call，须先按 OpenHC `AudioBus` 规则重构路由 |
| 扬声器拆除 | 无 body trigger `TEARDOWN` 发 `TEARDOWN` 请求并 retire；直接 `TEARDOWN`/`GET_PARAMETER` 回 200 `[v26代码]` | 触发后回 200、拆传输、清会话 `[OHC]` | 功能等价，应答收尾略异 |
| 麦克风上行（`mic1` 2 / `modemMic` 9） | 触发→回请求 `OPTIONS`（`Simple:0, CryptoVer:1, CryptoAbility:222, CryptoAlg:aes128-ctr, Fillp:0, TCP:0, Codec:0`）→手机 `SET_PARAMETER` 带 `cryptoswitch`→明文 200 `CryptoVer:1`→手机 `SETUP client_port=P--1`→200 `Transport ...client_port=P--1;server_port=本机--1`→`PLAY`→200；车机用 16 kHz 单声道采集→ffmpeg 转 48 kHz 双声道 AAC→UDP 发往手机 P，RTP PT96 SSRC `1100` `[v26已验]` | 触发→先 200→发 `OPTIONS`（`Simple:1, TCP:1, Codec` 等）→手机 `SETUP`→车机开 TCP 监听 S、回 200 `server_port=S--1`→手机连 S→车机按 `0xAB+BE16+IV16+AES-CTR(RTP)` 写 TCP；支持 PCM（PT0，带 12 字节分片头）或 AAC（PT96）；SSRC 固定 `0x1100 &0xfff`（1100）；文档注明流程与载荷未真机验证 `[OHC]` | v26 流程与 `0xAB`/RTP/AAC/SSRC 格式匹配 OpenHC `MicPacketizer`，但传输走 UDP；**不要用 OpenHC 未验证的 TCP 麦克风流程替换 v26 已验证流程**；仅按需补 PCM 分片格式或统一 CSeq |

### 3.8 HiSight 能力协商与输入

| 项目 | v26（[hisight.rs](v26/src/receiver/src/hicar/hisight.rs#L63-L160)、[media.rs](v26/src/receiver/src/hicar/media.rs#L88-L122)） | OpenHC（[Capabilities.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/hisight/src/main/kotlin/io/github/gcbond/openhc/core/hisight/control/Capabilities.kt#L51-L85)、[UibcEncoder.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/hisight/src/main/kotlin/io/github/gcbond/openhc/core/hisight/input/UibcEncoder.kt#L95-L165)） | 差异与建议 |
|---|---|---|---|
| 版本与 Public/Require | `his_version:1.0`；`Public/Require hisight1.0` `[v26已验]` | `his_version:1.1`；`Public/Require hisight1.1`；接受手机选 1.0/1.1 `[OHC]` | 升 1.1 是获取完整键码协商前提，需确认 Mate 30 Pro HiCar 14.2 支持 `[待验]` |
| `his_video_formats` | `codecs 1;fps 30;gop 30;bitrate 2000000;vbr-min 1000000;vbr-max 3000000;dpi 160;scr-w 960;scr-h 1280;width 960;height 1280` `[v26已验]` | `codecs 1;fps X;gop?;bitrate?;dpi;scr-w;scr-h;width;height`（不声明 vbr-min/max）`[OHC]` | 字段同源；v26 多了 vbr-min/max；保持 960×1280 竖屏 |
| `his_audio_codecs` | 回 `"1"` `[v26代码]` | 不声明；手机若选则记录并忽略 `[OHC]` | 差异项；v26 真机可用，暂不动 |
| `his_feature` | 不回 | 回 `input_feature_set=;` `[OHC]` | 可选 |
| `his_device_type` | 固定回 `device_type 4;subtype 0;`；不解析手机 SET_PARAMETER 选择 `[v26代码]` | 同声明；解析手机选回 `source_device_type`，为 7 时允许任意安卓键码与修饰位，否则仅基础键 `[OHC]` | v26 的 Home(3)/语音(231) 不在 OpenHC 基础键集合内；要稳定发媒体/语音/Home 键需 `source_device_type 7` |
| `his_uibc_capability` | `input_category_list=GENERIC;generic_cap_list=left_point_down, left_point_up, left_move, left_key_down, left_key_up;` `[v26已验]` | 同五项；可加 `vendor_cap_list=input_content` 成文输入 `[OHC]` | 触控/基础按键协商一致；成文输入未验证，不做 |
| SET_PARAMETER 选择校验 | 只处理 `his_presentation_url`、`his_trigger_method`（SETUP/PAUSE/PLAY/TEARDOWN），其余字段一律忽略并回 200 `[v26代码]` | 校验 `his_version/his_video_formats/his_uibc_capability/his_device_type` 等并保存选中的宽高、帧率、事件、源设备类型；未知字段忽略并记录 `[OHC]` | v26 更宽松但不记录选中尺寸；若改触摸缩放需先解析选择 |
| `Date` 头 | 不发送 | 200 OK/OPTIONS 带 `Date: yyyy-MM-dd HH:mm:ss AM/PM Www`（非 RFC 格式）`[OHC]` | 低风险可补 |
| PLAY/TEARDOWN 模板 | `PLAY` 带 `Transport: ...client_port=0`；`TEARDOWN` 目标为 `*` 或演示 URL `[v26已验]` | `PLAY` 带 `client_port=-1`；`TEARDOWN  RTSP/1.0`（空目标、两个空格）；无 Session 头 `[OHC]` | 差异记录；v26 真机已接受，改动前必须真机 A/B；同时 v26 文本解析器目前不接受空目标（`wire.rs` 要求 target 非空），若手机发空目标 TEARDOWN 会失败 |
| 触摸正文 | 单点：`action \| 00 0B \| 01 \| 00 \| x BE16 \| y BE16 \| elapsed BE32 \| 00`（14 字节，长度 11）`[v26已验]` | 通用 N 点：`action \| BE16(1+5N+pad) \| N \| N×(id 1B, x BE16, y BE16) \| pad`，`pad=(4+5N)%2`；N=1 时 10 字节、长度 7、末尾 1 字节补齐 `[OHC]` | v26 多 4 字节 elapsed 且固定 id=0；换 OpenHC 规范或加多点需真机 A/B，当前 v26 触控正常不要盲改 |
| 按键正文 | `3\|4 \| 00 09 \| 00 \| code BE16 \| 00 00 \| modifiers(4B=0)`（12 字节）`[v26代码]` | 同 12 字节布局；键码按安卓 KeyEvent，修饰位 4 字节 `[OHC]` | 字节布局一致；差异在允许键码集合（见 `his_device_type`） |
| 视频解包 | PT 96～98、禁 padding、CSRC/扩展跳过；PES `00 00 01`+`0x84`，ES `IV16\|cipher`；序号跳变清空当前 PES；PES 上限 2 MiB；SPS/PPS 抽取与关键帧门控在 [live.rs](v26/src/receiver/src/hicar/live.rs#L367-L390) `[v26代码]` | PT 必须 96；扩展长度单位字节、profile&1==1；PES 要求 PTS 位、支持 `0x8e` 扩展、计算 PTS；64999 回绕、丢包后从下一 PES 头重同步并标记 gap；上限 10 MiB `[OHC]` | 常规流一致；重同步、64999 回绕、`0x8e` 头可独立移植，保留 v26 NAL/SPS/PPS 管线 |

### 3.9 身份、端口与超时

| 项目 | v26 | OpenHC | 兼容 |
|---|---|---|---|
| deviceId | `SHA-256(大写十六进制(model 3B+sub 1B + 蓝牙地址 6B))` 转 64 位大写十六进制（[radio.rs](v26/src/receiver/src/hicar/radio.rs#L565) / [identity.rs](v26/src/receiver/src/hicar/identity.rs#L70-L78)）`[v26代码]` | [DeviceId.kt](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/common/src/main/kotlin/io/github/gcbond/openhc/core/common/identity/DeviceId.kt#L26-L58) 同公式；蓝牙地址缺失/`02:00:00:00:00:00` 时按 6 个 0 退化 `[OHC]` | 真机地址场景一致；v26 不实现退化规则 |
| 默认车型 | `00040A00`（model 3B `00040A` + sub `00`）`[v26代码]` | `identity.example.json` 示例 `000000/00`，由配置提供 `[OHC]` | 机制一致 |
| 业务号/标签 | 认证 19/RFCOMM 子通道、DMSDP 20/`DMSDP`；UUID FE35/FE36、广播 FDEE `[v26代码]` | 同 `[OHC]` | 一致 |
| 端口/IP | 热点 IP 上固定 `4005`(Nearby)、`4006`(业务 20)、`4007`(DMSDP 控制)；RFCOMM 通道 23(控制)/24(认证) `[v26已验]` | 随机端口，RFCOMM 动态通道 1～30 `[OHC]` | 协议允许，不是差异问题 |
| 超时 | 配对窗口默认 120 s；认证超时按 backend 计算；控制通道未协商 30 s / 已协商 8 s 静默 `[v26代码]` | 握手 5 s、认证子通道连入 5 s、认证 120 s、开热点 10/15 s、要 MAC 到 WiFi 控制连入 20 s `[OHC]` | 可参考；不要直接覆盖 v26 本车调好的超时 |

## 4. 最小改动建议

按「先低风险协议修复、再真机 A/B、最后大改」排序。每项都只改 `v26/src/receiver/src/hicar/` 对应模块，必须先补回归测试；未获车主确认不打包、不签名、不上车。

| 编号 | 级别 | 位置 | 改动 | 风险/备注 |
|---|---|---|---|---|
| M1 | P1 | `session.rs` `Offer::parse` / `credentials()`（L39-L50） | 热点连接串信道号由频率换算（5G `(freq-5000)/5`；默认 5745→149）；频率收紧为合法信道中心；BSSID 输出小写；SSID 的 `\` 转义且禁控制字符/`##`；密码按 8..63 可打印 ASCII 或 64 hex | 低风险；手机原本可能忽略该字段，修后符合 OpenHC 解析器；需保留 `Offer::parse` 私有/24 校验 |
| M2 | P1 | `session.rs` `Resource::respond` `(4,1)`（L64-L74） | 根据 `offer.frequency` 查 `WifiChannels` 位序（36→bit0 … 149→bit4 … 165→bit8）判断位图，替换写死的 `n&16!=0`；保留 tag2/4 校验与 256 字节上限 | 低风险；信道位图按 7-bit EA 读取，9 位只需 2 字节，v26 28-bit 上限足够；多解析坏位图时容错可选 |
| M3 | P1 | `session.rs` `Negotiator::respond`（L122-L136） | `(2,1)` 探活回 `(2,2)` 空值；蓝牙 `(2,3)` 请求允许 channel 字段 0 按 2 处理（应答仍回 2 与本机 24） | 低风险；属于纯补齐，不影响现有路径 |
| M4 | P1 | `json.rs` `envelope()` + `session.rs` worker `"auth"`（L221-L250） | 允许同一认证连接在首次 `oper_type=3` 之前重复 `oper_type=1`：最多 3 次、`deviceId` 必须相同、沿用 `identity.pin`、重新初始化 native HiChain session 并重发同一握手应答；已进入 HiChain 或换 deviceId 仍拒绝；`oper_type=4` 保留 | 对应 OpenHC #9/#21/#36；确保重复 op1 不回滚 `Resource` 认证/协商状态；需单测覆盖 2 次/3 次/4 次、换 ID、op3 后重发、op4 仍接受 |
| M5 | P1 | `session.rs` worker `receive_inner`/`text`、`dmsdp.rs` `receive_inner`/`binary`/`text`、`wire.rs` `Messages`、`hisight.rs` `record_message` | ① DMSDP：文本容许 LF-only/缺空行/无 `Content-Length`（先标准严格，失败走宽松解析）；`GET_PARAMETER` 保活按 Start Line + 空正文 + 有效 CSeq + 无重名头判定；非 `$` 未知二进制载荷只记诊断不杀会话；`$` 载荷循环解析多条记录；音频服务收到缺 `AudioParameter` 的未知 SET_PARAMETER 不再置错；② 控制帧长度上限由 1497 提到 65535（收/发都改，保留内存边界）；③ HiSight：请求目标允许为空（`TEARDOWN  RTSP/1.0`），按 OpenHC `RtspParser` 补 SET_PARAMETER 多余 CRLF、无空行 GET 保活、SETUP 200 无尾空行、空行后续头部容忍；④ 仅在启用加密（key 非空）且已协商后拒收明文控制帧，协商前拒收 `$`（空密钥单测模式除外） | 中等风险，拆分提交并分别跑回归；OpenHC 0.2.6 记录部分手机文本消息格式不标准（少空行、只用 LF），现行 v26 遇任一格式偏差会重置 DMSDP/认证；严格化明文规则时注意 v26 空密钥单测依赖明文 |
| M6 | P1 | `media.rs` `rtp()`/`adts()`、`live.rs` `read_audio()`、`dmsdp.rs` `Speaker::receive` | 在 RTP 载荷识别前剥离 OpenHC 12 字节载荷头：前 2 字节 `00 01`、后 2 字节 BE16 等于其后数据长度且数据以 ADTS 同步字 `0xFF` 开头时去掉；保持 UDP/AAC 默认真机路径不变；音频异常仍只丢包不断 DMSDP 会话 | 低风险；解决 OpenHC #21 那类「AAC 每包多 12 字节无声」场景；不在此项改 PCM/多总线 |
| M7 | P2 | `hisight.rs` / `media.rs` | 在真机确认支持后升级 `his_version 1.1`、Public/Require `hisight1.1`、补 `his_feature`；解析 SET_PARAMETER 的 `his_video_formats`、`his_uibc_capability`、`his_device_type`（记录 `source_device_type` 是否 7）及 `his_presentation_url`/触发；仅当选 7 时按 OpenHC 允许完整安卓键码（保留现有 12 键映射；基础模式只放行 `BASIC_KEY_CODES`）；触摸坐标按选中的 `width/height` 缩放；200/OPTIONS 补 OpenHC 格式 `Date` 头 | 中高风险，必须 A/B：`his_version 1.1` 是否被 Mate 30 Pro HiCar 14.2 接受 `[待验]`；触摸正文、PLAY `client_port`、TEARDOWN 目标均为真机验证过的 v26 值，先在真机抓包确认再改 |
| M8 | P2 | `dmsdp.rs` `Session::binary`/`text` + `backend.rs` | 出站 DMSDP 请求统一 CSeq 计数器（OPTIONS=1，之后 GET_PARAMETER/SETUP 共用递增）；按真机 A/B 评估 OPTIONS `UdpKA:1`/`KaRetry:160`/`LowDelay:1` 与手机选 UDP 保活时建 UDP socket 的实现；`101/102` 属性按需补 `2102` 与 101 显示属性（1005/1006/1012/1013/1011/1015/1014），**保留** v26 的 `5002/5003/5004/5014` 和现有 `2003/2004/2005` 值 | 中风险；属性键顺序/空串 vs 数字值的改变可能影响编码/多总线，必须真机 A/B；CSeq 改动小但需确认手机按 CSeq 匹配 SETUP 应答 |
| M9 | P2 | `backend.rs`（WiFi `accept` L681 附近）+ `session.rs` `Negotiator::start` | 补齐控制通道首帧明文 `connectId`（outer kind 0 TLV 15，6 位十进制）；WiFi 通道打开时以 `initiator=true` 先发 TLV1/3/5 发起方请求，同时保持应答能力 | 中风险；真机当前在「车机不当发起方、不发 connectId」下已投屏成功 `[v26已验]`，改动会改变首帧时序，必须在台架/真机验证不发生双握手冲突或超时 |
| M10 | P2 | `media.rs` `Rtp::call` / `Audio::receive_packet`、`dmsdp.rs` `binary` module 4 | 若未来启用 OpenHC `2102` 多音频总线：先按 OpenHC `AudioBus` 用低 12 位路号 + 高 16 位 usage 分路，把 `id==1000` 导航路从 `call()` 剔除（仅 `usage==2/3` 通话、`usage==6` 铃声按用途；或沿用当前无多总线时的 `id 1000/1006` 规则但要按声明开关切换）；补焦点 14/15/16/57 与 module 1/4 504/505 状态解析 | 中高风险；多总线还要求消费端把导航/媒体/通话路由到不同 ALSA 声道，超出接收端最小改动，单列后续任务 |
| M11 | P3 | 音频/输入扩展 | OpenHC 的 TCP 音频 4 种帧头探测、PCM 解码与分片、控制通道 18 字节分片 PCM（`#`+流号+`FEDCBA`）、`his_device_type` 7 的修饰位与任意键码、成文输入 `input_content`、`date` 头之外的非标准 RTSP 全量容错 | 均为兼容性增强；PCM/控制通道音频与多总线关联，建议等 M6/M7 结果后再评估 |
| M12 | P3 | 可选协议完备项 | GATT 应答器（FE35 2A00/2A01/2A02/2A03、046A/046C）；Nearby 帧 AES-128-CFB 加密（TLV5=1/TLV6=1） | GATT 仅部分手机取地址用，当前真机不连；Nearby 加密需要身份资产里的 3 段密钥，v26 身份 schema 没有且涉及密钥来源合规，**不实施** |
| M13 | 保留 | 全模块 | `oper_type=4`；103/107/106/display_status/`return_to_car`；ER6 P2P-GO 热点读取/环境变量/只读频率校验；用户态 RFCOMM FE35/FE36（23/24）；BLE 广播暂停/恢复与回连；v26 麦克风 UDP/AAC 流程；控制帧/私有 IPC/日志脱敏；消费端按键透传与原厂音频/显示管线；`Offer::parse` 私有 `/24` 与 5 GHz 约束；v26 SETUP 头顺序/`TCP:0`/PLAY `client_port=0`/TEARDOWN 目标 `*`/触摸 `elapsed` 正文（在真机 A/B 前不改） | 任何对齐不得覆盖这些 v26 已验或本车特有行为 |

## 5. 验证方法

### 5.1 本地静态与单元测试（不碰车机/手机）

- 在 `v26/src/receiver/` 下为每项改动补 Rust 单测（桌面/WSL 可跑）：现有 `session.rs`/`dmsdp.rs`/`hisight.rs`/`media.rs`/`wire.rs` 单测与 `differential` 合成入口可复用；新增用例只按本设计中的协议字段手写，不复制 OpenHC 的 GPL 向量或源码。
- 建议最小用例集：
  1. `Offer::credentials`：5745→`149`、5180→`36`、5805→`161`；频率非信道中心/非 5 GHz 拒绝；SSID 含 `\` 的转义；BSSID 输出小写；连接串按 OpenHC 规则解析通过。
  2. `(4,1)` 位图：手机仅置信道 149 位通过；仅置 36 位且热点 5180 时也通过；热点 5180 但位图无 36 位时拒绝；tag2/tag4 缺失拒绝。
  3. Nearby：`(2,1)`→`(2,2)`；`(2,3)` 请求通道 0 按 2 应答；`connectId` 首帧编码/解析；`flags&1` 行为保持不崩。
  4. 认证：连续两次 `oper_type=1`（同 deviceId）均应答且 op3 仍能通过；三次允许、第四次拒绝；换 deviceId 拒绝；op3 后 op1 拒绝；`oper_type=4` 仍接受且不吊销会话。
  5. DMSDP 文本/记录：LF-only、缺空行、`GET_PARAMETER` 带额外头、控制帧长度 >1497（如 1600 字节）收发通过；同一载荷两条 `$` 记录解析；未知二进制载荷不使 `Session` 失败；加密后明文拒收与空密钥单测兼容；`103/107/106` 既有测试保持通过。
  6. 音频：带 12 字节头的 ADTS 提取成功且原有纯 ADTS 不变；多帧 ADTS、padding/扩展头、RTP 序号回绕。
  7. HiSight：`TEARDOWN  RTSP/1.0` 空目标解析；缺失空行的 GET 保活与 SETUP 200；`his_version 1.1` 能力串；`source_device_type 7` 与非 7 的键码放行矩阵；视频 PT96 扩展长度按字节、`0x8e` PES 头、64999 回绕与缺包后从 PES 头重同步。
- 回归：跑 `cargo test` 全部既有测试（v26 现有 wire/session/dmsdp/hisight/media/live/backend/radio 单测），确认输出无新增 warning/失败；离线编译使用 v26 既有工具链（Rust/Cargo 1.90 + `armv7-unknown-linux-gnueabihf`，见 [build-receiver.sh](v26/build-record/v25-reconnect-pc/build-receiver.sh)）。

### 5.2 协议互操作核对（仅作外部校验）

- 连接串：按 OpenHC `WifiConnectionInfo` 的公开规则核对生成文本 6 段结构、信道号与频率相等、BSSID/SSID 字符集；不把 OpenHC 代码或测试文件拷入 v26。
- 帧与能力：对 `session::differential` / `dmsdp::differential` / `hisight::differential` 注入合成记录（16 字节会话协商、`(4,1)` 能力串、`101/104` 设备记录、AAC 12 字节头音频、RTSP 选择与 PES）核对输出动作与状态迁移。
- 日志核对：按 v26 日志脱敏规则确认新加诊断只含长度/状态/类型，不含设备 ID、MAC、PIN、密钥或报文正文。

### 5.3 构建、打包与回滚（需车主另行确认）

- 任何接收端改动只先生成独立候选二进制，**不改写 v26 基线**；保留 [v26/SHA256SUMS.txt](v26/SHA256SUMS.txt) 52/52 校验与 `er6-hellocar-m3-v26.tar.gz`（SHA-256 `0517edc8...`）作为回滚基准。
- 若进入真实打包与签名，按 v26 build-record（WSL ARMv7 构建、CNG Application 签名）单独确认；车机自动 OTA 更新器已拆除，不得恢复自动 OTA/通道。
- 写入车机 `/data/hellocar` 前须按 AGENTS.md 说明对象、影响、备份与恢复条件并逐项获车主确认；保留原厂座舱/车辆功能，禁改 MCU/CAN/车辆控制程序。

### 5.4 台架与驻车实测（获确认后）

已知测试手机记录（见 [archive/HARDWARE.md](archive/HARDWARE.md)）：华为 Mate 30 Pro 5G（LIO-AN00，HarmonyOS 构建 `4.2.0.136`，HiCar 14.2.0.400）、Mate 80 Pro Max（HarmonyOS 6，HiCar 版本未记录 `[待验]`）。两机实际 `his_version`、SET_PARAMETER 选择、`ParaAudio`/`AudioParameter`、SSRC usage/bus 均需用 v26 现有日志确认后再决定 M7/M8/M10 是否落地。

| 验证项 | 操作 | 预期证据（日志/行为） |
|---|---|---|
| 基线回归 | 已配对手机免码回连，投屏、触控、按键、音乐/导航、麦克风通话 | 与 v26 现网表现一致，无新增断连；日志无报文/密钥泄露 |
| 重配重复握手（OpenHC #9） | 手机删除配对后重新扫码，或免码回连切换输码，观察首包交付后认证 | 日志出现两次 `auth_envelope_rx(oper_type=1)` 后正常进入 `oper_type=3` 并认证成功；不再出现 `invalid wireless identity handshake` 或认证状态被清空 |
| WiFi 热点与连接串 | 默认 149/5745 以及临时切到其他 5 GHz 信道（如 36/157，可用 `HELLOCAR_AP_CHANNEL`）各测一次 | 连接串信道号与频率换算相等；手机入网并建立 `4005/4006/4007` 连接；`network_ready` 与投屏正常 |
| 音频 | 播放音乐、导航播报、来电/去电、语音助手；覆盖两只手机 | AAC 解码正常、通话/媒体切换正常；若加 2102/multiBus，确认媒体/导航/通话分路与消费端混音/ALSA 占用正确（需同步改消费端，不在本接收端最小改动内） |
| Acoustic 12 字节头/旧机 | 若有旧鸿蒙/荣耀或发 12 字节头的手机，抽取音频包验证；无设备则只做合成包单测并记录 `[未验]` | 剥头后 ADTS 解析正常，无静音/爆音；不因音频包异常断开 DMSDP |
| HiSight 1.1 与按键 | 抓取手机 SET_PARAMETER 的 `his_version`、`his_device_type`、`his_uibc_capability`、`his_video_formats`；测试触摸、返回、Home、媒体键、语音键、方向盘 SRC | 确认是否选回 `source_device_type 7`；Home(3)/语音(231) 生效且不触发原厂冲突；960×1280 竖屏坐标正确 |
| 菜单返回/暂停 | 通过车机菜单返回原厂、手机暂停/恢复投屏 | 103/107→106 确认与 `display_status` 行为保持；`return_to_car` 正常；HiSight PAUSE/PLAY 不误拆设备会话 |
| 异常与超时 | 断蓝牙、断 WiFi、杀掉再起接收端、模拟心跳丢失 | 重连/超时行为与 v26 基线一致；无因单条坏消息重置整条认证链 |

### 5.5 未验项与限制

- 本次仅静态阅读与在线抓取公开源码/文档，**未编译、未运行、未操作车机或手机**；所有「修复后效果」均为设计预期。
- OpenHC 的实机结论来自作者环境（比亚迪 Android 10 车机 + 纯血鸿蒙手机；部分兼容结论来自鸿蒙 3.0/4.x、MagicOS 报告），ER6 为 AliOS/ARMv7 用户态接收端，手机组合不同，不能直接推定等价。
- 待真机确认：Mate 30 Pro/Mate 80 是否接受 `his_version 1.1`、是否选 `source_device_type 7`、实际 `ParaAudio`/`AudioParameter` 与 SSRC 布局、对连接串 `##2##` 的容忍原因、`2102` 多总线/ PCM 行为、OpenHC 控制通道音频是否在 ER6 手机触发、控制帧 >1497 的真实包、Nearby 加密是否被特定华为系统强制要求。
- OpenHC 的麦克风流程与成文输入明确标注实验/未真机验证；v26 不应以其替换已验证链路。
- Nearby 帧加密依赖 OpenHC 身份资产中的 3 段密钥材料，v26 身份 schema 无此字段，来源与合规性未确认，列为不实施项。
