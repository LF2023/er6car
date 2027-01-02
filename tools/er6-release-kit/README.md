# ER6 发布前检查

在 Windows PowerShell 5.1 中进入本目录运行。工具仅检查本地文件，不连接车辆或网络，也不执行 Git 操作。适用于同步到 GitHub 的 LF2023/er6car、LF2023/er6-private 和 Gitee 的 lf5949/er6car 前自查。

~~~powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\Test-Er6ReleaseKitOffline.ps1
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\Test-Er6PrivacyGate.ps1
if ($LASTEXITCODE -eq 0) {
    powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\New-Er6ReleaseManifest.ps1
}
~~~

**隐私检查** 默认扫描上级目录中的以下 20 个目录。

- p2.8-candidate、p2.8-e2e-suite、usb-wired-prep、carplay-livi-prep
- er6-ops、er6-diag-bundle、er6-release-kit、er6-docs-site
- er6-hud-viewer、er6-log-analyzer、er6-sim-lab、er6-audio-lab
- er6-cockpit-hud、er6-log-timeline、er6-usb-bench、er6-verify-all
- er6-h264-probe、er6-sw-keys、er6-preflight、er6-field-kit

可在 PowerShell 中用 `.\Test-Er6PrivacyGate.ps1 -Paths '.', '..\er6-ops'` 指定多个文件或目录。

跳过 .git、target、常见二进制扩展名、ELF 和含空字节的无 BOM 文件。JSON 报告只列位置和规则，不输出命中内容。退出码 0 表示通过，1 表示发现风险，2 表示扫描不完整、遇到链接或没有可扫描文本。规则覆盖 MAC、设备 ID、VIN、序列号、私钥头和常见 Wi-Fi 密码赋值。启发式检查可能误报或漏报，发布前仍需核对实际待同步内容。

仅加 -AllowTestFixtures 时，Test-*.ps1 中以 # er6-synthetic 结尾的行可放行固定地址 02 00 00 00 00 01（冒号分隔）及其 dev_ 下划线形式。同行其他值照常检查。

**发布清单** 默认从上级目录查找 `p2.8-candidate/build/*`、`usb-wired-prep/*/build/*`、`carplay-livi-prep/*/build/*` 和 `er6-*/build/*`。顶层 `er6-*` 项目只收录直属 `build/` 中的文件，没有该目录时跳过。可用 -Root 指定项目根目录。仅检查 ELF 前七字节和 ARM 机器号，无法证明 ARMv7 指令兼容或实车可运行。

按相对路径排序输出 JSON，含字节数及 SHA-256。退出码 0 表示全部通过，1 表示存在拒绝项或无产物，2 表示读写失败。仅通过时可用 -OutFile .\manifest.json 新建文件，不覆盖已有文件。离线测试仅在本目录创建临时样本，结束时自动清理。

MIT License
