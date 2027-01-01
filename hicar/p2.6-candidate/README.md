# ER6 华为 HiCar · p2.6-candidate

本目录为 MIT 许可的干净室源码候选版，包含 `src/receiver`（hellocar 和 hicar-rfcomm）与 `src/consumer`（hicar-consumer）。下文的 P2-4 是初版 P2 的第四项功能，P2.4 是其后的维护版本。

**当前状态**　已在 WSL（`rustc 1.90.0` + `v26` Debian 12 `sysroot`）以 `-D warnings` 零警告通过全部 3 个 crate 的 release 构建与 **266/266** ARMv7 QEMU 单测（最高依赖 `GLIBC_2.34`）；尚未实测手机或实车。

| 构建产物 | SHA-256 |
| --- | --- |
| `build/hellocar` | `a2368efce616cabddf34e828987d1a31c9e440d94036d3a5e344d067da52e430` |
| `build/hicar-consumer` | `1f3f5cd87c58e196a2c318db5026aef0a86987fe948bbda9d35c39172a28499b` |

## P2.6 麦克风上行与蓝牙主动重连

- 麦克风从 48 kHz 四声道选取一路，每三个样本取均值，输出 16 kHz 单声道，每帧 20 ms（640 字节）。默认开启 `HELLOCAR_MIC_HPF`，降采样后用一阶高通 `y[n] = 0.955 × (y[n−1] + x[n] − x[n−1])` 抑制直流和低频路噪。固定增益和自动增益均在最后量化前软限幅。幅度不超过 28000 时保持线性，超出量 d 压缩为 `4000 × d / (4000 + d)`，输出幅度趋近 32000。处理缓冲区固定大小，跨帧保持滤波状态。
- `HELLOCAR_MIC_HPF=0`、`false`、`off` 或 `no` 恢复本目录 P2.5 的处理顺序，保留原有 48 kHz 下约 80 Hz 高通、降采样后取整钳位和增益后 24000 起始的软限幅。
- 蓝牙首次主动重连立即尝试。SDP 查询或后续控制通道拨号失败后依次等待 **1、1、3、5、8、15、30、60 秒**，此后每次等待 60 秒。缓存通道直拨失败仍在 300 ms 后回退到 SDP，不重复计数。成功接入、接受配对请求或投屏结束触发重连时清零。手机主动发起的连接不受冷却限制。

## P2.5 手机元数据（Task C）

- 默认被动处理 DMSDP 模块 1 的 514 控制、17 握手、515 媒体和 517 导航记录，不额外发包或写文件。有效帧内的空正文、二进制、无效 JSON 或缺字段不会中断会话。每批最多保留 64 条元数据事件。运行日志仅含事件名、类别、解析结果与会话代次。
- 两个开关在启动时独立读取。`HELLOCAR_METADATA_SUBSCRIBE=true` 才会在协商和设备信息交换完成后，每代尝试一次 514 请求 `{"RequestAAData":["media","navigation"]}`。手机是否响应待验证。
- `HELLOCAR_METADATA_PATH` 默认未设置。可指向私有可写目录中的专用文件，供外部程序只读。快照含 `media`、`nav`、`session_epoch`、`updated_unix_s`，按字段合并同代更新，未收到的类别为 `null`。文本去除 ASCII 控制字符、首尾空白并限制到 128 个 Unicode 字符，`road` 统一为 `next_road`。同目录以 `0600` 创建临时文件后原子替换，停止投屏或退出时尝试移除指定文件。读者应每次重新打开文件。写入或删除失败时可能残留旧快照，投屏继续。

## P1 基础改动

- 热点地址校验与 TCP 对端绑定，限制跨会话的连接复用。投屏期间暂停发现广播，处理超时、迟到回执和断开后的恢复。
- 视频等首个 IDR、音频等启用或首包再启动。默认视频直连 `ducatih264decvpe ! waylandsink`，需要时回退到 `videoconvert`。低延迟音频启动失败可回退到普通 48 kHz 播放。保留麦克风恢复和有界调试录制。

## P2-1 至 P2-4

1. **P2-1 多音频总线 `2102` + 导航平滑压低（`×0.3`）+ 软限幅**（`dmsdp.rs`、`media.rs`、`live.rs`）
   - `speaker1`（`service_type=4`）声明 `"2102"` `MultiAudioBusCap/MultiAudioBusPolicy="8:4096:1"`（开关 `HELLOCAR_MULTI_AUDIO_BUS`，默认开）。
   - 解析 `module 4` 焦点 `14..=16`（容错不拆会话）与 `57`（`release_all`）；多总线模式下 `lane 1000`（非通话 `usage`）归为导航，`120 ms` 低延迟预算。
   - `AudioDucker` 检测到导航峰值 `>96` 时按 `~30 ms` 降压至 `0.30`、静音保持 `10` 块（`200 ms`）、`~250 ms` 平滑恢复；软膝限幅防爆音；单路无导航且增益为 `1.0` 时保留零拷贝。
