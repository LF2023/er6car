# er6-audio-lab

离线分析 ER6 HiCar、CarPlay 小艺语音与电话录音。Rust 2021，MIT，仅用标准库。CLI 读取 RIFF/WAVE 中的 16 位小端整数 PCM，支持 8000、16000、44100、48000 Hz 和单声道或双声道。裸 PCM 可按交错顺序放入库的 `Wav.samples`，同时指定采样率和声道数。

```sh
er6-audio-lab --analyze mic.wav
er6-audio-lab --echo speaker.wav mic.wav
er6-audio-lab --selftest
er6-audio-lab --help
er6-audio-lab --version
```

成功时标准输出为单行 JSON。失败时标准错误输出 JSON，退出码 2。

## 判读

RMS 和峰值以 32768 为满刻度，下限 −120 dBFS。DC 为带符号均值除以 32768。削波按单个样本的绝对值 ≥ 32760 计数。双声道合并统计，只有两路同时为零才累计断流。连续全零至少 20 ms 算一段，首尾也计入。自然静音也可能产生零段，需结合录音内容判断是否为缓冲区欠载。

以不重叠的 20 ms 帧功率估计底噪和活跃语音电平，排序后从两端各跳过 ⌊帧数/10⌋ 帧，取剩余两端的 dBFS 差作为 SNR。忽略不足一帧的尾部，整段不足一帧时使用整段。连续纯音或无停顿语音可能被判为低信噪比。

按表中顺序返回首个命中的诊断，阈值为经验值。

| verdict | 条件 |
| --- | --- |
| SilentMic | RMS ≤ −70 dBFS |
| SevereClipping | 削波占比 ≥ 1% |
| FrequentDropouts | 至少两段断流 |
| HighDcOffset | DC 绝对值 ≥ 0.05 |
| LowSnr | 估计 SNR < 12 dB |
| Normal | 其余情况 |

回声分析要求同采样率单声道，先扬声器参考轨，后麦克风轨。FFT 计算 0 至 250 ms 的互相关，每个延迟至少重叠 20 ms。强度是去直流后的相关系数绝对值，低于 0.30 时 `detected=false`，此时延迟不宜采信。建议使用同步起录的短语音或宽带信号，避免纯音周期造成多峰。测得延迟包含采集和播放链路延迟。

## ARMv7 QEMU

在已配置 ARMv7 Rust 目标、交叉链接器和兼容 glibc 2.34 的 ARM 硬浮点 sysroot 的 WSL 中执行。按本机位置调整 sysroot。

```sh
export RUSTFLAGS="-D warnings"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L /usr/arm-linux-gnueabihf"
target=armv7-unknown-linux-gnueabihf
cargo test --offline --target "$target" --lib --bins
cargo build --offline --release --target "$target"
qemu-arm -L /usr/arm-linux-gnueabihf "target/$target/release/er6-audio-lab" --selftest
```

自检预期输出为 `{"selftest":"ok","verdicts":6,"echo_delay_ms":60}`。
