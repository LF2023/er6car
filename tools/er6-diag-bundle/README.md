# 荣威 ER6（2020）只读诊断包

适用于 Windows PowerShell 5.1。依赖同级项目 `..\er6-ops\Invoke-Er6Shell.ps1`。在本目录执行。

## 离线自测

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\Test-Er6DiagOffline.ps1
```

仅监听 127.0.0.1 随机端口，检查语法、脱敏、传输、输出、异常与清理。安装在默认位置的 Git for Windows 可额外执行模拟车端脚本，缺少时显示 SKIP。模拟测试不代表实车验证。

## 采集

以下命令会连接车机，仅在车主确认后执行。默认地址为 192.168.3.50，端口 4445，超时 30 秒。

```powershell
.\Collect-Er6DiagBundle.ps1 -CarIp 192.168.3.50 -Port 4445 -TimeoutSec 30 -OutFile .\er6-report.txt
```

省略 `-OutFile` 时输出到标准输出。指定文件会被 UTF-8 报告覆盖。查询脚本在本目录临时生成，退出时清理。车端通过标准输入执行，只查询服务、文件、网络和混音器，不部署文件、不改设置、不重启服务。读取完整 hellocar.log 会产生磁盘读取和 CPU 开销。

- 显示 hellocar-daily.service 活动状态，比较 hellocar 和 hicar-consumer 与 v26-before-p1 备份的 SHA-256。match 仅表示两份文件相同，未与官方基准核验。
- trusted_peers 只取行数。列出网络接口、wwan0 运行状态和三个 Asp 控件的 cget 结果。
- hellocar.log 分组保留最后 120 条普通行和 10 条 bridge_stats，consumer.log、session.log 分别保留末尾 60、30 行。

车端 awk 和本机 PowerShell 对命中 MAC、六位数字、口令或密钥字段、SerialNumber、17 位字母数字串的整行替换为 `[REDACTED]`。固定格式的四项 SHA-256 保留。规则可能误删普通日志，无法识别任意无标签或跨行的秘密。TCP 为明文，限可信网络使用，分享前请复核报告。

## MIT License

Copyright (c) 2027 ER6 diagnostic bundle contributors

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
