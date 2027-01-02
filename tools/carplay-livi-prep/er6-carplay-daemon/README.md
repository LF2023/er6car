# er6-carplay-daemon

2020 荣威 ER6 的离线投屏引擎与模拟 CLI。目标为 Linux 4.4.84 ARMv7，MIT，Rust 2021，仅使用 std。文件锁需要 Rust 1.89 或更新版本。库和 CLI 均禁止 unsafe。

## 架构与状态

```text
Idle → Probing → Handshaking → Streaming
         ↑                         ↓
         └────── Reconnecting ←────┘
HiCarBusyBackoff → Probing
任一非终态 → Shutdown
```

- `state.rs` 的 EDGES 列出全部合法边。探测或握手失败、断连、连续 6 秒未收到心跳都会进入重连。HiCar 占用时进入退避。重试从 250 ms 开始翻倍，确定性抖动 0～100 ms，总延迟上限 30 秒。保存最近 64 次状态变化。
- `pipeline.rs` 由调用方传入单调毫秒数，每步最多处理一帧、一个 480 样本音频块和 8 次触控。MockBackend 实现传输、显示、音频和输入四个接口。坏帧丢弃，音频欠载计数，触控扣除顶部留白。
- `config.rs` 固定 960×1280、30 fps，上下默认各留 80 像素，默认每秒检查心跳。仅允许 dry-run。
- `arbiter.rs` 通过 Engine::with_lock() 显式启用。默认路径为 `/tmp/er6-projection.lock`，可指定可信目录里的 .lock 文件。原子新建并持有文件锁，识别 HiCar PID、CarPlay PID 或纯数字 PID。Linux 仅在同一 PID 命名空间、/proc 可见且 PID 缺失时回收。记录不明时保留，退出时核对文件身份和内容后释放。

## 边界

CLI 全程使用内存，不创建系统锁。互斥依赖双方遵守同一锁协议，无法发现未登记的 HiCar。模拟帧头 ER6F 仅供测试。没有 USB、真实协议、硬件输出或服务管理操作，不访问车机备份。QEMU 结果不能证明实车兼容。

## ARMv7 离线验证

预先安装 Rust ARMv7 目标、交叉链接器和 qemu-arm。将 SYSROOT 指向带有 ARM 动态加载器及 glibc 2.34 的匹配根目录，链接时也需使用匹配工具链。

```sh
export SYSROOT=/usr/arm-linux-gnueabihf
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L $SYSROOT"
export RUSTFLAGS="-D warnings"
target=armv7-unknown-linux-gnueabihf
cargo test --offline --target "$target" --lib --bins
cargo run --offline --target "$target" -- --simulate-session
cargo run --offline --target "$target" -- --simulate-faults
```

两种模拟各输出一行 JSON，包含计数和状态轨迹。正常场景预期 118 帧、12 次触控。故障场景预期坏帧、欠载、断连、超时、HiCar 占用各一次，共进入 Streaming 四次。两者均在模拟时间 12000 ms 结束于 Shutdown。可用 `--help` 和 `--version` 查看用法及版本。
