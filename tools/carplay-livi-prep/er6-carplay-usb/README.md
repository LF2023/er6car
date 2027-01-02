# er6-carplay-usb

2020 款荣威 ER6 的离线 Rust 2021 库和命令行工具。MIT 许可，仅用标准库。
16 字节小端帧头，单帧载荷上限 2 MiB。帧头校验失败后解码器永久拒收，在可信的新流起点重新创建。流结束调用 `finish()` 检查截断。

每次只传一个选项，成功向标准输出写一行 JSON。扫描失败和参数错误向标准错误写 JSON，退出码分别为 1 和 2。

- `--scan` 只读可信的 `/sys/bus/usb/devices`。仅对厂商 1314 读取产品 ID，只返回 1314:1520、1314:1521，按 ID 排序。T-Box、根集线器和华为／荣耀手机在厂商判断时排除。跳过缺失或无效属性，不读序列号或 MAC。
- `--plan-init` 仅生成计划。Open 按 7 个小端 u32 编码竖屏宽 960、高 1280、帧率 30、H.264 格式 5、最大包长 49152、iBoxVersion 2、phoneWorkMode 2。BoxSettings 暂按 0x19 和同组参数的 UTF-8 JSON 编码，无末尾 NUL，尚待实物确认。
- `--help` 列出选项，`--version` 输出包版本。

不打开 USB 设备节点、不占用接口、不发送初始化帧。VID/PID 仅用于筛选，不能证明设备身份。

## 离线 ARMv7 验证

在已安装 Rust ARMv7 标准库、交叉链接器、QEMU 和对应 sysroot 的 Linux / WSL 中执行。按本机路径调整 sysroot。

```sh
set -eu
target=armv7-unknown-linux-gnueabihf
export RUSTFLAGS="-D warnings"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L /usr/arm-linux-gnueabihf"
cargo test --offline --target "$target"
cargo build --offline --release --target "$target"
bin="target/$target/release/er6-carplay-usb"
for arg in --help --version --plan-init --scan; do
    qemu-arm -L /usr/arm-linux-gnueabihf "$bin" "$arg"
done
arm-linux-gnueabihf-readelf --version-info "$bin" | grep -oE 'GLIBC_[0-9.]+' | sort -Vu
```

核对最高 GLIBC 符号版本不超过 2.34。车机基础 glibc 2.21 需另行评估隔离运行时，勿替换系统库。QEMU 用户态扫描看到的是宿主 sysfs，不能验证车机 Linux 4.4.84、真实盒子或 HiCar 共存。
