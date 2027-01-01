# ER6 华为 HiCar 深度技术研究报告

> **日期**：2027-01-01  
> **研究范围**：2020 款荣威 ER6 620 智享版（AliOS `1.0.0-R-20200930.1625`、`V3.1.0 (770883P)`、硬件 `2.4.7.1.5`、Linux `4.4.84` ARMv7、`960×1280` 竖屏）华为 HiCar 接收端技术调研、开源源码深挖、实车日志独立审计与后续演进路线图。  
> **唯一基线**：[v26/](file:///C:/WebDAV/ER6-AliOS/v26/)（安装包 `er6-hellocar-m3-v26.tar.gz`，自动 OTA 更新器已拆除）。  
> **操作边界**：本报告全程**只读研究**，未修改 `v26/` 源码、未编写业务代码、未编译打包、未连接或操作车机与手机、未使用任何未经授权的认证材料、未产生任何付费操作。  
> **隐私声明**：全文已脱敏，不含任何实车蓝牙 MAC、Wi-Fi BSSID/SSID/口令、PIN 码、VIN、账号或设备唯一编号；仅保留公开协议规范中的示例常量。

**证据等级图例**：
- `[实车已验证]`：来自本车实测记录或 [2026-12-29 实车工作日志](file:///C:/WebDAV/ER6-AliOS/logs/v26-working-20261229-1913/car/logs/)，或开源仓库作者明确标注的对应真机实测结果（引用他车实测时均注明车机/手机组合）。
- `[电脑模拟验证]`：来自离线单元测试、合成数据或 QEMU ARMv7 本地验证日志。
- `[源码确认]`：直接核读具体 Commit SHA 下的源码、构建脚本、配置文件与调用链。
- `[公开资料]`：来自华为官方文档、项目 README/CHANGELOG、GitHub Issues/PR、公开报道。
- `[技术推测]`：基于源码与日志的合理工程推论，尚未在 ER6 实车直接证实。

---

## 一、执行摘要与核心结论

在车主明确主力使用华为手机（Mate 30 Pro 5G / HarmonyOS `4.2.0.136` / HiCar `14.2.0.400`）且暂缓 CarPlay/MFi 路线后，本次调研围绕「给定仓库深读 + 主动挖掘全网 HiCar 接收端 + 实车日志独立审计」三条线展开，共精读核实 8 个开源/官方仓库及 2026-12-29 实车日志全集。

### 九大核心问题一句话结论总表

| # | 核心问题 | 核心结论 | 关键证据等级 |
|---:|---|---|---|
| 1 | `v26` 相比其他 HiCar 接收端有哪些技术差距？ | 核心无线投屏链路已通且 6 项 ER6 专属能力领先；主要差距集中在**音频链路双重重采样与单总线、主动回连 `sdp_failed`、重连/协议容错（重复 `oper_type=1`、`1497B` 上限）、缺失 `523`/`501`/`514` 扩展消息、视频管线子进程开销及 HarmonyOS 5+ STS 适配**。 | `[源码确认]` `[实车已验证]` |
| 2 | 两个 OpenHC 项目有哪些值得移植或借鉴的实现？ | `GGBondLab/OpenHC` 提供 **10 项协议层成果**（`12B+4B trailerBus`、`2102` 多总线、`523`、`501`、`514/515/517`、`his_version 1.1`、视频重同步等）；`LinkeZhang/OpenHC` 提供 **6 项存量车机工程成果**（记忆 RFCOMM 通道号直连、60s 回连防抖、VoIP `usage` 抖动粘滞、1.5s 控制通道去重、导航短缓冲+`×0.3` 压低等）。 | `[源码确认]` |
| 3 | 华为官方 HiCar SDK 能否扩展手机应用、卡片和自定义功能？ | **不能用于扩展车机接收端**，它是**手机端**推送能力。主流导航/音乐 App 已内置接入，连上 `v26` 即可原生显示；自研手机端自定义卡片受华为 `appid`/白名单签名限制，车机侧想展示歌名/转向优先走接收端 `514/515/517` 通道（免审批）。 | `[源码确认]` `[公开资料]` |
| 4 | 如何优化自动连接、断线重连、投屏延迟、黑屏恢复和稳定性？ | 实车日志揪出 **13 次 `sdp_failed` 主动回连全败**、**Epoch 3 未协商收 `0xAB` 加密包崩溃**、**`gst-launch-1.0` 启动连拉 3 次**与 **CPU `videoconvert`**。优先上「记忆通道直连 + 缩短 10s 广播恢复 + Epoch 隔离 + 去掉 `videoconvert` + 进程内 GStreamer 冲刷与 RTSP `PAUSE/PLAY` 要 IDR」。 | `[实车已验证]` `[源码确认]` |
| 5 | 如何改善音量波动、声像偏移、导航混音及通话体验？ | 实车日志铁证硬件 `HERO-IIS0` 锁定 **48000 Hz**，`v26` 却经 `ffmpeg -ar 44100` → ALSA `plug` `linear-interpolation` 升回 `48000 Hz` 且 `start_threshold` 高达 **500 ms**！先改原生 48kHz + 低延迟 ALSA 参数 + 手机耳机零代码隔离声像；再上多总线导航压低、`523` 接管蜂窝通话与 VoIP 防丢包。 | `[实车已验证]` `[源码确认]` |
| 6 | 如何在保留原厂功能前提下获得更接近原厂的体验？ | 在无损停启 `bt.service` 与 Wayland 独立图层底线上，重点补齐**方向盘全键码（`source_device_type 7`）、自动昼夜模式（`501`）、960×1280 多点触控与 DPI 调优、原生连接引导浮层**；暂不盲目做融合桌面与仪表/HUD（后者涉 CAN/IPC 红线）。 | `[源码确认]` `[公开资料]` |
| 7 | HarmonyOS 5/6/7 兼容性如何？Mate 80 Pro Max 能否接入？ | **完全有接入可能，且无需外接盒子与闭源 `nearbyKeys`！** `touareg-hicar-wired` 已在 Mate 80 Pro Max（HarmonyOS NEXT）及 Pura X Max（HarmonyOS `7.0.0.130 SP6`）实车跑通，仍接受 `TLV 6=0` 明文 Nearby；但 `v26` 需补齐 **7 项适配**（重点是重复 `oper_type=1`、业务 20 竞态、STS `M17` 回退/`code=17`、`4B` 尾标、`0x8E` PES 头等）。 | `[公开资料]` `[源码确认]` |
| 8 | `f-io/LIVI` 的哪些媒体、状态管理与恢复机制可借鉴？ | 可独立复刻其 **4 大机制思想**：分数重采样时钟伺服 `Servo`、实时音频接收线程与缺包窗口、GStreamer 管道停泊池 `PARKED` + `FlushStart/FlushStop` + `Pooled` 帧池、`1s×15→30s` 回连状态机 + 10s 僵尸链路切断 + HCI `KEY_MISSING` 清键。 | `[源码确认]` |
| 9 | 不加盒子、不换车机，还有哪些值得探索的技术路线？ | 首推 **路线 A：原车 USB 口原生有线 HiCar（`0x40/0x34` 91B `carInfo` + CDC-NCM）**，一根线边充边投且与无线共享 90% 上层协议栈；次推 **路线 B：进程内音视频引擎融合**、**路线 C：基于 `514/515/517` 的轻量元数据浮窗**。 | `[源码确认]` `[技术推测]` |

---

## 二、开源生态全景扫描与前任结论独立复审

### 2.1 调研仓库矩阵与许可证隔离边界

`LF2023` 的 [CAR 收藏列表](https://github.com/stars/LF2023/lists/car)经 GitHub REST API 核实，其中 HiCar 相关仓库为 `Aki894/HelloCar`、`GGBondLab/OpenHC`、`LinkeZhang/OpenHC`、`huaweicodelabs/HiCar`、`LF2023/er6car`；其余如 `f-io/LIVI`、`Roylyl/LinuxPlay`、`Techlm77/LinuxPlay`、`aa-proxy/aa-proxy-rs`、`andreknieriem/open-headunit`、`rhysmorgan134/react-carplay`、`nisargjhaveri/WirelessAndroidAutoDongle`、`FDH2/UxPlay`、`opencardev/crankshaft`、`f1xpl/openauto` 均面向 CarPlay / Android Auto / AirPlay 或远程桌面，**不含华为 HiCar 协议栈**。此外，本次主动检索 GitHub 开源生态，新增发掘 3 个极高价值的嵌入式 HiCar 接收端项目。

| 仓库 | 固定 Commit / 时间 | 许可证 | 目标平台 / 语言 | 核心价值与对 ER6 `v26` 的意义 | 合规与隔离边界 |
|---|---|---|---|---|---|
| [Aki894/HelloCar](https://github.com/Aki894/HelloCar/tree/fc4eae2fd783a27a8e0e8428ca2fb6f8a00cf910) | `fc4eae2f` (2026-12-17) | MIT | 通用 Linux / Rust + C (`libhellocar_hichain.so`) | `v26` 接收端直接上游。定位 HarmonyOS 4.2；明确不覆盖 HarmonyOS 5/6。 | 与 `v26` 同源 MIT，可直接参考；注意 `native/` 引入 OpenHarmony 源码。 |
| [GGBondLab/OpenHC](https://github.com/GGBondLab/OpenHC/tree/eb719c87f0409334a74463dae04b3dd0f9514835) | `eb719c87` (2026-12-28) | GPL-3.0 | 比亚迪 Android 10 / Kotlin | 纯血鸿蒙（HarmonyOS 5/NEXT）实车验证的全栈干净室实现，覆盖有线+无线、HiChain、多音频总线、`523`/`501`/`514`/`546`/`528`。 | **严禁复制源码、测试向量或身份密钥资产**；仅参考公开协议事实后在 `v26` 独立编写 Rust。 |
| [LinkeZhang/OpenHC](https://github.com/LinkeZhang/OpenHC/tree/a781a4111386efafc753336b8b9ad1eef9739011) | `main` `6ff5a118` / `android4-support` `a781a411` (2026-12-23) | GPL-3.0 | Android 4.4～10 存量车机 / Kotlin | 专攻老车机疑难杂症：记忆 RFCOMM 通道直连、回连冷却、微信 VoIP `usage` 抖动粘滞、控制音频去重、导航短缓冲+压低、`0.3.9` 中转模式。 | 同上 GPL-3.0 隔离：仅借鉴机制与状态机设计，不拷贝代码。 |
| [luanqibazao0123-bot/touareg-hicar-wired](https://github.com/luanqibazao0123-bot/touareg-hicar-wired/tree/0ea6baa656c0d0414f4d2db4538678ee793dfd8f) | `0ea6baa6` (2026-12-31) | GPL-2.0 | 大众途锐 MH2p（QNX 6.6 ARMv7）/ 纯 C11 | **本次最强新发现**：`docs/HICAR_WIRE_SPEC.md` 含 20 条 HarmonyOS NEXT/Mate 80 Pro Max 致命避坑清单；`CHANGELOG` v2.0.12 已实车验证 **HarmonyOS 7.0.0.130 SP6**、`M17` 回退及 `523` `100003/100000`。 | GPL-2.0 隔离：仅引用协议规范事实与排障结论，不复制 C 源码。 |
| [1031527554/id7HC](https://github.com/1031527554/id7HC/tree/612b9ee6bc31b99d27058567eb7e40d014194385) | `612b9ee6` (2026-12-24) | GPL-3.0 | 宝马 iDrive 7 MGU 嵌入式 Linux / C++17 | 守护进程 + IPC 桥 + 原厂 HMI 壳应用架构示范，原生 `libasound` 音频输出与硬解集成。 | GPL-3.0 隔离：仅借鉴嵌入式 Linux 进程与 ALSA 架构。 |
| `nuking303/DPcar` | `main` (2026-12-31) | AGPL-3.0 | 车机生态 / 含 163 Stars | `docs/关键帧缓存方案评估.md` 与 `docs/HiCar集成方案.md` 对黑屏恢复/关键帧缓存有清晰论证。 | **AGPL-3.0 强传染**：绝不复制代码，仅参阅设计讨论。 |
| [huaweicodelabs/HiCar](https://github.com/huaweicodelabs/HiCar/tree/9f2d3d6c66f5c816b5b750f0e81e1887961884fb) | `9f2d3d6c` (2020-07-02) | 闭源 AAR 示例 | 手机端 Android API 29 / Java | 演示手机 App 如何调用 `hicarsdk-10.0.2.aar` 推送音乐/导航/通话卡片与回调。 | 仅作 API 边界理解，不能用于车机接收端。 |
| [f-io/LIVI](https://github.com/f-io/LIVI/tree/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb) | `e690eac6` (2026-12-31) | GPL-3.0-or-later | Linux / Rust（CarPlay/AA/AirPlay） | **无 HiCar 协议栈**；但其 Rust 音频时钟伺服、GStreamer 管道停泊/冲刷与蓝牙回连状态机工程水准极高。 | GPL-3.0 隔离：仅借鉴算法公式与状态机结构，独立重写。 |

> **关键合规原则**：`v26` 上游 `Aki894/HelloCar` 为宽松的 MIT 许可证。本报告后续所有 P1/P2/P3 方案均基于**干净室协议规范与架构思想**在 `v26` 中独立编写，绝不将 GPL/AGPL 代码、测试向量或闭源密钥资产引入 `v26`。

### 2.2 对前任 Agent 结论的独立复审（确认 + 4 项修正/补漏）

遵循「作者/前任报告只作索引、不作正确性依据」的纪律，本次独立核读了相关源码与原始日志：

**已核实无误的既有结论**：
- [HANDOFF-HUAWEI.md](file:///C:/WebDAV/ER6-AliOS/HANDOFF-HUAWEI.md) 与 [CARPLAY-COMPARISON.md](file:///C:/WebDAV/ER6-AliOS/CARPLAY-COMPARISON.md) 对「华为手机走 HiCar 无需 Apple MFi 认证、`f-io/LIVI` 不含 HiCar 协议入口、`huaweicodelabs/HiCar` 是手机端卡片 Demo 而非车机接收端」的判断 `[源码确认]` 属实。
- [OPENHC-ALIGNMENT.md](file:///C:/WebDAV/ER6-AliOS/OPENHC-ALIGNMENT.md) 识别的核心协议差异——`Offer::credentials()` 硬编码热点信道 `2`（[session.rs#L50](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/session.rs#L50)）、`(4,1)` 只查位图 `n&16!=0`（[session.rs#L70](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/session.rs#L70)）、`json.rs` 拒绝重复 `oper_type=1`（[json.rs#L131](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/json.rs#L131)）、DMSDP 控制帧 `<1500` 字节限制（[dmsdp.rs#L197](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/dmsdp.rs#L197)）——经逐行复核均属实 `[源码确认]`。

**本次独立审计发现的 4 项重要遗漏与修正**：

1. **修正 1 — 遗漏 `12B 头 + 载荷 + 4B LE trailerBus` 音频尾标封装**：  
   `OPENHC-ALIGNMENT.md` 第 4 节 M6 仅描述了剥离 12 字节头部并校验 `p[10..11]` 长度。经核实 [LinkeZhang/OpenHC `AudioRouting.kt#L34-L44`](https://github.com/LinkeZhang/OpenHC/blob/a781a4111386efafc753336b8b9ad1eef9739011/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/audio/AudioRouting.kt#L34-L44) 与 [touareg-hicar-wired `HICAR_WIRE_SPEC.md#L1048`](https://github.com/luanqibazao0123-bot/touareg-hicar-wired/blob/0ea6baa656c0d0414f4d2db4538678ee793dfd8f/docs/HICAR_WIRE_SPEC.md#L1048)，HarmonyOS NEXT / 多音频总线流广泛使用 **`12B 头 + 音频载荷 + 4B 小端 trailerBus`** 格式（`p[0]==0 && p[1]∈{1,2,3} && p[2]==1 && p[3]!=0`），**此时 `p[10..11]` 长度字段不作数**，必须连同末尾 4 字节一起剥离，并用 `(1000 + trailerBus) & 0x0FFF` 覆盖 SSRC 路号。若只按 M6 实施，会漏掉尾标导致破音和分路错误 `[源码确认]`。
2. **修正 2 — 遗漏 `module 1 / type 523` `virtualModem` 通话路由协商**：  
   `OPENHC-ALIGNMENT.md` 未分析 `virtualModem` 能力协商。实证显示手机通过 `module 1 / type 523` 查询车机是否接管蜂窝通话音频（见 [touareg-hicar-wired `hicar_dmsdp.c#L2583-L2606`](https://github.com/luanqibazao0123-bot/touareg-hicar-wired/blob/0ea6baa656c0d0414f4d2db4538678ee793dfd8f/src/hicar_dmsdp.c#L2583-L2606)）：回复 `errorCode: 100000` 由车机接管；回复 `errorCode: 100003, data: {showCallUI: 0}` 留给原车蓝牙 HFP。因 ER6 `v26` 运行 HiCar 期间停止了原厂 `bt.service`（无原车 HFP），忽略 `523` 会使蜂窝通话路由处于未定义状态 `[源码确认]`。
3. **修正 3 — 遗漏 4 个高价值 DMSDP 扩展协议**：  
   `OPENHC-ALIGNMENT.md` 未覆盖 `GGBondLab/OpenHC` 已实现的 `DayNightMode`（`module 1 / type 501`）、AES-128-GCM 加密手机元数据通道 `PhoneDataChannel`（`module 1 / type 514` 订阅 → `type 17` 握手 → `515` 媒体 / `517` 导航）、镜像窗口状态机 `MirrorSession`（`type 546`）以及 Issue `#238` 的融合桌面协议（`528/529/532`）`[源码确认]`。
4. **修正 4 — 补齐 2026-12-29 实车日志中被漏查的 4 个系统级根因**：  
   前任日志排查（`PROGRESS.md` 2026-12-29）仅记录了 XRUN 次数与声道字节对齐；本次深读原始日志与源码联动定位出 4 个直接影响体验的根因：`consumer.log:63-105` 暴露的 **`44100 Hz` 强转与 ALSA `plug` `linear-interpolation` 升回 `48000 Hz` + `500 ms` `start_threshold`**、`hellocar.log` 中 **13 次 `sdp_failed` 主动回连全败**、`hellocar.log:492-496` 的 **`session_epoch: 3` 未协商先收 `0xAB` 加密包报错崩溃**，以及 `consumer.log:7,25,32` 的 **`gst-launch-1.0` 启动连拉 3 次 + ARMv7 CPU `videoconvert`** `[实车已验证]` `[源码确认]`。

---

## 三、九大核心问题深度解答

### 问题 1：当前 `v26` 相比其他 HiCar 接收端，还有哪些技术差距？

#### 1.1 分层横向对比矩阵

| 协议/工程层 | ER6 `v26` | `GGBondLab/OpenHC` | `LinkeZhang/OpenHC` | `touareg-hicar-wired` | `id7HC` |
|---|---|---|---|---|---|
| 蓝牙发现与回连 | raw HCI BLE `0xFDEE` + 用户态 RFCOMM/SDP（23/24）；主动回连靠 L2CAP SDP 查 FE35（实车 13 次全败）`[实车已验证]` | Android BLE 广播 + GATT 应答器 + 动态 RFCOMM | 在上游基础上增加**记忆通道直连 + 加密链路回退 + 60s 冷却防抖** | 无线双模 BT + 独立配对管理 | 守护进程桥接车载蓝牙 |
| Nearby 与 Wi-Fi 组网 | 明文 `TLV 6=0`；热点信道号硬编码 `2`；`(4,1)` 只查 bit 4（149）；缺 `(2,1)` 探活 `[源码确认]` | 按频率换算信道号并校验位图；支持 `(2,1)` 探活与 `connectId` TLV15；支持有线 USB CDC-NCM | 同上游 + 旧接口热点 10s 竞态修复（4 判据 + 25s 超时） | 有线 USB CDC-NCM + 无线 5GHz AP；明确「先 `listen` 后答 ARP、NTB 防 ZLP」 | ConnMan 热点 + hostapd 方案 |
| HiChain 认证与信任库 | 依赖黑盒 C 库 `libhellocar_hichain.so`（`security_deviceauth` `552edb52`）；支持 `oper_type=4`；拒绝重复 `oper_type=1` `[源码确认]` | 纯 Kotlin 自研 PAKE+STS；允许 `oper_type=3` 前重复 3 次 `oper_type=1`；不认 `oper_type=4` | 同上游 + 荣耀车联旧记录排障文档 | 纯 C11 自研 PAKE+STS；**支持 `M17` 字段字符串化、`serviceId` 回退 `default`、`code=17` 自愈** | 纯 C++17 自研 PAKE+STS（完整向量测试） |
| DMSDP 控制与扩展 | 帧长上限 `1497B`；严格 CRLF 解析；未知二进制/缺 `AudioParameter` 易断连；有 `103/107→106`；无 `523`/`501`/`514`/`546`/`528` `[源码确认]` | 帧长 `65535B`；宽松 LF/缺空行容错；支持 `2102`、`523`、`501`、`514/515/517`、`546`、PR `#238` 融合桌面 `528/529/532` | 同上游 + 统一诊断增强 | 支持 `523`（`100003/100000`）、`503/504/505`、`2102` 多总线、`1664×736@60` DPI 联动 | 完整 C++17 状态机 + 独立 `serve_bridge` IPC |
| 音频数据面与混音 | 仅 UDP/AAC；`ffmpeg -ar 44100` → `aplay` `44.1k` → 硬件 `48k` 双重重采样；`500ms` 起播阈值；单总线线性 `i16::clamp` 混音 `[实车已验证]` | UDP+TCP 4 种帧头；剥 `12B` 头；PCM+AAC；`AudioRouter` 多总线；`AudioFocus` 14/15/16/57 | 增 **VoIP `usage` 抖动粘滞、`1.5s` 控制通道重复音抑制、导航短缓冲+`×0.3` 压低** | 完整支持 **4 种分包（含 `12B+4B trailerBus`）** + `faad2` 进程内解码 | 原生 `libasound` 直写 `alsa_audio_sink.cpp` |
| HiSight 视频与 UIBC | `his_version 1.0`；仅单指触控（含 `elapsed`）；无 `source_device_type 7`；无 `0x8E` PES 与 `64999` 回绕；`gst-launch-1.0` 子进程 + CPU `videoconvert` `[源码确认]` | `his_version 1.1`；`source_device_type 7` 全键码；多指触控；`64999` 回绕 + `0x8E` PES 重同步 | 同上游 + 瘦客户端中转 `RelayProtocol`（0.3.9） | 非标 RTSP 容错 + 完整多指 UIBC（`UP` 单点）+ `nvdec` 硬解 + 仪表 SHM V2 投屏 | 原生 `vaapi_decoder.cpp` 硬解 |
| 原车融合与进程架构 | 独立 `hellocar` + `hicar-consumer` 双进程；只读复用 `p2p-wlan0-0`；退出自动恢复 `bt.service` 与混音器 `[实车已验证]` | Android App 单体 + 悬浮/全屏视图 | Android App + 多端中转 | QNX 原生 C11 + Java HMI 桥 + 图标皮肤包 | 守护进程 + JS 原厂 RHMI 壳分离 |

#### 1.2 必须完整保留的 6 项 `v26` 领先与本车专属能力
任何后续升级均**不得覆盖**以下已实车验证的能力：
1. **用户态蓝牙栈**：绕过 ER6 内核缺失 `rfcomm.ko`（[archive/H2-PREFLIGHT-20261219.md#L7-L15](file:///C:/WebDAV/ER6-AliOS/archive/H2-PREFLIGHT-20261219.md#L7-L15)），自研 `hicar-rfcomm` 与 `user_rfcomm.rs` + raw HCI BLE `0xFDEE` 广播 `[实车已验证]`。
2. **`oper_type=4` 后认证通知支持**：HarmonyOS 4.2 / HiCar 14.2 实测依赖，`GGBondLab/OpenHC` 主线未支持 `[实车已验证]` `[源码确认]`。
3. **服务状态 `103/107 → 106` 确认与 `display_status(202)` 返回原厂闭环**：`OpenHC` 主线未实现 `106/107` `[实车已验证]` `[源码确认]`。
4. **只读复用原厂 `p2p-wlan0-0` 5 GHz P2P-GO 热点**（无 `NetworkManager` 依赖）与 `HELLOCAR_AP_CHANNEL` 环境变量控制 `[实车已验证]`。
5. **v26 已实车跑通的 UDP/AAC 音频与 48 kHz 立体声 AAC 麦克风上行流程**（`OpenHC` 明确标注其 TCP 麦克风流程未真机验证，绝不可盲换）`[实车已验证]` `[源码确认]`。
6. **消费端原厂共存机制与日志脱敏**：退出自动恢复 `bt.service` 与 `Asp Primary` 混音器、私有 Unix IPC、不记录敏感设备标识 `[实车已验证]` `[源码确认]`。

---

### 问题 2：两个 OpenHC 项目有哪些值得移植或借鉴的实现？

#### 2.1 [GGBondLab/OpenHC](https://github.com/GGBondLab/OpenHC/tree/eb719c87f0409334a74463dae04b3dd0f9514835)（`eb719c87`）的 10 项高价值协议成果

| # | 机制 | 参考源码位置 | 对 ER6 的实际价值 |
|---:|---|---|---|
| 1 | 重复 `oper_type=1` 握手幂等应答（≤3 次，同 `deviceId`） | [`HiCarAuthSession.kt#L98-L123`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/auth/src/main/kotlin/io/github/gcbond/openhc/core/auth/HiCarAuthSession.kt#L98-L123)、`CHANGELOG 0.2.5` (#9/#21/#36) | 彻底修复重新扫码/重配时 150ms 内连发握手导致的认证状态清空 `[源码确认]` |
| 2 | 热点频率→信道号换算 + `(4,1)` 动态位图校验 + `(2,1)` 探活 | [`WifiConnectionInfo.kt#L116-L152`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/WifiConnectionInfo.kt#L116-L152)、[`DataChannel.kt#L109-L180`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/nearby/src/main/kotlin/io/github/gcbond/openhc/core/nearby/DataChannel.kt#L109-L180) | 消除硬编码 `##2##` 与 `bit 4` (149)，支持切换 36/157/161 等 5 GHz 信道避干扰 `[源码确认]` |
| 3 | DMSDP/RTSP 宽松解析、`65535B` 帧长上限与未知载荷隔离 | [`DmsdpSession.kt#L506-L550`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/DmsdpSession.kt#L506-L550)、`DeviceMessageHandler.kt` | 防止单条 LF 换行、缺空行、超 `1497B` 帧或未知 `SET_PARAMETER` 炸断投屏 `[源码确认]` |
| 4 | 音频 `12B` 头剥离（及多总线 `4B` 尾标）与 PCM/AAC 嗅探 | [`AudioDepacketizer.kt#L10-L22`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/audio/AudioDepacketizer.kt#L10-L22) | 解决新旧鸿蒙音频无声/爆音（OpenHC #21） `[源码确认]` |
| 5 | `2102` `MultiAudioBusCap` 多音频总线 + `AudioRouter` 分流焦点 `14/15/16/57` | `AudioRouting.kt`、`AudioFocusMessages.kt` | 让导航语音与背景音乐彻底物理分路，为无损混音/压低奠基 `[源码确认]` |
| 6 | `module 1 / type 523` `VirtualModem` 通话路由与 `504` 状态跟踪 | `VirtualModemSession.kt`、`VirtualModemMessages.kt`、PR `#229` | 解决 ER6 停 `bt.service` 后蜂窝通话接管及挂断后静音卡死 `[源码确认]` |
| 7 | `module 1 / type 501` 昼夜模式同步 | [`DayNightMode.kt`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/DayNightMode.kt)（PR `#228`） | 仅 1 条 JSON 消息即可让高德/HiCar 桌面自动切换深浅色主题 `[源码确认]` |
| 8 | `PhoneDataChannel` 手机元数据订阅（`514/17/515/517` AES-GCM） | [`PhoneDataChannel.kt`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/PhoneDataChannel.kt) | 免华为 SDK 资质即可获取歌名、歌手、进度、歌词、导航下一路口转向 `[源码确认]` |
| 9 | `his_version 1.1` + `source_device_type 7` 全键码 + 多指 UIBC | [`Capabilities.kt#L51-L85`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/hisight/src/main/kotlin/io/github/gcbond/openhc/core/hisight/control/Capabilities.kt#L51-L85)、[`UibcEncoder.kt#L95-L165`](https://github.com/GGBondLab/OpenHC/blob/eb719c87f0409334a74463dae04b3dd0f9514835/core/hisight/src/main/kotlin/io/github/gcbond/openhc/core/hisight/input/UibcEncoder.kt#L95-L165) | 解锁方向盘语音/Home/媒体全键码与竖屏地图双指缩放 `[源码确认]` |
| 10 | 视频 RTP `64999` 回绕、`0x8E` PES 扩展头与丢包重同步 | `VideoDepacketizer.kt` | 修复纯血鸿蒙视频流几秒后报错断连与黑屏卡死 `[源码确认]` |

#### 2.2 [LinkeZhang/OpenHC](https://github.com/LinkeZhang/OpenHC/tree/a781a4111386efafc753336b8b9ad1eef9739011)（`a781a411`）的 6 项存量车机工程化成果

| # | 机制 | 参考源码位置 | 对 ER6 的实际价值 |
|---:|---|---|---|
| 1 | 记忆 RFCOMM 通道号直连 + `secure=true` 加密链路回退 | [`RfcommClient.kt#L132-L225`](https://github.com/LinkeZhang/OpenHC/blob/a781a4111386efafc753336b8b9ad1eef9739011/platform/src/main/kotlin/io/github/gcbond/openhc/platform/bluetooth/RfcommClient.kt#L132-L225) | **直击 ER6 `hellocar.log` 13 次 `sdp_failed` 痛点**：跳过失败/超时的 SDP 查表，直接拨历史通道并按需加密 `[源码确认]` |
| 2 | 自动回连策略 `ReconnectPolicy` 与 `ReconnectTriggers`（60s 冷却防抖、手动停止抑制） | [`ReconnectPolicy.kt#L66-L192`](https://github.com/LinkeZhang/OpenHC/blob/a781a4111386efafc753336b8b9ad1eef9739011/app/src/main/kotlin/io/github/gcbond/openhc/wireless/ReconnectPolicy.kt#L66-L192) | 防止车主点「返回原车/断开」后被反复强拉重连，消除蓝牙事件回环风暴 `[源码确认]` |
| 3 | `AudioBus` `lane(ssrc, trailerBus)` 统一编号与微信 VoIP `usage` 抖动粘滞 | [`AudioRouting.kt#L11-L125`](https://github.com/LinkeZhang/OpenHC/blob/a781a4111386efafc753336b8b9ad1eef9739011/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/audio/AudioRouting.kt#L11-L125) | 避免微信语音通话中途 `usage` 在 `2` 和 `0` 间切换时丢包断声 `[源码确认]` |
| 4 | `ControlAudioSupersede`（1500 ms 控制通道重复音频抑制） | [`ControlAudioSupersede.kt#L15-L35`](https://github.com/LinkeZhang/OpenHC/blob/a781a4111386efafc753336b8b9ad1eef9739011/core/dmsdp/src/main/kotlin/io/github/gcbond/openhc/core/dmsdp/audio/ControlAudioSupersede.kt#L15-L35) | 若未来接入控制通道音频兜底，可防止数据/控制双路同时发声产生重影闷糊 `[源码确认]` |
| 5 | 导航短缓冲（`500/800/1500 ms` 思路）+ 导航发声期媒体音量 `×0.3` 实时压低 | [Issue #1 `AudioOutput.kt` patch](https://github.com/LinkeZhang/OpenHC/issues/1) | 避免导航短句开头吞字，在无硬件双音轨混音器时实现干净的压低恢复（ER6 上可按原生 48kHz 收紧为更低缓冲）`[公开资料]` |
| 6 | `RelayProtocol`（`0.3.9` 单 TCP「解密不解码」中转） | [`RelayProtocol.kt#L1-L211`](https://github.com/LinkeZhang/OpenHC/blob/a781a4111386efafc753336b8b9ad1eef9739011/app/src/main/kotlin/io/github/gcbond/openhc/relay/RelayProtocol.kt#L1-L211) | 协议极简，但 ER6 自身已跑通 5 GHz + 硬解，**仅作低优先级备选参考**（无需随车多放一台备用机）`[源码确认]` |

---

### 问题 3：华为官方 HiCar SDK 能否帮助扩展手机端应用、音乐卡片、导航卡片和自定义功能？

经核读 [huaweicodelabs/HiCar](https://github.com/huaweicodelabs/HiCar/tree/9f2d3d6c66f5c816b5b750f0e81e1887961884fb)（`9f2d3d6c`，2020-07-02）全部核心源码与华为公开开发者文档，结论非常明确：

1. **运行位置与本质** `[源码确认]`：  
   该仓库是**手机端 Android 示例工程（`CardDemo`）**，通过闭源库 `app/libs/hicarsdk-10.0.2.aar`（Android API 29）调用手机本地 `com.huawei.hicar` 服务：
   - [`CardMgr.java#L130-L220`](https://github.com/huaweicodelabs/HiCar/blob/9f2d3d6c66f5c816b5b750f0e81e1887961884fb/app/src/main/java/com/example/carddemo/CardMgr.java#L130-L220)（及同文件 L239–449 生命周期回调）：构造 `CardBuilder` 与 `ButtonBuilder`，经 `CardMgr.createCard(...)` 向 HiCar 桌面推送媒体卡片（上一曲/播放/下一曲）、导航卡片（转向图标/主副文本/结束导航）和消息/通话卡片。
   - [`MyDemoOperateMgr.java#L62-L91`](https://github.com/huaweicodelabs/HiCar/blob/9f2d3d6c66f5c816b5b750f0e81e1887961884fb/app/src/main/java/com/example/carddemo/MyDemoOperateMgr.java#L62-L91)：接收卡片按钮事件并在投屏虚拟显示屏上拉起对应页面；`isKeepConnect()` 仅控制应用与手机内 HiCar 服务的回调连接复用，**不是车机断线重连**。
   - **它不能提供车机接收端、无线配对、蓝牙/Wi-Fi 建链、视频解码或车机端 UI 渲染能力。**

2. **生态演进与实际门槛** `[公开资料]` `[源码确认]`：
   - **主流音乐/导航应用无需自己写 SDK**：高德地图、花瓣地图、华为音乐、QQ 音乐、网易云音乐、汽水音乐等已由厂商完成官方 HiCar 接入，只要 `v26` 正常投屏即可原生显示音乐/导航卡片。
   - **自研手机端自定义卡片受白名单限制**：[`AndroidManifest.xml#L24-L40`](https://github.com/huaweicodelabs/HiCar/blob/9f2d3d6c66f5c816b5b750f0e81e1887961884fb/app/src/main/AndroidManifest.xml#L24-L40) 与 `app/build.gradle` 中 App ID 为占位值；在 HarmonyOS 4.2 时代，正式版 HiCar 主程序通常校验 `com.huawei.hms.client.appid` 与合作应用签名白名单；个人自编 APK 能否弹出卡片高度依赖系统/HiCar 开发者权限（`10.0.2.aar` 与本车 Mate 30 Pro 上 `HiCar 14.2.0.400` 兼容性亦未验证 `[技术推测，待真机实测]`）。
   - **HarmonyOS 5/6/7（HarmonyOS NEXT）时代已迁移**：华为已将独立 HiCar SDK 整合进 DevEco Studio 内置的 **`Car Kit（车服务）`** 与 **`Form Kit（卡片开发服务）`**，用于鸿蒙原生应用对接智能座舱与出行业务事件（同样面向手机端应用开发者，且需按企业/开发者联盟流程申请能力）。

3. **对 ER6 的最优替代方案** `[源码确认]`：  
   如果车主的真实需求是「在车机端读取当前歌名、歌手、进度、歌词、导航下一路口转向，并据此做车机侧小浮窗或自定义联动」，**无需申请任何华为 SDK 资质**——直接在接收端实现 `GGBondLab/OpenHC` 已验证的 **`PhoneDataChannel`（`module 1 / type 514` 订阅 → `515` 媒体 / `517` 导航，AES-128-GCM）** 即可自主拿到结构化数据。

---

### 问题 4：如何进一步优化自动连接、断线重连、投屏延迟、黑屏恢复和连接稳定性？

#### 4.1 2026-12-29 实车日志暴露的真实瓶颈 `[实车已验证]` `[源码确认]`

| 故障现象（原始日志证据） | 根因定位（`v26` 源码） | 影响 |
|---|---|---|
| `hellocar.log` L10-14、L490、L499-501、L503-506 共出现 **13 次** `bluetooth_reconnect_failed (reason: "sdp_failed")`（100% 失败） | [`user_rfcomm.rs#L1240-L1255`](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/user_rfcomm.rs#L1240-L1255) `sdp_query_worker` 主动向手机发起 L2CAP PSM 1 查 `0xFE35`，未唤醒/不暴露 SDP 时直接失败 | 无法主动拨起手机，每次只能退回被动等待 BLE `0xFDEE` 广播 |
| `hellocar.log:489` 记录 `{"delay":10,"event":"advertising_resume_scheduled"}` | 断线后固定延迟 10 秒才恢复 BLE 广播 | 掉线重连平白多等 10 秒 |
| `hellocar.log:492-496`：`session_epoch: 3` 刚 `tcp_connected` 即报 `"encrypted data before negotiation"` → `control_parse_stopped` | [`dmsdp.rs#L196`](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/dmsdp.rs#L196) 对未协商控制连接上提前/残余到达的 `0xAB` 帧直接返错拆会话 | 断线瞬间快速重连直接崩溃，被迫再退回等待广播 |
| `consumer.log:7,25,32` 启动期间连续 3 次拉起 `gst-launch-1.0`（`pid 6119/6173/6205`），管线含 `videoconvert` | [`consumer/src/main.rs#L49-L55`](file:///C:/WebDAV/ER6-AliOS/v26/src/consumer/src/main.rs#L49-L55) 靠 `RESTART_INTERVAL = 2s` 反复 spawn/kill 子进程且串联软件色彩转换 | 启动慢、易闪黑、ARMv7 多余 CPU 拷贝与延迟 |

#### 4.2 四维优化方案

1. **自动连接优化**：
   - **记忆 RFCOMM 通道号直连**：持久化上次成功配对手机的 FE35 通道号（及是否需加密链路标记），主动回连时优先直连跳过 SDP 查询；直连失败再退回 SDP，仍失败立即切回 BLE 广播（借鉴 `LinkeZhang/OpenHC` `RfcommClient.kt:132-225`）。
   - **缩短广播恢复延迟与引入冷却防抖**：断线后若非车主主动退出，将 `advertising_resume_scheduled` 的 `10s` 缩短至 `1～2s`（待原厂/协议栈确认无竞态后调整）；引入 `ReconnectTriggers` 状态机（60s 冷却、区分「主动返回/断开」与「意外掉线」）。
2. **断线重连与连接稳定性优化**：
   - **修复 Epoch 3 未协商 `0xAB` 崩溃**：新 TCP 控制连接刚建立尚未完成 `CryptoSwitch` 时，丢弃或限额缓冲旧会话残余 `0xAB` 帧（记计数日志），**不再直接返回致命错误终止控制连接**。
   - **修复重复 `oper_type=1` 握手**：允许同一认证连接在首次 `oper_type=3` 前幂等重答 `oper_type=1`（≤3 次，同 `deviceId`）。
   - **认证期扣住业务 20 竞态（Pitfall #5）**：手机提前请求 `DMSDP` Socket 时先挂起，待 `sessionKey` 生成后再开端口回包。
   - **放宽文本解析与帧长上限**：将 `dmsdp.rs:197` 的 `<1500B` 放宽至 `65535B`；容忍纯 LF/缺空行/未知 `SET_PARAMETER` 字段。
   - **无线环境核查（待上车只读检查）**：确认 `p2p-wlan0-0` 是否开启 Wi-Fi 省电（`power_save`）及周围 149 信道拥堵情况；完成 M1/M2 修复后即可灵活切换 `36/157/161` 信道。
3. **投屏延迟优化**：
   - **消除 `videoconvert` 软件转换**：实车验证 `ducatih264decvpe ! video/x-raw,format=NV12 ! waylandsink sync=false`（TI VPE 硬件模块原生输出 NV12，跳过 CPU 色彩转换与额外帧拷贝）。
   - **控制与视频 Socket 开启 `TCP_NODELAY`**，消除 Nagle 算法给 UIBC 触控与小视频包引入的 40ms 级延迟。
   - **A/B 测试 DMSDP `LowDelay: 1`**：与现有 `LowDelay: 0`（`OPTIONS`）对比端到端触控响应与弱网抖动。
4. **黑屏恢复优化**：
   - **SPS/PPS 缓存 + 关键帧门控 + PES 重同步**：结合 `DPcar/docs/关键帧缓存方案评估.md` 与 `OpenHC` `VideoDepacketizer.kt`，发生 RTP 丢包跳号时立即标记待重同步、丢弃残缺 P 帧直至下一完整 PES 头或 IDR 关键帧，并支持 `64999` 序号回绕。
   - **进程内 GStreamer 管道冲刷替代 2s 杀进程重启**：长期将 `gst-launch-1.0` 子进程替换为 Rust/C 内嵌 GStreamer `appsrc`（复用 `LIVI` 的 `PARKED` 停泊池与 `FlushStart/FlushStop`）。
   - **主动关键帧请求兜底**：当 DMSDP 心跳正常但视频断流 `>1.5s` 或解码器连续报错时，经 HiSight RTSP 发送 `PAUSE` → `PLAY` 诱导手机重新吐出 SPS/PPS + IDR，避免一直等待或重连整条蓝牙/Wi-Fi 会话。

---

### 问题 5：如何改善现有音乐音量波动、左右声道声像偏移、导航混音及通话体验？

#### 5.1 音量波动与起播卡顿/延迟的根因铁证 `[实车已验证]` `[源码确认]`

核对 `v26` 音频数据流全链路，发现了此前未暴露的双重重采样与 500 ms 缓冲缺陷：

```text
手机 AAC 音频（48000 Hz 立体声常见；dmsdp.rs:103-106 亦接受 44100 等）
   │
   ▼  v26/src/receiver/src/hicar/live.rs:199 （硬编码 -ar 44100）
4× 外部 ffmpeg 子进程  ──▶  强制降采样为 44100 Hz S16_LE PCM
   │
   ▼  live.rs:772 （线性相加 + 硬截断 i16::clamp，无软限幅/无压低）
Unix Socket ──▶ hicar-consumer (consumer/src/main.rs:53: -r 44100)
   │
   ▼  consumer.log:64-65, 88-105 （铁证！）
ALSA Plug PCM: Converter: linear-interpolation  ──▶  再次升采样回 48000 Hz！
   │  buffer_size = 22050 (44.1k) / 24000 (48k)  =  500 ms
   │  period_size =  5512 (44.1k) /  6000 (48k)  =  125 ms
   │  start_threshold = 22050 / 24000            =  500 ms  ← 每次 XRUN 需攒满 0.5s 才出声！
   ▼
硬件声卡 card 0 'HERO-IIS0'（exact rate: 48000 (48000/1)）
```

> **证据注记**：`hellocar.log` 未打印手机协商的 `audio_negotiated` 采样率字段，因此手机实际推送 48 kHz 还是 44.1 kHz 仍待下次日志补充验证；但无论手机发哪种，`live.rs:199` → `consumer/src/main.rs:53` → `consumer.log:64-96` 这条**「`ffmpeg` 强转 `44100` + ALSA `plug` 线性插值强升回 `48000` + `500 ms` `start_threshold`」**是 100% 坐实的既有缺陷（实车出现 `13650.076 ms`、`3496.318 ms`、`23.917 ms` 三次 underrun，`consumer.log:132,206,295`）。

**改进方案**：
1. **端到端原生 `48000 Hz S16_LE` 直通**：`live.rs:199` 与 `consumer/src/main.rs:53` 统一改为 `48000 Hz`，直接匹配 `HERO-IIS0` 硬件时钟，彻底消除 ALSA `plug` 劣质 `linear-interpolation` 重采样。
2. **收紧 ALSA 缓冲与起播阈值**：用 `--buffer-time` / `--period-time`（或直调 `libasound` `snd_pcm_hw_params`）设为 `buffer = 80～120 ms`、`period = 20 ms`、`start_threshold = 40～60 ms`（替代 `500 ms` 死等），大幅降低起播延迟与 XRUN 恢复听感。
3. **软限幅替代硬截断混音**：将 `live.rs:772` 的 `mix_pcm` 升级为带 `-3 dB` 余量与软限幅（Soft Limiter）的浮点/定点数混音，避免多流叠加削顶爆音与手机端 AGC 抽吸感。
4. **消除 4× `ffmpeg` 外部进程（中期）**：改为进程内轻量 AAC 解码器（如 `fdk-aac`/`symphonia` 兼容许可方案）+ 音频时钟漂移微调（借鉴 `LIVI` `Servo`）。

#### 5.2 左右声道声像偏移（汽水音乐案例）

- **已排除项** `[实车已验证]` `[电脑模拟验证]`：`hellocar.log` L147–486（332 条统计）显示单音频流、未通话、`audio_lost=0`；`audio.log` 仅 19:13:15 车主按键调音 `206→214` 无振荡；QEMU 测试 `hicar-consumer` 管道输入 300 块正常数据 0 字节错位，拥堵 1500 块整块丢弃无左右错位。
- **按概率排序的 3 个待隔离根因与零代码排查法**：
  1. **手机端汽水音乐音源/空间音效/响度均衡（最高嫌疑）** `[技术推测]`：部分曲目本身或「全景声/空间环绕/动态响度」功能会动态调整声像。**排查法（零代码、不动车机）**：戴耳机在手机端重播同一首歌同一时间戳，并在车机上播放标准「左声道→右声道」立体声测试音频。
  2. **原厂 `Asp Primary-VolumeDb` 双声道寄存器不对称** `[源码确认]`：[hellocar-audiokeep.sh#L72-L75](file:///C:/WebDAV/ER6-AliOS/v26/payload-scripts/files/scripts/hellocar-audiokeep.sh#L72-L75) 中 `MIX_VAL=${MIX_RAW%%,*}` 仅对比第一声道值，注释亦明写「未在实车确认三个 `Asp Primary-*` 是单值还是双值」。若为双值且写回标量导致左右增益失衡，下一次获准只读检查 `amixer -c 0 cget` 即可实锤。
  3. **重采样/抖动相位瞬态** `[技术推测]`：`mix_late=11`、`audio_underruns=4` 与 `linear-interpolation` 叠加偶发微秒级相位跳变；完成 5.1 的原生 48kHz 改造后可一并复测消除。

#### 5.3 导航混音（分步落地）

- **第一步（纯用户态软件分流压低，零车机风险，推荐）**：
  1. 在 `speaker1` `102` 属性 `2102` 中声明 `"MultiAudioBusCap":"true"` 与 `"MultiAudioBusPolicy":"8:4096:1"`（须经真机 A/B）；
  2. 按 `12B 头 + 载荷 + 4B LE trailerBus` 剥离并计算 `lane = (1000 + trailerBus) & 0x0FFF`；
  3. **关键 bug 修复**：将 [`media.rs#L26`](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/media.rs#L26) 中的 `id==1000` 从 `call()` 误判中移出（多总线下 `1000` 是导航路，`1008` 是媒体路！）；
  4. 为导航路分配独立短缓冲防吞首字（参考 `LinkeZhang#1` 思路，适配 48kHz 收紧）；
  5. 在软件混音器中，仅当导航路检测到有效非静音 PCM 时，对媒体路施加带平滑包络（如 `30 ms` attack / `250 ms` release）的 **`×0.3`（约 `-10.5 dB`）**压低，播报结束平滑恢复。
- **第二步（进阶探测，需授权只读）**：探测 ER6 AliOS 声卡是否存在独立的原厂导航 ALSA subdevice / mixer 通道，若有再评估硬件级独立音量。

#### 5.4 通话与微信语音体验

1. **补齐 `module 1 / type 523` `virtualModem` 应答**：因 ER6 停掉了原厂 `bt.service`（无原车蓝牙 HFP），在未验证原厂 HFP 可共存前，应默认回复 **`errorCode: 100000`** 让蜂窝通话音频经 HiCar `modemSpeaker`/`modemMic` 输出与采集 `[源码确认]`。
2. **补齐 `module 1/4 type 504` 通话状态跟踪**：挂断后立即切断通话声道播放器与状态标记，防止通话结束车机一直被占静音（借鉴 `GGBondLab#229`）`[公开资料]`。
3. **修复微信 VoIP `usage` 抖动误丢包**：[`live.rs#L409`](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/live.rs#L409) 的 `audio_port_allowed` 目前强依赖每包 `packet.call()`。按 `LinkeZhang/OpenHC`（build 410）与 `touareg-hicar-wired`（v2.0.12）实证，微信 VoIP 会中途把 `usage` 在 `2` 与 `0` 间切换，必须为活跃通话流加入**声道粘滞（stickiness）**直到 `504` 挂断或超时 `[源码确认]`。
4. **评估软件回声消除（AEC/NS）**：在 `uplink.rs` 16 kHz 麦克风采集端（发送前）评估轻量嵌入式 `SpeexDSP` 或 `WebRTC AECM`，拿当前播放的通话参考流做回声消除 `[技术推测]`。

---

### 问题 6：如何在保留原厂车机功能的情况下，实现更接近原厂 HiCar 的使用体验？

在坚守**「Wayland 独立图层 + 退出无损恢复 `bt.service` 与原厂混音 + 不碰倒车影像/CAN/MCU」**底线的前提下，按性价比推荐以下 5 项准原厂体验升级：

1. **方向盘与物理按键全打通**：在真机确认后升级 `his_version 1.1` 并协商 `source_device_type 7`，映射切歌、播放/暂停、音量、短按语音键（`231` 唤醒小艺）、接听/挂断、长按/SRC 返回原厂桌面 `[源码确认]`。
2. **自动昼夜模式跟随（`module 1 / type 501`）**：仅需发送 `{"dayNightMode":"day"|"night"}`（`OpenHC#228` 已验证），触发源优先只读读取车机背光 sysfs 亮度阈值，或兜底按本地时间/日出日落切换，绝不写入任何车辆总线 `[源码确认]`。
3. **960×1280 竖屏多点触控与逻辑 DPI 精细调优**：引入双指 UIBC 快照（注意 `Pitfall #19`：`UP (1)` 只能带 1 个触点，多指增减用 `MOVE` 传快照），并配合 `1011`（DPI）与 `4001`（density）调优竖屏桌面卡片比例与字体清晰度（`touareg-hicar-wired` 实测 DPI 直接决定 HarmonyOS 桌面排版档位）`[源码确认]`。
4. **车机原生轻量连接引导/状态页**：用 Wayland 轻量界面展示连接二维码、6 位配对码、回连倒计时与当前状态，告别启动期黑屏等待 `[技术推测]`。
5. **理性取舍「融合桌面（`528/529/532`）」与「仪表/HUD 投屏」**：
   - 融合桌面需在车机端自研整套图标墙、缓存与前后台揭层 UI，在 ER6 竖屏上维护成本高、收益不及打磨好原生 HiCar 全屏桌面（列 P3 观察）。
   - **仪表/HUD 投屏明确列为禁区**：ER6 仪表通信涉及原厂私有 IPC / MCU / CAN，严格违反 `AGENTS.md` 红线；未来若获取 `517` 导航元数据，仅限中控屏自身状态浮窗使用。

---

### 问题 7：HarmonyOS 5/6（及 7）的兼容性现状如何？Mate 80 Pro Max 未来是否有接入可能？

> **档案版本差异说明**：车主在 [archive/HARDWARE.md](file:///C:/WebDAV/ER6-AliOS/archive/HARDWARE.md) 中记录该备机为 **HarmonyOS 6**，在本次 `交接.md` 中记为 **HarmonyOS 7**。公开资料与开源实测显示 Mate 80 Pro Max 出厂搭载 HarmonyOS 6 / NEXT 体系，社区亦已出现 HarmonyOS `7.0.0.x` 测试机型；二者在 HiCar 协议栈上**同属 HiCar 15.x 纯血鸿蒙演进线**，下文结论同时覆盖 HarmonyOS 5 / 6 / 7。

#### 7.1 核心判断：**完全有接入可能，且无需外接盒子与闭源 `nearbyKeys`**

- **直接实证 1（Mate 80 Pro Max）**：[touareg-hicar-wired `docs/HICAR_WIRE_SPEC.md#L4`](https://github.com/luanqibazao0123-bot/touareg-hicar-wired/blob/0ea6baa656c0d0414f4d2db4538678ee793dfd8f/docs/HICAR_WIRE_SPEC.md#L4)（及 L18、L386、L1364）明确基于 **Mate 80 Pro Max（HarmonyOS NEXT 5.0/6.0）** 完成实车验证，并实锤手机收到 `TLV 5=2` 后仍接受车机回复 **`TLV 6 = 0x00`（全程明文 Nearby 控制帧）**，彻底摆脱闭源 `nearbyKeys` `[公开资料]` `[实车已验证-他车]`。
- **直接实证 2（HarmonyOS 7.0）**：`touareg-hicar-wired` `CHANGELOG.md` v2.0.12（2026-12-31）记录已在 **HUAWEI Pura X Max（HarmonyOS `7.0.0.130 SP6`）** 上实车跑通有线与无线 HiCar `[公开资料]` `[实车已验证-他车]`。
- **反证与边界**：`Aki894/HelloCar` 上游 README 明确写「鸿蒙 5、6 暂不在支持范围内」，原因是其依赖旧版 OpenHarmony C 库 `security_deviceauth`（`552edb52`）且未适配 HiCar 15.x 协议细节；`GGBondLab/OpenHC` Issues `#212/#216/#218/#221` 也印证纯血鸿蒙 7.0 连接中仍高频出现 `STS errorCode=17`、无声、蓝牙闪断问题。因此**不是「不能接」，而是「现版 `v26` 直接连大概率失败，需针对性改造 7 处协议点」**。

#### 7.2 `v26` 接入 Mate 80 Pro Max（HarmonyOS 5/6/7）必改的 7 项清单

| # | 阻碍点 | `v26` 现状与缺陷 | 适配解法（依据） |
|---:|---|---|---|
| 1 | 重复 `oper_type=1` 握手 | [`json.rs#L131`](file:///C:/WebDAV/ER6-AliOS/v26/src/receiver/src/hicar/json.rs#L131) 直接报错并清空状态 | 首次 `oper_type=3` 前允许多次（≤3）幂等重答 `oper_type=1`（`OpenHC #9/#21/#36`） |
| 2 | 业务 19 认证期提前收到业务 20 请求 | 未扣住竞态请求，可能导致 DMSDP 提前失败 | Hold 业务 20 Socket 协商直至 HiChain `END_SUCCESS` 产出 `sessionKey`（`HICAR_WIRE_SPEC` Pitfall #5） |
| 3 | **STS 免码回连 `errorCode=17`（最大难关）** | 黑盒 `libhellocar_hichain.so`（`552edb52`）无法控管 `M17` 字段字符串化（`keyLength:"32"`、`peerUserType:"1"`）与 `serviceId` 变更 | **中长期用 Rust 干净室独立实现 PAKE（3072-bit SPEKE）+ STS（X25519+Ed25519+GCM）**，内置 `64B` 大写 ASCII `selfId/peerId` 形状保证、数字/字符串双兼容与 `serviceId` 回退 `default_service_id`（[`hicar_auth.c#L1528-L1632`](https://github.com/luanqibazao0123-bot/touareg-hicar-wired/blob/0ea6baa656c0d0414f4d2db4538678ee793dfd8f/src/hicar_auth.c#L1528-L1632)） |
| 4 | 音频默认 TCP + `12B+4B` 尾标 + `TCP:0` 坑 | 仅 UDP/AAC，无尾标剥离，且 `SETUP` 显式发 `TCP: 0` | 剥离 `12B` 头与 `4B LE trailerBus`；UDP `SETUP` 不写 `TCP: 0`；按需补 TCP 音频 4 帧头探测（Pitfall #13, #14） |
| 5 | HiSight 视频 `0x8E` PES 与 `64999` 回绕 | 仅认 `pes[6]==0x84`，序号按 `65535` 回绕 | 兼容 `0x8E` PES 扩展（`esOffset = 15 + hdrData`）、扩展长度按字节、`64999` 回绕及丢包重同步（Pitfall #17） |
| 6 | DMSDP `1497B` 帧长限制与非标 RTSP | 严格 CRLF 与 `<1500B` 硬上限 | 放宽至 `65535B`、容忍非标头/空目标 `TEARDOWN` 与未知 `SET_PARAMETER`（Pitfall #16） |
| 7 | 双机共存（Mate 30 Pro 4.2 + Mate 80 Pro Max 6/7） | 无手机版本自适应分支 | **保留 `oper_type=4` 与 Mate 30 Pro 已验证路径**，通过 `oper_type=1` 外层 `version`（`14.x` vs `15.x`）与载荷特征嗅探实现双代共存 |

> **安全边界提醒**：`touareg-hicar-wired` 的有线 `id_rotate` / 强推 PAKE 自愈属于特定排障开关，在 `v26` 上须先做充分日志诊断确认，绝不盲目自动轮换身份密钥以免破坏已配对的 Mate 30 Pro。

---

### 问题 8：`f-io/LIVI` 的媒体处理、状态管理和异常恢复机制有哪些可以借鉴？

核查 [f-io/LIVI](https://github.com/f-io/LIVI/tree/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb)（`e690eac6`，GPL-3.0-or-later）确认其**完全不含华为 HiCar 协议栈**，但作为纯 Rust 嵌入式车机宿主，以下 **4 项机制思想**非常适合在 `v26` 内独立复刻：

| 机制 | `LIVI` 源码位置 | 工程要点与对 ER6 `v26` 的借鉴方式 |
|---|---|---|
| 1. 分数重采样时钟伺服 **`Servo`** 与分级低延迟缓冲 | [`livi-audio/src/player.rs#L93-L213`](https://github.com/f-io/LIVI/blob/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb/native/crates/livi-audio/src/player.rs#L93-L213) | 原生输出 `48_000 Hz`；用一阶低通平滑缓冲水位误差，**死区 `5 ms`、最大速率微调 `±1%`、斜率限制 `0.5%/s`**（`nudged_frames`）无感消除手机与车机晶振时钟漂移；实时流 `buffer-time=30ms / latency-time=10ms`，音乐流 `300ms / 30ms`。ER6 可在改造 48kHz 后用来根治长时播放积累的缓冲溢出/欠载。 |
| 2. 音频接收线程实时优先级与缺包窗口 | [`livi-audio/src/stream.rs#L530-L611`](https://github.com/f-io/LIVI/blob/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb/native/crates/livi-audio/src/stream.rs#L530-L611) | 音频接收线程通过 `realtime::promote` 提权防被解码/UI 抢占；维护缺包序列区间表并节流上报。（注：HiCar 规范未必支持 CarPlay 同款 RTCP `0xD5` 重传，ER6 只借鉴**线程提权与有序抖动缓冲统计**，不盲发 `0xD5`）。 |
| 3. 进程内 GStreamer 停泊池 `PARKED` + `FlushStart/FlushStop` + `Pooled` 帧池 + `to_keyframe` | [`livi-video-player/src/lib.rs#L300-L620`](https://github.com/f-io/LIVI/blob/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb/native/crates/livi-video-player/src/lib.rs#L300-L620)、[`livi-video/src/nal.rs#L50-L116`](https://github.com/f-io/LIVI/blob/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb/native/crates/livi-video/src/nal.rs#L50-L116) | 停播不销毁硬件解码管线，冲刷后放入 `PARKED` 池毫秒级复用；复用 `SPARE = 6` 个帧缓冲消除 ARMv7 反复页清零开销；`force_sinks_realtime`（`sync=false, qos=false, max-lateness=0`）；严格解析 Annex-B SPS/PPS/IDR 门控避免解码器喂入半截 P 帧花屏。直击 ER6 `gst-launch-1.0` 启动连拉 3 次与 2s 重启黑屏痛点。 |
| 4. 快慢双档回连、10s 僵尸 ACL 切断、`KEY_MISSING` 清理与有线/无线互斥 | [`reconnect.rs#L19-L139`](https://github.com/f-io/LIVI/blob/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb/native/crates/livi-helper-stack/src/reconnect.rs#L19-L139)、[`lost_bond.rs#L11-L101`](https://github.com/f-io/LIVI/blob/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb/native/crates/livi-helper-stack/src/lost_bond.rs#L11-L101)、[`state.rs#L13-L183`](https://github.com/f-io/LIVI/blob/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb/native/crates/livi-helper-stack/src/state.rs#L13-L183) | `1s × 15` 快拨转 `30s` 慢退避；蓝牙 ACL 已连 ≥10s 但无应用会话（且非配对中）自动断开重来防僵尸卡死；raw HCI 管理通道监听 `DEVICE_DISCONNECTED` 原因 `0x04 (KEY_MISSING)` 自动清失效配对键；有线/无线同手机互斥。可直接增强 ER6 `radio.rs` / `user_rfcomm.rs` 健壮性。 |

---

### 问题 9：在不增加外接盒子、不更换车机的前提下，还有哪些值得探索的技术路线？

| 路线 | 技术形态 | 核心收益 | 前置核查/风险 | 推荐度 |
|---|---|---|---|---|
| **路线 A（首推）**：原车 USB 口原生有线 HiCar | USB Control OUT `0x40/0x34` 发 91B `carInfo`（单次插拔限 1 次、IP 14B 定长）→ 手机重枚举标准 USB CDC-NCM (`02/0D + 0A/00`) → ARP 60B 零补齐 & NTB16 防 ZLP → 复用现有 Nearby TCP / HiChain / DMSDP / HiSight | **一根数据线边快充边投屏**，彻底避开 5GHz 无线干扰与 BLE/RFCOMM 回连难题；与无线版共享 ~90% 上层协议栈；实车已由 `OpenHC` 与 `touareg-hicar-wired` 双重证实 `[公开资料]` | 须先获授权**只读核查** ER6 Linux `4.4.84` 是否支持 USB Host 枚举、`cdc_ncm` 内核模块或用户态 `libusb + /dev/net/tun`，以及与原厂 U 盘媒体 udev 规则的隔离 | ★★★★★ |
| **路线 B**：音视频引擎进程内轻量化融合 | 在 `v26` Rust 进程内直调 `libasound` + 轻量 AAC 解码 + 持久 GStreamer `appsrc`（消除 4× `ffmpeg` + `aplay` + `gst-launch-1.0` 子进程与管道拷贝） | 显著降低 ARMv7 CPU 占用、端到端音视频延迟与黑屏重启时间 | 需在 WSL ARMv7 工具链核对目标机 sysroot 内 `libasound` 与 `gstreamer-1.0` 开发头匹配性 | ★★★★☆ |
| **路线 C**：DMSDP `PhoneDataChannel` 原生浮窗 | 订阅 `514` 接收 `515` 媒体 / `517` 导航 JSON（AES-128-GCM），用轻量 Wayland 浮窗在原厂空调/能量流页面角落展示歌名或转向 | 免华为 SDK 资质即可获得类原厂跨页面联动体验 | 需先确认 Mate 30 Pro HiCar 14.2 实际返回 `ResponseAAData` 字段及 Wayland 图层层级 | ★★★☆☆ |
| **路线 D**：备用手机中转瘦客户端 / 蓝牙 HFP 共存探测 | 类似 `LinkeZhang/OpenHC` 0.3.9 `RelayProtocol`，或尝试单蓝牙芯片 `/dev/ttyS2` 与原厂 `bt.service` 分时共存 | 前者绕开老机算力/蓝牙限制；后者尝试保留原厂蓝牙电话 | **低推荐**：ER6 已具备原生 5GHz+TI 硬解，随车带备用机得不偿失；单 HCI 芯片强行共存极易死锁崩溃，走 HiCar `523` `virtualModem` 安全得多 | ★☆☆☆☆ |

---

## 四、按 P1 / P2 / P3 排序的改进建议总表

> 所有项均为**待车主审阅授权后的开发候选**；当前未修改任何代码。难度/风险分级：`低` / `中` / `高`。

| 编号 | 优先 | 改进项 | 解决痛点 | 涉及模块 | 实际收益 | 难度 | 风险 | 可行性 | 合规方式 | 验证方法 |
|---|---|---|---|---|---|---|---|---|---|---|
| **P1-1** | P1 | **音频端到端 `48000 Hz` 直通 + 低延迟 ALSA 参数** | 双重重采样、`linear-interpolation` 失真、`500ms` 起播死等与 XRUN 放大 | `live.rs:199`、`consumer/src/main.rs:53` | 极高（音质+延迟+CPU 全提升） | 低 | 低 | 极高 | MIT 内独立改参数 | PC 单测 + QEMU 管道 + 驻车实听/查 `consumer.log` |
| **P1-2** | P1 | **声像偏移零代码隔离排查 + `amixer` 双声道读数核查** | 汽水音乐左右声像偏移（先定位手机/音源还是车机混音器） | 手机端 + 只读核查 `hellocar-audiokeep.sh:75` | 极高（避免盲改代码） | 低 | 零 | 极高 | 仅只读诊断 | 耳机对比 + 左右声道测试音 + 授权只读查 `amixer` |
| **P1-3** | P1 | **修复重复 `oper_type=1` 握手 + `session_epoch: 3` 残余加密包崩溃** | 重配连不上（#9/#21/#36）、断线瞬间重连崩溃 | `json.rs:131`、`session.rs:221`、`dmsdp.rs:196` | 高（连接稳定性立竿见影） | 低 | 低 | 极高 | 干净室规则独立实现 | Rust 回归单测（2/3/4 次握手、未协商 `0xAB`）+ 实车重连 |
| **P1-4** | P1 | **连接串信道号按频率换算 + `(4,1)` 位图动态校验 + `(2,1)` 探活** | 硬编码 `##2##` 与 `bit 4` (149)，无法切信道避干扰 | `session.rs:39-74,122-136` | 中高（协议合规+可切 36/157） | 低 | 低 | 极高 | 干净室规范实现 | Rust 单测 + 切信道驻车验证 |
| **P1-5** | P1 | **DMSDP/HiSight 宽松解析、`65535B` 帧上限、未知载荷隔离** | 单条异常文本/二进制帧/缺 `AudioParameter` 拆会话 | `dmsdp.rs`、`wire.rs`、`hisight.rs` | 高（防莫名断连） | 中 | 低-中 | 高 | 独立实现（拆小提交） | 合成畸形包单测 + `cargo test` 全量回归 |
| **P1-6** | P1 | **记忆 RFCOMM 通道直连 + 加密回退 + 缩短 10s 广播延迟 + 冷却防抖** | 实车 13 次 `sdp_failed` 全败与 10s 重连空白期 | `user_rfcomm.rs`、`radio.rs`、`backend.rs` | 极高（上车秒连体验） | 中 | 中 | 高 | 借鉴思路独立重写 | 本地模拟/台架 + 实车离车/上车多轮测试 |
| **P1-7** | P1 | **去除 `ducatih264decvpe` 后 CPU `videoconvert` + 开启 `TCP_NODELAY`** | 视频多余拷贝、启动开销与触控回传微延迟 | `consumer/src/main.rs:50`、`backend.rs` | 中高（降延迟降 CPU） | 低 | 低 | 高 | 独立调整 | 驻车 A/B 实测出画面、花屏/帧率与 CPU 占用 |
| **P1-8** | P1 | **音频 `12B` 头 + `4B LE trailerBus` 剥离与统一 `CSeq`** | 多总线/HarmonyOS 5+ 包尾垃圾喂解码器、CSeq 撞号 | `media.rs`、`live.rs`、`dmsdp.rs` | 中高（兼容前提+防破音） | 低 | 低 | 极高 | 干净室规范实现 | 合成含头/含尾标 ADTS 单测 + 既有回归 |
| **P2-1** | P2 | **多音频总线 `2102` + `AudioRouter` 导航短缓冲 & `×0.3` 实时平滑压低** | 导航与音乐混在一轨、压低生硬或吞首字 | `dmsdp.rs`、`media.rs:26`、`live.rs:772` | 高（日常驾驶高频痛点） | 中 | 中 | 高 | 借鉴设计独立实现 | 合成双流单测 + 实车高德导航+音乐 A/B |
| **P2-2** | P2 | **`module 1 / type 523` VirtualModem 应答 + `504` 挂断清理 + VoIP `usage` 粘滞** | 无原车 HFP 蜂窝通话路由空白、挂断静音、微信语音断续 | `dmsdp.rs`、`live.rs:409`、`media.rs:23` | 高（通话可靠可用） | 中 | 中 | 高 | 干净室实现 | 单测 + 实车蜂窝来去电 & 微信语音验证 |
| **P2-3** | P2 | **主动要 IDR（RTSP `PAUSE/PLAY`）+ 视频 `0x8E` PES & `64999` 回绕重同步** | 丢包花屏/黑屏需等重连 | `hisight.rs`、`media.rs`、`live.rs` | 高（弱网/切后台秒恢复） | 中 | 低-中 | 高 | 干净室实现 | 合成丢包/`0x8E`/回绕单测 + 实车弱网复测 |
| **P2-4** | P2 | **`his_version 1.1` + `source_device_type 7` 全键码 + 多指触控 + `501` 昼夜模式** | 方向盘语音/Home 键受限、无法双指缩放、夜间刺眼 | `hisight.rs`、`media.rs`、`consumer/src/main.rs` | 高（准原厂体验飞跃） | 中 | 中（需 A/B） | 高 | 干净室实现 | Mate 30 Pro 真机抓字段 A/B 验证 |
| **P2-5** | P2 | **LIVI 式音频时钟漂移伺服 `Servo` + 进程内 GStreamer 停泊池 `PARKED`** | 长时播放微漂移、启动连拉 3 次 `gst-launch-1.0` | `live.rs`、`consumer/` | 中高（丝滑度与秒开） | 中-高 | 中 | 中-高 | 借鉴公式独立编写 | QEMU/WSL 压力回放 + 实车长跑 |
| **P2-6** | P2 | **Rust 干净室 HiChain PAKE+STS（替代黑盒 `.so`）+ 业务 20 竞态 Hold + 双代自适应** | **彻底打通 Mate 80 Pro Max（HarmonyOS 5/6/7）接入与 `code=17`** | 新增独立 `hichain` 模块 + `session.rs` | 极高（未来换机平滑衔接） | 高 | 中-高 | 中-高 | 严格遵循公开密码原语（RFC 3526 / X25519 / Ed25519） | 公开向量对齐单测 + Mate 30 Pro 回归 + Mate 80 Pro Max 实测 |
| **P3-1** | P3 | **原车 USB 口原生有线 HiCar（`0x40/0x34` + CDC-NCM）预检与原型** | 无线干扰备份、边充边低延迟投屏 | 新增 `usb_ncm` 传输层（复用上层协议） | 高（多一种零干扰连接） | 高 | 中 | 待只读探测内核 | 干净室实现 | 先只读探测 USB Host / `cdc_ncm` / udev |
| **P3-2** | P3 | **`PhoneDataChannel`（`514/515/517`）轻量元数据浮窗 + 软回声消除（AEC/NS）** | 原厂页面看歌名/转向、免提通话回声抑制 | `dmsdp.rs`、`uplink.rs`、轻量 UI | 中 | 中-高 | 低-中 | 中 | 干净室实现 | 协议单测 + 实车语音与切屏测试 |

> **明确不做项**：① 恢复自动 OTA 更新器；② 闭源 `nearbyKeys` / Nearby 帧加密（无合法来源）；③ 任何涉及 MCU / CAN / 仪表投屏的修改；④ 用未验证的 `OpenHC` TCP 麦克风流程替换 `v26` 已验证的 UDP/AAC 麦克风上行；⑤ iPhone CarPlay / MFi 路线。

---

## 五、分阶段后续开发路线图与安全回滚准则

```mermaid
flowchart LR
    S0["阶段 0\nPC 离线回归基线\n(零碰车机)"] --> S1["阶段 1 (P1)\n48kHz 音频直通\n声像隔离 + 快速回连\n重连崩溃修复"]
    S1 --> S2["阶段 2 (P2)\n多总线导航压低\n523 通话 + VoIP 粘滞\n全键码/双指/昼夜"]
    S2 --> S3["阶段 3 (P2-6)\n干净室 HiChain\nMate 80 Pro Max\nHarmonyOS 5/6/7 适配"]
    S3 --> S4["阶段 4 (P3)\nUSB 有线 CDC-NCM 预检\n进程内媒体 / 元数据浮窗"]
```

- **阶段 0（授权后，纯电脑离线）**：搭建针对 `v26` 现有 `121` 项接收端单测与 `21` 项消费端测试的 WSL ARMv7 + QEMU 基线，补充本次新增协议差异的合成单测用例；**不改 `v26/` 基线目录，新开发另建分支/候选目录**。
- **阶段 1（最高优先、最快见效）**：同步完成 **P1-2 声像零代码隔离**（手机耳机对比 + 授权只读核查 `amixer`）与 **P1-1 / P1-3 / P1-4 / P1-5 / P1-6 / P1-7 / P1-8**；经单测与 QEMU 验证后，列明操作/影响/备份/恢复并获车主逐项确认后再驻车验证。
- **阶段 2（体验飞跃）**：按真机 A/B 顺序落地 **P2-1 → P2-2 → P2-3 → P2-4 → P2-5**，每项独立可开关/可回退，严守「不破坏 Mate 30 Pro 现有稳定性」。
- **阶段 3（跨代兼容）**：独立实现干净室 HiChain PAKE+STS（P2-6），在保证 Mate 30 Pro（HarmonyOS 4.2，`oper_type=4`）回归全绿的前提下，对 Mate 80 Pro Max（HarmonyOS 6/7）做受控台架与驻车联调。
- **阶段 4（长期架构演进）**：获授权只读探测 ER6 USB Host 与 `cdc_ncm` 驱动能力后，再决定是否启动原生有线 HiCar 原型与 `514/515/517` 浮窗。

### 安全与回滚底线
1. **永久回滚锚点**：`v26/package/er6-hellocar-m3-v26.tar.gz`（SHA-256 `0517edc836be64762005712b2d5d1a5ecacd3015ab9ebfe9da343cbf5f6511d8`）及 `v26/SHA256SUMS.txt`（52 项文件）。
2. **上车前铁规**：任何写入 `/data/hellocar`、启停服务或修改配置的操作前，须逐项向车主说明对象、影响、备份与恢复条件并获得明确确认。
3. **绝对禁区**：严禁恢复自动 OTA、严禁修改 MCU/CAN/车辆控制程序、严禁使用来源未确认的认证材料、严禁将真实设备唯一编号/MAC/PIN/口令写入仓库日志。
