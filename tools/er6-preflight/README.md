# er6-preflight

MIT，Rust 2021，无依赖。体检不执行外部命令，不联网，只读目标。默认根为 `/`，默认输出单行 JSON。退出码 0 表示 PASS 或仅 WARN，1 表示至少一项 FAIL，2 表示参数、根目录、显式快照或输出 I/O 错误。

| 检查 | 判定 |
| --- | --- |
| root_ro | 根挂载明确 ro 才 PASS，rw 或无法确认 WARN |
| v26_backup | v26-before-p1 下 SHA256SUMS.txt 或小写清单非空且逐项匹配才 PASS，缺失、链接、越界或不匹配 FAIL |
| data_space | /data 可用量低于 256 MiB 为 FAIL，256 至不足 512 为 WARN，其余 PASS。无有效快照 WARN，需外层只读采集带单位表头的 df -k 或 df -m |
| locks | 三处操作锁均无 PASS，有锁、链接或无法判断 WARN。仅汇总类型和行数或条目数 |
| net_isolation | 核对 wwan0、usb0、默认路由及 T-Box。任一接口承载默认路由 FAIL，信息缺失、接口异常或 usb0 启用 WARN，其余 PASS |
| hellocar_daily | 缺失、无有效 [Service] 和 ExecStart 或运行状态 failed 为 FAIL，active 为 PASS，其他或未知 WARN。仅检查结构，不能证明文件未被篡改 |
| alsa_asp | 找到 Asp Primary-* 为 PASS，完整非空输入中未找到为 FAIL，信息不足 WARN |

```sh
export RUSTFLAGS="-D warnings"
cargo test --offline
cargo build --offline --release
target/release/er6-preflight --root ./fixture --json
target/release/er6-preflight --root ./fixture --min-data-mb 256 --warn-data-mb 512 \
  --df-snapshot df.txt --hellocar-state state.txt --alsa-snapshot alsa.txt
```

伪根须预先备好。相对快照路径从根解析，绝对路径须位于根内。拒绝 `..` 和符号链接，Linux 依赖已挂载的 procfs 固定文件描述符。真实系统的 proc、sysfs 入口若为链接会告警。文本上限 4 MiB，备份按流计算。快照默认查找 proc/er6-df、var/lib/er6-preflight/df.txt，run/systemd/er6-hellocar-state（active 或 ActiveState=active），以及 proc/asound/{cards,pcm} 和 etc/asound.state。

### ARMv7 离线验证

预装目标、交叉工具链与 QEMU 后，在可写的开发目录运行。仅 `--selftest` 在工作目录独占创建临时目录和空探针，退出时清理，不接受目标参数。其七项结果来自内存夹具，不能代表实车。

```sh
export RUSTFLAGS="-D warnings"
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm-static -L /nonexistent /usr/arm-linux-gnueabihf/lib/ld-linux-armhf.so.3 --library-path /usr/arm-linux-gnueabihf/lib"
cargo test --offline --target armv7-unknown-linux-gnueabihf
cargo build --offline --release --target armv7-unknown-linux-gnueabihf
bin=target/armv7-unknown-linux-gnueabihf/release/er6-preflight
$CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER "$bin" --selftest
arm-linux-gnueabihf-readelf -V "$bin" | grep 'Name: GLIBC_'
```

显式加载 ARM 动态库可避免 QEMU 将根目录映射到交叉工具链目录。
