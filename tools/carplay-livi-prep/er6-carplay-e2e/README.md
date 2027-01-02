<!-- SPDX-License-Identifier: MIT -->
# ER6 CarPlay 离线验收

在本目录用 Windows PowerShell 5.1 运行完整套件或仅运行测试框架自检。

```powershell
.\Run-Er6CarplayE2E.ps1
.\Run-Er6CarplayE2E.ps1 --selftest
```

完整套件使用默认 WSL 发行版的 Python 3.8+、readelf、qemu-arm-static 和
/usr/arm-linux-gnueabihf。Windows 盘符须挂载在 /mnt 下。无需 pip 包。
直接读取相邻 session、usb、media、daemon、display、alsa 项目的
`../er6-carplay-<模块>/build/er6-carplay-<模块>` 和相关 Rust 源码。
仅运行可信的本地构建。QEMU 用户模式不提供安全沙箱。

在没有 WSL、QEMU 或构建产物的机器上，可用 Python 3 单独自检。

```sh
python3 -B Test-Er6CarplayE2EOffline.py
```

## 判定范围

- 每个程序打印 SHA-256 和 MAX_GLIBC，要求 ELF32 ARMv7、GLIBC 最高 2.34，拒绝私有或未知版本标记。检查帮助、版本和无效参数退出码 2。
- USB 只执行初始化计划和通用 CLI 测试。Open 的长度和类型由 JSON 验证，宽高顺序查 init.rs，BoxSettings 的宽高与显示屏比对。device.rs 和当前 ARM 指令特征共同核对 1314:1520/1521 白名单。编译器或实现变化可能需要重新核对指令。禁止运行真实扫描。
- 960×1280 竖屏下，session 以末像素归一化，media 按轴长度取万分比，末像素单独映射为 10000。1280×720 画面在显示安全区内从 y=350 开始，在 session 全屏内从 y=370 开始。测试先转换坐标，再检查黑边钳位。
- 静态检查 arbiter.rs 的路径、独占创建、文件锁和释放条件。用 session 和 daemon 模拟验证 HiCar 占用、恢复和关机审计。音频仅核对模拟、自检及混音器计划，不执行计划里的命令。
- 所有子进程的标准输出和错误输出均检查隐私模式。失败时返回非零，不回显原始输出。工作目录和 TMPDIR 指向同一临时目录，正常结束或异常退出时由 Python 清理。

套件离线运行，不连接车辆或路由器，不操作设备、服务或车机文件。结果仅覆盖静态契约和 QEMU 模拟，未验证真实硬件或进程间锁竞争。

[MIT License](LICENSE)