2. **P2-2 `module 1 / type 523` VirtualModem + `504` 挂断清理 + VoIP 粘滞**（`dmsdp.rs`、`backend.rs`、`live.rs`）
   - `module 1 / kind 523` 回复 `{"errorCode":100000}`（环境变量 `HELLOCAR_VIRTUAL_MODEM_CODE` 可覆盖）。
   - `module 1|4 / kind 504` 挂断清理 `focus_call` 并发 `call-ended` 切回媒体角色；`505` 安全诊断。
   - `voip_stream_allowed` 为通话 `role=3` 提供 5 秒 `usage` 抖动粘滞（防微信语音 `2↔0` 切换丢包）。
3. **P2-3 主动 IDR（`PAUSE→PLAY`）+ 视频 `0x8E` PES & `64999` 回绕重同步**（`media.rs`、`hisight.rs`、`session.rs`、`live.rs`、`backend.rs`）
   - 支持 `64999→0` 与 `65535→0` RTP 回绕、`0x8E` 扩展 PES；丢包跳号丢弃残包直到下一 `00 00 01` PES 起点重同步。
   - `hisight-idr` 经 `PAUSE→PLAY` 主动要关键帧（`1500 ms` 限频），覆盖 `keyframe`/`return-projection`/丢包/解密或 NAL 报错/断流 `>1500 ms`。
   - `record_message` 兼容空目标 `TEARDOWN  RTSP/1.0` 与裸 `\n` 头部换行。
4. **P2-4 `his_version 1.1` + `source_device_type 7` 全键码 + 五指触控 + `501` 昼夜模式**（`hisight.rs`、`media.rs`、`live.rs`、`dmsdp.rs`、`session.rs`、`backend.rs`、`consumer/src/{lib,main}.rs`）
   - 默认协商 `his_version 1.1`（`HELLOCAR_HISIGHT_VERSION=1.0` 可回退），解析 `source_device_type` 与协商宽高。
   - 扩展按键映射（`end_call`/`play`/`pause`/`mic_mute` 及常见 evdev 码），保留原厂音量/静音 `113/114/115` 透传。
   - `MultiTouchState`（最多 5 指，`HELLOCAR_MULTITOUCH=0` 回退单指）；单指沿用 `v26` 14B 报文，多指切 `touch_multi` 并遵守 `2→1` 发 `MOVE`、`1→0` 发单指 `UP`。
   - `DayNightTracker` 经 `module 1 / kind 501` 同步昼夜（`HELLOCAR_DAY_NIGHT`=`auto`/`day`/`night`/`off`；可选只读 `HELLOCAR_BACKLIGHT_PATH` 带 `0.35/0.45` 迟滞，自动发现见 P2.2，无法判断时按本地时间 `19:00–06:00`）。

## P2.1 至 P2.4

- **P2.1 音频缓冲与回收**　默认 aplay 缓冲 160 ms、周期 20 ms、启动延迟 80 ms。清理空闲 5 秒的音频解码器。非通话状态下回收最后一路时重置播放时钟并关闭音频输出。
- **P2.2 背光与 PCM 尾部**　自动昼夜模式优先读取指定路径，未指定时按名称顺序从 `/sys/class/backlight` 选择首个能读出亮度比例的设备。解码器输入队列为空且剩余数据不足一个 PCM 块（`< PCM`）时，残留尾部不再阻止空闲回收。完整块仍保留。
- **P2.3 Business-20 暂存与对端诊断**　握手记录 `peer_generation`、HiCar 主版本和会话代次。主版本 14 归为 `legacy`，15–255 为 `next`，其余为 `unknown`。`HELLOCAR_BUSINESS20_HOLD=auto` 默认仅对 next 暂存认证完成前到达的资源流量，可设 `on` 或 `off`。每代最多暂存一次，限制为 25 秒、64 KiB、16 帧。认证失败或代次变化时丢弃。
- **P2.4 视频背压与警告清理**　原逻辑在非阻塞管道写入后剩余数据超过 256 KiB 时即可重启。一条合法视频负载最大 512 KiB，场景切换时单帧就可能越线。现在每轮循环重试待写数据，管道可写时由 `POLLOUT` 唤醒，空闲时由 100 ms 轮询超时驱动。只要有写入进展就重置停滞计时，排空后清除计时。连续 1 秒无进展或追加将超过 2 MiB 上限时进入原有重启流程，保留 2 秒重启间隔。超限拒收后等待重启，避免向旧解码器继续写入断裂的 H.264 流。音频积压丢弃、返回车机锁定和未写入管线的 fence 处理保持不变。
- **P2.4 验证范围**　补充视频突发排空、无进展重启、冷却期及硬上限回归测试。已针对三个 crate 历史 release 和测试日志中的警告修改源码，零警告结果待父任务复核。

## 实车验证边界

P2 实车日志曾三次出现 `pipeline_blocked_restart`。本版未连接车机或手机，未打包或部署 OTA。QEMU 无法验证 TI 解码器与 Wayland 的真实吞吐、地图缩放时的画面连续性、音频听感或手机兼容性。上车前需车主确认操作、影响、备份和恢复条件。保留 v26 回滚基线，未经授权不恢复自动 OTA。
