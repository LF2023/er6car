# er6-wired-watchdog

面向 2020 款荣威 ER6（ARMv7，Linux 4.4.84）的独立看门狗。Rust 2021，仅用标准库，MIT。默认每秒只读采样并逐行输出 JSON。内存保留最近 128 条计划，日志不包含路径、标识符或地址。

```sh
er6-wired-watchdog --once
er6-wired-watchdog --simulate
er6-wired-watchdog --net-root ./fixture/net --once
```

## 状态和会话约定

- 无链路或采样失败进入 `WirelessOnly`。只读 `wwan0` 的 operstate、carrier、rx_bytes、tx_bytes、rx_errors，后三项在 statistics 下。首个在线样本建立基线，正常为 `WiredHealthy`。
- 会话程序每秒原子更新 `/run/er6-media-live`，播放写 1，明确无媒体写 0。缺失、无效或超过 2 秒视为未知。仅在 up、carrier=1、明确无媒体且 RX 不增长时累计停滞。出现停滞或 RX 错误增长进入 `WiredDegraded`。
- 连续 3 个停滞间隔，或 30 秒内观察到 3 次 carrier 从 1 变 0，进入 `WiredStalledFallback`。随后 60 秒为 `Cooldown`，不重复操作。持续停滞需观察到 RX 增长或媒体恢复才重新允许触发。
- `--once` 仅采一次，无法独立判断连续停滞。`--simulate` 输出内置序列的 JSON 数组。模拟和自定义根目录均强制只读。`--dry-run` 在任意位置均覆盖 `--apply`。

## 执行与恢复

仅显式 `--apply` 会向标准输出另发一行 `{"request":"TriggerWirelessFallback"}`。上层需监听 request 并切回无线，恢复有线也由上层决定。普通 action 日志仅表示计划。没有接收端时不会实际切换。

默认不改地址。仅 Linux 下同时指定 `--apply --flush-on-stall` 且 RX 持续停滞时，在发出请求后调用 `/sbin/ip`，先用 address save 独占新建 `/run/er6-wwan0.addr`（0600），再清理 wwan0 的 global IPv4 地址。备份存在、保存失败或工具不支持时停止，禁止清理。抖动只请求无线回退。只允许精确的 wwan0，拒绝 usb0（T-Box）、lo、eth0、wlan0 和其他接口。不读取 MAC 或 USB 序列号，不操作 hellocar-daily.service 和 v26-before-p1。

清理会中断有线连接。实车操作前须车主逐项确认操作、影响及恢复条件。恢复前停止看门狗，确认备份有效、接口索引未变且地址未被重新分配，用 `/sbin/ip -4 address restore < /run/er6-wwan0.addr` 恢复并检查地址、路由和会话。备份仅含地址信息，不能恢复独立路由或会话，重启可能丢失。

## ARMv7 离线测试

在已安装目标标准库、交叉链接器和 QEMU 的 WSL 中执行。将 sysroot 换成实际含 GLIBC_2.34 的 ARM 硬浮点运行库目录。

```sh
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L /usr/arm-linux-gnueabihf"
export RUSTFLAGS="-D warnings"
cargo test --offline --target armv7-unknown-linux-gnueabihf
cargo run --offline --target armv7-unknown-linux-gnueabihf -- --simulate
```

QEMU 用户态测试无法确认实车内核、运行库、无线接收端或地址恢复兼容性。
