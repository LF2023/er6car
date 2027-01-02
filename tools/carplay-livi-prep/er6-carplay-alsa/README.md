# er6-carplay-alsa

面向 2020 款荣威 ER6（Linux 4.4.84、ARMv7）的离线 PCM 处理库和 JSON 自检程序。Rust 2021，MIT，仅用标准库，禁止 unsafe。由调用方负责 ALSA 设备读写。

## 音频路径

- 播放端为媒体和导航各保留一个 `Resampler`。输入为 8、16、24、44.1 或 48 kHz 的单声道或双声道交错 i16，输出统一为 48 kHz 双声道。`push` 接收完整帧，跨块保留相位。仅在流结束时调用 `finish`，以末值补齐并重置。总输出帧数为输入帧数乘采样率比后向上取整。线性插值不含抗混叠滤波。
- 对齐后调用 `Mixer::mix_auto`，提示音任一声道非零即压低媒体，40 ms 降至约 −12 dB，静音后 120 ms 恢复。也可用 `mix` 显式指定活动状态，跨越语句停顿。空流补零，混音后用二次曲线软限幅。
- 麦克风用 `Resampler::new(48000, 2, 16000, 1)`，每累计 320 个样本调用一次 `Vad::analyze`。门限 −45 dBFS，过零率 0.5% 至 40%，保持 5 帧（100 ms）。调用方根据 `speech` 决定是否放行，静音电平下限 −120 dBFS。
- `Wav::encode/decode` 仅接受标准 44 字节头的单声道或双声道 PCM16 小端 WAV，拒绝额外块及长度不符的文件。

## ER6 控件

| ALSA MIXER 名称 | 用途 |
| --- | --- |
| Asp Primary-Balance | 左右平衡 |
| Asp Primary-Fader | 前后平衡 |
| Asp Arkamys-Type | Arkamys 音效模式 |

会话前按 `snapshot_plan()` 顺序提供三份 amixer cget 文本，调用 `Snapshot::parse` 校验 INTEGER 或 ENUMERATED 元数据和数值。完整快照才能生成 `restore_plan()`，供调用方在正常或异常退出时恢复原值。控件范围取自响应，测试数据为模拟值。压低媒体在软件内完成。

所有命令都是 dry-run 参数列表，程序不会启动 amixer 或写硬件。CLI 支持 `--help`、`--version`、`--plan-duck`、`--selftest`，可附加 `--dry-run`。每次输出一行 JSON，退出码 0 表示成功，1 表示自检失败，2 表示参数错误。

## WSL 下 ARMv7 QEMU 验证

假设已安装目标标准库、交叉链接器和 qemu-arm，且 SYSROOT 指向匹配的 ARM 硬浮点运行库。若目标要求 GLIBC_2.34，构建时也需使用匹配的工具链和链接库。

```sh
export RUSTFLAGS="-D warnings"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export SYSROOT=/usr/arm-linux-gnueabihf
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L $SYSROOT"
T=armv7-unknown-linux-gnueabihf
cargo test --offline --target "$T"
cargo build --offline --release --target "$T"
BIN=target/$T/release/er6-carplay-alsa
qemu-arm -L "$SYSROOT" "$BIN" --selftest
qemu-arm -L "$SYSROOT" "$BIN" --plan-duck
```

自检期望输出 `{"ok":true,"dry_run":true,"playback_frames":960,"mic_frames":320,"duck_q16":16462}`。QEMU 无法验证实车控件、音质或车机运行库兼容性。
