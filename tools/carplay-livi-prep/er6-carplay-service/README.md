# ER6 CarPlay 前台包装器

适用于只读根分区。要求可信、可写的 `/data/carplay` 已有可执行的
`er6-carplay-daemon` 和 `sysroot/ld-linux-armhf.so.3`，并支持
`sha256sum`、`mktemp`、`cmp` 和同目录硬链接（`ln -T`）。Shell 文件须保留 ASCII 和 LF。

在 Windows PowerShell 5.1 中离线运行以下命令。自测需要 Git for Windows。

```powershell
.\Test-Er6CarplayServiceOffline.ps1
.\Install-Er6CarplayService.ps1
.\Uninstall-Er6CarplayService.ps1
. .\CarplayService.Common.ps1
Invoke-CarplayService -Action check-mutex -Preview
```

默认仅预览。两个入口只有显式传入 `-ConfirmApply` 且未启用 `-DryRun` 才通过已有的受控 TCP sh 发送，默认端点为 `192.168.3.50:4445`，可用 `-CarIp`、`-Port` 指定。Common 的发送开关为 `-Preview:$false`。仅限可信隔离链路，超时后先核实现场状态。

安装只发布 `scripts/start-carplay.sh` 和 `scripts/check-mutex.sh`，已有内容不同即拒绝。不会启动服务或配置自启。手动运行 `/data/carplay/scripts/start-carplay.sh` 只以前台 `--dry-run` 模式执行，保留标准输出和错误。写入 PID 前后两次检查互斥条件，仅读取 HiCar 状态，投影锁存在即拒绝。离线模拟可覆盖 `CARPLAY_BASE`、`HELLOCAR_BASE`、`PROJ_LOCK`、`PROC_ROOT`、`SYSTEMCTL_BIN`。

卸载核对脚本摘要。有 `scripts/carplay.pid` 时须完整匹配加载器、参数和程序路径，发送 TERM 并确认退出后才清理。前台程序自行退出可能留下 PID 文件，无法核实时会拒绝卸载，需人工核实。保留二进制和 `logs/carplay.log`。离线模拟无法证明实车兼容性。
