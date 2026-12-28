# ER6 HiCar v37

基于 v36（中控屏绑定投屏修复，fail-closed），叠加 P1「控制连接音频兜底」及其复核收紧（F1–F5）。**未做整车验证**；仅换 `files/hellocar` 与本文，其余文件与 v36 逐字节一致（含 `install.sh`、投屏 consumer、`hellocar-session.sh`）。

## 本版相对 v36 改了什么

**P1：控制连接音频兜底 + 非文本载荷非致命化**（参考 OpenHC 实机格式，未复制代码）

- 控制连接上像 DMSDP 文本但不是文本、或解析失败的载荷，不再把整个 DMSDP 会话标记失败并连带拆掉投屏；只计数并打 `unrecognized_control_payload` 事件。数据会话建不起来时的「控制通道音频」会被识别、拼组（按流号，片头 18 字节、组头 14/18 字节）、48 kHz→44.1 kHz 线性重采样后送 media worker 播放。
- 音频子会话错误隔离：`mic1`/`modemMic`/`modemSpeaker`/speaker 的 `receive` 错误、协商前收到的音频消息只记 `audio_service_error`，不致命（对齐 OpenHC `audioQuietly`）。
- F1：陈旧垃圾半包（如无换行的可打印大写文本）不会吞掉紧随的真控制消息。
- F2：控制音频组上限与 media worker 对齐（PCM ≤16 KiB）。
- F3：仅加密帧（协商后）才识别为控制音频；明文帧一律按文本路径处理。
- F4：service 10（通话扬声器）控制音频会把音频角色切到通话路由（CALL），service 3 回到媒体角色。

投屏行为与 v36 相同：视频管线绑定 `fullscreen-output=HDMI-A-1`（960×1280 竖屏中控屏），WAYLAND_DEBUG 归属监视确认视频面进了中控屏且只在中控屏；无法验证输出或归属丢失/违例时 fail-closed——要么画面在中控，要么无画面，绝不落到仪表。

## 验证状态（诚实清单）

- host 单测 177 passed（WSL `cargo +1.90.0 test --offline --locked --lib`），`hicar-rfcomm` 49 passed。
- ARMv7 交叉编译通过（ELF32 ARM EABI5 PIE、GLIBC_2.34；qemu `--help/--version` OK），源码 sha 与构建证据一致。
- **控制音频兜底路径无实机触发**：本机 Mate 30 Pro（HarmonyOS 4.2 / HiCar 14.2.0.400）走 UDP 音频数据会话，控制连接音频是数据会话失败时的兜底；格式取自 OpenHC 实机记录，未在本机抓包比对。
- 控制音频解码假定 48 kHz / 立体声 / 16-bit LE；线性插值重采样为兜底品质。
- 未验证消费者（aplay）真实出声；未做 PCM 分路/多总线（2102）；数据音频与控制音频同时到达时按同钟混播（OpenHC `ControlAudioSupersede` 未做）。
- F4 的「切通话路由」经单测验证逻辑，未实车验证。

## 实车观察（驻车）

正常 Mate 30 Pro 预期**不出现**以下日志；出现即说明走了兜底或有异常载荷，请反馈：

- `control_audio_begin` / `control_audio_media_failed`
- `unrecognized_control_payload`
- `audio_service_error`

## 回滚

异常时用 `er6-autoupdate.sh rollback <SAVE>` 回到上一版（安全网为对应 SAVE 备份）。

来源与证据：`v35/docs/P1-CONTROL-AUDIO-20261229.md`、`v35/reviews/CLAUDE-P1-MERGE-REVIEW-20261229.md`、`build/p1-20261229/`。未签名、未发布、未上车前以本说明为准。
