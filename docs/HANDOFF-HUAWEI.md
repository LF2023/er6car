# ER6 华为 HiCar 交接

更新于 2027-01-01。实车与离线验证见 [进度记录](PROGRESS.md)，操作边界见 [AGENTS.md](AGENTS.md)。
下文 SHA-256 前缀依次对应 `hellocar`、`hicar-consumer`。

## 1. 实车现状

- 2020 款荣威 ER6 620 智享版，车机 `192.168.3.50:4445`。
- 日常运行 [p2.1-candidate](p2.1-candidate/)，实车哈希 `10753df0…` / `cb7ea2b2…`。
- 手机为 Mate 30 Pro 5G，HarmonyOS `4.2.0.136`，HiCar `14.2.0.400`。
- [v26](v26/) 保留为回滚基线，车机备份 `/data/hellocar/backups/v26-before-p1/` 禁止覆盖。
- 自动 OTA 更新器已拆除，保持现状。

### Mate 30 Pro 实车验收

- P2 阶段车主确认导航播报压低音乐、地图双指缩放、微信语音使用车机麦克风上行。
- 声像游动已解决，原因是手机端汽水音乐开启了「360 环绕」。
- 视频实测 `ducatih264decvpe ! waylandsink` 无 `videoconvert` 即进入 `PLAYING`。
- P2.1 复核 `HERO-IIS0` 精确 48 kHz，ALSA 缓冲 160 ms、启动阈值 80 ms、周期 20 ms。
- 连播约 77 秒，`mix_late=0`、`audio_lost=0`、`video_gaps=0`。另记 2 次 XRUN，其中 1 次在停播间隙。

## 2. 最新离线候选与工具

[p2.6-candidate](p2.6-candidate/README.md) 尚未上车，哈希 `a2368efc…` / `1f3f5cd8…`。
ARMv7 QEMU 单测 `266/266` 通过，`-D warnings` 零警告，两份产物最高依赖均为 `GLIBC_2.34`。

| 版本 | 相对实车版的累计改动 |
| --- | --- |
| P2.2 | 自动发现背光节点，空闲 5 秒后允许回收残留 `<PCM`（不足 3840 B）尾包的解码器。 |
| P2.3 | 暂存早到的业务 20 帧，认证就绪后按序回放。默认仅对 `next` 启用，增加代际与认证失败诊断。 |
| P2.4 | 修复 `pipeline_blocked_restart` 误触发。视频队列上限 2 MiB，按 `POLLOUT` 主动排空，连续 1 秒无写入进展才判卡死。清除编译警告。 |
| P2.5 | 被动解析手机元数据 `514/17/515/517`，主动订阅与快照默认关闭。 |
| P2.6 | 麦克风处理零堆分配，默认约 120 Hz 高通加软限幅。蓝牙回连失败逐级冷却，最长 60 秒。 |

### 仓库同步记录（车主提供）

- GitHub `LF2023/er6car` · `a50bb98`
- Gitee `lf5949/er6car` · `f0b7b29`
- GitHub 私有库 `LF2023/er6-private` · `54f66f3`

### 离线回归与有线准备

- [p2.6-e2e-suite/run_p26_e2e.py](p2.6-e2e-suite/run_p26_e2e.py) 覆盖五项独立回归，见 [运行说明](p2.6-e2e-suite/README.md)。上述单测数不含 E2E。
- [usb-wired-prep/](usb-wired-prep/README.md) 的 CDC-NCM 协议库通过 ARMv7 QEMU 单测 `15/15`，`-D warnings` 零警告。
- 车机只读预检脚本已就绪，不写车机、不加载模块。有线投屏及 Mate 80 Pro Max 兼容性均未实测。

## 3. 下次上车清单（待授权）

先请车主逐项确认以下四项，确认后再执行。

- [ ] 操作对象仅限替换 `hellocar`、`hicar-consumer`，另做两次 USB 只读预检。
- [ ] 影响范围为重启 HiCar 服务，投屏及音频会短暂中断。
- [ ] 备份须核对 v26 的 `VERSION` 和两份程序，确认完整可恢复并保留原件。
- [ ] 回滚条件为校验失败则停止替换，上线异常则恢复 v26、重启服务并复核投屏。

1. 预计 15 秒部署 `p2.6-candidate`，核对双哈希、`hellocar-daily`、`weston` 和 `/run/hellocar/media.sock`。
2. 用 Mate 30 Pro 回归导航、缩放、微信语音与蓝牙回连，检查昼夜切换、空闲回收、视频重启及代际和元数据日志。
3. 先空口，再插入 Mate 30 Pro，各运行一次 [Run-Er6UsbPreflight.ps1](usb-wired-prep/scripts/Run-Er6UsbPreflight.ps1)。
   对比两份脱敏报告中的 Host/OTG 角色、`cdc_ncm` 和新增网卡。枚举成功仍需另验有线投屏。

## 4. 严格红线

- 默认只读。未经车主明确授权，不改源码、不编译部署、不连车机或手机、不使用未经授权的认证材料、不产生付费操作。
- 车机写入、安装、更新或重置须单独获批。不得擅自恢复自动 OTA、启用或切换 OTA 通道。
- 保留原厂座舱和车辆功能。禁止猜密码、盲刷、跨车型试包，禁止触碰 MCU、CAN、仪表或车辆控制程序。
- 仅在厂家授权的 Shell 内采集系统信息。保留失败记录，避免重复七击版本号。
- 日志标注对象和时间。日志与文档严禁写入真实 MAC、BSSID、SSID 口令、PIN、VIN、账号、凭据或设备唯一编号。
