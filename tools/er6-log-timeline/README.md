# er6-log-timeline

MIT · Rust 2021 · 仅用标准库。离线合并同一次启动、同一连接会话的 ER6 HiCar 诊断日志。输入只读，输出到标准输出，无网络或车机控制功能。

```sh
er6-log-timeline ./logs
er6-log-timeline --dir ./logs --format json
er6-log-timeline ./hellocar.log ./session.log ./consumer.log ./wired-ctl.log --json
er6-log-timeline --selftest
er6-log-timeline --help
er6-log-timeline --version
```

默认输出 Markdown，可用 `--format md` 显式指定。目录模式依次查找 `hellocar.log`、`consumer.log`、`session.log`、`wired-ctl.log`。缺失的日志会跳过，空目录也可生成报告。单个不存在的路径按目录处理，后缀为 `.log` 时按可选文件处理。用 `--dir` 可明确指定目录。成功返回 0，参数错误或读取失败返回 2。诊断异常本身不改变退出码。

## 如何读报告

- JSON 顶层的 `files_read` 是成功打开的文件数，`total_events` 是保留的事件行数。一行可有多个 `markers`。同一毫秒按上述来源次序、原始行号排序，其他文件以输入序号匿名显示。
- `clock=utc` 使用 Unix 毫秒。支持 ISO 8601、空格分隔日期时间、带时区的 journal 时间和英文月份 syslog。小数截断至毫秒，无时区按 UTC。无年份时取最靠近第一条完整日期的相邻年份。全程缺年份时用闰年 2000 作排序基准，标为 `yearless`，无法判断是否跨年。
- `[1234.567]` 表示相对秒，`ms=1234` 表示相对毫秒。首个完整日期时间后紧跟相对时间的记录用于对齐两种时钟。没有此类记录时，`relative` 在日历时间后单独排序。缺失或损坏的时间排在末尾，标为 `unknown`，JSON 时间为 null。不跨未对齐的时钟计算延迟。
- `handshake_durations_ms` 记录从 wired_tcp_accept 或 handshake_start 到首次明确认证成功、usb_connection 为 true 或 handshake_complete 的时间差。缺少起点时用 USB NCM 选择、biz=19 或 CCMP 作候选起点。新接入重置计时，认证失败、掉线或超时取消计时。仅出现 auth 或 HiChain 不代表认证成功。
- `anomalies` 按标记统计命中行。重复 RTSP 成功状态包括行内重复、未见 CSeq 前再次出现成功状态及同文件相邻响应重复 CSeq。结合 hisight、视频预卷、播放、管线重启和麦克风阶段判断先后关系。wwan0 上线或选中 USB NCM 后出现掉线、断开或超时，会标记中断。后续恢复行的 `duration_ms` 表示中断时长。usb0 事件单列。以上是排障线索，并发会话或缺失日志可能影响归因。

## 隐私与资源上限

`redact.rs` 只返回程序内固定标签。原文、任意文件名、MAC（包括 BlueZ 路径）、VIN、序列号、PIN、密码、PSK 和密钥内容均不复制到事件或报告。私钥 PEM 块整段跳过。CSeq 数值仅供本文件内比较。报告保留时间、来源、行号、诊断标签及统计信息，分享前仍需确认这些元数据是否适宜公开。

每行最多 65,536 字节（不含换行符 LF），超长行整行跳过并计入 `oversized_lines`。最多保留读取顺序中的前 32,768 条事件，超过时 `truncated=true`，此时排序和统计仅覆盖保留部分。建议按启动批次拆分输入。

## 离线构建与验证

在已安装 Rust 1.90、目标标准库、交叉链接器、ARM 硬浮点运行库及 QEMU 的 Linux 或 WSL 环境执行。测试只使用合成数据。

```sh
export RUSTFLAGS="-D warnings"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm-static -L /usr/arm-linux-gnueabihf"
cargo test --offline
cargo test --offline --target armv7-unknown-linux-gnueabihf
cargo build --offline --release --target armv7-unknown-linux-gnueabihf
qemu-arm-static -L /usr/arm-linux-gnueabihf target/armv7-unknown-linux-gnueabihf/release/er6-log-timeline --selftest
```

交付的 `build/er6-log-timeline` 是 Linux ARMv7 动态链接程序，需要兼容的 armhf 加载器和运行库。QEMU 结果不能证明实车兼容性。
