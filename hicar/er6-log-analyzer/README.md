# ER6 HiCar 离线日志检查

MIT，Rust 2021，仅用标准库。将同一次实车测试的 `consumer.log`、`hellocar.log`、`audio.log` 放在同一目录，直接传目录路径。单个文件缺失会跳过，目录不存在或读取失败返回 2。生成报告返回 0，自动化请检查 JSON 的 `verdict`。

```sh
er6-log-analyzer /data/hellocar/logs
er6-log-analyzer ./v26 --json
er6-log-analyzer --help
er6-log-analyzer --version
```

- **FAIL** 表示出现视频错误或管线阻塞重启。
- **WARN** 包括播放欠载、混音延迟、丢包、回退、蓝牙重连失败、暂存数据丢弃、隐私提示、超长行或缺少可用指标。
- **PASS** 表示已读取的指标未见上述异常。缺失字段以 `-` 或 JSON `null` 显示，不能据此确认实车全部功能正常。

播放欠载小于 500 ms 才统计最小值和最大值。其余按暂停间隙单列。事件累计整个文件，桥接指标取最后一条含有效数据的 `bridge_stats`，音频参数从最近一次 `started audio` 起计算。路由取最后一组完整值。

报告只展示白名单命令片段、代际标识和数值，不回显原始日志。每行达到 64 KiB 时跳过指标解析，仍扫描隐私信息。`privacy_redaction_warnings` 按疑含冒号分隔 MAC 或 17 位 VIN 的行数计数，可能误报或漏报。分享原始日志前仍需人工脱敏。

## 离线验证

在 WSL 的项目根目录执行，预先备好 Rust、ARMv7 标准库、交叉链接器、ARM 硬浮点运行库和 QEMU。以下命令不下载依赖。

```sh
cd /mnt/c/WebDAV/ER6-AliOS/er6-log-analyzer
export RUSTFLAGS="-D warnings"
cargo test --offline
cargo build --offline --release
./target/release/er6-log-analyzer ./v26 --json

export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L /usr/arm-linux-gnueabihf"
cargo test --offline --target armv7-unknown-linux-gnueabihf
cargo build --offline --release --target armv7-unknown-linux-gnueabihf
qemu-arm -L /usr/arm-linux-gnueabihf target/armv7-unknown-linux-gnueabihf/release/er6-log-analyzer ./v26 --json
```

将 `./v26` 替换为实际归档目录。QEMU 只验证 ARMv7 程序运行，实车表现需结合对应测试记录判断。
