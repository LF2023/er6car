# er6-carplay-media

2020 荣威 ER6 的离线 Rust 2021 媒体与触控基础库，MIT，只有标准库。目标为 Linux 4.4.84 ARMv7。库不连接车机，不执行视频解码或音频播放。

- H.264 每次提交一个完整 Annex-B 访问单元或参数包。缓存最近的 SPS、PPS，等两者齐备后的首个 IDR，以四字节起始码输出参数和 IDR 各切片，之后原样透传。输入和引导输出各限 2 MiB。解码器重置调用 `reset_decoder()`，切换视频源时新建缓存。只按 NAL 类型判断，不校验码流内容或参数集 ID。
- PCM 的 `decode_type` 直接取 Hz 值（44100、48000、16000、8000），上游若用协议编号需先转换。单/双声道交错 S16LE，写入须按完整采样帧对齐。队列上限 512 KiB，溢出丢最旧数据，按采样帧累计。每次读 20 ms，不足补零。
- 竖屏 960×1280，左上为原点。全屏中心 (480,640) 映射为 (5000,5000)。坐标先夹到视口，按相对偏移乘 10000 除以宽或高向下取整，最后一列和最后一行取 10000。顶部状态栏 80 px、底部空调栏 120 px 时传入 `Some(Viewport::new(0, 80, 960, 1080).unwrap())`，有效 y 为 80–1159，中心 y 为 620。栏内触点会映射到边缘，如需忽略请在上游过滤。

## 离线 ARMv7 验证

在 WSL 中预装 Rust ARMv7 标准库、交叉链接器、QEMU 和匹配的 armhf sysroot（含 GLIBC_2.34）。按实际路径调整下列变量。

```sh
export RUSTFLAGS='-D warnings'
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER='qemu-arm -L /usr/arm-linux-gnueabihf'
target=armv7-unknown-linux-gnueabihf
cargo test --offline --target "$target"
cargo run --offline --target "$target" -- --selftest
cargo run --offline --target "$target" -- --map-touch 480 640
```

CLI 输出单行 JSON，支持 `--help` 和 `--version`。自检成功时四个布尔字段均为 true，失败退出码为 1，参数错误为 2。QEMU 仅验证合成数据路径，实车兼容性需另验。
