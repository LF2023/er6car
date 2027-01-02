# er6-cockpit-hud

面向 2020 荣威 ER6（Linux 4.4.84、ARMv7）的本地投屏仪表。Rust 2021，仅用标准库，MIT。只读文件，不连接车机服务、不写锁、不操作网卡。

```sh
er6-cockpit-hud --root ./fixture --snapshot
er6-cockpit-hud --listen 127.0.0.1:8787 --root ./fixture
```

默认根目录为 `/`。打开 `http://127.0.0.1:8787/`，内嵌页面每 2 秒读取 `/api/status`。另有 `/api/events` 和 `/api/health`。仅支持 GET，每连接一次请求，头部上限 4096 字节，读取期限 2 秒。无认证、无 TLS，建议保持回环监听。

## 数据和隐私

以下路径均相对于根目录，离线测试请使用可信目录。实际车端路径和日志格式尚待核对。

- 依次查找 `tmp/hellocar.log`、`var/log/hellocar.log`、`hellocar.log`。读取末尾 128 KiB，按事件取最近值。示例字段为 `transport_selected=wifi`、`wired_tcp_accept`、`media_live`、`bridge_stats fps=30 kbps=4500`、`mic_phase=Ready`。小数取整数部分，超过五位的指标置空。历史事件不代表连接仍然存活。
- `trusted_peers` 依次查找于 `var/lib/hellocar`、`etc/hellocar`、`tmp/hellocar`、`tmp`、根目录。目录只数条目，普通文件按字节统计非空非注释行，不解析地址。超过 1 MiB 的文件按不可用处理。
- 只读 `sys/class/net/wwan0/{operstate,carrier}`，忽略 usb0。检查 `tmp/er6-projection.lock` 文件或锁目录下的 `owner`。无锁显示 Idle，有锁但无法辨认显示 Unknown。
- 事件接口按原顺序返回最后 40 行的白名单摘要，未知行替换成 `[redacted]`。不透传原文、MAC、BSSID、配网口令、密钥、六位 PIN、VIN、USB 序列号或请求参数。缺失数据使用 unknown、null、false 或零计数。

## ARMv7 离线验证

在已配置交叉链接器及目标 sysroot 的构建机上运行。选择与车端 ABI 匹配的 armhf sysroot，核对产物所需的 glibc 符号版本不超过 GLIBC_2.34。

```sh
RUSTFLAGS="-D warnings" cargo test --offline
RUSTFLAGS="-D warnings" cargo build --offline --release --target armv7-unknown-linux-gnueabihf
qemu-arm -L /usr/arm-linux-gnueabihf target/armv7-unknown-linux-gnueabihf/release/er6-cockpit-hud --root ./fixture --snapshot
```

去掉 `--snapshot` 可在 QEMU 下启动回环服务。模拟结果不能证明实车兼容。
