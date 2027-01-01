# er6-usb-probe

MIT · Rust 2021 · 仅用标准库和 Linux usbfs ABI，无第三方依赖。

`er6-usb-probe` 或 `er6-usb-probe --scan` 仅读取 USB sysfs，列出华为设备、接口和非保护设备的 USB 网卡，排除 usb0。跳过无法解析的条目。仅读取保护设备的 VID、PID、总线号和设备号，不遍历其接口。不读取 serial 或网卡地址属性，不打印传输缓冲区。

```sh
er6-usb-probe --trigger --dry-run --bus 2 --dev 3
```

地址仅为示例，以当次扫描为准。仅有一台华为设备时可同时省略两项。预演不打开 usbfs。用 `--help` 查看字段。十六进制可带 0x，载荷最多 512 字节，IN 请求以载荷长度指定接收长度。超时必须大于零。

**实车边界**　仅允许 12d1，拒绝 05c6（含 T-Box）、1d6b 和所有其他厂商。实发前重新扫描并核对同一文件描述符的设备描述符。请保持接线稳定，VID/PID 无法区分同型号设备。去掉 `--dry-run` 会尝试一次控制传输，不重试。默认 40/34 的设备行为未验证，可能导致手机切换模式或断连。实车操作前须由车主确认参数、影响、备份和恢复方案。

## 离线 ARMv7 单元测试

在项目根目录的 WSL 中执行。需预装 Rust ARMv7 标准库、交叉链接器、QEMU 和匹配的 armhf sysroot，按实际位置调整路径。测试夹具在项目内创建并自动清理，无需 USB 设备。

```sh
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L /usr/arm-linux-gnueabihf"
RUSTFLAGS="-D warnings" cargo test --offline --target armv7-unknown-linux-gnueabihf
```

模拟测试不验证实车行为或目标机 glibc 兼容性。
