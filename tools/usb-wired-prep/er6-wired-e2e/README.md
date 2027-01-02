<!-- SPDX-License-Identifier: MIT -->
# ER6 有线 HiCar 离线验收

在本目录的 Windows PowerShell 5.1 中运行

```powershell
.\Run-Er6WiredE2E.ps1
```

默认 WSL 发行版须将 C 盘挂载到 `/mnt/c`，并已安装 Python 3.8+、`readelf`、`qemu-arm-static` 和 `/usr/arm-linux-gnueabihf`。本目录需支持创建 Linux 符号链接。套件不联网、不构建，直接使用相邻项目 `*/build/` 下的四个同名程序。

- 检查四个 ELF32 ARM 文件、最高 GLIBC 需求（上限 2.34）、QEMU 帮助及帮助中声明的版本选项。
- 根据实际帮助选择假 sysfs 参数。分别测试手机在场和移除，检查 T-Box、usb0 和序列号泄露。控制器缺少隔离参数会失败，探针无此能力时会在结果中注明。临时树在本目录创建，结束时清除。
- 静态核对 systemd 和 shell 启动命令、参数及允许的写入。启动脚本的有效行按当前版本严格比对，变更后需复核。

三项全通过返回 0，否则返回非零。不会执行启动脚本、启动服务或传入 `--apply`。结果仅覆盖离线契约与预演，不代表实车 USB 切换、网络配置或投屏成功。

MIT License
