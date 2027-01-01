# ER6 有线 USB 离线预研（MIT）

目标是判断 2020 款 ER6 能否通过 USB 主机端识别 Mate 30 Pro 并建立 CDC-NCM 网络接口。当前包含只读采集脚本、Windows TCP 客户端和独立的 Rust 2021 库。尚未连接车机，未实现 HiCar 应用层握手、认证、投屏或 USB 模式切换。

## 下次停车预检

停车后先由车主分别确认空口采集和插手机采集。只在可信隔离网络使用，先核实目标 IP、端口和已有的明文 TCP shell，客户端不验证对端身份。脚本只读 sysfs、模块清单、接口和内核日志，不加载驱动、不改网络、不向车机保存文件。插线本身可能触发充电、枚举、系统自动绑定或手机授权提示。遇异常停止采集并拔线，核对接口恢复情况。没有车机配置变更需要备份或回滚。电脑端输出文件会覆盖同名文件，已有记录先另存。

在本目录打开 Windows PowerShell 5.1。核对脚本后，先保持手机未接入，运行第一条。再用数据线接入 Mate 30 Pro，待枚举稳定后运行第二条。两次都保留其他 USB 设备原状。

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\Run-Er6UsbPreflight.ps1 -OutFile .\unplugged.txt
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\scripts\Run-Er6UsbPreflight.ps1 -OutFile .\mate30.txt
```

上例仅对单次进程放行未签名脚本。默认目标为 `192.168.3.50:4445`，可在脚本名之后指定 `-CarIp 192.168.3.50 -Port 4445`。省略 `-OutFile` 只打印。客户端以 LF 发送脚本，等待独立的 `__END__` 行，超时预算 30 秒。连接中断或超时不能据此判定缺驱动。

## 对照两份输出

- `USB_HOST_DEVICES` 统计可读 VID/PID 的非根集线器设备，包括内部设备和外接集线器。结合新出现的端口路径、VID/PID、速率和角色信息判断枚举情况。
- `CDC_NCM_DRIVER` 按证据优先级显示 registered（USB 驱动已注册）、present（sysfs 模块可见）、builtin（内建清单）、on_disk（当前内核模块文件）、indexed（依赖索引）或 unknown。无法读取清单时可能漏报。注册状态不能证明已绑定这部手机。
- `USB_NET_IFACES` 列出 usb 前缀和可识别的 USB 网卡候选，含未起链路的接口。结合新增接口、carrier=1、operstate 和最近 40 行相关脱敏日志检查。脚本不读取 serial 属性，丢弃带序列号标记的行，遮盖常见 MAC。日志和产品描述仍可能有其他设备信息，分享前人工复核。

仍需实车确认端口角色、手机实际提供的 USB 功能、驱动绑定、链路和协商参数。即使出现新网卡，也需要后续独立验证 HiCar 协议与显示能力。

## Rust 库

`usb-ncm-proto` 仅使用 std，无外部依赖。可在已装好工具链的 Linux 环境离线测试。进入该子目录后运行 `rustc --edition=2021 -D warnings --test src/lib.rs -o ./ncm-tests`，再运行 `./ncm-tests`。共 15 个测试，其中 3 个 sysfs 测试仅在 Unix 编译，使用独立临时目录并自动清理。测试二进制用完后可删除。

- `sysfs::discover_usb_net_in` 接受 /sys/class/net 和 /sys/bus/usb/devices 或模拟目录。按 device 链接匹配 USB 设备，跳过缺失或无效属性。
- `ntb::encode` 和 `ntb::parse` 处理单个完整 NTH16 块，编码单表、解析支持链表，NCM1 包含 CRC-32。当前要求表和帧首偏移均为 4 的倍数，块长与输入相等，不处理其他协商余数或 NTB32。`pad_avoid_zlp` 返回建议传输总长度，不直接改包。若填充计入块内，调用方须同步块长并检查协商上限。
- `link::WiredLinkMachine` 由调用方提供单调毫秒时间和载波采样。稳定后进入 LinkUp，实际监听成功才调用 listening，随后才接受 peer_ready。失败后固定退避，掉线或拔出清除状态。调用方负责关闭旧连接及丢弃过期事件。

库未绑定实际 USB 端点或 socket，未验证车机 ARMv7 运行环境、glibc 兼容性或控制器 ZLP 行为。
