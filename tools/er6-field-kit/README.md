# er6-field-kit

MIT 授权。使用 Windows PowerShell 5.1，离线自测需要 Git for Windows。

```powershell
.\Test-Er6FieldKitOffline.ps1
.\Invoke-Er6FieldSession.ps1
.\Invoke-Er6FieldSession.ps1 -Stage Analyze -SkipWsl -LogFile .\sample.log
```

默认 `All` 仅预览，写入或覆盖本机 `reports\field-summary.json`。用 `-OutDir` 指定目录。仅显式 `-ConfirmApply` 执行，`-DryRun` 优先。只做离线分析时请指定 `-Stage Analyze`。

- `Preflight` 默认预览 `192.168.3.50:4445` 和脚本 SHA-256。执行时通过已有 TCP sh 在内存中校验后采集，超时或标记不完整记为 `FAILED`。明文连接无身份认证，哈希只校验传输一致性。仅限车主逐项确认后的可信隔离环境。
- `Capture` 只生成 p2.8 有线采集与脱敏计划。实际片段随 Preflight 快照返回，不启动服务，不切换 USB。
- `Analyze` 按 `-LogFile`、`-H264File`、`-AudioFile` 选择时间线、视频、音频工具。默认在上级目录查找，可用 `-Root` 指定。执行假设 WSL 挂载于 `/mnt/<盘符>`，由 `qemu-arm-static` 调用各工具并传入单个样本路径。缺样本、工具或跳过 WSL 记为 `SKIPPED`。

Shell 默认输出到标准输出，仅采集 wwan0 路由。离线可设置 `SYS_ROOT`、`ROUTE_FILE`、`HELLOCAR_LOG`、`DMESG_BIN` 和可选的可信只读 `PREFLIGHT_BIN`。独立运行时 `OUT_DIR` 只允许新建 `/data/er6-field-名称`，模拟时也可用相对目录 `er6-field-名称`，名称限英数字、下划线和短横线。会话下发时清空这些覆盖项。日志按规则过滤，分享报告前请人工复核。
