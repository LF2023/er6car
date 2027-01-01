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
