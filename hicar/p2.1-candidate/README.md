# ER6 华为 HiCar P2 候选包（Codex 实现 + 独立复审与 QEMU 验证）

- **生成日期**：2027-01-01
- **基线状态**：[v26/](../v26/)（**52/52 MATCH**，零改动）与 [p1-candidate/](../p1-candidate/)（**36/36 MATCH**，零改动）均保持冻结。
- **实现分工**：P2-1～P2-4 源码由 **Codex CLI（`codex exec`，`gpt-6.3-astra`）** 在本目录编写；我方完成逐行 diff 复审（并修复 `live.rs` 中 `env_flag(name, false)` 无法返回 `true` 的 1 处缺陷）、全量 ARMv7 QEMU 单测、release 构建、ABI 与端到端验证。
- **工具链**：`rustc 1.90.0` / `cargo 1.90.0`，目标 `armv7-unknown-linux-gnueabihf`（`--offline --locked --release`，`strip=symbols`），最高依赖 **`GLIBC_2.34`**（≤ 2.36）。
- **状态**：**仅完成 PC 离线实现、编译与 QEMU 模拟验证；未打包 OTA、未连接车机或手机、未做实车验证。**

## 目录内容

- `src/receiver/`、`src/consumer/`：在 `p1-candidate/src/` 基础上叠加 P2-1～P2-4 的干净室 MIT 源码（不含 `target/`）。
- `build/hellocar`：1,543,352 B，SHA-256 `444ac8f8581eef7b84fa06eba1d1a3463dc70ebeca95f21fb3bb22bc84ca3943`
- `build/hicar-consumer`：695,400 B，SHA-256 `be61ac000ded84e374be7c150041de9618f8efddddba257c3c1c7b2b0363cbc0`
- `verification.log`：完整 QEMU ARMv7 单测、ABI、`identity-init` 冒烟与 Unix-socket 端到端日志（已脱敏）。
- `SHA256SUMS.txt`：本目录全部文件校验清单。

## 叠加的四项 P2 优化（保留全部 P1 优化与自动回退）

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
   - `DayNightTracker` 经 `module 1 / kind 501` 同步昼夜（`HELLOCAR_DAY_NIGHT`=`auto`/`day`/`night`/`off`；可选只读 `HELLOCAR_BACKLIGHT_PATH` 带 `0.35/0.45` 迟滞，缺省按本地时间 `19:00–06:00`）。

## 离线验证结果（PC / QEMU ARMv7）

- **全量单测 238/238 PASS**（`hicar-rfcomm` 49/49，`hellocar` lib 149/149，`hicar-consumer` lib 25/25 + bin 15/15；较 P1 新增 23 项单测）。
- **ABI 与冒烟**：两份二进制均为 stripped ARMv7 EABI5 PIE、`GLIBC_2.34`；`--version`/`--help`、`identity-init`（`0700` 目录产出 `0600` 122 B 后即删）通过。
- **E2E（`hicar-consumer` Unix-socket）**：Case A（`Source(false)` + 空管线 `VideoFence` 零拉起）PASS；Case B（`50×3840 B` 按 20 ms 节奏精确落盘 `192,000 B`，并实际触发 `fallback_plain_48k` 与 `fallback_videoconvert`）PASS。
- **未验项（须实车/实机）**：Mate 30 Pro 对 `2102` 多总线、`his_version 1.1`、`523`、`501` 及双指 `touch_multi` 的真机响应；`HERO-IIS0` 低延迟 ALSA 参数与听感；`ducatih264decvpe` 去 `videoconvert` 画面稳定性；真实蓝牙/Wi-Fi 重连耗时；Mate 80 Pro Max 兼容性。

## 回滚锚点

- P1 候选基线：`p1-candidate/build/{hellocar,hicar-consumer}`（`p1-candidate/SHA256SUMS.txt` 36/36 MATCH）。
- 唯一原厂可运行回滚基线：`v26/package/er6-hellocar-m3-v26.tar.gz`（SHA-256 `0517edc836be64762005712b2d5d1a5ecacd3015ab9ebfe9da343cbf5f6511d8`）。
- 车机自动 OTA 更新器保持拆除状态；未经车主明确授权不得打包部署、恢复自动 OTA 或修改车机文件。
