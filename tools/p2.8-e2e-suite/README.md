# P2.8 离线回归套件

在 WSL 中准备 Python 3.7+、`file`、`readelf`（binutils）、`qemu-arm-static` 和位于 `/usr/arm-linux-gnueabihf` 的 ARMhf 运行库（含 HiSight 所需的加密库）。无需安装 Python 第三方包。

```bash
cd /mnt/c/WebDAV/ER6-AliOS/p2.8-e2e-suite && python3 run_p28_e2e.py
```

脚本读取相邻的 `p2.8-candidate/build/`，通过 `qemu-arm-static -L /usr/arm-linux-gnueabihf` 运行 ARM 程序。六项全部通过返回 0，任一失败返回 1。每次调用结束后自动清理临时工作目录。

| 检查 | 通过条件 |
| --- | --- |
| 二进制 | 两个程序均为已剥离符号的 32 位 ARM EABI5 ELF，最高 GLIBC 版本 ≤ 2.36（预期 2.34）。打印 SHA-256 供比对，未固定基准哈希。 |
| HiSight | Mate 80 重复状态行只产生一条 RTSP 事件，CSeq 为 2，正文为空。 |
| 麦克风 | 控制协商后依次发送 OPTIONS 触发、带 CryptoSwitch 的 SETUP、AudioParameter。仅第三步触发一次 mic1 就绪，无 PLAY。 |
| 双手机 | 空闲时允许两台可信手机，拒绝第三台，验证 A → B → A 及拒绝后选择不变。 |
| 有线 USB | 分别模拟认证前后，验证通道 6 的业务 19 和 20 返回基准端口 +3 和 +1，并接受外层含 `usb_connection: true` 的身份信封。 |
| 消费端 | `hicar-consumer --help` 在 QEMU 中正常退出。此项仅验证启动，不验证 HPF 滤波效果。 |

协议检查使用 `hellocar codec` 和合成数据。CLI 的 `envelope` 对身份信封内层的 USB 标志另有限制。本套件不执行原生 HiChain 认证，不连接手机或车机。

许可证为 MIT。
