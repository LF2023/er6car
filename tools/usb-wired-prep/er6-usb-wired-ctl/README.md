# er6-usb-wired-ctl

ER6 Linux ARMv7 有线 NCM 热插拔工具。Rust 2021，MIT，仅用标准库，支持离线构建。目标系统需提供 sysfs、usbfs 和系统目录中的 `ifconfig`。

```sh
RUSTFLAGS="-D warnings" cargo test --offline
RUSTFLAGS="-D warnings" cargo build --release --offline --target armv7-unknown-linux-gnueabihf

er6-usb-wired-ctl
er6-usb-wired-ctl --watch --dry-run --interval-ms 1000
er6-usb-wired-ctl --help
```

默认 `--once --dry-run` 只扫描一轮并输出 JSON，不读取蓝牙地址、打开 USB 设备节点或运行 ifconfig。持续观察用 `--watch`，SIGINT 或 SIGTERM 退出。预演不会使手机切换模式。

## 与 hellocar p2.8-candidate 配合

先启动 hellocar 并确认监听。工具不启动、停止或修改 hellocar。显式 `--port N` 优先，否则从 `--hellocar-log`（默认 `/data/hellocar/logs/hellocar.log`）末尾 64 KiB 找最近有效的单行 `listeners_bound` 记录及数字 `base_port`，缺失时用 4005。日志可能包含上次启动的记录。

实车操作前由车主确认目标手机、原接口地址及路由备份、断开和恢复方案。确认后仅运行一个实例，使用具备目标 USB 读写和网络配置权限的账号。

```sh
er6-usb-wired-ctl --watch --apply
```

默认模型 `00041400`、名称 `ER6Car`，可用 `--model-id` 和 `--name` 指定。仅发送前从 `--bt-mac-file`（默认 `/sys/class/bluetooth/hci0/address`）读取六组冒号分隔的十六进制字节。默认报文 99 字节。地址固定为 `--ip 192.168.66.100`。

## 安全边界

- 只允许 VID `12d1`、`339b`。排除 `5-1` 及其下级、`05c6`、`1d6b` 和 `usb0`。扫描不读取序列号或网卡地址，状态不输出蓝牙地址、摘要或报文。只使用可信的本地文件路径。
- 每次执行前重查 sysfs。发送前在同一 USB 文件描述符读取 12 字节，核对设备描述符、VID 和 PID。每个进程内同一连续在场的总线号和设备号最多调用一次控制传输。拔出后清除状态，换设备号或重启进程会重新判定。避免循环调用 `--once --apply`。
- 默认等待 15 秒（`--ncm-wait-secs` 可调），超时只报告一次，继续识别迟到的接口。仅发送前准备失败或网络配置失败可在 5、10 秒后各重试一次。单轮模式不会等待或重试。
- 仅对归属该手机且驱动为 `cdc_ncm` 的接口执行 `ifconfig <iface> 192.168.66.100 netmask 255.255.255.0 up`，优先 `wwan0`。接口复核与外部命令之间仍有竞态，配置期间避免拔插或重命名。退出不自动还原地址，必要时停止工具、断开手机并按备份恢复。
- JSON 中的 `ok` 仅表示控制传输返回完整长度或 ifconfig 成功退出。连接验收还需核对实际接口、地址及 hellocar 的新会话。
