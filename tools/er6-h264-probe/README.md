# er6-h264-probe

与 er6-audio-lab 配套的离线 H.264 Annex-B 体检器。Rust 2021，MIT，零外部依赖。仅读取指定文件，不启动子进程。输入为裸码流，支持三字节和四字节起始码。整文件读入内存，建议在 32 位设备上使用短样本。

```sh
RUSTFLAGS="-D warnings" cargo test --locked --offline
cargo build --release --locked --offline
target/release/er6-h264-probe --selftest
target/release/er6-h264-probe --analyze sample.h264 --json
target/release/er6-h264-probe --help
target/release/er6-h264-probe --version
```

默认和 `--json` 均输出单行 JSON。退出码 0 表示完成，含高风险报告。参数、文件读写或自检失败返回 2，错误 JSON 写入 stderr。报告不回显文件名和原始载荷。

## 判读

- `low` 表示未触发已知规则。`medium` 表示起始码前有杂数据或相邻 SPS 输出尺寸变化。`high` 表示非 Annex-B、缺有效 SPS/PPS/IDR、未知参数集、首个 IDR 前有 P/B/SP、参考帧编号异常或检测到头部损坏、截断等。取最高等级。
- `issues` 保留前 128 条，`issue_count` 为总数。`offset` 从 0 起算，通常指起始码。`frame` 从 1 起算，解析失败或参数集事件指向下一待计帧。全流缺失项定位在文件末尾。`value` 为相关 ID 或实际帧号。
- `counts.slices` 按切片 NAL 计，帧按成功解析的图像头计。同图像的后续切片合并，场图像按场计。`gop` 按相邻 IDR 的编码序号差统计，少于两个 IDR 时 min/max/avg 为 null。参考帧编号预期按 SPS 位宽加一回绕，非参考帧不推进，IDR 重置。
- `sps`、`pps`、`last_slice` 展示各自最近成功解析的头。`er6` 用最近 SPS 裁剪后宽高等比放入 960×1280，四舍五入到像素，四边分别报告黑边。高大于宽为竖屏，宽高均能被 16 或 2 整除即对应对齐，`scaled_` 前缀表示缩放后。适配指标不单独提高花屏风险。

只检查指定头字段，不解码宏块，无法可靠识别切片载荷尾部截断。复杂切片顺序、允许跳号、MMCO 5 等可能影响计数或触发误报。自检使用合成头，不能证明实车兼容。

## ARMv7 QEMU 离线验证

需预装 Rust 目标、交叉 GCC、ARM 硬浮点 sysroot 和 QEMU。在 Linux 或 WSL 项目根目录运行。

```sh
export RUSTFLAGS="-D warnings"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm-static -L /usr/arm-linux-gnueabihf"
t=armv7-unknown-linux-gnueabihf
cargo test --offline --locked --target "$t"
cargo build --offline --locked --target "$t" --release
bin=target/$t/release/er6-h264-probe
arm-linux-gnueabihf-readelf -V "$bin" | grep 'Name: GLIBC_'
qemu-arm-static -L /usr/arm-linux-gnueabihf "$bin" --selftest --json
```

核对所需 GLIBC 符号版本均不高于 2.34。更换工具链或 sysroot 后需重新核对。
