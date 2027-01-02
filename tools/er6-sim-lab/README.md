# er6-sim-lab

MIT · Rust 2021 · 仅使用标准库。离线模拟 p2.8-candidate 场景，只绑定 IPv4 回环随机端口，无需外部服务。仅使用 02:00:00:00:00:01 至 03 三个合成地址。

- `--selftest` 在一条 TCP 连接上运行 32 轮，每轮按脚本执行 7 次探测或选择。两台受信手机按 Mate 30 → Mate 80 → Mate 30 切换，第三台两次被拒。每次选中后依次模拟建链、有线认证端口、USB 身份、媒体端口和麦克风协商。
- Mate 30 使用四步流程。Mate 80 使用重复状态行和三步流程，首步由 SET_PARAMETER 触发 OPTIONS，收到 AudioParameter 即就绪。之后每秒一个模拟媒体事件，控制通道静默 9 秒，使用虚拟时间。
- `--dump-vectors` 输出合成身份、字段序列、本地帧、RTSP/DMSDP 原文和畸形样本。另支持 `--help`、`--version`。每次输出一行 JSON，退出码 0 成功、1 自检失败、2 参数错误。

## 线格式边界

授权脚本将 uint、TLV 和外层编码委托给独立 codec。向量中的 link_tlv、request_uints、reply_uints 可供该 codec 重编码。通道 6 的业务 19 返回 32003，业务 20 返回 32001，均回显请求字段。USB 响应采用脚本解包后的 operation/data 对象，校验器只接受指定合成身份和字段。

`local-v1` 的 hex 仅用于本地回归。帧头为 kind、flags 各一字节和大端 u16 负载长度，帧上限 256 字节。TLV 标签和长度各一字节，端口为大端 u16，其余整数为 u8。TCP 另加大端 u16 记录长度（1–4096）。未验证与候选程序二进制互通，不涉及真实认证、音频、手机或车机。

## WSL / ARMv7 冒烟

预装 Rust ARMv7 目标、交叉链接器和 QEMU。构建时使用目标 glibc 2.34 对应的工具链与 sysroot，运行时将路径换成匹配的 ARM 根目录。QEMU 的 -L 只选择运行库。

```sh
export RUSTFLAGS="-D warnings"
cargo test --offline
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
cargo build --offline --release --target armv7-unknown-linux-gnueabihf
qemu-arm -L /usr/arm-linux-gnueabihf target/armv7-unknown-linux-gnueabihf/release/er6-sim-lab --selftest
```
