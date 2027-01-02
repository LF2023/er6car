# ER6 运维工具

在 Windows PowerShell 5.1 中进入工具目录。默认车机为 `192.168.3.50:4445`，路由器为 `192.168.3.250`。4445 是明文 root Shell，仅限可信隔离网络。通用 Shell 会原样执行输入并返回未脱敏文本，请勿直接保存其诊断输出。

```powershell
Set-Location 'C:\WebDAV\ER6-AliOS\er6-ops'
.\Test-Er6OpsOffline.ps1
$candidate = 'C:\WebDAV\ER6-AliOS\p2.6-candidate'
.\Deploy-Er6Candidate.ps1 -CandidateDir $candidate
.\Restore-Er6V26.ps1
```

自测只使用本机回环。上面两条运维命令只预演，部署预演需要本地 `build\hellocar` 和 `build\hicar-consumer`。核对计划和 SHA-256 后再决定是否上车。

## 只读状态

经车主确认后执行。省略 `-OutFile` 只显示结果。日志取脚本列出的可读路径中修改时间最新的同名文件，计数按该文件的匹配行统计。`unavailable` 表示未取得数据。

```powershell
.\Get-Er6Status.ps1 -OutFile .\er6-status.txt
```

状态报告包含 `TRUSTED_PEERS_COUNT`（按行计数，文件不存在为 0）和 `wwan0=present/missing`。网卡存在不代表已联网。三个 Asp 控件先用 `cget`，失败再用 `sget`，保留 Balance 和 Fader 旧名称。屏幕和文件输出均脱敏，不列出白名单地址。

## 双手机白名单

**不带参数会连接车机做只读检查。** 只返回条目数、两个来源文件和禁用备份是否存在。以下命令均可离线预演，`-DryRun` 优先于 `-ConfirmApply`。

```powershell
.\Manage-Er6TrustedPeers.ps1 -DryRun
.\Manage-Er6TrustedPeers.ps1 -Action RebuildFromBackups
.\Manage-Er6TrustedPeers.ps1 -Action Disable
.\Manage-Er6TrustedPeers.ps1 -Action Restore
```

停车并逐项取得车主确认后，给选定的写操作加 `-ConfirmApply`。操作范围为 `/data/hellocar/state`，不重启服务。

- `RebuildFromBackups` 要求 `last_peer.mate30.bak` 与 `last_peer` 各含一个 MAC（冒号、短横线或连续十六进制）。按此顺序去重，以 600 权限原子替换 `trusted_peers`。原名单不会自动另存，需保留时先禁用并确认备份存在。
- `Disable` 将名单改名为 `trusted_peers.disabled.bak`，回到单手机模式。`Restore` 反向移动。两者均设为 600，目标已存在时拒绝覆盖。恢复前如有新名单，需先另行妥善保存并移开。

## 单独部署有线控制工具

```powershell
.\Deploy-Er6WiredCtl.ps1 -BinaryPath .\build\er6-usb-wired-ctl
```

默认仅本地预演，也可显式加 `-DryRun`。请使用来源可信的 ARMv7 文件并核对预演 SHA-256。脚本仅检查小端 ELF32 ARM 文件头，无法据此确认 ARMv7 指令集或运行兼容性。经车主确认后加 `-ConfirmApply`。沿用下方 OpenSSH 和临时 uhttpd 要求，默认路由器为 `192.168.3.250:18888`，不要与候选部署并行。

下载解压并核对 SHA-256 后，将不同内容的旧版备份到 `/data/hellocar/backups/er6-usb-wired-ctl.bak`（覆盖上一次备份），校验备份后原子替换 `/data/hellocar/er6-usb-wired-ctl`，再查哈希和可执行位。不会启动工具、操作投屏程序、服务或 v26 备份。结果不明时先核对目标和备份哈希。回退需另行确认并用已核实的旧版恢复，首次安装无旧版可恢复。

离线自测覆盖全部脚本 AST、回环响应与脱敏、白名单只读请求和写入预演、部署文件头与哈希计划，以及预演期间禁止联网的检查。实车权限、路由器传输、配对和 USB 功能需单独验证。

## 部署 p2.6 或恢复 v26

停车并保持供电稳定，逐项取得车主确认。两种操作都会中断投屏和音频。先确认 `/data/hellocar/backups/v26-before-p1/` 中两个文件均存在且可信。工具不会创建或覆盖此备份。回滚目标固定为 v26，可能与当前版本不同。

部署要求 Windows OpenSSH 支持 `scp -O`，已核实路由器主机密钥并可免交互登录 root。确保本机和路由器暂存目录未被占用。部署期间所有可达路由器 TCP 18888 的设备均可下载候选文件。工具在退出时尝试停止本次 uhttpd 并清理暂存目录。

```powershell
.\Deploy-Er6Candidate.ps1 -CandidateDir 'C:\WebDAV\ER6-AliOS\p2.6-candidate' -ConfirmApply
.\Get-Er6Status.ps1
```

部署先校验两个文件，再停服务逐个原子重命名。启动失败或 3 秒后未达到 active 会尝试恢复 v26。断电、连接中断或两次替换之间发生故障可能留下不完整状态。结果不明时先检查服务、文件哈希及暂存目录，确认无操作在进行后再处理遗留锁。需要手动恢复时单独执行以下命令。

```powershell
.\Restore-Er6V26.ps1 -ConfirmRestore
.\Get-Er6Status.ps1
```

恢复成功要求服务 active、`/run/hellocar/media.sock` 为套接字、两个文件 SHA-256 与备份一致。投屏和声音仍需实车确认。
