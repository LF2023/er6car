# ER6 有线 HiCar 控制器服务包

2020 荣威 ER6 的根分区 `/` 只读。默认 `ForegroundWatch` 在可写的 `/data/hellocar/scripts/start-wired-ctl.sh` 安装前台启动器，不改挂载、不自动启动、不设开机自启。两个入口默认只在本机打印计划，`-DryRun` 优先于 `-ConfirmApply`。

```powershell
.\Install-Er6WiredService.ps1
.\Uninstall-Er6WiredService.ps1
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\Test-Er6WiredServiceOffline.ps1
```

实车操作前由车主逐项确认目标、USB 切换影响、原接口地址和路由备份、断开与恢复方案。确认后才给对应入口加 `-ConfirmApply`。直连参数默认 `-CarIp 192.168.3.50 -Port 4445`，要求可信隔离网络中已有明文 TCP sh 会话入口，无认证或加密。目标需有可执行的控制器和 Debian 12 加载器、sha256sum、mktemp 和硬链接支持。已有同名文件须与本包 SHA-256 一致，否则停止并保留原件。

确认 hellocar 已监听且没有其他控制器实例后，车端手动执行 `/data/hellocar/scripts/start-wired-ctl.sh`。启动即使用 `--watch --apply`，可能切换手机 USB 模式并配置 NCM 地址。前台输出到终端。卸载会核验启动器及 PID 对应的完整参数，发送 TERM 并等待退出，随后删除 PID 文件和启动器。手动退出后 PID 文件可能保留，重新启动前先卸载再安装。PID 冲突或超时须人工核查。卸载保留二进制与日志，网络地址需断开手机后按备份恢复。

仅在根分区和 `/etc/systemd/system` 已可写时，安装和卸载都可指定 `-Mode Systemd`。只读时该模式拒绝操作。安装静态 unit 后仅重载 unit 定义。另行确认后可用 `systemctl start er6-wired-ctl.service` 启动，日志追加至 `/data/hellocar/logs/wired-ctl.log`。Wants 可能拉起未运行的 hellocar-daily，包内不修改或重启它，不操作 OTA 或 v26-before-p1。两种模式切换前先卸载原模式。

离线测试使用 Windows PowerShell 5.1，安装 Git for Windows 时附加 sh 模拟，使用模拟 systemctl 和信号。未覆盖车端通信、真实 systemd、USB 或网络行为。连接中断时先核对目标文件、临时文件和 `/data/hellocar/.ops-lock` 归属，勿盲目重试。

MIT License.
