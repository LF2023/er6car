# P2.6 离线 E2E 回归

[run_p26_e2e.py](run_p26_e2e.py) 默认测试 `p2.6-candidate/build/` 下的 ARMv7 产物。WSL 需有 Python 3、`readelf`、`qemu-arm-static` 和 `/usr/arm-linux-gnueabihf` 运行库。

在 Windows PowerShell 中执行一行命令。

```powershell
wsl bash -lc "python3 /mnt/c/WebDAV/ER6-AliOS/p2.6-e2e-suite/run_p26_e2e.py"
```

## 五项用例

1. **ABI 与命令行**　两个程序的最高 GLIBC 依赖均不超过 `GLIBC_2.34`，均可运行 `--help`，另测 `hellocar --version`。
2. **身份初始化**　在 `0700` 临时目录执行 `identity-init`，检查返回 `ok=true`，且 `identity.json` 为非空、权限 `0600` 的普通文件。
3. **惰性启动**　发送 `Source(false)` 和空管线 `VideoFence`，确认已处理栅栏，音视频进程均未启动，也未生成输出文件。
4. **48 kHz 双声道 PCM**　每 20 ms 发送一块，共 50 × 3840 B，逐字节核对全部 192,000 B。
5. **视频突发背压**　接收端延迟 150 ms 读取，突发发送一帧 512 KiB H.264 Annex-B，输出须逐字节一致，日志不得出现 `pipeline_blocked_restart`。

全通过时输出 `5/5 passed`，退出码为 0。后三项通过 Unix 套接字和文件模拟收发，不验证实车声卡、硬解或屏幕。
