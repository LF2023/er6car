# ER6 AliOS 离线工程手册

双击 index.html，在现代浏览器中查阅架构、双机实车记录、USB 报文与工具回滚说明。无需服务器或安装依赖。点击字节或字段查看从零开始的偏移，行首为十六进制。方向键可在章节间切换。

实车记录来自项目说明。本页不连接设备，不执行运维命令。已知 hwnearby 总长 99 字节、16 字节小端头和标签 0–7。未提供头部成员及标签规范，示例采用合成数据与假设长度，仅用于演示，不可用于发包或判定实车兼容性。

在站点目录运行离线检查

```powershell
powershell.exe -NoProfile -ExecutionPolicy Bypass -File .\Test-Er6DocsOffline.ps1
```

data/handbook.json 是内容源。修改后将完整 JSON 同步到 app.js 的 /*DATA*/ 与 /*END*/ 之间，以便本地文件直接打开。检查脚本核对副本、页面结构、示例长度、外链与常见敏感信息格式，不能替代人工脱敏审查。

MIT 许可，详见 LICENSE。
