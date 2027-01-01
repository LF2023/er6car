# er6-usb-ncm-daemon

ER6 有线 HiCar 与无线共存的第二阶段原型。Rust 2021，仅用标准库，MIT 许可。提供事件仲裁、AOA 请求规划和 Linux sysfs 只读扫描。没有常驻循环、音视频传输或 USB 控制请求执行器。

## 离线使用

```sh
RUSTFLAGS="-D warnings" cargo test --offline
cargo run --offline -- --check-once
cargo run --offline -- --plan-aoa
cargo run --offline -- --plan-aoa ER6 HiCar
```

`--check-once` 输出一次 JSON。根目录不可用时返回失败，单个设备消失或缺少必要属性时跳过，无法读取 carrier 时输出 null。测试用 `poll_wired_net(root)` 将 /sys 换成临时目录。另支持 `--help` 和 `--version`。

## 共存规则

- 调用方用 USB 物理端口名（如 2-3）关联插拔和网卡，向 `TransportArbiter::handle` 传入单调毫秒时间，按顺序执行返回动作。无线启动前须通过 WirelessRequested 仲裁，停止动作完成前不得启动另一路音视频。
- Idle 接受首个华为设备后进入 WiredNegotiating。同端口的 cdc_ncm 同时满足 carrier=1、operstate=up 才暂停无线广播并进入 WiredActive。cdc_ether 和 rndis_host 仅报告状态。
- WirelessActive 时默认只充电，断开后再协商。`TransportArbiter::new(true)` 请求提前停止无线，仍须等 WirelessDisconnected 确认。
- 有线拔出立即回到 Idle，先停止有线再恢复无线广播。链路掉线也恢复广播。调用方应将协商超时或网卡消失报告为 SetupFailed，物理拔出报告为 Unplug。
- 连续第二次失败进入 FaultCooldown，按 1、2、4、8、16、30 秒退避，之后保持 30 秒。到期发送 Tick 重试。冷却期间仍可启动无线，有线成功或拔出清零。

## 安全边界

只接受 VID 12d1，排除 usb0 和 T-Box 端口 5-1。扫描只读取设备关联、驱动、idVendor、operstate、carrier 和 mtu，不读 MAC 或序列号。无 ioctl、网络配置写入或实车操作。

`--plan-aoa` 仅预览。默认省略 SEND_STRING，可按索引 0–5 传入连续字符串，每项含末尾 NUL 最多 64 字节，预览会显示载荷，请勿传入敏感数据。库的 `after_protocol` 要求 GET_PROTOCOL 恰好返回两个字节且小端值至少为 1。AOA 启动不能保证手机提供 NCM，也不能证明 HiCar 投屏可用。
