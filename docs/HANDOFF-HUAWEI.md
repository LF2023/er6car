# ER6 华为 HiCar 交接文档

更新于 **2027-01-01**，工作目录 `C:\WebDAV\ER6-AliOS`。**P1（[p1-candidate/](p1-candidate/)，215/215）与 P2-1～P2-4（[p2-candidate/](p2-candidate/)，由 Codex CLI 实现 + 我方独立复审修复，238/238 单测 + E2E 通过）均已在 PC 离线完成；`v26/`（52/52）与 `p1-candidate/`（36/36）零改动。未打包 OTA、未连接车机或手机。**

核心交付物：[《P2 候选包说明》](p2-candidate/README.md) · [《P1 候选包说明》](p1-candidate/README.md) · [《深度技术研究报告》](HICAR-RESEARCH-REPORT.md) · [进度日志](PROGRESS.md) · [协议静态对照](OPENHC-ALIGNMENT.md)

## 1. 现状与基线

- **车型与车机**：2020 款荣威 ER6 620 智享版；AliOS `1.0.0-R-20200930.1625`、`V3.1.0 (770883P)`、硬件 `2.4.7.1.5`、Linux `4.4.84` ARMv7、`960×1280` 竖屏、硬件声卡 `HERO-IIS0`（原生 `48000 Hz`）。
- **测试手机**：
  - 现役主力：华为 Mate 30 Pro 5G（HarmonyOS `4.2.0.136`，HiCar `14.2.0.400`），`v26` 实车投屏正常。
  - 未来兼容对象：华为 Mate 80 Pro Max（注：`archive/HARDWARE.md` 记为 `HarmonyOS 6`，`交接.md` 记为 `HarmonyOS 7`，均对应 HiCar 15.x 纯血鸿蒙协议栈）。
- **唯一开发与回滚基线**：`v26/`（包 `er6-hellocar-m3-v26.tar.gz`，SHA-256 `0517edc8…`，`v26/SHA256SUMS.txt` 52 项完整校验）。自动 OTA 更新器已拆除，**未经授权严禁恢复自动 OTA**。
- **方向确认**：华为手机走 HiCar，无需 Apple MFi 认证或外接盒子；已停止 CarPlay / MFi 路线。

## 2. 本轮核心研究结论（详见主报告）

1. **2026-12-29 实车日志独立审计新揪出 4 个系统级根因**：
   - 音频链路存在 **`48k/44.1k → ffmpeg -ar 44100 → ALSA plug linear-interpolation → 48000 Hz`** 双重重采样，且 ALSA 默认 `start_threshold` 高达 **`500 ms`**（放大 XRUN/延迟，见 `consumer.log:63-105`）。
   - 主动蓝牙回连 **`sdp_failed` 共 13 次（100% 失败）**，断线后固定延迟 `10s` 恢复 BLE 广播（`hellocar.log:10-14,489-506`）。
   - `session_epoch: 3` 断线瞬间重连收到未协商 `0xAB` 加密包直接报错崩溃（`dmsdp.rs:196`、`hellocar.log:492-496`）。
   - 启动期 `gst-launch-1.0` 连拉 **3 次**，且 `ducatih264decvpe` 后仍串联 CPU `videoconvert`（`consumer/src/main.rs:49-53`、`consumer.log:7,25,32`）。
2. **对前任 `OPENHC-ALIGNMENT.md` 补漏 3 项关键协议**：
   - 多总线/HarmonyOS NEXT **`12B 头 + 载荷 + 4B LE trailerBus`** 音频尾标封装；
   - **`module 1 / type 523` `virtualModem`** 通话路由协商（ER6 停 `bt.service` 后无原车 HFP）；
   - **`501` 昼夜模式、`514/17/515/517` 手机元数据订阅（AES-GCM）、`546` 镜像窗口、`528/529/532` 融合桌面**。
3. **开源生态借鉴与许可边界**：
   - `GGBondLab/OpenHC`（`eb719c87`，GPL-3.0）与 `LinkeZhang/OpenHC`（`a781a411`，GPL-3.0）：重点借鉴协议规范、记忆 RFCOMM 通道号直连、60s 回连冷却、VoIP `usage` 抖动粘滞、导航短缓冲+`×0.3` 压低。
   - 主动新发掘 `luanqibazao0123-bot/touareg-hicar-wired`（`0ea6baa6`，GPL-2.0）：含 Mate 80 Pro Max 与 Pura X Max（HarmonyOS `7.0.0.130 SP6`）实车验证及 20 条避坑清单。
   - `f-io/LIVI`（`e690eac6`，GPL-3.0）：无 HiCar 协议，可借鉴 `Servo` 时钟伺服、GStreamer 停泊池 `PARKED` + `FlushStart/FlushStop`、快慢回连与 HCI `KEY_MISSING` 清键思想。
   - `huaweicodelabs/HiCar`（`9f2d3d6c`）：手机端卡片 Demo（非车机接收端）；车机取歌名/转向优先走 `514/515/517`。
   - **严守 MIT 隔离**：不得将 GPL/AGPL 代码、测试向量或闭源密钥资产拷入 `v26/`。
4. **HarmonyOS 5/6/7 与 Mate 80 Pro Max 兼容性**：
   - **完全有接入可能，且无需外接盒子与闭源 `nearbyKeys`**（他车已实证仍接受 `TLV 6=0` 明文 Nearby）。
   - `v26` 需补齐 7 项改造（重复 `oper_type=1`、业务 20 竞态 Hold、干净室 Rust HiChain PAKE+STS 解决 `M17`/`code=17`、`4B` 尾标、`0x8E` PES & `64999` 回绕、帧长与非标 RTSP 容错、新老鸿蒙自适应共存并保留 `oper_type=4`）。

## 3. 建议下一步（待车主拍板，当前未执行）

1. **已完成（PC 离线 / QEMU ARMv7）**：[p1-candidate/](p1-candidate/)（4 项 P1）与 [p2-candidate/](p2-candidate/)（叠加 P2-1～P2-4：多总线导航平滑压低、`523`/`504`/VoIP 粘滞、`0x8E`/`64999`/主动 IDR、`his_version 1.1`/全键码/五指触控/`501` 昼夜），均为 stripped ARMv7 二进制（`GLIBC_2.34`）。
2. **待车主确认（实车测试前）**：可先做零代码手机耳机排查音源声像；如需上车测 `p1-candidate/` 或 `p2-candidate/`，须逐项确认操作对象（仅替换 `hellocar` 与 `hicar-consumer`）、影响范围、备份（保留原 `v26` 与 `er6-hellocar-m3-v26.tar.gz`）和回滚条件（异常即换回 `v26` 并重启服务）。
3. **后续阶段（优先调 Codex 执行）**：P2-6（干净室 Rust HiChain PAKE+STS 适配 Mate 80 Pro Max / HarmonyOS 5-7）→ P3（只读探测原车 USB Host/`cdc_ncm` 评估原生有线 HiCar）。

## 4. 严格红线

- 未经车主明确授权：**不改源码、不编译部署、不连车机/手机、不恢复自动 OTA、不碰 MCU/CAN/仪表、不使用未经授权认证材料、不产生付费操作**。
- 任何日志或文档严禁写入真实 MAC、BSSID、SSID 口令、PIN、VIN、账号或设备唯一编号。
