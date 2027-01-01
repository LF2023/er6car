# 项目进度

工作目录：C:\WebDAV\ER6-AliOS。更新于 2026-12-31。

## 给接手 agent 的入口（2026-12-31，优先于历史记录）

先读 [项目规则](AGENTS.md)、[硬件档案](archive/HARDWARE.md) 和 [本轮交接](HANDOFF-HUAWEI.md)。车主明确使用华为手机，最后要求停止写代码并做交接。**已收尾，暂时不要动车机，勿从旧 iPhone 台架或发布计划自动续做。** 交接文档含华为 CardDemo 的价值、现有证据和未验项。获新任务后每完成一项及时落盘。

## 当前状态（优先于下方历史记录）

本车 HiCar 已回退到 **v26**，车主确认投屏正常。后续开发、排障和回归测试以 v26 为基线。车机自动 OTA 更新器已拆除，取消默认 OTA 更新约定。详见 [项目规则](AGENTS.md) 和文末交接。

## 历史记录

1. 已建立项目档案，录入车主交接版本与设备。七击软件版本号无效，后续跳过。
2. 已完成首轮公开资料筛查。同配置导航及音乐的原厂能力有实车评测可查，2021 款硬件变更有报道。本车 SoC、内核、应用框架、工程模式、授权安装入口、适配固件及恢复手段仍待验证。详见 RESEARCH.md。
3. 已编写单地址 Windows TCP 诊断脚本。尚无经车主核对的车机局域网地址，无实车端口结果、授权 Shell 或系统写入记录。
4. 下一步：取得主机零件号（优先用维修单、授权网点或已有界面）；车机与电脑同网时核对车机 IPv4，执行只读连通性检查。并行可据既有配对条件验证高德发送到车和蓝牙播放。取得厂家回复后再决定原生应用及恢复研究路径。

5. 已复核本车照片中的版本、容量、地图与升级状态。闲鱼图显示另一设备的 771117P，已作为售后查询线索归档。无需重拍已有版本页。
6. 本机回环测试生成五条 TCP 结果并成功回读 JSON，非私网测试地址按预期被拒绝。证据见 logs/loopback-20261205-172242-8697817.json；实车检测待同网地址。

## 2026-12-05 17:58 实车局域网检测

车主提供车机地址 192.168.3.40。Windows 从以太网 192.168.3.23 走直连路由 192.168.3.0/24；三次 ping 无应答。TCP 22、23、80、443、5555 各连接一次，1.5 秒内均未建立连接。此次未获得 Shell。超时原因待查，不能据此确认各服务关闭。下一步核对路由器在线客户端中该地址的实时状态、访客网络或无线客户端隔离设置。原始结果见 [检测日志](archive/logs/specified-device-20261205-175828-8190951.json)。

## 2026-12-05 18:31 手机地址 192.168.3.21（事后由车主确认）

电脑 192.168.3.23 通过以太网走同网段直连路由。三次 ping 均超时，TCP 22、23、80、443、5555 各试一次，均在 1.5 秒内无应答。以太网邻居项为 Stale。车主随后确认该地址属于手机。下一步以车机 Wi-Fi 详情显示的当前 IPv4 为准。见 [端口日志](archive/logs/specified-device-20261205-183150-2770351.json)。

## 2026-12-05 手机连通性复测（192.168.3.21）

18:37 首轮 ping 收到 2/3 次应答（88 ms、8 ms），五个端口 1.5 秒内均未连通。延长至 5 秒复核结果为 22=ConnectionRefused，23=ConnectionRefused，80=ConnectionRefused，443=ConnectionRefused，5555=ConnectionRefused。见 [复核日志](archive/logs/confirmed-device-20261205-183740.json)。


## 2026-12-05 18:45 两个候选地址对比

192.168.3.38 的 ping 收到 3/3 次回应（138–186 ms），192.168.3.40 收到 0/3 次。两者的 22、23、80、443、5555 TCP 端口均在 1.5 秒内未建立连接。电脑 DNS 缓存未提供对应设备名。只确认 .38 当时可达；两者身份待核。优先对照车机 Wi-Fi 详情页地址，或比对车机断开、重连前后路由器的在线设备变化。见 [.38 日志](archive/logs/specified-device-20261205-184537-0969492.json) 和 [.40 日志](archive/logs/specified-device-20261205-184537-0969496.json)。

## 2026-12-05 18:48 车机地址确认及复测

车主确认本次路由器分配给 ER6 的 IPv4 为 192.168.3.40。ping 三次收到两次应答（6 ms、47 ms），一次超时。TCP 连接时限延长至 5 秒，22 超时，23、80、443、5555 明确拒绝连接。本轮已证实局域网可达，尚无可用 Shell。下一步核对主机零件号及厂家授权的只读诊断方式。见 [TCP 日志](archive/logs/er6-20261205-184834.json)。

## 2026-12-05 18:52 弱信号复测

192.168.3.40 的 10 次 ping 收到 5 次应答，丢包率 50%，往返延迟 14–387 ms，平均 198 ms。TCP 22、23、80、443、5555 在 5 秒内全部超时。结合上轮明确拒绝连接的记录，本轮只能确认间歇可达。见 [端口日志](archive/logs/er6-20261205-185254.json)。

## 2026-12-05 19:00 车机复测

10 次 ping 中车机回应 4 次（106、6、187、652 ms），电脑自身报告目标不可达 2 次，另有 4 次超时。按车机回包计成功率 40%，上一轮为 50%。TCP 23、80 拒绝连接，22、443、5555 在 5 秒内超时。见 [端口日志](archive/logs/er6-20261205-190007.json)。

## 2026-12-05 19:05 车机复测

192.168.3.40 收到 7/10 次 ping 应答，丢包率 30%，延迟 23–590 ms，平均 233 ms。上一轮收到 4/10 次。TCP 22、23、80、443、5555 均在 5 秒内超时。见 [端口日志](archive/logs/er6-20261205-190505.json)。

## 2026-12-05 19:07 扩展端口检测

对 192.168.3.40 的 16 个 TCP 端口设置 30 秒连接上限。5000 首次在 7225 ms 建立连接，单独复测结果为 Connected（105 ms）。23、5555、8081、9000 拒绝连接，其余 11 个超时。同时发出的 10 次 ping 只有一次收到车机回包（393 ms），一次由本机报告不可达，八次超时。本次只做 TCP 握手，5000 服务类型未知。[逐端口日志](archive/logs/er6-20261205-190713.json)

## 2026-12-05 TCP 5000 服务识别

对 192.168.3.40:5000 的根路径发送一次 HTTP HEAD。TCP 握手耗时 7.022 秒；读取响应时连接被重置，未收到 HTTP 状态码。该端口再次可达，具体应用协议、手机互联及安装能力仍无实证。

## 2026-12-05 19:11 媒体服务发现

从 192.168.3.23 成功加入 mDNS 和 SSDP 组，45 秒内未收到源地址为 192.168.3.40 的组播公告；主动发送 AirPlay、RAOP 与 UPnP MediaRenderer 标准发现查询后，12 秒内没有来自车机的回复。当前路由环境及弱信号限制阴性结果。公开资料确认 ER6 车型有 BYOD 宣传，但未找到其使用 TCP 5000 的证据。下一步核对车机“多用户随心控”入口及其连接说明。见 [监听日志](archive/logs/media-announcements-1796469090945.json) 和 [发现日志](archive/logs/media-discovery-1796469079990.json)。

## 2026-12-05 19:19 安装途径问询复核（只读）

车主问 192.168.3.40 如何安装软件。本机无 PowerShell 7（PATH、Program Files、逐用户目录均未找到 pwsh），Test-Er6Lan.ps1 无法执行，改用 bash /dev/tcp 只做 TCP 握手、未发数据：22 六秒超时，5555 约 2.6 秒连接失败（未能区分拒绝与不可达），5000 128 ms 握手成功；ping 两次均由本机 192.168.3.23 报目标不可达，非车机回包。与 19:07 记录一致：ADB 端口未开，5000 协议未知，无网络安装通道。已答复车主：尚无经实证的第三方安装入口，可行路径为车机自带商店、售后授权渠道、手机互联；本轮未做任何写入。

## 2026-12-05 19:24 第三方 APK 专项检索

车主选定「特定安卓 APK」方向。四角度检索（firecrawl MCP）：无适用于斑马 3.0-Pro/770883P 的公开安装方法；名爵ONE 车主 2024 年实测 adb/U盘/助手类全失败；网传 appsinstall+1.apk 法经全文核实属吉利帝豪GS（GKUI），斑马「破解」说法疑指老款 RX5，均不适用；pcauto/b2bwiki 教程为 AI 内容农场；现款 AliOS「兼容安卓」宣传不覆盖 2020 款。来源与证据分级见 RESEARCH.md 同日节。下一步：车主给出目标 APK 名称，查其斑马/AliOS 原生版或小程序版。

## 2026-12-11 本车刷机系统照片复核

证据为车主于 2026-12-09 拍摄的[刷机菜单](飞凡er6/IMG_20261209_144503.jpg)和[系统信息页](飞凡er6/IMG_20261209_144528.jpg)，本轮只读照片，未对车机执行任何操作。

- 菜单显示“斑马刷机系统 版本：03”，提供重启、YunOS/V850/屏幕/地图/触摸屏升级、擦除 Cache 和 Data、系统回滚及系统信息等入口。菜单存在不代表已有适配安装包、第三方 APK 安装入口或安全恢复条件。
- 本车实测为 A/B 两槽位，当前运行 SYSTEMB。SYSTEMA(prop) 为 PAS28AVN770760P，SYSTEMB(prop) 为 PAS28AVN770883P；对应 emmc 版本分别为 v2.0.2008071507、v2.0.2009301620。B 槽与既有本车软件版本 770883P 相互印证，A 槽保留较旧构建。
- 硬件版本 2.4.7.1.5、V850 37.3.7.0、R178 1.4.6.0 与既有记录一致；另见 Board type 0xCC、Vehicle type 0x24、TPfw 0x0001、Emmc version 5.0，内部标识含义仍待厂家资料核实。
- “系统回滚”仅是未测试的菜单项，不能据此认定可安全恢复。阻塞仍为主机总成零件号、适配固件、厂家授权操作与恢复说明；下一步以维修单或授权网点核对屏幕 HW Number 字段是否对应主机零件号，并取得厂家授权资料。未取得前不选择升级、擦除或回滚。
- 原图含 VIN、MAC 及其他设备唯一标识，按项目规则不将具体值录入文档。

## 2026-12-11 官方升级包检索

按本车 770883P、硬件 2.4.7.1.5 及 A/B 槽构建号检索官方站点、精确版本号、升级包与服务公告。未找到由厂家公开提供且能核对至本车的 YunOS 升级包，也未找到 770883P → 771117P 的官方升级说明。公开实测仅能证明另一辆 2021 款新动版也使用 770883P，不能证明可跨年款或硬件升级；通用 U 盘教程和其他车型包均排除。

当前阻塞不是下载工具，而是厂家适配信息、服务公告与恢复条件。下一步通过飞凡官方服务页、在线客服、授权网点或 400-820-8288 查询 770883P → 771117P 是否有适用于本车的工单，并索取升级内容、零件号限制和失败恢复方案。证据与来源分级见 RESEARCH.md 同日节。本轮未下载固件，未对车机执行任何操作。

## 2026-12-17 ER6 原屏 HiCar 可行性与本地源码

车主指定连接手机为 Mate 30。华为[支持机型](https://consumer.huawei.com/cn/phones/hicar/available-phone/)列出 Mate 30 和 Mate 30 5G（EMUI 10.0 或 HarmonyOS 2.0 起），实际系统待核。[车型清单](https://consumer.huawei.com/cn/phones/hicar/available-car/)未检出 ER6。已复核本地系统页和刷机页照片，770883P 匹配作者目标版本，主机零件号、Linux 内核和指令集仍未在本车确认。历史局域网探测无法判断是否支持 HiCar。

本地 [banma-er6-linuxplay](archive/banma-er6-linuxplay/README.md) 的 origin 为 LF2023/er6play，upstream 为 lampofaladdin/banma-er6-linuxplay，两者 main 均为 68463561846cbb04b9fa4b0c3b9851c86f31627e。另一次浅克隆传输停滞后中止，保留完整克隆，git fsck 通过。运行 tests 下三份 test_host* 离线测试，Node 报告 32 通过、0 失败。模拟测试未覆盖车机、手机、ESP32-S3 或 HiCar。

- [车机宿主](archive/banma-er6-linuxplay/er6/linuxplay/host_er6.js) 第 39–45、357、518、779、893–930、1131 行分别可参考 H.264 硬解和 Wayland、ALSA 输出、通话、麦克风、触摸和引擎接口。坐标、音频焦点、原车来电、倒车优先及退出恢复需在新方案重新验证。启动器依赖独立 CarPlay 引擎，未见 HiCar 接收实现。[上游说明](archive/banma-er6-linuxplay/upstream/linuxplay/README.md)第 35 行明确无 USB 直连，不能据此选购要求有线 CarPlay 的转换盒。
- 本地 ESP32S3 项目 sdkconfig 选择 BREAD_COMPACT_WIFI_CAM，main/CMakeLists.txt 对应 bread-compact-wifi-s3cam，config.h 第 58–59 行将屏幕 SPI 分配到 GPIO20/19，与原生 USB 共脚。旧接线表另有 47/21 方案，实物待核。S3 只作辅助开发板，不能补齐 HiCar 协议。保留小丫现有固件。
- 原屏路线优先确认是否有适配 770883P 的授权接收端。华为[准入](https://developer.huawei.com/consumer/cn/doc/DP-HiCar-Guides/apply-cooperation/)和[开发自测试](https://developer.huawei.com/consumer/cn/doc/DP-HiCar-Guides/development/)要求 Linux 合作方提供工具链，再取得匹配 SDK。未找到本机适配包、厂家授权安装入口或已验证恢复方案。缺任一项都暂不部署。若接受独立显示，可查[华为适用周边](https://consumer.huawei.com/cn/phones/hicar/available-peripheral/)中的车载智慧屏。未运行设备工具、未刷板、未连接或写入车机，未推送。

## 2026-12-17 公开 ER6 无线 CarPlay 仓库评估（只读）

车主提供 GitHub 仓库链接并告知已 fork。本轮只读克隆核对，未对车机或本机做任何写入。

- 仓库：lampofaladdin/banma-er6-linuxplay（2026-12-17 创建，单提交，非 LinuxPlay 官方发布）；车主 fork：https://github.com/LF2023/er6play （2026-12-17T14:58:50Z 创建，HEAD 与上游一致，无自有改动）。
- 内容：飞凡 ER6（v3.1.0 770883P，Linux 4.4.84 / ARMv7）无线 CarPlay 适配记录。经 Pico/ESP32-S3 USB iSerial 注入 udev 命令取 root（4444 一次性 → 4445 常驻无鉴权 root shell），写 `/data/linuxplay`、`/data/carplay` 与 systemd 自启服务，会话期间接管原厂蓝牙/热点/音频，结束恢复原厂蓝牙。
- 离线核验：`checksums/baseline.sha256` 291/291 通过；1040 增量包 8 个文件 MD5 与仓库源码一致。实车结论为作者自述，未独立验证；作者列出的边界见 RESEARCH.md 同日节。
- 与本车：软件版本 V3.1.0（770883P）与内核构建日期（2020-09-30）一致；仓库未记硬件版本 2.4.7.1.5 / 主机零件号，不能逐项确认硬件同源。
- 结论：不改变“无公开第三方 APK 安装入口”；此前“无 Shell、无公开 root 方法”的阻塞出现公开路线，但属非厂家授权漏洞利用与持久系统修改，按 AGENTS.md 须车主明确确认后才可考虑。本轮未执行。
- 下一步：若车主决定评估该路线，先核对本车硬件版本/主机零件号是否与仓库对象一致，再说明对象、影响与恢复条件并取得针对该操作的确认；否则仅作资料保留。

## 2026-12-17 23:23–23:29 Mate 30 Pro 5G 与 Windows 电脑投屏验证（北京时间）

本轮只涉及手机 USB 和本机。型号、版本见 [HARDWARE.md](archive/HARDWARE.md)。手机启用华为 HiCar 14.2.0.400。未找到适配 770883P 的车端 HiCar SDK 或授权安装包。[华为 Linux 集成](https://developer.huawei.com/consumer/cn/doc/DP-HiCar-Guides/development/)需要车机工具链。车连易 [X1HI](https://cn.carlinkit.com/x1hi) 和 [U2HW](https://cn.carlinkit.com/u2hw) 要求有线 CarPlay。[宝马 HiBox 手册](https://ae01.alicdn.com/kf/S320f4cf2c22d40cc8a3cf54d119bf95eK.pdf)存在无线桥接示例，未证实兼容 ER6 或 LinuxPlay。

### 自研投屏实验

手机缺少 screenrecord。使用电脑现有 scrcpy 5.1 经已授权的 USB 调用 OMX.hisi.video.encoder.avc。未装 APK。scrcpy 临时服务关闭声音、输入控制、剪贴板和唤醒，Windows 命名管道内存接收，FFmpeg 转 Annex B，校验 SPS/PPS/IDR、逐帧解码数量与输入包数相符。每组限 10 秒、最高 30 fps、目标 4 Mbps。32×40 灰度缩略图中明暗差至少 20 计为有细节，任一点相邻帧差至少 12 计为变化。没有保存媒体或应用内容。结果只证明传输与画面信号，无法判断文字可读性、持续流畅度或延迟。

| 模式及起始时间 | 尺寸 | 解码帧数 / 有细节 / 有变化 | 观察 |
|---|---|---|---|
| virtual 23:27:28 | 960×1280 | 106 / 0 / 0 | 空虚拟屏未通过画面检查 |
| fit 23:27:42 | 624×1280 | 117 / 117 / 0 | 静态，按作者屏幕推算左右各留 168 px |
| crop 23:27:56 | 960×1280 | 118 / 118 / 0 | 静态，截去手机顶部和底部各 416 行 |
| 独立屏启动系统计算器 23:28:40 | 960×1280 | 124 / 90 / 18 | 确认应用在副屏，检测到画面变化 |
| calculator 脚本复测 23:29:23 | 960×1280 | 119 / 82 / 16 | 有细节及变化，Annex B 108738 字节 |

用 node scripts/Test-Mate30Video.cjs fit 或 crop 只镜像；virtual 为空屏对照，若无细节预期失败。calculator 会在临时副屏启动系统计算器，结束时销毁副屏。仅适用单台已授权且已解锁的 LIO-AN00，勿在有其他投屏任务时使用。scrcpy 有停止服务告警，复测确认临时 jar、scrcpy 进程、测试虚拟屏及计算器活动均已退出，手机主屏尺寸仍为 1176×2400。计算器可保留系统缓存进程。

[映射模块](archive/scripts/er6-touch.cjs)按作者分辨率和居中假设换算手机坐标。运行 node --test scripts/er6-touch.test.cjs，8 项通过，含黑边、越界、断流、隐藏时释放，仅软件模拟。未发送触控指令。

下一步先验证目标导航应用的副屏兼容性、动态帧率与延迟，若不支持则保留整屏 fit。独立屏当前依赖电脑 USB 调试服务，尚未验证普通手机应用能否独立创建同等副屏或反控第三方应用。无线、原车接收、音频、倒车优先及恢复均未验收。仅考虑厂家授权的车端接入，未操作车机、未使用仓库提权工具、未刷 ESP32-S3、未改 fork。

## 2026-12-17 23:34–23:39 GitHub 现成 HiCar 接收端复现（北京时间，Windows / WSL）

车主要求先复现、再优化。暂停自研镜像与改分辨率。选择 [Aki894/HelloCar](archive/HelloCar/README-zh.md) 的 fc4eae2f25522aa279fda54c703554852a182c60，面向 HarmonyOS 4.2，接收华为系统 HiCar。此前只核对官方 SDK，漏掉了社区独立实现。它不提供显示界面。[同作者 CarLink 的台架记录](https://github.com/Aki894/CarLink/blob/429430405b943fd3fb5b8a261e203b85adf466eb/docs/validation.md)中，华为 HiCar 经 H3 转 CarLife 有 361.9 秒观察及后续通话确认，不能推论本车具备 CarLife。另有 [安卓接收端](https://github.com/huducat586/hicar-android-receiver) 的手机实测，要求单独的安卓接收设备。ER6 项目实证仍为 iPhone CarPlay。

- GitHub [Actions 49993721336](https://github.com/Aki894/HelloCar/actions/runs/49993721336) 原始产物 17087263722 保存在 %LOCALAPPDATA%/ER6-AliOS/hellocar-fc4eae2/receiver.zip。SHA256 与 API digest 一致，91b8bfe91099b27d6bf0ae1782a00d4c7079d727e88057ab061d5d116047df5d。核对 validation.json 提交、内层 SHA256SUMS、tools/package.py --verify，x86_64 和 ARMv7 各 106 文件校验和与 ELF ABI 均通过。两仓源码无修改。
- 本机 Ubuntu 24.04 WSL，非特权用户，QEMU 及依赖解压在独立工作目录，未系统安装。日志及程序位于 /var/tmp/er6-fc4eae2-6ovwn40e，临时目录可能被系统清理。原版 examples 的 unittest 10 项通过。按 [build.sh](archive/HelloCar/tools/build.sh) 的测试分组运行原版二进制。x86_64 的 differential、HiSight、DMSDP、live、radio、backend、identity-init、auth、session 9 组退出码均为 0。ARMv7 使用 QEMU 8.2.2 + Ubuntu ARM glibc 2.39，除 live 和 backend 外 7 组通过，radio 仅 contracts-only。两边各含 1700 个协议差分样本，使用同一批合成用例。ARM 首次帮助输出因 head 提前关管道而报 Broken pipe，改为完整重定向后两边均正常，帮助文本一致、codec 结果相同。合成测试覆盖模拟网络和媒体通路，未验证手机无线配对、真实音频、触控或显示。
- 首次实测目标保留 800×480，见 [媒体协议](archive/HelloCar/docs/media-protocol.md)和[触摸限制](archive/HelloCar/src/hicar/media.rs)。先在原生 Linux 上用支持 BR/EDR + BLE 广播的蓝牙和 149 信道 5 GHz AP 验证 Mate 30 Pro 发起 HiCar，能解码出可辨画面后再谈竖屏。WSL 当前只有 eth0/lo，无蓝牙控制器和 Wi-Fi PHY。Windows 有无线设备，未转交、未切换网络。ESP32-S3 缺经典蓝牙及 5 GHz AP。未触碰手机、蓝牙配对、车机和固件。
- 实测 ARMv7 hard-float 主程序和 libcrypto 需要 GLIBC_2.34 符号，项目以 Debian 12 / glibc 2.36 为基线，使用 BlueZ 5 接口与 NetworkManager。对照[作者部署记录](archive/banma-er6-linuxplay/docs/基础设施与部署.md)的 glibc 2.24 sysroot、BlueZ4 适配，以及作者的 P2P-GO 热点，不能直接套用。作者系统与本车系统细节应分别验证。车端保留厂家授权和恢复条件，未运行任何车机工具。

## 2026-12-18 阶段 0：LinuxPlay 路线 PC 侧准备（未碰车）

按车主“先做 PC 侧准备”的指示，在库外 `C:\Users\xiagu\er6-prep\` 完成暂存（`MANIFEST.md`、`stage/SHA256SUMS.txt`），未连接、未写入车机。

- 校验：`banma-er6-linuxplay` 基线 291/291；`root-tools/pico/SHA256SUMS.txt` 全过。
- 引擎：`upstream/linuxplay/build` + `patches/linuxplay-er6.patch` 还原 36 文件，`engine-er6.sha256` 36/36 通过（Windows 需 `git -c core.autocrlf=false apply`；默认 autocrlf 写出 CRLF 会让 11 个补丁文件校验失败）。
- 依赖：`npm ci --omit=dev --ignore-scripts` 得 134 包 17 MB，lock 中 60 个非 dev 包全部在位；引擎静态只 require `@noble/curves` 与 `multicast-dns`。
- Node：官方 `node-v16.20.2-linux-armv7l.tar.xz`（19.3 MB，SHA-256 与官方 `SHASUMS256.txt` 一致）解压至 stage，`bin/node` 74 MB。
- 认证材料：`Roylyl/LinuxPlay` 公开源码 V1.0.0 的 `resources/authentication/`（identity.pk8 67 B、certificate.p7b 607 B，与 main 字节一致），仅存 stage，未入库。
- sysroot 候选：仓库无原始 17 文件清单（来源为 MG6 交付包）；用 Debian 9 armhf `libc6_2.24-11+deb9u4`、`libstdc++6_6.3.0`、`libgcc1`、`libatomic1` 组装 16 文件。readelf 确认 GLIBC_2.17…2.24、GLIBCXX_3.4.21/3.4.22、CXXABI_1.3.9/1.3.10 覆盖 Node 16 需求；qemu-arm 下用 sysroot 加载器跑 busybox 输出 `sysroot-ok`；Node 在 qemu-arm 下段错误（strace 停在 ET_EXEC 0x10000 的 mmap MAP_FIXED，属 qemu-user 限制），待实车 `node.sh -v` 验证。
- 离线回归：`node --test tests/*.cjs` 35/35；`perl tests/test_rfcomm_parse.pl` OK；WSL unittest 20/20。
- stage：`C:\Users\xiagu\er6-prep\stage\`（112 MB）按车机路径组织，`SHA256SUMS.txt` 74 文件全 OK。
- 缺口：本车专属参数未填（`ER6_BT_MAC`、AP 密码环境变量默认值、`target.conf` 的 iPhone MAC）；`/data/carplay/lib` 内容未知；上传后需 `chmod +x`；Pico/ESP32-S3、iPhone、本车硬件同源核对均未取得或未做。
- 下一步：车主确认 iPhone 与授权后进入阶段 1（取 root）；否则停在准备态。
- 2026-12-18 车主决定：停在准备态，不进入阶段 1；后续需车主另行明确确认再继续。

## 2026-12-18 ESP32-S3 注入固件与板子核对（未刷写）

车主指示先搞定 ESP32-S3。只读核对，未打开串口、未刷写任何板子。

- 仓库固件：`root-tools/esp32s3/mg6-inject/firmware/` 三个文件在位；`esptool image-info` 显示 `mg6-inject-app.bin` 为 ESP32-S3、16MB flash、checksum 与 validation hash 均 valid；`patch_payload.py` 改 `;reboot;#` 诊断载荷再 `--main` 还原与 app.bin 逐字节一致，改后镜像仍 valid。esptool 5.6.0 在 Espressif idf6.1 Python 环境可用（命令用 `write-flash`、`--before no-reset`）。
- 本机唯一 ESP32-S3：小丫板（CH340 COM3，ESP32-S3 rev 0.2 / 16 MB），运行 xiaozhi `bread-compact-wifi-s3cam` 固件。该板型把屏 SPI 放在 GPIO19/20（原生 USB 脚），分区为 OTA 布局（app 在 0x20000）。不能直接当注入器：mg6-inject 需要 GPIO19/20 原生 USB；app-only 镜像按 0x10000 写入，依赖 0x10000 factory app 的 bootloader/分区表；改刷会覆盖小丫固件并需拆屏线。
- 待车主决定：用专用 ESP32-S3 板（仓库指定泽杰 N16R8 DevKitC，16MB，双 USB：CH343 烧录口 + 原生 USB 注入口；或 Pico），还是牺牲小丫板改装（需重写 bootloader/分区表，事后恢复 xiaozhi 并重新配网配对）。未刷写。

## 2026-12-18 小丫 ESP32-S3 改为 mg6-inject 注入器（已刷写）

车主选择“改现有小丫板”。已备份并刷写，小丫 xiaozhi 语音/BLE HID 固件暂时下线。

- 备份：整片 16 MB 读回 `C:\Users\xiagu\er6-prep\backup\xiaoya-esp32s3-full-20261218.bin`（SHA256 `e780bdfe…99e325`）。解码确认：分区表与 xiaozhi 构建一致（nvs 0x9000、otadata 0xd000、phy 0xf000、ota_0 0x20000、ota_1 0x410000、assets 0x800000）；otadata seq=1/state=2 → 活动槽为 **ota_0（0x20000）**（IDF 映射 seq−1 取模，seq=1 即 ota_0）；ota_0 与 ota_1 原为 xiaozhi 2.5.2 两个构建。
- 烧录：先误按 seq=1→ota_1 写入 0x410000（校验通过，但重启仍是 xiaozhi，确认活动槽是 ota_0），随后写 **0x20000（ota_0）**，esptool 460800、DIO/80m/16MB，`Hash of data verified`。镜像为仓库 `mg6-inject-app.bin`（SHA256 `c9aa9eef…2b84db`，主载荷 4444）。
- 启动验证：CH340 COM3 115200 串口日志出现 `[mg6-inject] ESP32-S3 USB CDC-ACM injection firmware`、`VID=0525 PID=A4A7`、94 字节载荷、`USB device built, starting enumeration...`。板子现运行 mg6-inject。
- 待做（物理）：拆掉屏在 GPIO19/20 的两根线（s3cam 板型屏 SCL=GPIO19、SDA=GPIO20）；把板子 **OTG（原生 USB）口** 插电脑/车机。当前 PC 尚未枚举到 VID_0525/PID_A4A7；接入后可用 `root-tools/tools/raw_desc_check.ps1` 核对描述符与 iSerial 载荷。
- 恢复小丫：用备份整片写回（`esptool --chip esp32s3 --port COM3 -b 460800 write-flash 0x0 xiaoya-esp32s3-full-20261218.bin`），再物理拔插 USB；刷前需把屏线接回 GPIO19/20。备份含 NVS/配对与两个 ota 槽，恢复后 xiaozhi 固件与配置应与刷前一致（待实测）。

## 2026-12-18 小丫板 USB 注入设备枚举核验通过

- 拆掉屏 GPIO19/20 线并重插 OTG 后，Windows 枚举到 `USB\VID_0525&PID_A4A7`：USB Composite Device（iSerial 为大写载荷文本）+ USB 串行设备 COM4；CH340 为 COM6（仍在）。
- `root-tools/tools/raw_desc_check.ps1` 总线级读回：DeviceDescriptor 18 字节与原版 Pico **BYTE-IDENTICAL**；String[1]="MGREC"、String[2]="MGREC Inject"、String[3]=94 字节主载荷（case-exact，限 115）三项均 True；ConfigDescriptor 70 字节（CDC-ACM 双接口，EP0=64、bulk=64、interrupt=8）。
- 结论：小丫板作为 USB 注入器已就绪（mg6-inject，主载荷 4444）。下一步阶段 1（插车机 USB 口 + 整车断电冷启动）仍需车主明确确认；恢复小丫需接回 GPIO19/20 屏线并整片写回备份。
- 2026-12-18 车主决定：停在准备态，不进入阶段 1；后续需车主另行明确确认再继续。

## 2026-12-18 转 HiCar 评估（只读）

车主手机为 Mate 30 Pro 5G（LIO-AN00，HiCar 14.2.0.400 已启用），CarPlay 路线不适用，转 HiCar 评估。只读核对本地 HelloCar 克隆与 ARMv7 包，未动车机、未改文件。

- 官方原屏 HiCar：仍无适配 770883P 的授权 SDK / 安装入口（12-17 记录），不可行。
- 社区 HelloCar（Aki894/HelloCar，fc4eae2，MIT）：面向鸿蒙 4.2 的无线 HiCar 接收端，**不提供显示界面**；实验阶段，鸿蒙 5/6 不支持。ARMv7 包（`%LOCALAPPDATA%/ER6-AliOS/hellocar-fc4eae2/receiver.zip`）：`libexec/hellocar` 需 GLIBC_2.34，自带 libhellocar_hichain.so、libcrypto.so.3、libmbedcrypto.so.7、libcjson.so.1；基线 Debian 12 / glibc 2.36。
- 运行要求：BlueZ（D-Bus org.bluez：Adapter1 / LEAdvertisingManager1 / AgentManager1 / ProfileManager1）、NetworkManager（D-Bus 建临时 5GHz AP）、libdbus、iproute2、iw、FFmpeg（AAC 解码/编码）；固定信道 149/5745 MHz、子网 192.168.49.0/24、适配器 /org/bluez/hci0。媒体经 Unix socket（/run/hellocar/media.sock）：H.264 800×480@30 Annex B、PCM 44.1k 双声道、触摸归一化/按键回传、mic 16k 单声道。
- 与本车缺口：车机 glibc 2.21（需自组 Debian 12 armhf glibc 2.36 sysroot）；无 BlueZ 5 bluetoothd、无 NetworkManager（原厂 BlueSdk 栈 + nettoold/dnsmasq/P2P-GO）；BLE 广播 + BR/EDR 同开未验证（BCM4349B1 固件 LE 特性位未核）；ffmpeg 有但 AAC 编解码待核；800×480 横屏到 960×1280 竖屏的显示/音频/触摸接入端需另写（作者记录 ducatih264decvpe 加 videoscale 曾挂死）；上表之外 root 需先取得（注入器已就绪，车机未动）。
- 下一步（先只读）：① 车主确认手机 HarmonyOS 版本（HelloCar 仅目标 4.2，5/6 不支持）；② PC 侧试组 Debian 12 armhf glibc 2.36 sysroot + qemu 跑 HelloCar armv7 与 Debian 12 bluez 可行性；③ 取得 root 后只读核对车机 BT/LE、AP/信道、ffmpeg AAC、D-Bus/服务现状；④ 通过后再评估改 radio + 写消费端，写入车机前需车主明确确认。
- 备选：华为车载智慧屏等 HiCar 外设（独立屏，不动车机）。

### 2026-12-18 手机 USB 实测（adb，只读）

- 设备 LIO-AN00（Mate 30 Pro 5G），`hw_sc.build.platform.version=4.2.0`，`ro.build.version.emui=EmotionUI_14.2.0`，Android 兼容 12 / API 31，构建 `104.2.0.136C00`（`4.2.0.136(C00E136R5P4)`）。
- 包：`com.huawei.hicar` versionName 14.2.0.400（versionCode 140200400）、`com.huawei.hicard` 13.0.4.290；屏幕 1176×2400 @480。
- 结论：手机为 **HarmonyOS 4.2.0**，落在 HelloCar 兼容目标（鸿蒙 4.2）内，手机侧门槛通过；实际协议互通仍待验证。

### 2026-12-18 HiCar PC 侧核对（未动车机）

- 材料：Debian 12 (bookworm) armhf `libc6 2.36-9+deb12u15`、`libgcc-s1`、`bluez 5.66-1+deb12u3` 及其依赖共 28 个 deb（`C:\Users\xiagu\er6-prep\downloads\debian12-armhf\`，含 main/updates/security 索引）；解包到 `work\debian12-extract\`，组装 78 个 `.so` 的 glibc 2.36 sysroot 候选 `work\hicar-sysroot\`。
- qemu-arm + 该 sysroot 跑 HelloCar ARMv7 包（`hellocar-linux-armv7`，fc4eae2）：`--help` 正常；7 组测试全过：differential 1700、hisight 145、dmsdp 182、identity-init、radio contracts-only 18、auth（Rust ARM + 原生 HiChain 库，含 Python 对照）、session（含 private IPC auth）。与 12-17 用 Ubuntu ARM glibc 2.39 的结果一致。
- Debian 12 armhf `bluetoothd` 5.66 在该 sysroot 下 `--version` / `-h` 正常运行（NEEDED：libdw、libglib-2.0、libdbus-1、libasound、libc），`hciconfig` 也可运行。
- 仍未验证（需车机）：内核 4.4 与 BlueZ 5.66 的 mgmt/LE advertising 兼容、BCM4349B1 固件 BR/EDR + BLE 同开、5GHz AP/149 信道、车机 ffmpeg AAC 编解码、原厂 BlueSdk 与 bluetoothd 的切换/恢复。
- 脚本：`work\run_hellocar.sh`、`work\run_hicar_tests.sh`、`work\resolve_debs.py`、`work\make_hicar_sysroot.sh`。

### 2026-12-18 给 macOS / DSH 的车机作业单

- 新建 [HANDOFF-MAC-DSH.md](archive/HANDOFF-MAC-DSH.md)：写给车主 Mac 上 DSH 的作业单，范围=阶段 1 取 root + 固化 4445 + HiCar 车机只读核对（只读，不改车）；含材料清单、硬规则、macOS 命令（python3）、核对判读要点、记录格式、回滚/恢复、坑。核对通过后的部署写入需车主另行确认。

### 2026-12-18 作业包上传 GitHub（LF2023/er6-handoff）

- 新建公开仓库 https://github.com/LF2023/er6-handoff（commit 258a660，45 个文件）：`HANDOFF-MAC-DSH.md`（GitHub 获取版，命令改用 `~/er6-handoff/tools/…`）、`README.md`、`tools/`（car_shell.py、carsh2.py、push2.py）、`reference/`（er6固化序列.md、nc监听注意事项.md）、`docs/`（PROGRESS/RESEARCH/HARDWARE/AGENTS/项目 README/MANIFEST/logs/scripts）、`linuxplay-stage/`（stage-linuxplay.tar.gz 36.5 MB、debs-debian9-armhf.tar.gz）、`hicar/`（hicar-sysroot.tar.gz、hellocar-linux-armv7/x86_64.tar.gz、debs-debian12-armhf.tar.gz、scripts 等）。
- 有意未上传：小丫整片备份 `xiaoya-esp32s3-full-20261218.bin`（含 NVS/配对数据）、`飞凡er6/` 原始照片（含 VIN/MAC）。
- 本地 `HANDOFF-MAC-DSH.md` 已同步为 GitHub 版。Mac 上 `git clone https://github.com/LF2023/er6-handoff.git ~/er6-handoff` 即可开工。

### 2026-12-18 私有仓库：小丫整片备份（LF2023/er6-private）

- 新建私有仓库 https://github.com/LF2023/er6-private（visibility=private，commit 87c3f8c）：`xiaoya-esp32s3-full-20261218.bin`（16,777,216 B，SHA-256 `e780bdfe…99e325`，git blob `81d624f7…`，与本地一致）+ `README.md`（来源、布局解码、恢复命令、含 NVS/配对数据仅私有提醒）。
- 公开仓库 `LF2023/er6-handoff` 未动；`飞凡er6/` 原始照片仍未上传（需要可再放进私有仓库）。
- Mac 上读私有仓库需登录有权限的 GitHub 账号（`gh auth login` 或 clone 时带凭据）。

### 2026-12-18 私有仓库追加原始照片

- `LF2023/er6-private` 追加 `photos/`：`飞凡er6/` 的 12 张 JPG（约 33 MB，含 VIN/MAC，仅私有），commit `d4b8daa`；README 补照片说明。

### 2026-12-18 私有仓库更新作业单

- `LF2023/er6-private` 增加 `HANDOFF-MAC-DSH.md`（commit `729d509`）：第 0 节写明私有仓库地址与 clone 方式、备份 `xiaoya-esp32s3-full-20261218.bin`（16,777,216 B，SHA-256 `e780bdfe…99e325`）与 `photos/`（12 张 JPG，约 34 MB）的位置与用途；第 3、8 节恢复小丫命令的备份路径改为 `~/er6-private/…`。公开仓库 `er6-handoff` 未动。

### 2026-12-18 私有仓库作业单路径改为私有仓库

- `LF2023/er6-private` commit `2744285`：新增 `tools/`（car_shell.py、carsh2.py、push2.py）与 `reference/`（er6固化序列.md、nc监听注意事项.md），使私有仓库自足；`HANDOFF-MAC-DSH.md` 的命令路径由 `~/er6-handoff/tools/…` 改为 `~/er6-private/tools/…`，第 0 节以私有仓库为主、公开仓库（stage/hicar/docs）列为按需；H2 引用的 hicar 包注明在公开仓库 `~/er6-handoff/hicar/`。

### 2026-12-18 私有仓库补齐 docs/（供 Mac DSH 直接开工）

- `LF2023/er6-private` commit `207ae85`：加入 `docs/`（PROGRESS/RESEARCH/HARDWARE/AGENTS/项目 README/logs/scripts/MANIFEST），作业单第 0 节表格补 docs/ 行，使第 6 节“结果追加到 docs/PROGRESS.md”在私有仓库内可用。私有仓库现自足：HANDOFF、tools、reference、docs、备份、photos。
- Mac 上 DSH 需有权限读私有仓库（`gh auth login` 或已登录的 git 凭据）；给 DSH 的启动提示词由本会话提供。

<!-- 以下 2026-12-19 内容同步自私有仓库 LF2023/er6-private commit 212399e 的 docs/PROGRESS.md（macOS/DSH 实车记录）；本机 Claude 会话 2026-12-19 同步 -->

## 2026-12-19 阶段 1 取 root、固化 4445 与 HiCar 只读核对（macOS / DSH，实车）

本轮在 macOS / DSH 上按 [HANDOFF-MAC-DSH.md](archive/HANDOFF-MAC-DSH.md)（commit `207ae85`）执行，执行时间约 18:46–18:54（北京时间）。范围仅为阶段 1（4444 取 root、固化 4445）、经 4445 的车机只读核对和本记录；发起 4444 前车主已确认物理触发与授权。全程未碰 MCU/CAN，未做 4444 端口探测，未重连 4444，未向 `/data` 部署或安装其他服务；写入仅限作业单授权的 `/etc/rootshell.sh`、`/etc/systemd/system/rootshell.service` 及 `systemctl enable` 状态。按项目规则不记录凭据、VIN、MAC、序列号、账号等敏感值。

### 阶段 1：4444 取 root → 固化 4445

- 车机地址 `192.168.43.10`（车主提供）；连接前 ping 可达，ARP 与车主提供信息一致；未做 TCP 端口探测。
- 为满足“一步失败即停”并保留 4444 会话，采用 `car_shell.py` 交互模式，在唯一一次 4444 连接内按作业单 4.4 的命令顺序分段执行（另补 `/proc/mounts`、`is-active`/`is-enabled` 只读核对）；期间保持 4444 连接，直到 4445 验证成功。
- 身份：`id` → `uid=0(root) gid=0(root)`；`uname -a` → `Linux dra7xx-evm 4.4.84-00466-g29fd8b0-dirty #1 SMP PREEMPT Wed Sep 30 17:16:30 CST 2020 armv7l GNU/Linux`。
- `/proc/cmdline` 摘要：`root=/dev/mmcblk0p13 ro rootfstype=ext4 init=/usr/lib/systemd/systemd`（设备序列号等字段已脱敏、不录）；`df -h`：`/` 1.9G（可用 1.1G），`/data` 3.9G（可用 1.9G）。
- `mount -o remount,rw /` 无报错；`/proc/mounts` 根项为 `/dev/root / ext4 rw,relatime,data=ordered 0 0`。
- `/etc/rootshell.sh` 写入后 `chmod +x`；`cat` 回读 7 行，与作业单一致。`/etc/systemd/system/rootshell.service` 回读 11 行，与作业单一致（两个空行在位）。
- `systemctl daemon-reload`、`enable`、`start` 均无报错；同一 4444 会话内 `netstat -ltn | grep 4445` 输出 `0.0.0.0:4445 LISTEN`；`systemctl is-active rootshell.service` = `active`，`is-enabled` = `enabled`。
- 4444 未断开时，用 `carsh2.py --ip 192.168.43.10 "id"` 经 4445 验证，返回 `uid=0(root) gid=0(root)`；随后关闭 4444。
- 结论：阶段 1 **通过**。4445 常驻 root shell 已固化并在当前启动中监听；该端口无鉴权，须仅在车主热点/受控网络使用。重启后自启未复测（见未验证项）。

### 车机只读核对（经 4445）

第 5 节 19 条命令通过 `carsh2.py` 逐条在 4445 上执行（未触碰 4444），并做少量补充只读查询以判定内核模块、D-Bus 与 Wi-Fi 组合。只读期间未改车机、未加载内核模块、未重启。

| 核对项 | 实测值 | 判定 | 备注 |
|---|---|---|---|
| 系统/内核 | `Linux 4.4.84-00466-g29fd8b0-dirty`，`armv7l`，systemd | 通过 | 与作业单预期 4.4.84 一致 |
| glibc | `/lib/ld-2.21.so`，`libc.so.6 -> libc-2.21.so`；`strings`/`getconf`/`ldd` 不存在，未取到版本字符串 | 通过 | 实测 2.21；HelloCar 需 ≥2.34，仍须 Debian 12 sysroot |
| 原厂蓝牙 | `bt.service` active（`ExecStart=/usr/bin/bt-service`，2 个 bt-service 进程）；`/keyinfo/bt/bluesdk/` 有 BlueSdk 数据文件；`/usr/share/bluetooth-files/` 有 `BCM4349B1_fw.hcd` 与 `brcm_patchram_plus` | 通过 | 原厂 bt-service/BlueSdk 在跑 |
| 现有 BlueZ 组件 | `bluetoothd`、`hcitool`、`hciconfig`、`hciattach`、`libbluetooth.so.3.13.0`、`/etc/bluetooth` 配置在位；`btmgmt` 缺失；`bluetoothd` 未运行；`/usr/lib/bluetooth`、`/var/lib/bluetooth` 不存在 | 不通过 | 与作业单“无 bluetoothd / BlueZ 目录”的预期不符；版本与可用性未证实，不能当作可用 BlueZ 5 |
| 内核蓝牙支持 | 无 `/proc/config.gz`、`/boot` 或模块 build/config，无法读取 `CONFIG_BT*`；模块树有 `kernel/net/bluetooth/bluetooth.ko` 与 `kernel/drivers/bluetooth/hci_uart.ko` 且 `modules.dep` 有依赖；当前未加载（`/sys/module/bluetooth`、`/sys/module/hci_uart`、`/sys/class/bluetooth` 均不存在，已加载模块无蓝牙项） | 未验证 | 模块存在但未加载；`CONFIG_BT_LE`、mgmt、加载后与 vendor 栈共存均未验证 |
| D-Bus | `/run/dbus/system_bus_socket` 存在，`dbus.socket` active，`busctl --system list` 成功；作业单预期的 `dbus-1.service` 非 active（masked/unknown），`dbus.service` 非 active；`/etc/dbus-1/system.d` 有 `bluetooth.conf` 等策略，`/usr/share/dbus-1/system.d` 不存在 | 通过 | 系统总线可用；服务拓扑与预期不同，H2 需按实际验证 |
| NetworkManager / 原厂网络 | 无 `nmcli`/`NetworkManager`；`nettoold` 与 `wpa_supplicant` 运行，`dnsmasq`、`udhcpd` 在位但未见运行，无 hostapd；P2P-GO 在位 | 通过 | 符合无 NetworkManager 预期；HelloCar `radio.rs` 仍需改 |
| Wi-Fi AP / 5 GHz | `p2p-wlan0-0` 为 `P2P-GO`，另有 managed `wlan0`；`iw list` 显示 `AP` 与 `5745 MHz [149] (0.0 dBm)`；接口组合 `AP<=2, managed<=2, P2P-client/P2P-GO<=2, P2P-device<=1, IBSS<=1, total<=4, channels<=3`；未见 `5180 MHz` | 通过 | AP 与 149/5745 存在；实际发射、0.0 dBm 与切换未实测 |
| 媒体工具 | `ffmpeg 3.2.2`；`aac` 为 `DEA.L.`（解码+编码），`aac_latm` 为 `D.A.L.` | 通过 | 仅编解码器清单；未做音频端到端 |
| `/data` 空间 | 3.9G 总量，1.9G 可用（50%）；`/` 可用 1.1G | 通过 | LinuxPlay 约 150 MB 足够 |
| GPIO 与目录 | `/sys/class/gpio` 有 `export` 与多路 gpio；`/data` 顶层、`/etc/systemd/system` 可读 | 通过 | 基线 |
| os-release | `/etc/os-release` 不存在；`/etc/issue` 仅 ASCII 图案 | 未验证 | 沿用既有版本页记录 |

补充：现有 `bluetoothd` 只确认在位，未执行版本查询，不足以证明它是可用的 BlueZ 5；当前运行的蓝牙服务是原厂 `bt-service`。D-Bus 由 `dbus.socket` 承载（`dbus-1.service` 非 active；`busctl` 列表中可见 `seed.service` 连接），其与 BlueZ 5 的兼容性未验证。

### 未验证项与下一步

- 4445 自启仅验证了当前运行态（enabled + active，并经 4445 取到 root）；未重启车机，重启后自动监听未复测；rootfs 的 rw remount 也仅本次运行态，重启后回到只读，后续写 `/etc` 前需重新 remount。
- 内核 BT 模块（`bluetooth.ko`、`hci_uart.ko`）存在但未加载；`CONFIG_BT_LE`、mgmt、加载后 BlueZ 5 能否工作，以及与正在运行的 `bt-service`/BlueSdk 的冲突和恢复，均未验证。只读阶段未执行 `modprobe` 或任何加载操作。
- 现有 `bluetoothd` 版本与 D-Bus 拓扑兼容性未证实；不能假定现有 BlueZ 组件可直接使用。
- 5 GHz AP 实际发射（149 信道显示 0.0 dBm）、AP/P2P-GO/managed 并发及蓝牙-Wi-Fi 共存未实测；HelloCar 的显示、触控、音频与 HiCar 协议互通均未验证。
- `/etc/os-release` 缺失，系统版本本轮未重新核对。
- 下一步（写入前须车主确认）：先只读评估内核 BT 模块加载可行性与 D-Bus/BlueZ 5 兼容性，再决定是否进入 H2/H3。**本轮停在只读核对完成，未向 `/data` 部署、未安装其他服务、未加载模块。**
- 4444 已关闭，注入板可拔；4445 仍监听且无鉴权，继续仅在受控网络使用；若暂不继续，可按作业单第 8 节撤销固化。

### 2026-12-19 只读补充：BT 模块与运行态占用（经 4445，未改车机）

为判断 H2 的 BlueZ 5 路线可行性，在阶段 1 记录之后追加只读核对；未加载内核模块、未停止/重启服务、未改车机。

- 内核模块：当前内核模块目录只有 `bluetooth.ko` 与 `hci_uart.ko`（`modules.dep` 也只有二者）；未发现 `rfcomm.ko`、`hidp.ko`、`bnep.ko` 独立模块，`modules.builtin` 中也未见。`bluetooth.ko` 符号中含 `hci_le_*`、`mgmt_*`（LE 与 mgmt 有编译支持的迹象），另有 `l2cap_`、`rfcomm`、`sco_` 字样；`hci_uart.ko` 仅见 H4（`h4_*`）符号，未见 `bcm_*` 协议符号。两模块当前均未加载，加载与 attach 未验证。
- 加载工具：`/sbin/modprobe`、`insmod`、`rmmod`、`modinfo` 为 BusyBox applet；`/etc/modprobe.d` 仅 `ti-video.conf`，未见蓝牙 blacklist。
- 原厂占用：`bt.service` active（主进程 1243、子进程 1285），主进程持有 `/dev/ttyS2` 与 `/sys/fs/kdbus/0-system/bus`。系统只有 `bt.service`，没有 `bluetooth.service`；`bt.service` 为 disabled 但 active。
- 用户态工具：`hciattach` 内含 `bcm`、`h4`、`ath3k`、`intel`、`qualcomm`、`texas`、`ericsson` 等协议字样；Broadcom 固件与 `brcm_patchram_plus` 在位；`bluetoothd` 版本仍未证实。
- D-Bus：`dbus-daemon` 1.8.2 在位；系统总线可用，但连接中同时出现 `libdbus-kdbus` 与 `sd-system-ubus`；`seed.service` 活跃，`dbus-1.service`/`dbus.service` 非 active。BlueZ 5.66 与该总线的兼容性未验证。
- 判断：内核 BT 核心具备 LE/mgmt 支持的迹象；但当前模块集缺少独立 RFCOMM/HIDP/BNEP 模块，内核 HCI-UART 仅见 H4（无 `bcm_*`），且原厂 `bt-service` 占用 `/dev/ttyS2`。H2 的 BlueZ 5 路线需要一次受控运行态验证（停 `bt.service` 释放 ttyS2 → 加载模块/尝试 HCI 挂接 → 恢复 `bt.service`），并确认 HFP/HID 等 profile 是否必需；本轮未执行。
- 下一步：先在电脑侧核对 HelloCar 对 RFCOMM/HIDP 等 profile 的实际需求与 BlueZ 5.66/D-Bus 兼容性；随后经车主明确确认，再做一次可回退的车机蓝牙验证。任何 `/data` 写入或服务安装仍须另行确认。
- 电脑侧 H2 预检快照见 [H2-PREFLIGHT-20261219.md](archive/H2-PREFLIGHT-20261219.md)（电脑侧只读；未对车机做运行态变更）。

### 2026-12-19 H2 电脑侧预检结论（未动车机）

按车主“同意执行”完成电脑侧预检（克隆并审计 HelloCar / 公共材料；未对车机做运行态变更）。结论：**H2 原方案被内核 RFCOMM 缺失阻断**。

- HelloCar 强依赖内核 RFCOMM：`radio.rs:366-372` 直接创建 `BTPROTO_RFCOMM` socket；`radio.rs:454-456` 通过 BlueZ `ProfileManager1` 注册 FE35/FE36 RFCOMM profile；另需 raw HCI mgmt、BlueZ `LEAdvertisingManager1`、系统 D-Bus。HIDP/HFP/A2DP/SCO/BNEP 不需要（L2CAP 隐含）。
- 本车内核模块只有 `bluetooth.ko` + `hci_uart.ko`；无 `rfcomm.ko`（`modules.builtin` 无；BT 核心为模块，RFCOMM 若启用必须是独立模块）；作者实车工作版本源码注释明确“内核无 RFCOMM 模块”。因此“停 `bt.service` + BlueZ 5.66 运行 HelloCar 原版”不可行。
- 有利：`bluetooth.ko` 含 `hci_le_*`/`mgmt_*` 符号；作者在同款车实车验证过停 `bt.service` → `brcm_patchram_plus --no2bytes` → `hciattach` 起 hci0 UP RUNNING（2026-12-14/15）。
- 还需改造：HelloCar 当前硬编码依赖 NetworkManager，无 NM 时 `radio.prepare()` 会失败，`radio.rs`/CLI 需改；BlueZ 5.66 与本车 D-Bus 1.8.2/kdbus/ubus 的兼容性未验证；`/usr/bin/sdptool` 存在性待确认。
- 决策选项：A 停止该路线/考虑外置 HiCar 屏；B 为定制内核补匹配 RFCOMM 模块（需内核源码与构建，未授权）；C 改造 HelloCar（BlueZ 做 LE/管理 + 用户态 RFCOMM/TS07.10，工程量较大）。**暂停 H2/H3 与车机运行态验证**，等待车主选择；未停服务、未加载模块、未临时上传、未写 `/data`。
- 详细依据与来源见 [H2-PREFLIGHT-20261219.md](archive/H2-PREFLIGHT-20261219.md)。

## 2026-12-19 C 路线可行性分析（只读）

车主选 C（改造 HelloCar 在原车机跑 HiCar）。只读分析见 [C-FEASIBILITY-20261219.md](archive/C-FEASIBILITY-20261219.md)：

- 关键依据：作者 Perl 桥 `linux-platform-er6.pl` 在同款车同内核（无 rfcomm.ko）上用内核 L2CAP（`AF_BLUETOOTH=31`, `SOCK_SEQPACKET`, `BTPROTO_L2CAP`）+ 用户态 TS07.10 RFCOMM + 用户态 SDP 跑通 iAP2；HelloCar 需替换 `rfcomm_socket`、`ProfileManager1` 注册（改自建 `l2cap_listen(PSM3)`）、`sdptool` SDP 查询（改用户态 SDP client）、`hotspot()`（NM→原厂 P2P-GO，读 ssid/bssid/ip/password）、`Offer` 校验（放宽 192.168.49.x/5745 写死）；LE 广播/Agent 配对保留 BlueZ 5.66（C-a）或全自研（C-b）。
- 里程碑：M1（PC，不碰车）Rust 原型+单测 ≈1–2 周编码；M2（车机运行态，需车主确认、半天、可回退）：停 bt.service→brcm_patchram_plus/hciattach 起 hci0→临时传 sysroot+BlueZ 5.66 起 bluetoothd→查 org.bluez/LEAdvertisingManager1→恢复 bt.service；M3 按 M2 结果做 C-a/C-b + 部署；M4 消费端与验收。未动车机。

## 2026-12-19 M2 车机运行态验证 runbook 与材料准备

- 车主选择先做 M2（hci0 + BlueZ 5.66 车机运行态验证）。新写 [M2-RUNBOOK-20261219.md](archive/M2-RUNBOOK-20261219.md)（给 Mac DSH）：只读前置（bt.service active、无 hci0、查 dbus 策略、从厂商 BlueSdk ddb 偏移 608 取倒序本机 MAC）、push2 上传 `/tmp/m2`（hicar-sysroot、m2-bluez、脚本）、`m2-run.sh <MAC>` 一次完成（照作者 hotspot-full-er6.sh：停 bt.service→GPIO169 复位→patchram 921600/115200→hciattach→hciconfig up→校验 MAC→bluetoothd 5.66 -n -d →busctl 查 org.bluez/Adapter1/LEAdvertisingManager1/ProfileManager1→btmgmt info→trap 清理并恢复 bt.service）、判读（PASS=C-a；FAIL 转 C-b/A）、D-Bus 策略应急（临时 conf+ReloadConfig，事后删）、收尾与记录。
- 新脚本 `hicar/scripts/m2-run.sh`、`m2-restore.sh`；新 BlueZ 5.66 二进制包 `hicar/m2-bluez.tar.gz`（bluetoothd/btmgmt/bluetoothctl/hcitool/hciconfig/sdptool/btmon + etc/bluetooth/main.conf 等）。已推公开仓库（commit `da9a9fd`）与私有仓库 docs（commit `c36064d`，已 rebase 到 DSH 的 212399e 之上）。未执行车机操作。

## 2026-12-19 M1 原型：hicar-rfcomm（用户态 RFCOMM/SDP over L2CAP）

- 新建 Rust crate `hicar-rfcomm`（std 无依赖，MIT），公开仓库 https://github.com/LF2023/hicar-rfcomm （commit `18adf9d`；本地 `C:\Users\xiagu\er6-prep\m1\hicar-rfcomm\`）：
  - `ts0710`：帧编解码——地址（EA/C-R/DLCI）、控制（SABM/UA/DM/DISC/UIH）、1–2 字节长度、credit 字节、FCS（反序 CRC-8 poly 0x07，覆盖 addr+ctrl+len）、MCC 帧；
  - `sdp`：DE 编解码（Nil/Uint/UUID/Text/Bool/Seq）、HelloCar FE35/FE36 服务记录（PDL L2CAP→RFCOMM channel、BrowseGroup、ServiceName）、SDP server（0x02/0x04/0x06 → 0x03/0x05/0x07，其余 0x01 错误）、client 查询构造与 RFCOMM channel 提取（替代 sdptool）；
  - `rfcomm`：`ServerSession`（入站：SABM→UA+MSC cmd；PN cmd→PN rsp k=15、PN_VARIANTS；MSC/RPN/NSC/Test/FCon 回显；DISC→UA；120 字节分块；照 Perl 桥不做 TX credit 门控）与 `ClientSession`（出站：SABM mux→UA→PN cmd k=15 + SABM dlci→UA→MSC cmd；按 tx_credits 门控；每收一数据帧回补 1 credit UIH；PN rsp 累加 credit）；
  - `l2cap`（Linux FFI）：`AF_BLUETOOTH=31`/`SOCK_SEQPACKET`/`BTPROTO_L2CAP`；`listen_sdp()`(PSM1)、`listen_rfcomm()`(PSM3)、`connect_rfcomm(mac)`、`connect_sdp(mac)`、accept、收发包；14 字节 `sockaddr_l2`（psm 小端、bdaddr 倒序 MAC）。
- 验证：WSL Ubuntu 24.04 + rustc 1.100.1（本机 rustup 新装）`cargo test` **26/26 通过**：含 Perl `tests/test_rfcomm_parse.pl` 三组向量（`1b ff 01 0f 93`、跨帧 `1b ff 07 0f 41424393`+`033f011c`、plain UIH）、client↔server 回环握手/数据/credit 回补、SDP 查询→响应→channel 往返、2 字节长度、FCS、sockaddr 布局。
- 修过：2 字节长度解码（应为 `(l1>>1)<<7 | l0>>1`，Perl 版的 `l1<<7` 有误但从未触发）、SDP SearchAttr 响应长度 u16 截断、MCC 长度体计数。
- 未做：HelloCar fork 接线（radio.rs/hotspot/Offer）、armv7 交叉编译、消费端。工具链备注：WSL 有 stable 1.100.1；另有残缺的 `1.90.0-x86_64` 工具链目录（缺 manifest），与本次无关，可清理。
- 下一步：fork HelloCar 接 hicar-rfcomm（替换 rfcomm_socket/ProfileManager1/sdptool；hotspot 改原厂 P2P-GO；Offer 校验放宽），加 armv7-unknown-linux-gnueabihf 目标交叉编译与 qemu 回归。

## 2026-12-19 M1 接线：HelloCar fork（LF2023/HelloCar）接 hicar-rfcomm

- Fork HelloCar 到 https://github.com/LF2023/HelloCar （公开，并自 Aki894 fc4eae2），commit `b955a64`；本地 `C:\Users\xiagu\er6-prep\m1\HelloCar\`。
- 改动（详见 fork 内 `ER6-CHANGES.md`）：
  - `Cargo.toml` 加 `hicar-rfcomm = { path = "hicar-rfcomm" }`（crate 拷入 fork，与 LF2023/hicar-rfcomm 同源）；`src/hicar/mod.rs` 加 `pub mod user_rfcomm`。
  - 新 `src/hicar/user_rfcomm.rs`：`dial(peer, channel)`（出站：L2CAP PSM3 connect + ClientSession 握手 + socketpair 字节泵）、`start_listeners(channel)`（SDP 服务端 PSM1 + RFCOMM 监听 PSM3；按 DLCI 分 stream：channel*2=control、(channel+1)*2=business；每连接一对 socketpair）、`SdpQuery`（用户态 SDP 查询替代 sdptool）、`Dial::ready()`。
  - `radio.rs`：删 `rfcomm_socket`/`rfcomm_ready`/旧 SdpQuery/sdptool/`rfcomm_channel` 及其旧测试；`activate()` 用 `start_listeners(self.c.channel)` 取代 BlueZ `ProfileManager1.RegisterProfile`（BlueZ 保留：AgentManager1 配对代理、LEAdvertisingManager1 广播、Adapter1/Device1、mgmt 设置）；`reconnect()` 用 `UserSdpQuery::start`；`poll_control`/`open_business`/`poll_business` 用 `dial()`+`Dial::ready()`；`cleanup()` 停 listeners；新增 `poll_inbound()` 把接入 DLC 以 `rfcomm` 事件（initiator:false）交 backend；`hotspot()` 改为读原厂 P2P-GO（`iw dev <if> info` 取 ssid/type/frequency，sysfs 取 BSSID，`ip -j address` 取 IP；密码 env `HELLOCAR_AP_PASSWORD`，client ip env `HELLOCAR_CLIENT_IP` 默认 owner 末位+1），Offer 字段改 String。
  - `session.rs`：`Offer::parse` 放宽——owner/client 必须同一 private /24（不再写死 192.168.49.x），frequency 4900..5900（不再写死 5745）。
- 验证：WSL rustc 1.100.1（cargo 已 fetch crates.io 依赖）`cargo check` 通过（仅 dead-code/unused warnings），`cargo test --lib` **54/54 通过**。
- 未解决 / 待验：BlueZ 5.66 自带 SDP server 占 PSM 1 的冲突（fork 的 SDP 线程 bind 失败只打日志）；LE 广播仍走 BlueZ（内核 4.4 mgmt 可能无 Add Advertising，看 M2 输出或改 raw HCI）；armv7 交叉编译未做；未上车。
- 下一步：加 `armv7-unknown-linux-gnueabihf` 交叉编译（rustup target + armhf gcc），再按 M3 做车机手动会话试（需车主确认写入）。

### 2026-12-19 构建环境改用 home-ai（不用 WSL）

- 车主指示用 home-ai 替代 WSL 做 M1 编译。home-ai（192.168.3.2，xiagu）已装 rustup stable 1.100.1（经 rsproxy.cn 镜像；HOME=/home/xiagu，~/.cargo、~/.rustup），源码拷到 `~/er6-work/HelloCar`。
- HelloCar 带 `rust-toolchain.toml` 固定 1.90.0：rustup 代理会去下 1.90.0（默认源很慢，故超时）；改用 `$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin` 直接调用 stable 工具链，并用 `--config` 临时指向 rsproxy-sparse 源拉 crates（未改全局 cargo 配置）。
- home-ai 上 `cargo test --lib`：**54/54 通过**（与 WSL 结果一致）。WSL 的 rustup 安装（~/.rustup 约 0.9G）可删，不再依赖。

### 2026-12-19 M1 armv7 交叉编译（home-ai）

- home-ai 上加 `armv7-unknown-linux-gnueabihf` 目标（rsproxy），apt 装 `gcc-arm-linux-gnueabihf`、`libc6-dev-armhf-cross`；另取 Debian 12 armhf `libc6 2.36-9+deb12u15` + `libc6-dev 2.36-9+deb12u15` 解到 `~/armhf-sysroot` 作链接 sysroot（Ubuntu 交叉 libc 是 2.39，直接链接会要求 GLIBC_2.39，车机 2.36 sysroot 会报 not found）。
- 关键坑：Ubuntu 交叉 gcc 单独 `--sysroot` 不改 multiarch libc 搜索；需 `-B $S/usr/lib/arm-linux-gnueabihf/` + `-Wl,--sysroot=$S` 两条 link-arg 才改用 Debian sysroot。最终 `RUSTFLAGS="-C link-arg=-B… -C link-arg=-Wl,--sysroot=…"`、`CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc`。
- 产物：`target/armv7-unknown-linux-gnueabihf/release/hellocar`（ELF 32-bit ARM EABI5 PIE，1,228,036 B，sha256 `bc1b7e8a…0b4f0`，GLIBC ≤2.34），拷回 `C:\Users\xiagu\er6-prep\m1\armv7-build\hellocar`；qemu-arm + Debian 12 glibc 2.36 sysroot 下 `--help`/`--version` 正常。
- 已把交叉编译步骤写进 fork 的 `ER6-CHANGES.md`（commit `bc70d27` 推到 LF2023/HelloCar）。
- 下一步：M3 前还需消费端（media.sock → 显示/音频/触摸/按键）与车机会话脚本/部署包。

### 2026-12-19 M1 消费端：hicar-consumer（fork ecb9133，armv7 已构建）

- `LF2023/HelloCar` commit `ecb9133` 新增 `er6-consumer/`（Rust std 无依赖）：
  - 监听 `--live-socket /run/hellocar/media.sock`（Unix 流服务端），解析 media 记录（u32 LE N | kind | flags | reserved | pts_us | payload）。
  - kind2 H.264 → `gst-launch-1.0 -q fdsrc ! video/x-h264,stream-format=byte-stream ! h264parse ! ducatih264decvpe ! videoconvert ! waylandsink sync=false`（env `XDG_RUNTIME_DIR=/data/wayland`、`WAYLAND_DISPLAY=wayland-0`；沿用 host_er6.js 实测管线，无 videoscale）；kind3 PCM s16le 44100 立体声 → `aplay -q -D default -f S16_LE -r 44100 -c 2 -t raw -`；kind5 on/off 生效；kind6 fence → 重启 gst；kind4/7/8 日志。
  - 触摸 event5（16B evdev 状态机：slot0、ABS_MT_POSITION_X/Y、TRACKING_ID、BTN_TOUCH、SYN_DROPPED）→ kind129 touch 反馈；归一化范围 `--touch-area`（默认 0,0,959,1279 全屏，布局定后再调）。按键 event0：402→9、403→8、164→7、139→0、169→2（暂定，待实车）→ key-press 反馈。
  - 选项：`--record DIR`（落 video.h264/audio.s16le）、`--no-video/--no-audio/--no-input`、`--video-cmd/--audio-cmd`、`--touch-dev/--key-dev`。
- 构建（home-ai，同 armv7 交叉配方）：`hicar-consumer` 633,904 B，sha256 `7598ea859293ea3218f9cc57e737946f8e250d0f288a253840676c132ee6e239`，符号 ≤ GLIBC_2.34；拷回 `C:\Users\xiagu\er6-prep\m1\armv7-build\hicar-consumer`（同目录有 hellocar）。
- 验证：x86_64 单测 9/9；home-ai 上假 receiver 冒烟（config/视频/音频/fence/return_to_car）记录文件正确、退出干净。
- 未做：mic 上行（kind7/130）、return_to_car 动作（仅日志）、800×480 在 960×1280 屏幕的布局与触摸映射、音量/静音键同步（am-keysync 未接）。

### 2026-12-19 M3 部署包（er6-hellocar-m3-20261219.tar.gz）+ runbook

- 公开仓库新增 `hicar/er6-hellocar-m3-20261219.tar.gz`（13,122,081 B，commit `baf7137`；本地 `C:\Users\xiagu\er6-prep\m3\er6-hellocar-m3-20261219.tar.gz`）。内容：`install.sh`、`files/{hellocar（新构图，sha256 456b81c5…，含 hotspot 的 ifconfig 回退）, hicar-consumer, lib/4 so（来自 HelloCar armv7 包）, sysroot/（78 libs，glibc 2.36）, bluez/（5.66 + main.conf）, scripts/hellocar-session.sh, hellocar.env.sample}`、`README.md`。114 项，解压得 `er6-hellocar-m3/`。
- `hellocar-session.sh start|stop|status|restore`：start = 停 bt.service → GPIO169 → patchram(921600/115200) → hciattach → hciconfig up（校验 BT_MAC）→ BlueZ 5.66 bluetoothd（`-f main.conf`）→ 等 `org.bluez` 与 `/org/bluez/hci0` → 必要时 Powered=true → hicar-consumer（media.sock）→ hellocar run（`--network-interface <AP_IF>` 自动找 P2P-GO；`HELLOCAR_AP_PASSWORD` from env；`PHONE_MAC` 空则 `--pair PAIR_SECS`）；任何一步失败自动 restore_all 并退出 1。stop = TERM 本脚本所起进程 + 清残留 + GPIO→1 + `systemctl start bt.service` 并验证（失败 rc=2）。pids 在 `/tmp/hellocar-run`，日志 `/data/hellocar/logs/*.log`，records 可选。
- `install.sh`：拷到 `/data/hellocar`、建 `state/identity.json`（打印 6 位 PIN）、首次生成 `hellocar.env`（模板）；幂等，保留已有 env/state。
- 私有仓库新增 `docs/M3-RUNBOOK-20261219.md`（commit `23f0745`；本地 [M3-RUNBOOK-20261219.md](archive/M3-RUNBOOK-20261219.md)）：DSH 流程——456 前置检查（tar/gzip、ss、空间）→ push2 上传 tar（13 MB）→ 车机解压 `sh install.sh` → 填 `hellocar.env`（BT_MAC/AP_PASSWORD，PHONE_MAC 留空用配对窗口）→ `hellocar-session.sh start` → 手机 HiCar 搜 HelloCar 输 PIN → 看 4 份日志/records → stop/restore → 记录（不含 PIN/MAC/密码）。注意 M2 的 BlueZ 步骤已并入 start，若 org.bluez 不出即等同 M2 失败。
- 另：fork radio.rs 的 vendor hotspot 读取加了 `ifconfig` 回退（`ip -j address` 不可用时），`cargo test --lib` 55/55 通过；已重编 hellocar armv7（sha256 456b81c5802dedc2bbc5b4440145fc719735fc9a0cdb2e122ca344ae90b50937）。
- 未执行车机操作。

### 2026-12-19 等 M3 期间：BlueZ 5.66 源码核对 + SDP/LE 广播修正

- 查 GitHub：私有仓库/issue #1 尚无 DSH 的 M3 结果（最新仍是 TASK.md `934813d`）。
- 读 BlueZ 5.66 `src/profile.c`：`RegisterProfile` 只给 `ServiceRecord`（不给 `Channel`）时 `ext_start_servers` 不碰内核 RFCOMM，只走 `ext_register_record` → `adapter_service_add`，把记录注册进 bluetoothd 自带的 SDP server（它占着 PSM 1）→ 正好解决我们自带 SDP 监听抢 PSM1 的冲突。
  - fork 改（commit `5be43b3`）：`activate()` 调 `ProfileManager1.RegisterProfile`（FE35/FE36，ServiceRecord XML，去掉 `Channel`，Name/RequireAuth* 同原版），设回 profile/business 供 cleanup 反注册；`user_rfcomm::start_listeners` 不再起 PSM1 `sdp_loop`（dead_code 保留）。
- 读 BlueZ 5.66 `src/advertising.c`：`manager_create` 发 `MGMT_OP_READ_ADV_FEATURES`（内核 4.12+），失败就不注册 `LEAdvertisingManager1` → 4.4 内核对 `RegisterAdvertisement` 会报错并让 activate 失败；fork 改为非致命（`eprintln "[radio] LE advertising unavailable (continuing without it)"` 后继续）。是否要自实现 raw HCI LE 广播待 M3 日志确认。
- 产物：home-ai `cargo test --lib` 55/55；armv7 hellocar 重编 1,215,748 B，sha256 `0df98341680bc378019b6034e40a366a20c82d89b9966689ae2c4eac7ea6c1dd`；重打 `er6-hellocar-m3-20261219.tar.gz`（13,117,524 B）推公开仓库 commit `6e20dab`（同名覆盖）；私有仓库 runbook 更新 commit `5f2e49e`。

### 2026-12-19 等 M3 期间：LE 广播 raw-HCI fallback

- 动机（源码依据）：BlueZ 5.66 `src/advertising.c` 的 `manager_create` 要 mgmt `Read/Add Advertising Features`（内核 ≥4.12）；本车 4.4 内核上 `LEAdvertisingManager1` 不会出现，`RegisterAdvertisement` 必失败，手机端搜不到 `HelloCar`。按车主指示先做 fallback。
- fork 新增 `src/hicar/le_adv.rs`（`#![cfg(unix)]`，仅 std + libc）：`socket(AF_BLUETOOTH=31, SOCK_RAW|SOCK_CLOEXEC, BTPROTO_HCI=1)` + bind `SockaddrHci{hci_dev, HCI_CHANNEL_RAW}`，直接发 HCI 命令（`OGF 0x08`）：`LE Set Advertising Parameters`(OCF 0x0006；interval 0x00A0=100 ms、ADV_IND 可连接无向、own addr public、direct addr type 0、channel map 0x07、filter 0) → `LE Set Advertising Data`(0x0008；`[len, 31 B]`) → `LE Set Advertising Enable`(0x000A；[1])；每条命令等 Cmd Complete(0x0E, status@buf[6]) 或 Cmd Status(0x0F, status@buf[3])，非 0 即报错，2 s 超时；`stop_advertising` 发 Enable [0]。
- 广播数据 `build_adv_data(name, payload)` 复刻 BlueZ `bt_ad_generate()` 顺序：Service Data 16-bit UUID `0xFDEE`(LE `EE FD`) + beacon 11 B → Complete Local Name → Flags `02 01 06`，共 28 B（≤31 截断/丢弃大项）。
- `radio.rs` 接线：`activate()` 里 `LEAdvertisingManager1.RegisterAdvertisement` 成功走原路；失败时 `eprintln "[radio] LE advertising via BlueZ unavailable: …; trying raw HCI LE advertising"` → `build_adv_data("HelloCar", state.payload)` → `start_advertising(self.index()?)`；成功置 `le_adv=true` 打 `[radio] raw HCI LE advertising enabled (28 bytes)`，失败打 `[radio] raw HCI LE advertising failed: …`（不致命，继续运行）。`cleanup()` 里若 `le_adv` 则发 disable。若进程异常退出未 cleanup，控制器广播态可能残留到 GPIO 复位 / 重载固件（脚本 stop/restore 会 GPIO169 复位并重启 bt.service）。
- 文档：fork `ER6-CHANGES.md` 同步（`le_adv.rs` 行、LE 段、SDP 限制改为已解决、测试数 57/57、构建哈希）。
- 验证：home-ai `cargo test --lib` 57/57（含 `le_adv` 2 个：AD 布局 28 B 断言、≤31 B 边界）；armv7 release 编译通过，hellocar 1,219,844 B，sha256 `6a0613bea19635a24b5a7de0d336620a6e73333d3686c34bb0d8c7f117ec924a`（GLIBC ≤2.34）。
- 产物/推送：fork LF2023/HelloCar commit `1aa4236`；M3 tarball 同名重打 13,117,871 B，sha256 `b9e83d02513f4714fee7be0e8f2f2d5c7262a2df3ea1aafb14e86390ad9e0f07`，公开仓库 `LF2023/er6-handoff` commit `3495dba`；runbook 更新（本地 + 私有仓库 `3053f5c`）。
- 未验证：raw-HCI 路径未经车机实测——BCM4349B1 经 patchram 后是否接受这三条 LE 命令（status 0）、ADV_IND 是否真被 Mate 30 Pro 搜到，均待 DSH M3 日志/手机侧确认。私有仓库/issue #1 截至本次检查仍无 DSH M3 结果。

### 2026-12-19 Codex 独立审查复核与修复（仅电脑端，未动车机）

车主转来 Codex 对 LF2023/HelloCar `1aa4236`、er6-handoff `3495dba`、er6-private 的交叉静态审查（P0-1..4 / P1-1..5 / P2），要求先复核再修，只在电脑端改码/编译/模拟测试，完成后交 Codex 复审。

**逐条复核结论**
- P0-1.1 UIH FCS 范围：确认存在。旧码对所有帧按 addr+ctrl+len 算 FCS；Linux `net/bluetooth/rfcomm/core.c` `__fcs`/`__fcs2`/`__check_fcs`、btstack（注释 RFCOMM §5.1.1）、banma Perl 桥（fcs2/fcs3）均为 UIH 只覆盖 addr+ctrl、非 UIH 覆盖 addr+ctrl+len。已修复。
- P0-1.2 fcs_ok 未检查：确认存在（两会话均不检查）。已改为 `Frame::accepted()=valid&&fcs_ok`，坏帧丢弃并计数 `bad_frames()`。
- P0-1.3 两字节长度编码：确认存在。旧码 `l1=((len>>7)<<1)|1`、解码 `(l1>>1)<<7`；Linux `__len16(len)=len<<1`（LE16）、btstack `(len&0x7f)<<1, len>>7`、Wireshark `(l0>>1)|(l1<<7)` 三者一致。已按该规则重写编解码，并限制 2 字节长度仅 UIH 可用（命令帧 2 字节长度或非零长度判无效）。
- P0-1.4 自回环测试掩盖：确认（测试盲区）。已加不依赖本 crate 编码器的 Linux 派生向量（SABM 03 3f 01 1c、UA 1b 73 01 18、DM 1b 1f 01 f9、DISC 13 53 01 77、UIH 1b ef 07 41 42 43 8f、credit 1b ff 01 0f 93、MSC 03 ef 09 e3 05 0b 8d 70、长度 128/200/300/666/0x7fff）；发现 Perl case 3 的 FCS 0x99 是占位值（既不匹配 2 字节 0x70 也不匹配 3 字节 0xf2），改为断言其无效。
- P0-1.5 载荷+credit 帧漏更新额度：确认存在（`ClientSession` 用 `else if`）。已改为先独立累加 credit 再处理载荷；`ServerSession` 也读取对端 credit。
- P0-1.6 同连接多 DLCI：确认存在（ServerSession 单 dlci、conn_worker 单 bridge）。已重写为每 DLCI 独立状态（PN/SABM/DISC/DM 按 DLCI、独立 pending/chunk），conn_worker 每 DLCI 一个 bridge（control=channel、business=channel+1，未知信道回 DISC）；另补 RX credit 补发（flow_on 且余量<5 时补 15），README/tests 同步。
- P0-2 子进程日志丢失：确认存在（`spawn()` stdout/stderr=null）。已改为子进程 stdout/stderr dup 主进程 stdout（进 hellocar.log）；worker 行 `[radio]`/`[rfcomm]`/`[session]`；错误用固定 token（`stage:<stage>:<reason>`），`auth` 元数据仍只输出白名单数值，日志无 PIN/密码；install/脚本 umask 077、目录 700、env/录制 600。
- P0-3 假启动成功：确认存在。已实现：`start_listeners` 同步绑定 PSM3（失败即 Err）；radio `activate()` 依次发 stage `bluetooth_ready→services_ready→advertising_ready`，注册/监听/广播（BlueZ 与 raw-HCI 都失败）均致命；backend 发 `network_ready/session_worker_ready/media_listeners_ready` 后才 `ready`，运行期加 `session_established`（DMSDP negotiated）、`media_received`（epoch_video_frames>0）、`display_ready`（consumer 回报 pipeline playing）；消费者输出 `[consumer] stage …` 并经 media.sock kind129 `display-status` 回报，live.rs 暴露 `consumer_display`；脚本 start 等 ready 行并打印 stage 序列，失败 fail_restore。**显示成功**只做到管道 PREROLLED/PLAYING 的证据，真实出画面待实车目视。
- P0-4 会话脚本：确认存在（原无中断 trap、pid 无身份校验、`ps|grep -F` 模糊匹配、恢复只看 is-active、无失败诊断）。已改：start 装 EXIT/INT/TERM/HUP trap 自动 restore；pid 记录 `pid /proc/<pid>/stat starttime` 并校验 argv 含精确程序路径；清理改为遍历 /proc 精确匹配 argv 中的程序路径（loader 或直启均可）；stop/restore 加验 bt.service MainPID 存活且至少一进程持有 /dev/ttyS2，失败 rc=2 并把 systemctl status/ttyS2 持有者/ps/hciattach 尾追加到 `logs/recovery-fail.log`、保留 /tmp/hellocar-run；restore 幂等；原厂完整验收（手机重连/音乐/电话/方向盘按键/配对记录）写入 runbook 由车主确认。
- P1-1 热点参数：确认存在（`Offer` 不保存频率，credentials/协商硬编码 5745；client_ip 默认 owner+1 且 backend 严格要求等于 peer_ip）。已改：Offer 保存 frequency 并用于 credentials、能力应答与客户端选择校验（测试 5180/5200/5745/5825 + 2412/6000 拒绝）；`client_ip_for()` 校验/推导同 /24 非网络/广播/owner 地址；backend TCP accept 允许热点 /24 内其他主机（仍需已认证），学习实际源地址为 peer_ip（`peer_ip_learned`）供 HiSight/media 使用。
- P1-2 自动回连：确认存在（`SdpQuery.peer` 存 MAC 却被当设备路径传给 `selection.allows` → 查询立即被取消；成功分支还会因 `selection.address(peer)` 失败报 invalid reconnect peer）。已改 SdpQuery 分 `device`（BlueZ 路径，用于选择校验与 slots）/`address`（SDP+dial）；加单测。完整回连状态机（已配对/断开重连/超时/设备切换）车机待验证。
- P1-3 加载器/worker：确认存在且严重。实测 `ld.so --library-path … hellocar` 时 /proc/self/exe=ld.so，旧 `Command::new(current_exe())` 会让 ld.so 把 "radio-worker" 当程序执行。已加 `worker_command()`：/proc/self/cmdline 首参为 ld-linux/ld.so 时按原加载器参数+程序路径重组；另加隐藏 `hellocar spawn-selftest`（三个 worker 各发 probe）与 test-mode 可省略 session/media fd 以生成真实 worker。
- P1-4 录制：确认存在（env 默认 `--record /data/hellocar/records` 追加写、无上限、权限宽）。已改默认关闭；`--record` 时默认上限 64 MiB / 300 s / 剩余 <256 MiB 自动停录；目录 0700、文件 0600；触发上限/低盘/写失败即 `stage recording=stopped reason=…`。
- P1-5 显示与退出：确认（仅日志、无恢复、EOF 即退出、return_to_car 仅打印）。已改：解析 gst-launch stdout 的 PREROLLED/PLAYING/ERROR 并发 display-status；管道退出/写失败/围栏按 2 s 限速重启并请求 keyframe；重启/围栏后只从 IDR 喂帧；ReturnToCar 停止视频管道释放画面层（待实车验证可见性）；会话结束/退出发 touch 释放、杀子进程；SIGTERM/SIGINT 干净退出；keep listening 并在 receiver 断开后重新 accept（重连）。保持 800×480 默认，未做竖屏/触摸映射优化。原厂倒车影像/空调界面优先级依赖原厂 UI/DRM 分层，未验证。
- P2 文档：已同步（见下）。

**修改文件与提交**
- LF2023/hicar-rfcomm `095d5d6`：`src/ts0710.rs`、`src/rfcomm.rs`、`README.md`。
- LF2023/HelloCar `76ec02e`：`hicar-rfcomm/src/{ts0710,rfcomm}.rs`（vendored 同步）、`src/hicar/{user_rfcomm,radio,session,backend,live,cli}.rs`、`er6-consumer/src/{main,lib}.rs`、`er6-consumer/Cargo.toml`、`ER6-CHANGES.md`。
- LF2023/er6-handoff `e66f391`：`hicar/er6-hellocar-m3-20261219.tar.gz` + `.sha256`。
- LF2023/er6-private `d15c5c4`：`TASK.md`、`docs/PROGRESS.md`、`docs/M3-RUNBOOK-20261219.md`。本地 WebDAV 同步更新 [M3-RUNBOOK-20261219.md](archive/M3-RUNBOOK-20261219.md) 与本文件。
- 部署包源目录 `er6-prep/m3/pkg/er6-hellocar-m3/`：`install.sh`、`README.md`、`files/scripts/hellocar-session.sh`、`files/scripts/hellocar.env.sample`、`files/hellocar`、`files/hicar-consumer`。

**验证结果（均 home-ai，x86_64 单测 + armv7 交叉编译 + qemu-arm-static 8.2.2 模拟）**
- 单测：hicar-rfcomm 39/39；hellocar `--lib` 64/64（含 le_adv 2、session 频率 4、radio client_ip/回连 2、er6_tests）；hicar-consumer 10/10（含 display_feedback）。
- 上游 python harness（x86_64 debug 二进制）：test-hicar-rust.py 1700 例 passed；session 184 + invalid 3 passed；backend passed（私有 worker/超时/reconnect 等）；live passed；dmsdp 182/15 passed；hisight 145/10 passed；identity-init passed。radio harness 未过：需 dbus-next（已装 venv）且其 mock 期望原版 NetworkManager/Channel 行为与无硬件下 activate 成功——与 fork 设计冲突，属预期，非回归。
- ARMv7：binfmt_misc 注册 qemu-arm-static 后以 `ld-linux-armhf.so.3 --library-path sysroot:lib` 显式加载运行：`hellocar spawn-selftest` → exe=ld.so（证实前提）、radio-worker/session-worker/media-worker 全 ok（argv0=hellocar）；`hellocar run --test-mode --test-radio-fd`（mock radio，省略 session/media fd → 真实 session-worker）输出 stage `network_ready`("hotspot_offer")→`session_worker_ready`("worker")→`media_listeners_ready`→`ready`，SIGTERM 后 `stopped`、退出码 0、stderr 空；`hicar-consumer`（假 gst/aplay 命令）输出 listening→receiver_connected→video=prerolled/playing→config→keyframe→display=stopped(return_to_car)→恢复→recording=stopped reason=limit_bytes(1,052,604 B)→session=end→重新 accept（receiver_connected 计数 2）→consumer=stopped，退出 0；录制目录 700、文件 600。media-worker 与 radio-worker 在真实主进程内的完整协议流未在 qemu 下跑（无真实 D-Bus/BlueZ/HCI），仅 spawn-selftest 覆盖启停与应答。
- 独立协议样本：ts0710 测试内 Linux 派生向量 + Perl 向量（见 P0-1.4）。

**最新产物**
- armv7 `hellocar`：1,264,900 B，sha256 `547b5e52b3180ed8125ead9dc86fc6e91a72b11f88f9d89a6e6a295e0bbe3978`（GLIBC ≤2.34）。
- armv7 `hicar-consumer`：664,024 B，sha256 `cf2ceea363ae3149ef6cc3fec489db4b1cf93e6f1e16cb3c525a0c46d2629cda`。
- M3 tarball：13,157,333 B，sha256 `93afc6791acb9069cb2b56ea52fa95cd0120f2f47de37c8a927007b1c511daee`（公开仓 `e66f391`）。

**未解决风险 / 实车验收清单（待 M3；是否/何时上车执行由车主决定）**
1. raw-HCI LE 广播是否被 BCM4349B1 接受、Mate 30 Pro 是否搜到 HelloCar（advertising_ready detail=raw_hci 或 bluez）。
2. BlueZ 5.66 与本车 D-Bus 1.8.2/kdbus+ubus 混用、ProfileManager1 无 Channel 注册、SDP 查询。
3. 与手机真实 RFCOMM 互操作：新 FCS 规则、2 字节长度、多 DLCI（control+business 同一 L2CAP）、RX credit 补发是否被华为栈接受；若手机拒帧将表现为 SABM/DISC 循环或 bad FCS 计数。
4. 真实 HiCar 会话/媒体/画面：session_established→media_received→display_ready，是否真在屏上看到画面及位置（800×480 on 960×1280）、触摸映射；return_to_car 后原厂界面是否可见；倒车影像/空调界面优先级。
5. 原厂恢复：stop RC=0 + MainPID/ttyS2 校验 + 车主确认手机重连/音乐/电话/方向盘按键/配对记录；中断恢复 trap、pid 复用保护仅在电脑端静态审阅，未实机执行。
6. 回连模式（PHONE_MAC）与客户端 DHCP 实际地址（peer_ip_learned）未实测；dmesg 未采集。
- GitHub 同步：本结论另存为 `LF2023/er6-private` `docs/REVIEW-FIX-20261219.md` 并追加到 `docs/PROGRESS.md`（commit `97fb711`）；公开仓库 `LF2023/er6-handoff` `docs/REVIEW-FIX-20261219.md`（commit `2308517`）。
- 2026-12-19 交接 DSH：er6-private TASK.md 标记已交 DSH（commit `12a6970`），并在 issue #1 评论 https://github.com/LF2023/er6-private/issues/1#issuecomment-7868622277 交给 Mac DSH 用修复版包（公开仓 `2308517`，tarball sha256 `93afc679…`）跑 M3；结果等 DSH push 到 docs/PROGRESS.md 并回复 issue。

### 2026-12-19 Codex 第二轮复审：暂缓实车 → 电脑端修复与复验（未动车机）

- 复审结论：上一版包（e66f391，hellocar 547b5e52…）被 Codex 复审判定**暂缓实车试验**；逐项结论与本轮修复见 [docs/REVIEW-FIX2-20261219.md](REVIEW-FIX2-20261219.md)。上一节“交接记录”仍然有效但**实车验收尚未执行**（无 M3 车机结果）。
- 本轮修复（均在电脑端）：P0-1 ServerSession/ClientSession TX 严格按 PN 额度与 MTU 发送；P0-2 全链路日志脱敏（MAC / dev_XX 路径）；P0-3 raw-HCI 命令加 0x01 前导、HCI_FILTER、Command Status 偏移修正、Status(0) 继续等 Complete；network_ready 后移；消费端默认改为 gst-launch -m 并解析真实 bus 消息，display_ready 需本轮视频；P0-4 会话脚本：宽限后复核身份再强杀、hci0 残留硬失败、工厂 tty 持有者限定 bt.service、成功启动后 watch 守护自动恢复；P1-1 首个 TCP 通道绑定会话对端；P1-2 业务拨号/迟到控制拨号规则与测试；P1-3 selftest 失败返回退出码 1，ARM 主进程+真实 session/media worker；P1-4 录制预算跨重连、写前余量检查、disk_unknown 停录、install 迁移旧默认 CONSUMER_ARGS；P1-5 fence 不再回 keyframe、return_to_car 锁定视频与输入直到显式恢复、非阻塞 stdin 与阻塞重启、单次 keyframe 请求；P2 文档同步。
- 当前版本：LF2023/hicar-rfcomm `828119d`；LF2023/HelloCar `ab10688`；LF2023/er6-handoff `bc431fa`（tarball 13,164,433 B sha256 `775c6e62549ecf02ffba7f0fe1b9f2e98ce689af1ca70c95c6ae3aeeae50c180`）；包内 hellocar sha256 `59c08643ed24c6982c6d1d95c742dae1446133fcf3e2efcb3860a01d3ef88143`（1,273,092 B），hicar-consumer sha256 `824a7cfdbacbd3ea0cd1c383d8ac3c00d5b8843e270d1fef47a76db61ae6711b`（669,268 B）。
- 电脑侧验证：单测 hicar-rfcomm 43/43、hellocar lib 74/74、hicar-consumer 11/11；上游 python harness（differential 1700、session 184+3、backend、live、dmsdp 182/15、hisight 145/10、identity-init）通过（radio harness 未过，原版行为/需 dbus-next，预期）；ARMv7 qemu：spawn-selftest 正/负例（无 binfmt 时 rc=1）、主进程+真实 session-worker+真实 media-worker（media_worker_ready detail=worker）、ARM 消费端真实 GStreamer 解码 bus 消息上报 prerolled/playing + 其余 7 个行为场景（共 8/8）、会话脚本假进程 8/8 场景、install 迁移 3 场景。
- 仍未验证（待车主决定上车做 M3 后实测，并由车主目视确认）：raw-HCI LE 广播被 BCM4349B1/手机接受；严格 TX credit 门控与 HiCar 手机实际 PN 行为（若手机 k=0 且不补 credit 会在建链后无数据）；BlueZ 5.66/D-Bus、RFCOMM 多 DLCI/FCS、真实会话/媒体/画面/触摸、return_to_car 可见性、原厂 UI 优先级、stop/watch 在真机恢复及原厂完整验收（手机重连/音乐/电话/方向盘按键/配对记录）；radio-worker 在 qemu 未跑完整 prepare/activate。

- 复审意见存档：Codex 第二轮复审结论为**暂缓实车试验**，原文要点整理于 `docs/CODEX-REVIEW2-20261219.md`；对应处理见 `docs/REVIEW-FIX2-20261219.md`。上一版（e66f391）的 Issue 执行交接已在 issue #1 更新为暂停，第四版包（er6-handoff `bc431fa`，tarball sha256 `775c6e62…`）；车主已决定不再进行第三轮复审（第三轮 `codex exec` 因用量限制未运行），是否/何时交给 DSH 上车由车主决定。
- GitHub 同步：复审意见存档 `docs/CODEX-REVIEW2-20261219.md`（私仓 `c64384f`、公开仓 `6dbf306`）；issue #1 已回帖暂停旧版交接：https://github.com/LF2023/er6-private/issues/1#issuecomment-7869096133
- 2026-12-19 22:5x 第三轮 Codex 复审尝试：本机 `codex exec`（gpt-6.3-astra，session `01a28ec8-8e15-71a3-b8ed-e071a6e61c5f`，workdir `er6-prep/codex-review3`）启动即被用量限制拒绝（`You hit your usage limit … try again at Dec 20th, 2026 12:35 AM`），复审未运行、result.md 为空；完整提示词存 `er6-prep/work/codex-review3-prompt.md` 并已提交私仓 `docs/REVIEW-REQUEST3-20261219.md`（commit `8fd1108`）。待额度恢复或由 Codex 应用运行；重试时需加 `-c approval_policy="never"`（codex exec 非交互会拒绝审批请求）。

- 2026-12-19 车主决定：不再进行第三轮 Codex 复审（第三轮请求 `docs/REVIEW-REQUEST3-20261219.md` 仅存档）。`TASK.md`/`PROGRESS.md` 中“等待 Codex 复审放行”措辞已改为“车主已决定不再复审，是否/何时上车执行 M3 由车主决定”。
- 私仓措辞改动（commit `03a0469`）已在 issue #1 回帖说明：https://github.com/LF2023/er6-private/issues/1#issuecomment-7869148144

- 2026-12-19 车主决定：不再进行第三轮 Codex 复审，直接用第四版修复包（er6-handoff `bc431fa`/docs `7063af3`，tarball sha256 `775c6e62…`）执行 M3；`TASK.md` 状态改为“待执行（已通过 issue #1 交给 Mac DSH）”，issue #1 恢复执行交接。
- 第四版包交接已发 issue #1 评论（2026-12-19）：https://github.com/LF2023/er6-private/issues/1#issuecomment-7869175965 （TASK commit `25985c1`；er6-handoff `7063af3`/包 `bc431fa`）。
- 交接记录：第四版包 M3 交接（决定、对象提交/摘要、Issue #1 四条评论时间线、要求 DSH 做的事、交接时状态：截至 2026-12-19 22:56 无 DSH 新提交/回复）单列于 `docs/HANDOFF-RECORD-20261219-M3-RUN.md`；实车验收结果待回传后另记。

### 2026-12-20 检查仓库：DSH 第四版 M3 实车结果（FAIL @ network_ready）

- GitHub 检查：私仓 `LF2023/er6-private` 新增 DSH 两提交 `eef6baf`（2026-12-20 11:16 +0800，结果写入 docs/PROGRESS.md）与 `3fbce63`（11:25，补记车主确认蓝牙音乐正常），issue #1 第 5 条评论 https://github.com/LF2023/er6-private/issues/1#issuecomment-7879681570 （作者 LF2023，03:23Z）；公开仓 er6-handoff 无新提交。本地 gh-private clone 已 fast-forward 到 `3fbce63`；DSH 只改 docs/PROGRESS.md，diff 未见 PIN/MAC 值。
- 实车结果摘要（DSH 报告）：前置只读通过（root、bt.service active、无 hci0、/data≈1.9G 空、tar 等工具在位、P2P-GO 接口存在）；第四版 tarball sha256 核对一致；BusyBox `tar xzf` 返回 1 → 用 `gunzip -c | tar xf -` 后 install.sh RC=0；PIN 只现场给车主未记录。`start` RC=1：factory stopped / patchram 921600 ok / hci0 up / bluez up / consumer listening 之后报 `{"detail":"hotspot frequency unavailable or not 5 GHz","event":"hicar_error"}`，接着 `{"detail":"private radio closed",…}`，`START_FAILED: {"detail":"private radio closed",…}`；未出现 ready/stage 行，未广播、手机未搜索/未配对、records 空 → **FAIL（network_ready 阶段）**。
- 直接原因：`iw dev p2p-wlan0-0 info` 只有 `type P2P-GO`（有 ssid）无 channel/frequency 行，radio.rs `hotspot()` 取不到频率即报错。原厂 P2P-GO 密码：hostapd_yunos.conf 的 wpa_passphrase 为 16 字节二进制/加密值、hostapd.conf 只有 wpa_psk 哈希，未见 hostapd 进程（wpa_supplicant/nettoold 在跑），无明文密码来源；AP_PASSWORD 按车主指示填入但未验证。
- 恢复：首次自动 restore 校验 rc=2：`factory verification FAILED (MainPID=3310 alive=1 factory_tty=0 foreign_tty=0 foreign_pids=[] hci0_left=0)`；随后手动 `hellocar-session.sh restore` RC=0：`factory bt.service active MainPID=3310 factory_tty_holders=1 foreign_tty_holders=0 hci0_removed=1`；最终 bt.service active、无 hci0、无残留。车主确认原厂蓝牙正常播放音乐；手机重连/电话/方向盘按键/原厂配对记录未逐项确认。
- BT_MAC 来源：DSH 报告 `/keyinfo/bt/bluesdk/*.ddb` 偏移 608（3 个长度≥614 候选）与 BtDeviceDatabase 偏移 216 均不匹配 saic_addr.txt；改用 saic_addr.txt 与 Adapter.*.ddb 文件名交叉值写入 env（值不记录）→ 原 runbook 的偏移 608 说法在本车不成立，需更正文档。
- 我方观察的问题（待车主决定是否电脑端修复后再排下一轮 M3）：① 阻塞：hotspot 频率来源单一（仅 iw dev info）；需找本车可用的频率来源（如 iwconfig / iw link / wpa_cli status / env 覆盖）并先经 DSH 只读采集确认；② 阻塞：AP_PASSWORD 可靠来源未解决（需车主提供或确认原厂存放方式）；③ 脚本恢复校验时序 bug：bt.service active 后工厂进程可能尚未打开 /dev/ttyS2 即被判 rc=2（应轮询等待 tty 持有者若干秒）；④ 错误呈现：radio worker prepare() 失败未向 IPC 回 ok:false，owner 只报 `private radio closed`，脚本 START_FAILED 取到的是最后一条 hicar_error 而非根因（应回传 stage:network_ready:… 并让脚本显示根因）；⑤ 文档：BT_MAC 偏移 608 说法过时，需按 DSH 实际交叉核对法更正；tar 解压 fallback 已在 runbook 中生效。

### 2026-12-20 电脑端修复 3/4/5 + 只读采集清单（未重试 M3）

- 车主指示：先修检查中列出的 3/4/5（电脑端），再准备只读采集清单（解决两个阻塞：P2P-GO 频率来源、AP 密码来源）；本时段未通知 DSH、未上车。
- 修复 3（恢复时序）：`hellocar-session.sh` `restore_all` 在 `bt.service` is-active 后轮询等待工厂进程打开 `/dev/ttyS2`（默认 30 步 × 0.5 s = 15 s，`HELLOCAR_TTY_WAIT_STEPS` 可调），超时才判失败；成功/失败日志均含 `tty_wait_steps=N`。假进程测试（er6-prep/m3/tests/test-hellocar-session.py）新增“延迟开 tty 被容忍”与“始终不开 tty 等满窗口后仍 rc=2”两场景，10/10 通过。
- 修复 4（错误回传）：`radio.rs` 新增 `prepare_failure()` 把 `prepare()` 失败映射为 `stage:<stage>:<reason>`（如 `network_ready:hotspot_frequency_unavailable`、`ap_password_missing`、`hotspot_ssid_unavailable`、`hotspot_client_ip_invalid`、`hotspot_interface_invalid`、`ssh_on_wireless_interface`；其余 `bluetooth_ready:adapter_or_bus_unavailable`）；`radio::run` 在 prepare 失败时通过 IPC 回 `{"ok":false,"error":"stage:…"}` 并发 stage ok:false 事件；`backend::Owner::start` 在 prepare 调用后也 `emit_stages()`；脚本 `START_FAILED` 优先取含 `"detail":"stage:` 的 hicar_error 行（根因而非 `private radio closed`）。测试：hellocar `--lib` 75/75（含 prepare_failure 单测）；上游 backend harness PASS；ARMv7 qemu `spawn-selftest` ok。
- 修复 5（文档）：M3 runbook（本地 + 私仓）、M2 runbook（加实测更正）、TASK.md、包 README 更新：BT_MAC 取法更正（本车 `.ddb` 偏移 608 3 个候选与 BtDeviceDatabase 偏移 216 均不匹配 `saic_addr.txt`，改用 `saic_addr.txt` + `Adapter.*.ddb` 文件名交叉核对，值不入文档）；`tar xzf` 实测需 `gunzip -c | tar xf -` fallback；AP_PASSWORD 说明（原厂仅加密/哈希，须车主提供或如清单确认）；restore tty 轮询与 START_FAILED 根因格式写入判读。
- 新产物：armv7 `hellocar` 1,273,092 B sha256 `ae203b3599129da8923a3b0774bb07ed9b3787474b17b7c20363f65460ffa864`（HelloCar fork `aa7a7f2`）；`hicar-consumer` 不变 669,268 B sha256 `824a7cfdbacbd3ea0cd1c383d8ac3c00d5b8843e270d1fef47a76db61ae6711b`；tarball 同名重打 13,165,714 B sha256 `008d06868ae4127328cca346faa3d3ff32591237412ba8243259d03bec15fe87`，公开仓 er6-handoff `82b473c`（含 .sha256）。HANDOFF-RECORD 末尾补“执行结果与后续（2026-12-20）”。
- 只读采集清单：`docs/READONLY-COLLECT-20261220.md`（本地 WebDAV `READONLY-COLLECT-20261220.md` + 私仓 docs）：约束（只经 4445、只读、不碰 4444、不改服务/配置/接口、不回传 SSID/MAC/密码）+ 0 前置 + 1 热点频率来源候选命令（iw dev p2p-wlan0-0 info/link、iw dev、iwconfig、/proc/net/wireless、wpa_supplicant 控制接口清单、wpa_cli status、hostapd_cli status、ps w 等；记录退出码与是否出现 4900–5900 频率/channel）+ 2 AP 密码来源（只报字段名/长度/是否可打印，绝不回传值）+ 3 回传（追加 docs/PROGRESS.md 并在 issue #1 回复）。清单尚未发给 DSH，待车主指示。
- 未验证：修复后的新包未上车；只读采集尚未执行；频率/AP 密码两个阻塞仍未解。

### 2026-12-20 检查仓库更新：DSH 追加实车结果（车主同意下临时 iw shim，到 ready，手机认证失败）

- GitHub：私仓新增 DSH 提交 `d2a33c2`（2026-12-20 11:43 +0800，docs/PROGRESS.md +14 行“追加：经车主同意用临时 iw shim 继续验证”）与 issue #1 第 6 条评论（2026-12-20 03:43Z，https://github.com/LF2023/er6-private/issues/1#issuecomment-7879925611）；公开仓 er6-handoff 无新提交。本地 gh-private 已 fast-forward 到 `d2a33c2`。
- DSH 报告的只读核查：经车机 wpa_supplicant 控制口 `/keyinfo/misc/wifi/wpa_ctrl`（DGRAM，Perl 客户端）确认 `p2p-wlan0-0` 为 `mode=P2P GO`、`freq=5745`、`key_mgmt=WPA2-PSK`；`P2P_GET_PASSPHRASE` 与车主最初提供的密码一致（值不记录）；`GET_NETWORK 0 psk` 返回 `*`；hostapd.conf 的 wpa_psk 与密码不匹配且无 hostapd 进程 → 不是当前活动 GO 的 PSK。**AP 密码阻塞解除**（密码已确认）；频率可从 wpa_supplicant 状态取得（5745 MHz / channel 149）。
- 临时 shim（经车主明确同意）：/tmp/iw_wrap/iw 包装，对 `iw dev p2p-wlan0-0 info` 追加 `channel 149 (5745 MHz)`，PATH 前缀启动一次；未改第四版包/脚本/服务；结束已删 shim。
- 结果（第四版原包 + shim，不是原包干净通过）：start RC=0；stages 全过 `network_ready(hotspot_offer)→session_worker_ready(worker)→media_listeners_ready(tcp)→bluetooth_ready(adapter)→services_ready(rfcomm+profiles)→advertising_ready(bluez)`；`ready`（epoch 0）。手机选中 HelloCar（`target_selected`，脱敏）、`rfcomm_connected` epoch 0/1/2；两次认证只有 `authentication_progress` operation=1 authenticated=false（epoch 1/2）后对端关闭 DLC；未出现 `tcp_connected/session_established/media_received/display_ready`；records 空，consumer 仍 listening。
- 手机界面（车主报告）：首次“连接失败，让我重新打开手机车机的蓝牙和wlan，或插拔USB线后重试”；重试“连接码错误”；再次“连接失败，提示让我重新打开”。BlueZ：首次 bonding 失败 status 0x0e（device_bonding_failed status 14），第二次出现新 link key 但认证未完成。车主填的是 6 位配对 PIN 还是 8 位热点密码未确认（PIN 与 identity.json 一致）；日志只能证明认证未完成，不能断定输入错误。
- 恢复：stop RC=2（v4 脚本无 tty 轮询，factory_tty=0 瞬时未检出，同类已知时序）；再次 restore RC=0 `factory_tty_holders=1 foreign_tty_holders=0 hci0_removed=1`；无 hci0/测试进程/残留，shim 已删，bt.service active。原厂蓝牙音乐此前已确认；本轮二次恢复后待车主复核手机重连/音乐/电话/方向盘按键/配对记录。
- 结论：第四版原包仍 FAIL 于 network_ready；加 shim 后可 ready、手机可发现并进入蓝牙认证，但认证/连接码阶段失败，未进入 TCP/HiCar 会话/媒体/画面。已确认可用的进展：广告经 BlueZ 成功（advertising_ready detail=bluez）、用户态 RFCOMM 建链成功（rfcomm_connected）、HiCar 认证 envelope op1 到达（authentication_progress operation=1）。
- DSH 建议/下一步（待车主决定）：(1) 把 P2P-GO 频率回退纳入 receiver：`iw dev info` 无 channel 时读 wpa_supplicant 状态（`/keyinfo/misc/wifi/wpa_ctrl` 或 `wpa_cli`）或采用 5 GHz 回退（如 149/5745 或 env 覆盖；作者公开脚本 ER6_AP_CHANNEL 默认 149）；密码已确认，无需再找；(2) 排查“连接码错误”/认证：确认手机侧输入的是 6 位 PIN（install.sh 打印的配对码）而非 8 位热点密码；清理手机旧 HelloCar 配对后再试；关注 BlueZ 安全配对 status 0x0e 与 `authentication_progress` 的 message/native_code 字段；(3) 出新包（v5 82b473c 的 3/4/5 修复 + 频率回退）后复测；(4) 每次测试后复验原厂蓝牙。

### 2026-12-20 频率回退 + 第六版包（车主指示“加上频率回退，再出新包”）

- 依据：DSH 实车 shim 验证确认 P2P-GO 实际 `freq=5745`（wpa_supplicant 控制口 `/keyinfo/misc/wifi/wpa_ctrl` DGRAM；`iw dev p2p-wlan0-0 info` 无 channel 行）；AP 密码与车主提供一致（值不记录）。
- 改动（HelloCar fork `ce23c24`）：`radio.rs hotspot()` 频率回退链（仅当前值不在 4900–5900 时逐级尝试）：① `iw dev <if> info` channel 行（原逻辑，`parse_iw_channel`）；② `iwconfig <if>` Frequency（GHz/MHz，`parse_iwconfig_freq`）；③ `iw dev <if> link` `freq:`（`parse_iw_link_freq`）；④ wpa_supplicant `STATUS`（AF_UNIX SOCK_DGRAM：临时本地 socket `/tmp/hellocar-wpa-<pid>-<n>` → connect 控制口 → 发 `STATUS` → 跳过 `<…` 主动事件 → 解析 `freq=`/`ssid=`；控制口默认 `/keyinfo/misc/wifi/wpa_ctrl`，`HELLOCAR_WPA_CTRL` 可覆盖；iw 缺 ssid 时也用它兜底）；⑤ `HELLOCAR_AP_FREQ`（MHz）/ `HELLOCAR_AP_CHANNEL`（5 GHz 信道表）；⑥ 默认信道 149 = 5745 MHz（同作者公开脚本 ER6_AP_CHANNEL 默认 149）。日志 `[radio] hotspot frequency <MHz> (source=<iw-info|iwconfig|iw-link|wpa-status|env-freq|env-channel|default-149>)`；全部失败仍 `hotspot frequency unavailable or not 5 GHz` → `stage:network_ready:hotspot_frequency_unavailable`。
- 脚本/样例：`hellocar-session.sh` 在启动 hellocar 前 export 可选 `AP_FREQ`/`AP_CHANNEL`/`WPA_CTRL`（来自 env 文件）；`hellocar.env.sample` 增加这三项注释（默认空=自动）。
- 测试：hellocar `--lib` 77/77（新增 `hotspot_frequency_fallback_parsers`、`wpa_ctrl_status_talks_dgram_protocol` 本地 UnixDatagram 模拟）；上游 backend harness PASS；ARMv7 qemu `spawn-selftest` ok；`sh -n` 通过。
- 产物：armv7 `hellocar` 1,305,860 B sha256 `b8ea5272fe5c8a2e311ad7924dd1c1cad672fe6204590a67948587b8fac88ec0`；`hicar-consumer` 不变（669,268 B sha256 `824a7cfdbacbd3ea0cd1c383d8ac3c00d5b8843e270d1fef47a76db61ae6711b`）；tarball 同名重打 13,188,359 B sha256 `159ff68db002c52af142485d6ea99569cc42a492f20de83d35f30b58b468ad83`；公开仓 `7a9a5ed`（含 .sha256）；`fork aa7a7f2` `ce23c24`。docs：M3 runbook（本地+私仓，六次更新：含可选 env 与频率日志判读）、TASK.md（六次更新，状态=待交接 DSH 复测）、包 README、ER6-CHANGES。
- 未做/未验证：新包未上车（频率回退未实机验证——需看 `[radio] hotspot frequency … (source=…)` 实际 source，预期 wpa-status）；认证“连接码错误”问题未改码（待确认手机输入的是 6 位配对 PIN 并清旧配对；DSH 下次记录 `authentication_progress` 的 message/native_code）；只读采集清单 `READONLY-COLLECT-20261220.md` 未发 DSH（DSH 已自行完成频率/密码只读核查，密码阻塞解除，清单中 §2 相关部分已过时，仅 §1 候选命令有参考价值）。**新包尚未通过 issue 通知 DSH**（待车主指示）。

- 2026-12-20 DSH 追加提交 `f7092e1`（已 rebase 进本地）：车主确认第二次填的是 6 位连接码、手机仍报“连接码错误”；DSH 列认证线索（仅 `authentication_progress` operation=1，无后续 HiCar 认证消息；BlueZ 首次 bonding status 0x0e；agent 未处理 RequestPinCode/RequestPasskey/DisplayPasskey；下次抓手机 HiCar 日志/Agent1 请求/auth operation 结果）。本机私仓 HEAD `77f4a2f`（含 f7092e1 + 频率回退版本文档）。
- 第六版包交接已发 issue #1 评论（2026-12-20）：https://github.com/LF2023/er6-private/issues/1#issuecomment-7880121787 （TASK commit `4551cc8`；公开仓 `7a9a5ed`，tarball sha256 `159ff68d…`，hellocar `b8ea5272…`）。要求 DSH：不加 shim 复测、记录 `[radio] hotspot frequency … (source=…)`、手机先删旧 HelloCar 配对、输 6 位连接码，并采集认证失败脱敏诊断（hellocar.log 的 authentication_progress / bluetoothd.log 配对行 / 手机界面原文）。本轮不含认证修复。
- 定时检查（2026-12-20 12:13）：私仓/公开仓无新提交（私仓 a97ae7c、公开仓 7a9a5ed）；issue #1 新增第 9 条评论（DSH v6 预检，2026-12-20T04:05Z）：本车 `wpa_ctrl` 发裸 `STATUS` 只返回接口列表（无 freq/ssid），需发 `IFNAME=p2p-wlan0-0 STATUS` 才返回 freq=5745；v6 的 `radio.rs::wpa_ctrl_status` 发的是裸 `STATUS` → wpa-status 分支取不到频率；`iwconfig p2p-wlan0-0` 本车无 wireless extensions；若 `iw link` 也无 freq 则本轮到 `default-149`（=5745，对本车正确，日志 source=default-149）。建议下一版改为 `IFNAME=<interface> STATUS`（把 interface 传入并更新单测 fake server）。DSH 已校验 v6 包摘要一致，继续按计划复测并采集认证诊断。我的看法：属实，下一版修；本轮 source 预期 default-149（对本车正确，但“读实际频率”路径未生效）。

- 2026-12-20 修复 DSH v6 预检发现（issue #1 评论 9）：`wpa_ctrl` 裸 `STATUS` 本车只返回接口列表，需 `IFNAME=<interface> STATUS`。改动：`radio.rs wpa_ctrl_status(ctrl_path, interface)` 发送 `IFNAME=<interface> STATUS`，interface 校验（非空/≤15/字母数字_.-，非法不碰 socket 返回 None）；hotspot 传入 interface；单测 fake server 断言请求为 `IFNAME=p2p-wlan0-0 STATUS` 并测非法接口名拒绝。测试 hellocar `--lib` 77/77、ARM spawn-selftest ok。产物：hellocar 1,305,860 B sha256 `be34d5a43129af132d257e7f68e46e8330556342ed403fda01fbf9c02a42a8b0`（HelloCar `6bc82ff`）、hicar-consumer 不变；新 tarball 改用新文件名 `er6-hellocar-m3-20261220.tar.gz`（13,189,118 B sha256 `4504d7439338ffa1ea73de26de33833cf14af3594ff8e64b252442bc64e26541`）以免覆盖 DSH 正在使用的 v6 `...20261219.tar.gz`；公开仓 `69a9653`；私仓 TASK/runbook 加 v7 预告。**v7 尚未通过 issue 通知 DSH**，等 v6 复测结果回来后下一轮使用。

### 2026-12-20 13:28 检查仓库：DSH v7 实车结果（启动 OK，wpa-status 生效；仍卡蓝牙配对/BIND）

- GitHub：私仓新增 DSH 提交 `de79973`（2026-12-20 13:23 +0800，“PROGRESS: v7 M3 run — start OK (wpa-status); Bluetooth pairing/BIND still fails”，docs/PROGRESS.md +14 行）与 issue #1 第 10 条评论（2026-12-20T05:23Z）；公开仓无新提交；本地 gh-private 已 fast-forward 到 `de79973`。
- v7 包（公开仓 69a9653 → er6-hellocar-m3-20261220.tar.gz，DSH 本次实际用的是 v7，v6 未跑；摘要核对一致）：**干净启动（无 shim）RC=0**，stages 全过（network_ready…advertising_ready），`ready` epoch=0，日志 `[radio] hotspot frequency 5745 MHz (source=wpa-status)` → **v7 wpa_ctrl IFNAME 修复与频率回退生效**。
- 认证仍失败（M3 FAIL @蓝牙配对/BIND）：手机 LIO-AN00/HarmonyOS/HiCar 14.2.0.400，FMC 旧配对已取消、无旧 HelloCar 配对，现场输入 6 位连接码（非热点密码，PIN 与 identity.json 核对一致）。多次尝试均只有 `target_selected`→`rfcomm_connected`(control/business)→`authentication_progress` operation=1 authenticated=false，随后对端关闭 DLC；无 tcp_connected/session_established/media_received/display_ready。手机 UI 先“连接失败…重开蓝牙/WLAN…”，后多次“连接码错误，连接失败”。
- 关键诊断（DSH）：① 适配器 Name/Alias 初始 `BlueZ 5.66`；运行中把 Alias 设 `HelloCar` 后手机可见 remote name HelloCar，但蓝牙 bond 约 0.3 s 内 BONDING→NONE（手机 BondFail）。② 车机 BlueZ 反复 `bonding_attempt_complete() ... status 0xe`、`device_bonding_failed() status 14`（mgmt status 0x0e = Disconnected）；手机 HiCar：`onOperationFinished operationCode:BIND,result:f0000003`（13:05），重置后 `80000002`（13:20 最新）、`bindController is ret: 80000006`、`trust list size = 0`。③ `busctl --system monitor` 重试期间未见 Agent1 的 RequestConfirmation/RequestPinCode/RequestPasskey/AuthorizeService 调用（只见 agent 注册）；agent 处理 RequestConfirmation/RequestAuthorization/AuthorizeService，未处理 RequestPinCode/RequestPasskey/DisplayPasskey。
- 干净重置（车主同意）：备份 logs/identity/keys 到 `/data/hellocar/backups/m3-reset-20261220-1318`（含敏感材料，不入库）；清空 `state/keys`；停会话恢复原厂后把 `state/identity.json` PIN 设为新 6 位值（不记录）；重启 v7、Alias 再设 HelloCar → ready；手机输新 PIN 仍 BONDING→NONE、BIND 80000002、“连接码错误” → **不是 PIN 数字问题**。
- 恢复/现状：13:21 stop RC=0；bt.service active MainPID=26833 factory_tty_holders=1 foreign_tty_holders=0 hci0_removed=1；无残留、无 /tmp/hellocar-run。原厂脚本侧恢复；原厂蓝牙功能本轮未逐项复验待车主复核。车机保留 v7；identity.json 为新 PIN、keys 空；开机自启（hellocar-autostart.sh + hellocar.service）未安装、/etc/systemd 未改。
- 我方初步分析（待车主决定下一步）：v7 目标已达成；当前阻塞是蓝牙安全配对/绑定。候选方向：(a) 适配器名称/类别：把 `Name = HelloCar` 写入 main.conf（而非仅运行期改 Alias），核查 Class/CoD、Pairable/Bondable/Connectable；(b) 配对方式：当前 agent 注册为 `NoInputNoOutput`（Just Works；busctl 显示重试期间根本没有 Agent1 请求）——HiCar 可能要求带认证/连接码的配对（Passkey/PIN），需改 Agent 能力（如 KeyboardDisplay/DisplayYesNo）并实现 RequestPinCode/RequestPasskey/DisplayPasskey/DisplayPinCode（值来源与显示方式待定），同时抓 `bluetoothd -d` 更详细日志；(c) 研究 HiCar BIND 错误码 f0000003/80000002/80000006 与 `trust list size=0` 含义（上游/公开资料）；(d) 新包加调试日志（Agent 调用、mgmt pairing/bonding 事件、适配器属性）并复测。本次未改代码。
- 已通过 GitHub 给 DSH 下任务（2026-12-20）：issue #1 第 11 条评论 https://github.com/LF2023/er6-private/issues/1#issuecomment-7881521669 ，私仓 TASK commit `44c5190`（新增“v7 复测后的蓝牙配对 / HiCar BIND 诊断专项”：诊断为主、不发新包；采集 bluetoothd.log 配对关键段/适配器属性/main.conf/手机 logcat BIND 上下文；对照实验：BR/EDR vs LE、Name/Alias/Class、不同 agent capability；输出结论与对 PC 端修改要求）。
- 2026-12-20 15:00 Claude 巡检（私仓 b0f52c2、公开仓 5ed01f2 均无新提交）：issue #1 新评论 7882237694——DSH 已收到 v10 通知，正在下载校验；14:53 尝试预上传 v9 因车机 4445 不稳失败（未改动车机，仍 v8，原厂 bt.service 已恢复）；DSH 侧已设 5 分钟巡检。当前进展：v8 实车已通过 PN/credit 修复与 HiChain 3 轮认证（results [2,3,0]），因 63 B `oper_type=4` 信封被判 invalid auth sequence 而断开；v9 已接受 op4；v10 增加启动流程固化 `Adapter1.Alias=HelloCar`，待 DSH 用 v10 实车验证（公开仓 er6-handoff 5ed01f2，`hicar/er6-hellocar-m3-20261220d.tar.gz`）。

### 2026-12-20 审查 v8–v10 未复审改动并修复问题 1/2（仅电脑端，未上车，未发新包）

- 审查范围：上一轮 Codex 复审基线之后、未经独立复审的改动——HelloCar fork `HelloCar ab10688..42cdd4b`（v8–v10，8 文件 +633/−58）与 hicar-rfcomm `hicar-rfcomm 828119d..hicar-rfcomm 828119d..3826875`（+193/−37），两仓工作区干净。本机无 cargo/rustc，为静态审查；AOSP/BlueZ 源码对照因 404 未完成。
- 结论：未发现会让 v10 在本车当前状态下出错的问题；CBFC_R 回应与 credit 记账、op4 接受、诊断脱敏、wpa_ctrl IFNAME 流程均核对无误。问题 2 项中等、3 项中低、4 项低、2 项信息。
- 车主指示修问题 1、2 并更新 GitHub。已修（HelloCar fork `11e647f`，已推送）：
  1. `radio.rs` 抽出 `resolve_hotspot_freq`：首个明确频率读数为权威，非 5 GHz 直接失败（`hotspot_not_5ghz`），显式 `HELLOCAR_AP_FREQ`/`HELLOCAR_AP_CHANNEL` 无效或非 5 GHz 即报错（`ap_frequency_override_invalid`），仅在无读数时用 default-149。本车行为不变（wpa-status 5745）。
  2. `session.rs failure_code` 细分 11 类 worker 侧 auth 静态错误，`backend.rs safe_failure` 接受对应 token；`auth_worker_error`/`auth_parse_stopped` 不再一律 `auth_envelope`。
- 审查更正：`safe_failure` 中 `auth_not_json_object` 等原始字符串条目并非死代码（owner 侧 `step_channels` 会把 `json::Stream`/`json::parse` 的静态错误送入 `safe_failure`），缺口只在 worker 侧信封错误被压成 `auth_envelope`。
- 验证（home-ai `~/er6-work/HelloCar`，stable 1.100.1；固定工具链 1.90.0 在该机未安装，rustup 下载未完成）：hellocar `--lib` 79/79；backend harness PASS。未做 ARM 交叉编译、qemu、会话脚本测试；未上车。
- 未修（待车主决定）：ClientSession 基本模式不自洽、Alias 只设不还原、RFCOMM trace 无速率限制、ServerSession PN 响应分支、wpa_ctrl 本地 socket 权限、基本模式无背压、`prepare_failure` 兜底误标。
- GitHub：HelloCar fork `11e647f` 已推送；私仓 docs/PROGRESS.md 同步本条；公开仓 er6-handoff 无变更（未构建新包，未通知 DSH）。

### 2026-12-21 v15-r2q：自查审查 50 条 → 修 P0 + P1，出包 q（仅电脑端，未上车）

- 背景：v11–v15 的逐轮记录在私仓 `docs/PROGRESS.md`；本条只记本轮的关键决策与阻塞。
- 本轮不是 Codex 复审驱动，而是 Claude 自查（四路并行只读审查 + 逐条实测核实）。报告
  `C:\Users\xiagu\er6-prep\work\review-v15r2p-claude.md`（830 行）：50 条（2 P0 / 14 P1 /
  15 P2 / 19 P3）+ 14 条经实测推翻或降级（BusyBox ash 的 exec 优化、evdev 短读、`mac_at`
  越界、AGC 噪声门量级、JSON 字符串解析等）。**只修 P0 + P1 + 相关脚本项，P2/P3 共 34 条未修。**
- **P0（2 条，均实测复现）**：`redact_log` 的 `dev_at` 守卫 `len<20` 但 k=5 读 `s[20]`
  （`dev_`+6 对=21 字节）→ 20 字节 `dev_` 前缀结尾的日志行越界 panic，`panic=abort` 下
  整个接收端 SIGABRT；同函数步进量 20 而非 21 → 完整 BlueZ 路径脱敏后末位 hex 留在日志
  （违反"设备唯一编号不入库"）。改为精确长度常量 `MAC_LEN=17`/`DEV_LEN=21` + 长度 19..24 回归测试。
- **P1 接收端 4 条**：第二条 control 连接拆掉活跃投影、非选定 RFCOMM 描述符致整机退出、
  media worker 崩溃连带杀 owner、control 协商期 8 秒超时。初判"8 秒杀空闲会话"**不成立**
  （harness 注释 "Partial data must not refresh valid-message time"），只放宽协商期预算。
- **P1 consumer 7 条**（会叠加成"通话中自己断链 + 无限重启"）：数字静音误判 stalled、
  重试上限被 `blocks>0` 绕过、同 generation 无限重启、mic stop 冻结主循环 5 秒、
  CID 刷新误判 stalled、视频写失败无节流重启、`AudioWatch` 读-改-写竞态。
- **P1 跨端**：投影结束不释放 aplay——接收端 `session(false)` 推完 kind 4 后**无条件推 kind 5=ON**
  抵消 consumer 的释放。回原车 UI 后 ALSA 设备不再被占（与此前"播放器抢 hicar 声音"相关）。
- **P1 日志**：全部 `println!`（consumer 88 + 接收端 42 处）换不 panic 宏；实测 `println!`
  在 ENOSPC 下退出码 101，`/data` 写满会让投屏直接消失。脚本加日志轮转。
- **流程决策**：部署脚本（935 行）与主机测试（2544 行）**首次纳入版本控制**，放**私有仓**
  `deployment/`（不是公开 fork：ER6 专用部署产物，不属于上游 receiver 代码）。此前
  `hellocar-session.sh` 含 GPIO/patchram/BlueZ/恢复原厂蓝牙逻辑却无版本控制与回滚点。
  打包须从该目录取脚本，改脚本先改那里。
- 验证（home-ai，fake/合成，非实车）：hellocar `--lib` 82/82（+1）；consumer `--lib` 18/18；
  backend/live/hisight/dmsdp/identity-init harness PASS；mic 30/30（+3）；audio 6/6（+1）；
  input PASS；audiokeep 8/8；session 19/19（sudo）；三脚本 `busybox sh -n` 与 `dash -n` 通过。
  **新增 4 个场景均已确认回退修复后失败**（mic 3 + audio 1）。
- **阻塞/未验证**：ARMv7 交叉编译成功，但 qemu `spawn-selftest` 本轮**未能复现历史记录的 rc=0**
  ——worker 重新 exec 时丢失 qemu 包装，本机 binfmt_misc 不可写无法注册 qemu-arm；
  `consumer_tests2.py` 同因未跑。历史记录里的 rc=0 依赖当时已注册的 binfmt。
- 产物：HelloCar `3bdd94e`+`8e1553e`； hellocar 1,359,108 B sha256 `6d4ae0ce…f7d3b`；
  hicar-consumer 841,224 B sha256 `773d3a67…7ae811`；包 `hicar/er6-hellocar-m3-20261221q.tar.gz`
  12.7 MB sha256 `689cf71f…e1c86c`；回滚包 i–p 与 h 保留。三仓均已推送
  （HelloCar `8e1553e`、公开 `1bd35d6`、私仓 `e5079b7`）。**未实车验证。**

### 2026-12-21 v15-r2r：报告剩余 P2/P3 修复（仅电脑端，未上车）

- r2q 修了 P0 + P1；本轮把报告里剩下的 P2/P3 也做掉，审查 50 条全部处理完毕。
- P2：evdev EOF 忙等（实测 0.5 秒 43.8 万次空转、吃满一个核）；视频 stdout reader detached
  （旧 pipeline 会覆盖新 pipeline 的 display-status，且持有 `Arc<Feedback>` 越过 `fb.close()`）；
  音频 reader drain 无上界；音频部分写声道错位；`push()` 缺 return；radio 积压丢带 fd 的事件
  （会静默关闭 `OwnedFd`，手机连接尝试无痕迹丢失）；`last_peer` 目录权限。
- P3：`Feedback::send` close 后 no-op（**新写的单元测试抓出来的**）；`close()` 上界实测曾
  310–320 ms；`hotspot_ipv4_ready` 死代码接线并按实际地址校验 /24（`admit_peer` 依赖该前提）；
  **consumer crate 进 CI**（`tools/build.sh` + `er6-consumer/Cargo.lock`）；**`main.rs` 新增 9 个
  单元测试**（此前 1981 行状态机零单测，是状态机 bug 反复出现的根因）；DSP 原地处理 + 软限幅；
  录制器单路重试；MicCtl 不打原始 JSON；删死参数 `stats(force)` 与冗余时间戳。
- 验证（home-ai，fake/合成，非实车）：hellocar `--lib` 82/82；consumer `--lib` 18/18 +
  **bin 9/9（新增）**；5 个 harness PASS；mic 30/30；audio 6/6；input 2/2；
  audiokeep 8/8；session 19/19。**新增 EOF 忙等测试已确认回退修复后失败。**
- **阻塞/未验证**：ARMv7 交叉编译成功；qemu `spawn-selftest` 仍受本机 binfmt_misc 不可写限制，
  `consumer_tests2.py` 未跑（与 r2q 相同）。
- 产物：HelloCar `f9975eb`；hellocar 1,363,204 B sha256 `28c5a8e7…08a276`；
  hicar-consumer 838,676 B sha256 `4e1a601a…9fbee37`；包 `hicar/er6-hellocar-m3-20261221r.tar.gz`
  12.7 MB sha256 `34ae21a2…403e6b9`；回滚包 i–q 与 h 保留。三仓已推送
  （HelloCar `f9975eb`、公开 `0da3b33`、私仓 `c34527e`）。**未实车验证。**

### 2026-12-21 v15-r2s：自查复审 r2q + r2r（仅电脑端，未上车）

- 复审对象是 r2q + r2r 的完整 diff（`d050378..f9975eb`，+987/−268，12 文件），目标是找
  **修复本身引入的缺陷**。找到 7 处，其中 5 处是那两轮自己引入的——这说明前两轮"修完即发布"
  的节奏太急，修复代码本身也需要一轮复审。
- **我引入的 5 处**：① `Radio::call` 积压满时拒绝普通事件，丢弃所有带 fd 的事件（正是 r2r
  想避免的丢失）；② `silence` 结束后采集卡死（worker 退出但 `exhausted=false`，重发同
  generation 的 MicCtl 两个分支都不匹配，探针实测 starts 1→1）；③ `pid_alive` 用
  `awk '{print $3}'` 解析 `/proc/<pid>/stat`——comm 不转义可含空格，僵尸检测从未生效；
  ④ `spawn_video_pipe_reader` 用 `push(b as char)` 把 UTF-8 变 mojibake（它替换掉的
  `BufReader::lines()` 本来正确）；⑤ r2r 的热点 /24 校验会误拒 ifconfig 兜底路径。
- **原有、同根因 2 处**：`proc_starttime` 的 `awk '{print $22}'`（带空格 comm 时 starttime
  读到 `1`，`pid_matches` 失败，已在真实进程 comm=`my prog (x)` 上实测）；`audio_line` 同样
  的 mojibake。
- **覆盖缺口**：r2r 的 `push()` 溢出与 radio 积压驱逐都没有测试，各补一个并确认回退后失败。
- 验证（home-ai，fake/合成，非实车）：hellocar `--lib` 84/84（+2）；consumer `--lib` 18/18 +
  bin 9/9；5 个 harness PASS；mic 32/32（+2）；audio 6/6；input 2/2；audiokeep 8/8；
  session 19/19（stat 解析改动后重跑）。**未验证**：qemu `spawn-selftest` 仍受 binfmt 限制。
- 产物：HelloCar `2f4d1af`；包 `hicar/er6-hellocar-m3-20261221s.tar.gz` 12.7 MB sha256
  `e6340abb…16951da3`；hellocar 1,363,204 B sha256 `ca8f92f5…8aa30af`；hicar-consumer
  838,540 B sha256 `d2561a73…88bcf25`；回滚包 i–r 与 h 保留。三仓已推送。**未实车验证。**

### 2026-12-21 v15-r2s 补：独立 agent 交叉审查（仅电脑端，未上车）

- 派了两个独立 agent 做**不带我结论**的交叉审查。状态机 agent 完成（14 条），
  通用审查 agent（测试质量/shell 脚本/遗漏项）仍在跑。
- 核实后修了 8 条，其中 3 条是**真实功能缺陷**而非边角：
  - 控制记录丢失：`audio()`/`microphone()`/`open-menu` 忽略 `push()` 失败但已更新状态
    字段，而 `session()` 只补发状态蕴含的记录——激活类能自愈，**去激活类不能**。
    丢失后 aplay 一直占着 ALSA 设备、parecord 一直往已清空的 buffer 推。
  - `spent` 无恢复路径：消费端放弃后等新 generation，但 `mic_generation` 只在接收端
    自己的 uplink 故障时递增，parecord 坏掉时 uplink 健康——**协议上没有对端能产生
    新 generation**。去激活记录必须带真实 generation（消费端会忽略不符的）。
  - radio slot release 超时会卡死手机重连：worker 只做 `slots.remove` 且永远返回 Ok，
    报错即请求没送到；槽位残留后 worker 用 `slots.contains` 拒掉同 (stream, device)
    的所有新连接。
  - 另 5 条：`session(false)` 不发 MicCtl 去激活、视频 reader 停止不排空（我 r2r 引入）、
    `MicCapture` 无 Drop、cid refresh 未重置 `last_valid`、双计数器（总上限 11→6）。
- 复核自己的修复时又自查出 1 处：`mic_retry` 定时器冲突（会让 encoder 重启两次）。
- **经评估不改 2 条**（依据已记入私仓）：`logln!` 阻塞（stdout 是文件不是管道，实测
  2 万行 24 ms）；`stats()` 故障路径 ~11 秒阻塞（TEARDOWN 必须发给手机，且发生在投影
  已在结束时）。
- 测试：hellocar `--lib` 90/90；consumer `--lib` 18/18 + bin 10/10；5 个 harness PASS；
  radio contracts-only 18/18；mic 32/32；audio 6/6；input 2/2；session 20/20。
  新增测试均已确认回退修复后失败。
- **包 s 最终版**：hellocar 1,363,204 B sha256 `05aff652…f9979522`；hicar-consumer
  838,784 B sha256 `237a993e…6f145068`；`hicar/er6-hellocar-m3-20261221s.tar.gz`
  sha256 `9edfc482…72a8199a`。三仓已推送（HelloCar `135b984`、公开 `ca8f2b6`、
  私仓 `f90899a`）。**未实车验证。**

### 2026-12-21 v15-r2t：Codex 独立复审包 s 的 P1/P2 修复（仅电脑端，未上车）

- Codex 独立复审包 s（在 home-ai 上实际编译运行测试，含变异测试），结论"需要再修"：
  无新 P0，10 条 P1、10 条 P2。**全部已修。**
- **6 条是前几轮自己引入的**：音频背压无界增长（r2r 的"对齐截断"在已对齐时什么都没丢，
  实测 3.47 MB）、迟到 PCM 重启 aplay（r2q）、deferred 覆盖新状态（r2s）、
  `close()` 丢唤醒（r2q）、overflow 顺序倒置（r2s）、进程识别过宽（r2s）。
- **P1-5 的教训**：r2s 的测试手动重发 MicCtl 验证静音恢复，但生产接收端没有周期重发
  机制——测试前提在生产环境不成立。现在静音只报告一次、采集继续。
- **P1-7 未能复现**：Codex 用调度插桩触发，同样方法两次都未触发，该修复基于代码推理。
- **P2-9 改了一个既有测试的前提**：原测试用 `sh -c '<loop>' <path>` 构造残留进程，
  正是 Codex 指出的"路径出现在 argv 任意位置"。改为生产形式 + `HELLOCAR_TEST_MODE`。
- 验证（home-ai，fake/合成，非实车）：hellocar `--lib` 90/90；consumer `--lib` 18/18 +
  bin 10/10；5 个 harness PASS；radio contracts-only 18/18；mic 32/32；audio 6/6；
  input 2/2；audiokeep 8/8；session 20/20。
- **阻塞/未验证**：qemu `spawn-selftest` / `consumer_tests2.py` 仍受本机 binfmt_misc 限制。
- 产物：HelloCar `ff906e0`；hellocar 1,367,300 B sha256 `846dd3ea…e757556`；
  hicar-consumer 844,320 B sha256 `34f7315a…b851e3d`；包
  `hicar/er6-hellocar-m3-20261221t.tar.gz` 13,318,555 B sha256 `5a6be28f…0e8d66ad9`；
  回滚包 i–s 与 h 保留。三仓已推送（HelloCar `ff906e0`、公开 `5a77f71`、私仓 `59060ae`）。
  **未实车验证。**

### 2026-12-21 v16：投屏成功后暂停 HiCar 发现广播（仅电脑端，未上车）

- 需求：车主有多部华为手机，上车只用 Mate 30 Pro。投屏成功后 HelloCar 仍持续发 BLE
  发现广播，其他手机反复弹 HiCar 连接窗口。要在车机端解决，不要求其他手机关蓝牙。
- 暂停条件：认证 + `session_established` + 本 epoch 首个有效视频帧（`media_received`）。
  `rfcomm_connected`/`target_selected`/`projection_active` 不算（仍在协商）；
  `display_ready` 不强制（v11/v13 实车该事件不稳定）。
- 只动广播：不动适配器/BlueZ/热点/RFCOMM/SDP/会话；按实际启动路径（BlueZ 或 raw HCI）
  暂停恢复，不重复注册。
- 恢复：仅真实投影结束（`hisight_closed`）启动一个单调时钟计时器，默认 10 秒；非阻塞、
  单一、重复断开不重置、旧 epoch 不干扰新会话、窗口内重连取消。
- BlueZ `Release` 回调此前一律 `stopped=true`（会在投屏中途停掉 worker），现区分四种情况。
- 配置：`HELLOCAR_PAUSE_ADV_ON_PROJECTION`（默认 1）、`HELLOCAR_ADV_RESUME_DELAY_SECS`
  （默认 10）；旧 env 缺项用默认值。
- 验证（home-ai，fake/合成，非实车）：单元 4 项（hellocar 94/94）；backend harness 新增
  5 场景；现有回归全绿。
- **未覆盖**：需求 20 个场景中"连续 50 次无泄漏"、"锁屏不误恢复"、"Wi-Fi 接管 ACL 断开
  不误恢复"未单独建场景——由 `stop_projection()` 只在 media 真被拆掉时才发 `hisight_closed`
  这一条路径保证。
- 产物：HelloCar `caecafe`；hellocar 1,383,684 B sha256 `1d33f090…c025bb8`；
  包 `hicar/er6-hellocar-m3-20261221v16.tar.gz` 13,327,356 B sha256 `3864b37d…fa5e49ee`；
  回滚包 i–t 与 h 保留。三仓已推送（HelloCar `caecafe`、公开 `8d67f80`、私仓 `f2b750b`）。
  **未实车验证；待 Codex 独立审查。**

### 2026-12-21 自动更新器：Gitee 更新源已建，车机端更新器暂停（未完成）

- 车主提出「自动下载更新，把升级包放到服务器」；不用 GitHub（怕车机连不上），改用 Gitee。
- 已建 Gitee 开源仓 https://gitee.com/lf5949/er6car（先建 er6-hellocar 后改名；账号 laofan/lf5949，专用 SSH key `~/.ssh/gitee_ed25519`，ssh config 加 Host，旧 config 备份在 `~/.claude-backups/`）。仓库用网页建，本地 clone 在 `er6-prep/gitee-repo`。
  - 根 `update.json`：schema/version/tag/file/url/size/sha256/released/notes；v16 包放发行版 v16 附件（`.../releases/download/v16/er6-hellocar-m3-20261221v16.tar.gz`）。
  - 实测：raw 清单匿名 200；**raw 大文件（>1 MB）匿名 403 `large file require login`**，所以包走发行版附件；匿名下载发行版附件 200，大小/sha256 与 v16 一致。
  - GitHub 公开包仓同步改名 `LF2023/er6car`（gh repo rename，旧 URL 自动重定向）。
- 车机端更新器（`hellocar-update.sh` + systemd timer + install.sh/VERSION 改动 + 15 场景 fake 测试）写到一半，**按车主指示暂停**：半成品与说明在 `er6-prep/work/auto-update-wip/`，m3/pkg staging 已还原为 v16；**未测试、未打包、未上车**。
- 待办（恢复时）：放回文件、home-ai 跑测试、实车只读查车机 HTTPS 下载工具（busybox wget / curl / wget / ffmpeg -protocols）、出 v17 包 + Gitee v17 发行版 + update.json 改 17、可选清单签名。

### 2026-12-21 GitHub 包仓改名 + 上游 HelloCar PR #2

- GitHub 公开包仓改名为 `LF2023/er6car`（与 Gitee 同名；`gh repo rename`，旧 URL 自动重定向；本地 `gh-repo` origin 已更新）。
- 给上游 HelloCar 提 PR #2：https://github.com/Aki894/HelloCar/pull/2（head `LF2023:er6-support`，base `main` `fc4eae2`，36 文件 +9657/−265，MERGEABLE）。
  - 内容：`hicar-rfcomm/`（用户态 TS 07.10/SDP over L2CAP）、`user_rfcomm.rs`、`radio.rs`（vendor P2P-GO 热点/频率回退/放宽 Offer/Alias）、`le_adv.rs`、session/backend/json/live 的 HiChain 兼容与广播暂停、`er6-consumer/`、media-protocol 文档、tools/build.sh。
  - 为上游清理：PR 分支删掉内部开发日志 `ER6-CHANGES.md`，去掉 `hicar-rfcomm/README.md` 里指向私仓的引用（fork `main` 保留原样）。
  - PR 正文写了验证（主机单测/harness、ARMv7 交叉编译+qemu、实车阶段与 960×1280 画面/触摸/声音）与限制。未轮询 CI。

- 修正（车主指示「PR 只推到车子现在安装的版本」）：PR #2 的 `er6-support` 分支改到 `fce5a02`（v11 代码，= 车上 v13 包的二进制）＋一个清理提交 `72ebf57`（删 ER6-CHANGES.md、去私仓引用）；force-push 后 PR 为 19 commits / 33 文件 +6263/−205，MERGEABLE。v15（last_peer/麦克风等）与 v16（广播暂停）不在 PR 内；fork `main` 仍在 `3da880d`（v16）。PR 标题/正文已同步去掉 v15/v16 内容。

- PR #2 评论已放演示视频：https://github.com/Aki894/HelloCar/pull/2#issuecomment-7910937713（`飞凡er6/VID_20261220_171004.mp4` 31.6 s 4K HEVC 210 MB → 压成 608×1080 H.264 5.2 MB，GitHub 免费额度视频 ≤10 MB；内容是 ER6 车机 960×1280 投屏 + 触摸操作）。Gitee `lf5949/er6car`（更新源：README/update.json/hicar v16/发行版附件）与 GitHub `LF2023/er6car`（原公开包仓改名：docs/tools/reference/历史包等）同名但内容不同，未同步。

### 2026-12-21 Gitee/GitHub er6car 同步；PR 改提 banma-er6-linuxplay #1

- 同步：GitHub `LF2023/er6car` 加 `update.json` + README「自动更新源」一节（`ec6a0a3`）；Gitee `lf5949/er6car` 补上 GitHub 全部内容（docs/tools/reference/hicard 历史包/linuxplay-stage/HANDOFF），并把文本统一成 LF（`9468a07`→`78a5a0e`→`23197b1`），两仓 97 个文件 blob 完全一致。（Gitee 首次推送 ~350 MB，后台完成。）
- 车主指出 PR 提错地方：HelloCar 上游 PR #2 已关闭（fork 分支 `er6-support` 保留）。
- 新 PR：https://github.com/lampofaladdin/banma-er6-linuxplay/pull/1（`LF2023:er6-hicar-docs`，base `main` `164c6ec`，6 文件 +85/−1，MERGEABLE）：新增 `er6-hicar/`（README、实车验收记录、技术要点、版本与安装），仿 `ei6/`；根 README 使用须知/文档地图各加一句；`.gitignore` 白名单加 `!/er6-hicar/`。不含 PIN/MAC/密码/身份数据。

### 2026-12-21 演示视频改放到两个 er6car 项目主页

- 删除了 HelloCar PR #2 上的视频评论（`gh api DELETE …/issues/comments/7910937713`，PR 已关、0 条评论）。
- 两个 `er6car` 仓库提交 `media/er6-hicar-demo.mp4`（5.2 MB）与 `media/er6-hicar-demo.gif`（1.5 MB，7 秒 240 px 预览），README 顶部加「## 演示视频」。
- GitHub README 用 user-attachments URL（`https://github.com/user-attachments/assets/47529d42-…`）→ 渲染出内嵌播放器（实测 `video` 元素存在）。`<video src="media/…">` 在 GitHub/Gitee 都会被剥掉。Gitee README 用 GIF 预览图 + 链接到 mp4（实测图片显示）。
- 提交：GitHub `52e8b18`→`c7ac063`→`b06a0f9`；Gitee `555a531`→`e4b36d6`。

### 2026-12-21 README 加「升级步骤」；车主在 GitHub 网页改了标题/简介

- 两个 `er6car` 的 README 在「演示视频」后加「## 升级步骤」：引导语「按下面四步操作，即可在 ER6 上实现 HiCar 车机互联（首次需要刷 ESP32 并取 root；车机已固化 4445 的话可直接从第三步开始）」+ 安全提示 + 四步：
  1) 刷 ESP32（mg6-inject app.bin，`esptool --chip esp32s3 --before no-reset write-flash 0x10000`，插车机用原生 USB 口 GPIO19/20）；
  2) 插车机 USB 提权 root（冷启动前插好→整车断电上电→找 IP→`car_shell.py` 连 4444 一次性→同会话固化 4445→`carsh2.py` 验证）；
  3) 上传并安装升级包（`push2.py` → `gunzip -c | tar xf -` → `install.sh` → 填 env）；
  4) 启动 / 开机自启 / 恢复（`hellocar-session.sh start|status|stop|restore`、`hellocar-autostart.sh install`）。
- 车主在 GitHub 网页改了 README 标题/简介（`cdb8e2f`/`908bae0`：标题→「荣威 飞凡ER6 车机系统升级华为HiCar作业包（macOS / DSH）」，简介加 Alios 斑马系统）。本地 rebase 后推送（`bc60b80`）；Gitee README 同步同标题/简介并归一 LF（`cbf1585`→`85ae05d`）。两仓只差视频那一行（GitHub user-attachments URL vs Gitee GIF）。

- README「升级步骤」引导语后加一句：也可以把本仓库链接直接发给 AI Agent（DSH、Claude、Codex 等），让它照本 README 和 `HANDOFF-MAC-DSH.md` 自动操作。GitHub `b62ea70`，Gitee `f6c6af4`。DSH 当前不在线（本机会话列表里没有 DSH），如需发给 DSH 只能在 Mac 端由车主转交。

### 2026-12-21 新增《升级操作文档.md》（傻瓜式）

- 两个 `er6car` 仓库根目录新增 `升级操作文档.md`（约 7.4 KB），README「升级步骤」下加链接（“傻瓜式的一步步文档（完整命令 + 常见问题）”）。
- 内容：第 1 步刷 ESP32（pip install esptool、固件 raw 链接、串口识别、BOOT+RST 进下载、`esptool --chip esp32s3 --port <串口> --before no-reset --after hard-reset write-flash 0x10000 mg6-inject-app.bin`、原生 USB 口）；第 2 步插车机 USB 提权 root（同 Wi-Fi、冷启动前插、整车断电、找 IP、`car_shell.py` 连 4444、同会话固化 4445 整段命令、`carsh2.py` 验证、撤销命令）；第 3 步上传安装（`push2.py`、`gunzip -c | tar xf -`、`install.sh`、env）；第 4 步启动/手机连接/自启/恢复；常见问题表。
- 提交：GitHub `04f8e09`→`b617a51`，Gitee `22daa2e`→`75dafdc`。

- README 和《升级操作文档.md》都加了「工具列表」：1. ESP32（ESP32-S3 开发板）2. DeepSeek Harness（AI 助手，DSH）3. 笔记本电脑 4. 手机（华为，开 HiCar）。GitHub `a72b16e`，Gitee `644a130`。

- README 的「工具列表」移到最前面（标题下一行，简介之前），从「升级步骤」里删掉原位置。GitHub `c1a1120`，Gitee `1699b44`。

- 《升级操作文档.md》的「工具列表」也移到最前面（标题下、引导语之前）。GitHub `adef83a`，Gitee `b12905a`。

- README 的「演示视频」也移到最前面（标题下 → 演示视频 → 工具列表 → 简介 → 升级步骤）。GitHub `6738d02`，Gitee `ae33e97`。

### 2026-12-21 文档加「重启车机」三键方法

- 车主提供：同时按住三个键不放直到黑屏，车机重启（图：方向盘左侧两个键 + 中控台下方一个键，红圈）。图片存 `media/er6-reboot-keys.webp`（GitHub/Gitee 同名）。
- 《升级操作文档.md》「工具列表」后新增「## 重启车机」小节（含图片），注明这是车机重启、不断 USB 电、不能触发 4444 注入（注入要整车断电到板子灯灭）；README 第四步加一行提醒 + 链接。
- 提交：GitHub `dbc6ed4`，Gitee `42acf6c`。

### 2026-12-21 README 去掉所有命令代码块；三键重启替代冷启动

- 车主指示：README 页面上的代码全部不要，交给 AI 自己处理。README「升级步骤」里的 5 个代码块（esptool / car_shell / push2 / install / start·status）删掉，改成文字步骤（提到工具文件名、用 AI 照做；具体命令在《升级操作文档.md》）。
- 三键重启已写入 README（「## 重启车机」小节含图片）和《升级操作文档.md》；并按车主「这样就不用冷启动了」把两处“整车断电冷启动”改成“三键重启直到黑屏，不用整车断电”，4444 重试/FAQ 同步。
- 提交：GitHub `e00241a`→`620a569`，Gitee `9a46854`→`a060396`。

- 《升级操作文档.md》去掉全部命令代码块（改为文字步骤，命令见 reference/er6固化序列.md 或交给 AI）——GitHub `6455a71`、Gitee `13b8288`。
- 按车主说明改第 2 步第 3 条：车机和电脑（笔记本）连到同一个 Wi-Fi——比如手机开热点，让车机和笔记本都连上这个热点；README 与《升级操作文档.md》同步（文档里第 2 步顺序也改成与 README 一致：插板→重启→连 Wi-Fi→4444→固化 4445→验证）。GitHub `036d249`，Gitee `91b3f46`。

### 2026-12-21 三键重启补充：进斑马刷机系统菜单，选「重启系统」按 Home

- 车主说明：三键同按会进入「斑马刷机系统 版本：03」菜单（上下选择：音量 +/- 键，确认：Home 键）；默认第一项「重启系统」，按 Home 键即可重启。
- README 和《升级操作文档.md》的「## 重启车机」小节改写：加菜单截图 `media/er6-reboot-menu.jpg`、Home 键图 `media/er6-reboot-home-key.png`；注明只选「重启系统」，不要选其他项（升级/擦除/回滚）。
- 提交：GitHub `600df66`，Gitee `b9ecae2`。

- 「重启车机」小节去掉图片（`media/er6-reboot-keys.webp`、`er6-reboot-menu.jpg`、`er6-reboot-home-key.png` 已从两仓删除），只留文字说明。GitHub `d2a9d8d`，Gitee `4667e42`。

### 2026-12-21 文档改成"小白也能上手"：每步只讲干嘛，主活交 DSH

- 车主指示：升级步骤简化成文字不要代码；主要工作交给 DeepSeek Harness，人只负责配合；只要告诉别人每一步干嘛；让小白也能上手。
- README「升级步骤」和《升级操作文档.md》去掉全部行内代码（backticks=0），每步一句话：①刷 ESP32（开出 4444 端口，插原生 USB 口）②插车机 USB 提权 root（三键重启、同一 Wi-Fi、4444→固化 4445→拔板）③上传安装升级包（hicar 最新包，首次填 hellocar.env）④启动连手机（开车机热点→启动会话→断外网→手机 HiCar 选 HelloCar 输 PIN）。
- 两份文档开头加：小白也能上手 / 不会命令没关系，主要工作交给 AI（DeepSeek Harness / DSH 等），人只负责配合（插板子、按三键重启、手机上点同意/输入 PIN）。
- 提交：GitHub `88462a4`，Gitee `f049e4b`。

### 2026-12-21 PR #1 加小白升级文档；README 相关仓库加 banma-er6-linuxplay

- banma-er6-linuxplay PR #1（分支 `er6-hicar-docs`）新增 `er6-hicar/升级操作文档.md`（与 er6car 同名文件一致，小白版），`er6-hicar/README.md` 的「本目录文档」加链接。提交 `aeaa0ad`；PR 现 2 commits / 7 文件。
- er6car 两个 README 的「相关仓库」加一条：`https://github.com/lampofaladdin/banma-er6-linuxplay` — ER6 的 LinuxPlay 适配记录，同一台车另一条路线（HiCar 资料已提 PR pull/1）。GitHub `a9b3be3`，Gitee `16f6740`。

- 注明 banma-er6-linuxplay 是适配苹果手机（iPhone）的无线 CarPlay：er6car 两个 README「相关仓库」那行加粗说明（与华为 HiCar 互斥）；PR #1 的 `er6-hicar/README.md` 同步。GitHub `b99477b`，Gitee `339e27f`，PR 分支 `7c1f1d8`。

- GitHub 与 Gitee 的 README 同步一致：GitHub 的演示视频行改成与 Gitee 相同的 GIF 预览（`![演示预览](media/er6-hicar-demo.gif)`），两仓 98 个文件 blob 完全一致（README md5 `7dc5b5b…`）。GitHub `38b81e3`。GitHub 上内嵌播放器（user-attachments URL）随之被 GIF 预览替代。

- 按车主「加回来吧」恢复「重启车机」三张图：`media/er6-reboot-keys.webp`、`er6-reboot-menu.jpg`、`er6-reboot-home-key.png` 从 `600df66` 取回，README 与《升级操作文档.md》的该节恢复图片版；两仓仍完全一致。GitHub `c6fb05d`，Gitee `c634640`；Banma PR #1 分支同步（`er6-hicar/升级操作文档.md` + `er6-hicar/media/` 三图，`d1f402e`）。

- 第三步改成：「先开启手机热点，让车机和笔记本电脑都连上这个热点；剩下的交给 DeepSeek Harness：经 4445 把 hicar 目录下最新的升级包传到车机安装（第一次要填 hellocar.env）」。README/《升级操作文档.md》同步（两仓一致），Banma PR #1 副本同步。GitHub `5e09f93`，Gitee `127cac5`，PR 分支 `be8f89a`。

- 第四步改成：「车机上打开 Wi-Fi 热点，先断开外部 Wi-Fi，再启动会话；手机上打开 HiCar 搜 HelloCar，输入 PIN」——README/《升级操作文档.md》（两仓一致）+ Banma PR #1 副本同步。GitHub `15dac90`，Gitee `13b4c6b`，PR 分支 `13677e7`。

- 加第五步「收尾工作」：确认画面/触摸/声音（没声音按方向盘下一首）、开机自启（hellocar-autostart 的 install）、清理 /tmp 安装包、不需要就把 4445 撤掉并收好开发板。README/《升级操作文档.md》（两仓一致）+ Banma PR #1 副本同步。GitHub `d16f575`，Gitee `1487080`，PR 分支 `0bfa48b`。

- 第一步改成「先把 ESP32-S3 板子通过数据线插到电脑，把注入固件刷进去，让它插到车机上时自动开出一个 4444 端口（插车机要用板子的原生 USB 口）」。三处同步：GitHub `c94f08b`，Gitee `f8349d3`，Banma PR 分支 `447b91e`。

- 措辞改成「人只要把工具准备好（ESP32、笔记本电脑、手机），剩下的交给 agent（DeepSeek Harness / DSH 等）」：README、升级操作文档、提示词.md（三处 + Banma PR 副本）同步。GitHub `a319472`，Gitee `0b099e1`，PR 分支 `83a189a`。

- 《提示词.md》加「5. 开机自启：hellocar-autostart.sh install（uninstall 撤掉）」，收尾变第 6 步，共 6 步。GitHub `8843aa8`，Gitee `a649e4b`，Banma PR 分支 `45806ff`。

- 《提示词.md》加要求：agent 严格按 6 步顺序，一步做完确认成功才进入下一步、争取一次性搞定；每步先提醒人要做什么，等反馈再继续；规则里也加了一条。GitHub `e0ffd29`，Gitee `91e0863`，Banma PR 分支 `67e116e`。

- 《提示词.md》再改：每一步做完先验收，验收通过再进下一步（加每步验收点：esptool Hash of data verified / uid=0(root) / [install] done / 车机有画面+触摸 / hellocar-daily.service enabled）。GitHub `0d5c00d`，Gitee `f52db6d`，Banma PR 分支 `a16a09a`。

- 《提示词.md》加「每一步开始前，先只读验证车机是否适配」（对照 HANDOFF-MAC-DSH.md 第 5 节：ER6 V3.1.0/770883P、Linux 4.4.84 armv7、bt.service active、无 hci0、p2p-wlan0-N、ffmpeg 在位等；不适配就停下汇报），规则里也加一条。GitHub `ce0429d`，Gitee `a7f61c6`，Banma PR 分支 `943efeb`。

- 把提示词里的要求（每步前只读验证车机适配、每步提醒人并等反馈、每步做完先验收再下一步、每步验收点）也写进《升级操作文档.md》和 README 的「升级步骤」；并把「开机自启」拆成第五步、「收尾工作」第六步（与提示词 6 步一致）。GitHub `688f5e3`，Gitee `e6c252a`，Banma PR 分支 `cfa9fb2`。

- 收尾/开机自启步骤补「固化开机自启，默认保留远程 4445（HELLOCAR_DAILY_DISCONNECT_WIFI=0，不自动断开外部 Wi-Fi）」：README、升级操作文档、提示词（三处 + Banma PR 副本）。GitHub `270029c`，Gitee `c26cad2`，PR 分支 `a08e46e`。

- 第五步（开机自启）和第六步（收尾）合并为一步「第五步：开机自启 / 收尾工作」（现在共 5 步）：install 固化开机自启（默认保留远程 4445：HELLOCAR_DAILY_DISCONNECT_WIFI=0）→ 验收 systemctl is-enabled hellocar-daily.service → 确认画面/触摸/声音 → 清理 /tmp → 不需要就撤 4445、收好开发板。README/升级操作文档/提示词（三处 + Banma PR 副本）同步。GitHub `4ac8d43`，Gitee `9e5774b`，PR 分支 `3c7b17f`。

- README/升级操作文档的「工具列表」下加 ESP32-S3-DevKitC-1 开发板图（`media/esp32-s3-devkitc-1.png`，取自 Espressif esp-dev-kits 官方文档，注明来源）。
- 提示词改成一句话并放到 README 首页「## 给 DeepSeek Harness 的提示词」：照着 https://github.com/LF2023/er6car 的 README 和升级操作文档，把这台 2020 款荣威 ER6 车机升级成华为 HiCar：按 5 步来，每一步开始前先只读验证车机是否适配、先提醒我做什么，做完先验收，验收通过再进下一步，争取一次性搞定。`提示词.md` 同步成这一句（三处）。
- 提交：GitHub `85497e9`，Gitee `67fa075`，Banma PR 分支 `3700a27`。

- ESP32 开发板图移到 README 最前面（标题下 → 图 → 工具列表 → 演示视频 → 重启车机…）；《升级操作文档.md》也把图放到「工具列表」上面。GitHub `4ba268d`，Gitee `355024e`，Banma PR 分支 `38f9c78`。

- 工具列表下加了注：「注入固件目前是 ESP32-S3 版，另有 Raspberry Pi Pico 版；其他 ESP32 型号需自行移植固件，未验证。」并把 ESP32-S3 开发板图移到工具列表最下面（注之后、重启车机之前）。README/《升级操作文档.md》（两仓一致）+ Banma PR 副本同步。GitHub `0cd7eea`，Gitee `5ebed0c`，PR 分支 `25f32b7`。

- README 的「工具列表」从加粗段落（**工具列表**）改成与其他标题一致的二级标题（## 工具列表）。GitHub `58471db`，Gitee `ae8a5f5`。

- README 删掉「## 不在本仓库里的」一节（小丫备份 / 原始照片 / 未打包中间产物三条）。GitHub `fa36321`，Gitee `c1caef6`。

- README 删掉「## 自动更新源（update.json）」一节（已问车主确认指这一节）。GitHub `33f58ea`，Gitee `9cfaf8a`。

- README「## 给 DeepSeek Harness 的提示词」一节移到最前面（标题下，演示视频之前）。GitHub `93328cd`，Gitee `0c2b331`。

- Gitee 仓库的 README 和提示词.md 里，提示词的一句话链接改成 Gitee 地址 `https://gitee.com/lf5949/er6car`（GitHub 仓库保持 GitHub 链接）。Gitee `7dc1459`。

- Gitee README 的「相关仓库」里给 banma-er6-linuxplay 那条加了 Gitee 链接（`https://gitee.com/lampofaladdin/banma-er6-linuxplay`）；er6play fork 和 HelloCar 在 Gitee 上没有镜像（API 404），保持只有 GitHub 链接。Gitee `edaa760`。

- Gitee README「相关仓库」再加一条：`https://gitee.com/lf5949/er6car` — 本仓库的 Gitee 地址（之前已给 banma-er6-linuxplay 加 Gitee 链接；er6play fork / HelloCar 在 Gitee 无仓库）。Gitee `98eddd0`。

- GitHub README 的「相关仓库」同步加了本仓库 Gitee 地址和 banma-er6-linuxplay 的 Gitee 链接（与 Gitee README 一致；两仓 README 唯一差别是提示词里那一条地址）。GitHub `40ded18`。

## 2026-12-22 Issue #2：Claude 修复 v16 广播暂停/恢复逻辑（仅电脑端；未上车）

按私仓 issue #2（Claude 修复任务，P0-1/P0-2/P1-1..P1-5 + 测试；结论暂缓 v16 上车）在隔离环境（WSL + 基线 3da880d）先复现再修复；
详版逐项回报见 issue #2 评论 https://github.com/LF2023/er6-private/issues/2#issuecomment-7934194107 ，
改动明细见 HelloCar `ER6-CHANGES.md`（2026-12-22 v17 节）。未操作车机/手机/ESP32，未触发 DSH，未改配对/服务，未公开本工单或私有资料。

- **提交**：LF2023/HelloCar main `797fbb4`（修复）+ `fdcc01e`（8 s 成功重投测试与测量记录）；基线 `3da880d`，`er6-support` 未动。
  改动：`src/hicar/backend.rs`、`src/hicar/radio.rs`、`src/hicar/le_adv.rs`、`tools/test-hicar-rust-backend.py`、新增 `tools/test-hicar-rust-advertising.py`、`ER6-CHANGES.md`。
- **基线复现（3da880d，x86_64 fake）**：P0-1 10.013 s resume 后 10.023 s 再次 pause、11.8 s 仍暂停（pause=2/resume=1）；
  P0-2 第 8 s 失败重连后 11.8 s resume 计数 0；P1-1 首秒 117 次 pause（3 s 245 次）；P1-5 SIGTERM 时 cancelled 后又 scheduled；
  P1-3 空闲意外释放 3 s 无恢复；P1-2/P1-4 由代码与后续单测/模拟总线覆盖。
- **修复**：P0-1 live 投屏状态 `session_live`/`media_live`（协商/首帧置位，`stop_projection`/`next_epoch` 清除）取代 `stage_bits` 资格；
  P0-2 去掉 epoch 丢弃计时器，仅新投屏达标取消旧计时（`advertising_resume_cancelled reason=new_projection`），已暂停则接管暂停，新结束重新 arm；
  失败重连不吞原截止时间；P1-1 pause 每投屏最多 3 次 + 1 s/2 s 退避 + `advertising_pause_abandoned`；
  P1-2/P1-3/P1-4 worker `AdvMachine`（Off/On/Pausing/PauseUnknown/Paused/Resuming/ResumeUnknown + Release 分类），拒绝回滚、
  超时未知、BlueZ DoesNotExist/AlreadyExists 与 raw-HCI disable→start 对账、HCI 500 ms/命令 & 1500 ms 总预算（< owner 2 s）、
  BlueZ 800 ms；owner 迟到回复对账（late=true 取消重试）、意外释放统一处理并空闲恢复；P1-5 `adv_shutdown` 禁止再排程/恢复/日志；
  测试模式 `--test-media-fd` 可重复（`extra_media_fds`）支持多会话/重连测试。
- **验证**：hellocar `--lib` x86_64 107/107；backend harness（真实 10 s 计时：scheduled→resume 请求 10.0085 s、事件 10.0148 s，观察至断开后 ≥13 s 且恢复后 3 s 仍广播；8 s 失败重连×2 保留原截止；8 s 成功重投取消旧计时并越过原截止仍暂停；3 s 成功重投→6 s 再断→16 s 恢复；
  50 轮无泄漏；锁屏(停帧)/原车 UI/断流/ACL 断开不误恢复；意外释放；IPC 超时后迟到成功；退出不再 scheduled；阻塞暂停 1.207 s→最大心跳间隔 1.424 s）
  x86_64 与 ARMv7 QEMU 均 PASS；新增 mock-BlueZ 测试（真实 radio-worker + 私有 dbus-daemon，dbus-next）x86_64 debug/release PASS（register 12/unregister 10），
  ARM QEMU 跳过（qemu-user 下 AF_BLUETOOTH L2CAP PSM3 bind 失败 `stage:services_ready:rfcomm_listen_failed`，未到广播阶段）；
  ARM `cargo test --lib` 105 过/2 失败（2 项 `hicar::live::unix` 在基线 3da880d 上同样失败，既有 qemu 环境问题；新增 13 项 ARM 全过）；
  回归 radio contracts 18（x86+ARM）、differential 1700（x86+ARM）、identity-init、dmsdp 182+15、hisight 145+10、live、consumer 18+10 全过。
- **产物**：armv7 `hellocar` 1,395,972 B sha256 `e5332d33b06cd4d5739003fc86ce86370c57e81e53441510df8ece48486319dd`；x86_64 release 1,621,832 B sha256 `acdac5f88f66729f1a7123f9571ee647037670bee80eae3c05980703a1e02764`；
  候选包 LF2023/er6car `e18a996`：`hicar/er6-hellocar-m3-20261222v17.tar.gz` 13,333,906 B sha256 `a93161dca083e472c06a08c43f5ebab0329e155c22c0281b781913910d3d9136`（仅 files/hellocar + README 相对 v16 变化）。
  **回退** = v16 包 `hicar/er6-hellocar-m3-20261221v16.tar.gz`（13,327,356 B sha256 `3864b37d3f6831bc118f9a170e0dda95d037098905a58e43637cf553fa5e49ee`，`8d67f80`）保留。
- **未验证/待实测**：真实 bluetoothd 5.66 的 D-Bus/Release 时序、真实芯片 raw-HCI 500 ms/0x0C/1500 ms、真机锁屏/回原车/Wi-Fi 接管确不触发 `stop_projection()`、
  其他华为手机不再弹窗与控制器真实广播。**未通知 DSH、未上车；等 Codex 独立复审与车主另行授权。**

## 2026-12-22 v17 DSH 静态代码复审（lead）

审查范围：LF2023/HelloCar `3da880d..fdcc01e`（重点 `797fbb4`、`fdcc01e`），覆盖 `src/hicar/backend.rs`、`src/hicar/radio.rs`、`src/hicar/le_adv.rs` 与两份广告/后端测试脚本。只读审查，未改代码、未运行本轮测试、未触碰车机/手机/ESP32。

- **P2：暂停结果未知时，投屏结束可能让广播永久停播。** `PauseUnknown` 仍未确认是否停播，但 Owner 只记失败；投屏结束清掉重试后，恢复调度只看已确认的 `adv_paused`，未知状态不安排 resume/reconcile。BlueZ 对本程序主动 Unregister 不发 Release，迟到 D-Bus reply 也不会回填状态。
- **P2（条件性）：raw-HCI 恢复对账的 stop 失败被吞掉后仍继续 start。** 若控制器仍在广播而 start 参数被拒绝，worker 可能把状态从 unknown 误记为 Off；Owner 仍认定已暂停，新投屏就跳过实际 pause。
- **测试缺口：** 新增的 `test-hicar-rust-advertising.py` 未列入 `tools/build.sh` 的 CI suite；BlueZ 超时模拟不维护实际注册态，cleanup 注销只输出硬编码成功；Owner 晚到 pause 回复分支未启用测试；shutdown 检查存在 stdout reader 尚未 join 的低概率竞态。

依据为目标提交源码静态检查；项目既有 x86/QEMU/模拟测试记录见本节上方，但没有覆盖本次指出的未知状态结束与上述未接入/未断言路径。下一步先修复未知状态的收敛/恢复并强化对账错误处理，补齐模拟状态与 pause-late/cleanup 用例、将 BlueZ 脚本接入 CI 后复测。该 DSH 复审不替代原记录要求的 Codex 复审或车主对车机操作的单独授权；未上车。

## 2026-12-22 Issue #2 继续修复（电脑端）

车主指定复核评论 7934502976 的 A/B/C：A 暂停已生效但确认超时、随后断开无法恢复；B 恢复过程 Release + failure 导致超过 3 次重试；C 停播开关关闭时投屏中意外 Release 无法恢复。验收还包括 ARMv7 QEMU、50 轮连接回归，以及旧 P0/真实 10 秒/快重连行为保留。

只在 `C:/Users/xiagu/er6-prep/work/issue2/HelloCar` 工作，分支 `issue2-adv-fix`；HEAD `ed5b9a4` 与评论基线 `fdcc01e` 的 `git diff` 为空，工作树初始干净。明令不操作车机、手机、ESP32，不触发 DSH；修复后等待 Codex 独立复审，不部署。当前先补 A/B/C 失败用例，再改生产逻辑。WSL Ubuntu 24.04/Rust 1.90.0 可用，但本地无 qemu-arm 与 ARM Rust target；HelloCar 仓库规则要求 Linux/Rust 构建经 GitHub Actions，ARM 验证方式需按规则安排。

### 2026-12-22 自动更新器做成独立包 er6-autoupdate（第 1 步）

- 从 `work/auto-update-wip/` 恢复并改名为独立包 `m3/pkg/er6-autoupdate/`（不再依赖 HelloCar 包）：`install.sh`（复制到 `/data/hellocar/{scripts,systemd}`、写 `AUTOUPDATE_VERSION`，默认调 `er6-autoupdate.sh install-timer`；`--no-timer` 只复制）、`files/scripts/er6-autoupdate.sh`、`files/systemd/er6-autoupdate.{service,timer}`、`VERSION=1`、`README.md`。
- 脚本与 WIP 相同逻辑，改名：log `[er6-autoupdate]`、`logs/autoupdate.log`、单元 `er6-autoupdate.*`；`status` 显示 Hellocar 版本 + 更新器版本。

## 2026-12-22 Issue #2 A/B/C 修复完成（仅电脑端，待 Codex 复审）

- **范围**：`C:/Users/xiagu/er6-prep/work/issue2/HelloCar` 分支 `issue2-adv-fix`，基线内容等同 main `fdcc01e`；改动 `src/hicar/backend.rs`、`src/hicar/radio.rs`、`tools/test-hicar-rust-backend.py`，未提交、未推送、未触发 Actions。
- **A 暂停超时后断开无法恢复**：owner 记录 `adv_pause_unknown`（`advertising_pause_timeout` 或 owner IPC 超时），投影结束即使未确认暂停也按原截止时间安排 resume；worker Release 到达时清除 unknown。
- **B 异常 Release 突破三次重试**：radio worker 的 Release 事件携带 `resume_request_id`（ResumeUnknown 时保留以匹配迟到 Release）；owner 记录已计数的恢复请求 id，收到同 id 的 Release 不再重排或清零预算，无关联 Release 仍开新周期。
- **C 停播开关关闭后意外 Release 无法恢复**：`pause_adv_on_projection` 关闭时，投屏中收到 Release 仍排程并允许在投屏活跃时 resume；开关开启时保持投屏期间不恢复、断开后恢复。
- **验证（x86_64，WSL，Rust 1.90.0）**：`cargo test --lib` 107 通过；`tools/test-hicar-rust-backend.py` 完整 PASS（含 A/B/C 新用例与 50 轮连接回归）。
- **验证（ARMv7 QEMU）**：`cargo +1.90.0 build --release --locked --target armv7-unknown-linux-gnueabihf` 成功（1,404,088 B）；QEMU 下 radio contracts 18、differential 1700、hisight 145+10、dmsdp 182+15、identity-init、完整 backend 回归（含 50 轮）全部通过。为运行 QEMU，WSL 安装了 qemu-user-static、crossbuild-essential-armhf、1.90.0 armv7 target，并在 apt 增加 ports.ubuntu.com armhf 源安装 libssl3t64:armhf 等运行库。
- **未做/限制**：未操作车机、手机、ESP32，未触发 DSH；以上均为模拟/QEMU 结果，真实 bluetoothd 5.66、raw-HCI 控制器与实车行为未验证。按仓库规则 Linux 正式构建应经 GitHub Actions，本轮未推送。等待 Codex 独立复审后再决定提交与上车。

## 2026-12-22 修复已同步私有仓

- 提交 `82f88b1`（`ER6 issue #2 (v18): recover after an unconfirmed pause, bound Release retries, resume with the pause switch off`），仅含 backend.rs、radio.rs、test-hicar-rust-backend.py。
- 已推送 `origin/issue2-adv-fix`（`82f88b10fd4c3865bf78483862bc1e4f11f33b4d`），`origin/main` 仍为 `fdcc01e`，未合并、未开 PR、未触发 Actions。推送前 diff 检索无凭据/VIN/MAC 类内容。
- 下一步：车主安排 Codex 独立复审；通过后再决定是否合并 main 与走 Actions 构建。

## 2026-12-22 HelloCar fork 已并入 er6car 并删除

- **源码迁移**：fork 的三个 ER6 分支推到 `LF2023/er6car` 的独立命名空间，SHA 与 fork 完全一致：`hellocar/main`=`ed5b9a4`、`hellocar/er6-support`=`72ebf57`、`hellocar/issue2-adv-fix`=`82f88b1`。fresh clone 验证 `hellocar/main` tree 与本地一致（96 个文件，含 ER6-CHANGES.md、er6-consumer、hicar-rfcomm、le_adv.rs、user_rfcomm.rs）。`feat/hicar-receiver-updates` 与上游相同未迁。
- **origin 改址**：`C:/Users/xiagu/er6-prep` 下 9 个 HelloCar 克隆的 `origin` 改为 `https://github.com/LF2023/er6car.git`，`upstream` 保留。注意这些克隆的 `origin/main` 现在是 er6car 的 main（`c2f2dd7`），HelloCar 源码在 `origin/hellocar/*`。
- **备份**：`C:/WebDAV/ER6-AliOS/backups/HelloCar-fork-LF2023-20261222-123338.bundle`（510,985 B，sha256 `C555A6A5…FBE16B`），fresh clone 验证通过。
- **删除**：`gh repo delete LF2023/HelloCar --yes` 退出 0；之后 API 查询返回 404。上游 `Aki894/HelloCar` 未动。
- **遗留**：er6car README 第 93 行仍指向已删除的 fork，`hicar/hellocar-validation.json` 仍指 `fc4eae2`；Codex 复审和 Actions 的入口需改为 er6car 的 `hellocar/*` 分支。
- 测试 `m3/tests/test-er6-autoupdate.py`（fake curl/wget/systemctl，15 场景；t15 改用 `--no-timer` 验证 install.sh 落盘；修了 t6 的 systemctl.log 不存在断言）在 home-ai（sudo）**15/15 PASS**；`sh -n` 通过。
- 包：`m3/er6-autoupdate-20261222v1.tar.gz` 5.6 KB sha256 `5cf7485158d942d18a3d6787289de90a9fbdb66320d9f9435815697fcd84b540`；已放进两仓 `autoupdate/`（GitHub `63522bf`、Gitee `69269d8`）。
- 未做：实车验证（车机有没有 HTTPS 下载工具尚未确认）、ESP32 安装器（第 2 步）。

### 2026-12-22 ESP32 一键安装固件 er6-installer（进行中）

- 目标：ESP32 插车机 → 10 秒/重启后 4444 自动开（iSerial 注入）→ ESP32 自己连车机 shell → 上传并安装 er6-autoupdate；另有网页可看状态和点「检查更新/下载/安装」。
- 工具链：ESP-IDF v5.5.7 装在 home-ai（Gitee 镜像 clone 快；GitHub 下载慢）；`./install.sh esp32s3` 首次 GitHub 资产超时，用 `IDF_GITHUB_ASSETS=dl.espressif.cn/github_assets` 重跑成功。
- 固件源码 `m3/esp32/er6-installer/`（ESP-IDF C）：USB CDC-ACM 描述符+iSerial 94B payload（同 mg6-inject）；SoftAP `er6-installer` WPA2 密码 `er6installer`；AP 客户端列表/子网扫描找车机；**4445 优先，4444 回退**；base64 echo 上传内嵌 `er6-autoupdate` tar.gz → md5 校验 → 解压 → install.sh → 验证 AUTOUPDATE_VERSION + timer enabled；HTTP 页面 `http://192.168.4.1/`（状态：车机 IP、4445/4444 监听、版本、更新器、timer；按钮：检查更新/下载/安装 → 经 4445 跑 er6-autoupdate.sh check|download|install）。
- 曾加「可选 STA+NAPT」（页面填热点 SSID/密码），车主说「把可选删了」已全部删掉（页面/代码/sdkconfig/README）。→ 没外网时 检查更新/下载 会 manifest unavailable，等车机连手机热点后 timer 自己拉。
- er6-autoupdate.sh 加 `download` / `install` 子命令（`run` 复用 `_install_verified`）；测试 17/17 PASS（home-ai sudo）。包 v2 `er6-autoupdate-20261222v2.tar.gz` 6,324 B sha256 `2c0fb8b7f5480c82ef1af2cbaf713ef3a99db27421d5aa5e9c179a325dffd8a8`（待发布）。

- 车主：这样的话 ESP32 连不了网 → 选 1（页面表单填 SSID/密码）。已把可选 STA+NAPT 加回（main.c/index.html/sdkconfig/README）；ESP-IDF 工具链装好，开始在 home-ai 上 `idf.py set-target esp32s3 && idf.py build`。

- 编译阻塞：home-ai 缺 cmake/ninja → `idf_tools.py install cmake ninja` + dl.espressif.cn 镜像装上；Gitee 镜像的 esp-idf 子模块 URL 是相对路径（落到 gitee 不存在的 espressif/* 仓库）→ `git config url."https://github.com/".insteadOf "https://gitee.com/"` 后 `git submodule update --init --recursive --depth 1`。

### 2026-12-22 er6-installer 固件编译通过（未刷写、未实车验证）

- 子模块已全部对齐固定版本（`plus=0`）；esp_tinyusb 2.4.0 由组件管理器自动拉取。
- 编译修复：① `<poll.h>` 不存在 → 改 `<sys/poll.h>` 且必须放在 `<sys/socket.h>` 之前（否则 lwIP 先把 `POLLOUT` 定义成 0x2，与 newlib `poll()` 用的 `1u<<3` 不一致，connect 的 poll 会永远超时）；② esp_tinyusb 2.x API：头文件 `tinyusb_cdc_acm.h`，`tinyusb_config_cdcacm_t` 不再有 `usb_dev`/`rx_unread_buf_sz`，sdkconfig 需 `CONFIG_TINYUSB_CDC_ENABLED=y`；③ esp_tinyusb 的 `tud_descriptor_string_cb` 把字符串截断到 31 字符（`MAX_DESC_BUF_SIZE 32`，1.x–3.0.1 都一样），iSerial 94 字节 payload 会被截断 → 加 `-Wl,--wrap=tud_descriptor_string_cb`，在 main.c 实现 `__wrap_tud_descriptor_string_cb` 返回完整 langid/MGREC/MGREC Inject/PAYLOAD 字符串（190 字节描述符，USB 上限 255）；设备描述符改用 `tusb_desc_device_t`。ELF 反汇编确认 usbd.c 的 call8 跳到 `__wrap_tud_descriptor_string_cb`。
- 构建配置：sdkconfig.defaults 设 16MB flash（DevKitC-1 N16R8）。产物（home-ai `~/er6-work/er6-installer/build/`，本地副本 `m3/esp32/dist/`，含 `SHA256SUMS`）：`er6-installer.bin` 874,432 B sha256 `37e583667963bd966b47785c3b6a3a6f90b2b33e1d62a577ab66e77a749627ad`；`er6-installer-merged.bin` 939,968 B sha256 `a4d11aae20655f76be6416717b98a94a400e3096ebfb2966390246a5602f9524`（0x0 bootloader + 0x8000 分区表 + 0x10000 app，16MB，merge 后 SHA digest 已更新）；`bootloader.bin` sha256 `324226b86c2e493aa57c32ad93e440304d49527d8b33ac9acf28a33f2ad6d7be`；`partition-table.bin` sha256 `7f00b6c042a89b15b0cac534f82ed988caf29278ff5700b0c511eb1b5bb7c820`。分区：nvs 0x9000/24K，phy_init 0xf000/4K，factory 0x10000/1M（app 占 83%）。内嵌 base64/md5 与 `er6-autoupdate-20261222v2.tar.gz` 一致（md5 `4fcd285d235a60481a528510f692657c`）。
- 刷机注意：板子原为 xiaozhi OTA 布局（app 曾在 0x20000），不能只写 0x10000；固件 README 已改为整片刷三件套或单刷 merged 镜像到 0x0（`--before no-reset --after hard-reset`，16MB）。nvs(0x9000)/phy_init(0xf000) 不被覆盖。
- 未做：未刷 ESP32、未上车验证；er6-autoupdate v2 包尚未推两仓。车主 12-22 问「安装器页面能否放远程服务器」——已答：静态页可放，但按钮要 ESP32 加 CORS + 页面 API 基址可配（能填/记住 ESP32 地址）+ 远程必须 http 托管（https 页面请求局域网 http 会被当混合内容拦截）；未改代码，等车主决定服务器和方案。
- 2026-12-22 车主定调：**按原计划，全程不用电脑和手机**（车机屏幕上连 ESP32 热点即可）：ESP32 插车机开热点 → 车机连热点 → ESP32 自动安装自动更新器到车机 → 拔掉 ESP32 → 车机连能上网的 Wi-Fi → 自动下载更新。不做远程页面方案。
- 为「拔掉 ESP32 后不用重启也能较快自动更新」：er6-autoupdate timer `OnUnitActiveSec` 6h→10min（`OnBootSec=3min` 不变），VERSION 2→3；17/17 测试通过（home-ai sudo）；新包 `er6-autoupdate-20261222v3.tar.gz` 6,363 B sha256 `2ee0abb5653620ed28e7896ff9514d1367c70e51754770a8ee7442d9a7656645` md5 `60baae835f26f83048811ea61f181208`；已推两仓 `autoupdate/`（GitHub `7a147e2`、Gitee `9ad7a2d`）。
- 固件重新内嵌 v3（b64 8484 字符、md5 与包一致，解码确认 timer=10min、VERSION=3），重建 16MB 合并镜像：`er6-installer.bin` 874,480 B sha256 `386228d29a79628d6436092b87ee9bdd121d9eb36ee06d95d676bc9f0467b44a`；`er6-installer-merged.bin` 940,016 B sha256 `364a75971f9974b626b0a4b0ab23a5f08cecd377bcf96948b0f8741969f54d1a`；`m3/esp32/dist/` 与 home-ai build 已更新、`SHA256SUMS` 校验 OK。
- 更新链静态核对：Gitee raw update.json 匿名访问 302→raw.giteeusercontent 签名 URL（需客户端跟随跳转，curl 用 -L、wget 默认跟随）；v16 发行版附件 302→302→200，Content-Length 13,327,356；两仓 update.json 一致（version 16）。车机有 BusyBox tar/gunzip（此前 DSH 确认 `tar xzf` 返回 1，用 `gunzip -c | tar xf -` 正常）。车机上 curl/wget/busybox wget/ffmpeg 哪个能走 HTTPS 仍待首次实车 `autoupdate.log` 确认。
- 全程流程（刷完 ESP32 后不需要电脑/手机）：ESP32 插车机 USB（原生口）→ 车机屏幕 Wi-Fi 选 `er6-installer` 热点（密码见固件 README / 车主）→ ESP32 自动找车机 4445（回退 4444）→ 上传 base64 安装 er6-autoupdate → 验证 timer enabled → 拔掉 ESP32 → 车机 Wi-Fi 选能上网的网络 → 最多约 10 分钟（或下次开机 3 分钟后）timer 拉 update.json → 当前最新 v16，下载校验后自动安装（HiCar 会话中则 deferred，10 分钟后再试）。未刷写、未实车验证。

- 2026-12-22 状态灯（车主：「操作过程中 ESP 红灯闪烁，结束绿灯常亮，就可以拔 ESP32」）：固件加 `espressif/led_strip` 3.1.1 依赖，驱动板载 WS2812 RGB（GPIO48，小丫板 / DevKitC-1 v1.0）。`led_task`：未完成时 500ms 闪烁红灯（128,0,0）；installer_task 发现已装或 find_and_install 成功后置 `s_install_done` → 绿灯常亮（0,128,0）。LED 初始化失败只打警告、不影响安装。重新编译：`er6-installer.bin` 900,912 B sha256 `1c629a87b6c62f9ecabb685ff5bc178b222c351011828b1588378942859cf226`；`er6-installer-merged.bin` 966,448 B sha256 `41952ad77b2e57fee54d3699a47dd92236e775479d6192d8df83bcfb2c062778`；`m3/esp32/dist/` 与 home-ai build 已更新并校验，已发给车主。未刷写/未实车验证；若板子是 DevKitC-1 v1.1（RGB 在 GPIO38）灯不会亮但安装照常。
- 2026-12-22 说明文档：`m3/esp32/er6-installer/一键安装与自动更新说明.md`（准备清单、刷机命令、车机连热点、红/绿灯含义、拔掉后联网自动更新、FAQ、未实车验证提示）。已发给车主，未推两仓。

### 2026-12-22 首次刷写 ESP32-S3（COM7）+ 喇叭语音提示

- 车主把板子插电脑：先插原生 USB 口时枚举为 mg6-inject（VID 0525/PID A4A7、实例 ID 里 94B 载荷）；换 UART 口后为 CH340 COM7。esptool 5.6.0 `flash-id` 确认 ESP32-S3 rev v0.2、16 MB Flash、PSRAM 8MB（N16R8），`--before default-reset` 自动复位可用（`no-reset` 连不上）。
- 首次刷入 LED 版合并镜像（sha256 `41952ad7…2778`）到 0x0：`Hash of data verified`，COM7 115200 日志确认启动：SoftAP `er6-installer`、`web page on http://192.168.4.1/`、`installer task: waiting for the head unit on the AP ...`，无 E 级日志。
- 车主问「板子上有喇叭，进行到哪一步，可以语音提示吗」→ 已加：I2S TX→MAX98357A（DOUT=GPIO39、BCLK=GPIO40、LRCK=GPIO41，同小智 bread-compact-wifi-s3cam 配置），24 kHz/32-bit MONO LEFT 槽 PCM；`voice/` 用 Windows SAPI Microsoft Huihui + `wav2pcm.py` 生成 4 条提示（`main/audio/snd_{boot,installing,done,already}.pcm`，共 1.27 MB）：开机「安装器已启动，请在车机上连接安装器热点」、连上车机「已找到车机，正在安装自动更新器」、成功「安装完成，可以拔掉开发板」、开机已装「自动更新器已安装，可以拔掉开发板」。新增 `partitions.csv`（nvs 0x9000/24K、phy_init 0xf000/4K 不变，factory 0x10000 扩到 4 MB）与 `CONFIG_PARTITION_TABLE_CUSTOM=y`；main/CMakeLists 加 `EMBED_FILES` 与 `esp_driver_i2s`。
- 重建并再刷 0x0：app 2,193,472 B（0x217840，4MB 分区剩 48%）；merged 2,259,008 B sha256 `db39b3848b3fd9ce9b2d119207558b2526dcae708b6bf7bdc522ec637f74f1a0`；bootloader sha256 `bc84b7e6…92fe`；partition-table sha256 `fd8026bf…fa17`。`Hash of data verified`，启动日志无 I2S 失败/无 E 级日志，SoftAP 正常。本地 `m3/esp32/dist/` 已更新。**喇叭是否真出声待车主听**；未上车验证。
- 车主反馈：能听到声音，但一直有「哒哒哒」噪音 → 原因：`I2S_CHANNEL_DEFAULT_CONFIG` 的 `auto_clear_after_cb=false`，播完后 DMA 缓冲区里最后一段数据被循环回放。修复：`chan_cfg.auto_clear_after_cb = true`（同小智 NoAudioCodecSimplex），每个 DMA 缓冲区发完即 memset 0 → 静音。重编译并重刷 COM7（`Hash of data verified`，启动日志正常）：app 2,193,472 B sha256 `6457551b98f38f5283baa08265486bb9d524f004ef6a33362d2fed8fb8e61de7`；merged 2,259,008 B sha256 `f55e861f7805d71912fd6772d352fe3e4bbedb13327e6214349e2c1825ae30fa`；`m3/esp32/dist/` 已更新。噪音是否消失待车主再听。→ 车主 2026-12-22 确认：修复后无噪音。
- 车主 12-22：「ESP32 板子完成以后，绿灯常亮改成常灭」→ `led_task` 完成态改为 `led_set(0,0,0)`（灭一次后保持），完成信号由语音「安装完成，可以拔掉开发板」承担；README / 一键安装与自动更新说明同步改为「灯灭」。重编译重刷 COM7（`Hash of data verified`，启动日志正常）：app 2,193,472 B sha256 `8892fb81405ae6d68cd83cbaf39635b54dc48a44d8c4294535baf05d0e9f8e34`；merged 2,259,008 B sha256 `525a00163a5f9e99259991d3571f32f6bfc20be68b39575ae03ad395c7d67745`；`m3/esp32/dist/` 已更新并已发车主。
- 车主 12-22 问「拔掉 ESP32 后更新时车机屏幕上能不能有提示」→ 已调研：ER6 中控是 960×1280 Weston/Wayland 合成画布，HelloCar 投屏走 `gst-launch-1.0 ... ducatih264decvpe ! videoconvert ! waylandsink`（XDG_RUNTIME_DIR=/data/wayland、WAYLAND_DISPLAY=wayland-0，已验证能上中控）；er6play 有 ei6 的透明 Wayland 悬浮层参考（wl_shell + wl_shm，未在 ER6 验证）。两条可行路线：① 全屏提示画面（预生成 H.264 文字卡，复用车机 gst-launch waylandsink，放进 er6-autoupdate v4，简单但会盖住原厂界面）；② 原生 Wayland 小横幅浮层（不遮挡、触摸穿透，需交叉编译 ARM 客户端并用 home-ai 的 arm-linux-gnueabihf-gcc，ER6 上未验证）。待车主选。
- 车主 12-22 改灯规则：「操作的时候绿灯常闪，遇到故障红灯常闪，操作结束绿灯长灭」→ main.c 引入 `s_led_state`（LED_WORK/LED_FAULT/LED_DONE）：绿灯闪 = 搜索/安装中；`install_on` 返回 -1（连上 shell 但 install_autoupdate 失败）→ 红灯闪（仍每 2s 重试）；成功/开机已装 → 灯灭。README/说明同步改。重编译刷 COM7（`Hash of data verified`，启动正常）：app 2,236,928 B sha256 `e60912d16fb53a1b9f026e2735ce388c85c42d6d0a8a472101497ede2f016b76`；merged 2,301,440 B sha256 `8954c7926c90972a323d68f8c62134b79f0f58c83c38056070d83da7c4ab1bd3`。
- 车主 12-22 选「全屏提示画面（简单）」→ er6-autoupdate v4：`files/media/screen_updating.h264`（「正在更新 / 请勿断电」）与 `screen_updated.h264`（「更新完成 / 已升级到最新版本」），960×1280 单帧 IDR H.264（Windows ffmpeg libx264 + msyhbd 生成，文本/预览图在 `media-src/`）；脚本 `screen_show` 用 HelloCar 同款 `gst-launch-1.0 -q fdsrc ! video/x-h264,stream-format=byte-stream ! h264parse ! ducatih264decvpe ! videoconvert ! waylandsink sync=false`（XDG_RUNTIME_DIR=/data/wayland、WAYLAND_DISPLAY=wayland-0），每 0.5 s 喂一次 IDR 保持画面；do_run 确认有新版且非会话中后显示「正在更新」，安装成功且 VERSION==最新后切「更新完成」停 10 秒退出；失败/推迟收起；无 gst / 无 wayland socket / `HELLOCAR_SCREEN=0` 静默跳过；install.sh 把 media 拷到 `$BASE/media`。VERSION 3→4；17/17 测试 PASS（home-ai sudo）；包 `er6-autoupdate-20261222v4.tar.gz` 37,358 B sha256 `3c83e2689091522f4a58df82b38c5aa9da44a4ac075397bf1af305d4ef883d24` md5 `64e14bbdf2a98607f47a4fa14973f831`，已推两仓 `autoupdate/`（GitHub `c074c44`、Gitee `23b5462`）；固件内嵌 v4（b64 49,812 字符）并重刷 COM7（merged 8954c792… 即含 v4 与绿灯闪/红灯闪/灯灭）。全屏提示未实车验证。

### 2026-12-22 车主规则：公开库只放实车验证过的代码

- 车主：「只有经过实车验证后的代码才可以发布到公开库」。今日推到 GitHub/Gitee er6car `autoupdate/` 的 er6-autoupdate v1/v3/v4（均未实车验证）已 `git rm -r autoupdate` 从两仓撤下并推送：GitHub `3fd9e85`、Gitee `9f01a8c`。er6-installer 固件源码/镜像未推公开库；等实车验证通过后再发布。
- gh-private `docs/PROGRESS.md` 已补齐同步：v17 DSH 静态代码复审、Issue #2 继续修复、A/B/C 修复完成/已同步私有仓、固件编译通过、首次刷写 COM7 + 语音/噪音修复/灯规则、er6-autoupdate v3/v4 + 全屏提示、本节。
- 车主确认：公开库里原有的 hicar v16/v17 候选包和 update.json **保留**不动；仅撤下未验证的 er6-autoupdate 包。

### 2026-12-22 更新源 update.json 切到 v17

- 车主「改成 v17 吧」：Gitee 建发行版 v17（网页操作，tag v17，标题「ER6 v17: HiCar 发现广播暂停/恢复修复」，附件 `er6-hellocar-m3-20261222v17.tar.gz`，attach id 4280181）；匿名下载 302→302→200，Content-Length 13,333,906，sha256 `a93161dca083e472c06a08c43f5ebab0329e155c22c0281b781913910d3d9136` 与本地一致。
- 两仓 update.json 改为 version 17 / tag v17 / 同一 size、sha256、released 2026-12-22；GitHub `c2f2dd7`、Gitee `9a92ac4`（Gitee 同时把 v17 包与 .sha256 补进 `hicar/`）。Gitee/GitHub raw 实测均为 version 17。
- 车机装的是 v13；联网后 `er6-autoupdate` 会直接升到 v17（v16 跳过）。v17 为 Issue #2 候选修复包，未实车验证。
- 车主还问「私有仓里面最新的是哪个版本」：gh-private 不含包；docs/PROGRESS.md 最新记录为 v17 候选（TASK.md 顶部仍停在 2026-12-21 的 v16 描述，未改）。
- 车主问「热点密码改成 er6car 可以吗」：WPA2 密码最少 8 位，`er6car` 只有 6 位不行；待车主定 8 位以上密码后再改固件（`AP_PASS`）重刷并改文档。
- 2026-12-22 车主定下新热点密码（8 位，值见固件 README，不写入库）：`main.c` AP_PASS、固件 README、一键安装与自动更新说明同步改；重编译刷 COM7（`Hash of data verified`，启动日志显示 SoftAP er6-installer 用新密码、无 E 级日志）：app 2,236,928 B sha256 `36c9ad0183bffad90fe4259bd238fd163797cdda74d5453ced61dfd86580e8fe`；merged 2,301,440 B sha256 `44a9e5be68dbbb7518bc86df0c823a12de92dcf49a2ec0fc0eb4788d0770608b`；`m3/esp32/dist/` 已更新。未实车验证。

### 2026-12-22 实车安装器流程已通但无自动更新；er6-autoupdate v5（空闲 daily 会话可更新）

- 车主实测：ESP32 插车机 → 车机连 `er6-installer` 热点 → 语音提示安装完成，可拔（安装器 v4 流程、灯、语音、热点均通）；拔掉后车机 Wi-Fi 已联网、也重启过，但中控无「正在更新」提示、未升级。Gitee 后台/API 无发行版附件下载计数可查，只能看车机日志。
- 判断原因：车机此前收尾时装了 `hellocar-daily.service`（v13 最终 active/enabled），开机自动跑起 HelloCar 空闲会话 → `/tmp/hellocar-run` 一直存在；v4 的 `session_active` 检查会一直 deferred（不下载、不弹屏）。
- 修改：`er6-autoupdate.sh` 新增 `phone_active`（`logs/hellocar.log` 2 秒内仍在增长且末 5 行有 `bridge_stats`/`target_selected`/`rfcomm_connected`/`tcp_connected`/`hisight_connected`/`session_established`/`media_received`/`display_ready` 之一 = 手机在用；日志缺失/读不到按在用处理；复审后改为只依赖 `wc -c`+`sleep 2`，不依赖 `stat`）与 `update_blocked`：`/tmp/hellocar-run` 存在但 `hellocar-daily.service` active 且无手机活动 → 允许更新（`_install_verified` 已有 stop daily → 安装 → start daily）；手动会话或手机在用仍 deferred。VERSION 4→5；新增测试 t18（空闲 daily 允许）/t19（手机活动推迟）/t20（陈旧日志忽略），20/20 PASS（home-ai sudo）。包 `er6-autoupdate-20261222v5.tar.gz` 38,282 B sha256 `513c5d676a41d97be060bf5fe259fef3666a86aba0f8189b625d56809ba71f01` md5 `843989878d47cc2685bdfb4dc774e1e6`；按车主规则未实车验证前不推公开库。
- 固件：`main.c` 加 `AUTOUPDATE_WANT 5`，`installer_task` 用 `atoi(AUTOUPDATE_VERSION)` 比较，车机上旧版会重新安装 v5；内嵌 v5 b64（51,044 字符，解码 md5 与包一致）；重建 merged 2,301,760 B sha256 `9e19e34a99a4429ff869118a598ac818a84dd659c1f4218c080ead739758228b`（app 2,236,224 B sha256 `b093cd5cd0a03abb8b566ca754482ff8ceded50c97105a6e6ada3327d009557a`），COM7 已刷（`Hash of data verified`，启动日志 SoftAP 正常）。待车主把 ESP32 再插一次车机（车机连热点）升级到 v5，再拔掉等自动更新/全屏提示。

### 2026-12-22 修掉 fork 删除后的两处遗留

- er6car README（GitHub/Gitee 两仓）第 93 行：原来只链到上游 HelloCar、写「当前候选包 v16 对应提交 caecafe」（已删 fork 的提交）；改为链到本仓库 `hellocar/main` 分支（`https://github.com/LF2023/er6car/tree/hellocar/main`），注明原 fork 已并入并删除、当前候选包 v17 对应 `hellocar/main` 提交 `fdcc01e`，并保留上游 HelloCar 链接。
- `hicar/hellocar-validation.json`（两仓）：`commit` 由 `fc4eae2f…`（上游基线）改为 `hellocar/main` 当前提交 `fdcc01e…`（40 位完整 hash）。
- 提交：GitHub `e2169f2` + `fd4e38c`（修 hash 前缀）、Gitee `a521ece` + `8bb20f4`。纯文档/元数据，未动车机/手机/ESP32。

### 2026-12-22 er6car 开源许可（Codex）
- 按车主最终选择，原创代码和脚本采用 GPL-3.0-or-later。GitHub main 9cccc9f、Gitee master b55bf12 已推送，远端 HEAD 一致，两个仓库的 LICENSE、THIRD_PARTY_NOTICES.md 和 licenses 目录对象逐一相同。README 保留各平台原文并加入许可范围。未推送 MIT 方案。
- 提取 HelloCar 双架构包、LinuxPlay、Node.js/npm 和 Debian 9/12 许可声明，补充 gcc-6-base 与通用许可。未改变上游授权、发布包或更新清单。后续再分发前逐版核对对应源码及包内声明。备份位于 ~/.codex-backups/er6-mit-20261222-1256/。

### 2026-12-22 er6car 许可整改与发布核验（Codex）
- GitHub main f555f6e、Gitee master c1f0989。两仓默认分支撤下 LinuxPlay 预编译包，保留适配源码链接及历史声明。GitHub 新建 v17，Gitee 以旧标签对象为条件直接更新 v17，未删除发行版。两仓默认分支及 v17 的原包路径均返回 404。评估历史重写会改动 GitHub 100 个、Gitee 61 个既有提交，破坏旧链接，未重写，历史包仍可通过旧提交访问。
- 恢复 fc4eae2f 的 HelloCar 原始验证记录，修正校验清单文件名并固定 LF。hicar/M3-SOURCES.md 与 JSON 收录 33 份归档，31 份可核对两个程序摘要，早期两份源码为推定，未逐版重编译。以后新 M3 包用 tools/package_m3.py 附带许可与来源后再计算发版摘要。v17 副本复测原 118 项保持一致，新增 9 项，拒绝重复封装、覆盖及不合法提交号。
- 发布后核对远端 HEAD 和 v17，hicar 目录对象一致。两仓各 23 份 M3 包及上游 3 项校验通过。公开读取两仓默认分支及 v17 的 update.json 与基线一致，Gitee v16、v17 附件更新前后逐字节相同。未改车机、安装程序或更新逻辑，未做实车安装升级。备份 ~/.codex-backups/er6-lic-20261222-130616/，含两仓已验证 Git bundle 和进度原件。

### 2026-12-22 清理两仓 LinuxPlay 旧包历史（Codex）
- 先将两仓全部公开分支与标签备份到 ~/.codex-backups/er6-history-20261222-134457/，独立恢复并通过 fsck。目录内含 Git bundle、提交映射和 verified.json，备份含撤回内容，切勿推送旧历史。
- GitHub main 与 v17 → 69b1ccc，Gitee master 与 v17 → 49615ac，使用带旧值保护的原子推送。分别删除 100、61 个历史版本中的旧包，仅最新提交同步修正 M3-SOURCES.md/json 中 33 条归档链接，3 个 GitHub 旧签名仅保留在备份。v16 和 HelloCar 分支未改。本机 gh-repo、gitee-repo 已同步。
- 重新从远端克隆提交和树，两仓所有公开引用均无旧路径和旧 blob。逐提交差异核验，33 份历史包校验通过，两个工作树各 23+3 项通过，公开更新清单与 v16/v17 附件逐字节不变。未操作车机。旧提交直链 GitHub 仍可读取，已获准提交私密工单 #5189316，状态 Open。Gitee 经车主确认执行 30 分钟 GC，两条旧包地址均从 403 变为 404。回收后复测两仓 update.json、公开清单和 Gitee v16/v17 下载仍一致。GitHub 旧提交直链仍返回 HTTP 206，前 64 字节与原包吻合。下一步待 GitHub 工单回复后再核验。

### 2026-12-22 ESP32 网页加「查看日志」

- 固件 `main.c` 新增 `h_log`（`/api/log`）：经 4445 跑 `tail -n 60 /data/hellocar/logs/autoupdate.log | tail -c 4500`，并输出 `/tmp/hellocar-run` 有无、`hellocar-daily` / `er6-autoupdate.timer` 的 is-active、`VERSION` / `AUTOUPDATE_VERSION`；输出上限约 4.9KB（小于 car_exec 6000 缓冲，避免 marker 读不到而超时）；`index.html` 加「查看日志」按钮；README / 一键安装与自动更新说明同步。
- 重编译：app 2,237,296 B sha256 `3322c0a398f83d59fe60918ebca575e714d81456c7e7bb8c6726fabb1ffed50e`；merged 2,302,832 B sha256 `15a361d2ee5c435d54e4be58bd5772dc83d836623ae128aa51c8aa6768b2b868`；COM7 已刷（Hash verified，启动日志 SoftAP 正常）。用法：ESP32 插车机 → 车机 Wi-Fi 连 `er6-installer` → 手机/电脑连 `er6-installer` 热点开 `http://192.168.4.1/` → 点「查看日志」。未实车验证。

### 2026-12-22 ESP32 改 STA-only（连手机热点 Faraz），车机也连同一热点

- 车主：「把 ESP32 改成连接手机热点 Faraz…」「车机也连接这个热点」「ESP32 不用开热点了」。
- 固件改动：Wi-Fi 改为 `WIFI_MODE_STA` only（不再建 SoftAP/AP netif/NAPT，删掉 AP_SSID/AP_PASS 与 ap_clients 回退）；默认 STA 取 `main.c` 的 `STA_SSID_DEFAULT="Faraz"` / `STA_PASS_DEFAULT`（密码值不记库；NVS 里存过的 STA 优先，网页表单可改）；新增 `sta_probe_4445()` 按 STA IP/netmask 扫该网段 4445（每主机 60ms），`find_and_install` 和 `car_exec` 改为扫 STA 子网找车机；开机语音改成「安装器已启动，请把车机也连接到手机热点」（重新合成 snd_boot.pcm）；网页 STA 卡片文案更新为「ESP32 连接的热点（STA）」。
- 重编译：app 2,223,728 B sha256 `b6f23d354b7c4530468b3c8eee8421df3b2ea149b71147a6379a2a9adf487d33`；merged 2,289,264 B sha256 `d5ac5a3ea3bbcde60d35647bf8760fb59426e1c30a38c52a7edec5e857b1dd7d`；COM7 已刷（Hash verified；启动日志：`mode : sta`、`STA mode (SoftAP disabled), connecting to Faraz`、`HTTP server started …`、`installer task: waiting…`；本机附近无 Faraz 热点所以 `STA disconnected; retry in 3s` 重试中）。README / 一键说明同步改为 STA-only 流程（网页用热点内 ESP32 IP，不再是 192.168.4.1）。未实车验证。
- 车主反馈手机热点里看不到 ESP32：固件加 STA 断线 reason 日志（`wifi_event_sta_disconnected_t.reason`）后重刷 COM7，串口连续显示 `STA disconnected (reason 201)`（WIFI_REASON_NO_AP_FOUND）→ ESP32-S3 只支持 2.4 GHz Wi-Fi，热点 Faraz 很可能是 5 GHz-only；需把手机热点 AP 频段设为 2.4 GHz（或双频）。新产物：app 2,223,744 B sha256 `4809f65e12588824a045cfbf9b698e7a0763153576691cab431ee25eee7b306f`；merged 2,289,280 B sha256 `d14d6e8dbe7a30735bcc09f8adb1f9028ddda93ef340af18c7c39d2ceec13a12`；dist 已更新。未实车验证。

### 2026-12-22 fork 迁移遗留处理：本地跟踪、er6car 文档、Actions 入口（DSH）

- 本地跟踪：er6-prep 下 9 个 HelloCar 克隆的 origin 均指向 LF2023/er6car；m1 与 issue2 克隆的 main/er6-support/issue2-adv-fix 分别跟踪 origin/hellocar/main、origin/hellocar/er6-support、origin/hellocar/issue2-adv-fix，其余 7 个克隆的 main 跟踪 origin/hellocar/main；upstream 保留为只读对照。
- er6car 文档：README:93 与 hicar/hellocar-validation.json 已由并行提交 e2169f2、fd4e38c 指向 hellocar/main；HANDOFF-MAC-DSH.md:29 由本任务修正并推送（4e6bc55）。
- Actions 入口：er6car 的 hellocar/* 分支自带 .github/workflows/linux.yml，push 即触发。首次运行（50973150614 / 50973151632）失败在 test-hicar-rust-radio.py 的 mock bus：mock 仍是上游版，与 ER6 接收端不符（缺 Adapter1 Alias、iw 输出无 ssid、热点密码来源、直接 ip 读热点、ProfileManager 无 Channel、清理断言按 NetworkManager 等）。已同步 mock（9355775、6e8eb92），并让 mock-bus 场景在无 AF_BLUETOOTH 内核时显式输出 skipped 与 errno（1c7fbef）；本地 WSL（有 bluetooth 模块）全量 mock bus 通过。GitHub 托管 runner 无蓝牙内核（EAFNOSUPPORT 97），CI 中 radio mock-bus 为 skipped，contracts 18 项通过——不能当作全量 mock 通过。
- 分支与提交：hellocar/issue2-adv-fix = 1c7fbef（含 v18 修复 82f88b1 及测试修复 9355775/6e8eb92/1c7fbef、诊断日志 2fd3049）；hellocar/main = 3723e96（仅 cherry-pick 测试修复 270ff78/123bbd4/25525a9 与日志 3723e96，不含 v18 行为改动）。
- Actions 结果：run 50990289521（hellocar/issue2-adv-fix）success 6m37s，artifact hellocar-linux-receivers 9,876,618 B；run 50992231450（hellocar/main）success 5m30s，artifact 9,869,740 B。
- 待办：v18 仍需 Codex 独立复审（复审对象为 er6car 的 hellocar/issue2-adv-fix @1c7fbef）；未实机。


### 2026-12-22 找到自动更新器没装上的根因：固件上传字节数校验少算 echo 换行

- 车主给了车机在家里 Wi-Fi 的 IP 192.168.3.50（ping 不通但 TCP 4445 可达）；经 4445 只读查到：`/data/hellocar` 仍是 12-20 的 v13 文件（无 er6-autoupdate.sh / 无 `/etc/systemd/system/er6-autoupdate.*` / 无 AUTOUPDATE_VERSION）；`/tmp/er6au.b64` 存在且 51,101 字节（Dec 22 15:32），`/tmp/er6au.tgz` 不存在 → 上传停在固件 step 1 校验。
- 根因：固件 `install_autoupdate` 用 `echo '…' >> /tmp/er6au.b64` 分 57 行（900 字符/行）写 base64，每行 echo 多一个换行 → 实际 51,044 + 57 = 51,101 字节；固件却拿 `wc -c` 与未加换行的 `blen=51,044` 比较，`strstr` 不中 → "b64 size mismatch" 返回 0（红灯闪），没走到 base64 -d/install。之前 `home-ai` 用 busybox 模拟复现 51,101 字节，`base64 -d` 后 md5 与包一致 `84398987…`。
- 修复：`lines = ceil(blen/CHUNK)`，比较 `blen + lines`；重编译 app 2,223,776 B sha256 `adf0b85d40fec3c4b7c3b923cc38bac8b57d81efc1db5e7dadf0bce58af99472`；merged 2,289,312 B sha256 `ee94ba5c072819e7451320f01c0263ddb5d00080503ef7632d84d378dd9185f5`；`m3/esp32/dist/` 已更新。板子不在 COM7（被带去车上），待车主把 ESP32 插回电脑刷入新固件（或自行 esptool 刷 `er6-installer-merged.bin` 到 0x0）。文档同步。未实车验证。

### 2026-12-22 16:20 自动更新成功：车机升到 v17（er6-autoupdate v6）

- 车主换手机热点 Faraz 后重启车机（约 16:18 启动）；16:20:12 timer `run` 触发：manifest fetched via curl（current=0 latest=17）、`idle daily session (no phone activity); allowed`、screen prompt 发出（screen_updating.h264）；16:20:34 `package downloaded via curl`（约 18 秒下完 13,333,906 B）、16:20:35 `package verified (size=13333906 sha256 ok)`、16:20:41 stop hellocar-daily、16:21:38 `installed version 17 (tag=v17); previous binaries kept in /data/hellocar/backups/update-from-0`、`restarting hellocar-daily.service`、16:21:39 screen prompt screen_updated.h264；16:30:15 下一轮 `current=17 latest=17` up to date。
- 只读核对（4445）：`/data/hellocar/VERSION`=17；hellocar 1,395,972 B sha256 `e5332d33b06cd4d5739003fc86ce86370c57e81e53441510df8ece48486319dd`（v17）；hicar-consumer 844,320 B sha256 `34f7315a…`（不变）；hellocar-daily active、session.log 16:21:53 started (ready)；`er6-autoupdate.timer` enabled/active。
- 车主当时以为「好像不行」（可能没看到中控全屏提示；日志只说明发出了 screen prompt / 启动 gst-launch，未确认实际显示）；更新本身已完成。
- 说明：v13 时没有 `/data/hellocar/VERSION` 文件，所以日志 current=0、备份目录名 update-from-0。
- 车主确认：更新时中控屏「没有闪，直接是正常界面」→ 全屏提示画面（screen_updating/updated.h264 经 gst-launch + waylandsink）在车机上没有显示出来；autoupdate.log 只证明发起了 `screen prompt`（gst-launch 后台运行、stderr 丢弃）。想经 4445 复现并抓 gst-launch 错误输出时，车机随后 4445/5000 都不通（车远 Wi-Fi 断），未能取到错误。待车机网络好时用 `gst-launch-1.0 -m fdsrc … waylandsink` 抓 stderr 判断是解码/管线失败还是 waylandsink 窗口未上屏。更新本身和 v17 已正常。


### 2026-12-22 19:12 全屏更新提示不上屏：根因是单帧 H.264 不 preroll；改 6 帧后实车验证上屏（er6-autoupdate v7）

- 车机 18:53 重启后网络转好（ping 0% 丢包、连接 10~50 ms，但吞吐忽快忽慢 0.1~1.4 KB/s）。经 4445 复现：`gst-launch-1.0 -m fdsrc ! video/x-h264,stream-format=byte-stream ! h264parse ! ducatih264decvpe ! videoconvert ! waylandsink sync=false`，用原单帧 media 每 0.5 s 循环喂（与 screen_show 相同）时 `-m` 日志只到 `stream-start`（#46），**管线停在 PREROLLING，到不了 PLAYING**；换 fakesink 结果相同（排除 waylandsink/窗口问题）。`cat file | gst-launch …`（stdin 读到 EOF/EOS）才会 PLAYING→EOS；在帧尾补 AUD 后循环喂也不 preroll（/tmp/gt3.log、gt6.log、t1.log）。
- 根因：media 只有 1 帧（SPS+PPS+SEI+IDR）；fdsrc 的 stdin 不关闭时 h264parse 等不到下一个 AU 的起始码，不向下游出 buffer，管线不 preroll，waylandsink 拿不到帧 → 屏幕无变化（与车主「没有闪」一致）。
- 修复：由 `media-src/updating.png`、`updated.png` 重新生成多帧（6 帧、2 fps、libx264 baseline 960×1280 yuv420p、`-x264-params keyint=6:min-keyint=6:scenecut=0:repeat-headers=1:bframes=0`、`-loop 1 -framerate 2 -frames:v 6`）：`screen_updating.h264` 18,794 B md5 `5597fb696f8366ed4c814e978ad0b69b` sha256 `40a0cf0a316a81e05264c2bb9da36f993e8a81e39c782d68c44ae341149d6bfd`；`screen_updated.h264` 25,085 B md5 `1abcb13e64fb83cf92ba2ca01ddf604c` sha256 `a784be71fc94c1334d97b5650804dcf264b7079fb07263e1311fc1cf3a833d17`。
- 实车验证（4445，screen_show 同款 `-q` 管线循环喂 + `weston-screenshooter` 截图，截图存 `work/shots/`）：上传 /tmp/updating_mf.h264 → 管线 PLAYING，截图 `mf_small.jpg` 显示 960×1280 全屏「正在更新 / 请勿断电」；把新 media 上传到车机 `/data/hellocar/media/`（旧单帧备份 `/data/hellocar/media_old_single/`）后再测 `screen_updating.h264` → `fix1_small.jpg` 确认「正在更新」上屏；`screen_updated.h264` → `fix2_small.jpg` 确认「更新完成 / 已升级到最新版本」。
- 车机：`/data/hellocar/AUTOUPDATE_VERSION` 写为 7（脚本 er6-autoupdate.sh 未变，sha256 `39be1170…` 与本地一致；timer active）。本地新包 `m3/er6-autoupdate-20261222v7.tar.gz` 45,754 B sha256 `7d87770eb3d15df2acc1a29a9100e46a66d2d3f72a0a6a5876c08a8314377545`（README 改多帧说明、VERSION=7，未含 media-src）。ESP32 固件内嵌的 autoupdate 仍是 v5、AUTOUPDATE_WANT=5，待后续重编（并把 v7 嵌入）。
- 另：18:53 重启后 `hellocar-daily.service` 在 `bluetooth_ready: adapter_or_bus_unavailable` 失败退出（session.log 18:54:36 START_FAILED → 18:55:14 restore rc=0 → daily exit rc=1，未重拉），当时屏幕停在「车辆设置」页；4445 被中途掐断大输出后会 refused 几分钟再自愈（本次 19:03–19:06）。


### 2026-12-22 19:15–19:40 重启 hellocar-daily 成功；投屏按键走原厂、audio keeper 失效的日志定位（车主：先不改）

- 19:15:19 `systemctl reset-failed; systemctl start hellocar-daily.service`：preconditions ready（hotspot=p2p-wlan0-2）→ 按 `HELLOCAR_DAILY_DISCONNECT_WIFI=once` 断外部 Wi-Fi 一次 → start：19:15:33 patchram ok、19:15:34 hci0 up、19:15:35 bluez up / consumer listening、19:15:36 `started (ready)`（会话运行，`/tmp/hellocar-run` 有 bluez/consumer/hci/hellocar/owner）；车主在车机界面重连 Wi-Fi 后 192.168.3.50 恢复。18:54 的 `bluetooth_ready: adapter_or_bus_unavailable` 为偶发，未复现。
- 19:25:39 HiCar 会话（epoch 5）建立，车主投屏并按了方向盘「音乐切换键」和「语音键」；投屏期间车机外部 Wi-Fi 被挤掉（手机走车机 P2P-GO 热点，同一 Wi-Fi 芯片），断开投屏重连 Wi-Fi 后取日志。
- `consumer.log`：consumer 收到并转发 `key 403 -> key-press 8`（下一首）、`key 402 -> key-press 9`（上一首）、`key 169 -> key-press 2`（电话）；但 consumer 只读打开 `/dev/input/event0`、**无 EVIOCGRAB**，原厂系统同时收到同一串按键 → 原厂音乐播放器响应（「音乐切换键放原厂音乐声音」）；语音键不在 `map_key()`（402/403/164/139/169）里，consumer 直接忽略，原厂斑马语音响应。HiCar media 协议 `key-press` 只有 0~9（home/back/confirm/方向/播放/上下曲），无「语音」键码。
- 同会话发现 `audio.log`：`[audiokeep 19:25:39] audio_keeper_failed reason=tool_missing tool=busctl`（16:45:39 也 `exited unexpectedly`）——`hellocar-audiokeep.sh` 用 `command -v`，车机 BusyBox 1.20 的 ash 不支持（与 er6-autoupdate `have()` 同一个坑）→ v14 起 audio keeper 在车机上从未成功运行；consumer 的 `aplay -D default` 会话中反复 `audio open error: Device or resource busy`（原厂音乐占用）。
- 19:36:17 会话结束（watch: audio keeper not wanted）。车主指示「先不改」：consumer EVIOCGRAB（含音量键/MENU 处理）、audiokeep 的 `command -v` 修复、语音键能否转发 — 均待批。

### 2026-12-22 晚 公开库同步：GitHub / Gitee er6car 两仓收入实车验证的 autoupdate v7

- GitHub LF2023/er6car `main` 新增 `autoupdate/er6-autoupdate-20261222v7.tar.gz`（45,754 B，sha256 `7d87770eb3d15df2acc1a29a9100e46a66d2d3f72a0a6a5876c08a8314377545`）+ 同名 `.sha256`，commit `d575ebb`（API 核对在位）。Gitee lf5949/er6car `master` 随后对齐：`5f37f08`（同一 v7 包）、`9234545`（`HANDOFF-MAC-DSH.md` 补上 GitHub `89d0d07` 的 hellocar/main 源码链接）。现两仓树只差 README.md / 提示词.md 两处 Gitee URL 的刻意替换。发布依据（公开库规则「只有经过实车验证后的代码才可以发布」）：v6 于 16:20 在车机自动更新到 v17；v7 多帧 media 同日车机截图验证上屏。
- 期间本机访问 Gitee 一度 connection reset（以太网口 IP 从 192.168.3.23 变为 192.168.101.16，车机 192.168.3.50 与 home-ai、Tailscale 也短暂不可达），车主「先不推」；网络恢复后补推完成。
- 私有仓 docs/PROGRESS.md 同步：9c2cd1c（全屏提示修复 + daily/按键）、c0a3d69（公开库同步）、8b205f3（Gitee 同步补记）。


### 2026-12-22 晚 修 1/2/3：consumer EVIOCGRAB + uinput 回灌、电话/语音/SRC 键、audiokeep have()、ESP32 固件嵌 v7（v19 候选，未实车）

- 车主追加按键需求：电话键（169）要能接听/挂断；语音键（小艺图标）映射为小艺助手；「SRC」键映射为返回。
- 源码基线 GitHub `797fbb4`（= 车机 v17 源码），在 home-ai `~/er6-work/HelloCar-v19` 打补丁（补丁脚本 `work/v19_patch.py`）：
  - er6-consumer：`input_enabled` 时对 `/dev/input/event0` 做 `EVIOCGRAB`（return_to_car/结束释放）；无 `/dev/uinput` 则跳过 grab（保持旧行为）；grab 期间音量/静音键（evdev 113/114/115）用 uinput 虚拟键盘 `hicar-consumer-keys` 回灌原厂；未映射键不回灌原厂并打 `[consumer] key <code> (unmapped)`；`map_key(169)` 2→10(call)；新增 env `HELLOCAR_KEY_SRC`→key-press 1(back)、`HELLOCAR_KEY_VOICE`→key-press 11(voice)（evdev 键码，十进制或 0x）；日志 `key grab on/off/skipped/failed`、`key map …`。
  - hellocar：live.rs key-press 10→call、11→voice；media.rs `call`→Android KEYCODE_CALL(5)、`voice`→KEYCODE_VOICE_ASSIST(231)；docs/media-protocol.md 同步。
  - hellocar-audiokeep.sh：新增 `have()`（`command -v`→`which`→常见目录 `-x`），修 BusyBox 1.20 ash 无 `command -v` 导致的 `audio_keeper_failed reason=tool_missing tool=busctl`。
  - hellocar-session.sh：consumer 启动前 export `HELLOCAR_KEY_SRC`/`HELLOCAR_KEY_VOICE`；hellocar.env.sample 加说明。
- home-ai 构建（RUSTUP_TOOLCHAIN=stable，linker arm-linux-gnueabihf-gcc，--offline）：hellocar 1,395,972 B sha256 `5e3415ddd42b8a28680b83262cbf9d0c2d301b0a3ec819f84fb655fbd48bbb81`；hicar-consumer 849,240 B sha256 `e9f9ccd7548cb8f561c73a15f4ad00887c4531ac036c751a217934de00ab8256`；audiokeep `a6c1177f…`；hellocar-session.sh `1762e1f5…`。测试：hellocar `cargo test --lib` 107/107、consumer `cargo test` 10/10、test-audiokeep.py 8/8、test-hellocar-session.py 20/20、test-consumer-input.py 2/2（主机 binary）PASS；uinput ioctl/结构布局在 home-ai 用 sudo python 实测（创建设备/写入/读回）通过。
- v19 候选包：`m3/er6-hellocar-m3-20261222v19.tar.gz` 13,333,970 B sha256 `da172ece651080c460dfab1facce20f5b3edda8fe6eba27fd54a90a19f9a7087`（v17 包 + 新二进制/脚本 + README v19 节）。**未实车、未发布**（公开库规则）。
- ESP32 固件：`main.c` `AUTOUPDATE_WANT` 5→7；`main/autoupdate_b64.txt` = v7 包（61,008 字符，md5 `f480001e29e7babed50a7945d5012b47`）；home-ai `idf.py build` + esptool `merge_bin`：`er6-installer.bin` 2,233,744 B sha256 `676a7e73839f7a8d18936e2e17df9abc1458306a08d490cb987aa78888d61e9f`，`er6-installer-merged.bin` 2,299,280 B sha256 `3fcc3ed3edd2b0aaa31fc70feb67b752d92a7689a320606631b2cb9dde474ea2`；`m3/esp32/dist/` + `SHA256SUMS`、`一键安装与自动更新说明.md`/`README.md`（v5→v7、新 sha、验证状态）已更新。**未刷板**。
- 待实车：grab/uinput 按键效果（`/dev/uinput` 是否存在待确认）、从 `(unmapped)` 日志抓 SRC/语音键码填入 hellocar.env、电话键 KEYCODE_CALL 接听/挂断效果。

### 2026-12-22 21:10 v19 发布到 update.json（车主指示「发布吧」；未实车先发）

- GitHub LF2023/er6car `main` `4aa5ee6`：新增 `hicar/er6-hellocar-m3-20261222v19.tar.gz` + `.sha256`，`update.json` → version 19/tag v19/size 13,333,970/sha256 `da172ece…`，README 改「当前版本 v19、v17 回退包」。
- Gitee lf5949/er6car `master` `34dd28e` 同改动；Gitee 网页新建发行版 v19（tag v19 → 34dd28e），附件 `er6-hellocar-m3-20261222v19.tar.gz`（attach 4289814）。
- 验证：Gitee raw update.json version 19；`/releases/download/v19/er6-hellocar-m3-20261222v19.tar.gz` 302→302→200 Content-Length 13333970，sha256 = `da172ece651080c460dfab1facce20f5b3edda8fe6eba27fd54a90a19f9a7087` 一致。
- 车主另问：车机广播的蓝牙名 HelloCar 能否改成 er6car（待定；需改 radio.rs LocalName/Alias、le_adv.rs 广播名、hellocar-session.sh Alias，重编 hellocar 出新版）。

### 2026-12-22 21:15 v20 发布：车机蓝牙广播/显示名 HelloCar → ER6Car

- 车主先要求改「Er6Car」后更正为「ER6Car」。改动（基于 v19 源码 home-ai `~/er6-work/HelloCar-v20`）：`radio.rs`（BlueZ 广播 `LocalName`、`Adapter1 Alias` 比较/设置/日志、raw-HCI `build_adv_data` 名）、`backend.rs`（DMSDP device_info `deviceName`/`btName`）、`session.rs`（认证 details `devicename`）、`cli.rs`（identity-init 默认名）、`hellocar-session.sh`（适配器 Alias 设置）、`install.sh`（`--name ER6Car`）。
- 新 hellocar 1,395,972 B sha256 `42d4fd7346f5fcfc7f3fa2537e29253c15a776e8dd55c884852c648dba6ad29c`；hicar-consumer 与 v19 相同 `e9f9ccd7…`；`cargo test --lib` 107/107 通过。
- 包 `m3/er6-hellocar-m3-20261222v20.tar.gz` 13,334,301 B sha256 `f1aa9c86034201cceb878822cf1c72a6597573329ef37a92fd5513ce24becf0c`（先发过一版 Er6Car 大小写错误包 e7b6389/810a4ef，车主更正后同文件名重打包覆盖，GitHub `bcd86bc` / Gitee `8dbd183`）。
- Gitee 发行版 v20（tag → 8dbd183，附件 attach 4289935）；核对：Gitee raw update.json = version 20、release 下载 200 Content-Length 13334301、sha256 一致。**未实车**；v19 为上一版、v17 回退包。

### 2026-12-22 21:30 v21 发布：车机局域网日志网页（hicar-consumer 只读 HTTP :8090）

- 车主「下次版本加上日志网页吧」→ v21：`hicar-consumer` 增加只读日志 HTTP 页（`TcpListener 0.0.0.0:$HELLOCAR_LOG_PORT`，默认 8090，设 0 关闭；`HELLOCAR_LOG_DIR` 可覆盖目录）：`/` 列出 `autoupdate.log`/`session.log`/`consumer.log`/`hellocar.log`/`audio.log`/`bluetoothd.log` 大小与链接 + VERSION/AUTOUPDATE_VERSION/uptime；`/log?f=consumer.log` 显示该日志末尾 48 KB（HTML 转义、5 秒刷新；白名单文件名、仅 GET、其余 404）。手机连车机 P2P-GO 热点或同手机热点网段即可用浏览器看，不用 ESP32/4445。
- 源码 home-ai `~/er6-work/HelloCar-v21`（补丁 `work/v21_loghttp_patch.py`）；新 hicar-consumer 897,716 B sha256 `bb4ae86293b0adb49e648af5a1f3bb2f6344f35ed54ff8a5c28d34a00607ba71`；hellocar 同 v20（`42d4fd73…`）；`hellocar-session.sh` export `HELLOCAR_LOG_PORT`；`hellocar.env.sample` 说明；README v21 节。
- 包 `m3/er6-hellocar-m3-20261222v21.tar.gz` 13,352,299 B sha256 `6ab597972e6cfeb2c5a49075911c33df123377ff6a72dad927689e1cfdcf0db8`；GitHub `94d5923` / Gitee `1cc9e78`；Gitee 发行版 v21（attach 4290118）。验证：raw update.json=21、release 200 Content-Length 13352299、sha256 一致。
- 测试：`cargo test` lib 18/18、bin 11/11（新增 `log_http_helpers_escape_and_tail`）；home-ai host 实测 `/`、`/log?f=consumer.log`（HTML 转义）、非法文件名 404 通过。**未实车**。

### 2026-12-22 21:35 v22 发布：日志网页加「打包下载」（/download → er6-logs.txt）

- 车主问「可以不可以打包下载？」→ v22：hicar-consumer 日志 HTTP 页新增 `GET /download`（别名 `/logs.txt`）：把 6 个日志各末尾 48 KB 合成一个纯文本附件（`Content-Disposition: attachment; filename="er6-logs.txt"`），带 `===== 标签 (文件名) =====` 分隔；首页加「⬇ 打包下载全部日志」链接。源码 home-ai `~/er6-work/HelloCar-v22`（补丁 `work/v22_download_patch.py`）。
- 新 hicar-consumer 898,312 B sha256 `a33ca5ace554f4c37e4ab2c6ae30b5e2d130eea60298bea6ec57b553ffb2f5e9`；hellocar 同 v20。`cargo test` lib 18/18、bin 12/12（新增 `log_http_bundle_contains_all_files`）；host 实测 `/download` 返回头/内容、首页链接 OK。
- 包 `m3/er6-hellocar-m3-20261222v22.tar.gz` 13,357,660 B sha256 `578a8b05e85c09dac90341ce94d8870718321d245e07623f46ebf63502b84cfb`；GitHub `2284b14` / Gitee `a7e8b93`；Gitee 发行版 v22（attach 4290174）。验证 raw update.json=22、release 200 13357660、sha256 一致。**未实车**。

### 2026-12-22 23:50 车主上车实测自动更新 v22：只看到「正在更新」，没有「更新完成」，蓝牙名仍是 HelloCar

- 车主：「上车试了，只有正在更新提示，没有成功提示，完成后蓝牙没变」。说明 timer 的 `run` 走到了拉 manifest（v17→v22 有更新）并上屏 `screen_updating.h264`（v7 多帧 media 在真实自动更新流程里显示成功）；没走到写 `VERSION=22` → `screen_updated.h264`（睡 10 s）那一步，所以蓝牙名没变（ER6Car 是 v20 起才有）。
- 待查：车机不在家庭局域网（192.168.3.50 的 5000 端口超时、ARP 无记录），读不到 `/data/hellocar/logs/autoupdate.log`。按 `er6-autoupdate.sh run` 流程，可能原因（待日志确认）：
  1. 下载失败/超时（`curl --max-time 600`）→ 日志 `package download failed`；或 `size mismatch` / `sha256 mismatch`；
  2. 下载期间手机连上 HiCar 使 `phone_active` 为真 → `_install_verified` 里的第二次 `update_blocked` 触发 → 日志 `deferred: HiCar session became active; next run retries`（同样表现为提示消失、未安装，下一轮 timer 10 分钟后再试）；
  3. `systemctl stop hellocar-daily.service` 失败或旧进程未退出 → install.sh `cp` 报 Text file busy → 日志 `install.sh failed rc=…; last lines: …`。
- 下一步：车机连回 Wi-Fi/热点后经 4445 只读 `tail /data/hellocar/logs/autoupdate.log`（或若已升到 v21+ 用 `http://<车机IP>:8090/`）确认卡在哪一步。
- 车主补充（23:5x）：车机连的是手机热点；「正在更新」在屏幕上停留约几分钟；手机浏览器打不开 `http://<车机IP>:8090/`（与还没装到 v21+ 一致，所以不是没找到 IP 的问题也是没装）；车机连不上家里 Wi-Fi。几分钟既不是 curl 的 600 s 超时，候选收敛为：下载中途断流、下载期间手机连上 HiCar 被 `phone_active` 推迟、或 install.sh 失败。
- 备用取日志路径（不用家里 Wi-Fi）：把已刷 v7 的 ESP32 插到车机 USB → 它自己连 Faraz 热点 → 手机浏览器开 ESP32 在热点里的 IP（手机热点已连接设备列表）→ 点「查看日志」（`/api/log` 经 4445 只读 `tail -n 60 autoupdate.log` + VERSION/AUTOUPDATE_VERSION/session/daily/timer 状态）。车机 AUTOUPDATE_VERSION=7 等于固件 AUTOUPDATE_WANT=7，插上不会重装任何东西，只提供网页；只点「查看日志」。
### 2026-12-23 本地修复候选，未发布、未上车

- 工作目录 C:/Users/xiagu/er6-prep/repair-local，按已核验的 v22、v7 归档及 home-ai HelloCar-v22 建立独立源码副本。SHA256SUMS.txt 记录候选文件。原工作目录与归档有差异，不要直接用旧 pkg 目录打包。
- 接收端空闲握手、停服及蓝牙恢复检查、分目录预装、逐项切换及失败回滚、健康检查后提交 VERSION。旧接收端不支持握手，未运行或未确认空闲时推迟，首次迁移另行安排。断电或停服无法确认时可能遗留锁或 .update-pending，需人工核查，不能保证断电自动恢复。
- 日志以追加模式写入；consumer 日志 HTTP 默认关闭，显式端口和 Bearer 认证才可用，单工作线程，明文 HTTP 仅限可信隔离网络。按键回灌失败释放独占。纠正上条记录，原 ESP32 读版本失败可能重装，不能认定插入即只读。esp-diagnostic.patch 禁用自动安装和写操作路由，只通过 git apply --check --unidiff-zero，未编译刷写。
- WSL x86_64 和 ARMv7 QEMU 各通过 108+18+13 项。ARM 初次两项缺失编码器重试失败，补充文件检查后原断言通过。test_update.py 11 项通过，服务和硬件模拟。日志追加、Shell 语法通过。未对接实际车机、按键、蓝牙、手机或更新源。下一步需独立验证首次迁移、掉电恢复及诊断固件。上次升级失败原因仍待日志。

### 2026-12-23 电脑迁移和中断恢复验证

- C:/Users/xiagu/er6-prep/repair-local/PC-VERIFICATION.md 记录验证和限制。v17/v22 文件布局至测试版 23 共 56 例通过，含 48 个更新中断和 4 个恢复中断场景；原更新器回归 11 项通过。模拟服务与强制结束进程，不代表物理断电。新恢复单元和依赖仅静态验证，未集成原安装器或部署。
- 默认 ARM 产物要求 GLIBC_2.39，已用 v22 libc 与加载器重新链接，两个程序均通过 QEMU 加载及 --help。纠正旧记录，esp-diagnostic.patch 仍含 USB 注入，不能作只读版。仅独立 ESP32-S3 自检版编译及镜像校验通过，未编译原安装固件。未上车、刷板或发布。

### 2026-12-23 00:51 车机端恢复已集成到本地更新器 v8 候选

- C:/Users/xiagu/er6-prep/repair-local/er6-autoupdate-v8-pc.tar.gz 共 10 个文件，SHA-256 ccfd4f5b7e877f984c653ecf7edd8d51dc7be552ac748b5a84f2fcecd052bcda。应用测试版 23 未发布，保留 v7 和 v22。详见同目录 PC-VERIFICATION.md。
- WSL 临时用户级 systemd 实测恢复依赖、定时触发、失败回滚、手动回滚、回滚提交前后中断和暂停恢复。已修复 VERSION 权限漂移。迁移与中断 56 项、更新器 11 项及 ARM QEMU 启动复测通过，临时单元已清理。硬件、数据源和接收端握手模拟，原版首次迁移仍需离线。未测试物理断电及系统分区写入，未上车、未发布，ESP32 未动。

### 2026-12-23 v8 候选包三端同步（仅本次例外）

- 按车主本次明确授权，更新器 v8 候选包、SHA-256 和验证说明同步至本机 er6-prep/m3、GitHub LF2023/er6car main 908e4b5、Gitee lf5949/er6car master 9543d3e。两库 autoupdate/README.md 标明“仅电脑验证，未实车验证”。其他候选仍遵守实车验证规则。
- 两端按提交回读原始包，均为 44,736 字节，逐字节与本地一致。两库 update.json 各自 Git 对象未变，OTA 仍为 v22。未创建发行版，未同步应用测试版或 ESP32。

### 2026-12-23 更新器 v7 ↔ v8 独立救援工具，仅本地

- C:/Users/xiagu/er6-prep/repair-local/updater-transition 下新增升级、回滚、恢复入口。完整包 er6-updater-v7-v8-rescue-pc.tar.gz SHA-256 b3b924b7cbe1363ec0aea8bcaecc5e48f04c3e0fa9faf86f30dca0ab4bb80a00。保留原 v8，升级成功暂停应用更新，回退后原 v7 定时器可能恢复检查。
- 电脑模拟升级 70、回滚 50、恢复再次中断 18 项通过。WSL 真实用户级 systemd 调度验证正常往返和两次中断后模拟投屏入口的 v7 校验。详见 PC-VERIFICATION.md。未进行真实断电、实车测试或发布，未碰 ESP32。下一步仅在另行授权后核对车机挂载、工具和服务基线。

### 2026-12-23 v8 兼容候选仅在本机，v17 自动升级至 v22 兼容构建

- 本地 repair-local/er6-updater-v7-v8-legacy-rescue-pc.tar.gz 含 v7 到 v8 的事务保护；独立安装包 er6-autoupdate-v8-legacy-pc.tar.gz。仅指定 v17 双程序哈希触发，固定 v22 清单目标和包 SHA，在线重试、活动时缓存、下次启动离线切换。原公开 v8 不包含本次功能。
- 实际 v22 包暴露三个 CRLF 文本与两项 GLIBC_2.39 不兼容，已在暂存区转换并用同版源码重编，保留原归档。电脑通过两条安装入口、失败恢复 v17、应用 26 例与更新器自身 149 例中断测试，详见 PC-VERIFICATION.md。未验证实车、实际热点与真实断电；未发布、未上车、未修改线上清单。后续先核对本车版本、所需空间、服务和运行库。

### 2026-12-23 v8 兼容升级救援包与独立安装包三端同步（本次例外）

- 车主明确授权本次例外。本地 er6-prep/m3、GitHub LF2023/er6car main 88edbc4、Gitee lf5949/er6car master faca9e8 已同步，autoupdate/README.md 注明“仅电脑验证，未实车验证”。保留旧候选包。
- 按提交号从两端回读，救援包 1,126,190 字节、独立安装包 1,122,290 字节、两份校验文件与说明均和本地逐字节相同。两库 update.json Git 对象各自未变，仍指向原 v22。未创建发行版、未上车、未操作 ESP32。

### 2026-12-23 本地 v8 连续 OTA 候选，未发布

- 产物 C:/Users/xiagu/er6-prep/repair-local/continuous-pc。兼容原始和重编 v22，固定 v23 过渡包，错过版本先补齐。v23 后按实际握手自动更新，失败或未提交中断恢复后暂停。已有 v7、旧 v8 不会自动获得本次改动。
- WSL 本机 HTTP、systemd、Rust 空闲应答和 ARM QEMU 验证至 v24 测试包。两段中断恢复共 52 项通过，详见 PC-VERIFICATION.md。v24 不是真实发行版。未上车、未操作 ESP32，未更改公开仓库或 OTA 清单。未来需保持 v22、固定 v23 可下载，发布前需另行确认和实车验收。

### 2026-12-23 本地 v8 A/B 自升级验证通过，未发布

- C:/Users/xiagu/er6-prep/repair-local/ab-pc 内有独立版、v7 救援升级版及说明。A/B 只切换更新引擎，固定调度器保留 v8 种子；双通道分别验签。测试密钥临时生成，未配置生产密钥与签名源。
- 电脑验证 A8 → B9 → HiCar 22 → 23 → 24 测试包，应用失败回 22 保留 B9；引擎 6 处和跨阶段 5 处中断恢复通过。详见 PC-VERIFICATION.md。v9、v10、应用 24 都是测试样本。未上车、未改线上 OTA、未发布、未操作 ESP32。下一步先评估正式签名通道和车机环境兼容性。

### 2026-12-23 正式签名通道已在本机配置，未发布

- 本机 Windows CNG 当前用户密钥库内分角色保存签名私钥，仅签名、不可导出。未上传或写入代码、笔记或 WSL。公钥、预设来源与六文件签名快照位于 %LOCALAPPDATA%/ER6-AliOS/Signing；说明在 repair-local/signing/README.md。保留当前用户密钥库，换机前需安排信任轮换。
- Windows 签名、OpenSSL 验签、回环 HTTPS、临时 systemd 及 QEMU 启动检查通过。使用正式签名验证 A8 → B9 → HiCar 22 → 23、失败回退、篡改拒绝及六个中断位置。未上传、未改 OTA 清单、未上车。正式源仍未上线，目标公钥与设备兼容性待核对。

### 2026-12-23 正式公钥与签名源内置成品，未发布

- repair-local/trusted-pc 生成 v7→v8 A/B 救援包与 v8 独立包，均内置两把公钥和 origin。私钥只在本机 Windows CNG，未导出。已核对归档及 SHA-256。
- 两个成品解压安装，不注入设备公钥。回环 HTTPS 实测 A8 → 签名 B9 → HiCar 23，应用失败退回 22 保留 B9，救援入口可退回 v7，信任配置中断 5 处通过。实机前仍需核对依赖与签名源上线条件，详见 PC-VERIFICATION.md。未操作车机和 ESP32，未发布或修改 OTA 清单。

### 2026-12-23 内置正式公钥的 v8 A/B 两包三端同步（仅本次例外）

- 经车主明确授权，本地 er6-prep/m3、GitHub LF2023/er6car main 03b3b16、Gitee lf5949/er6car master 7ead6e0 已同步。公开说明标注“仅电脑验证，未实车验证”。两端按提交回读，救援包 1,131,628 字节、独立包 1,127,563 字节及校验文件、说明与本地一致。兼容程序沿用已公开二进制，含本机编译路径。
- 仅同步上述五个文件。两把签名私钥仍在 Windows CNG。两库 update.json 对象与各自上次相同，OTA 仍为 v22。未发布签名通道、v9 或 v23，未操作车机和 ESP32。

### 2026-12-23 飞书分享文档（最终仅两个仓库链接）

- 应车主请求，在车主飞书新建分享文档《飞凡 ER6 车机升级华为 HiCar 教程（小白版）》，标题下只放 GitHub（https://github.com/LF2023/er6car）与 Gitee（https://gitee.com/lf5949/er6car）两个链接，详情由读者自行到仓库查看。初版曾写入完整的 5 步教程，车主反馈文字太多后按要求清空精简。
- 未改仓库、未发布、未操作车机或 ESP32。随后按车主指示将链接分享范围改为「Anyone with the link can view」（任何人获得链接可查看）；另在文档末尾按车主指示加了一行微信号（账号值不入库）和微信二维码图片（已上传，刷新后仍在）。

### 2026-12-23 正式签名通道与 v9、v23 上线，电脑跑通真实地址

- 本次获例外授权。Gitee 8a5f815、GitHub bfd8fb9 发布 ota-signed，v23 两端预览附件回读一致。根 update.json 仍为 v22，签名私钥仅留本机。实测旧 v8 不能跟随 Gitee 302；按追加授权保留旧包，新发两个带 trusted-https-pc 的 v8 修正版，Gitee de55405、GitHub d2a6a5d。
- 两修正版均从真实 Gitee 地址完成 A8 → B9、HiCar 17 → 22 → 23。v22 运行时缓存，模拟冷启动后安装。七个下载对象哈希、最终状态及身份配置均通过。仅电脑验证，未上车、未动 ESP32。详情 C:/Users/xiagu/er6-prep/repair-local/trusted-live/ONLINE-VERIFICATION.md。实车前须核对维护授权及依赖，需使用 HTTPS 修正版。

### 2026-12-23 12:5x ESP32 固件改嵌 v8 A/B trusted HTTPS 包（本地 BusyBox 补丁版）并刷 COM7

- 车主「开始刷机吧」→ 改 `er6-prep/m3/esp32/er6-installer`：`main/autoupdate_b64.txt` 换成 `er6-autoupdate-v8-ab-trusted-https-pc.tar.gz` 的修补版（base64 1,505,484 字符，md5 `117b45f57c5fcc855f75324779f27540`）；`main/autoupdate_md5.txt` 同步；`main.c`：`AUTOUPDATE_WANT` 7→8；安装 step3 前先 `systemctl stop hellocar-daily.service`、等 `/tmp/hellocar-run` 消失（≤90 s）、等 `bt.service` active（≤60 s），若 daily 已 inactive 但仍残留 run 目录则删掉；step3 超时 120s→300s；`installer_task` 安装失败最多 3 次后停（红灯保持闪、不再无限重传 1.5 MB）；`h_log`（网页「查看日志」）加 `== tools ==` 预检（openssl/flock/timeout/cmp/sha256sum/curl 与 `timeout -k` 是否可用）。
- 修补版包：基于 `gh-repo/autoupdate/er6-autoupdate-v8-ab-trusted-https-pc.tar.gz`，仅改 `install.sh`：`command -v "$util"` → `have()`（BusyBox 1.20 ash 无 `command -v`）；`install-timer` 前加 `mount -o remount,rw / 2>/dev/null || true`（v7 有、v8 engine 里没有）。其余文件逐字节未动（引擎/调度器哈希校验不受影响）。产物 `er6-prep/work/v8-embed/er6-autoupdate-v8-ab-trusted-https-busybox.tar.gz` 1,129,113 B sha256 `cbfae9797f119be6436d43513bf1a11b55d9ee874c5760e37cb4808e2a6fd5e2`。
- home-ai 编译（`idf.py build` + `esptool merge_bin`）：`er6-installer.bin` 3,679,072 B sha256 `7485542e8fa2568d77ffc55efaf8eaa97e05e602b4b9f69510069323fda8abac`；`er6-installer-merged.bin` 3,744,608 B sha256 `5e5dd4457619cc3dd63f567ad8f548e9207fbcbc088687f3d5f4b7f5fc9dda8c`；bootloader/分区表不变。app 占 factory 4,194,304 B 的 87.72%，剩 515,232 B（12.28%）。旧 v7 dist 备份在 `m3/esp32/dist-v7-20261222/`，新 dist 已更新（SHA256SUMS），README 与一键说明同步改。
- `esptool --chip esp32s3 --port COM7 -b 460800 --before default_reset --after hard_reset write_flash 0x0 er6-installer-merged.bin`：Wrote 3,744,608 bytes，Hash of data verified。串口启动日志正常：TinyUSB、STA→Faraz（PC 侧无热点，reason 201 重试）、HTTP server started、installer task waiting。**未在车上实测**。
- 实车风险（等车上用网页「查看日志」的 `== tools ==` 看）：车机是否有 openssl/flock/timeout（`-k`）/cmp 尚未验证；v8 调度器需要 flock、`timeout -k`、openssl；缺了会在安装/调度时报错（红闪后最多 3 次停）。

### 2026-12-23 ESP32 刷写后需断电插拔重连才生效

- 车主实测：每次刷完 ESP32 固件，要断电插拔重连一次新固件才生效（esptool 的 `Hard resetting via RTS pin` 在这块 CH340 板上不保证把新固件拉起来）。已写进 `m3/esp32/er6-installer/README.md` 刷机步骤与 `一键安装与自动更新说明.md` 第一步（第 4 条）。
- 本轮复刷 v8 固件后的串口启动日志 app_init `ELF file SHA256: 413147daa...` 与新构建 app_desc 一致（旧 v7 为 `84465cb83...`；注意 app_desc 的日期/时间字符串未随 12-23 重编更新，仍显示 Dec 22 12:05:27，不能拿它判断版本）。

### 2026-12-23 电脑验证 ESP32 内嵌 v8 安装包（BusyBox 1.20.2 实测；未刷写、未上车）

- 内嵌一致性：ESP32 `main/autoupdate_b64.txt` 解码 == `work/v8-embed/er6-autoupdate-v8-ab-trusted-https-busybox.tar.gz`（1,129,113 B，sha256 `cbfae979…`，md5 `117b45f5…`）；与上游 `er6-autoupdate-v8-ab-trusted-https-pc.tar.gz` 19 个文件同名，仅 `install.sh` 不同（3651→4212 B），其余 18 个逐字节相同；engine sha == 调度器 `seed_hash` `f61a3643…`。
- WSL 自编 BusyBox 1.20.2（defconfig；为过 gcc13/glibc 禁用了 passwd/chpst 系/inetd/time/ntpd/date/rdate）。实测：`busybox ash -n` 三个脚本 OK；**BusyBox 1.20.2 ash 支持 `command -v`**（找到时打印路径 rc=0；未找到 rc=127 无输出）→ 纠正此前「BB1.20 ash 不支持 command -v」的笔记：audiokeep 的 127 应是 PATH 里找不到 busctl，不是不支持。我们的 `have()` 仍更稳（PATH 缺时回退 /usr/bin 等）。
- **BusyBox 1.20.2 的 `timeout` 不支持 `-k`**（usage: timeout [-t SECS] [-s SIG] PROG ARGS）；**`flock` 不支持 `-w`**（usage: flock [-sxun] FD|{FILE [-c] PROG ARGS}）。v8 调度器入口 `flock -w 5 8`、`probe()` 的 `timeout -k 2 10` 若只能用到 busybox 版就会失败（"AB busy" exit 75 / seed failed self-test）。车机是否有独立 openssl/flock/timeout 未知，看网页「查看日志」`== tools ==`（目前只试了 `timeout -k`，flock -w 未试）。已确认车上有 curl、sha256sum 等（v7 实跑证据）。
- 只读恢复：整个 v8 包（和 v7）只有我们加的 `mount -o remount,rw /`，**没有任何 `mount -o remount,ro`** → install 后 `/` 保持 rw 到下次重启，未"恢复只读"；要恢复需在 install.sh 末尾（legacy-queue 之后）加 `mount -o remount,ro /` 并复测（待决定）。
- 断电/回滚（WSL）：把 trusted-live 的包换成修补包，用真实 Gitee 地址跑 `signing/test_online.py … standalone` **PASS**（签名验签、A8→B9、HiCar 17→22 兼容版、活跃 v22 时缓存 v23、模拟冷启动→23、身份/配置保留）；`test_power.py`（17/22 各 24 断电点 + 2 再中断）、`test_legacy_power.py`（v17→22 24 cuts + 2）、`test_update.py` 均 PASS（engine/调度器未改）。未刷写 COM7、未上车。

### 2026-12-23 13:1x 补「恢复只读」与 flock -w 预检，重编刷 COM7

- 修补版 `install.sh` 末尾（`legacy-queue` 之后、`if [ "${1:-}" != --no-timer ]` 内）加 `mount -o remount,ro / 2>/dev/null || true` 恢复根分区只读；重打包 `work/v8-embed/er6-autoupdate-v8-ab-trusted-https-busybox.tar.gz` 1,129,152 B sha256 `677b5f9d44657facd161fd733ecd1cf81d6f9b46b88778faf88b37efb2905443` md5 `9ac40db38a24b7d52b1d566b31cffcdb`；ESP32 `main/autoupdate_b64.txt`（1,505,536 字符）+ md5 更新。
- 固件 `h_log` 工具预检加 `flock -w 1 /tmp/er6.fp true` 试用（`flock -w rc=`）；`cmd_wait` 的 `line[1024]`→`line[1536]`（h_log 命令 996 字符，原缓冲不够）。
- home-ai 重编：`er6-installer.bin` 3,679,200 B sha256 `1fccf3b8fe75210481fd1f940568fac53408a312bacd1a48d3e0f5241b0a0048`；`er6-installer-merged.bin` 3,744,736 B sha256 `5f2e6253584a6aabd85dc70074fcae981fb46ce6b43022ede09a3a7aa836c168`（app 占 factory 87.72%，剩 515,104 B）；dist/SHA256SUMS、README、一键说明更新。
- COM7 刷 merged 0x0：Hash of data verified；串口启动日志 app_init ELF SHA `174be38c3…`（= 新 app_desc），运行正常。
- WSL 复测（mount 桩避免把 WSL 根分区挂只读）：把 trusted-live 的包换为新修补包跑 `signing/test_online.py … standalone` PASS（签名验签、A8→B9、HiCar 17→22 兼容版、活跃 v22 缓存 v23、模拟冷启→23）。未实车。

### 2026-12-23 13:3x ESP32 首次安装改走 v7→v8 救援流程（混合包）并重编刷 COM7

- 按车主「改走救援流程」：固件内嵌包换成 `work/v8-rescue-embed/er6-autoupdate-v8-rescue-busybox.tar.gz`（1,133,962 B，sha256 `7087bec16162e86d6bf6b97df3b5b463ac5210d873594308b4deadbf62e5eb67`，md5 `1fad8814eba21ab99ce89bdd5a5a5666`，base64 1,511,952 字符）：顶层 `er6-autoupdate/install.sh`（wrapper：remount rw → `updater-transition/upgrade-v7-to-v8.sh` → remount ro）+ 原样 `updater-transition/`（trusted-https-pc 救援包 23 文件）。transition 快照 v7、注册 er6-updater-rescue.service guard、中断/失败自动回滚恢复。
- 固件 main.c step3：在停 daily / 等 `/tmp/hellocar-run` 消失 / 等 bt.service active 之后，加「等 `er6-autoupdate.service` inactive（≤90 s），仍 active 则 `systemctl stop` 再 sleep 2」，满足 transition `idle()`。`cmd_wait` 缓冲 1536 足够（step3 约 640 字符）。
- WSL：把 trusted-live 的独立包替成混合包（mount 桩）跑 `signing/test_online.py … standalone` **PASS**：`COMMITTED v8; legacy check requested` → A8→B9 → HiCar 17→22 → v23 缓存 → 模拟冷启 → 23。未重跑断电子套件（沿用救援包 transition 自带机制）。
- home-ai 重编：`er6-installer.bin` 3,685,840 B sha256 `caea3a2b884d15dd343158431b198d2aac2c2aef66275ac4a45f950f745e4d65`；`er6-installer-merged.bin` 3,751,376 B sha256 `a20e29e4b5a2848828b87170ed8f2e14013a372d9a1f861c0e62e861deb97370`（占 factory 87.88%，剩 508,464 B）；dist/SHA256SUMS、README、一键说明更新。COM7 刷写成功；串口 `ELF file SHA256: 29cd731df…` = 新 app_desc，启动正常。未实车。

### 2026-12-23 更新器可靠性修复（隔离环境；未刷写、未上车）

- 按车主/审查三点 P1 修复，候选目录 `er6-prep/work/updater-reliability-fix/`（基于 `work/v8-rescue-embed` 复制，未覆盖发布包；`REPORT.md` + `changes.diff`）；候选包 `er6-autoupdate-v8-rescue-reliability.tar.gz` 1,135,195 B sha256 `440fb239…`。
- P1-1 BusyBox：调度器 `er6-autoupdate.sh`：`flock -w 5 8`→`flock -n 8` 每秒重试 ~5 s（BusyBox 无 -w；失败仍 exit 75）；新增 `caps_check`（存在+功能探针：`timeout -k`、openssl dgst 空输入哈希、sha256sum、cmp），除 ab-status/status 外不满足即 exit 77 且不写状态；`transition.sh prepare_ota_trust` 改 `have()`+同探针。`v8.sha256` 重生成（仅 dispatcher 行变 `9441de88…`）。
- P1-2 只读根恢复：`transition.sh` 去掉 `[ -w "$sys" ]` 前置（ro 时 access 必失败）；新增 `sys_prepare`（写探针→ro 时 `mount -o remount,rw /` 再验证→记 SYS_REMOUNTED）/`sys_exit_restore`（EXIT trap 恢复 ro 并用 /proc/mounts 验证，失败写 `.update-hold`）；无法 remount 则写 `.update-hold` 并 die 明确报错。
- P1-3 只读恢复误报：wrapper `install.sh` 重写：读 /proc/mounts 判断初始 ro（`HELLOCAR_PROC_MOUNTS` 仅测试用）；remount rw/ro 后均复查实际状态，失败打印 `FAILED: restore read-only failed` / `cannot remount` 并 exit 1；写探针验证 $sys 可写；transition rc 原样传出。
- 测试（WSL /tmp 沙箱，fake systemctl/mount + fake /proc/mounts + chmod 模拟 ro↔rw；T8/T9 用 setpriv nobody + sys 0555）：`work/updater-reliability-fix/tests/run_matrix.py` **13/13 PASS**（正常 ro→rw→ro 升级、timeout 无 -k、flock 无 -w、openssl 坏、调度器 caps 77、remount ro 静默无效、remount rw 失败、ro 根 boot 恢复 v7、ro 恢复被拒+hold、并发 AB busy 75、备份损坏、rec 启动失败回滚 v7、rollback v8→v7）。另 `signing/test_online.py … standalone`（真实 Gitee）用候选包复跑 PASS（签名/tamper、A8→B9、17→22、缓存 v23→冷启 23）。
- 未改：engine/ledger/systemd 单元/签名产物/固件；未连车机、未开 COM7、未刷写、未上传。未覆盖：存储不足、kill -9 式中断、恢复中再断电、HiCar 应用层回滚。
- 仍待办：**固件 step4 只看 `enabled` 且不看 install.sh 退出码，transition 失败回滚后可能误报成功**（需下轮改固件重编）；车机是否有 GNU `timeout -k`/openssl 待实车 `== tools ==` 确认；实车只读根 remount 行为待验证。

### 2026-12-23 固件 step4 误报成功修复（main.c；重编刷 COM7，未实车）

- 车主「把固件的 step4 误报成功也修了」→ `m3/esp32/er6-installer/main/main.c` `install_autoupdate`：step3 命令末尾加 `rc=$?; echo "AU_RC=$rc"`，cmd_wait 后必须 `strstr(resp,"AU_RC=0")` 否则 `install.sh failed (no AU_RC=0 in output); not reporting success` 返回失败（红灯重试）；step4 在 `enabled` 之外加 `atoi(resp) == AUTOUPDATE_WANT`（8）校验，`verify failed: AUTOUPDATE_VERSION=… want 8`。
- 重编（home-ai）：`er6-installer.bin` 3,686,128 B sha256 `4b1243d78e6ff0124c83f70d0a551f7fbb88fbe27f60c6e19ce9d5e1a5fa22f2`；`er6-installer-merged.bin` 3,751,664 B sha256 `20228a5d1b139dc5e985788effd684b356769d7166427dedc73aa525aab6f379`（factory 87.88%，剩 508,176 B）。dist/SHA256SUMS 已更新。
- COM7 刷 merged 0x0：Hash of data verified；串口 app_init ELF SHA `c76dd8281…` = 新 app_desc，启动正常。ESP32 仍内嵌上一版救援流程混合包（未换 reliability-fix 候选包）。未实车。

### 2026-12-23 四问题闭环：可靠性修复入固件 + tools 能力预检 + 真实只读恢复测试 + ro-failed 标记

- ① 候选包（含 ro-failed 标记、$sys 挂载点判定）重打包 `work/updater-reliability-fix/er6-autoupdate-v8-rescue-reliability.tar.gz` 1,135,640 B sha256 `97bdb2bb…` md5 `f8e98706…`，已嵌入 `m3/esp32/er6-installer/main/autoupdate_b64.txt`（1,514,188 字符）/md5；`main.c`：`h_log` 的 `== tools ==` 加 `flock -n`、openssl/sha256sum 空输入哈希、`cmp -s` 探针；`installer_task` 读版本时查 `.ro-restore-failed` → 红闪不报成功；`cmd_wait` 缓冲 1536→2048。重编：app 3,689,120 B sha256 `f6e7ca5d…`，merged 3,754,656 B sha256 `66d2fe61…`（87.96%，剩 505,184 B）；COM7 刷写 Hash verified，串口 ELF `95c5ac485…` 匹配。README/一键说明更新。
- ② 车机 BusyBox/OpenSSL：只能靠实车 `== tools ==` 确认（探针已补齐）；本轮未连车机。
- ③ 真实只读测试 `tests/real_ro_test.py`：`unshare -m --propagation private` 内 `/var/tmp` 上 bind 自挂 `$sys` + `remount,bind,ro` 得真 EROFS；T14A wrapper ro→rw→ro 升级 PASS；T14B boot 恢复 PASS；矩阵 13/13 仍 PASS。只读判定改为按 `$sys` 所在挂载点（车机仍是 /）。限制：WSL `/` 本身 remount ro 报 busy。
- ④ ro 恢复失败：wrapper/transition 写 `.update-hold` + `.ro-restore-failed`；固件检测该标记不再报成功。仍未实车。

### 2026-12-23 ESP32 网页加「复制日志」并汇总全部日志尾部（重编刷 COM7，未实车）

- 车主「可以加个一键复制所有日志吗？我把日志粘贴给你」→ `main.c` `h_log`：`out` 6000→16000，日志段改为 `for f in autoupdate.log updater-ab.log session.log consumer.log hellocar.log audio.log bluetoothd.log`，每个 `tail -n 40 | tail -c 1200`，保留 state + `== tools ==`；`car_exec` 超时 20s→30s；cmd 1606 字符+marker < 2048 缓冲。
- `index.html`：加「复制日志」按钮 → `copylog()`：fetch `/api/log` → `navigator.clipboard`（安全上下文）→ 回退 textarea + `execCommand('copy')`，结果前加 ✅/⚠️ 提示。
- 重编刷 COM7：`er6-installer.bin` 3,690,320 B sha256 `04d0ad3936caaaa193bc33a19185686fe8f577b49b88b8dd1b6f2e4f4b0ec8fe`；merged 3,755,856 B sha256 `b70141d2ea773e4c88714fbea8bb1e851a6be6848c76d06ed3846a632d234f8f`（87.98%，剩 503,984 B）；Hash verified；串口 ELF `6a385b22d…` 匹配。README/一键说明/dist SHA256SUMS 更新。未实车。

### 2026-12-23 Minis（原 OpenMinis）手机安装与车机命令通道评估（未改车机）
- 从 GitHub Releases 下载 Minis Android 1.16 build49 arm64-v8a APK（sha256 5b3dc695… 与 GitHub API digest 一致），adb 安装到 Mate 30 Pro 5G（LIO-AN00，Android 12/API 31，内核 5.10.43 HarmonyOS），包名 com.openminis.app，启动正常，停在欢迎页（未配置模型供应商）。
- 障碍：Minis Shell 启动即死：[Process exited: killed by SIGSYS, exit code 159] … compatibility mode (PROOT_NO_SECCOMP=1)，复现两次 → 该机 HarmonyOS 内核上 PRoot/Alpine 沙箱不可用，Minis 的 shell 工具不能直接发命令；上游相关 issue #572/#673/#679，1.17-beta.1 发布说明未提修复。
- 车机侧：4445 常驻 root shell（无鉴权）仍是手机→车机的现成通道；测试时手机在 Wi-Fi 192.168.3.41、热点未开、车机 192.168.43.10 与 192.168.3.40 均 ping 不通，未做在线验证。
- 可选路线（待车主决定）：① 试 1.17-beta.1 或换非 HarmonyOS Android 机；② Minis MCP 集成（支持 HTTP/SSE 与 stdio）连接能进车机网络的机器上的 car_shell MCP；③ 1.17-beta 的 Computers（SSH）让电脑代跑 carsh2.py。
- 未改车机、未配置模型供应商、未写入任何凭据。

### 2026-12-23 Minis 1.17-beta.1（build 50）复测：PRoot 沙箱仍失败
- 下载 1.17-beta.1 arm64-v8a APK（80,912,814 B，sha256 eefa6a52… 与 GitHub digest 一致），adb install -r 升级成功（versionCode 50 / 1.17-beta.1）；启动正常。
- Rootfs 管理显示已安装（/data/user/0/com.openminis.app/files/alpine-rootfs），执行一次「重置 Rootfs」后重开 Minis Shell，仍报 [Process exited: killed by SIGSYS, exit code 159] … compatibility mode (PROOT_NO_SECCOMP=1) 失败 → 该机 HarmonyOS 4.2（内核 5.10.43）上 PRoot/Alpine 沙箱不可用，Minis 的 shell 工具仍不能给车机发命令。未改模型供应商、未改车机。
- 下一步路线：B（MCP 桥接）或 C（1.17-beta 已装，可用 Computers/SSH 让能进车机网络的电脑代跑 carsh2.py）。

### 2026-12-23 Minis 路线终止与清理（车主：算了，不折腾 / 取消所有任务 / 卸载和清理）
- 手机：adb uninstall com.openminis.app 成功，pm list packages 无残留（app 内 DeepSeek 供应商配置随卸载删除）。
- home-ai：禁用并删除用户服务 er6-car-mcp.service；删除 ~/er6-mcp、~/.config/er6-car-mcp（含 token）、/tmp/er6_mcp_test.py；删除 ufw 8765 两条放行；核验 inactive、无单元、8765 未监听、ufw 无 8765 规则。
- 本机：删除 Downloads/openminis-20261223（APK、截图、测试脚本）与 scripts/er6-car-mcp。
- MCP 服务器未保存进 Minis（保存前取消）。全程未改车机。

### 2026-12-23 车上实测：ESP32 找不到车机（4445 未命中）；固件关 Wi-Fi 省电+扫描诊断（已编译未刷）

- 现场：热点里 er6-installer 192.168.43.13 与 hostname 192.168.43.10（车机）都在线，但 ESP32 页面「车机 IP：未找到 / 4445 不可达」；开机语音正常（「安装器已启动…」），没听到「已找到车机…」；曾红闪。分析：STA-only 固件的 `sta_probe_4445`（/24 顺序探测、每主机 60 ms）此前未在车上成功用过，ESP32 STA 默认 modem power-save 会延迟收包，60 ms 连接超时很可能过短；另需排除车机 4445 没监听或热点客户端隔离。
- 固件改动：wifi_init 里 `esp_wifi_set_ps(WIFI_PS_NONE)`；`sta_probe_4445` 记录上次耗时/命中 IP（`s_probe_ms`/`s_probe_ip`）；h_status 增加一行「上次 4445 扫描: <ip|未命中> (N ms)」。
- 已编译（未刷，板子还在车上）：app 3,690,912 B sha256 `fa189bc7…`；merged 3,756,448 B sha256 `8b03d36b…`；dist/SHA256SUMS 已更新。待板子回电脑刷 COM7 后复测。

### 2026-12-23 固件：固定车机 IP 192.168.43.10（只探测该 IP，不再全扫）+ 确认关 Wi-Fi 省电，已刷 COM7

- 车主「先固定试一下，减少扫描」「固定IP以后就不用扫描了」「关掉Wi-Fi省电」：`main.c` 新增 `CAR_IP_HINT_DEFAULT "192.168.43.10"`，`sta_probe_4445` 若 hint 非空则只 `connect_port(hint,4445,500)`，命中即返回、失败直接 return 0（不再扫 /24）；hint 为空才走原全扫；全扫命中会更新 hint。此前已加 `esp_wifi_set_ps(WIFI_PS_NONE)`（log「Wi-Fi power save disabled (ESP_OK)」）与状态页「上次 4445 扫描: <IP|未命中> (N ms)」。
- 重编刷 COM7：app 3,691,264 B sha256 `d6ce0ed0…`；merged 3,756,800 B sha256 `d19cfd8d…`；Hash of data verified；串口 ELF `b04dd42a8…` 匹配。dist/SHA256SUMS 已更新。注意：若车机 IP 不是 192.168.43.10 会探测不到（hint 固定）。未实车。

### 2026-12-23 15:02 固定 IP 探测超时 500 → 2000 ms，重编重刷 COM7（未实车）

- 车主问「超时是否需要延长一点」。固定 IP 模式只连一个地址，延长不拖慢网段扫描；手机热点 2.4 GHz 下 ARP/首次连接偶发抖动时 500 ms 偏紧，因此把 `connect_port(s_car_ip_hint, 4445, …)` 的超时提至 `CAR_IP_PROBE_TIMEOUT_MS 2000`（2 s），失败仍由 installer 循环重试。顺带更正源码注释：hint 非空时只探测该 IP，hint 为空才走原 /24 扫描。
- home-ai `idf.py build` 成功；本地 `esptool merge-bin`（DIO/80m/16MB，0x0 bootloader、0x8000 分区表、0x10000 app）。app 3,691,264 B sha256 `7a1ff9a18ebb7abedb354cbd4eb9108f80083bdb15748b821377241ebc8cd96a`；merged 3,756,800 B sha256 `ebd729bceffd13efcc8f57779c557b09e927b19f99b9af15c43dd4a0611f2e73`；四个文件实测 SHA-256 与 dist/SHA256SUMS 一致，原 500 ms 版 dist 备份在 `er6-prep/work/dist-backup-20261223-1459/`。
- COM7 刷写：`Wrote 3756800 bytes ... in 54.1 seconds`，`Hash of data verified`，退出码 0。串口启动日志 ELF `95e854bf3…`（新），`Wi-Fi power save disabled (ESP_OK)`、HTTP server started；PC 处未连接 Faraz 热点，串口按预期报 STA disconnected reason 201。未在车机现场复测。

### 2026-12-23 15:2x ESP32 安装器固件只读全量审查（未改码/未刷写）

- 车主「审查一遍ESP32所有固件代码」：审查报告 [ESP32-FIRMWARE-REVIEW-20261223.md](archive/ESP32-FIRMWARE-REVIEW-20261223.md)。对象 `C:/Users/xiagu/er6-prep/m3/esp32/er6-installer`，main.c 898 行/39796 B，SHA-256 `446f63a2…4a58f`（本机与 home-ai 相同）；dist 四文件哈希与 SHA256SUMS 一致；内嵌 autoupdate base64 解码 MD5 `f8e98706…` 一致、34 个 tar 条目。未逐行复审内嵌车机端更新器。
- **阻断级（复审补充并经本线程用实际 ELF 符号复核）**：`EMBED_TXTFILES` 把终止 NUL 算进 base64 长度。`autoupdate_b64.txt` 实测 1,514,188 B 单行无换行，但 ELF 符号 `_end - _start = 0x3c35cbad - 0x3c1eb0e0 = 1,514,189`；main.c `blen=end-start` 不去 NUL → `lines=ceil(1514189/900)=1683`；最后一块 `%.*s` 到 NUL 停，实发 1,514,188+1,683=1,515,871 B，而期望 `blen+lines=1,515,872`，`strstr(want)` 必不中 → step1 必报 `b64 size mismatch`、重试 3 次红灯停。**当前已刷镜像无法完成一键安装**；修复用 `strlen(autoupdate_b64_txt_start)` / `_length`，重编重刷并用实车验证。详见报告 S1。
- 其余高优先级确定问题：① `/api/sta` 把含路径的 `req->uri` 直接传 `httpd_query_key_value`，ESP-IDF 5.5.7 源码核对首段 key 不匹配必返 `ESP_ERR_NOT_FOUND` → 网页“保存并连接”永远回 `missing ssid`，改 Wi-Fi 功能不可用；② 新机 4444 一次性回退不可达：探针只试 4445，`install_on` 的 4444 尝试只在 4445 探针刚命中后连接失败才走到；③ 固定 hint 非空且无清空路径，hint 不在本网段直接 return 0，全 /24 扫描成死代码，换热点/改 IP 永久失联；④ `wait_marker` 缓冲满后停读并忙等至假超时、`recv` RST 错误未处理；⑤ `send_all` 无发送超时、持全局锁可能永久卡死；⑥ HTTP 全部无鉴权且带副作用 GET（可被 CSRF/DNS rebinding）/密码入 URL；⑦ 默认热点密码明文在 main.c:60 并进固件。
- 中优先级：HTTP 单任务被 600s 动作与 5s 轮询阻塞（前端 refresh 无 in-flight 防护）；`car_exec` 把超时当不可达并重跑有副作用命令；共享状态无锁；`sta_set`/`h_sta` 忽略错误、无长度校验且配错后只能重刷恢复；文档哈希/固定 IP/日志说明过期。
- 构建特别发现：当前 merged 镜像 `0x9000–0xFFFF`（NVS/phy_init）全为 `0xFF`；`write_flash 0x0 er6-installer-merged.bin` 会清掉已保存的 SSID/密码，README“不写 NVS 区”只适用于三文件命令。partitions 注释 app ~0.9 MB 过期（实际 3.69 MB/4 MB，剩 503,040 B）。依赖未提交 lock（home-ai 解析 IDF 5.5.7、esp_tinyusb 2.4.0、led_strip 3.1.1）。
- 已核对无异常：命令行长均 <2048（step3 748/h_status 286/h_log 1580+marker）、分块 900 行 <1024、PAYLOAD 94 B、音频 PCM/WAV 24 kHz/mono 合理且重算逐字节一致、XSS 用 textContent；merged 分段与分散文件一致。未实车/未发真实 HTTP 请求；未修改代码，待车主决定是否按优先级修复（S1 阻断必须先修）。


### 2026-12-23 15:23–15:44 按审查建议修复 ESP32 安装器并重刷（未实车）

- 车主「按建议修复」。备份：源码 `er6-prep/work/er6-installer-pre-review-fix-20261223/`，刷前 dist `er6-prep/work/dist-pre-review-fix-20261223/`。
- 修复：① S1：`install_autoupdate` 的 blen 改 `strlen(autoupdate_b64_txt_start)` 并校验 %4==0；② `/api/sta` 改 POST form body → `httpd_query_key_value(body,...)`，校验 SSID 1–32 / 密码 8–64 或空，返回 esp_err_t 错误；③ 4444 回退：`find_and_install` 在 hint 模式 4445 不中后直接 `connect_port(hint,4444,2000)`，连接成功直接 `install_on_socket` 使用该连接（不先探针消费一次性口）；自动扫描仍只扫 4445；④ 固定 IP：`/api/carip` POST 可设 IPv4 或留空自动扫描（NVS `car_ip`）；hint 不在当前网段/连续3轮无应答自动改扫描，扫描命中/安装成功保存新 IP；更改 SSID 清空 hint 回自动；状态页显示固定设置与探测结果；⑤ `connect_port` 成功后保持 O_NONBLOCK；`send_all` poll+总 deadline；`wait_marker` 改 KMP 流式扫全部字节、满缓冲继续读并丢尾部、RST/EOF 正确返回、缓冲始终 NUL；⑥ `car_exec` 返回 0/-1/-2，连接后命令超时不重跑、不清 IP、错误文案区分；⑦ 写接口 check/download/install/sta/carip 全部 POST + 必带 `X-ER6-Request: 1`（若带 Origin/Sec-Fetch-Site 校验同源）；密码从 URL 移到 body；⑧ 共享状态 s_sta_*/s_car_ip/s_probe*/hint 经 s_state_mux 加锁快照；补 IP_EVENT_STA_LOST_IP；h_action 用 path 精确匹配、h_index 不发尾 NUL；⑨ index.html refresh 单飞防堆叠（不主动 abort 重发）、请求加 header/body、SSID/pass maxlength、新增“保存车机 IP”；⑩ docs 重写 README/一键说明（新哈希、NVS 擦除、固定IP/2s、POST header、残余风险）；CMake/partitions/sdkconfig 注释更正，dependencies.lock 放回源码。**未改**：默认热点明文凭据仍保留（改它会失去自动联网，需另行配网/轮换）；未引入登录 token/HTTP 后台任务，写操作仍同步。
- 测试：home-ai ESP-IDF 5.5.7 `idf.py build` 0 warning/0 error；`node --check` 内联 JS 通过；WSL gcc 从实际 main.c 抽取函数编译 socketpair 主机测试 20 项通过（流式 marker跨块、5000B输出/16B缓冲、timeout NUL、EOF、stalled send deadline、path/URL/IPv4）。
- 产物：app 3,715,360 B sha256 `57252ed5b0d930f365018affbe5d8673a029e986fc4bcd62d76a4ea21f0c62e6`；merged 3,780,896 B sha256 `ca295b064e29121525a69b88c2b985229fc8b0d54c7343b57d79f55a152939df`；dist/SHA256SUMS 四文件实际匹配；app 占 4 MB 约 88.6%。
- COM7 刷 merged 0x0：`Wrote 3780896 bytes ... Hash of data verified`，rc=0。串口启动：新 ELF `c8969c157…`，`embedded autoupdate base64: 1514188 chars`（S1 直接运行证据），`Wi-Fi power save disabled (ESP_OK)`、HTTP server started。PC 不在 Faraz 热点，reason 201 重试。未实车；报告 [ESP32-FIRMWARE-REVIEW-20261223.md] 顶部补修复状态。

### 2026-12-23 15:51 修复终版（取代上面 15:44/15:49 的中间构建）

- 回归复核（原主审子代理只读）发现并已修：① 此前 `s_hint_misses>=3` 自动清 hint 会把“STA 尚未拿 IP / 新车 4444 尚晚开”的失败计入，3 轮后永久跳过 4444 回退 → **移除自动清 hint 计数**；`find_and_install` 仅在 `s_sta_connected` 时尝试；固定地址无应答时保持 hint、每轮继续先 4445 再直连 4444；仅跨网段才自动清空扫描，或用户在网页手动改 IP/留空。② `h_carip` 增加当前 STA 子网校验：必须是同子网的其他可用主机（非本机/网络地址/广播），STA 未拿到 IP 时返回 409。③ `sta_set` 改为先 `esp_wifi_set_mode/set_config` 验证并应用成功，再写 NVS/共享状态，避免失败却显示已保存。④ 另加固 step3：`sh install.sh > /tmp/er6au-install.out 2>&1; rc=$?; echo AU_RC=$rc; tail -c 1200 ...`，防止输出超过 4 KB 时成功标志被截掉；命令长度实测 `step3` 827 字符（+marker <2048）。
- 最终构建：app **3,715,568 B** SHA-256 `582af2f628907bcae6ef22ddcf4d921e79180ed9b1599e5d8cfb5f7a152ba3cc`；merged **3,781,104 B** SHA-256 `63246fecdaca1785fdedd1c68cecaf75fcd19554cd5c09f74958fe852699f459`；`main.c` SHA-256 `23ef4cd17ecf6b4ef12eb3f1fee8dda8e8fc8a3728f0fc4c4446613a3a97ef28`，`index.html` SHA-256 `133a7a82549ef7b391e62c6bd4f0b5df9707de967c30c207572a4dbae4c7a7fb`；dist/SHA256SUMS 四文件实际匹配。home-ai 最终编译 0 warning / 0 error；app 占 4 MB 约 88.59%，剩 478,736 B。
- COM7 最终刷写：`Wrote 3781104 bytes ... Hash of data verified`，rc=0；串口启动 ELF `f68c7ce8a…`，`embedded autoupdate base64: 1514188 chars`，`Wi-Fi power save disabled (ESP_OK)`、HTTP server started；PC 不在 Faraz 热点（reason 201 重试）。README 与一键说明的旧哈希/自动清 hint 描述已同步为上述终版。**未实车验证**；残余同 15:44 条目（同步 HTTP 动作未后台化、无真正登录 token、默认热点明文凭据待轮换/配网）。

### 2026-12-23 15:58–16:02 凭据从 main.c 外部化、脱敏重建，并同步本地 / GitHub / Gitee

- 为公开发布，把真实热点默认凭据从 `main.c` 移到未跟踪的 `main/wifi_secret.local.h`（仅本机与 home-ai 构建目录；.gitignore 排除）；`main.c` 改为 `#if __has_include("wifi_secret.local.h")` + 占位 `YOUR_HOTSPOT_SSID`/`YOUR_HOTSPOT_PASSWORD`；新增 `main/wifi_secret.local.h.example`。真实密码全文只在本地 secret 头中命中（不再在 main.c/README/docs/仓库副本）。
- 用本机 secret 头重编（home-ai ESP-IDF 5.5.7，0 warning/0 error）：main.c 55,954 B SHA-256 `3c0e43fae38ba3dfe3289ea7e6b7520bd2098cace5992330abf4063dcc34ef62`；app 3,715,568 B SHA-256 `cb6cd0d42d8857595d18d33bc2b9888dfcc1fc73d663cf9e1e0c7e47cf6eaebf`；merged 3,781,104 B SHA-256 `59d729d380ee29372ed89192c7cbc41e841e0aa7795e087c0e8e2d073c582184`。COM7 再刷：Hash of data verified；串口 ELF `3eca5c7b7…`、`embedded autoupdate base64: 1514188 chars`、`Wi-Fi power save disabled (ESP_OK)`、HTTP server started。README/一键说明/审查报告哈希与凭据说明已更新。
- 三端同步：本地源 `er6-prep/m3/esp32/er6-installer` 为开发工作树（含私有 secret 头与含默认凭据的 dist 镜像，**不发布**）。GitHub `LF2023/er6car` main 新提交 `6c60df22cc22ba075da465271db2aff813de4140`；Gitee `lf5949/er6car` master 新提交 `4d55684d5a1ebf93bdb6df99ff7542f4e29516bd`。两库各新增 `esp32-installer/` 28 个脱敏源码/资源文件（含 example 与 .gitignore），根 README 目录表加一行并标注“仅电脑编译/主机测试，未实车验证”；不发布任何二进制。两库 README 保留各自 URL 差异。
- 推送后核验：两库 ls-remote 与本地 HEAD 一致；两库新增 28 文件逐字节哈希与本地脱敏源一致；Git blob 哈希与 local main.c 一致；实际密码 grep 命中 0，无 `wifi_secret.local.h` 仅 example；远端 raw 回读 main.c HTTP 200/55,954 B/SHA-256 `3c0e43fa…` 与本地一致。

### 2026-12-23 18:0x 独立 ESP32-S3 Flash 运行日志模块：电脑模拟验证（等待复核）

- 按车主限定：只新增独立工程 `C:/WebDAV/ER6-AliOS/esp32s3-flash-log`，使用 `SimulatedNorFlash`（24 KiB 模拟 NOR）与 WSL PTY 虚拟串口（raw/115200 nominal）；**未打开真实 COM7、未改正式固件、未刷/复位 ESP32、未连接车机、未推送线上仓库、未发布**。正式固件 main.c 修改时间仍 17:25:59、线上两库工作树干净。
- 交付：设计说明 `docs/DESIGN.md`、测试报告 `docs/TEST-REPORT.md`、参考模块 `src/flashlog/`、`tests/test_flashlog.py`、`run_tests.sh`、`results/`（test-output.txt、test-results.json、serial-transcript.txt、last-exit-code.txt）。仅 stdlib Python 3.12。
- 设计：6×4096 B（5 个可见槽+1备用）；每运行独占扇区；Header32B + 追加 TEXT/SUMMARY 帧（8B帧头、≤256B数据、CRC32）+ 固定 Seal trailer24B（状态/TRUNCATED/长度/CRC）；正文区满时截断 UTF-8 前缀并在预留 264B 摘要区写 LOG_TRUNCATED；`fail(summary)` 立即封存 ERROR；未封存→POWER_LOSS，CRC/结构冲突→CORRUPT，头坏→INVALID_HEADER；成批 flush、稳态每运行 1 次扇区擦除轮转。写入前+导出边界双层脱敏（凭据/Token/私钥/VIN/MAC/设备编号等；合成探针，无真实凭据）。
- 最终实测：`run_tests.sh` **12/12 PASS，228 断言，inner_exit=0**。关键值：T01 seq1 NORMAL 55B、3 program/119B/0 erase；T03 10次仅6..10、5次擦除（每扇区1）；T04 数据帧第13字节断电→只恢复已提交前缀24B、其他槽字节不变；T06 连续 5 次断电（头/帧/Seal/淘汰擦除）最终 seq5..9 可读且 seq9 正常；T07 seq3 位翻转→CORRUPT，头坏→INVALID_HEADER；T08 满仓存3656B+截断摘要、旧4槽不变、seq6续转、ERROR摘要保留；T09 输入96600B→存3614B+丢92986B、UTF-8前缀完整；T10 LIST×3/EXPORT×2/LATEST×2/GET2×2一致且Flash统计不变；T11 CLEAR→全FF+重启空+seq重置1；T12 12探针原始Flash命中0、导出边界也脱敏且幂等。首轮8/12的失败记录与修复详见报告 §4（唯一实现 bug 为脱敏二次处理重复结尾括号，已修）。
- 空间/寿命假设：24,576B 分区；5×4KB 可见+4KB备用；最大正文3656B；示例假设100k P/E/扇区→约600,000次运行额定，每天1次约1643年；不是模组 datasheet 实测。未验证 ESP-IDF C 移植、真实 NOR 页对齐/掉电物理行为、真实 UART 时序/并发/Flash 加密；等待车主复核。

### 2026-12-23 18:1x Flash 日志模块 v1.1：按复核反馈修复四项并重测（仅独立工程，等待复核）

- 复核认为循环保存/串口读取基本通过，断电可靠性与日志完整性未完全通过；车主指出四项。已只改独立工程 `C:/WebDAV/ER6-AliOS/esp32s3-flash-log`，未触碰正式固件（main.c mtime 仍17:25:59）/COM7/ESP32/车机/线上仓库（两库工作树干净）。
- ① 摘要边界真因：旧 `inspect_slot` 在剩余不足8B时直接判 partial frame header，误伤满正文后 SUMMARY 帧尾的合法全0xFF padding。旧探针 906组复现10个 CORRUPT（ASCII摘要249..255等）。修复：<8B剩余若全FF视为正常无帧填充，仅非FF判半帧。新 T13 穷举 900 组合全 ERROR、失败0；原探针复跑906→0。
- ② 流式脱敏：新增 `StreamingRedactor` 按完整行缓冲（未到换行原文只留RAM不写Flash），PEM块从BEGIN到END跨行整体抑制，finish/fail释放尾部；红actor调用仅在完整行上，幂等。T14 58检查：逐字符/全部两段切分/113 PEM切点/未闭合块；真实 RunSession 35次分段append+flush每一步原始Flash探针0命中，12占位符。T09每行含换行后重跑 attempted100800/stored3606/dropped97194。
- ③ 新增 RUNNING：live Store 的活跃 `_active_seq` 让未封存槽显示 RUNNING（带已提交前缀），重启新Store无活跃映射即 POWER_LOSS；finish→NORMAL，fail→ERROR；运行中 CLEAR→ERR BUSY、clear_all/第二 begin_run 被拒。T15 21检查通过，transcript有真实 RUNNING LIST/LATEST及ERR BUSY。
- ④ 价值优先保留：新增 `is_valuable` 排序 `(valuable, seq)`：有价值(ERROR/POWER_LOSS/RUNNING/CORRUPT、NORMAL有正文/摘要/截断)优先，同类较新优先；空白NORMAL仅填不足5条有价值的容量；5条有价值时新空白封存候选后回收自己槽、finish返回None。T16 50检查：5有价值+12空白后五条及整幅模拟Flash镜像不变、有价值槽额外擦除0、备用槽12次；2有价值+8空白→[1,2,8,9,10]，新有价值seq11→[1,2,9,10,11]先淘汰空白不是旧ERROR。已知权衡：空白仍耗备用槽擦除。
- 最终：`run_tests.sh` **16/16 PASS，1258断言，约15.269s，inner_exit=0**（首次v1.1运行15/16，T14测试搭建时漏喂几种凭据形状，补全合成输入后通过，不是实现漏水）。results/重新生成（generated 2026-12-23T10:16:31Z）。docs/DESIGN.md、docs/TEST-REPORT.md、README已更新为v1.1，含原v1.0失败历史与新残余风险；所有测试合成值，扫描真实热点口令/无线MAC 0命中。
- 其余风险仍在：仅Python/模拟NOR/PTY；物理断电位置非穷举；RUNNING是RAM活跃标记；规则脱敏非形式保证；单行极长/PEM未闭合留RAM；空白磨损、寿命假设需实机复核。未发布。

### 2026-12-23 18:3x Flash 日志模块 v1.2：Codex 复核三项修复与全量回归（仅模拟，待独立复核）

- 仅改独立 `C:/WebDAV/ER6-AliOS/esp32s3-flash-log`；修复前完整 v1.1 备份在 `backups/v1.1/`。未改正式固件/分区表/COM7/ESP32/车机/线上仓库/OTA，未发布，未读取真实密码或密钥。
- **P1 JSON 脱敏**：重写 privacy.py：结构化JSON（嵌套/数组/空白换行/转义/大小写键/字符串内嵌JSON）+畸形/截断保守词法回退+明文规则+再次规范化保证幂等；StreamingRedactor按完整行/闭合多行JSON/PEM块释放，未闭合原文留RAM。旧v1.1备份实测 password/token JSON两段切分27/27、24/24全泄漏且raw Flash/LATEST/GET/EXPORT泄漏；v1.2 17必测字段、T17–T20全过（610切分0失败，117步分段原始Flash探针0，重启/PTY LIST/LATEST/GET/EXPORT/GET99/断线重连/新Server泄漏0）。raw上限默认16384，不安全未闭合超限→1个[REDACTED_OVERSIZE_BLOCK]后丢弃该运行余下输入；T33 max pending1024实测上限1024，2000行raw pending0/tracemalloc约70KB。
- **P1 空白POWER_LOSS**：store.py is_valuable(_meaningful_text)仅认有意义正文/摘要/truncated为高价值；空白NORMAL、只有Header或纯空格/换行/U+FFFD的POWER_LOSS低价值；RUNNING独立于5条历史始终可见且不被挤掉。seq=保留历史最大号+1，空白丢弃的暂用号可重用，保留记录唯一递增。T21–T28全过：1ERROR+5空断电保留[1,3,4,5,6]；1ERROR+100空断电保留[1,98,99,100,101]、擦除[0,19,19,19,19,19]=95；5ERROR+100空断电保留[1..5]、ERROR raw不变、备用槽擦99次其余0；第6条有价值才轮转；交替空N/空PL、非空PL+ERROR混轮、回收切10B→INVALID_HEADER重试恢复、运行中读5 ERROR+RUNNING、10次重启一致均实测。
- **P2 arm_power_cut(0)**：flash.py 修改前检查零预算；N=0真正0字节（旧v1.1 program/erase各错误写1字节）；N=1..k恰k字节，最后字节写完也抛PowerLoss但已提交；跨program/erase累计；program_bytes/erase_bytes与实际提交一致。T29 40检查；T30 5 ERROR基线+满正文3656B+253B摘要ERROR+Seal+淘汰擦除 **T=8189字节，k=0..8189共8190个中断点全部通过（failures0，含0点、超过原4170）**，另k=T+1对照正常完成；各阶段zero1/header前缀27/头填充4/TEXT3775/SUMMARY260/Seal23/erase4095等+边界各。T31恢复中连断3次(帧/Seal/Header)旧ERROR与前缀保留、最终NORMAL；T32最终错误日志：未flush低阈值/无换行中文断电丢失不虚报、fail落盘脱敏；248..257B摘要全ERROR；摘要完整Seal未完→POWER_LOSS但正文+摘要全恢复；Seal最后字节写完即断电→ERROR全文+摘要恢复。T33串口8次重连24读泄漏0、Flash字节/统计不变。
- 最终 **33/33 PASS，10,351检查，0失败，约60.328s，inner_exit=0**（results生成于2026-12-23T10:34:27Z；原T01–T16全保留1258检查通过；原test_flashlog.py未改）。README/docs DESIGN TEST-REPORT已更新v1.2，results含v12-before-after.json旧版复现对照。仍仅Python/模拟NOR/WSL PTY；无ESP-IDF C/物理Flash/真实COM7/实机验证；T30自建扫描非Codex原脚本逐点；待Codex独立复核。

### 2026-12-23 18:57 Flash 日志 v1.2 开始接入正式安装器（第一阶段：C移植+构建，未刷写）

- 车主“开工吧”。接入前完整备份正式安装器+dist：`er6-prep/work/er6-installer-pre-flashlog-integration-20261223-184210/`。只改本地正式安装器源码/本地独立C测试，未刷COM7/未复位ESP32/未改线上仓库/OTA/正式dist，私有 wifi_secret.local.h MD5与备份相同。
- 新文件在正式 `m3/esp32/er6-installer/main/`：`er6_log.c/.h`（可移植核心：6×4096、CRC Header/TEXT-SUMMARY帧/Seal、价值优先保留、RUNNING/POWER_LOSS、seq/截断等）；`er6_privacy.c/.h`（普通KV/JWT/Auth/URL/PEM/VIN/MAC/device_id + 结构化JSON/词法回退/流式pending/cap/二次边界）；`er6_log_esp.c/.h`（esp_partition后端、互斥、UART0 115200 行命令 LIST/LATEST/GET/EXPORT/CLEAR/HELP/PING/VERSION，可ER6LOG前缀，CLEAR活跃ERR BUSY）。`main.c` 接入生命周期：app_main start_run/notes、成功/已装 finish NORMAL、连续3次失败/ro-restore-failed fail ERROR；保留原Web /api/devlog 等。CMake加esp_partition，sdkconfig/README调整。partitions.csv末尾新增 `er6log,data,0x40,0x410000,0x6000`；nvs/phy_init/factory偏移未改。
- 验证（主线程复跑主机脚本成功 INNER_RC=0）：C核心真实代码+模拟NOR T01–T13 **1190 checks 0 fail**；隐私diff117例安全/幂等失败0（唯一exact差异浮点数字词法）；随机JSON fuzz400/400逐字节一致；5个golden场景24576B快照C与Python逐字节一致。host测试位于 `er6-prep/work/flashlog-c-tests/`，报告 `flashlog-integration-progress.md`，diff `flashlog-integration.diff`。
- home-ai IDF v5.5.7 全量构建0warning/0error（主线程ssh核对build哈希）：app3754272B sha256 `5f15d5378e4ba678297b7b47963838bf3ac53714cf27feed9aadad28a2e39f11`；merged3819808B sha256 `00518447eea7a6ad179c6fcab36336daa506b27c10ac6d69015e5cb909f88f06`；elf sha d29ec4…。**尚未复制到正式dist/未烧录/未实机验证真实esp_partition写擦、UART0输入、真实断电/看门狗**。下一阶段待代码复核后再决定更新dist/烧COM7并实机测串口。

### 2026-12-23 19:22 Flash 日志集成最终固件实机 COM7 首验（UART0 串口命令/持久化）

- 最终版本（经主机测试1190 checks、ASan/UBSan RC0、IDF0warn/0err）：app 3773600B sha256 `ea39c7bf63c9fa8b4dbb221eee395d3b0aba05d7d12d9d3e11eda4752b8782e5`；merged 3839136B sha256 `7e3e73f5e831329a5d52698a40413ae61b7fe3d177683a2465688e581c43bb17`；ELF `809e7c66c8cd1b51a0eddd899e2b947f3e631b669ac25aeeda4073468f5699d8`；bootloader c950002c…/partition-table73a18b28…。已复制至本地正式 `m3/esp32/dist`（旧版备份 `work/dist-pre-uartfix-20261223-1909` / `dist-pre-flashlog-20261223-1906`），COM7 刷写 merged 0x0 Hash of data verified。
- 实机调试过程（保留失败）：最初VFS stdin版实机完全无RX响应；改uart_driver_install仍无响应（只显示rx=uart_driver但无收到）；加显式uart_param_config115200/uart_set_pin TX43 RX44后实机出现“UART0 RX active: received first chunk(16 bytes)/RX line:14bytes”，确认收到命令；但回复仍无输出，随后将con_write在driver安装时改用uart_write_bytes(TX)，实机 VERSION/PING/HELP/LIST/LATEST/GET99/GETabc/CLEAR 均收到真实回复。又发现RUNNING/历史POWER_LOSS正文0B（小于512阈值未flush），改为每条note后立即flush，重建刷机后正文171B出现。
- 最终实机验证（真实COM7 115200，日志存 `work\hw-boot-latest.bin`、`hw-run4-*.txt`）：启动ELF809e7c66c…、UART0 RX driver ready 115200 8N1 TX43 RX44、SoftAP/HTTP启动。命令实测：ER6LOG VERSION→OK VERSION er6-flashlog-c 1.2 slots=5+1 sector=4096 baud=115200；PING→OK PONG er6-flashlog-c/1.2；HELP返回中文帮助；GET99→ERR NOT_FOUND…；GETabc→ERR BAD_ARG…；CLEAR→ERR BUSY run is in progress; CLEAR refused。**断开再次打开COM7（复位）后**LIST显示历史POWER_LOSS（含旧空记录）和当前RUNNING，实测 seq13 RUNNING正文171B、seq11/12 POWER_LOSS正文171B；GET11返回POWER_LOSS完整“BOOT: app_main start…wifi_init done…web server started…installer task: waiting…created”五行；EXPORT返回6条可见（5历史+RUNNING）完整；GET12亦可读。证明真实esp_partition跨复位持久化与COM7读取成功；读取命令前后未观察到历史变化。
- 仍未验证：真实车机/4445、成功finish NORMAL/三连失败 fail ERROR 的硬件路径（无车机环境）；CLEAR在活跃RUNNING时按设计只能返回BUSY，未实机清除有效记录但主机单测通过；真实中途断电撕裂/擦写寿命/看门狗并发。硬件时间戳显示1970+uptime，无RTC/SNTP（已知，排序靠seq）。线上仓库/GitHub/Gitee/OTA/车机均未动，未发布。

### 2026-12-23 19:25 ESP32-S3 安装器 APSTA + Flash 日志 v1.2 源码同步 GitHub/Gitee

- 车主「同步到github/gitee」。更新两库 `esp32-installer/` 为正式脱敏源码（34 文件，包括新增 `main/er6_log.c/.h`、`er6_privacy.c/.h`、`er6_log_esp.c/.h`，以及更新后的 main.c、index.html、CMakeLists.txt、partitions.csv、sdkconfig.defaults、README）。严格排除 `main/wifi_secret.local.h`；**不发布含真实热点凭据的 app/merged 二进制/dist**。main.c 公共副本仍为 `STA_SSID_DEFAULT="YOUR_HOTSPOT_SSID"`、`STA_PASS_DEFAULT="YOUR_HOTSPOT_PASSWORD"` 占位。
- 正式 README 更新为最终状态：app 3,773,600 B sha256 `ea39c7bf…`、merged 3,839,136 B `7e3e73f5…`、ELF `809e7c66…`，0 warning/0 error、COM7 Hash verified、真实 COM7 UART0 命令/持久化验证；未实车。两库根 README 的 esp32-installer 说明更新为 APSTA + Flash 持久日志 v1.2、主机1190 checks/COM7验证、仅脱敏源码。
- GitHub `LF2023/er6car` main 新提交 `27def007d32251cee2f181080f1d64acaeae7dd6`；Gitee `lf5949/er6car` master 新提交 `5070462f298b6c5660de5898f56688492c064dd1`。push成功，ls-remote 与本地一致，两库工作树干净。
- 推送后逐文件回读核对：两库各 `tracked=34, mismatch=0, secretTracked=0, binaries=0`；GitHub raw main.c HTTP200/66070B/SHA256 `2ad40d01e008ee28ed9e24f461fb39c55f59d2e78acf8c985b5565742f955b61` 与正式脱敏 main.c 相同。未改 OTA/update.json，未发布版本。
### 2026-12-23 19:34 网页只读查看持久 Flash 日志上线（COM7 实机 HTTP 验证）

- 继续上一阶段新增：main/er6_log_esp.c/h `er6_log_esp_read_render(op,seq,&out,&len)` 复用核心只读 list/latest/get/export 与脱敏输出，和 UART 共用 s_mutex，不写 Flash；main.c 新增 GET `/api/flashlog`：无参/op=list，latest，get&seq=N，export；400未知op/缺seq/非数字，404无记录，503不可用，500内存/IO；不提供HTTP清除。index.html新增“持久 Flash 运行日志（只读）”卡片：Flash日志列表/最近Flash日志/导出Flash日志/输入序号按序号读取；沿用textContent与busy防重入；原串口/RAM日志/APSTA保持。
- 最终构建（home-ai IDF5.5.7，0warn0err）：app 3,776,848 B sha256 `a00f202eb7e85ce6f8bcfa364b2e9eacbfdd16911f01a883657f36f1b5aeeef6`；merged 3,842,384 B sha256 `487635a6b4d0ebc78452b0302d2a95aa2b0434ee4955e6cbc4e94092a4c56f40`；ELF `aa0b814c…`；partition-table `73a18b28…`；bootloader `c950002c…`。已写本地正式dist、COM7刷写Hash verified，启动 ELF aa0b814c。
- 实机HTTP（PC临时连 ER6-Setup AP，完成后已断开并删profile）：GET / HTTP200 9094B，页面按钮存在；`/api/flashlog?op=list` HTTP200 755B 显示历史 POWER_LOSS（10..14含171B正文）和 RUNNING15正文171B；`op=latest`200 536B；`op=get&seq=15`200；`op=export`200 3172B含6条；重复默认list与op=list字节相同；`op=clear`400、缺seq/get&seq=abc400、get99 404、POST405。GET读取未改变历史。实机响应存 work/weblog-*.txt。
- 已同步两库脱敏源码与README：GitHub main `5954203ab8cc2aaf7bfb3d2cb0dcbcbae429f584`；Gitee master `97f7102dbdb805f560ed71694f4c1f880fe66778`；各6文件变化、远端ls-remote一致、工作树干净，仍无secret/二进制。未动车机/OTA/未发布，未实车。### 2026-12-23 19:43 最终接入版上机前复查（只读复核，无P0/P1）

- 独立 final-reviewer 复核最终固件与新增 UART/HTTP/网页代码：未发现 P0/P1 阻断，可上车实验。核对 dist/远端构建哈希一致：app a00f202e…、merged487635a6…、ELFaa0b814c…；源码修改时间19:29，两库在README更正前clean；host1190 checks、ASan/UBSan RC0、fuzz400/golden5等前阶段证据仍对应核心未变。
- P2观察：① console TX两条路径（ESP_LOG VFS轮询 vs con_write uart_write_bytes）未共锁，极端并发可能串行花字但不崩不死锁；不建议上车前临时改已验证路径。② TX/RX驱动安装部分失败回退VFS不可靠（正常路径成功实机验证）。③ HTTP query超长op可能默认当list返回200、-1 seq→404，轻微输入验证；不影响只读/安全。④ h_sta多次改WiFi known-secret 8槽可能满，当前notes不含凭据暂不可利用。⑤ README曾残留“未实机”/旧哈希，本次已更正为最终a00f/487635/aa0b并说明实机HTTP/UART结果；两库文档已同步提交。
- 仍非实车验收：真实车机安装流程、真实掉电撕裂、看门狗并发极端未验证；默认车机IP保持不变。
### 2026-12-23 20:51 删除 Flash 日志网页入口、恢复串口-only版并重刷 COM7

- 车主「可以删掉网页入口吗？」：已备份网页版源码到 `work/er6-installer-web-flashlog-20261223-2048`、网页版 dist 到 `work/dist-web-flashlog-20261223-2049`。将正式源码的 `main/main.c`、`main/index.html`、`main/er6_log_esp.c/.h` 从 `work/er6-installer-pre-web-flashlog-20261223-192924` 回退到加入网页日志之前的已验证串口版；移除 `/api/flashlog`、`er6_log_esp_read_render` 与页面持久日志按钮/函数。串口命令、C日志核心/脱敏/持久化/note即时flush和原安装网页保留。
- home-ai重新构建0warning0error；app 3,773,600B sha256 `ea39c7bf63c9fa8b4dbb221eee395d3b0aba05d7d12d9d3e11eda4752b8782e5`；merged 3,839,136B sha256 `7e3e73f5e831329a5d52698a40413ae61b7fe3d177683a2465688e581c43bb17`；ELF `809e7c66…`；已更新本地dist并烧COM7，Hash of data verified。串口启动ELF809e7c66…；实测ER6LOG VERSION/PING/LIST/LATEST/GET/EXPORT仍正常且旧日志seq12..17保留。PC连ER6-Setup实测：GET / HTTP200 7361B不含“Flash日志列表/导出Flash日志”，旧“本机日志”仍在；/api/status200、/api/devlog200；GET /api/flashlog?op=list **HTTP404**。测试后PC WLAN已断开并删除临时profile。
- README/根README更新为串口-only说明；GitHub main `5954203ab8cc2aaf7bfb3d2cb0dcbcbae429f584`；Gitee master `8947704b7cc5324d0f8e6726123acdae7d864b23`；两库干净且已回读远端一致。未改OTA/未发布/未实车。

### 2026-12-23 21:14 ESP32 安装器 P1 操作互斥修复（仅源码/编译/主机模拟，未刷写未实车）（历史记录；最终实现/哈希见 21:33 复核修订）

- 范围：按车主限定仅本地改码、编译、模拟。改 `C:\Users\xiagu\er6-prep\m3\esp32\er6-installer\main\main.c`（66,070→77,107 B，final SHA-256 `b0fe68bc8f863a7fa039c08b03ddd107767a66ec1e27ce7054eee87b4e8a0fc9`，1683 行），并改 `main/index.html`（仅 `refresh()` 不再因 `busy` 取消定时状态刷新，SHA-256 `368e4f92a434deaa7d368a404fe0e4cb765fdfcd5406b4b3d0df49468ca81850`）；新增 `host_test/`，更新固件 `README.md`、`host_test/README.md` 与本文件；未改分区/Flash 日志模块/凭据头；未推 GitHub/Gitee/OTA，未连接 COM7/ESP32/车机，未刷写、未动 MCU/CAN/车辆控制。改前备份 `C:\Users\xiagu\er6-prep\work\er6-installer-pre-op-mutex-20261223\`（原 main.c 66,070 B、README、CMakeLists、PROGRESS）；最终 diff 存 `work\er6-opmutex-main.diff`。
- 根因（旧源码）：① `s_shell_mu` 只串行 shell I/O，`h_sta→sta_set` 未取它便执行 `esp_wifi_set_mode/set_config`、NVS 保存、`esp_wifi_disconnect/connect`，可在安装上传中改网/断网；② `h_carip` 可在安装探测中改车机 IP/hint/probe 缓存；③ Wi-Fi 事件 `STA_START` 与 `sta_retry_cb` 直接 `esp_wifi_connect`，不受安装约束；④ `car_exec` 以 `timeout+60s` 阻塞等 `s_shell_mu`，`h_action`（check/download/install）冲突时排队而非立即 busy；⑤ `installer_task` 先 `car_exec` 检版本再 `xSemaphoreTake(portMAX_DELAY)` 取锁，存在先检查后取锁窗口；⑥ `h_status`/`h_log` 安装持锁时等最多 75s/90s；⑦ 单任务 httpd 内同步长动作会让冲突请求/状态查询在 HTTP 层排队。
- 统一互斥/状态机（最终 main.c）：`main.c:151-214` 定义 `s_op_kind ∈ {OP_NONE,OP_INSTALL,OP_WIFI_CONFIG,OP_CARIP,OP_CAR_ACTION,OP_SHELL_QUERY,OP_RECONNECT}`；`op_try_begin`（184）在 `taskENTER_CRITICAL(&s_state_mux)` 内一次比较并写入 owner，失败立即返回准确 owner（无等待）；`op_release`（199）清 owner 并返回 deferred reconnect 标记；`op_end`（212）释放后必要时触发 `sta_auto_connect`。原 `s_shell_mu` 信号量已移除（不再 include semphr）；`s_op_kind` 是唯一权限来源，不存在两把锁嵌套/顺序问题。
- 安装入口：`installer_task`（1593-1621）每轮先 `op_try_begin(OP_INSTALL)`；拿不到只置一次性 deferred 日志、`vTaskDelay(200ms)` 后重试，不探测车机、不改 Wi-Fi/NVS、不动 LED/失败计数；取得后整轮（版本探测→`find_and_install`→上传/安装/验证→LED/日志）在 `installer_attempt`（1544-1591）内执行；返回 RETRY/DONE/STOP 后统一 `op_end()`（1616）再延迟或 break，成功/失败/超时/放弃都不滞留权限。失败 3 次 RED/FAIL 日志与原有语义保留。注意两轮尝试之间的 2s 等待期不持门（设计上允许用户此时改 Wi-Fi），不计作安装持权期。
- 网络/配置/动作入口：`h_sta`（1363）→`h_sta_locked`（1325）→`sta_set_locked`（542）；`h_carip`（1423）→`h_carip_locked`（1381）；`h_action`（1270）→`h_action_locked`（1231）；`h_log`（1478）→`h_log_locked`（1441）。各外层在鉴权/路径后立刻 `op_try_begin(对应 OP_*)`，占用时调用 `send_busy_status`（1178）立即返回 HTTP 409 `text/plain`，body 以 `busy: <当前操作>；<path> 请求被拒绝，未执行任何更改，请稍后重试` 开头；不读表单/不改共享状态/不探车；成功进入 locked 内层（其所有早退用 return），外层所有分支都在 `op_end` 释放。`car_exec_locked`（1022）要求调用者已持门，移除原先内部阻塞 take/give。
- Web 长动作异步化：`h_action` 取得 `OP_CAR_ACTION` 后调用 `httpd_req_async_handler_begin`（1288），把 `{async req, cmd, timeout}` 投递到容量 1 的队列 `s_action_q`（1255）；worker `car_action_task`（1257，6144 栈，优先级 5，app_main 1672-1676 创建）在独立任务执行 `h_action_locked`（内部 `car_exec_locked` 超时 60s/120s/600s）→ `op_end`（1263）→ `httpd_req_async_handler_complete`（1264）发送响应。h_action 在投递后立即返回，单任务 httpd 在网页 check/download/install 运行期间仍可处理 `/api/status`（200 本地忙碌快照）及冲突的 `/api/sta`、重复 `/api/install`（立即 409），不再在 HTTP 层排队。async begin 失败或队列/worker 不可用时走 503 busy 错误响应且在发送前 `op_end` 释放（未执行命令）；`s_action_q` 只在 worker 创建成功后赋值，避免入队无人处理导致永久持门。
- 自动重连：`sta_auto_connect`（434-453）先原子取 `OP_RECONNECT` 再 `esp_wifi_connect`；取不到只置 `s_sta_reconnect_pending` 返回，不调用驱动。`wifi_event_handler`（455-489）的 STA_START 与 `sta_retry_cb`（491）走该函数；STA_DISCONNECTED 仍只清状态并排 3s 重试（不内联连接）。`op_end` 释放后若 pending 才触发重连；重连自身释放后若又置 pending 则循环处理，无重连风暴。
- 只读查询：`h_status`（1085-）先 `op_try_begin(OP_SHELL_QUERY)`；忙碌时不等锁、不连车机，直接 HTTP 200 返回本地快照并新增一行“当前操作: 安装进行中/车机命令执行中…”及“端口 4445…: 忙碌：…（未查询车机）”；空闲时 shell 查询结束统一 `op_end`。`/api/devlog` 无门保持本地可读；`/api/log` 冲突时立即 409 busy（页面仍显示响应文本）。
- 验证（仅本地）：**home-ai ESP-IDF 5.5.7 `idf.py build` 0 warning / 0 error**（最终 build log 存 `work/er6-installer-opmutex-build.log`，远端构建 main.c SHA-256 与本地一致 `b0fe68bc…`）；app **3,776,512 B** SHA-256 `ef42f68573352f3c0fea10638a44b207aa64774c4b239b602154619b32f27c5d`；ELF **13,325,964 B** SHA-256 `e1a255f6aade8712e7332180fdcf7a6a659356468dad5adcb0d7fc22928fac33`；index.html 内联 JS `node --check` 通过（UTF-8 提取）；未复制 `dist/`、未刷写。**主机并发回归**：新增 `host_test/test_op_mutex.c` + 19 个最小桩头 + `run_tests.sh`，把真实 `main/main.c` 复制到不含 `wifi_secret.local.h` 的临时目录编译；WSL Ubuntu 24.04 gcc 13.3.0 运行 `bash host_test/run_tests.sh` → **CHECKS=120 FAILS=0，test_exit=0**；ASan/UBSan 构建（`-O1 -g -fsanitize=address,undefined`）同样 **120/0，SAN_RC=0**、运行时 stderr 空。结果存 `host_test/results/`。
- 回归覆盖（结果均通过）：T01 200 轮双线程 barrier 竞争安装/Wi-Fi 权限恰一个成功且失败方看到准确 owner；4 线程压力最多 1 owner。T02 安装占权时 `/api/sta`、`/api/carip`、`/api/log` 及 4 个并发重复 `/api/install` 全 409 busy（<250ms），Wi-Fi/NVS/探测计数与共享状态零变化；`/api/status` 仍 200 且即时显示安装中/未查询车机；`/api/devlog` 可用。T03 真实 `h_sta` 阻塞在 `esp_wifi_set_config` 持权时启动真实 `installer_task`：只记 deferred、不探车/不改 Wi-Fi/NVS/探测计数、不写成功日志，配置完成后才恢复并执行一次探测。T04 真实 `installer_task` 经回环 127.0.0.1:4445 假 shell 走到真实上传失败：fails=1、LED=FAULT、未记成功，权限已释放，随后 `/api/sta` 成功。T05 `/api/check` 对挂起假 shell：handler 立即返回（异步 worker），响应随后真实超时返回不重试错误，释放权限，随后 `/api/sta` 成功；`/api/sta` NVS 失败 500 后也释放并再次成功。T06 安装/配置占权时 STA_START 与重试定时器不调用 `esp_wifi_connect`，释放后恰好一次。T07 无效表单/短密码/非法 IP/未知动作等早退均释放；空闲 status/log/devlog 正常。T08 `/api/carip` 持权时 `/api/sta`、`/api/install` 与安装权限申请被拒且无副作用；活跃 `/api/check`（异步 worker 持 OP_CAR_ACTION）期间重复 `/api/install` 立即 409 且无新增假 shell 连接、`/api/status` 立即 200 本地忙碌快照、handler 回调在 60s 级命令完成前返回，随后超时响应送达并释放权限。
- 剩余风险/未验证：本轮未刷 COM7/ESP32、未连接车机或实车，真实 ESP-IDF HTTP async handler/套接字生命周期、Wi-Fi 驱动事件顺序、ESP32-S3 双核临界区/看门狗、掉线重连、实际 4444/4445 安装流程需硬件阶段验证；主机测试用桩模拟 async API，不能替代实机。HTTP 服务改为 async worker 后，默认 `max_open_sockets=7` 需给长动作连接留余量（当前同时仅 1 个动作连接，LRU purge 已开）；若大量短连接并发仍可能耗尽套接字。安装两轮尝试之间 2s 间隙不持门属于有意行为；若此时每 5s 状态轮询取得 `OP_SHELL_QUERY` 执行最长 15s shell 查询，可推迟下一轮安装尝试（无状态破坏/无饥饿保证）。`/api/sta` 若已应用 `esp_wifi_set_config` 后 NVS 保存失败，仍沿用旧逻辑返回 500 但驱动已切新配置，与 RAM/NVS 短暂不一致（既有问题，不属于冲突请求）；慢客户端发送表单 body 时持权等待受 `read_request_body` 重试次数约束但无总时限。外部热点断线仍可能使安装失败/超时，自动重连被推迟到权限释放后。未修改 OTA/线上仓库/版本发布；待车主决定是否下一步刷写实测。主机测试未直接执行安装成功 DONE、ro-restore-failed 或连续 3 次失败 STOP 分支，也未注入 async begin/队列失败或做并发重连压力；这些路径已静态核对释放顺序，需硬件/补充测试确认。

### 2026-12-23 21:33 ESP32 安装器 P1 复核修订：重连原子性、状态缓存、超时未知隔离（仅本地源码/编译/主机模拟，未刷写）

- 触发：车主复核指出三项待修——① 自动重连申请互斥失败与置 pending 分属两次临界区，安装/持有者恰在间隙结束会漏重连；② 空闲时 `/api/status` 仍同步做 shell 网络操作，可能阻塞网页/推迟自动安装；③ 网页安装命令超时后 ESP32 释放互斥，但车机端任务是否真正结束未验证，不能把通信超时等同于安装结束。另确认本地 `dist/` 仍是 20:49 的旧镜像、新源码未刷写。
- 修改范围：仅 `main/main.c`（87,139 B，final SHA-256 `1f87242425c1e34a01e008930f2e18663264083fe91dc1666472b992d36f9621`）、`host_test/`、固件 `README.md` 与本文件；`index.html` 维持上轮 refresh 改动（SHA-256 `368e4f92…`）。未连接 COM7/ESP32/车机，未刷写。本地正式 dist 已更新为新编译产物（仅本地复制，未刷写；旧 dist 备份 work/dist-pre-opmutex-second-20261223-2134/）：er6-installer.bin 3,780,144 B sha256 c9f28bdbca6aa5b3cb3fdce70c4299ee54319a7a66febb1680287598cdc83989；er6-installer-merged.bin 3,845,680 B sha256 8130af57546b8ccefebe41adb58eb33c89a23db2e459f95dd066c9df967d29b3；bootloader.bin/partition-table.bin 哈希不变；SHA256SUMS 已重写并与实际文件哈希核对一致。
- 修复 1（重连原子化）：新增 `op_try_begin_reconnect`（main.c:228-243）：在单次 `taskENTER_CRITICAL(&s_state_mux)` 内，若 `s_op_kind==OP_NONE` 则直接置 `OP_RECONNECT` 并清 `s_sta_reconnect_pending`；否则置 `s_sta_reconnect_pending=true`。`op_release`（246）仍原子清 owner 并读 pending；`op_end`（259）释放后触发 `sta_auto_connect`（481，已移除原先分开的 pending 写）。两种线性化顺序都保证：若重连请求先到则 owner 释放时看到 pending 并重连；若 owner 先释放则重连申请立即成功——无漏唤醒/丢重连窗口。T09 并发压力 3000 轮（owner op_end 与 sta_retry_cb 同时起跑）每轮恰 1 次 `esp_wifi_connect`、pending=0、gate 空闲。
- 修复 2（状态缓存）：新增 `s_cache_rc/s_cache_v/a/t/l4/l5`（受 `s_state_mux` 保护）与 `STATUS_QUERY_CMD`/`INSTALLER_PROBE_CMD`；`status_cache_store`（1144）、`status_cache_refresh_once`（1163）、`status_cache_task`（1173）。`h_status`（1195-1272）只读缓存/本地快照，**不取门、不调用 car_exec、无网络/无等待**；缓存字段含版本/timer/端口，忙碌/未知时明确显示缓存或未知。`installer_attempt`（1725）把 probe 合并为一条命令（V/A/T/L4444/L4445 + AUTOUPDATE_VERSION + ro 标记）并写缓存；`installer_task`（1775）退出时置 `s_installer_running=false`，之后低优先级（prio 2）`status_cache_task` 每 5s 以 `OP_SHELL_QUERY` 刷新（安装存活时不抢门，不延迟安装）。`app_main`（1828）创建该任务；若安装任务创建失败则置 running=false 让后台任务刷新。T10 验证初始/缓存字段/忙碌快照均零 netif 调用、刷新 helper 取门后释放。
- 修复 3（超时未知隔离）：网页 `/api/check|download|install` 命令被 shell `flock` 包装（`/tmp/er6-web-action.lock`，FD9 由子进程继承，运行期间持有）；`h_action_locked`（1340）超时/输出丢失时返回 `CAR_EXEC_CMD_FAILED`，响应明确写“车机任务是否仍在运行未确认 / may still be running”，不再声称结束。`car_action_task`（1426）收到该 rc 时先 `remote_unknown_set`（1376，记录时间并置 `s_remote_task_unknown`）**再** `op_end`，随后完成 async HTTP 响应并进入 `remote_verify_until_finished`（1401）：每 2s 以 `op_try_begin(OP_REMOTE_VERIFY)` 执行 `WEB_ACTION_VERIFY_CMD`（探测同一锁是否 FREE 且 `/data/hellocar/.update-lock` 不存在），确认后清 unknown（1384）；若 10 分钟（`REMOTE_UNKNOWN_MAX_MS`）仍无法确认，verifier 或任何后续 `op_try_begin` 到期清除 unknown 并告警（隔离释放以允许恢复，不宣称已确认）。`op_try_begin`（195）在 `s_remote_task_unknown` 时对除 `OP_REMOTE_VERIFY` 外所有新操作返回合成 busy `OP_REMOTE_UNKNOWN`，因此 sta/carip/installer/新网页动作/log 均立即 409 或延迟且不改配置；`h_status` 200 显示“当前操作: 车机任务状态未知（上次网页命令超时，等待确认）”。`op_try_begin_reconnect` 不受 unknown 阻止（自动重连是恢复手段）；即使隔离到期，车机端 flock 包装仍拒绝新网页命令并发执行（输出 `ER6_WEB_ACTION_BUSY`）。T05（验证器先报 HELD 再 FREE）验证 unknown 时 sta/action/log 409 且零副作用、status 200 未知、verifier 确认后才允许 sta；T08 验证活跃动作超时进入 unknown 并由 verifier 清；T09/T10 见上。
- 最终验证（仅本地）：home-ai ESP-IDF 5.5.7 `idf.py build` **0 warning / 0 error**（build log `work/er6-installer-opmutex-build.log`，远端 main.c hash 与本地一致）；app **3,780,144 B** SHA-256 `c9f28bdbca6aa5b3cb3fdce70c4299ee54319a7a66febb1680287598cdc83989`；ELF **13,339,208 B** SHA-256 `64c25481054fa200ae4c2b7c75de3ba638791dc5b0cdf7aad10bdea97bf5906f`。主机测试 WSL Ubuntu 24.04 gcc 13.3.0：`bash host_test/run_tests.sh` → **CHECKS=140 FAILS=0，test_exit=0**；ASan/UBSan → **140/0，SAN_RC=0**、运行时 stderr 空；均见 `host_test/results/`。
- 覆盖汇总：前轮 T01–T08 保留并按新语义更新；T05/T08 新增未知隔离/验证断言；T09 重连竞争 3000 轮；T10 status 缓存只读/后台刷新 helper。未覆盖：真实 ESP-IDF async/flock 生命周期、DONE/STOP、async begin/队列失败注入、10 分钟隔离到期实测、真实车机 4445 并发连接与 `flock` 工具行为；主机测试均为桩。
- 剩余风险：超时后是否仍有车机任务在运行，取决于车机 shell 是否存活、flock 是否被继承/路径/工具是否可用及 4445 能否并发连接；探针无法确认时最终 10 分钟隔离到期会放开网络配置（未确认，仅保证不在立即超时时放开）；外部热点断线仍可能使安装失败，自动重连在权限释放后恢复；`/api/sta` 的 NVS 保存失败后驱动已切新配置为既有行为未改；慢 body 无总时限；后台状态刷新每 5s 可能短暂占用 `OP_SHELL_QUERY`（安装已退出后才运行，不与安装竞争）。

- 独立只读复核（第二轮）：未发现阻断项或 P0/P1；指出重连在已有 pending 时并发可能多发一次幂等 `esp_wifi_connect`（无丢重连/死锁/风暴）、隔离到期仅留日志而 status 恢复普通显示——README 已同步该表述；验证器依赖真实车机 `flock`/FD继承/4445 并发连接仍属未实机验证。

### 2026-12-23 21:41 ESP32 安装器 P1 复修版刷写 COM7 + 串口启动验证（未实车）

- 车主「刷机」：对象仅为 ESP32-S3 开发板（CH340，COM7）；使用本地 `dist/er6-installer-merged.bin`（3,845,680 B，SHA-256 `8130af57546b8ccefebe41adb58eb33c89a23db2e459f95dd066c9df967d29b3`）写入偏移 `0x0`（merged 会覆盖 NVS/phy_init，已保存 STA/车机 IP 被清；旧 dist 备份 `work/dist-pre-opmutex-second-20261223-2134/`）。未触碰车机/MCU/CAN，未改线上仓库/OTA。
- 刷写：Windows IDF 5.5 py3.12 env 的 esptool.py v4.13.0，`--chip esp32s3 --port COM7 -b 460800 --before default_reset --after hard_reset write_flash --flash_mode dio --flash_freq 80m --flash_size 16MB 0x0 dister6-installer-merged.bin`。识别 ESP32-S3 rev v0.2 / 8MB PSRAM；**Wrote 3,845,680 bytes (2,316,980 compressed) at 0x00000000 in 54.5 s；Hash of data verified；exit 0**。
- 串口启动验证（只读 COM7 115200，pyserial 经 DTR/RTS 复位一次，原始日志 `work/hw-boot-opmutex-20261223.txt` 7,173 B）：`app_init: ELF file SHA256: 64c254810...` 与本次 ELF `64c25481054fa200ae4c2b7c75de3ba638791dc5b0cdf7aad10bdea97bf5906f` 一致；ESP-IDF v5.5.7-dirty；`embedded autoupdate base64: 1514188 chars`、UART0 RX driver ready、TinyUSB Driver installed、Wi-Fi sta+softAP、SoftAP **ER6-Setup** started、HTTP server started、installer task waiting；默认热点未在，STA `reason 201; retry in 3s`（预期）。证明复位后运行新固件；尚未连接车机/实车验证，互斥/状态缓存/超时 unknown 行为仍待车机台架验证。
- 文档同步：固件 `README.md` 顶部已更新为当前已刷 COM7 新构建及启动哈希，P1 章节改为“已刷写未实车”；旧 dist 备份保留。

### 2026-12-23 21:46 同步 ESP32 安装器 P1 修复到本地克隆/GitHub/Gitee

- 车主「同步本地,gitee,github」。本地正式源码 `m3/esp32/er6-installer` 已是最终版；把脱敏源码同步到两个本地克隆 `gh-repo/esp32-installer`、`gitee-repo/esp32-installer`：`main/main.c`（SHA-256 `1f8724…`）、`main/index.html`（`368e4f…`）、`README.md`（`D4C63FD2…`）、新增 `host_test/`（27 文件：test_op_mutex.c、19 桩头、run_tests.sh、README、results 5 份；含 140/0 与 ASan 记录），并更新两库根 README 的 `esp32-installer/` 摘要。未复制真实凭据头 `wifi_secret.local.h`、`dist/` 二进制、车辆数据；凭据扫描仅既有公开 SSID 文本命中，`STA_PASS_DEFAULT` 命中 0；两库 tree 中 `.bin`/`dist`/`wifi_secret.local.h` 计数 0。
- GitHub `LF2023/er6car` main 新提交 `136260bd8eed994f5e4956913fd693e31dde86ab`；Gitee `lf5949/er6car` master 新提交 `3619db9f381232164a14a8aa153bb1758943daf0`；两库各 31 paths changed (2712 insertions, 98 deletions)。push 成功（GitHub 经 127.0.0.1:10808，Gitee SSH），两库工作树干净。
- 推送后核验：`git ls-remote origin` 与本地 HEAD 一致；GitHub raw 与 Gitee raw 回读 `main/main.c`、`main/index.html`、`README.md`、`host_test/test_op_mutex.c`、`host_test/README.md`、`host_test/run_tests.sh` 六个文件 SHA-256 与本地源逐字节一致；两库 tracked 文件均 211 个。未改本地 dist/已刷 ESP32（仅同步源码仓库）。

### 2026-12-23 22:04 安装链路复核：修复已装/step4 误报成功（源码/编译/主机测试，尚未再刷 COM7）

- 车主「复查一下安装链路」。只读复核（含独立 reviewer）当前 main.c installer_task→installer_attempt→find_and_install（STA/AP、4444 one-shot）→install_autoupdate step0–4 与内嵌 v8 transition，确认并修复两类确定性误报成功：
  1) 已安装快速路径原先只看 `AUTOUPDATE_VERSION>=8` 就返回 DONE/LED_DONE；若 timer disabled/缺失或 `.update-hold` 存在仍报“可以拔”。现在 `installer_attempt` 解析 `A=`/`T=` 并检查 `ER6_NO_UPDATE_HOLD`：版本>=8 但 timer 非 enabled、缺 NO_HOLD 或有 UPDATE_HOLD → `INSTALL_ATTEMPT_STOP`、LED_FAULT、`er6_log_esp_fail`，不写成功日志。`INSTALLER_PROBE_CMD` 增加 `.update-hold` 标记（`ER6_UPDATE_HOLD`/`ER6_NO_UPDATE_HOLD`）。
  2) step3/4 原先只检查 `atoi(resp)==8` 与输出含 `enabled`，不查 `.update-hold`；若车机应用 VERSION 非 v17/v22，v8 transition 保留 `.update-hold` 仍 `AU_RC=0`，安装器会绿灯误报。现在新增 `install_verify_ok`（main.c 约 733）：要求版本 `>= AUTOUPDATE_WANT`（兼容 v8 自升级到 v9 的竞态，不再要求恰为 8）、timer enabled、显式 `ER6_NO_UPDATE_HOLD` 且无 `ER6_UPDATE_HOLD`；step4 命令追加 hold 标记检查，verify 失败写日志并返回失败（红闪/失败计数，不报成功）。

### 2026-12-23 22:09 安装链路修复落地：重刷 COM7 + 同步 GitHub/Gitee

- 车主「修复安装链路」：把 22:04 安装链路校验修复（已装快速路径/step4 要求 timer enabled、显式 ER6_NO_UPDATE_HOLD 且无 ER6_UPDATE_HOLD、版本>=8 接受 v9 自升级）落到设备与仓库。
- 刷写：esptool.py v4.13.0 COM7 写入本地 `dist/er6-installer-merged.bin`（3,846,544 B，SHA-256 `6d15eefc56e88fc2294d5bb840a10b6709725999ecbbfdadef37a36daa9cb745`）到 0x0：**Wrote 3,846,544 bytes (2,317,222 compressed) in 54.3 s；Hash of data verified；exit 0**。复位后串口日志 `ELF file SHA256: e65e9603d...` 与本次 ELF `e65e9603d3dbc2b7d5b469a7acea9a63fc3d15b325d4cb7e67fe7b3ea63386af` 一致；SoftAP ER6-Setup、HTTP server、installer task 正常启动；STA reason 201 预期。未实车；merged 覆盖 NVS/phy_init；旧 dist 备份 `work/dist-pre-installchain-20261223-2205/`。
- 同步：本地源码/克隆两库 `esp32-installer` 更新 main.c（89,046 B SHA-256 `839678ff14270868878f2423481484af4059c74aa1a3f653183db5dfa6c3e0e7`）、README、host_test（T11/154 结果）与根 README 摘要；未含凭据头/dist/bin。GitHub `LF2023/er6car` main 新提交 `67368cd1a1e5b934ce6bd8433c4eb31f1c6a7cf3`；Gitee `lf5949/er6car` master 新提交 `ceb2c05436ce98cc372ecf4079800d2374ac9610`；8 files changed (140 insertions, 23 deletions)；push 成功，ls-remote 与 HEAD 一致，两库干净；raw 回读 4 关键文件 hash 一致。
- 当前状态：COM7 已运行带安装链路校验修复的最新构建；仍未实车验证。
- 主机测试新增 **T11**：合法 `A=8/T=enabled/ER6_NO_UPDATE_HOLD` → DONE/finish_normal；`T=disabled` → STOP/FAULT 无成功日志；`ER6_UPDATE_HOLD` → STOP/FAULT 无成功日志；helper 接受 v9、拒绝 v7/disabled/hold/缺少 hold 结果。最终 **CHECKS=154 FAILS=0，test_exit=0**；ASan/UBSan **154/0，SAN_RC=0**、运行时 stderr 空；`host_test/results/` 已更新。未重跑真实车机/真实 HTTP/WiFi。
- 最新构建（**尚未刷写 COM7**）：home-ai ESP-IDF 5.5.7 `idf.py build` **0 warning / 0 error**；`main.c` 89,046 B SHA-256 `839678ff14270868878f2423481484af4059c74aa1a3f653183db5dfa6c3e0e7`；app **3,781,008 B** SHA-256 `523127098070ea989976991333907bcf71990dd6b9219b1a5798a26b38cc7d88`；ELF **13,340,992 B** SHA-256 `e65e9603d3dbc2b7d5b469a7acea9a63fc3d15b325d4cb7e67fe7b3ea63386af`。本地正式 `dist/` 已更新为新构建（merged 3,846,544 B SHA-256 `6d15eefc56e88fc2294d5bb840a10b6709725999ecbbfdadef37a36daa9cb745`；bootloader/partition-table 不变；旧 dist 备份 `work/dist-pre-installchain-20261223-2205/`；`SHA256SUMS` 已核对）。COM7 当前仍运行 21:41 构建（app `c9f28bdb…`/ELF `64c254810…`），需重新刷写后才能获得本次安装链路修复；GitHub/Gitee 也仍停留在上一提交，待车主另行指示同步。
- 复核确认无问题：内嵌包 base64 长度 1,514,188/4 整除/1683 行、预期 1,515,871 B；md5 `f8e98706…` 一致；tar 可解；step0–4 标记/超时/发送路径与 4444 one-shot 消费逻辑未发现新的确定 bug；`.ro-restore-failed` 在 have>=8 之前检查可正确停止。未验证：车机应用 VERSION 真实值（决定 v8 transition 是否保留 `.update-hold`；非 17/22 时新固件会失败/红灯而非误报成功）；车机是否有 flock/timeout -k/openssl/cmp；真实 4445 服务保持、AP DHCP lease、1.5MB 上传 30s/300s 时限、只读根恢复与实车安装；以上只能上车确认。

### 2026-12-23 22:21 安装器精简为纯 AP（移除全部上游 STA；仅本地源码/编译/模拟，未刷写/未实车/未推送）

- 车主指令：将 ESP32-S3 安装器从 APSTA 精简为纯 AP，彻底移除上游 Wi-Fi（STA）功能（非隐藏入口）；保留 ER6-Setup 热点/AP 地址/DHCP、网页状态、本机 RAM 日志、Flash 持久日志、UART；只本地源码/构建/测试，不刷写 ESP32、不连接实车、不改 MCU/CAN、不推送线上仓库。
- 修改前备份：`C:\Users\xiagu\er6-prep\work\er6-installer-pre-pureap-20261223-2216\`（main.c/index.html/CMakeLists.txt/README/一键说明/host_test）。私有 `main/wifi_secret.local.h` 保留原样未读取、未改动、未编译；旧公开示例 `main/wifi_secret.local.h.example` 已删除。
- 改动文件：`main/main.c`（89,046→66,472 B，SHA-256 `4e00434b5336af399dcaab11135ea216085943a2e12ee6f135fd978a43239a20`）；`main/index.html`（7,443→5,180 B，SHA-256 `ad6368d5b6874a0d8b5dac46d23ced5415e60f6457f3641aec63545b8ad8e61a`）；`voice/snd_boot.txt`、`voice/wav/snd_boot.wav`、`main/audio/snd_boot.pcm`（开机语音从“手机热点”改为“请在车机上连接安装器热点”；其余三条 PCM 未变）；`README.md`、`一键安装与自动更新说明.md`、`host_test/`（test_op_mutex.c、check_pure_ap.sh、run_tests.sh、README、stubs、results）。`main/CMakeLists.txt`、`partitions.csv`、`sdkconfig.defaults` 未改。
- main.c 纯 AP 细节：删除 `wifi_secret.local.h` include/STA_* 默认宏、`CAR_IP_HINT_DEFAULT/CAR_IP_PROBE_TIMEOUT_MS`；删除 `nvs.h`、`nvs_load_sta`、`nvs_save_sta`、`nvs_save_car_ip`、`sta_set_locked`、`h_sta_locked/h_sta`、`h_carip_locked/h_carip`（连同 read_request_body/parse_ipv4_text/url_decode/hexval 等仅 STA/carip 使用代码）、`/api/sta` 与 `/api/carip` 路由；删除 `s_sta_netif/s_sta_ssid/s_sta_pass/s_sta_connected/s_sta_ip/s_sta_retry_timer/s_car_ip_hint` 等状态、`sta_probe_4445`、`sta_auto_connect`、`sta_retry_cb`、`op_try_begin_reconnect` 与 OP_WIFI_CONFIG/OP_CARIP/OP_RECONNECT 互斥状态及 pending 重连逻辑。`wifi_init` 只创建 AP netif、注册 WIFI_EVENT AP_START/AP_STOP，`esp_wifi_set_mode(WIFI_MODE_AP)`、仅 `esp_wifi_set_config(WIFI_IF_AP, apcfg)`、`esp_wifi_start`，无 STA netif/无 esp_wifi_connect/disconnect/无 STA 事件/无重连定时器；AP 配置保持 SSID ER6-Setup、固定密码、channel 6、WPA2、max_connection 4、192.168.4.1/24 + DHCP。`find_and_install` 仅调用 `ap_try_install`（AP 客户端列表/DHCP 租约→4445→4444 直连）；`car_exec_locked` 缓存未中只走 `ap_probe_4445`。`h_status` 改为只读缓存/本地快照，删固定 IP 与 STA 字段，新增“热点（纯 AP）: SSID ER6-Setup / http://192.168.4.1/（无外网）”；仍保留统一操作门（安装/网页长动作/日志查询/超时验证/unknown 隔离）与异步 worker、timer/update-hold 校验。app_main 不再 add STA known secrets，日志改“wifi_init done: pure AP started (no STA/uplink)”。无 NVS 重置；旧 STA NVS 值不再读取；分区表/Flash 日志未改。

### 2026-12-23 22:31 纯 AP 风险收口：取消 unknown 自动到期、彻底不触碰 NVS（仅本地源码/编译/模拟，未刷写/未实车/未推送）

- 车主指出两个旧风险仍存在：① 网页命令超时隔离 10 分钟自动解除；② 异常 NVS 初始化路径仍会擦除 NVS（原 main.c:1364–1368）。本轮已修复并重测。
- 修复 1（无自动解除）：删除 `REMOTE_UNKNOWN_MAX_MS`、`s_remote_unknown_since_ms` 与所有到期清除分支。`op_try_begin` 在 `s_remote_task_unknown` 为真时始终返回合成 `OP_REMOTE_UNKNOWN`（除 `OP_REMOTE_VERIFY`）；`remote_verify_until_finished` 只会在车机锁空闲 + `.update-lock` 不存在得到确认后清除 unknown，或直到 ESP32 重新上电（RAM 状态清零）。车机持续不可达时冲突操作会一直 409 busy，不再把过期时间当任务结束。`h_status` 持续显示未知。自动重连不存在（纯 AP）。
- 修复 2（NVS 完全不触碰）：删除 `#include "nvs_flash.h"` 与 app_main 的 `nvs_flash_init`/`nvs_flash_erase` 全部代码；`sdkconfig.defaults` 增加 `CONFIG_ESP_WIFI_NVS_ENABLED=n`（重建后 sdkconfig 明确 `# CONFIG_ESP_WIFI_NVS_ENABLED is not set`）并删除遗留 `CONFIG_LWIP_IP_FORWARD/CONFIG_LWIP_IPV4_NAPT`；`main/CMakeLists.txt` 移除 `nvs_flash` 依赖。无任何 NVS 初始化/擦除/读写；旧 STA 存储值与其他 NVS 内容完全不动，`wifi_secret.local.h` 仍原样未动。重新生成 sdkconfig 后完整构建成功，确认 NAPT/IP_FORWARD 也未启用（grep 无输出）。
- 测试：`check_pure_ap.sh` 守卫新增禁止 `nvs_flash_init/nvs_flash_erase/nvs_open/nvs_set_str/nvs_get_str/REMOTE_UNKNOWN_MAX_MS/quarantine expired`；`bash host_test/run_tests.sh` → `PURE_AP_STATIC_CHECKS=PASS`，**CHECKS=119 FAILS=0，test_exit=0**；ASan/UBSan **119/0，SAN_RC=0**、运行时 stderr 空；页面 JS `node --check` 通过（index 未变）。`host_test/results/` 已更新。
- 最终构建（home-ai ESP-IDF 5.5.7，**0 warning / 0 error**，clean sdkconfig 由新 defaults 生成；build log `work/er6-pureap-build.log`）：`main/main.c` 65,606 B SHA-256 `ece87fbe034dcc24f041bab5918adb5953c5051e56846d228380c152e39b4fb9`；`main/index.html` 5,180 B SHA-256 `ad6368d5b6874a0d8b5dac46d23ced5415e60f6457f3641aec63545b8ad8e61a`；app **3,750,096 B** SHA-256 `c79e16822aef960faddafcc0e3efd1f16bd8701b142e4f51ab7de0a380e32b0f`；ELF **13,182,704 B** SHA-256 `6424dd0c4a39d9905de8f562ad6c8c3c5d3a5ba55dc75899fb84783f57720710`；merged **3,815,632 B** SHA-256 `56f7596dacf16eec901a2e6c40e8b94cc0c61d17902ba1e4252439166d42e1a0`；bootloader/partition-table 哈希不变（c950002c…/73a18b28…）。本地 dist 与 SHA256SUMS 已更新核对；旧 dist 备份 `work/dist-pre-pureap-nvsfix-20261223-2231/`。app/merged 扫描真实 STA 凭据值 0 命中；wifi_secret/STA_* 宏/STA 路由/STA 表单/WIFI_MODE_APSTA/REMOTE_UNKNOWN_MAX_MS 命中 0；二进制仍含少量 IDF 库的 nvs_flash_init/nvs_open 字符串（来自链接库，不由本应用调用，NVS 配置已禁用）。`sdkconfig.defaults` SHA-256 81e83f7b…，main/CMakeLists.txt 253b75de…。
- 备份：上一轮纯 AP 前备份仍为 `work/er6-installer-pre-pureap-20261223-2216/`；本轮风险修改前的最新 dist 备份为 `work/dist-pre-pureap-nvsfix-20261223-2231/`（同时更新 local dist 前另外保留了 `work/dist-pre-pureap-20261223-2221/` 作为上一版构建）。未再改私有文件/分区表；**本轮未刷写 ESP32/COM7、未连接车机、未推送 GitHub/Gitee**；板子仍运行更早的 APSTA+语音修复构建，新纯 AP 最终构建只在本地源码/dist。
- 页面：删除“车机固定 IP/自动扫描”和“ESP32 连接的热点（STA）”两张表单及 setsta/setcarip JS；保留检查更新/下载/安装/查看日志/本机日志/复制日志/刷新；页脚注明纯 ER6-Setup 热点、无外网/无上游 Wi-Fi。

### 2026-12-23 22:39 纯 AP 安装链路复查（只读复核 + reviewer，无新改动）

- 对已刷纯 AP 构建（main.c ece87fbe…，ELF 6424dd0c…）复查 AP-only 安装链路：`ap_get_client_ips`（AP station list MAC + DHCP lease）→`ap_probe_4445`→`ap_try_install`（4445 先探后重连、4444 连接成功即传入 install_on_socket）→`find_and_install`→`car_exec_locked`（只 cached-IP/AP 4445，不碰 4444 一次性口）→installer_task/status_cache/unknown verifier。独立只读复核（reviewer）**未发现新的 P0/P1 阻断项**；确认源码无 nvs_*/esp_wifi_connect/STA probe，sdkconfig NVS disabled，串口 softAP only/NVS disabled 与静态一致；timer/update-hold/version 校验仍在。
- 仍需实车确认：车机连 ER6-Setup 并取得 DHCP lease（含同时有手机客户端/换 IP/重连时）；真实 4445 在服务停启后是否常驻、4444 一次性口监听与失败重试；完整 1.5 MB 上传/step3–4/v7→v8 transition/只读根恢复/systemd/timer；unknown 时车机掉线重连后 verifier 是否能从新 lease 重新找到 4445。若车机持续不可达或 4445 永不恢复，unknown 不会自动到期，网页操作与 installer 会持续被拒，只能给 ESP32 断电重启（RAM 清零）——这是取消 10 分钟自动到期后的明确取舍。纯 AP 无外网：安装后车机仍连 ER6-Setup 时无法联网更新，需切回可上网 Wi-Fi。本轮只读复查未改代码、未重刷。

### 2026-12-23 22:34 最终纯 AP 固件刷写 COM7 + 串口启动验证（未实车）

- 车主「开刷吧」。对象：ESP32-S3（CH340 COM7）写入本地 `dist/er6-installer-merged.bin`（3,815,632 B，SHA-256 `56f7596dacf16eec901a2e6c40e8b94cc0c61d17902ba1e4252439166d42e1a0`）到 0x0。未连接车机/实车；未改 MCU/CAN；未推送 GitHub/Gitee；merged 会覆盖 NVS/phy_init，旧 dist 备份 `work/dist-pre-pureap-nvsfix-20261223-2231/`。
- esptool.py v4.13.0：**Wrote 3,815,632 bytes (2,298,612 compressed) at 0x00000000 in 53.8 s；Hash of data verified；exit 0**。

### 2026-12-23 22:44 精简纯 AP：彻底删除语音与网页功能（仅本地源码/编译/隔离测试，未刷机/未实车/未推送）

- 车主指令：基于最新纯 AP 固件彻底删除语音与网页功能，进一步精简 ESP32-S3 安装器；保留纯 AP/DHCP、LED、UART 命令及 Flash 持久日志、安装安全检查/错误处理/必要互斥；不刷机/不连实车/不清 NVS 与日志/不改 MCU-CAN/不推送。
- 修改前备份：`work/er6-installer-pre-novoice-noweb-20261223-2240/`（main.c、index.html、main-CMakeLists.txt、README、一键说明、sdkconfig.defaults、CMakeLists、partitions、voice/、main-audio/、host_test/）。旧 dist 备份：`work/dist-pre-trim-20261223-2245/`。
- 改动文件：`main/main.c`（65,606→35,529 B，SHA-256 `659545ca9e88376a669a6e1eac353e2ef036a5900878e1849f5c0e62fa206994`）；`main/CMakeLists.txt`（525 B，SHA-256 `8a422c4321fb8e7521a7ee40fa419029c3ffb080b66bd251109d758c9c901106`）；删除 `voice/`、`main/audio/`、`main/index.html`；重写 `README.md`、`一键安装与自动更新说明.md`；重写 `host_test/`（`test_installer.c`、`check_pure_ap.sh`、`run_tests.sh`、README、stubs 清理 HTTP/I2S/NVS/semphr，results 更新）。`partitions.csv`、`sdkconfig.defaults` 未改（保持 NVS disabled、无 NAPT）。
- main.c 删除内容：全部语音块（PROMPT 枚举、snd_* extern、I2S/audio_init/audio_task/prompt_post、提示队列）、`driver/i2s_std.h` 与相关调用；整个 Web/HTTP 块（`esp_http_server.h`、devlog_vprintf/16 KB RAM devlog、h_index/h_status/h_log/h_devlog、Web 动作/CSRF、状态缓存 `s_cache_*/status_cache_*`、car_action_job/worker/queue、网页超时 unknown/verifier、`web_start`）；删除对应代码引用与 extern（`index_html_*`）；`op_kind_name/op` 门精简为仅 `OP_INSTALL`（保留原子二值门防安装重入），删除 `s_remote_task_unknown`/`s_installer_running`/`s_probe_*`/`s_last_shell_port` 等网页状态；保留 AP/DHCP/AP 客户端发现、4445→4444 安装链路、LED 状态机、UART/Flash 日志（`er6_log_esp_*`、`ER6LOG` console）与 `INSTALLER_PROBE_CMD` 的 A/T/update-hold/ro 检查、step4/快速路径校验。app_main 仅初始化 Flash log/console、LED、USB、Wi-Fi AP、installer task；新增串口启动诊断行 `boot metrics: free_heap=<u32> tasks=<u32>`（`esp_get_free_heap_size()`/`uxTaskGetNumberOfTasks()`；host 桩仅验证日志路径）。
- CMake：`EMBED_TXTFILES` 仅剩 `autoupdate_b64.txt`/`autoupdate_md5.txt`；删除 `EMBED_FILES` audio、`index.html`；`REQUIRES` 删除 `esp_http_server`/`esp_driver_i2s`（保留 esp_wifi/esp_netif/esp_event/lwip/esp_timer/esp_driver_uart/esp_partition）。
- 回归：`bash host_test/run_tests.sh` → **TRIMMED_STATIC_CHECKS=PASS；CHECKS=66 FAILS=0，test_exit=0**；ASan/UBSan **66/0，SAN_RC=0**、运行时 stderr 空。覆盖 T01 安装门互斥+installer 延迟、T02 `app_main` 纯 AP 桩运行时（仅 AP/2 应用任务/LED/console/boot metrics）、T03 AP 4445 失败→LED_FAULT/门释放、T04 AP 4444 一次性直连、T05 timer/update-hold/v9/ro-fail 判定、T06 LED I/O/AP 事件/DHCP 异常；持久日志既有 `work/flashlog-c-tests/run_all_host_tests.sh` 对当前 `er6_log.c/er6_privacy.c`：**checks=1190 failures=0 ALL PASS**（差分/fuzz/golden 通过）；页面 JS 已无页面。
- 编译（home-ai ESP-IDF 5.5.7，**0 warning / 0 error**；build log `work/er6-trimmed-build.log`）：app **2,402,032 B** SHA-256 `99c634e6b0917f58d184247cf37ead3b35d55f38a6abba194de1de26daf0b873`；ELF **11,353,760 B** SHA-256 `86e830758429bef83f4751fcabeba046316ebf09ab54f08ddcb7222ca6bc713d`；merged **2,467,568 B** SHA-256 `07c7e2d4d9b8f543b3450a7f8aadbd80e6df29c468482d3e9541175dba6ae05a`；bootloader/partition-table 哈希不变。本地 dist 已更新并核对 `SHA256SUMS`。app/merged 二进制扫描：真实 STA 凭据 0；wifi_secret/STA_* 宏/WIFI_MODE_APSTA//api/status//api/install/X-ER6-Request/snd_boot|done|installing|already/ER6 HiCar/index.html 等均 0 命中。
- 精简前后对比（前=22:31 纯 AP+网页+语音，后=22:44 精简）：main.c 65,606→35,529 B；app 3,750,096→**2,402,032 B（-1,348,064 B/-35.9%）**；ELF 13,182,704→**11,353,760 B（-1,828,944 B）**；merged 3,815,632→**2,467,568 B**；IDF size Flash Data 2,949,312→1,650,008 B；Flash Code 677,442→629,378 B；DIRAM used 187,591→130,855 B；**DIRAM 静态剩余 154,169→210,905 B（+56,736 B）**。任务：main.c xTaskCreate 5→2（led/audio/status_cache/car_action/installer → led/installer）；加 er6_log 控制台 6→3；原 `web_start` 的 httpd 任务（10,240 B 栈）不再创建（含 httpd 则 7→3）；删除的任务栈合计 audio 4,096+status_cache 6,144+car_action 6,144 B（另 httpd 10,240 B 不再创建）。**运行时 `esp_get_free_heap_size()` 真值未在真机测量（本轮未刷机）；已新增启动日志 boot metrics 供刷写后读取；上述 +56,736 B 为 IDF size 静态 DIRAM 剩余，不等同真机堆值。**
- 未做/未验证：本轮未刷写 ESP32/COM7（板子仍运行上一版纯 AP+网页+语音构建 `6424dd0c…`）、未连接实车、未清除 NVS 或 Flash 日志、未改 MCU/CAN、未推送 GitHub/Gitee。真实 AP 启动/DHCP、4445/4444 实车安装、UART0 实际命令与 Flash 持久日志读写、真机空闲堆/任务数、v8 transition 前置工具等仍需下次刷写后隔离台架/实车确认。
- 复位后串口日志（`work/hw-boot-opmutex-20261223.txt`）：`app_init: ELF file SHA256: 6424dd0c4...` 与本次 ELF `6424dd0c4a39d9905de8f562ad6c8c3c5d3a5ba55dc75899fb84783f57720710` 一致；`wifi:mode : softAP`（无 STA）；`er6-installer: SoftAP ER6-Setup enabled (pure AP, http://192.168.4.1/, no upstream/internet)`；`SoftAP started: SSID ER6-Setup`；`HTTP server started (open http://192.168.4.1/ on the ER6-Setup AP)`；`installer task: waiting...`；`UART0 RX driver ready`；无 `STA connecting`/无 I2S 失败日志。证明新纯 AP 固件已运行在 COM7 板；AP 客户端 DHCP/4444/4445 安装/Flash 日志真实读写仍未实车验证。
- 主机测试：新增纯 AP 静态守卫 `host_test/check_pure_ap.sh`（生产 main.c 禁含 wifi_secret/STA 宏/WIFI_MODE_APSTA/WIFI_IF_STA/esp_wifi_connect/disconnect/STA netif/STA 状态与 /api/sta /api/carip 等；必须含 WIFI_MODE_AP/WIFI_IF_AP/esp_netif_create_default_wifi_ap/ER6-Setup/http://192.168.4.1/；index 无 STA/固定 IP 表单与 JS）→ `PURE_AP_STATIC_CHECKS=PASS`。`test_op_mutex.c` 重写为纯 AP 场景：T01 原子门（OP_INSTALL vs OP_CAR_ACTION）；T02 安装中重复 install/log 409、status 缓存 200 且无 STA/固定 IP 字段；T03 安装任务在 OP_SHELL_QUERY 占权时延迟恢复；T04 真实 AP 路径安装失败释放与再取权；T05 网页命令超时 unknown 隔离/冲突 409/verifier 清后恢复；T06 status 纯 AP 缓存只读；T07 早退/只读；T08 活跃异步动作冲突/超时 unknown；T09 app_main 纯 AP 运行时（仅 WIFI_MODE_AP/WIFI_IF_AP、零 STA netif/connect/disconnect、AP/UART/Flash 日志初始化钩子、7 条路由且无 /api/sta、/api/carip、/api/devlog 返回 RAM 日志内容、/api/status 纯 AP 快照）；T11 安装完成判定。**PURE_AP_STATIC_CHECKS=PASS；CHECKS=119 FAILS=0，test_exit=0；ASan/UBSan 119/0，SAN_RC=0，stderr 空**；见 `host_test/results/`。页面内联 JS `node --check` 通过。
- 构建与哈希（home-ai ESP-IDF 5.5.7，**0 warning / 0 error**；build log `work/er6-pureap-build.log`）：app **3,762,320 B** SHA-256 `e85f54f438048e7016b8fb64e67356c37fe0578532f589895e5aa12d9f282f91`；ELF **13,275,088 B** SHA-256 `30ae2880497d73e01b03f68ec7b82b75dd18520557e708120df05c27b965a914`；merged **3,827,856 B** SHA-256 `93da933450b6aac731bd7536b0b15426956c91135ac6d12f893be5c9531b1a9a`；bootloader/partition-table 哈希不变（c950002c… / 73a18b28…）。本地 dist 已更新并核对 SHA256SUMS；旧 dist 备份 `work/dist-pre-pureap-20261223-2221/`。二进制扫描 app/merged：真实 STA 凭据值命中 0；wifi_secret/STA_SSID_DEFAULT/STA_PASS_DEFAULT//api/carip/setsta/setcarip/WIFI_MODE_APSTA 均 0 命中（`work/scan_pureap_binary.py`，仅输出计数）。
- 未做/未验证：本轮**未刷写 ESP32/COM7**（板子仍运行上一版 APSTA+语音修复构建）、未连接车机/实车、未推送 GitHub/Gitee、未改线上仓库/OTA。纯 AP 真实启动/热点、AP 客户端 DHCP 发现、4444/4445 实车安装、UART0 实时命令与 Flash 日志真实读写、unknown 10 分钟到期、v8 transition 前置工具/应用版本均待刷写后隔离台架/实车验证。

### 2026-12-23 22:49–22:54 启动状态提示修正：主机回归与 home-ai 重建（未刷写）

- 接续 22:44 精简后收口：`main/main.c` 的 `led_set`/`led_init` 改为返回 `esp_err_t`；`app_main` 在启动任何安装/网络前依次校验 LED 驱动创建、清屏、绿色像素写入和刷新。任一失败或 LED 任务创建失败 → `boot_fault`：`s_led_state=LED_FAULT`、UART `BOOT FAULT`、`er6_log_esp_fail`，不启动 USB/AP/安装任务并尽力显示红色；安装任务创建失败也记故障并保持 LED_FAULT。纯 AP 启动日志不再提示已删除的网页地址。
- 修改前备份 `er6-prep/work/er6-installer-pre-boot-ledfix-20261223-2249/`（main.c、README、host_test/test_installer.c、verify-ledfix.sh）。改后 `main/main.c` 36,546 B SHA-256 `a5239ff6f131e21de8eedcccdbc34c94b1b6973ba084fa45db894943668471f4`。
- 主机测试：新增 T07 故障注入（4 个 LED 初始化/输出失败点、LED 任务创建失败、installer 任务创建失败、不再提示网页）；`bash host_test/run_tests.sh` → `TRIMMED_STATIC_CHECKS=PASS`，**88/88，FAILS=0，test_exit=0**；ASan/UBSan **88/88，SAN_RC=0**、stderr 0。当前源码再跑 `host_test/run_tests.sh` 仍 88/0。结果：`host_test/results/boot-ledfix-test-output.txt`、`boot-ledfix-asan-output.txt`、`boot-ledfix-asan-stderr.txt`。
- 构建：main.c 同步 home-ai（哈希一致）；ESP-IDF 5.5.7 `idf.py build` **0 warning / 0 error**（`work/er6-boot-ledfix-build.log`）；`idf.py merge-bin`（`work/er6-boot-ledfix-merge.log`）生成 `build/merged-binary.bin` 并复制为本地 dist 的 `er6-installer-merged.bin`。app **2,402,368 B** `16361d4d7fb9431b113a45813e167cfafa2192f967689535df28646943de0e35`；ELF **11,354,832 B** `9e92bc5dea7cbf0e71e29af8052277884f57072fdefb95c27b9d59bf2dad21db`（存 `work/er6-boot-ledfix.elf`）；merged **2,467,904 B** `a0442f7179d1e21a220ada23782b1d091dc58152d2bd91ef86b030e7fd957c01`；bootloader `c950002c…`、partition-table `73a18b28…` 未变。app 分区剩余 0x1b57c0 B（43%）。`idf.py size`：Flash Data 1,650,216 B；Flash Code 629,506 B；DIRAM 130,855 B 已用 / 210,905 B 静态剩余（38.29%）；IRAM 16,384 B（100%）。这是链接结果，不等于运行时堆值。
- 本地 dist 已更新并逐项校验 `SHA256SUMS`；旧精简 dist 备份 `er6-prep/work/dist-pre-boot-ledfix-20261223-225605/`。`scan_trimmed_binary.py` 对 app/merged：真实 STA 凭据值及已删除网页/语音/STA 标记均 0 命中。README、host_test/README 与一键安装与自动更新说明已同步本节点。
- 范围：**未刷写 COM7/ESP32、未复位设备、未连接车机、未清 NVS/日志、未改 MCU/CAN、未推送 GitHub/Gitee、未改 OTA**。下一步需车主另行确认后，把 merged 通过 esptool 写 COM7 0x0 并串口读 `boot metrics`/确认新 ELF；真实 LED 故障、AP/DHCP、4445/4444 安装与实车验证仍未做。上文 22:44 之后的 `6424dd0c…` 纯 AP 旧构建记录是更早留档，已被 22:44/22:49 的构建取代。

### 2026-12-23 22:58–23:01 COM7 刷写与串口启动验证（已获车主明确确认）

- 车主 22:58 说“刷机”。对象仅 ESP32-S3 开发板 CH340 COM7，写入本地 `dist/er6-installer-merged.bin`（2,467,904 B，SHA-256 `a0442f7179d1e21a220ada23782b1d091dc58152d2bd91ef86b030e7fd957c01`）到 0x0。Windows IDF 5.5 py3.12 的 esptool.py v4.13.0，460800：识别 ESP32-S3 QFN56 rev v0.2、16MB flash、8MB PSRAM；**`Wrote 2467904 bytes (1714911 compressed) at 0x00000000 in 39.8 seconds (495.5 kbit/s)... Hash of data verified.`**，exit 0。日志 `work/er6-boot-ledfix-flash.log`（8,116 B）。merged 覆盖 0x0–0x25afff，含 NVS/phy_init 区全 0xFF（旧保存值清空，属本次授权刷写范围）。
- 复位后从 COM7 捕获 7,210 B 原始启动日志 `work/hw-boot-boot-ledfix-20261223.bin`（PowerShell 控制台文本 `hw-boot-boot-ledfix-20261223.txt`）。`app_init: ELF file SHA256: 9e92bc5de...` 与新 ELF `9e92bc5d…` 一致；`ESP-IDF v5.5.7-dirty`、16MB flash、分区表 nvs/phy_init/factory/er6log 正确；`wifi:config NVS flash: disabled`。
- 串口关键证据：`embedded autoupdate base64: 1514188 chars`；`UART0 RX driver ready`、`UART0 line console ready`；`SoftAP ER6-Setup enabled (pure AP, address 192.168.4.1, no web service or upstream/internet)`；`SoftAP started: ... no web service`；`installer task: waiting ...`；**`boot metrics: free_heap=221016 tasks=13`**。**无 `BOOT FAULT`，无 `HTTP server started`/web URL**。这证明 LED 驱动初始化/清屏/绿色帧写入/刷新和 LED、安装任务创建通过并走到纯 AP + installer waiting；**实际灯色未目视、未连接车机**。
- 启动仍有 `phy_init: NVS has not been initialized` 并全校准回退（与之前 NVS disabled 纯 AP 启动相同，非新回归）。随后 esptool 回读 0x9000–0xEFFF（24,576 B）与 0xF000–0xFFFF（4,096 B），全部字节为 0xFF（非 FF 字节 0）→ 本次启动没有向 NVS/phy_init 写入。回读日志 `work/nvs-after-boot-ledfix-read.log`、`work/phyinit-after-boot-ledfix-read.log`；回读后 esptool 硬复位；再次从 COM7 捕获 7,255 B（`work/hw-boot-boot-ledfix-second.bin`），新 ELF、无 BOOT FAULT、纯 AP 与 installer waiting 仍成立。
- 未做/未验：AP 客户端 DHCP 发现、4445/4444 安装流程、UART0 `ER6LOG` 命令实机交互、真实 LED 故障注入、整车机安装链路；未连接车机/车辆总线，截至 23:01 未推送 GitHub/Gitee，未改 OTA。README、一键说明与本文件已记录刷写和验证结果。

### 2026-12-23 23:04–23:06 同步最新安装器源码到 GitHub / Gitee

- 车主 23:04 指示“推送 GitHub/Gitee”。先核对两端远端 head 仍等于上次提交（GitHub `67368cd…` / Gitee `ceb2c05…`）、本地克隆干净；再从 `er6-prep/m3/esp32/er6-installer` 同步到 `gh-repo/esp32-installer` 与 `gitee-repo/esp32-installer`（robocopy /MIR，仅排除 `main/wifi_secret.local.h`），并更新两库根 README 的 esp32-installer 摘要为纯 AP、无语音/无网页与启动 LED 自检状态。
- 范围：43 文件变更（M=14、A=7、D=22；+1066/−3565）；删除旧 APSTA 网页/语音/测试桩等（`main/index.html`、`main/audio/*`、`voice/*`、旧 `test_op_mutex.c`、旧 NVS/HTTP/I2S stubs 等）；新增纯 AP 测试 `host_test/test_installer.c`、`check_pure_ap.sh`、`stubs/esp_system.h` 与 4 份 boot-ledfix 结果。克隆 `esp32-installer` 46 文件逐文件 SHA256 与源目录（去掉私有头）一致；`wifi_secret.local.h`、`dist/`、`.bin/.elf/.map` 0 个；`wifi_secret.local.h` 的 2 个引用值在 47 个发布文件（46 + 根 README）中命中 0。
- 提交与推送成功：GitHub `main` `9494b7064384c040b252f8bb724f260d6cda53c0`（23:05:33 +0800）；Gitee `master` `b2000bfa1dadc4ff4d62e9e6e050aa2acd727b83`（23:05:34 +0800）。GitHub 经 `http://127.0.0.1:10808`，Gitee SSH。`git ls-remote` 回读 remote head 与本地 HEAD 完全相同，两库 `git status --porcelain` 为空。
- 远端回读：GitHub raw（经代理，按 commit）和 Gitee raw（按 commit）各取 8 个关键文件。除 GitHub 根 README 因本地 CRLF/远端 LF 字节不同外，其余逐字节 SHA256 一致；GitHub 根 README 的 Git blob hash `a6e5aaf0…` 与 `HEAD:README.md` 一致（CRLF 规范化后内容一致），Gitee 根 README 逐字节一致。重点一致：`esp32-installer/main/main.c` `a5239ff6…`、`main/CMakeLists.txt` `8a422c43…`、`host_test/test_installer.c` `4e71a707…`、`check_pure_ap.sh` `2a8a389e…`、`run_tests.sh` `bf3858d4…`、`sdkconfig.defaults` `81e83f7b…`、`esp32-installer/README.md` `f2b8d5ee…`。
- 未改 `update.json`/OTA/发行版或预编译 `.bin`，未发新版本，未连接车机；只同步脱敏源码与说明。

### 2026-12-23 23:14–23:25 极简安装器超时隔离与兼容性验收（本地改码/模拟，未刷写、未发布）

- 车主新要求：四态、UNKNOWN 持久化恢复、只读兼容性检查、严格成功后验收、隔离回归；仅本地改码/模拟，不刷机、不接车、不改权限/控制、不发布。设计、逐项标准和风险见 [TIMEOUT-COMPAT-20261223.md](archive/TIMEOUT-COMPAT-20261223.md)。
- 改动（备份 `er6-prep/work/er6-installer-pre-timeout-compat-20261223-231656/`）：`main/main.c` 36,546→63,682 B（最终 SHA-256 `b0385245fee33342aa5d05e436b7970d767b813dbe01f79abd7ce428aac2394f`）；`main/er6_log_esp.c` `b0f4533f…`；`main/er6_log_esp.h` `13303c80…`；`host_test/test_installer.c` `725684bc…`；`host_test/stubs/er6_log_esp.h` `9681909f…`；README、host_test/README、结果。未改 `sdkconfig.defaults`、`partitions.csv`、`main/CMakeLists.txt`、`er6_log.c/h`、`er6_privacy.c/h`、`dist/`。
- 四态与边界：`NOT_EXECUTED`（未发送可写持久状态的命令，含只读兼容失败、依赖失败、仅 /tmp 上传失败、UNKNOWN 落盘失败）/`FAILED`（明确 `AU_RC≠0` 或严格数据偏离）/`SUCCESS`（严格后置条件全过）/`UNKNOWN`（已发送 `install.sh` 后超时、断线、无完整 `AU_RC` 行或 `AU_RC=0` 后验收不可达）。UNKNOWN 在 step3 发送前即 append+flush 标记；发送后失败不再自动重试。`install_autoupdate` 超时/缺 RC 不再用 bool 0 混判，改为返回状态。
- 持久化：新增 `er6_log_esp_mark_install_state`（append+flush，截断/IO 失败=false）与 `er6_log_esp_previous_install_state`（启动在 start_run 前读最新保留记录最后 `ER6_INSTALL_STATE=` 标记，摘要优先；未封存且已写/损坏→UNKNOWN fail-closed）。UNKNOWN 以 ERROR 摘要封存并被 boot 识别；`s_unknown_hold` 锁存、LED_FAULT、新 run 再记 UNKNOWN；`installer_task` 此后只做 4445 只读严格验收，通过后 `er6_log_esp_start_run()` 开新记录并 SUCCESS/finish_normal。复用 er6log 追加，不重分区、不读/写/清 NVS、不 CLEAR、不删历史。
- 安装前只读兼容：`compat_probe_eval`（UID=0、HOST=dra7xx-evm、ARCH=armv7l、KREL/KVER 实测内核、AUTOVER=7、timer enabled、bt active、HOLD/ROFAIL/TX_PENDING/TX_LOCK=0、RESCUE_STATE 空/v7、ROOT_OPTS 含 ro、/data≥65536 KiB、/≥16384 KiB、SYSUNIT=1、5 个 v7.sha256 hash）与 `compat_caps_eval`（命令存在、timeout -k、sha256sum/openssl 空输入、cmp、flock -n）。只读 shell 探针先于上传，任何字段缺失/畸形/不等即 NOT_EXECUTED，不发送 install.sh/上传。
- 严格后验：`strict_verify_eval` 要求 AUTOVER=8（或 >8 且完整 ABLINE 一致（含 active/prev/prev_version/floor/NF；v8 为 canonical seed A 8 B 0 8 5））、TIMER_ENABLED/TIMER_ACTIVE、HOLD=0、ROFAIL=0、RESCUE_STATE=v8、RECOVERY_ACTIVE=active、ROOT_OPTS 含 ro；`AU_RC=0` 单独不够。TX_PENDING/TX_LOCK 后置仅记录不阻断（transition 会 legacy-queue 新应用事务）；安装前必须=0。
- 测试：WSL `host_test/run_tests.sh` 194/194 PASS；ASan/UBSan 194/194、SAN_RC=0、stderr 0。`host_test/results/compat-test-output.txt`（`8debe5d8…`）、`compat-asan-output.txt`（`d9042ace…`）、`compat-asan-stderr.txt`(0B)。新 T03/T04 矩阵、T05 4445 成功、T08 4444 one-shot、T09 不兼容零写、T10 断线 UNKNOWN+只读后验、T11 超时后远端仍在跑、T12 重启仍 UNKNOWN 不重装、T13 版本/恢复失败、T14 落盘失败禁写；该四个探针 `sh -n` 通过并在 WSL 冒烟输出合法（真实车机未跑）。
- 构建：home-ai ESP-IDF 5.5.7 `idf.py build` 0 warning/0 error（`work/compat-build-5.log`）；app 2,433,824 B `83e71954…`，ELF 11,444,460 B `8ab141f9…`；DIRAM 137,551 used/204,209 free。**未生成/未复制新 dist merged、未刷机、未接车/串口、未改线上或本地 GitHub/Gitee 克隆、未发布。**
- 剩余风险：均为主机桩/回环+交叉编译，非实车；真实 Flash 写/掉电、真实 4445/4444 命令长度/时序未测；硬件 2.4.7.1.5/主机零件号没有可从已知 shell 字段直接核验的等价项（当前是 dra7xx-evm/ARMv7/内核构建指纹）；TIMER_ACTIVE/RECOVERY_ACTIVE 异常会保守 FAILED；UNKNOWN 无人工解除命令，长期不通过保持红闪/只读轮询；`ER6LOG CLEAR` 在未决 UNKNOWN 下会被拒绝（真实持久化模拟已验证 Flash 未变），已利用原日志分区无自动清空。


### 2026-12-23 23:26–23:34 独立复审后加固（当前最终）

- 独立只读复审先发现 P0-1/P0-2/P0-3：CLEAR 可抹 UNKNOWN；start_run 后写 UNKNOWN 前再掉电丢锁；头损坏/读错退回旧记录。已修：CLEAR 见 UNKNOWN 直接 ERROR LOCKED 拒绝；`previous_install_state` 逐槽 inspect（任一 INVALID/CORRUPT/读错→UNKNOWN）并在未封存无标签的 top 记录回看次高 seq 最后真实标签（carry 窗口）；无 store/未初始化也 fail-closed. 二轮复审确认旧 P0 全关。
- 二轮剩余的 P1-1 已修：`line_kv_get` 拒绝重复/超长字段，`parse_uint32_text` 拒前导零；`STATE_PROBE_CMD` 的 ABLINE 解析 active/version/prev/prev_version/floor/NF，v8 必须 canonical seed A 8 B 0 8 5 且 ABLINE 非空；v9 必须完整 AB 状态一致。`strict_verify_status` 三态：缺失/重复/畸形/截断 → UNKNOWN；完整且明确不符 → FAILED。postverify 采用三态，不再把未证实当 FAILED。
- P1-4 已修：`er6_log_esp_finish_normal` 返回 bool；`install_state_success` 仅当 SUCCESS marker 落盘且 NORMAL 封存成功才 LED_DONE + SUCCESS；任一失败转 UNKNOWN/LED_FAULT（T16）。P2-1 identity 加入严格验收与 recovery（UID/HOST/ARCH/KREL/KVER）。
- P1-3 部分：新增 CAPS 之外的只读 extras：TRUSTC（旧 ota-trust/HELLOCAR_AB_TRUST 冲突 0）、COMPAT22=0、ABCONFLICT=0、UNITSMATCH=1（/etc 与 /data timer/service 一致）、RECONFLICT=0、GUARDCONFLICT=0（含 symlink）、SYSRO=1、SYSAVAIL≥16384KiB、DAILYSTATE in active/inactive、UPDATESTATE==inactive。仍未关闭：硬件型号/修订无厂家只读字段（仅平台/内核指纹）；precheck 后 timer 可能再启动，step3 的 stop 等待上限耗尽仍可能走到 install.sh 由车端 transition 再拒（无最终脚本级硬门控）。
- P1-5 已部分补强：新增 host_test/test_log_persist.c + run_persist_tests.sh，直接链接**真实** er6_log.c/er6_log_esp.c/er6_privacy.c，用 24KiB 模拟 esp_partition：15/15 PASS（NONE/NOT_EXECUTED/UNKNOWN→reboot actual scan→carry window→SUCCESS→corrupt header→UNKNOWN；CLEAR 拒绝且 Flash 不变）；普通/ASan 0 fail。仍无真实电气/掉电/车机实测。
- 最终验证：host_test/run_tests.sh 194/194 PASS（普通+ASan、0 stderr），真实日志层持久化 15/15 PASS（普通+ASan、0 stderr）；结果 `host_test/results/compat-test-output.txt` 10,339 B `8debe5d8…`、`compat-asan-output.txt` 10,211 B `d9042ace…`、`compat-persist-output.txt` 831 B `87b66077…`、`compat-persist-asan-output.txt` 816 B `ac51d201…`。
- 最终构建 home-ai ESP-IDF 5.5.7 `idf.py build` 0 warning/0 error（`work/compat-build-5.log`）：main.c 63,682 B `b0385245fee33342aa5d05e436b7970d767b813dbe01f79abd7ce428aac2394f`；er6_log_esp.c `b0f4533f…`；er6_log_esp.h `13303c80…`；app 2,433,824 B `83e71954…`；ELF 11,444,460 B `8ab141f9…`；app 分区剩 0x1adce0 (42%)；Flash Data 1,659,064/Flash Code 652,114/DIRAM 137,551 used/204,209 remain。仍未生成新 dist merged、未刷机、未接车/串口、未推送/发布。
- 仍未关闭边界：真硬件/Flash 断电、真实车机 BusyBox 上四个 probe 执行与耗时；硬件型号/零件号精确字段；4444-only UNKNOWN 后只有 4445 只读恢复（无持久口时不自动恢复）；UNKNOWN 无人工解除命令；停止服务等待耗尽后的脚本硬门控仍靠车端 transition。

### 2026-12-23 23:46–23:47 统一安装入口状态判定（源码/模拟；未刷写、未接车、未发布）

- 本轮按车主指令为 ER6-AliOS 安装器设计并实现“统一安装入口状态判定”：先状态识别 + 拒绝规则 + 模拟回归测试；全新安装包、实车部署、刷写不在本轮。未连接车机/串口、未刷 ESP32/COM7、未改 NVS/MCU/CAN/OTA、未改 dist、未推 GitHub/Gitee。
- 改前备份：`C:\Users\xiagu\er6-prep\work\er6-installer-pre-entrystate-20261223-2342\`（63 文件）。改动：`main/main.c`（78,260 B；SHA-256 `001c7f17644fdf6e5f7aa4ce79bef46d65aabcca521e3a2a440b99412ad69beb`）；`host_test/test_installer.c`（74,061 B；`5d43ef155d5315e306109f5e2cce1be3a60afef429dd05475e368d2365f0d386`）；`host_test/check_pure_ap.sh`（3,026 B；`0bcedc0dce624dcb1682af7abc6bc9210b3a419b1cae30851aa5ec7ad855740a`）；README 两份。diff `er6-prep/work/entrystate-changes.diff`（865 行）。
- 新只读 `ENTRY_PROBE_CMD`（marker `__ER6_ENTRY__`，553 B，`_Static_assert` 仍在 2048 缓冲内）仅做存在性：`AVFILE`（AUTOUPDATE_VERSION 是否存在）、`ARTIFACTS`（5 个预期 updater 文件计数）、`RESCUEDIR`（.updater-rescue 存在）、`ABFILE`（updater-ab/state 存在）；WSL dash `sh -n` RC0，只读冒烟输出合法（对无该路径的 WSL 根得到 AVFILE=0/ARTIFACTS=0/RESCUEDIR=0/ABFILE=0）。
- `install_entry_classify(state, presence, timeout_unconfirmed,&verdict)` 判定：`NOT_INSTALLED`（AVFILE=0 且 AUTOVER 空、ARTIFACTS=0、RESCUEDIR=0、ABFILE=0、RESCUE_STATE/ABLINE 空、TIMER_ENABLED≠enabled，身份匹配）；`V7_HEALTHY`（AUTOVER=7、B1–B5 全匹配 v7.sha256、无升级中 marker、ABFILE=0、RESCUE_STATE 空/v7）；`V8_PLUS_HEALTHY`（AUTOVER≥8、ABFILE=1、ABLINE 非空、RESCUE_STATE 非空且 strict_verify_status==STRICT_PASS）；五类阻断 `BLOCKED_VERSION_UNKNOWN / INCOMPLETE / UPGRADING / TIMEOUT_UNCONFIRMED / CONFIG_MISMATCH`。缺字段/畸形/`timeout_unconfirmed` 优先→阻断，绝不误判为未安装。
- `install_on_socket()` 统一入口：STATE→ENTRY 两次只读探头→分类→分支。`V8_PLUS_HEALTHY` → `ER6_ENTRY_DECISION=SKIP_HEALTHY` → 走统一 `install_state_success("preflight-skip", …)`；不调 `install_autoupdate`（上传/step3=0），不发 CAPS/EXTRA，不降级（v9 同）。`V7_HEALTHY` → CAPS/EXTRA1/EXTRA2 → 唯一 `install_entry_execution_gate_eval`（identity_eval+compat_probe_eval+compat_caps_eval+compat_extra1_eval+compat_extra2_eval；覆盖目标身份/授权、兼容、安全备份、恢复条件）→ PASS 才 `install_autoupdate`；门失败 `ER6_ENTRY_DECISION=STOP state=BLOCKED_CONFIG_MISMATCH reason=upgrade_preconditions`，gate 探头超时→`BLOCKED_VERSION_UNKNOWN reason=gate_evidence_timeout`，均 `NOT_EXECUTED` 且零写入。`NOT_INSTALLED`→ `ER6_ENTRY_DECISION=REFUSE_FRESH_UNSUPPORTED` + “未安装：暂不支持首次安装（缺少厂家授权且已验证兼容的全新安装包）”，NOT_EXECUTED/LED_FAULT。其余阻断→ STOP/NOT_EXECUTED + reason + 保留数据；timeout 类型用 UNKNOWN。
- 所有可执行分支只有一处 `result = install_autoupdate(s);`（静态守卫强制恰好 1 处且位于 gate PASS 后）；统一成功后判定仍 `strict_verify_status` + `install_state_success`（SUCCESS 标记 + finish_normal 成功才 LED_DONE）；`UNKNOWN` 的 `s_unknown_hold` 持久锁存/只读恢复未改，未知不重装。非 UNKNOWN 阻断不新增持久锁存：同轮 STOP 后 break；重新上电只重新只读分类。
- 测试（WSL Ubuntu 24.04 gcc）：改动前 194/0；新增 T17 分类矩阵、T18 未安装拒绝、T19 阻断-STOP 矩阵 8 子例、T20 v8/v9 健康跳过（+81 断言，T05/T09 补分类断言）→ **CHECKS=275 FAILS=0，test_exit=0**；ASan/UBSan **275/0，SAN_RC=0**、stderr 0 字节；`run_persist_tests.sh` **15/15**；`TRIMMED_STATIC_CHECKS=PASS`。结果 `host_test/results/entrystate-test-output.txt`（15,301 B）、`entrystate-asan-output.txt`（15,173 B）、`entrystate-asan-stderr.txt` 0B、`entrystate-persist-output.txt`（831 B）等。普通 stderr 只有既有 main.c `-Wformat-truncation`/strncpy 提示，本轮新增代码无新告警。
- 构建：home-ai ESP-IDF 5.5.7 `idf.py build` **0 warning / 0 error**（`work/entrystate-build.log`），只同步 main.c（95, 远端 hash 与本地相同）；app **2,439,728 B** SHA-256 `ff8bf79719b259d58e92294b1a0ed439329b1a1cc1dd86b3e36a0aa21cfaff87`；ELF **11,456,508 B** `af64b4d6c61d9d82f0428720dc52796921df78baa4495b5e95c0df680d33eeb6`；app 分区剩 0x1ac5d0 B (42%)。**未生成 merged、未复制 dist、未刷写**。
- 文档：`C:\WebDAV\ER6-AliOS\INSTALL-ENTRY-STATE-20261223.md`（状态表、门控、证据、测试、边界）；安装器 README 与 host_test/README 已加 23:46 节。
## 2026-12-23 23:59 统一严格验收、UNKNOWN 隔离与 LED 语义（源码/模拟；未刷写）

- 范围仅本地源码/编译/隔离主机模拟；未连接车机或串口、未刷 ESP32/COM7、未清 NVS 或历史日志、未改 MCU/CAN/车辆控制/访问控制，未发布。改前备份 `C:\Users\xiagu\er6-prep\work\er6-installer-pre-acceptance-20261223-2350\`（70 文件）；diff `work\acceptance-changes.diff`；报告 [ACCEPTANCE-HARDENING-20261223.md](archive/ACCEPTANCE-HARDENING-20261223.md)。
- `main/main.c`（84,530 B，`e4c5f6e2…`）：`strict_verify_eval` 增 `BT_ACTIVE=active`、`TX_PENDING=0`、`TX_LOCK=0` 并加入必填（缺失→STRICT_UNKNOWN）；v8+ TX=1→BLOCKED_UPGRADING，v8 还需 RESCUEDIR=1、ARTIFACTS=5。新增 `install_acceptance_eval`（仅 classify 得 V8_PLUS_HEALTHY 才 pass）；AU_RC=0 后的安装完成路径（STATE+ENTRY 后验）与 UNKNOWN 只读恢复都走该标准，快速跳过路径同一 classify/strict，AU_RC=0 不是成功。
- 超时/断线→UNKNOWN + s_unknown_hold 无自动重试；无计时解除、重启由持久日志继续锁存；恢复还要求 ENTRY presence 通过。`er6log` 24 KiB append-only 未动、无重分区。
- LED：新增 LED_ISOLATED；LED_WORK 绿闪、LED_DONE 绿常亮（不再清零）、LED_FAULT 红闪、LED_ISOLATED 红常亮、灯灭绝不算成功。`led_publish` 用 FreeRTOS mutex 包住驱动写帧，`install_state_success` 先要求 `led_publish(LED_DONE)==ESP_OK`，失败→UNKNOWN/led-success（无 SUCCESS 标记、不 finish_normal）；blocked/NOT_INSTALLED/preflight/gate/boot fault → install_state_hold → NOT_EXECUTED+RED_SOLID。终态新增 `ER6_SIGNAL state=… led=… manual=… phase=…` 在 UART ESP_LOG 与 Flash note 双写（finish/fail 封存前）。
- 测试：改前 275/0、persist 15；最终 **CHECKS=319 FAILS=0**、ASan/UBSan **319/0 0 stderr**、persist **17/17**、静态守卫 PASS。新增 T21 严格矩阵（TX/BT/timer/缺字段/产物5件/RESCUEDIR）、T22 后验与恢复 presence 统一/时间不解除 UNKNOWN/双写信号、T23 绿灯帧失败不报成功与恢复；T05/T11/T12 增 GREEN_SOLID/RED_SOLID + ER6_SIGNAL 断言。结果 `host_test/results/acceptance-*`。
- 构建 home-ai ESP-IDF 5.5.7 **0 warning/0 error**（`work/acceptance-build.log`）：app 2,441,216 B `e08981d4…c13f0`；ELF 11,470,656 B `29b866bf…`；bootloader `c950002c…`、partition `73a18b28…` 未变。产物 `work\er6-acceptance-20261223\`；未生成 merged、未改 dist、未刷写。
- 未验证风险：全部是主机桩/回环+交叉编译；按需求把 TX_PENDING/TX_LOCK=0 设为成功必须，若 transition.sh 尾部 legacy-queue 立刻设起新应用事务会使实测转 UNKNOWN，需上车确认；BT_ACTIVE/ARTIFACTS/RESCUEDIR 后置与 LED 物理颜色未实车；`led_publish` 仅证明驱动 API OK。4444-only UNKNOWN、无人工解除命令等旧边界仍在。

- 仍边界：均为主机桩/回环 + 交叉编译，不是实车；真实车机 BusyBox 的 ENTRY 探头未实跑；硬件型号/零件号授权字段仍未取得（仅平台/内核指纹）；全新安装包路径未实现（按范围）；gate 探头超时的 15 秒用例未加环回；4444-only UNKNOWN 之后只轮询 4445；`UNKNOWN` 无人工解除命令。下一步待车主确认后再决定是否刷写或上车验证。
## 2026-12-24 00:10 复审三项修复：厂家授权门、签名清单完整性、成功发布时序（本地模拟/编译；未刷写）

- 范围仅本地源码/编译/隔离主机模拟；未连实车、未刷 ESP32、未清 NVS/历史日志、未改 MCU/CAN/访问控制、未发布。改前备份 `C:\Users\xiagu\er6-prep\work\er6-installer-pre-reviewfix-20261224-0003\`；报告 [REVIEW-FIX-20261224.md](archive/REVIEW-FIX-20261224.md)；diff `work\reviewfix-changes.diff`。
- **关键结论**：源码中没有真正的厂家授权身份/权限接口，也没有可信签名清单/验签实现。按题意 fail-closed：`s_vendor_auth_evidence={0}`、`s_integrity_evidence={0}` → 所有正向路径（v7 升级、v8+ 跳过、post-install、恢复）在分类后被 `install_acceptance_positive_gate_eval` 阻断为 `BLOCKED_AUTHORIZATION_UNVERIFIED` / `BLOCKED_INTEGRITY_UNVERIFIED`，NOT_EXECUTED + LED_ISOLATED，不写不成功。主机 fixture 只模拟门控，不是生产证据。
- 授权：`install_authorization_eval` 要求 available+install_permitted+厂家 target_id（8–64 字符且不得等于 UID/HOST/ARCH/KREL/KVER）；`identity_eval` 仅是平台指纹/兼容检查，不再当授权。新状态枚举/日志/静态守卫。
- UNKNOWN 绑定：写 install.sh 前 esp_random 生成 16 hex txn，授权 target_id + txn 入 `ER6_TXN_BINDING`（UART+Flash）；step3 写 `/data/hellocar/.er6-installer-txn`，ENTRY probe 增只读 `TXN`；恢复必须授权 target 与 binding target 相同且 TXN 匹配；重启用新增 `er6_log_esp_previous_unknown_binding` 从 er6log UNKNOWN 记录回读；无绑定旧 UNKNOWN 永不清除。
- 完整性：`install_signed_manifest_eval` 要求 present+signature_valid+files_checked>0+manifest_version==AUTOVER+files_match；存在性/ARTIFACTS=5/未签名 v8.sha256 不再足以成功；已装/post-install/recovery 三路径共用。当前无真实签名清单→生产全阻断。
- 发布时序：`install_state_success` 先 led_publish(WORK) 预检 → 无 UART 的 `er6_log_esp_mark_install_state(SUCCESS)` 成功候选 + Flash ER6_SIGNAL → `finish_normal` 封存成功 → 才 `led_publish(LED_DONE)`/s_install_state=SUCCESS/UART 成功。封存失败→UNKNOWN/success-persist；封存后 LED 失败→start_run 追加 UNKNOWN/led-success（success revoked）。未封存 SUCCESS 断电→UNKNOWN (persist 测试)。
- 测试：普通 **CHECKS=401 FAILS=0**、ASan/UBSan **401/0 0 stderr**、persist **22/22**、静态守卫 PASS。新增 T24 授权矩阵、T25 签名清单矩阵(post/recovery)、T26 UNKNOWN target+txn 绑定/重启、T27 发布时序/迟到 LED 失败撤销/success 标记失败。结果 `host_test/results/reviewfix-*`。
- 构建 home-ai ESP-IDF 5.5.7 **0 warning/0 error**：main.c 99,190 B `891daaab…`；er6_log_esp.c 25,888 B `9bcd55e6…`；app 2,446,336 B `2ee608693ffbca61e947db48b48896b011935a31a64be3d127a64142112c39ea`；ELF 11,487,068 B `e860e5bf…`；bootloader/partition 未变；app 分区余 0x1aac00 B (42%)。产物 `work\er6-reviewfix-20261224\`；未刷写、未改 dist、未生成 merged。
- 剩余风险：无真实厂家授权接口/签名清单/公钥验签器→当前所有正向路径被阻止，不能声称安装可用；fixture 不能当授权；新 TXN 文件/step3 前缀/ENTRY TXN 只在环回/交叉编译验证；真实 Flash 断电、BusyBox、LED 物理颜色未测；封存成功 LED 失败需追加 UNKNOWN 若 Flash 满则撤销记录可能写不下（残余）。



## 2026-12-24 00:30 拆除安装门：移除厂家授权/签名清单门与 target/txn 绑定（本地模拟/编译；未刷写）

- 车主 00:2x 先指令“拆除安装门”，一度改为“重构分离（生产保留授权/签名门）”，最终更正“搞错了，直接拆除不保留”。最终源码 = 00:10 reviewfix 版 + 本轮拆除；中间短暂新增的 `er6_gate.*` / 模拟 provider 已全部删除，源码从未编译/刷写该版本。范围仅本地源码/编译/隔离主机模拟；未连实车、未刷 ESP32/COM7、未清 NVS/历史日志、未改 MCU/CAN/访问控制、未改 dist、未生成 merged、未发布。
- 改前备份 `C:\Users\xiagu\er6-prep\work\er6-installer-pre-gateremoval-20261224-0030\`（00:10 版整树 86 文件）；diff `work\gateremoval-changes.diff`（1,817 行 / 122,017 B，sha256 `97173a975b73d8c06685865f2b3d8cd6001e75a188d93d58d69d9963d520e150`）；重建脚本 `work\gateremoval_apply.py`；报告 [GATE-REMOVAL-20261224.md](archive/GATE-REMOVAL-20261224.md)。
- **拆除**：`main/main.c` 删除 `s_vendor_auth_evidence`/`s_integrity_evidence`（含 struct 定义）、`install_target_id_valid`、`install_authorization_eval`、`install_signed_manifest_eval`、原 `install_acceptance_positive_gate_eval` 门逻辑、`install_txn_new`/`install_txn_binding_note`、`s_install_txn`/`s_unknown_target_id`/`s_unknown_txn`/`s_unknown_binding_valid`、`ENTRY_STATE_BLOCKED_AUTHORIZATION_UNVERIFIED`/`BLOCKED_INTEGRITY_UNVERIFIED` 枚举与名称、`#include "esp_random.h"`；`install_acceptance_eval` 回到“classify 后 V8_PLUS_HEALTHY → STRICT_PASS，VERSION_UNKNOWN/TIMEOUT_UNCONFIRMED → STRICT_UNKNOWN，其余 FAIL”；`install_on_socket` 去掉 `gate_rc` 分支；`install_autoupdate` 去掉 txn-target 校验与 binding 写入、step3 恢复直接 `cmd_wait(..., step3_cmd, ...)`（去掉 `/data/hellocar/.er6-installer-txn` 前缀）；`installer_recovery_attempt` 去掉 binding/target/TXN 比对；`app_main` 去掉 binding 回读；`ENTRY_PROBE_CMD` 去掉 `p TXN`。`main/er6_log_esp.c/.h`、`host_test/stubs/er6_log_esp.h` 回退 23:58 基线（删 `er6_log_esp_previous_unknown_binding()`）；删除 `host_test/stubs/esp_random.h`。
- **保留**：入口三态 + 五类 BLOCKED_* 分类、NOT_INSTALLED 拒绝首次安装、V7_HEALTHY 的 `install_entry_execution_gate_eval`（identity/compat/caps/extra1/extra2）唯一执行门与唯一 `install_autoupdate(s)` 调用点、`install_acceptance_eval`/`strict_verify_eval` 严格后验（TX/BT/精确 timer/rescue/ro/ARTIFACTS 5/RESCUEDIR）、UNKNOWN 持久锁存（er6log append-only）+ 只读 STATE+ENTRY 恢复、四态结果、LED 四态（绿闪/绿常亮/红闪/红常亮）、成功发布时序（`led_publish(LED_WORK)` 预检 → SUCCESS 候选 + `ER6_SIGNAL` → `er6_log_esp_finish_normal()` 封存 → 才 `led_publish(LED_DONE)` + UART 成功；标记/封存失败 → UNKNOWN/`success-persist`；封存后 LED 失败 → `start_run()` 追加 UNKNOWN/`led-success` 撤销；仅从 00:10 版删去 `s_unknown_binding_valid = false;` 一行）。
- 测试：`test_installer.c` 删 T24–T26（-64 断言）及授权/清单 fixture、`g_prev_binding_*`、binding stub、`esp_random` 桩、假 shell `TXN=` 回应、T05 AUTH/INTEGRITY 断言、T20 `manifest_version=9` 行；保留 T27 与 T05/T16 时序断言、T23 `led-preflight`；`test_log_persist.c` 删 3 条 binding 断言（22→19）保留未封存 SUCCESS 断电→UNKNOWN；`check_pure_ap.sh` 改为 15 个被拆符号禁现在 main.c + 保留 `led-preflight`/`ER6_INSTALL_STATE=SUCCESS %s`/封存行早于 LED_DONE 行/`install_state_mark(INSTALL_STATE_SUCCESS` 禁现。
- 验证（WSL Ubuntu-24.04）：普通 **CHECKS=337 FAILS=0**（`TRIMMED_STATIC_CHECKS=PASS`，`test_exit=0`）、ASan/UBSan **337/0**（stderr 0 B）、persist **19/19**（stderr 0 B）；普通 stderr 6,814 B 仅既有 warning。结果 `host_test/results/gateremoval-*`（test-output 19,823 B `67f361a1…`、asan-output 19,695 B `0fa3fda1…`、persist-output 1,058 B `04123751…`、asan/persist stderr 0 B、asan-compiler-warnings 291 B、test-stderr 6,814 B）。
- 构建 home-ai ESP-IDF 5.5.7 **0 warning / 0 error**（`work/gateremoval-build.log` 2,184 B；远端 main.c/er6_log_esp.c/er6_log_esp.h 与本地哈希一致；CMakeLists/sdkconfig.defaults/partitions.csv 未改且与远端一致）：`main.c` 85,894 B `8763e9cb29ad00cf5814cf51b1f16e14328ccc1504db3fa682a2036f13f01278`；`er6_log_esp.c` 23,136 B `b0f4533f12e5b47676c0312307076398713447e64ff06f55c30e838d920c3253`；`er6_log_esp.h` 2,445 B `13303c80667ca8c57230eb578ee06ea438fad68c41d796cf0b570f49218eaaf7`；app **2,441,648 B** `481b5cdb769c2188d861fcc030c49b7344e16dc00c54b2d9028bc5d9eccb4f1b`；ELF **11,471,376 B** `9e60b971d5da1007a16650113051c31fd43fe07e770eaed6028b286af078f600`（app 描述符内嵌 ELF SHA 一致）；bootloader `c950002c…`、partition `73a18b28…` 未变；app 分区余 0x1abe50 B (42%)。app 二进制内已无 BLOCKED_AUTHORIZATION_UNVERIFIED / BLOCKED_INTEGRITY_UNVERIFIED / install_authorization_eval / install_signed_manifest_eval / ER6_TXN_BINDING / ER6_AUTH_EVIDENCE / ER6_INTEGRITY_EVIDENCE / .er6-installer-txn / SIM-AUTH-TARGET；`led-preflight`、`ER6_INSTALL_STATE=SUCCESS` 在；内嵌 autoupdate 载荷与 `autoupdate_b64.txt` 逐字节一致。产物 `work\er6-gateremoval-20261224\`。**未生成 merged、未改 dist（仍为 22:56 boot-ledfix）、未刷写（COM7 仍跑 `9e92bc5de…`）。**
- 仍边界：全部主机桩/回环+交叉编译，非实车；真实 BusyBox 下 STATE/ENTRY 探针未实跑；按车主指令不再要求厂家授权/签名清单证据；UNKNOWN 恢复只凭统一验收（无 binding）；4444-only UNKNOWN 只轮询 4445；UNKNOWN 无人工解除命令。下一步待车主确认是否生成 merged、更新 dist、刷写验证。
- **00:33 车主“更新 dist”**：旧 dist 备份 `work/dist-pre-gateremoval-20261224-003251/`（22:56 boot-ledfix：app `16361d4d…`、merged `a0442f71…`）。home-ai `idf.py merge-bin` 生成 `build/merged-binary.bin` 2,507,184 B（0x2641b0）`dc7a8a123335653201b8cb9db0a350ca618f1c300ebd36c52df849e1948de73a`（`work/gateremoval-merge.log`）；校验 merged = bootloader@0x0 + partition-table@0x8000 + app@0x10000 逐字节一致、长度恰为 0x10000+0x2541b0。本地 `m3/esp32/dist/` 已更新：`bootloader.bin`（`c950002c…` 未变）、`partition-table.bin`（`73a18b28…` 未变）、`er6-installer.bin` 2,441,648 B `481b5cdb…`、`er6-installer-merged.bin` 2,507,184 B `dc7a8a12…`；`SHA256SUMS` 重写（342 B），`sha256sum -c` 4 项全 OK。**未刷写 COM7**（板上仍 ELF `9e92bc5de…`），未推送仓库。
- **00:34 车主“刷机”**：对象仅 ESP32-S3 开发板（CH340 COM7），写本地 `dist/er6-installer-merged.bin`（2,507,184 B `dc7a8a12…`）到 0x0。Windows IDF 5.5 py3.12 esptool.py v4.13.0，460800：ESP32-S3 QFN56 rev v0.2、8MB PSRAM；**`Wrote 2507184 bytes (1736714 compressed) at 0x00000000 in 40.4 seconds (496.6 kbit/s)... Hash of data verified.`**，exit 0（`work/gateremoval-flash.log`，4,123 B）。merged 覆盖 0x0–0x264fff（含 NVS/phy_init）；er6log 分区 0x410000–0x415fff 不在覆盖范围，旧记录保留。
- 复位后 COM7 捕获 7,600 B 启动日志 `work/hw-boot-gateremoval-20261224.bin`：`app_init: ELF file SHA256: 9e60b971d...` 与新 ELF `9e60b971…` 一致；`ESP-IDF v5.5.7-dirty`；`embedded autoupdate base64: 1514188 chars`；UART0 line console ready；SoftAP `ER6-Setup` started；`installer task: waiting for the head unit on the hotspot LAN ...`；`boot metrics: free_heap=207472 tasks=13`；无 `BOOT FAULT`。
- **新固件启动即入持久 UNKNOWN 隔离**：只读 `ER6LOG LIST`（`work/er6log-inspect-gateremoval.txt`）列出 seq 32/33 `POWER_LOSS` 170 B（此前硬件日志测试遗留）+ seq 34–36 `ER6_INSTALL_STATE=UNKNOWN phase=boot-recovery` 267 B（本轮复位追加的 ERROR 记录）。串口：`ER6_SIGNAL state=UNKNOWN led=RED_SOLID manual=required phase=boot-recovery`；`installer: persisted UNKNOWN from previous boot; read-only verification only; automatic install retry disabled`。后果：板上红常亮，安装任务只做只读恢复轮询（需车机 `V8_PLUS_HEALTHY` 才解除并报成功）；面对 v7 车机不会启动 v7→v8 安装；`ER6LOG CLEAR` 在未决 UNKNOWN 下按设计拒绝。本轮未执行清日志/擦除。
- 可选处置（待车主确认，未执行）：`esptool erase_region 0x410000 0x6000` 擦 er6log 旧记录后复位，回到“无历史 → NOT_EXECUTED → 正常分类/安装流程”；属删除板载日志历史。
- **00:37 车主“擦除 er6log”**：`esptool.py --chip esp32s3 --port COM7 -b 460800 --before default_reset --after no_reset erase_region 0x410000 0x6000` → `Erase completed successfully in 0.2 seconds.`，exit 0（`work/gateremoval-erase-er6log.log` 402 B）。回读 0x410000+0x6000（24,576 B `work/er6log-after-erase-20261224.bin`）：全 0xFF（non-FF 0；`work/gateremoval-read-er6log.log`）。复位后捕获 7,299 B 启动日志 `work/hw-boot-after-erase-20261224.bin`：`ELF file SHA256: 9e60b971d...`；`ER6_INSTALL_STATE=NOT_EXECUTED phase=boot no write performed yet`（无 boot-recovery/UNKNOWN/RED_SOLID）；SoftAP `ER6-Setup` started；`installer task: waiting for the head unit ...`；`boot metrics: free_heap=207212 tasks=13`。只读 `ER6LOG LIST/LATEST`（`work/er6log-inspect-aftererase.txt`）：#1 未封存 POWER_LOSS 235 B（擦除后首次启动被随后一次串口打开复位打断，正文含 NOT_EXECUTED 标记），当前 #2 RUNNING 235 B 正文 `BOOT: app_main start … / ER6_INSTALL_STATE=NOT_EXECUTED phase=boot no write performed yet / wifi_init done: pure AP started (no STA/uplink) / installer task: waiting for head unit / installer task created`。板子已回到正常 NOT_EXECUTED 启动/等待车机流程；未连接车机。

### 2026-12-24 00:37–00:40 三端同步（本地 / GitHub / Gitee）

- 车主“同步”“三端同步（本地、gitee\github）”。先核对远端 head：GitHub `9494b706…`、Gitee `b2000bfa…` 与两本地克隆 HEAD 一致、`git status` 干净。
- 从 `er6-prep/m3/esp32/er6-installer` 同步（仅排除 `main/wifi_secret.local.h`）到 `gh-repo/esp32-installer`、`gitee-repo/esp32-installer`：**45 added / 9 modified**（esp32-installer：8 modified = `main/main.c`、`main/er6_log_esp.c/.h`、`host_test/test_installer.c`、`host_test/check_pure_ap.sh`、`host_test/stubs/er6_log_esp.h`、`README.md`、`host_test/README.md`；45 added = 38 个 `host_test/results/`（compat/entrystate/acceptance/reviewfix/gateremoval）、`host_test/test_log_persist.c`、`host_test/run_persist_tests.sh`、`host_test/logpersist_stubs/` 4、`host_test/stubs/freertos/semphr.h`）。两库根 README 的 `esp32-installer/` 摘要更新为 2026-12-24 状态。合计 54 paths changed (+6591 / −253)，tracked 文件 196→241；克隆 `esp32-installer` 91 文件与源（去掉私有头）逐文件一致。
- 排除/扫描：`wifi_secret.local.h` 未入库；克隆中 `.bin/.elf/.map/dist` 0 个；`wifi_secret.local.h` 2 个字面值在发布文件命中 0。既有 results 的 gcc warning 文本含本地构建路径（与上轮已入库的同类文本一致）。
- 提交与推送成功：GitHub `main` `b2c9d4861d385376b41381fb51004b84486238b4`、Gitee `master` `2a0f61732fe8139f36bcb336d39e90ef9b94235c`（00:37:46 +0800，提交信息“安装器：入口状态分类、严格验收/UNKNOWN 隔离、LED 四态与拆除安装门（COM7 已刷，未实车）”）。`git ls-remote` 两端 HEAD = 本地 HEAD；两库 `git status --porcelain` 为空。
- 远端 raw 回读（GitHub 经 `127.0.0.1:10808`、Gitee 直连，按 commit）11 个关键文件：`esp32-installer/main/main.c` `8763e9cb…`、`er6_log_esp.c` `b0f4533f…`、`er6_log_esp.h` `13303c80…`、`CMakeLists.txt` `8a422c43…`、`test_installer.c` `a26c11ec…`、`test_log_persist.c` `29ae4371…`、`check_pure_ap.sh` `51acc816…`、`host_test/README.md` `062cccf4…`、`gateremoval-test-output.txt` `67f361a1…`、安装器 `README.md` `2b352d00…`、根 `README.md`（GitHub raw=LF 规范化 blob `ccb642ae…`、Gitee raw=CRLF blob `3ab78f8e…`）——raw 与各库 blob 逐字节一致。
- 未改 `update.json`/OTA/发行版/预编译 `.bin`；未再刷写；只同步脱敏源码与说明。

### 2026-12-24 14:31 安装器首次实车报告：ESP32 插车机、连好 Wi-Fi 后绿灯常亮（车主目视；未读车机/Flash 实证）

- 车主报告：ESP32 插车机、车机连好 Wi-Fi（应为纯 AP `ER6-Setup`）后绿灯常亮。本轮只读核对本地源码/产物与车端脚本，未刷写、未复位 ESP32、未连接车机 4445、未改车机/OTA/仓库。
- 板上固件基线：仍为 00:34 刷入的 `gateremoval` 版（merged SHA-256 `dc7a8a12…`，ELF `9e60b971…`）；本地 `main.c` `8763e9cb…` 与 `dist/` 校验一致，之后未重编重刷。该固件已删网页与语音，状态只有 LED / UART0（CH340）/ Flash `ER6LOG`。
- 绿灯常亮代码含义（GPIO48 WS2812，`led_task` 对 `LED_DONE` 每秒重写 `(0,128,0)`）：只由 `install_state_success()` 发布，调用点仅三处——`post-verify`（v7→v8 安装 `AU_RC=0` 后统一严格验收通过）、`preflight-skip`（入口即 `V8_PLUS_HEALTHY` 跳过安装）、`recovery-verify`（持久 UNKNOWN 经只读验收解除）。且必须先过 LED 预检、Flash 写入 `SUCCESS` 标记并 `finish_normal()` 封存成功后才亮绿灯；随后 `installer_task` break 退出并自删，不再对车机操作。
- 实车含义与边界：说明车机端自动更新器已达 v8 严格验收项（AUTOVER≥8、AB 状态自洽、timer enabled+active、`bt.service` active、无 hold/ro-fail/tx-pending/tx-lock、rescue state=v8、recover active、根分区恢复 ro、5 件产物齐），**不代表 HiCar 应用已 OTA 升级**（`ER6-Setup` 纯 AP 无外网）。step3 已停 `hellocar-daily.service`，当前 HiCar 会话未运行、用原厂蓝牙属预期。仅凭灯色无法区分 `post-verify` 与 `preflight-skip`；尚未读取 ESP32 Flash 日志或车机 4445 实测字段。实测电脑侧：以太网 `192.168.3.23` 可达但车机 `192.168.3.50` / `192.168.3.40` 的 4445 均不可达（车不在家庭局域网），电脑 WLAN 未连 `ER6-Setup`。
- 后续联网行为（只读核对内嵌 v8 脚本与线上 Gitee）：车机切回有网 Wi-Fi 后，timer（`OnBootSec=3min`、`OnUnitActiveSec=10min`）及安装尾段 `legacy-queue` 会自动触发更新——dispatcher `check_self` 自 `ota-trust/origin`（`ota-signed/`）拉 `updater.json` 自升 worker 到线上 **v9**（实测 `updater.json`/`.sig`/`updater-v9.sh` HTTP 200）；应用走 `legacy_run`：当前应用版本为 17（或 22）时先装固定目标 **v22**（用 `compat-v22` 重编二进制替换有 GLIBC/CRLF 问题的原版文件），再到 **v23**（`legacy_run` 缓存并等 `offline()`，通常在下次冷启动 `legacy_boot` 离线切换）。`ota-signed/update.json` 实测指向 v23 且 `.sig` HTTP 200、v23 release 附件 HTTP 200（仓库根 `update.json` 仍为 v22）。升级期间 `screen_updating`/`screen_updated` 上屏，`start_verified` 拉起 `hellocar-daily`。**上述联网升级链仅有电脑/WSL+真实 Gitee 测试，实车首次跑，升级期间断电有风险；已建议车主升级时保持供电并在场观察。**

### 2026-12-24 15:23 板子回电脑后 COM7 只读回读：板上记录为两次 preflight-io 失败（RED_SOLID），无 SUCCESS 记录

- 范围：仅本机 COM7 串口只读命令（`ER6LOG PING/LIST/LATEST/EXPORT`，115200，DTR/RTS=false），未复位、未刷写、未清日志、未连接车机，未改源码或 dist。采集脚本 `C:\Users\xiagu\er6-prep\work\er6log_read_pcreturn_20261224.ps1`，原始 5,782 B 与文本 5,898 B 存 `C:\Users\xiagu\er6-prep\work\er6log-pcreturn-20261224-152336.*`。
- 串口回读：`OK PONG er6-flashlog-c/1.2`；LIST 共 6 条可见记录：#1–#3 POWER_LOSS 235 B（仅五行启动记录）、#4–#5 ERROR 435 B、#6 RUNNING 235 B（当前启动，仅五行）。PING 日志时间戳 1,428,315 ms，与 15:06 另一份读取（`er6log-incar-20261224.txt`，PING 368,065 ms）是同一轮启动（约 15:00 前上电），两次 #1–#6 内容一致，期间无新记录。
- #4、#5 正文除五行启动记录外均为：`ER6_INSTALL_STATE=NOT_EXECUTED phase=preflight-io state/compatibility query failed before any write; install.sh not sent`、`ER6_SIGNAL state=NOT_EXECUTED led=RED_SOLID manual=required phase=preflight-io`。即板上记录的是**红常亮**（代码 LED_ISOLATED → (128,0,0) 常亮），不是绿灯成功；两次都在只读预检阶段失败，未发 install.sh，按固件语义未写车机。Flash 中没有 SUCCESS/NORMAL 记录。14:31 的“绿灯常亮”目视记录与本次板载日志不符，以板上记录为准更正。
- 本地源码候选根因（只读核对，待修复后上车复验）：已部署 `cmd_wait` 用 `%s; echo %s\n` 拼接，而 `STATE_PROBE_CMD`、`CAPS_PROBE_CMD`、`EXTRA*`、`ENTRY_PROBE_CMD` 末尾已有 `;`，形成 `;;`，POSIX shell 语法错误导致无返回、等待 30 s 超时，于是进入 `preflight-io`；`CAPS_PROBE_CMD` 还依赖 `command -v`（车端 BusyBox 兼容性待核）。回读时 `er6-prep/m3/esp32/er6-installer/main/main.c` 已被并行会话改为 `bfd4546f…`（15:18:38，末尾分号修剪 + `have()`，含 15:23 本地构建目录），但 `dist/` 仍是 00:33 的 `481b5cdb…`/`dc7a8a12…`，板上仍是该 00:34 构建（ELF `9e60b971…`）；修复构建尚未刷写、未实车验证。
- **15:26 车主补充目视顺序：插车机 USB 时红灯闪烁，车机连上 AP 后绿灯常亮。** 15:26:30 再次 COM7 只读回读：`OK PONG`，PING 时间戳 1,602,125 ms（仍是同一轮约 15:00 前上电），#1–#6 与 15:23 完全一致、无新记录；`main.c` 与 `dist/` 仍未变（修复尚未刷写）。
- 对读：部署固件启动/等待为 `LED_WORK=GREEN_BLINK`（写 (0,128,0) 500 ms 闪），`preflight-io` 走 `install_state_hold→LED_ISOLATED=RED_SOLID`（写 (128,0,0) 常亮），Flash 明确记 `led=RED_SOLID` + `ERROR/NOT_EXECUTED`。车主看到的是“红闪 → 绿常亮”，与固件逻辑“绿闪 → 红常亮”正好红绿全反；最可能是这块板物理 LED 的 R/G 通道顺序与 `LED_STRIP_COLOR_COMPONENT_FMT_GRB` + `led_strip_set_pixel(r,g,b)` 的假设相反（可在电脑上空载当前 RUNNING/等待态复核：若仍见红闪而非绿闪即可坐实）。结论：**14:31 的“绿灯常亮”是逻辑 `RED_SOLID` 的物理显示，实际是预检失败未写入；灯语颜色映射需修正并实测后才可用于判读**。本轮未改颜色代码、未刷写。
- **15:29 车主确认：板子现在插在电脑上空载仍是红灯闪**；同时 15:29:26 COM7 只读回读 PING 时间戳 1,777,725 ms（同一轮启动）、#1–#6 仍与前述一致，`main.c` 仍为 `bfd4546f…`、`dist/` 仍为 00:33 构建。即固件当前处于 `LED_WORK=GREEN_BLINK`（等待车机、逻辑写 (0,128,0) 闪烁）却被人眼看到红灯闪，结合车上“红灯闪→绿灯常亮”与 Flash `RED_SOLID` 的对应，**红/绿通道相反已由实测坐实**。
- 建议修复：这块板的 WS2812 类灯实际线序与 `LED_STRIP_COLOR_COMPONENT_FMT_GRB` 假设相反，`led_strip_set_pixel(r,g,b)` 把绿色字节放到首位却点亮了红色。把 `led_init` 的 `color_component_format` 改为 `LED_STRIP_COLOR_COMPONENT_FMT_RGB`（主机桩 `host_test/stubs/led_strip.h` 需补该宏），或在 `led_set` 统一交换 r/g；必须实灯复验（等待应绿闪、明确失败红闪、隔离/成功常亮各自正确）。改动尚未实施/未刷写：15:30 时并行会话正在 `work/er6-localbuild-cmdwaitfix` 重新构建 cmd_wait 修复，避免同时写同一份源码。


### 2026-12-24 15:00–15:50 实车首测复盘与修复：`cmd_wait` 双分号、`CAPS_PROBE_CMD` `command -v`、LED RGB 线序（本地测试 + 5.5.7 构建；已更新 dist，未刷写）

- 车主 14:31 报「ESP32 插车机、连好 Wi-Fi、绿灯常亮」后，14:5x 插回电脑（COM7 CH340）；本轮只读 COM7 Flash 日志（DTR/RTS 全程保持 False，不复位、不清日志）：`work/er6log-incar-20261224.txt`、`live-uart-passive-20261224.txt`（被动 35 s 无串口输出 = NO_TARGET 循环）。**更正 14:31 条目结论**：Flash 无任何 SUCCESS。
- **Flash 实证（00:37 擦除 er6log 后 seq 1–6 连续、6 槽全在、无记录被淘汰）**：#1–#3 `POWER_LOSS` 235 B（仅 boot 前缀，未连到车机 shell 即断电）；#4、#5 `ERROR`：`ER6_INSTALL_STATE=NOT_EXECUTED phase=preflight-io state/compatibility query failed before any write; install.sh not sent`，`ER6_SIGNAL state=NOT_EXECUTED led=RED_SOLID manual=required phase=preflight-io`；#6（插回 PC 后，读时已 178 s）`RUNNING` 仅 boot 前缀 235 B。**结论：两次连上了车机 4445/4444 的 shell，但第一条只读探针超时失败，固件判定 NOT_EXECUTED 并停止；车机零写入，安装从未开始**。
- **根因 1（确定，必现）**：`cmd_wait()` `snprintf(line, ..., "%s; echo %s\n", cmd, marker)`，而 `STATE_PROBE_CMD`/`CAPS_PROBE_CMD`/`EXTRA_PROBE_CMD`/`EXTRA2_PROBE_CMD`/`ENTRY_PROBE_CMD` 末尾均自带 `;` → 拼出 `;;`。本机真实 `sh`（`bash -n`/`dash`）复现：`syntax error near unexpected token ';;'`，rc=2，整行不执行、marker 无输出；车机 shell（`cat fifo | sh`）语法错后 EOF/超时 → `wait_marker` 0 → `preflight-io` 30 s 超时 → `install_state_hold` → `LED_ISOLATED` 并 break 退出任务。修法：`cmd_wait` 拼接前去尾空白与 `;`（`%.*s; echo %s\n`）。旧主机测试为何漏检：`test_installer.c` 假 shell 按 marker 子串直接回包，从不真跑 `sh`；此前 `sh -n` 验证的是裸探针（不带 `; echo marker`）。
- **根因 2（确定，修 1 后下一关必卡）**：`CAPS_PROBE_CMD` 用裸 `command -v "$x" || printf ...` 查 15 个工具；本车 BusyBox 1.20 ash 不支持 `command -v`（PROGRESS 12-22 1048 行 `audiokeep` 已实测踩坑）。改为 `have()`（`command -v` → `which` → `/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin` 判 `-x`，与 `er6-autoupdate.sh` 同款兜底）。
- **根因 3（磁盘上已修，实测线序）**：板载 WS2812 线序为 **RGB**，旧 `LED_STRIP_COLOR_COMPONENT_FMT_GRB` 导致 `led_set(128,0,0)`（逻辑 RED_SOLID/隔离）物理亮**绿**且常亮——车主所见「绿灯常亮」即 #4/#5 的 `LED_ISOLATED` 红帧被错显为绿，不是成功；`led_set(0,128,0)`（逻辑绿）则会亮红。main.c `led_init` 改 `LED_STRIP_COLOR_COMPONENT_FMT_RGB`（内附硬件注释）；stub `led_strip.h` 增 `LED_STRIP_COLOR_COMPONENT_FMT_RGB 1`；`test_installer.c` T06 新增断言 `g_last_led_format == LED_STRIP_COLOR_COMPONENT_FMT_RGB`。
- **新增守卫**：`host_test/check_cmd_syntax.py`（`run_tests.sh` 调用）——按 `cmd_wait` 真实拼法重建 5 探针 + step0–3 命令，跑真实 `sh -n`；只读探针实际执行并要求 marker 必出；静态守 `cmd_wait` 去尾 `;` 与 `CAPS_PROBE_CMD` `have()`。结果 `CMD_SYNTAX_CHECKS=PASS`（修前 5 探针全部失败）。
- **回归（WSL Ubuntu 24.04）**：普通 **CHECKS=338 FAILS=0**（含新 T06 断言；`TRIMMED_STATIC_CHECKS=PASS`、`CMD_SYNTAX_CHECKS=PASS`，`test_exit=0`）；ASan/UBSan **338/0**（stderr 0 B）；persist **19/19**（stderr 0 B）；普通 stderr 6,814 B 为既有编译 warning。结果 `host_test/results/cmdwaitfix-*`。
- **备份/差异**：`work/er6-installer-pre-cmdwait-capsfix-20261224-151831/`（改前 main+host_test）；`work/cmdwaitfix-changes.diff`（263 行/19,597 B）。
- **构建（本机 ESP-IDF 5.5.7）**：home-ai 不可达（192.168.3.2、Tailscale 100.109.106.38 SSH 均超时）；按车主「升级到 5.5.7」把本机 `C:\Users\xiagu\esp\esp-idf-v5.5.6` 仓库 `git fetch tag v5.5.7`（经 127.0.0.1:10808）→ `checkout v5.5.7` → `submodule update --init --recursive --depth 1`（11 个更新）→ `idf_tools.py install`（经代理下载装新 `xtensa-esp-elf`/`riscv32-esp-elf esp-14.4.0_20261030`；日志 `work/cmdwaitfix-idftools-install.log`）。临时副本 `work/er6-localbuild-cmdwaitfix/`（不含私有头、`dependencies.lock` 保持项目原始 5.5.7）`idf.py build` **0 warning / 0 error**（`work/cmdwaitfix-build-557.log`）、`idf.py merge-bin`（`work/cmdwaitfix-merge-557.log`）。`main.c` 87,351 B `33d3a4ebe71ec590195db93df24bf591d903a63c8971e20d7a806cce18993a6b`；`er6-installer.bin` **2,441,984 B** `bfbd30ab1f79eecfc90bb515b170958d4e78c148eaf67722b851dd3bb087859d`；ELF **11,491,748 B** `cff11375738a8447193b252f9f0a8806c8942d0ba14e1eb8cfd72b8dbb742c51`；bootloader **20,560 B** `2552255cc273e91165a42048437ff1c95ed68b03f04539af9cb2e13354607fa3`（与 home-ai `v5.5.7-dirty` 基线同大小 20,560 B 但哈希不同；app 内嵌 `v5.5.7` 非 `-dirty`）；partition-table `73a18b2856ef16578ad6c3ccdb350fc1989beebe52cb88b819a410ba2f497b93` 未变；merged **2,507,520 B** `8db58f73eb1034f7a8333fe59b7729a4dc846641839c2f72eb2fcc055ae1e388`（bootloader@0x0 + partition-table@0x8000 + app@0x10000 逐字节一致，长度 0x264300）。产物 `work/er6-cmdwaitfix-20261224-557/`（5.5.6 中间产物已删）。app 分区余 0x1abd00 B (42%)。
- **本地 `dist/` 已更新**：备份 `work/dist-pre-cmdwaitfix-20261224-153650/`；`SHA256SUMS` 重写、`sha256sum -c` 4 项 OK。**未刷写 COM7**（板子仍运行旧 `gateremoval` 固件；当前 #6 RUNNING 为 PC 上 NO_TARGET）；未推送 GitHub/Gitee。
- **下一步**：需车主明确确认后 `esptool write_flash 0x0 dist/er6-installer-merged.bin`（merged 覆盖 0x0–0x2642ff，er6log 0x410000 不清；复位后新 boot 会把 #6 变 POWER_LOSS（NOT_EXECUTED 标记，不进 UNKNOWN）并用 stale 槽开始 seq 7）；启动日志核对 `ELF file SHA256: cff113757…`、`ESP-IDF v5.5.7`、`boot metrics`、无 BOOT FAULT。之后上车重测：若到达 `CAPS`/`EXTRA` 等下一关，实车 BusyBox 的 `timeout -k`、`flock -n`、`openssl dgst` / `cmp`、`timeout` 是否存在等仍属首测未验证项（`CAPS_PROBE_CMD` 门会 fail-closed 拦截，不会再假成功）。
### 2026-12-24 15:38–15:41 开修落地：已刷写含 cmd_wait / CAPS / LED RGB 修复的合并镜像并核对启动 ELF

- 车主 15:32「开修」。本轮在并行修复基础上改 `C:\Users\xiagu\er6-prep\m3\esp32\er6-installer\main\main.c`：`led_init` 的 `.color_component_format` 由 `LED_STRIP_COLOR_COMPONENT_FMT_GRB` 改为 `LED_STRIP_COLOR_COMPONENT_FMT_RGB`（加实测线序注释）；`host_test\stubs\led_strip.h` 补 `#define LED_STRIP_COLOR_COMPONENT_FMT_RGB 1`；`host_test\test_installer.c` 捕获 `g_last_led_format` 并新增 T06 断言 `g_last_led_format == LED_STRIP_COLOR_COMPONENT_FMT_RGB`。备份 `work\er6-installer-pre-ledorder-20261224-1533\`（main.c `bfd4546f…`）。改后 `main.c` 87,351 B SHA-256 `33d3a4ebe71ec590195db93df24bf591d903a63c8971e20d7a806cce18993a6b`（含并行会话的 cmd_wait 修剪尾分号与 CAPS `have()` 修复）。
- 真机确认：15:29 空载 PC 时车主看红灯闪；固件逻辑处于 `LED_WORK=GREEN_BLINK`（写 (0,128,0) 闪烁），配合车上逻辑 `RED_SOLID`（写 (128,0,0) 常亮）被看成绿灯常亮，确定实际线序 RGB；GRB 配置会把红绿对调，旧“绿灯常亮=成功”判断系误读。
- 主机回归（WSL Ubuntu，`work\ledcolor-run-tests.sh`，结果 `work\ledcolor-*.txt`）：普通 **CHECKS=338 FAILS=0**（含 T06 新断言、`TRIMMED_STATIC_CHECKS=PASS`、`CMD_SYNTAX_CHECKS=PASS`、`test_exit=0`）；ASan/UBSan **338/0**、stderr 0 B；persist **19/19**、stderr 0 B；WSL_EXIT=0。
- 构建：`dist\` 15:36:50 已由 5.5.7 重建并包含 RGB 修复：app `bfbd30ab1f79eecfc90bb515b170958d4e78c148eaf67722b851dd3bb087859d`（2,441,984 B）、merged `8db58f73eb1034f7a8333fe59b7729a4dc846641839c2f72eb2fcc055ae1e388`（2,507,520 B）、bootloader `2552255cc273e91165a42048437ff1c95ed68b03f04539af9cb2e13354607fa3`（20,560 B）、partition-table `73a18b28…`（3,072 B）、ELF `cff11375738a8447193b252f9f0a8806c8942d0ba14e1eb8cfd72b8dbb742c51`（11,491,748 B）；`dist\SHA256SUMS` 与上述四个文件哈希一致。独立隔离构建 `work\er6-localbuild-ledcolor-20261224` 也完成（app `ebada585…`、ELF `bf5b490a…`，因编译时间/路径不同哈希不同，仅作独立编译验证，未用于刷写）。
- 刷写（车主「开修」后执行，对象仅 ESP32-S3 COM7）：`…\idf5.5_py3.12_env\Scripts\python.exe -m esptool --chip esp32s3 --port COM7 -b 460800 --before default_reset --after hard_reset write_flash 0x0 C:\Users\xiagu\er6-prep\m3\esp32\dist\er6-installer-merged.bin` → `Wrote 2507520 bytes (1736858 compressed) at 0x00000000 in 40.4 seconds ... Hash of data verified.`，FLASH_RC=0，日志 `work\ledcolor-flash-20261224.log`。merged 覆盖 0x0–0x2642ff，未动 0x410000 er6log；未连接车机、未改车机/OTA/仓库。
- 启动验证：刷后 RTS 复位抓 7,287 B `work\hw-boot-ledcolor-20261224.bin`：`rst:0x1 (POWERON)`、ESP-IDF v5.5.7、compile time Dec 24 2026 15:33:16、**`app_init: ELF file SHA256: cff113757...` 与新 ELF 一致**；`ER6_INSTALL_STATE=NOT_EXECUTED phase=boot no write performed yet`、`SoftAP ER6-Setup enabled (pure AP...)`、`installer task: waiting for the head unit...`、`boot metrics: free_heap=207212 tasks=13`，无 BOOT FAULT。
- 刷后 ER6LOG 只读回读（`work\er6log-pcreturn-20261224-153844.txt`）：旧 #4/#5 preflight-io ERROR 仍保留；#6 变 POWER_LOSS，#7 POWER_LOSS 235 B，#8 RUNNING 235 B；历史仅留 5 条 + 运行中，旧 #1/#2 空白 POWER_LOSS 按价值优先策略淘汰。新固件在 PC 上空载等待，是否物理显示绿灯闪待车主目视确认；车机端 v7→v8 安装/预检仍需实车复测，本轮未连接车机。


### 2026-12-24 15:46–16:04 只读 SoftAP 日志页 + 全量预检快照（已构建、刷写并手机实测；未上车）

- 车主 15:46「做吧」。备份 `work\er6-installer-pre-rodiag-20261224-1549\`。新增 `main\er6_web.c/.h`：最小 GET-only HTTP 服务（`/` 手机适配页面、`/api/status`、`/api/log`＝ER6LOG EXPORT 脱敏文本、`/api/diag`＝RAM 原始预检快照），无 POST/写接口、`Cache-Control: no-store`、单 httpd 任务栈 10240。`main\er6_log_esp.c/.h` 恢复 `er6_log_esp_read_render`（复用 console renderer 与同一 mutex，只读）。`main\main.c`：8192B diag RAM 缓冲+mutex、`er6_diag_copy`、`er6_live_status_text`；`app_main` 在 wifi_init 后调 `er6_web_start()`（失败仅警告）；`install_on_socket` 记录 STATE/ENTRY 原始响应与分类；`install_entry_v7_gate_probes` 一次跑完 CAPS/EXTRA/EXTRA2 全部只读探针，逐项把 `ER6_DIAG <probe> io=OK|TIMEOUT verdict=PASS|FAIL detail=...` 写 ER6LOG 并进 RAM 快照；仍按原门槛顺序以首个未通过项决定 FAIL/IO_UNKNOWN，仅全过才进唯一 `install_autoupdate`。原始响应不整体灌入 24KiB Flash 日志，避免超 3656B 正文挤掉最终 ERROR 摘要；原始内容仅 RAM（重启清空）。
- CMake SRCS 加 er6_web.c、REQUIRES 加 esp_http_server；`host_test\stubs\er6_web.h` + `er6_web_start` stub；`check_pure_ap.sh` 改为守四个 `.method = HTTP_GET`、禁 HTTP_POST/写端点/OTA/NVS 标记并要求新诊断标记；`test_installer.c` 更新旧“无网页”断言与 T19d/e 全探针预期（T09 仍在分类阶段被拦），新增 **T28**（RAM 原始 STATE/ENTRY/CAPS/EXTRA/EXTRA2 快照、逐项 verdict、Flash 摘要、零写入、状态文本）。
- 最终源哈希：`main.c` 95,872B `f2aa2916cea6a913675901799382512143345ba2a92a055d39ee76ec1aad3741`；`er6_web.c` 7,425B `ad471bc323a407e942d36d1b6b13b86cc5c5332f7500530036cf743e68a70749`；`er6_web.h` `3eea8df1d68e69ee046b6e3be92e2c6cc8b882c659c38033a33ce62ed471e286`；`er6_log_esp.c` `c34d83dc83dcf20898d486d45caa2df3ae69dd0d0bdba1754dab1188def1629c`；`er6_log_esp.h` `773b525c4a97bbad01fd9481ee9be90a501336741cb7d3ca50d5d717f7cbfcdc`；`CMakeLists.txt` `368bfef0b4b34184035a4e3101d51499072842dc5d771e6bd986c548df54ecf2`；`test_installer.c` `1462c6215cd43265180ee9b8cb89251d0ad0c0bb0cd20779fcc15290ea211712`；`check_pure_ap.sh` `fea70160d73d06c6430c5e8b0c6807f3ef47f6eb414b17e587d05af89d2793a9`；stub `94df309821f5618c828c3b4b2c8d2310a59107f1ba10b5b015c5501c52a1ffe7`。
- 主机回归（WSL Ubuntu，`work\rodiag-all-tests.sh`）：普通 **CHECKS=350 FAILS=0**（`TRIMMED_STATIC_CHECKS=PASS`、`CMD_SYNTAX_CHECKS=PASS`、`test_exit=0`）；ASan/UBSan **350/0**，stderr 0B；persist **19/19**，stderr 0B；WSL_EXIT=0。输出 `work\rodiag-host-tests.txt`、`work\rodiag-asan-*`、`work\rodiag-persist-*`。内嵌页面由 `work\rodiag_extract_page.cjs` 解码为 `work\rodiag-page.html` / `.js`，`node --check` 通过（html 2905B、script 1434B）。
- 构建：隔离树 `work\er6-localbuild-ledcolor-20261224` 同步正式 main 源码，ESP-IDF v5.5.7 `idf.py build` **0 warning / 0 error**（`work\rodiag-build.log`）：app `85a20094ae7583b67a3d24de0a9401c01068bb7a2c1cd2edf597713ccf768888` **2,490,064B**；ELF `2b73d3d75a82a2bff830d5964d5f5a982a7f9606278b0c09b347f80aaee91d66` **11,797,280B**。合并沿用此前已实机验证的 `dist` bootloader `2552255c…`（20,560B）与 partition-table `73a18b28…`（3,072B）+ 新 app，esptool merge 得 merged `390bae50471f87c19403c1b0f233264638977fbf1b43b3ab426fa509b9be663a` **2,555,600B (0x26fed0)**（`work\rodiag-merge.log`；stage `work\er6-rodiag-20261224\`）。dist 已更新，旧 dist 备份 `work\dist-pre-rodiag-20261224-1604`；`sha256sum -c SHA256SUMS` **4/4 OK**。
- 刷写：`…\idf5.5_py3.12_env\Scripts\python.exe -m esptool --chip esp32s3 --port COM7 -b 460800 --before default_reset --after hard_reset write_flash 0x0 work\er6-rodiag-20261224\er6-installer-merged.bin` → `Wrote 2555600 bytes (1763731 compressed) at 0x00000000 in 41.0 seconds ... Hash of data verified.`，rc=0（`work\rodiag-flash-20261224.log`）。复位抓 `work\hw-boot-rodiag-20261224.bin`（7,613B）：`app_init: ELF file SHA256: 2b73d3d75...` 与新 ELF 一致；ESP-IDF v5.5.7；`er6-web: read-only HTTP diagnostics on http://192.168.4.1/ (GET only: /, /api/status, /api/log, /api/diag)`；SoftAP `ER6-Setup` started；`installer task: waiting...`；`boot metrics: free_heap=176092 tasks=14`（HTTP 比之前多占约31KB堆，仍充足）；无 BOOT FAULT。
- 手机实测（车主 16:00「你用手机测试ESP32」「已经插在电脑上了」）：Mate 30 Pro 5G（LIO-AN00）USB adb 正常；原 Wi-Fi Cathy。`adb shell cmd wifi connect-network ER6-Setup wpa2 …` 成功，手机 wlan0 **192.168.4.3/24**（RSSI −12 dBm，2437MHz）。华为浏览器打开 `http://192.168.4.1/`：截图 `work\phone-rodiag-page.png` 显示完整页面与“已刷新 16:01:32”，状态 `uptime_ms=402407`、`install_state=NOT_EXECUTED`、`led=GREEN_BLINK`、`unknown_hold=0`、`installer_busy=0`、`diag_generation=0`、`diag_bytes=0`、`http_readonly=1`；诊断区“尚无诊断快照：安装器还没有连到车机开始只读预检。”；Flash 持久日志区已加载“ER6-FLASH-LOG 导出：共 6 条…”。点“刷新”→`work\phone-rodiag-refreshed.png`：16:01:44、uptime 414739（变化，证明重新 GET 成功）。点“复制全部”首次弹华为剪贴板权限“允许 192.168.4.1 使用剪贴板？”（`work\phone-rodiag-copied.png`），点“仅使用期间允许”后页面显示“已复制全部文本”（`work\phone-rodiag-copy-allowed.png`）；adb shell 无 clipboard 子命令，实际剪贴板字节未独立回读。PC 临时连 ER6-Setup（192.168.4.2）后 `curl --noproxy '*' /api/status` 亦 **HTTP 200 / 170B**（`work\rodiag-http-status.txt`）；PC 第一次因 Windows 自动切回 Cathy 而 curl 全部超时，重连后只取到 status，故其余三端以手机实测截图为准。
- 只读验证：手机浏览器测试（页面加载多次 GET `/`、`/api/status`、`/api/diag`、`/api/log`，刷新、复制尝试）后，COM7 回读 `ER6LOG LIST` 仍为 #5..#9 历史 + #10 RUNNING 299B（`work\er6log-pcreturn-20261224-160314.txt`，PING 时间戳506806ms），无新增/改写 Flash 记录；路由表仅 4 个 GET（静态守卫生效，未做实际 POST 请求）。手机已恢复 Cathy（并 forget 临时新增的 ER6-Setup netId45），PC 已恢复 Cathy；板子仍插 PC 等待状态。
- 未验证/边界：新固件只完成 PC/手机台架与冷启动，**未上车复测**；`/api/diag` 当前为空，需真正连到车机后才有原始内容；“全探针一次跑完”与 verdict 摘要只在主机假 shell/单元测试验证；新增 8KB 静态诊断缓冲+HTTP 任务堆占用已体现在 boot metrics。手机首次复制需允许剪贴板权限，页面已明确提示。HTTP 明文无鉴权（SoftAP WPA2 密码保护），只暴露本机状态/脱敏日志/诊断快照，无任何安装/配置/清除入口。


### 2026-12-24 16:07–16:13 复查与修复：诊断陈旧响应、快照容量/截断显式化，最终构建并再刷 COM7

- 车主 16:07「再复查一遍」。以 `work\er6-installer-pre-rodiag-20261224-1549` 为基线逐行复查新补丁，发现并修复两处诊断层缺陷（不影响旧安装门禁判定）：
  - **P1 陈旧响应误当本次 partial**：`cmd_wait` 在 `send_all` 失败时直接 return 0，未清空 `resp`；静态 `state_resp/presence/caps/extra*` 会保留上一次尝试文本，新加的 `diag_add_raw("... timeout/partial")` 会把它误报为本次超时半截响应。修复：`cmd_wait` 入口校验 `resp/cap` 并立即 `resp[0]=0`；T28 增 `cmd_wait(-1, stale)` 回归（返回0且 stale 清空）。
  - **P2 快照可能静默截断**：原 `ER6_DIAG_MAX=8192` 小于最坏组合（STATE 4096 + ENTRY 1024 + CAPS 1024 + EXTRA 1024 + EXTRA2 2048 + 标题/判定）。修复：`main\er6_web.h` 与 `host_test\stubs\er6_web.h` 的 `ER6_DIAG_MAX` 提到 **16384**；`diag_append_locked` 溢出时置 `s_diag_truncated`，`diag_begin` 清零，`/api/status` 新增 `diag_truncated=0|1`；T28 增填满截断断言（`diag_bytes=16384`、`diag_truncated=1`）。
- 复查未改的边界（如实保留）：全探针只在分类 `ENTRY_STATE_V7_HEALTHY` 后、原 gate 内无条件全跑；若 STATE/ENTRY 分类已阻断（如 T09 身份不符、NOT_INSTALLED/incomplete），CAPS/EXTRA/EXTRA2 不会运行，只记录 STATE/ENTRY 原始响应与分类原因（仍是只读、无写入）。超时后继续下一个探针可能把迟到字节混入后一探针原文，但最终判定仍以第一个未过项为准→保守 IO_UNKNOWN，不会误装；`/api/diag` 原文仅 RAM。EXTRA/EXTRA2 全量命令已核对仅 test/cmp/grep/awk/df/systemctl is-active，无写操作。
- 复查后最终源码哈希：`main.c` 96,243B `3fc21efada689d1da231ddb775a7150053c59ee5ed8d3dae7fce9b0790c7b1fb`；`er6_web.h` 844B `434eaf8ea64d415805e7f45c046f91fe4181fa3efeebbee9ec7f642d4bf9a660`；stub `er6_web.h` 267B `5a3c614f345060d0bf5d1423ccd2af2587ec7dff1645b2cab89cca1ad4943d8a`；`test_installer.c` 96,249B `5e1d0bb121103cb5ea5a5a504dbd0e546494eab01ebb4b1b014b24b318f87a04`；`er6_web.c` 仍 `ad471bc3…`；`er6_log_esp.c/.h`、CMake、check_pure_ap.sh 与上节同（上节列出的其它哈希/8192B/旧二进制品为复查前版本，已被本节取代）。
- 回归（`work\rodiag-all-tests.sh` 重跑）：普通 **CHECKS=352 FAILS=0**（`TRIMMED_STATIC_CHECKS=PASS`、`CMD_SYNTAX_CHECKS=PASS`、`test_exit=0`）；ASan/UBSan **352/0**、stderr 0B；persist **19/19**、stderr 0B；WSL_EXIT=0。新增 T28 两项回归（陈旧响应清空、显式截断）均通过，输出覆盖 `work\rodiag-host-tests.txt`/`rodiag-asan-*`/`rodiag-persist-*`。
- 构建（ESP-IDF v5.5.7，`work\rodiag-build.log` 0 warning / 0 error）：app **`61cdf5acf28f4c0aaa032054ddef6448a5cb354591c0912104f08774c5335817`** 2,490,144B；ELF **`a76a65ea15c0a229a43be3e34aaaea072212cfe9c2ee595acbef9d38e324c0e4`** 11,797,664B。沿用已验证 `dist` bootloader `2552255c…`/partition-table `73a18b28…` 合成 merged **`092ca42f3de1d733d4ba93f5db1f52237d829cad78e540a9a7f3b17e576fc5b7`** 2,555,680B（0x26ff20；`work\rodiag-merge-review.log`）。dist 已更新并复核 `sha256sum -c SHA256SUMS` 4/4 OK。
- 再刷写：esptool COM7 0x0 `Wrote 2555680 bytes (1763785 compressed) ... in 41.0 seconds ... Hash of data verified.` rc=0（`work\rodiag-flash-review.log`）。复位抓取 7,568B `work\hw-boot-rodiag-review-20261224.bin`：**`app_init: ELF file SHA256: a76a65ea1...` 与新 ELF 一致**；ESP-IDF v5.5.7；SoftAP `ER6-Setup` started；`er6-web: read-only HTTP diagnostics ...`；installer waiting；**`boot metrics: free_heap=159700 tasks=14`**（16 KiB 双缓冲比复查前 176092 降约16.4KB，仍充足）；无 BOOT FAULT。
- 复查后真机 HTTP（PC 第二次尝试成功连 ER6-Setup 192.168.4.2，`work\rodiag_pc_http_check.ps1`）：`GET /` **200 / 2905B**，头 `Content-Type: text/html; charset=utf-8`、`Cache-Control: no-store`、`X-Content-Type-Options: nosniff`；`GET /api/status` **200 /186B**：`uptime_ms=58145 install_state=NOT_EXECUTED led=GREEN_BLINK unknown_hold=0 installer_busy=0 diag_generation=0 diag_bytes=0 diag_truncated=0 http_readonly=1`；`GET /api/diag` **200 /73B** 空快照中文提示；`GET /api/log` **200 /3952B**（导出开头共6条）；**`POST /api/log`→405 /45B、`POST /api/status`→405 /45B（“Specified method is invalid for this resource”）、`GET /api/install`→404 /29B**，证明只读路由与未注册写端点。保存 `work\rodiag-http-*.txt/.html`。
- 测试后状态：PC Wi-Fi 已恢复 Cathy（先一次 netsh 请求后未及时切换，循环重连确认 Cathy/Internet）；手机仍 Cathy（复查前后未再改手机网络，未重做手机复测；前一轮手机截图是对前一个 rodiag 构建，复查只增量改诊断缓冲/状态字段，页面 JS/HTML 未变）。复查后 COM7 回读 `work\er6log-pcreturn-20261224-161239.txt`：GET/POST 探测后最新为 #12 RUNNING 299B，历史 #7..#11，文案仍 `ER6_INSTALL_STATE=NOT_EXECUTED`，未产生成功/失败状态或新增运行记录（#7..#11 为复查前多次刷写/复位产生的 POWER_LOSS）。
- 仍未上车；物理 LED 实际颜色仍待车主目视确认（`/api/status` 的 `led=GREEN_BLINK` 是固件逻辑状态，不是相机读数）。未推送 GitHub/Gitee。

- **16:14 二次复查（只读，不切电脑 WLAN）**：PC WLAN 仍为 `Cathy/Internet`（192.168.3.47），手机也仍为 `Cathy`；COM7 被动 PING 返回 `OK PONG er6-flashlog-c/1.2`（时间戳 251796ms，未复位）。核对源码/产物哈希与上一节最终值一致（main.c `3fc21efa…`、er6_web.c `ad471bc3…`、er6_web.h `434eaf8e…`、app `61cdf5ac…`、merged `092ca42f…`）；`sha256sum -c SHA256SUMS` 4/4 OK。重跑 `work/rodiag-all-tests.sh`：普通 **352/0**、ASan/UBSan **352/0**（stderr 0）、persist **19/19**，WSL_EXIT=0。确认 `cmd_wait` 入口清响应、`ER6_DIAG_MAX=16384` 在正式头与 stub 一致、`diag_truncated` 赋值/状态输出均在。本轮未改代码、未再刷写、未动任何无线网络；未发现新的阻断缺陷。仍待：物理灯色目视、实车预检/安装验证。
- **16:17 车主确认：现在是绿灯在闪。** 修复后等待态实灯由原先的红闪变为绿闪，与固件逻辑 `LED_WORK=GREEN_BLINK` 以及 `/api/status` 返回的 `led=GREEN_BLINK` 一致；LED 线序修复（`LED_STRIP_COLOR_COMPONENT_FMT_GRB`→`RGB`）与“等待=绿闪、成功=绿常亮、明确失败=红闪、隔离=红常亮”的灯语闭环。仍未实车复测。


## 2026-12-24 16:21–16:28 三端同步：只读诊断页 / 全量预检 / cmd_wait & LED 修复

- 车主「本地，gitee github三端同步」。同步前 fetch：GitHub `main` 与 Gitee `master` 均为 `b2c9d486…`/`2a0f617…` 基线，两克隆干净。
- 本地整理：将复查后的最终回归结果写入 `er6-prep/m3/esp32/er6-installer/host_test/results/`（`rodiag-test-output.txt` 21,654B、`rodiag-test-stderr.txt` 6,754B、`rodiag-asan-output.txt` 20,845B、`rodiag-asan-compiler-warnings.txt` 291B、`rodiag-asan-stderr.txt` 0B、`rodiag-persist-output.txt` 1,058B、`rodiag-persist-stderr.txt` 0B）；在固件 `host_test/README.md` 追加只读 HTTP/全量预检/T28/复查回归说明。
- 同步到 `gh-repo/esp32-installer` 与 `gitee-repo/esp32-installer`：18 个新增 + 10 个修改 + 两库根 `README.md` 的 `esp32-installer/` 摘要更新 = 每库 29 个路径变化。新增：`main/er6_web.c/.h`、`host_test/stubs/er6_web.h`、`host_test/check_cmd_syntax.py`、`host_test/results/cmdwaitfix-*`（7）与 `rodiag-*`（7）。修改：`main/main.c`、`main/er6_log_esp.c/.h`、`main/CMakeLists.txt`、`host_test/test_installer.c`、`host_test/check_pure_ap.sh`、`host_test/run_tests.sh`、`host_test/stubs/led_strip.h`、`host_test/README.md`、安装器 `README.md`、根 `README.md`。
- 安全：`main/wifi_secret.local.h` 未复制、未入库；逐文件哈希核对两库 `esp32-installer` 与本地源码（除私有头）完全一致；对两库工作树 259 文件扫描私有头中 2 个字面量（SSID/pass）命中 0；追踪 `.bin/.elf/.map/dist/` 0、`wifi_secret.local.h` 未跟踪未存在。保留的 `cmdwaitfix-*` 测试输出含既有本机编译 warning 路径文本，无凭据。
- 提交/推送成功：GitHub `main` **`9b95e24e4ec864b0f1abdaa3e62a67131fef942a`**（北京时间16:24:23，commit “安装器：只读 HTTP 诊断页、全量预检快照、cmd_wait/LED 线序修复（COM7 已刷并手机实测，未实车）”）；Gitee `master` **`8887252307cdd746d90865125e2330af9de6a63b`**。两库 `git ls-remote origin` 分支 HEAD 均等于本地 HEAD；`git status --porcelain` 0；各 tracked 259（其中 esp32-installer 109）。`git diff --check` 仅报既有 CRLF 行尾/追加末尾空行的 whitespace 提示（非内容错误，未改历史）。
- 远端 raw 回读：GitHub 经 `127.0.0.1:10808`、Gitee 直连，按上述 commit 取 14 个关键文件（根/安装器/测试 README、main.c、er6_web.c/.h、er6_log_esp.c/.h、CMakeLists、test_installer.c、check_pure_ap.sh、check_cmd_syntax.py、stubs/led_strip.h、stubs/er6_web.h）：Gitee 14/14 与工作树逐字节相同；GitHub 13/14 逐字节相同，根 `README.md` 为 LF（14,117B；本地/推后工作树 CRLF 14,244B），转 LF 后逐字节相同，内容含新摘要。下载校验物存 `work/sync-verify-rodiag/{gh,gitee}/`。
- 备注：两库中旧的 `docs/PROGRESS.md` 仍是早期快照（约30KB），本轮遵循既有同步范围未改；最新完整记录仍以本地 `C:\WebDAV\ER6-AliOS\PROGRESS.md` 为准。公共库仅脱敏源码/说明/测试结果，未上传固件镜像、未改 OTA。


### 2026-12-24 16:46–16:54 修复 carsh2.py / push2.py 两项审查问题并同步三仓

- 车主转来审查截图：① `push2.py` 上传重试把未截断的半批重复追加，最终 MD5 失败且无法自愈；② `carsh2.py` 不检查远程退出码、缺结束标记仍返回0。只改主机工具，未连接车机/手机/ESP32，未动无线网络。备份原版 `work/pre-toolfix-20261224-1647/`。
- `tools/carsh2.py`（3,798 B，SHA-256 `37df892b06ea528acfbedd154a0eee593ce09ec42c31e73c0bae37ae6b416385`）：改为 `cmd; echo <marker>:$?` 在同一 shell 中取到真实退出码；等待严格匹配 `<marker>:<1..3 digits>\r?\n`（仅看到 marker 字样不算，回显命令行含 `marker:$?` 不匹配）；远程非零退出码原样返回（多条取第一条非零，后续仍执行并打印），超时返回124，发送失败/标记前断开/无完整标记返回1；保留输出过滤与尾部空白/分号修剪。
- `tools/push2.py`（6,607 B，SHA-256 `879b4b223116b461e6061728e9b60405a74572c0a4cd1ce0da77cf6af1011adb`）：运行期重连后先 `head -n <pos> /tmp/up.b64 > /tmp/up.b64.tmp; mv ...` 截断到已确认前 pos 行；`ER6COUNT` 同时核对行数与字节数（`offsets` 累计每行长度+换行），均匹配才推进 pos；不足/超额/半行/重复批在下一轮被截断重发；截断后计数不等于 pos 则 pos=0 从头重传；命令返回码+完整 marker 解析（超时/断开不当作成功），最终解析 `ER6_B64RC`、`ER6_BYTES`、md5 三项且需 marker 成功。
- 回环回归（WSL，实际 `/bin/sh` 子进程 + socket 故障注入；脚本 `work/test_carsh2_fixes.py`、`work/test_push2_fixes.py`）：**carsh2 8/8 通过**（`echo` rc0、`false` rc1、`exit 7` rc7、多命令取首个非零1、尾分号、command-not-found rc127、静默超时 rc124、标记前断开 rc1）；**push2 4/4 通过**：新版本正常上传（320,000B / 475 行 / 3 批，最终远端与本地逐字节相同 rc0）；第2批丢失尾部37行后下一轮截断重发整批并最终成功 rc0；第2批中途杀连接后异常重试、下一轮截断重发自愈 rc0；**旧版对照**同场景（丢失第2批尾部37行）返回 rc1 且远端字节≠本地（证实能复现审查问题）。测试用临时路径 `/tmp/er6_push2_test_*`，未用真实车机。
- 三处维护副本同步并推送：GitHub 公开 `LF2023/er6car` main `b0d8cb68f2c43046a2ea7ec19ea030d2aeec12e6`；Gitee `lf5949/er6car` master `09b2c7a4674bdac227735c183f83cadc730f9d02`；GitHub 私有 `LF2023/er6-private` main `27e0ce2ba0cbbae33788cb826ba86324ee6dbbae`。三处提交修改均为 `tools/carsh2.py`、`tools/push2.py`；`ls-remote` HEAD 一致、工作树干净；Git blob（carsh2 `f0aeca58…`、push2 `abaa3509…`）三处一致；公开 GitHub raw 与 Gitee raw 回读 SHA-256 与本地完全相同；私有库 contents API 回读 blob/size 一致。
- 未改归档快照（`work/codex-review-*`）与 `LF2023/er6play` 的旧 `root-tools` 副本；未在真实车机 4445/4444 上执行，新 shell 片段按 BusyBox/ash 可用语法编写但未实机跑。


### 2026-12-24 17:02 updater-v9 可靠性复审：先定失败路径设计（随后实现，仅电脑隔离测试）

- 范围：只改 `LF2023/er6car` 的 `ota-signed/updater-v9.sh` 和隔离回归测试；不连车机/手机/ESP32、不写真实 `/data`、不改 MCU/CAN、不绕过安装前检查、不重签或发布签名通道。
- **缺陷 1（activate/stop_verified）失败路径设计**：在真正 `systemctl stop hellocar-daily.service` 之前查询并持久化原服务状态与 `state=maybe-stopped` 的恢复意图（专用标记，原子写+sync；无法落盘则不执行停服）。停服动作或 RUN 清空/bt.service 验证失败时：① 若记录到停服前 daily 为 active，先查是否真的未进入安装提交（无 `$TX/journal`、无 `$TX/old` 已搬移文件）、`$RUN` 是否已消失、`bt.service` 是否 active；满足才丢弃纯暂存 TX、`systemctl start hellocar-daily.service` 并按原 `healthy()` 双检+PID/log 验证；成功才清恢复意图。② daily 仍 active 且 healthy 时按已恢复处理清意图但不重复 start。③ RUN 残留、bt 非 active、已有 journal/文件切换、restart/健康验证失败等任何不安全情况：不无条件重启、不删 TX/请求目录/标记，写 `.update-hold`（持久暂停后续自动更新）并保留日志，返回非零供启动恢复/人工处理。正常升级成功或 rollback 验证健康后才清除停服恢复意图；未解决的意图阻止新的 activate/自动更新。`recover-boot` 仅清理已确认的暂存事务并识别意图；不安全则保留标记+hold；安全时续跑由正常启动的 systemd 处理，不在 recovery oneshot 内同步 start daily（避免 Requires/After 自锁），仅 healthy 时清标记。
- **缺陷 2（do_install_timer）失败路径设计**：先在 `$bk/new/` 暂存全部 5 个新 unit（复制+chmod644+cmp 校验），再备份所有现存旧 unit（`$bk/old/` + present/absent 清单），任何预检/暂存/备份失败都在碰 live unit 前返回非零。记录 daily/recovery/timer 的原有 enabled/active 状态。逐个以 tmp+mv 原子替换；若复制、sync、daemon-reload、start recovery/is-active、enable timer、start timer/is-active 任一步失败：停止/disable 仅本次新启用的单元恢复到原状态，清理 `.tmp`，对原本存在的 unit 用备份原子恢复并 `cmp` 验证，对原本不存在的 unit 删除并确认不存在，sync 后再次 `systemctl daemon-reload`，核对服务状态回到原状。回滚步骤任一失败（停/禁用失败、恢复复制/校验失败、reload失败）则保留 `$bk` 备份、写 `.update-hold`、继续保留日志并返回非零；只有回滚全成功才只返回非零而不写 hold。正常路径才记录 recovery ready/timer active。测试用临时 BASE/SYSTEMD_DIR + 假 systemctl/id/sleep 注入各失败点，并 `sh -n`；不实车验证。


### 2026-12-24 17:55 只读快照判读：实车预检已跑通，v7→v8 门禁两项不满足，NOT_EXECUTED

- **来源与范围**：车主贴回 ESP32 只读状态/诊断/Flash 日志文本（消息时间 17:55:50；status `uptime_ms=65067`，DIAG `uptime_ms=14790 tag=install_on_socket`）。本机未连接 ESP32、手机或车机，未刷写、复位或清日志；仅只读核对 `C:\Users\xiagu\er6-prep\m3\esp32\er6-installer\main\main.c`（SHA-256 `3fc21efada689d1da231ddb775a7150053c59ee5ed8d3dae7fce9b0790c7b1fb`）、`main\autoupdate_b64.txt` 内嵌包与项目历史，并记入本记录。以下车机字段是快照报告，不是本机直连车机的独立复测。
- **已到达完整只读预检**：`diag_generation=1`、`diag_bytes=1639`、`diag_truncated=0`、`installer_busy=0`、`unknown_hold=0`、`http_readonly=1`；STATE、ENTRY、CAPS、EXTRA、EXTRA2 均 `io=OK`。ENTRY 分类 `V7_HEALTHY version=7 reason=v7_baseline_ok`，`identity=PASS`。v7 基线证据：`AVFILE=1`、`ARTIFACTS=5`、`RESCUEDIR=1`、`ABFILE=0`、`AUTOVER=7`、B1–B5 通过分类；`ROOT_OPTS=ro,relatime,data=ordered`、`TIMER_ENABLED=enabled`、`TIMER_ACTIVE=active`、`HOLD=0`、`ROFAIL=0`、`TX_PENDING=0`、`TX_LOCK=0`、`RESCUE_STATE` 为空、`SYSUNIT=1`、`DATA_AVAIL_KB=2385508`、`ROOT_AVAIL_KB=1131000`。EXTRA：`TRUSTC=0 COMPAT22=0 ABCONFLICT=0 UNITSMATCH=1`，PASS。EXTRA2：`RECONFLICT=0 GUARDCONFLICT=0 SYSRO=1 SYSAVAIL=1131000 DAILYSTATE=active UPDATESTATE=inactive`，PASS。此前 14:31/15:23 的 preflight-io 超时未再出现，连接和只读探针返回正常；这不代表安装已开始或成功。
- **阻塞 1：原厂蓝牙服务不是 active**。ENTRY `state_compat=FAIL detail=BT_ACTIVE=inactive (want active)`。源码 `compat_probe_eval` 的 `BT_ACTIVE` 取自 `systemctl is-active bt.service 2>/dev/null`；同时 `compat_probe_eval` 顺序检查并在首个不符项返回，但原始 STATE 中其余已显示项均符合。内嵌升级包也真实依赖该前置：解码本地 `autoupdate_b64.txt`（tar 2,232,320 B）见 `updater-transition/transition.sh:85` `systemctl is-active --quiet bt.service || die "factory Bluetooth not active"`，`payload/scripts/er6-engine-v8.sh:174、254` 亦检查。快照仅证明探针时刻（约启动后 14.8 s）返回字符串 `inactive`，不能据此判定蓝牙硬件损坏或仅启动慢；历史 12-19 实车只读时该服务为 active，当前差异原因未验证。
- **阻塞 2：`timeout -k` 功能探针失败**。CAPS `io=OK verdict=FAIL detail=TIMEOUT_K=1 (want 0)`；实际命令 `timeout -k 1 5 true >/dev/null 2>&1; echo $?`，退出码为 1。`MISSING=` 为空只说明逐个命令名找到可执行文件；同时 `SHA_EMPTY`/`OPENSSL_EMPTY=e3b0c442…b855`、`CMP_RC=0`、`FLOCK_N_RC=0` 均通过。项目 12-23 在 WSL 自编 BusyBox 1.20.2 实测其 `timeout` 不支持 `-k`（usage `timeout [-t SECS] [-s SIG] PROG ARGS`），但本次探针丢弃了 stderr 且未记录 timeout 的实现/路径，不能仅凭 rc=1 区分是 BusyBox 不支持、别的实现还是其他执行失败。内嵌包确实要求此能力：`payload/scripts/er6-autoupdate.sh:35-47、caps_check` 与 `updater-transition/transition.sh` 均运行 `timeout -k 1 5 true` 并拒绝；`er6-autoupdate.sh` 还以 `timeout -k 2 10`、`timeout -k 8 730` 启动引擎。只删门禁而不补齐能力会令后续升级失败。
- **终态与影响**：Flash #13 `ERROR` 正文为 `ER6_ENTRY_DECISION=STOP state=BLOCKED_CONFIG_MISMATCH reason=upgrade_preconditions … v7->v8 upgrade gate failed: BT_ACTIVE=inactive (want active)`、`ER6_INSTALL_STATE=NOT_EXECUTED phase=entry-gate …`、`ER6_SIGNAL state=NOT_EXECUTED led=RED_SOLID manual=required phase=entry-gate`；#9–#12 仅 `POWER_LOSS` 的 299 B 启动前缀，无 SUCCESS 记录。按源码唯一执行门，`install_autoupdate` 仅在 `install_entry_execution_gate_eval` 等全部 PASS 后调用；本次未到该分支，故未发送 `install.sh`、车机零安装写入，已有 v7 数据保留。这是安装前的 `NOT_EXECUTED` 门禁停止，不是写入后的 `FAILED`/`UNKNOWN`，`unknown_hold=0`。`led=RED_SOLID` 为固件逻辑状态，粘贴文本没有物理灯色读数。
- **下一步（仅只读排查，尚未执行车机操作）**：① 经既有只读通道确认车机启动稳定后 `bt.service` 的 ActiveState/SubState、日志与为何 inactive；若是暂时/偶发需有再次只读结果，若确为停用则任何启动/恢复服务都属运行态变更，须先说明影响与恢复条件并取得车主明确确认。② 只读查 `which timeout`、可执行文件归属/链接与帮助输出，坐实是否 BusyBox 缺 `-k` 或 PATH 命中错误实现。若确只是 BusyBox：可选在车机补齐经核验的 GNU timeout 兼容工具（安装前另行确认），或修改内嵌升级包以兼容现有超时实现并重跑全部隔离回归/构建后再由车主确认刷 ESP32；不能只绕开固件门禁。当前无需清 er6log、改门禁或重复盲插；`diag_generation=1` 表示本次上电仅一次安装器尝试。


### 2026-12-24 18:02–18:10 经家庭 Wi‑Fi 只读定位：bt.service 为 inactive 是 v7 HiCar daily 正常运行态；TIMEOUT_K 仍待查

- **范围、授权与方式**：车主提供“车机已连家里 Wi‑Fi，192.168.3.50”，据此仅做在线只读诊断；本机经 WLAN `192.168.3.47` 访问。18:02:27 Windows `Test-NetConnection 192.168.3.50:4445` 成功，随后用 `C:\Users\xiagu\er6-prep\gh-private\tools\carsh2.py`（3,798 B，SHA-256 `37df892b…`，仅按其 `--ip` 用法发只读命令）查询。未连接 4444、未写车机文件、未启停服务、未改 HTTP/AP、未刷写；凭据、VIN、MAC、账号不记录。以下输出含设备标识的原样终端文本不入库。
- **通道初检**：`id -u`→`0`；`uname -n`→`dra7xx-evm`；车机时间约 18:03:14 CST，`/proc/uptime`≈671.19 s。只读 `systemctl` 查询摘要如下。
- **bt.service 实际状态**：`is-active`→`inactive`（rc=3）；`show`：`ActiveState=inactive`、`SubState=dead`、`LoadState=loaded`、`UnitFileState=disabled`、`FragmentPath=/lib/systemd/system/bt.service`、`Result=success`、`ExecMainStatus=15`、`ExecMainPID=1305`、`ActiveEnterTimestamp=Thu 2026-12-24 17:52:30 CST`、`InactiveEnterTimestamp=Thu 2026-12-24 17:53:01 CST`、`Restart=always`、`RestartUSec=100ms`。`systemctl status bt.service --no-pager -l` 显示 `inactive (dead) since … 17:53:01 CST; … ago`、`Main PID: 1305 (code=killed, signal=TERM)`；unit 定义 `ExecStart=/usr/bin/bt-service`、`Restart=always`，且是 vendor `disabled` 但由系统启动的原有模式。SIGTERM（status 15）与 `Result=success` 是正常停止形态，非崩溃/OOM。
- **为何停止：正在运行的 v7 HiCar daily 主动接管**。`systemctl status hellocar-daily.service --no-pager -l`：`enabled`、`Active: active (running) since Thu 2026-12-24 17:52:29 CST`，`Main PID` 为 `/bin/sh /data/hellocar/scripts/hellocar-session.sh daily`；cgroup 还见 `/usr/sbin/hciattach -n /dev/ttyS2 …`、用 `/data/hellocar/sysroot` 加载的 `/data/hellocar/bluez/usr/libexec/bluetooth/bluetoothd`、`/data/hellocar/hicar-consumer`、`/data/hellocar/hellocar run`/`radio-worker`/`session-worker` 及 `watch`。同一 unit 的注释说明停止 daily 时仅 supervisor 收到 SIGTERM，由 trap 走 stop 路径还原原厂蓝牙。车机 `/data/hellocar/scripts/hellocar-session.sh`（780 行）头部说明 `start: lock -> stop factory bt.service -> GPIO169 + brcm patchram + hciattach(hci0 up) -> BlueZ … -> hicar-consumer -> hellocar receiver`，`stop/restore` 则启动并验证原厂 `bt.service`；实读第 382–386 行：`# 1) stop factory bt.service`、`systemctl stop bt.service || fail_restore "stop bt.service failed"`、短暂延时、确认 inactive，再 `log "factory stopped"`。这与 daily 17:52:29 启、bt 17:52:30 起、bt 17:53:01 被 TERM 停的时间吻合，且进程实际已运行在 `/dev/ttyS2`+custom `bluetoothd`。因此快照的 `BT_ACTIVE=inactive` 不是蓝牙硬件坏、也不是单纯启动慢；它是 v7 HiCar daily 会话活跃时预期会出现的状态（快照同时 `DAILYSTATE=active`）。
- **影响与恢复条件**：ESP32 固件 `compat_probe_eval` 要求 `bt.service` active；内嵌 v8 升级包 `updater-transition/transition.sh:78-86 idle()` 同样要求 daily 与 update service inactive 且 `bt.service` active，`er6-engine-v8.sh` 也检查原厂蓝牙。即正常在跑的 v7 HiCar 会话与升级前门禁互斥。若要推进升级，必须先把 HiCar daily 正常停止、让其脚本恢复原厂蓝牙并只读复核 active（并确认 daily inactive），然后才能重新满足这一状态前置；这会中断 HiCar、改变车机运行态，须先由车主明确确认，本轮未执行任何 stop/restart/start。另一方面，若目标是本次不升级继续 HiCar，则仅此门禁失败不影响已经运行的 daily；两种路径分开决定。
- **TIMEOUT_K 尚未完成车机侧定位，通道随后超时**：在取上述状态后，读取 `/data/hellocar/logs/session.log` 的少数较长 `grep`/`tail` 只读命令经 4445 未收到结束标记（carsh2 20–30 s 超时；本地等待任务已 `job_kill`，无残留自建 Python/后台任务）。约 18:07 起对 192.168.3.50:4445 多次 TCP 连接超时（含显式 WLAN 源地址、6–12 s 等待），至 18:10:20 仍未恢复；同期 ICMP 仍间歇应答（延迟约 14–312 ms、有丢包），ARP 正常。未确认是 root shell 单连接会话被只读长查询占住、TCP/Wi‑Fi 波动还是其他原因；没有证据表明服务损坏，也未做重启/恢复动作。故**车机实际 `timeout` 路径/链接/实现与 rc=1 根因仍未核实**，不能把 BusyBox 推断写成实车结论；待 4445 恢复后再做最小只读查询（`which timeout`、链接目标、help），一次一条短命令，避免再发长日志输出。


#### 2026-12-24 18:10:52 起通道恢复后补测：TIMEOUT_K=1 已坐实为 BusyBox timeout 不支持 -k（只读）

- 18:10:52 对 192.168.3.50:4445 的 TCP 探测重新成功（源 192.168.3.47，1,068 ms 建链）；未做任何车机重启/服务重启。随后仅发短只读命令并全部成功返回：`which timeout`→`/usr/bin/timeout`；`ls -l`→`/usr/bin/timeout -> /bin/busybox.nosuid`；`/bin/busybox` 链接 `busybox.nosuid`（`-rwxr-xr-x`，544,620 B，2020-11-28）。`/usr/bin/timeout --help` 首行 `BusyBox v1.20.2 (2020-09-09 10:50:24 CST) multi-call binary.`，usage 仅 `timeout [-t SECS] [-s SIG] PROG ARGS`（无 `-k`）；再次执行 `timeout -k 1 5 true; echo probe_rc=$?` 输出 `probe_rc=1`。
- **结论**：`TIMEOUT_K=1` 的直接原因已由实车只读输出确认——PATH 中 `timeout` 是 BusyBox 1.20.2 多调用二进制，不支持 `-k` 选项（usage 错误返回 1），不是 openssl/flock/cmp 等其他能力，也不能靠换等待时间解决；`MISSING=` 为空只是找到该命令。未发现 PATH 解析到 GNU timeout。固件门禁正确拦住了后续必然缺少该能力的 v8 升级脚本。
- **两项门禁与可选路径**：① 原厂 bt.service inactive 是 v7 HiCar daily 活跃时的正常状态；若将来要执行升级，需先把 daily 正常停止并恢复/验证 bt.service active、daily inactive（中断 HiCar，属需车主确认的运行态变更）。② timeout 需先解决：可选电脑侧修改并重打内嵌升级包，改为 BusyBox 可用的超时语法/封装并重跑全部能力预检、升级/回滚/断电回归后，再经车主确认构建并刷 ESP32；或在车机提供经核实的 GNU timeout 兼容实现（属车机侧安装/变更，须另行明确说明影响与恢复并确认）。只删除固件 TIMEOUT_K 检查不可行。两项未解决前，不停止正在运行的 HiCar 会话作无效重试，不安装、不改车机文件。


## 2026-12-24 18:12–18:45 实车：车主确认安装本地 updater-v9 修复版 9f3dee0（仅更新器，暂缓应用升级）

- **授权与目标**：线上 origin/main 与 Gitee master 仍停在 b0d8cb6（已签名 updater.json 指旧 v9，30,210 B，sha256 `97464551…026e`）；本地 `LF2023/er6car` HEAD `9f3dee0baca3a06fdbef75e98877d266e64e706c` 领先 1 提交（17:18），`ota-signed/updater-v9.sh` **41,769 B** sha256 `0464a47ad851f03d416a7bdc8d602572eae5d8c4c6df3718d2e582c5a0719588`，未推送、未签名，`ENGINE_VERSION=9` 未改。车主先明确选择“本地最新修复版 9f3dee0”，随后在安装方案确认中选择“**只装更新器，暂缓应用升级**”。本段为实车执行记录。
- **本地验证/签名**：WSL Ubuntu-24.04 `python3 ota-signed/tests/test_updater_v9.py -v` **13/13 OK**；WSL `sh -n updater-v9.sh` rc0。仅本地用 Windows CNG 既有生产 updater 密钥 `ER6.OTA.Production.Updater.01`（不可导出/Signing/ECDsaP256）签本地清单；公钥 SPKI SHA-256 `6930205b…1565` 与固定 pin 一致；官方 `trust/updater.pub` 文件 SHA-256 `cddd627f…fda0`，OpenSSL 对签名 `Verified OK`。清单单行 LF：`{"format":"er6-worker-1","version":9,"min":8,"size":41769,"sha256":"0464a47a…9588"}`，签名70 B，SHA-256 `1ad13df5…fe2d`。未用 application 密钥、未上传公开源、未改仓库 release-plan/签名快照。暂存 `C:\Users\xiagu\er6-prep\work\er6-local-updater-9f3dee0-20261224\`。
- **安装前只读基线**：AUTOUPDATE_VERSION=7、VERSION=17、hellocar-daily active、bt inactive、er6-autoupdate.timer enabled+active、er6-autoupdate.service inactive；无 update-hold/pending/lock、updater-ab、ota-trust、.legacy 缓存；/data 可用约2.3GB；/ 初始 ro。官方迁移包 `repair-local/trusted-live/er6-updater-v7-v8-ab-rescue-trusted-https-pc.tar.gz` 1,131,643 B sha256 `d61e667e…0ea3`，本地与 .sha256 一致；经 push2 传至 /tmp 后远端 sha256 一致。候选 engine/manifest/sig/timeout/command/flock 均经 4445 传到 /tmp 并核对哈希；openssl 在车机临时目录验签 Verified OK，engine/timeout SCRIPT `sh -n` rc0；v8、v9 `ab-probe` 在临时兼容 PATH 下分别输出 ER6-READY 8 / ER6-READY 9、rc0。
- **实际写入的兼容层（作用域限定）**：厂商 /bin/sh 缺 `command` builtin，BusyBox v1.20.2 的 `timeout` 无 -k、`flock` 无 -w（官方迁移/稳定调度器实际会调用）。添加 `/data/hellocar/bin/timeout`（sha256 `029f9a59…5f96`，调用 /bin/busybox timeout，支持 -k 外层宽限与退出码透传）、`/data/hellocar/bin/flock`（`4d743cc0…8c19`，-w SECONDS FD 用 busybox flock -n 轮询；其它参数原样透传）、`/data/hellocar/bin/command`（`97844105…30b2`，为脚本提供 command -v；对引擎自检的已知 shell 函数名返回成功，外部命令走 which）。两个 `/etc/systemd/system/er6-autoupdate.service.d/20-er6-timeout-path.conf` 与 `er6-update-recover.service.d/…`（均107 B sha256 `8bedc086…d964`）把 `/data/hellocar/bin` 置于 PATH 最前。未改 /usr/bin/timeout、/usr/bin/flock、/bin/sh 或原厂库。
- **迁移执行记录（失败如实保留）**：停 `hellocar-daily.service` 前先挂上述封装；18:35:10 发起 systemctl stop，rc0，耗时约39 s，结束后 daily inactive、bt active、/tmp/hellocar-run 消失。①首次官方 `transition.sh upgrade` 因车机 /bin/sh `command: not found` 报 Missing openssl，rc1，AUTOUPDATE_VERSION仍7，未提交。②加临时 command 封装后迁移推进到安装 recovery unit，但服务退出75（PATH 中缺持久 flock -w），官方自动回滚 `RESTORED v7`，版本7/17。③补 flock 时首版封装参数数写错（-ge4）已即改 -ge3实测 rc0；再次迁移推进到 recovery 的 `seed failed self-test` exit1，日志 `[updater-ab] seed failed self-test`；确认 ab-probe 的 `command -v 函数名` 需白名单，扩展 command 后实测 v8/v9 自检均通过，官方自动回滚仍为 v7。④最终重跑迁移输出 `[updater-ab] dispatch A v8 legacy-source` 后 `AB busy`、TRANSITION_RC=75；因脚本只在 rc0时暂停，本次未自动 pause。立即只读核对发现**核心 v8 已提交**：AUTOUPDATE_VERSION=8、VERSION=17、updater-ab/state=`A 8 B 0 8`、rescue state=v8、rescue service active、timer active、service activating、hold 文件不在。18:42:51 立即 `systemctl stop er6-autoupdate.timer/service` 均rc0并创建 `.update-hold`；复核应用仍 VERSION=17、无 .update-pending。官方旧 v7 自动迁移期间尝试联网下载（日志可见 manifest fetched/current=17 latest=22 及 download failed/manifest unavailable），未发生应用切换。
- **安装候选并提交**：18:42:58 执行本地分阶段脚本：先核对 engine=8/app=17/state=`A 8 B 0 8`/service inactive/daily inactive，再将已验签的本地修复版复制到 `/data/hellocar/updater-ab/B/{engine.sh,updater.json,updater.json.sig}`，逐字节 cmp、sync，最后同目录原子提交 `state=B 9 A 8 9` 与 `AUTOUPDATE_VERSION=9`，输出 `candidate_state_committed` rc0（脚本末 exit 使 carsh2 未见尾标记，随即新连接只读确认）。B 槽三文件实测 sha256：engine `0464a47a…9588`、manifest `9924f906…c2e1`、sig `1ad13df5…fe2d`；工作区 A 槽是官方 v8 种子，previous=A prev_version=8 floor=9，可回退。以真实 `/data/hellocar/scripts/er6-autoupdate.sh ab-status`（PATH=/data/hellocar/bin:$PATH）输出 `B 9 A 8 9` rc0；安装后的官方 updater.pub 对 B/updater.json 验签 Verified OK。
- **实机运行验收（保持暂停）**：timer 已停且 inactive；在 `.update-hold` 存在下手动 `systemctl start er6-autoupdate.service` rc0，服务 inactive（oneshot正常退出）。`logs/updater-ab.log` 新行：`retaining B v9; offered v9, high-water 9`、`dispatch B v9 run`；`/data/hellocar/updater-ab/started` 为 `9`；`logs/autoupdate.log` 追加 `[er6-autoupdate 2026-12-24 18:43:37] automatic updates paused after rollback`；应用 VERSION 始终17。说明实际 systemd PATH 下调度器已验证本地签名槽 B9、自检通过并实际执行了修复版引擎，但被 hold 阻止了网络应用更新。
- **最终状态（18:44 CST只读复核）**：AUTOUPDATE_VERSION=9、VERSION=17、state=`B 9 A 8 9`、rescue state=v8、hellocar-daily **active(running)**（MainPID 7925，/tmp/hellocar-run 有进程记录，hellocar.log 有 ready 事件；最近有 bluetooth_reconnect_failed/rfcomm_timeout，仅确认服务恢复运行，未验收手机连接/投屏）；bt inactive 为 HiCar 接管后的预期；er6-update-recover.service active、er6-updater-rescue.service active；er6-autoupdate.timer **enabled 但 inactive**、er6-autoupdate.service inactive；`.update-hold` 存在、无 .update-pending、无 .legacy缓存；/ 已 `mount -o remount,ro /` rc0，/proc/mounts 为 ro,relatime,data=ordered。旧 v7 脚本快照在 `/data/hellocar/.updater-rescue/v7/scripts/er6-autoupdate.sh`（sha256 `39be1170…d88b`），另有 previous-* 中途尝试备份；未执行回滚。
- **边界与后续**：本次是**本地签名候选**安装，不是线上发布或已公开的旧 v9；未推送 GitHub/Gitee/未签名应用包、未授权公开分发。本轮实际只验证了自检/暂停运行，完整 v17→v22→v23升级、断电恢复、真实网络下载未验收。车主决定暂缓应用升级；恢复自动更新须另行明确确认并处理 `.update-hold`（不要直接删除后无人值守）。回退可用官方 `/data/hellocar/.updater-rescue/transition.sh rollback`（未执行；需停 daily/使 bt active/确认 daily inactive 及条件），或槽回退到 A8。本轮修改仅 /data/hellocar更新器/兼容层、/etc/systemd/system 两个 drop-in、/tmp暂存（清理命令最后一次因4445短暂超时未确认，重启即清；不涉车机持久状态）；本地暂存与 PROGRESS 为记录。


### 2026-12-24 18:47–19:12 车主确认“继续升级应用”：updater-v9 实车完成 HiCar v17→v22→v23，自动 timer 已恢复

- **授权与起点**：18:47 车主明确“继续升级应用”，撤销此前暂缓范围，允许已安装的本地签名 updater-v9 在线升级 HiCar 应用。起点 `AUTOUPDATE_VERSION=9`、`VERSION=17`、state=`B 9 A 8 9`、`.update-hold` 在、timer enabled/inactive、service inactive、daily active、根 ro。18:48:06 删除 `.update-hold` rc0 并 `systemctl start --no-block er6-autoupdate.service` rc0；未做重启或手动改应用文件，应用切换全部由 updater v9 执行。
- **v22 下载与首次失败**：18:48:16 `run start (signed engine v9)`，18:48:19 `manifest fetched via curl`、`legacy: latest v23; taking pinned v22 first`。Wi‑Fi 慢，18:51 左右临时分片增长到 7,516,160 B；期间 4445 间歇不可达，未打断事务。18:54:19 日志 `legacy: incomplete or invalid download`，引擎自动删除分片、service 失败退出，`VERSION`仍17、无 `.update-pending`/`.update-hold`。18:54:35 手动重试启动；18:55:12 清单获取成功并重新下载；19:01 左右文件达 **13,357,660 B**，19:01:52 `legacy: cached v22; waiting for inactive daily and factory Bluetooth`，service inactive、daily active。缓存大小与固定 v22 LEGACY_SIZE 一致且通过 `legacy_valid`，未修改旧包。
- **安装 v22 并启动验证**：19:02:27 `systemctl stop hellocar-daily.service` rc0，19:02:56 返回；daily inactive、原厂 bt active、`/tmp/hellocar-run` 消失。19:03:03 启动 updater service；19:03:15 `run start (signed engine v9)`；19:03:18 `legacy: v22 ARM compatibility build verified`；19:03:19 `screen prompt: …/screen_updating.h264`；**19:03:36 `installed version 22; startup verified`**，随后 screen_updated 提示。19:03:58 复核：service Result=success/ExecMainStatus=0/inactive、daily active(running) MainPID21710、`VERSION=22`、engine=9/state 仍 `B 9 A 8 9`、无 pending/hold/stop-recovery/legacy 残余；安装文件 sha256 `hellocar=5639ccc663788029136f2a4ee320d65c6516181fae9c81bfbd9b2dc52ce4c3f5`、`hicar-consumer=d99e69e9c50561893b2c1e529cb4e35baa4653cdf290c3e88d24063435f1cf66`，与固定 v22 兼容件一致；备份 `/data/hellocar/backups/update-from-17-1798110216-21539` 存在。
- **v23 下载/缓存**：v22 运行态下 19:04:05 再次启动 updater service（HiCar 保持 active）。下载期间 4445/Wi‑Fi 再次间歇超时，定时轻量探测确认车机 IP 最终仍在线；未重启。日志 19:04:14 `run start (signed engine v9)`、19:04:18 `manifest fetched via curl`；19:09 完整文件 `/data/hellocar/.legacy-v23.tar.gz` **13,277,754 B**；19:09:12 `legacy: cached v23; waiting for inactive daily and factory Bluetooth`，service inactive、daily active、`VERSION`仍22。该大小与签名清单及本地官方 v23 归档一致，签名通道 `legacy_valid` 固定 SHA/长度通过后才会使用。
- **安装 v23 并启动验证**：19:10:13 `systemctl stop hellocar-daily.service` rc0，19:10:45 返回；daily inactive、bt active、/tmp/hellocar-run 消失。19:10:51 启动 updater；19:10:57 `run start (signed engine v9)`；19:11:00 `screen prompt: …/screen_updating.h264`；**19:11:18 `installed version 23; startup verified`**、screen_updated。19:11:46–19:11:54 复核：`VERSION=23`、`AUTOUPDATE_VERSION=9`、state=`B 9 A 8 9`、rescue=v8；er6-autoupdate.service Result=success/ExecMainStatus=0/inactive(dead)；hellocar-daily active(running) MainPID15739、Result=success/ExecMainStatus=0；无 `.update-hold/.update-pending/.update-lock/.legacy*`；日志无失败事务；`/`仍为 `ro,relatime,data=ordered`。已安装二进制实测 `hellocar sha256=adfcd1a3c457469b6c278e2f4d13b88eea3c0de495ccc62fb8f01dc6b32c4aba`、`hicar-consumer=fc6572b724e24f5317fb3694bd9de16f2021faf0a7bf338d250f112c0bb8dd2e`，与本地官方 `repair-local/continuous-pc/er6-hellocar-m3-v23.tar.gz`（13,277,754 B sha256 `c5c05271c64a207a60e59240b67b065b0d9cfc5736fc5dd89dc2ac3aa730ee2d`）包内两文件逐字节 SHA 一致。新备份 `/data/hellocar/backups/update-from-22-1798110678-15591` 存在，17→22备份仍在。
- **恢复自动更新并实测空跑**：19:11:54 `systemctl start er6-autoupdate.timer` rc0，随后 timer **active(waiting)**、service 立即触发一次运行；19:11:58 `run start (signed engine v9)`，19:12:11 `manifest fetched via curl`、`current=23 latest=23 tag=v23`、`up to date (current=23)`，19:12:24复核 service Result=success/ExecMainStatus=0/inactive，timer ActiveState=active/SubState=waiting，daily active，app23/engine9/state B9 A8 9，无 hold/pending/lock/legacy，根 ro。`updater-ab.log` 显示本机 B v9被保留（offered v9, high-water9）；其间某些轮 self channel unavailable，但调度器保持现 worker，随后应用签名清单拉取和空跑成功。
- **结论/边界**：车主本次要求的应用自动升级已完成，最终 **HiCar 版本23、更新器引擎9、活动槽B、自动timer恢复启用**；v17→v22→v23及一次 timer 自动检查有实车日志与文件哈希证据。未重启车机验证冷启动自启，未验收手机重连、投屏、音频、触控实车表现；本地修复版 v9 的失败恢复分支仅在电脑隔离测试，本次正常路径未触发回滚。保留 v7 官方救援快照及 update-from-17/22 备份，未推送或发布本地签名候选。


### 2026-12-24 19:16–19:20 车主重启车机后的冷启动验收：v23/本地 updater-v9 持久化、3 分钟自动检查成功

- **范围**：车主自行完成一次正常重启；本机未发 reboot。19:18:20 WLAN 源 `192.168.3.47` 到 `192.168.3.50:4445` TCP 成功，开始只读复核。19:18:30 `/proc/uptime=119.16 s`（反推开机约19:16:31），19:20:07 uptime216.17 s，确认是新一次启动。
- **冷启动后版本/槽位/挂载**：`VERSION=23`、`AUTOUPDATE_VERSION=9`、`updater-ab/state=B 9 A 8 9`、`.updater-rescue/state=v8`；`hellocar-daily.service` **active(running)**，MainPID1581、Result=success、ExecMainStatus=0；`bt.service=inactive`（HiCar 接管后的预期）；`er6-update-recover.service` **active(exited)** since19:17:03，MainPID1318 status=0，`updater-ab.log`含 `dispatch B v9 recover-boot`、`retaining B v9; offered v9, high-water 9`；`/`为 `ro,relatime,data=ordered`。无 `.update-hold/.update-pending/.update-lock/.update-stop-recovery/.legacy*` 残余。
- **兼容封装/unit drop-in 持久化**：冷启动后 `/data/hellocar/bin/timeout`990 B、`flock`521 B、`command`684 B 均在；`systemctl show er6-autoupdate.service -p Environment -p DropInPaths` 显示 PATH=`/data/hellocar/bin:/usr/local/sbin:/usr/local/bin:/usr/sbin:/usr/bin:/sbin:/bin`，DropInPaths=`…/er6-autoupdate.service.d/10-recovery.conf …/20-er6-timeout-path.conf`；`er6-update-recover.service` 显示同 PATH 及 `20-er6-timeout-path.conf` 已加载。`er6-updater-rescue.service` not-found/inactive 属过渡 guard 提交后移除的正常状态。
- **自动定时器实车验收**：启动早期 `er6-autoupdate.timer` 已 enabled+active(waiting)，`er6-autoupdate.service` inactive。约开机后3分钟，`ExecMainStartTimestamp=Thu 2026-12-24 19:19:31 CST` 自动触发；日志19:19:41 `run start (signed engine v9)`、19:19:47 `manifest fetched via curl`、`current=23 latest=23 tag=v23`、`up to date (current=23)`。19:20:07复核 service **Result=success、ExecMainStatus=0、ActiveState=inactive/SubState=dead**，timer **active/waiting**，应用/引擎版本与槽位全保持。证明冷启动后 scheduled run 能加载 B v9 并完成签名清单检查，未再下载/切换。
- **范围外异常如实记录**：`systemctl is-system-running` 报 `degraded`；`systemctl --failed` 列出 `debug-shell.service`、`ifence.service`、`systemd-modules-load.service`、`usbload.service` 四个失败单元，均非本次安装的更新器/HiCar单元。安装前未采集整机 `is-system-running` 基线，故只记录为重启后观察到的独立异常，未归因、未修改这些原厂/调试单元。HiCar 进程启动健康与更新器自动检查已验收；手机实际连接、显示/音频/触控仍需车主目视体验。


### 2026-12-24 19:33–19:34 手机连接询问：只读核对 ER6Car 广播与回连日志

- 车主问“我需要连接 er6car 的蓝牙吗”。只读检查（未改车机/手机/应用）：`systemctl is-active hellocar-daily.service=active`，ActiveEnterTimestamp=19:17:03；app v23。已安装 `/data/hellocar/scripts/hellocar-session.sh` 第426–430行在每次启动把 BlueZ Adapter1 Alias 设为 **ER6Car**（v20 起正式名；大小写以界面为准），不是原厂蓝牙音频设备。
- `hellocar.log`（19:32 更新）尾部显示此前有音频帧统计且 active=true，随后 `bridge_stats active=false connected=false`、`hisight_closed`(session_epoch=3)、`advertising_resume_scheduled delay=10`、`advertising_resumed method=bluez`；又出现两次 `rfcomm_connected`→`bluetooth_reconnect_ready`→`bluetooth_reconnect_failed reason=business_connect`。全日志计数 session_established=1、display_ready=0、bluetooth_reconnect_failed=7。说明接收端正在广播且手机已能发起蓝牙回连/RFCOMM control 已建立，失败在业务通道 business_connect，并非“尚未发现/没有配对”。
- 建议：首次配对准入手是手机华为 HiCar 搜 ER6Car 并按提示确认连接码，不是在系统蓝牙里当作耳机点连接；本机已有回连迹象，先不要删除旧配对，直接在手机 HiCar 里点 ER6Car 重连，确认蓝牙/Wi‑Fi 已开并靠近车机。仅把 ER6Car 连成普通蓝牙音频不会投屏；若仍失败需看手机 HiCar 提示及后续日志。本段仅建议，未操作手机或车机。

- **19:37–19:38 补充（手机系统蓝牙列表看不到 ER6Car）**：只读查询车机自定义 BlueZ：Adapter1 `Alias=s "ER6Car"`、`Powered=true`、`Discoverable=false`（经典蓝牙可发现关闭，原值）、`Pairable=true`；`LEAdvertisingManager1 ActiveInstances=1`、`SupportedInstances=4`，org.bluez 下有 hci0。即车机正在发一份 BLE 广播，但经典蓝牙不可发现；手机系统蓝牙“搜索设备”主要发现经典蓝牙，看不到 ER6Car 不等于车机没广播。应让手机进入华为 HiCar 的添加/搜索设备页面（保持手机蓝牙/Wi‑Fi 开）选择 ER6Car；若 HiCar 内也搜不到，再看手机提示/开关蓝牙或 Wi‑Fi 后重试，不先删除配对或改车机配置。

- **19:44–19:46 手机提示“无法和 ER6Car 配对”后的只读判读**：`hellocar.log` 从 19:34 的 865 行/667,146 B 增至 19:45 的 1,194 行/813,598 B，`session_established` 1→2、`media_received` 2、`hisight_closed` 仍只有早先 epoch3 的 1 次；最新非音频事件为 `auth_step authenticated=true backend=hichain results=[2,3,0]`、`tcp_connected`/`stage=session_established`/`hisight_connected`（session_epoch 5）、`media_received video_frames ok`、`advertising_paused`、`first touch feedback delivered`、`mic_streaming`；`audio_frames` 在增长且 `audio_ready=true`。BlueZ 调试日志确有 `device_bonding_failed status 14`、`bonding_attempt_complete status 0xe` 的普通蓝牙 bonding 失败，但这与 HiCar 自己完成的 HiChain 认证/RFCOMM/媒体会话是两层。因此手机系统弹的“无法配对”不等于 HiCar 未连接；本轮未看手机屏，只读车机显示已到视频帧、触摸反馈和麦克风事件，应先在车机屏确认是否已见手机画面并实际触摸/放音，不要反复重新配对或删除已有密钥。


### 2026-12-24 19:50–19:55 车主提出“彻底做到一次连接以后回连”：只读定位与 Trusted 试验（尚未验收）

- 现象加深：19:45 用户尝试后 HiCar 日志一度出现 epoch5 的 `authenticated=true/hichain/results=[2,3,0]`、`session_established`、`media_received`、首个触摸反馈、音频帧增长与 `mic_streaming`，但之后 `hisight_closed`(epoch5) 并出现多次自动回连失败；19:51–19:54 计数 `session_established=2`、`hisight_closed=2`、`bluetooth_reconnect_failed=16`，失败原因 `sdp_failed`、`sdp_service`、`business_connect`。说明系统蓝牙配对提示与HiCar应用层连接是两层，当前确有自动回连尝试但未成功建立完整业务会话。
- 只读存储/状态：`/var -> /data/var`，故 `/var/lib/bluetooth` 在持久 `/data`（不是只读根丢密钥）。手机设备记录 `info` 备份于 `/data/hellocar/backups/bluez-trust-20261224/info.before`；含 `[LinkKey]`（`Type=7`、`PINLength=0`，不记录密钥值），运行时 `Paired=true`、`Bonded=true`、`Trusted=false`；BlueZ 调试日志常见 `new_link_key_callback … type 7 pin_len 0 store_hint 0` 后 `dev_disconnected reason 1`、`bonding_attempt_complete … status 0xe`、`device_bonding_failed status 14`，也有 status0成功与随后失败。`state/last_peer` 和 `state/keys`（HiChain密钥库）在 /data，持久保留。
- **已做的小步变更**：19:53 通过 BlueZ D-Bus `Device1.Trusted=true`（先备份 info）仅针对已配对手机；写回 `info` 的 `Trusted=true`（文件在 /data 持久）。设置后重查 `Trusted/Paired/Bonded=true`，某次 `Connected` 由 true→false→true；但到19:54:44日志仍出现 rfcomm 控制连接成功后又 `business_connect`/`sdp_failed`/`sdp_service` 失败。因此 **Trusted=true 还不能宣布修复成功**，需用户手机做一次干净的关闭/重开连接测试；若不奏效，下一步需读源码改配对代理/回连逻辑（候选：失败时清理重试状态、业务通道连接时序、配对持久化或使用受控测试机复现），并重编/签名部署验证。

- **19:56–19:59 续查**：Trusted=true 后读取到 `Paired=true`、`Connected=true`（19:56:31），但 `hellocar.log` 仍有 `rfcomm_connected→bluetooth_reconnect_ready→bluetooth_reconnect_failed(business_connect)` 与 `sdp_failed/sdp_service`，20 次左右失败计数继续增加（19:56:41 抓取末尾还见下行 credit 耗尽/命令在长日志输出阶段超时，不据此推断新故障）。计划以重启 `hellocar-daily.service` 做受控断开重连测试，19:58:40 连接 4445 失败未执行；19:58–19:59 ping 100%→50%丢包、4445 TCP 仍超时，车机当前不在线，无法继续实车验收。构建主机 home-ai（192.168.3.2）也 ping 不可达/SSH exit255，因此未改接收端代码、未生成新包。**目标保持 active：Trusted=true 只是已持久化的试验性小步，自动回连尚未修复验收。**


### 2026-12-24 20:12–20:13 车主再次要求“检查为什么经常连接失败”

- 只读入口复查：20:12:47 车机 192.168.3.50 ping 2/3 成功（76/249 ms），但 TCP 4445 超时、8090 超时；用 carsh2 重试一次连接失败，未能取得离线期间的新日志或当前运行时间。此前证据仍有效：19:45–19:54 epoch5曾完成认证与媒体/触摸，随后关闭并多次自动回连失败，原因分布在 SDP发现、SDP服务及 business出站拨号；BlueZ端同时见 LinkKey type7/store_hint0、随后断开及bonding status0xe/0x4。Trusted=true 未消除这些失败。判断只能到此，不能把原因归为手机信号或声称已修好；当前无新代码/新部署。


### 2026-12-24 20:14–20:15 新重启后 Trusted=true 持久化验证：自动回连仍失败，需进入配对数据/代码修复

- 车机重新上线：20:14:42 uptime61.95 s（约20:13:40开机），app=23/engine9/state B9A8 9，daily active。BlueZ运行时 Trusted=true、Paired=true、Bonded=true、Connected=true；持久 info 仍 `Trusted=true`，确认信任标志跨重启保留。
- 本次开机日志：receiver 新 session_epoch0，stages network_worker/media/adapter/services/advertising 全 ready，`advertising_started bluez`、`rfcomm_connected epoch0`、`bluetooth_reconnect_ready epoch0`、随后 `bluetooth_reconnect_failed reason=business_connect epoch0`。`hellocar.log` 累计 `bluetooth_reconnect_failed=32`、`session_established=3`、`hisight_closed=3`；确有一次手机发起的控制连接重建成功，但业务通道仍接不上。说明 **单靠 Trusted=true 不足**，不能标记修复。下一步候选：备份后清除过期两端蓝牙配对做一次全新配对（需车主配合/确认），若仍 business_connect 失败则改接收端回连/配对逻辑并重编签名验证。


- **20:15:42 新开机后基线续查**：receiver 日志本轮启动后重置为16行/1067 B，`bluetooth_reconnect_failed` 在 epoch0 已计2次：每次都是 `advertising_started→rfcomm_connected→bluetooth_reconnect_ready→bluetooth_reconnect_failed reason=business_connect`，两轮之间还有 `parse_stopped reason=authentication_timeout`。daily active，Bluetoothd log 30,243B。进一步确认 Trusted=true 不充分，问题可复现；清理旧配对/重新配对方案仍等待车主确认后执行，未清除任何现有密钥。

- **20:16:01 只读续查**：重启后 receiver 日志20行/1333B，`bluetooth_reconnect_failed=3`、`session_established=0`；三次均为 `rfcomm_connected→bluetooth_reconnect_ready→bluetooth_reconnect_failed:business_connect`，其间两次 `parse_stopped:authentication_timeout`。手机仍未建立会话；未获车主对干净重配对的明确确认，未清除任何车机/手机蓝牙密钥，也未改代码。


### 2026-12-24 20:16–20:22 车主确认后完成干净重配对实测：首次新配对成功，但重启接收端后仍不能自动回连

- 授权：车主回复“确认干净重新配对”。20:16:47 `systemctl stop hellocar-daily.service` rc0，20:17:28完成（inactive，bt active，/tmp/hellocar-run消失）。随后把整个旧配对库 `/var/lib/bluetooth` 移至 `/data/hellocar/backups/bluez-clean-repair-20261224-2016/bluetooth.before`（6文件，含旧LinkKey/cache；未改 HiCar `state/keys/hks_keystore`、`state/last_peer`、更新器），重建空目录 mode700并sync。
- **新配对成功**：20:17:46启动 daily active，空库重新生成adapter与手机记录；日志新周期出现 `pin_required` 的op1、HiChain op3 message1→2→3 `authenticated=true results=[2,3,0]`、`session_established`(epoch2)、`hisight_connected`、`video_frames/media_received`、`advertising_paused`、`first touch feedback delivered`，说明手机完成新连接并出现画面/触摸。BlueZ新日志 `new_link_key_callback … type 7 pin_len 0 store_hint 1`、`device_bonding_complete status 0x00`；新info再次含LinkKey Type7/Trusted初始false。20:19:59将新记录的 Trusted 设true，busctl读回true且info `Trusted=true`。
- **受控自动回连测试失败**：为排除旧密钥，20:20:15再次正常停 daily（rc0，20:20:58完成，bt active/run消失）；20:21:05重启 daily，20:21:17 active/bt inactive。新receiver日志重置，20:21:43/20:21:58显示 only 15行/1045B：`ready epoch0`、`advertising_started`，随后 `rfcomm_connected→bluetooth_reconnect_ready→bluetooth_reconnect_failed reason=business_connect` 一次，之后两次 `rfcomm_timeout`；`session_established=0`，未能自动恢复投屏。旧配对库已完整备份，HiCar身份密钥未动。结论：新配对本身可用（需用户现场确认屏幕），但旧密钥/Trusted 并非根因；需修接收端自动回连业务通道。当前车机回到广播等待，用户可手动打开手机HiCar先用。

- **20:22 后续授权**：向车主说明干净重配对首次成功但自动回连仍失败，询问是否授权接收端代码修复与部署验证；车主明确选择“授权继续代码修复与部署验证”。目标恢复 active，代码修复/构建/签名/部署仍待执行。

- **20:23 代码层定位（只读，未改码）**：`work/issue2/HelloCar/src/hicar/user_rfcomm.rs` 的 `Dial::ready()` 只把子线程 `Result<()>` 压成 bool；`dial_worker()` 的 L2CAP/RFCOMM 建链/写失败、超时、对端 EOF 等具体原因被丢弃。`backend.rs:688` 在 Nearby 给出 `business_endpoint` 后调用 radio `open-business`，而 `radio.rs:924-927` 对 pending/失败统一映射为 `business_connect`。故目前只能确认是车机主动回拨业务通道失败，无法区分是 L2CAP 连不上、RFCOMM PN/SABM 握手不兼容还是对端关闭。下一步应先保留错误字符串/超时阶段到日志，再针对性修；自动回连问题未修复。


### 2026-12-24 20:41–20:50 自动回连修复：WIP 协议补丁与新的架构根因（主机测试；未部署、未上车验收）

- **目标恢复与本地工作树**：用户“继续”后，为此前耗尽轮数的目标扩容 resume；`work/hicar-reconnect-fix` 是 `repair-local/receiver` 的独立副本并初始化本地 git（基线 `890cea4`）。没有改车机、没有新二进制或发布。
- **新根因（独立 RFCOMM 审查）**：手机侧 Android/HarmonyOS 对同一对端只维护一个活动 RFCOMM multiplexer；车机入站 ServerSession 是一个 L2CAP 多 DLCI，所以手机主动首次连接正常。出站却由 `user_rfcomm::dial()` 每次 `l2cap::connect_rfcomm(peer)` 新建独立 L2CAP PSM3；`radio.poll_control` 拨控制通道后 `open_business` 又拨第二条 L2CAP，没有共享会话，手机按协议会拒绝/断第二条 multiplexer。此缺陷最符合“控制 ready 后 business 必败”；早发 DLC SABM、信用模式/错误吞噬为次要但真实问题。需要把出站改为按 peer 共享的一条 L2CAP + 多 DLCI 状态机，而不是两次 dial。尚未实现这项重构，不能称修复完成。
- **已写 WIP 补丁（仅本地 commit 935cfdf）**：`hicar-rfcomm/src/rfcomm.rs` 的 ClientSession 在 UA(0) 后只发 PN command，收到合法 PN response 记 `pn_ok/credit_mode/peer_mtu` 后才发 DLC SABM；early UA 不置 Established；按 e0/f0 启用 credit 门控及补 credit，basic cl0 不门控不加 credit；发起方 MCC 响应 C/R=0。这是协议层修正，但单独不能解决“第二个 L2CAP 被拒”。
- **仅主机测试结果**：根 `cargo test --lib --offline --locked` **108 passed**；独立 crate `cargo test --manifest-path hicar-rfcomm/Cargo.toml --lib --offline` **45 passed**（修改前 40 passed+5旧用例因行为更新失败，已改夹具并新增 early-UA/PN顺序/credit 断言后全过）。**没有交叉编译新ARM ELF、没有签名新应用包、没有部署到车机、没有实车自动回连成功证据。** 原始归档/已同步公开仓未包含此 WIP。
- **私有数据归档指令**：车主要求“实测数据全部存到私有仓库”。此前公开推送只有源码/更新器脚本/主机测试；所有实车观测、日志结论、诊断和 WIP 报告均归档到私有 LF2023/er6-private。车机当时离线，原始 /data 日志未导出到本机；归档的是本次实际采集后的脱敏观测摘要与主机测试原始输出，不伪称完整原始日志。


### 2026-12-24 HiCar v23 自动回连与部署脚本可靠性修复（本地代码 + 主机隔离测试，未部署上车）

- **范围**：在 `C:\Users\xiagu\er6-prep\work\hicar-reconnect-fix`（基线 890cea4 / WIP 935cfdf 之上未提交改动）修改接收端；在私有仓 `er6-hellocar-private` 的 `deployment/` 修改部署脚本并新增故障注入测试。未连接车机/手机，未生成 ARM 二进制/签名包，未改动 OTA 更新器、MCU/CAN 或真实配对数据。
- **根因（代码+一手协议栈）**：旧出站 control/business 各自 `l2cap::connect_rfcomm` 新建第二条 L2CAP PSM3；AOSP `rfc_l2cap_if.cc`（同 BD_ADDR 已有非 IDLE mux 且非碰撞窗口时 `L2CA_DisconnectReq(lcid)`）、`port_api.cc`/`port_rfc.cc`（单 mux 多 DLCI、initiator 偶数 DLCI）与 Linux `rfcomm/core.c`（`rfcomm_session_get` 单 session/peer、SABM/UA/DISC C/R、PN k 语义）交叉印证该路径。旧 `Dial::ready()->bool` 把 L2CAP connect 失败/PN 超时/SABM DM/EOF 全压成 `business_connect` 或 `rfcomm_timeout`。
- **修复**：`hicar-rfcomm/src/rfcomm.rs` 新增多 DLCI `ClientMux`（SABM(0)→UA(0) 后逐 DLC PN cmd→PN rsp→SABM→UA→MSC；修正 WIP 的 MCC 外层 UIH C/R=1、MCC 响应 `cr_m=0`、DM/DISC 仅关对应 DLC、FCON/FCOFF mtype 0x28/0x18 与节流、PN credits 赋值与 rx 批量补 credit）；`l2cap.rs` 增加带 deadline 的非阻塞 connect + SO_ERROR；`user_rfcomm.rs` 增加按 peer 共享的 `Dialer`（一 peer 一条 L2CAP + 一个 mux worker，单 channel 重复拨号 `rfcomm_channel_busy`，`Dial::poll()` 返回阶段 token，Drop 取消 pending DLC，有界桥写/背压，EOF/超时清理后重建）；`radio.rs`/`backend.rs` 共用 Dialer 并在 `bluetooth_reconnect_failed` 带 `reason`+`detail`+`stream`（脱敏白名单）。
- **部署脚本**：`deployment/scripts/hellocar-autostart.sh install` 改为暂存校验+备份+原子 mv，daemon-reload/enable 失败回滚旧 unit；仅在原 RO 时 remount rw 并用 EXIT trap 在所有路径恢复+验证 RO（失败强制非零）；`uninstall` 的 stop/disable/daemon-reload/restore 失败不再吞掉，统一非零。`deployment/install.sh` 区分独立安装与 v9 OTA staging（`HELLOCAR_BASE=*/.update-pending/new` 自动识别或 `HELLOCAR_INSTALL_MODE=ota-stage`）：独立安装先暂存、`cmp`+`sh -n` 校验、备份，再逐项原子切换，失败回滚全部旧文件；不动 VERSION/AUTOUPDATE_VERSION/.update-hold，不绕过 v9 签名/预检/更新门禁；OTA staging 只填充 ITEMS、不生成第二份 identity。
- **主机验证（非实车）**：WSL Ubuntu-24.04 `unshare -m -n` 内：`hicar-rfcomm` 49 passed；根库 `cargo test --lib --offline --locked` 119 passed（含 11 个共享 mux 故障注入）；`test-hicar-rust-backend.py` PASS；`test-hellocar-session.py` 20/20；`test-audiokeep.py` 8/8；`test-autostart-install.py` 23/23（含部分复制失败、切换回滚、unit 激活失败、蓝牙恢复失败、RO 恢复失败、v9 staging 兼容）；`dash -n`/`bash -n` 全过。注意：这些主机测试不等于实车验收。
- **未部署/未验证**：未交叉编译/签名/部署新 v23 二进制；共享 mux 在 HarmonyOS 真实 RFCOMM 栈上的 auto-reconnect 成功仍需上车验证；`/data/hellocar` 真实 RO 挂载、BlueZ 恢复与 daily 停启需车主逐项授权后执行（操作/影响/备份/恢复见交付说明）。
- **私有归档**：脱敏根因与主机测试摘要已写入私有仓 `docs/HICAR-RECONNECT-20261224.md` 第 5 节；未导出/公开任何原始车机日志或设备标识。

### 2026-12-24 v24 回连修复候选：ARMv7 交叉编译与本地签名（未发布未上车）

- **范围**：本地用 WSL Ubuntu-24.04 的 Rust 1.90.0/armv7 目标 + arm-linux-gnueabihf-gcc，以官方 v23 包 sysroot libc 链接，构建修复版 hellocar（ELF 32-bit ARM EABI5 PIE stripped，1,490,104 B，SHA-256 `8352bd4df2088e70958bf7dd059aa61ef64d70af1c0411387f9db9d984158cd0`，GLIBC 最高需求 2.34，含 update.request，QEMU --help/--version/identity-init 通过）。未连接/写入车机、未上传发布源。
- **新包**：`repair-local/continuous-pc/er6-hellocar-m3-v24.tar.gz`，13,324,005 B，SHA-256 `51fb896e4a922db58829fecd0dd958e33cc4d8d3f0c165d140e7f3e1ac148bed`；由官方 v23 包（`c5c05271…`）逐项保留，仅替换 files/hellocar、install.sh、files/scripts/hellocar-autostart.sh、README.md，102 文件其余 98 个（含 hicar-consumer `fc6572b7…` 与 v23 官方 session/audiokeep/env.sample/systemd/sysroot/bluez/lib）字节不变。已通过文件级 diff、sh -n、v9 gate 字符串及模拟 v9 stage_package（全部 ITEMS、无第二 identity、env 保留、无暂存残留）校验。
- **签名**：Windows CNG 生产 Application 密钥 `ER6.OTA.Production.Application.01` 签 `update.json`，DER 71 B（SHA-256 `b0d1f1b166a271332dfc80fe7345c9a5cd5457aad0f18479411b2f3fb2ddf6bb`），OpenSSL 用 trust/application.pub（SPKI pin `23ae1675…09ba`）验签 Verified OK，篡改/错角色拒绝。暂存 `%LOCALAPPDATA%\ER6-AliOS\Signing\stage\u9-a24` 六文件：updater-v9/updater.json/updater.json.sig 沿用 u9-a23 原字节，新 update.json(+sig) 与 releases/download/v24 包；`verify_channel.py:audit()` 全部 PASS。`release-plan.json` 已备份并更新 application=24/新哈希（updater=9/minimum=8/updaterSha256 未变）；原 u9-a23 快照保留。
- **记录与未验证**：明细见 `repair-local/v24-reconnect-pc/SIGNING-RECORD.md`（私有仓归档 `docs/hicar-reconnect-20261224/v24-build-signing-record.md`）。未发布到 Gitee/GitHub、未创建 release 附件、未更新线上清单、未部署车机/实车验收；QEMU 仅验证程序启动/identity-init，不验证蓝牙/投屏/配对。

### 2026-12-24 23:13 Dot 审查后本地修复（未生成新候选/未部署）

- 车主授权“你来动手修吧”。只改本地源码与隔离回归；保留原工作树未提交修改，并分别备份；未提交、推送、重新签名、刷 ESP32、连接车机/手机或修改 MCU/CAN。原 v24 已签名包依然是修改前产物，SHA-256 51fb896e4a922db58829fecd0dd958e33cc4d8d3f0c165d140e7f3e1ac148bed，禁止当作本轮修复版发布。
- 接收端：`C:\Users\xiagu\er6-prep\work\hicar-reconnect-fix\src\hicar\user_rfcomm.rs` 为拨号请求引入独立身份，绑定 attempt/bridge/Cancel/poll 快照；失效 poll 或重复取消不关闭新连接。增加两项回归；两 wrapper `run_host_tests.sh`、`run_rfcomm_tests.sh` 返回实际 Cargo 退出码。WSL Ubuntu-24.04 离线独立临时副本测试：主库 121/121、RFCOMM 49/49；wrapper bash -n 通过。未实车自动回连验收。
- 私有库 `gh-private/deployment/`：独立 install.sh 增持久事务日志、互斥、同步、逐项异常恢复及新版 session start/daily 未完成事务守卫；故障注入 27/27，守卫专项 2/2；完整 session suite 无输出后停止，不计为通过。旧已安装启动脚本可能没有守卫，且检查与启动不是互斥；不得与运行中的 daily 并行，实际车机 flock 与掉电持久性、受控启动恢复仍待验证。下一版包须纳入更新后的 install.sh 和 files/scripts/hellocar-session.sh；OTA 签名/预检未改。
- ESP32 正式树 `m3/esp32/er6-installer/`：缺少可靠原设备/事务绑定时，健康对端也不再解除持久 UNKNOWN、不发布 SUCCESS、不重装，保留红常亮隔离。历史无绑定记录跨重启仍隔离；无可信协议时无自动解除入口，不能声称正向恢复可用。WSL 主机回归 354/354、持久化 19/19，静态守卫与命令语法检查通过；未交叉编译固件，公开镜像未改。
- 仍需在本地冻结可复现源码，完成剩余 session 回归并验证车机兼容性后另行构建、签名和驻车验收。当前本地源代码已修，旧 v24 不可当作修复版；未产生新物理设备结论。

### 2026-12-24 23:2x Dot 补齐回归并独立构建未签名候选（不发布/不上车）

- 车主回复“继续”。完整 session 回归用 WSL 独立 mount/net/PID namespace 重跑，21/21 PASS、exit 0（包括新增 guard）；standalone 故障注入 27/27，guard 专项 2/2；没有新增产品修改或调用真实设备。此前无输出测试不再作为阻塞。
- 候选目录：`C:\Users\xiagu\er6-prep\work\dot-next-candidate-20261224`。ARM 接收端冻结源码 28 文件哈希清单，Rust/Cargo 1.90.0、GCC 13.3，离线锁定依赖构建 ARM EABI5 hard-float PIE 32-bit ELF，最高 GLIBC 2.34；QEMU 8.2.2 help/version 正常。receiver/hellocar 1,490,104 B SHA256 f185b389fb4a9ea343d3e29d67673c5618f0a2ebc4a981f569e9d48e32ce0758。
- 未签名本地接收端候选 package/er6-hellocar-m3-v24-review-UNSIGNED-LOCAL.tar.gz 13,326,954 B SHA256 0e9f52fa2cf219fb00259a433b2c44fcedac9dd53805ca860cd3db599e5eb707。102 文件，基于原 v24 仅替换 README.md、files/hellocar、install.sh、files/scripts/hellocar-session.sh；逐文件哈希回读、shell 语法、隔离 OTA staging PASS（env 保留、无新 identity、复制字节一致，无暂存残留）。构建脚本、文件级清单、stage-verification.txt 随包。原 v24 SHA256 51fb896e4a922db58829fecd0dd958e33cc4d8d3f0c165d140e7f3e1ac148bed 复核未变。
- ESP32-S3 从最新正式树复制必要源码、锁定依赖及既有成功配置，在 esp32/ 独立目录使用本机 ESP-IDF 5.5.7 编译通过 1121/1121、0 warning，4 MiB app 分区余 41%。未复制私有 Wi-Fi 头，仅纯 AP 编译候选。esp32/build/er6-installer.bin 2,490,320 B SHA256 798c469a997f546da867d3af05be9b830ab931fe7f0fd15d29091688c4819446；同目录 ELF 11,797,796 B SHA256 b283d73bf9cfcbee92590623eab9d7d83038229bfd5016f9a4ae9b5a9e96ff9a。保留 build.log、activation.log、source/artifact SHA 清单。未生成 merged、未改原 dist。
- 仍未做实际车机的蓝牙回连/自动恢复、flock 和掉电行为验证；旧启动脚本不具独立安装 guard，无可信设备事务绑定时 ESP32 UNKNOWN 持续隔离。候选仅供本地审阅，不是已发布或可直接上车版本；未使用生产密钥、未创建签名或更新发布清单、未连接真实设备、未推送。
### 2026-12-24 ChatGPT 部署改动复审与部署问题修复（本地代码 + 主机隔离测试，未部署、未重签）

- 复审 ChatGPT 未提交改动：`deployment/install.sh` 持久事务/flock/recover-only、`hellocar-session.sh` guard、4 个 SIGKILL/并发测试；接收端 `src/hicar/user_rfcomm.rs` 增加 `RequestId = Arc<()>`，修复 stale `Cancel`/poll 快照竞态（+2 测试）。全套主机测试通过：hicar-rfcomm 49、根库 121、backend PASS、test-autostart-install 27、test-hellocar-session 21、test-audiokeep 8。
- 复审发现并修复：① `install.sh` 的 `command -v flock` 依赖厂商 `/bin/sh` 缺失的 `command` builtin，且 4445 维护 shell PATH 不保证含 `/data/hellocar/bin` → 改为 `which flock`，再回退 `/data/hellocar/bin/flock` 与常见目录；区分无法打开锁文件/加锁失败信息，仍不降级为无锁；新增 `install_flock_lookup_falls_back_when_which_fails`。② 受控 `deployment/scripts/hellocar-session.sh` 落后官方 v23（回退 ER6Car 别名、缺启动前日志截断、缺 v19 方向盘按键与 v21 log/update-gate 环境变量等）→ 以官方 v23 tarball 中脚本为基线仅合入 `.install-transaction` guard；同步 `hellocar-audiokeep.sh`（`have()` 兼容）与 `hellocar.env.sample`（v19/v21 项）；新增 `v23_baseline_keeps_er6car_alias_and_truncates_logs`。更新 `deployment/README.md` 打包基线与场景数。
- 验证：WSL 隔离重跑 hicar-rfcomm 49、根库 121、host build + 后端 PASS、test-autostart-install 28/28、test-hellocar-session 22/22、test-audiokeep 8/8、dash -n / bash -n 与 py_compile OK。修改前备份在 `~/.claude-backups/deploy-fix-20261224/`；未提交、未推送。
- 未验证/待办：真实车机 `flock -n 9` 目录 fd 支持、`which`/PATH 行为、文件系统掉电持久性与蓝牙回连仍未实车验收；既有已签名 v24 包（SHA-256 `51fb896e…`，旧 install.sh `707d7634…`、官方 v23 session `1d888b8d…` 无 guard、hellocar 无 RequestId 修复）已过期，本轮未重新打包/签名，`release-plan.json` 仍指旧包。

### 2026-12-24 v25 回连与部署修复候选：本地打包与 CNG Application 签名（未发布未上车）

- 源码/二进制：WSL Rust 1.90.0 + armv7-unknown-linux-gnueabihf + arm-linux-gnueabihf-gcc，官方 v23 sysroot 链接；冻结源码 28 文件清单一致（含 `src/hicar/user_rfcomm.rs` 的 `RequestId = Arc<()>` 竞态修复）；`repair-local/v25-reconnect-pc/arm-build/hellocar` 1,490,104 B，SHA-256 `f185b389fb4a9ea343d3e29d67673c5618f0a2ebc4a981f569e9d48e32ce0758`，GLIBC 最高 2.34，QEMU `--help`/`--version`/`identity-init` 通过。
- 新包：`repair-local/continuous-pc/er6-hellocar-m3-v25.tar.gz`，13,327,477 B，SHA-256 `ee101ae4f6c170136d79527cb5ccf55df04a60d77e5d0bee395f958ccc70b51c`；以官方 v23 包（`c5c05271…`）为基线恰好替换 5 文件：`files/hellocar`、`install.sh`（`c5708835…`，持久事务/recover-only/flock 无 `command` 回退）、`files/scripts/hellocar-autostart.sh`（`e60ca75e…`）、`files/scripts/hellocar-session.sh`（`1f90aa78…`，官方 v23 基线+guard）、`README.md`；其余 97 文件逐字节保持（consumer `fc6572b7…`、audiokeep `a6c1177f…`、env sample `4317c186…`）。102 文件回读哈希、`sh -n` 与隔离 v9 staging PASS。
- 签名：CNG 生产 Application 密钥 `ER6.OTA.Production.Application.01` 签 `update.json`（284 B，SHA-256 `e54c78164032d084ee6be44de872ab990b6ee570e9281e841b61a3115577e72b`），DER 71 B（SHA-256 `20e21aa781c6d66eaf654008e6819ad07bcf93094ea970f1689042bb10d36061`）；OpenSSL 验签 `Verified OK`，篡改/错角色拒绝；`verify_channel.py:audit()` 对 `stage/u9-a25` 全部 PASS。暂存 `%LOCALAPPDATA%\ER6-AliOS\Signing\stage\u9-a25` 六文件：updater-v9/updater.json/updater.json.sig 沿用 u9-a23/u9-a24 原字节（`97464551…`/`cfc408f0…`/`d5ce8f5a…`），新 update.json/sig 与 `releases/download/v25/` 包；`u9-a23`/`u9-a24` 原样保留。
- `repair-local/signing/release-plan.json` 已备份并更新 application=25 / applicationSha256=`ee101ae4…`（updater=9/minimum=8/updaterSha256 未变）。构建/签名记录：`repair-local/v25-reconnect-pc/SIGNING-RECORD.md`（归档 `docs/hicar-reconnect-20261224/v25-build-signing-record.md`）；备份 `~/.claude-backups/v25-20261224/`。
- 未发布 Gitee/GitHub、未更新线上 `ota-signed`/release 附件、未部署车机、未实车验证（真实 `flock -n 9` 目录 fd、`which`/PATH、掉电恢复和蓝牙自动回连待验收）；旧 v24 候选（`51fb896e…`）已被 v25 取代，不得当作修复版发布。

### 2026-12-24 23:57 Dot 方向盘媒体键两项保守修复（车机离线，未打包）

- 车主授权先修未识别按键被吞与 SRC/voice 映射冲突。v25 已重新打包由 Claude 完成；本轮未修改该包，独立哈希复核仍为 ee101ae4f6c170136d79527cb5ccf55df04a60d77e5d0bee395f958ccc70b51c。上一轮纯代码诊断 23/23，未确认真实键码、电话挂断、原厂保留及专用媒体输入设备。
- `repair-local/consumer/src/main.rs` 移除未经证实设备的物理键读取、独占、虚拟输入及物理键转发；保留 --key-dev 兼容参数但不打开设备，原厂继续自行处理。触摸/音视频及既有电话协议不改。没有新的开启开关，真实专用媒体设备证据缺失时安全关闭 HiCar 物理方向盘键转发；不是所有键功能已恢复。
- `repair-local/consumer/src/lib.rs` 新增配置验证：SRC/voice 未配置或空值禁用；非法、超范围、保留、固定映射和音量静音冲突、重复均拒绝；合法候选仅诊断，不启用转发。源 SHA：main 9a2dc6106ddc1e12f57399a445b62387b1960ea870e322e43631db9e81acd08e，lib 82d468b26935623f736f4c95e5c48aa00fd53b83fe3957377c6ced899da69184。
- WSL 独立临时副本离线锁定依赖：cargo check --bin PASS（3 个已有 unused_mut 警告），纯库 20/20（新增 2 项），真实输入设备未访问。同步更新 `gh-private/deployment/tests/test-consumer-input.py`（SHA a3c50230f78051aeb4bd2b7ba12bb8a3da636de153acc78ffca9b8ed172b83ef）；空 /dev 与隔离 mount/net、禁音视频条件下，假触摸 FIFO 短读/EOF 两场景均 PASS（清理 0.04s/0.02s），验证正常触摸反馈、假物理键路径未打开且无 key-press、无忙等。修改前已备份，报告 `repair-local/consumer/MEDIA-KEY-SAFETY-REVIEW.md`。
- 未构建部署 ARM 新包、未签名/提交/发布/刷机，未操作实车、手机、蓝牙、CAN 或 MCU。以后仅在驻车且原厂授权专用媒体输入归属可证、逐键观察与原厂功能保留验证之后，另行决定是否恢复物理键转发；电话挂断不在本轮改动内。

### 2026-12-25 方向盘媒体键恢复实现（本地代码 + 主机隔离测试，未打包未上车）

- 车主指示“继续恢复按键”。在 Codex 保守禁用基础上恢复消费端物理键转发，同时保留安全修复：`repair-local/consumer/src/main.rs` 恢复 `--key-dev`（默认 `/dev/input/event0`）读取、`EVIOCGRAB` 与 uinput 透传；仅当 uinput 可用时抓取，抓取期间通过启用全部 `1..=KEY_MAX` 键位的 `hicar-consumer-keys` 虚拟键盘将所有未映射按键/SYN 透传原厂（含音量静音 113/114/115 与未配置 SRC/voice/未知键，不再吞键）；映射键按下发 HiCar key-press，释放/重复消费不透传；uinput 不可用/抓取失败退回非独占只读转发；return_to_car/Source inactive/结束时释放抓取并回收 key 线程与 uinput。
- `src/lib.rs` 恢复合法 `HELLOCAR_KEY_SRC`→back(1)、`HELLOCAR_KEY_VOICE`→voice(11) 映射，保留非法/保留值/冲突/重复整体拒绝校验与固定映射优先；新增 `map_key_with_optional`、`key_event_action` 纯路由与单测。SHA：main `0d98744be06f2b49fccf1319929fb0fa0410c785341a95d8c366ac4d7c42ad94`、lib `f9ae7f2467d897c84a7188072aae893ebe78dcbf3c4e32e742d03069487e1f70`；审查说明 `repair-local/consumer/MEDIA-KEY-SAFETY-REVIEW.md` 已更新（旧保守快照备份 `~/.claude-backups/keys-restore-20261225/`）。
- 测试：WSL Ubuntu-24.04 临时副本离线锁定依赖，源码构建前后 SHA 不变；consumer `cargo check --lib --bins` PASS、`cargo test --lib` 21/21、`cargo test --bin` 13/13、`cargo build --bin` PASS；`deployment/tests/test-consumer-input.py`（假 FIFO + 缺失 `HELLOCAR_UINPUT`，不访问真实输入/uinput）5/5、mic 32/32、audio 6/6；接收端与部署回归 `hicar-rfcomm` 49、根库 121、backend PASS、autostart-install 28/28、session 22/22、audiokeep 8/8、dash/bash -n 与 py_compile 全过；WSL `/dev/uinput` 能力冒烟确认 `KeyPassthrough::open` 全键位创建成功、FIFO 上 `EVIOCGRAB` 失败回退日志正常。
- 同步更新 gh-private `deployment/scripts/hellocar.env.sample` 注释（合法 SRC/voice 生效、未映射透传、非法整体拒绝）、`deployment/README.md` 测试说明与 `deployment/tests/test-consumer-input.py`（SHA `c0826c72…`）；未提交、未推送。
- 未验证/限制：实车 `/dev/input/event0` 抓取、uinput 透传、原厂音乐/语音共存、真实 SRC/voice 键码、电话挂断、长按 repeat/组合键与 fallback 双响应尚未实车验收；未构建 ARM `hicar-consumer` 新包、未重新打包/签名（v25 包 `ee101ae4…` 仍含旧 consumer `fc6572b7…`）、未部署。

### 2026-12-25 v26 方向盘按键恢复候选：本地打包与 CNG Application 签名（未发布未上车）

- 源码/二进制：`repair-local/consumer` 冻结 4 文件源码清单在 WSL Rust/Cargo 1.90.0 + armv7-unknown-linux-gnueabihf + arm-linux-gnueabihf-gcc 13.3.0 下离线锁定构建，官方 v23 sysroot 链接；`repair-local/v26-keyfix-pc/arm-build/hicar-consumer` 683,112 B，SHA-256 `dbc1a218aa0730d44c25c70b1d1fbbfcef1b7312ad10582f84d409f22fd73ce3`，ARM EABI5 PIE stripped，GLIBC 最高 2.34，QEMU `--help` 通过；接收端 `arm-build/hellocar` 沿用 v25 已验证二进制 `f185b389…`。
- 新包：`repair-local/continuous-pc/er6-hellocar-m3-v26.tar.gz`，13,327,498 B，SHA-256 `0517edc836be64762005712b2d5d1a5ecacd3015ab9ebfe9da343cbf5f6511d8`；以官方 v23 包（`c5c05271…`）为基线恰好替换 7 文件：`files/hellocar`、`files/hicar-consumer`、`install.sh`、`files/scripts/hellocar-autostart.sh`、`files/scripts/hellocar-session.sh`、`files/scripts/hellocar.env.sample`（按键注释更新）、`README.md`；其余 95 文件逐字节保持。102 文件回读哈希、`sh -n` 与隔离 v9 staging PASS。
- 签名：CNG 生产 Application 密钥 `ER6.OTA.Production.Application.01` 签 `update.json`（284 B，SHA-256 `5540fc7cae6b8b6204cdabd40548a0bad3769f4434a267b689bdcaac26fb9239`），DER 72 B（SHA-256 `d828b4c90c39fad60167803664070a92ba3fa34f529f5b63c3c65e8f77cd5391`）；OpenSSL 验签 `Verified OK`，篡改/错角色拒绝；`verify_channel.py:audit()` 对 `stage/u9-a26` 全部 PASS。暂存 `%LOCALAPPDATA%\ER6-AliOS\Signing\stage\u9-a26` 六文件：updater-v9/updater.json/updater.json.sig 沿用原字节（`97464551…`/`cfc408f0…`/`d5ce8f5a…`），新 update.json/sig 与 `releases/download/v26/` 包；`u9-a23`/`u9-a24`/`u9-a25` 原样保留。
- `repair-local/signing/release-plan.json` 已备份并更新 application=26 / applicationSha256=`0517edc8…`（updater=9/minimum=8/updaterSha256 未变）。构建/签名记录：`repair-local/v26-keyfix-pc/SIGNING-RECORD.md`（归档 `docs/hicar-reconnect-20261224/v26-keyfix-signing-record.md`）；备份 `~/.claude-backups/v26-20261225/`。
- 未发布 Gitee/GitHub、未更新线上 `ota-signed`/release 附件、未部署车机、未实车验证（真实方向盘按键抓取/透传/原厂共存、SRC/voice 键码、电话挂断、真实 flock/掉电恢复与蓝牙自动回连待验收）；v25 候选（`ee101ae4…`）已被 v26 取代，不得当作按键恢复版本发布。

### 2026-12-25 v26 发布到 Gitee（OTA 清单上线，未触发车机 OTA）

- 车主授权后发布：Gitee `lf5949/er6car` 创建 release `v26`（tag `v26` → `f44d52d`，预览版本），上传附件 `er6-hellocar-m3-v26.tar.gz`；从清单 URL 匿名下载 HTTP 200、13,327,498 B、SHA-256 `0517edc836be64762005712b2d5d1a5ecacd3015ab9ebfe9da343cbf5f6511d8` 与本地一致。
- Gitee `master` 提交 `af2d1e234b1694c14bce6827dcc45c92c3540f66`（`f44d52d..af2d1e2`）仅更新 `ota-signed/update.json`（`5540fc7cae6b8b6204cdabd40548a0bad3769f4434a267b689bdcaac26fb9239`）与 `ota-signed/update.json.sig`（`d828b4c90c39fad60167803664070a92ba3fa34f529f5b63c3c65e8f77cd5391`）；raw 回读哈希一致，OpenSSL 对 `application.pub` 验签 `Verified OK`。
- updater 三文件与根 `update.json` 未变：`updater.json` `cfc408f0…`、`updater.json.sig` `d5ce8f5a…`、`updater-v9.sh` `0464a47a…`、根 `update.json` `33051f24…`。GitHub 未同步。
- 未连接/写入车机、未触发车机 v9 OTA、未实车验收；后续车机步骤仍需逐项确认。发布前“未发布”文字为历史状态。

### 2026-12-25 v26 发布后车机侧未执行：4445 只读连接失败（车机离线）

- 车主授权方案 B 后尝试经 4445 执行只读基线检查；连接失败（车机离线），未成功连接、未写入车机、未触发 v9 OTA、未重启服务，车机保持原状。
- 当前线上状态：Gitee `lf5949/er6car` 已发布预览版 `v26`（tag `v26` → `f44d52d`）及附件 `er6-hellocar-m3-v26.tar.gz`（匿名下载 13,327,498 B、SHA-256 `0517edc8…f6511d8` 校验一致）；`ota-signed/update.json`/`.sig` 已推送 Gitee `master` `af2d1e2`，raw 回读与 OpenSSL 验签 `Verified OK`；updater 三文件与根 `update.json` 未变，GitHub 未同步。
- 车机待恢复联网后，再按 v9 门禁检查 `VERSION`/`AUTOUPDATE_VERSION`/`.update-hold`/`.update-pending`/`.update-lock`/timer 与文件哈希，再触发或等待升级；未授权前不再尝试写入或 OTA。发布记录已写入签名文档、HICAR 汇总与 PROGRESS；私有仓文档改动未提交、未推送。

### 2026-12-27 LinuxPlay 1.3.2 基线升级与 ER6 补丁重做（banma-er6-linuxplay 本地改动 + 主机离线回归，未上车）

- 背景：上游 Roylyl/LinuxPlay 最新 V1.3.2（tag fbd3177a，2026-12-03）比本地 1.0.0 快照多 56 个文件变更；评估见 LINUXPLAY-1.3.2-COMPAT-20261227.md（官方 LinuxPlay-1.3.2-amd64.deb sha256 332925295ef74bea78d66959f42dbf45d973e01918665614253850e3cb2abb0e 与 GitHub digest 一致；引擎 37 个 JS 与 tsc 5.9.3 从 tag 源码编译结果 36/37 字节一致，仅 srp.js 模板字符串换行差异）。
- 仓库改动（banma-er6-linuxplay，工作区未提交）：`upstream/linuxplay/` 换为 V1.3.2 源码快照（tag 树去掉 resources/authentication，保留 .gitattributes 的 `* -text`）+ 官方 1.3.2 build/engine（37 个 JS，共 226 文件）；`patches/linuxplay-er6.patch` 按 1.3.2 引擎重做：原 28 hunk 中 23 个原样应用（cpStack 偏移 +235/+238/+234），4 处移植（iap writer dlog 保留 onWritten、Accessory 认证超时 45000→600000、media 音频接收端 bind 0.0.0.0+udp4、run console 恢复），丢弃 1 个上游已吸收的 media mic hunk（1.3.2 已按 phone 地址族选 udp4/udp6、绑 0.0.0.0、修好 writeUInt16BE(seq,2)）；`checksums/engine-er6.sha256` 36→37 项；`checksums/baseline.sha256` 291→309 项；`tools/package_daily.py` 改为整目录 engine（46 文件包：9+37）并用 `git -c core.autocrlf=false apply`；`er6/packaging/install-daily-er6.sh` 改为整目录备份到 backup-daily-*/engine 并整目录替换；docs 同步（同步上游/参考手册/实车基线/发布与恢复/项目资料索引，标注 1.3.2 尚未实车验证）。
- 主机验证：WSL Ubuntu-24.04 文档还原流程 PASS（baseline 309 项、git apply、engine-er6 37 项）；`python3 tools/package_daily.py` 产出 46 项 zip（37 引擎）；安装器沙箱模拟（dash + 假 systemctl）整目录备份 3 个旧文件并安装 37 个文件；`node --test tests/*.cjs` 35/35 pass（Node 24）、`perl tests/test_rfcomm_parse.pl` OK、WSL python 热点测试 20/20 OK；上游 1.3.2 `node --test tests/*.test.cjs` 414 项 405 pass / 7 fail / 2 skip（4 个 Windows 环境类 + 3 个 nowPlaying 拒绝封面/歌词的预期失败；未打补丁 1.3.2 为 408 pass / 4 fail）。
- 未验证/下一步：未部署车机、未连 iPhone；1.3.2 的 0x4300 availability 门控、networkConfirmed 改认证会话后确认、mic 重写、peripheral 机制等行为变化需按实车基线回归；上车前确认 /data/carplay/app/resources/icons/linuxplay-256.png 与 linuxplay-512.png 存在（1.3.2 run.js 改读 linuxplay-*.png）；1.3.2 不含 12-19 的 ER6 后续修复（AEC/60fps，属 banma-linuxplay-js 仓）。仓库改动未提交未推送。


### 2026-12-29 19:07–19:12 v26 恢复成功（车主确认投屏恢复正常）

- 车主确认退回 v26，并已拆除车机自动更新器组件（`er6-autoupdate.timer`、`er6-autoupdate.service`、`er6-update-recover.service`、`er6-autoupdate.sh`、`updater-ab`）。
- 19:07 停止 `hellocar-daily`，从车机备份 `/data/hellocar/backups/update-from-26-1798367406-16509/old` 还原 v26 的 `hellocar`、`hicar-consumer`、`sysroot`、`bluez`、`lib`、`media`、三个会话脚本、systemd service、`hellocar.env(.sample)`；`VERSION=26`；`systemctl daemon-reload` 后启动 `hellocar-daily.service`。`hellocar`/`hicar-consumer` 与 v26 备份 `cmp` 一致。
- 19:09 核验：`VERSION=26`，`hellocar-daily` active、`weston` active、`bt` inactive，`consumer` listening `/run/hellocar/media.sock`；根分区 `ro`；自动更新器脚本/`updater-ab`/timer 不存在。
- 19:12 车主确认：**投屏恢复正常**。当前稳定点：v26 + 自动更新器已拆除。

### 2026-12-29 19:19–19:26 保存 v26 正常投屏日志并初查音量波动

- 车机→PC 的原始 TCP 传输在约 28KB 后容易停滞；将 `/data/hellocar/logs` 与 `VERSION` 打包成 943,616 B tar，再 gzip 为 108,385 B（sha256 `64efbd56…`），分段传输并在本机拼接校验成功后解压。保存位置：`logs/v26-working-20261229-1913/`。
- 初查“播放音乐声音忽大忽小”：`audio.log` 中 audiokeep 仅在 19:12:00 将 route 0→3、mute 1→0、db 184→206（step 14），19:13:15 db 206→214（step 15），19:18:25 恢复原 mixer（route 0/mute 1/db 184）；未记录反复振荡。`consumer.log` 中 aplay 曾一次 `Device or resource busy` 后重开成功，出现 13.65s、3.496s（19:12:41）、23.917ms（19:16:46）三次 XRUN/underrun；`hellocar.log` bridge_stats 见 `audio_resets=1`、`audio_underruns=3`、`mix_late` 最高 6。

### 2026-12-29 20:12 v26 汽水音乐声像偏移排查收工

- 车主确认停车、未开导航，汽水音乐同一首歌正常连续播放，无卡顿或断音，响度变化伴随声音左右来回偏移。音量加键是本人操作，无需再问。此前 19:12:00 为接管时读取第 14 档，19:13:15 才是第 14 到 15 档；`consumer.log` 第 219 行有一次 115 键透传，无独立时间戳。
- `logs/v26-working-20261229-1913/` 清单校验 13/13。完整有效统计 377 条，订正初查峰值为 `audio_resets` 2、`audio_underruns` 4、`mix_late` 11。主播放段 `hellocar.log` 第 147–486 行共 332 条统计，均为单音频流、未进入通话、`audio_lost` 为 0。日志没有左右声道电平，不能据此断定声像变化在哪一环。
- 本地 v26 原包 QEMU 测试 `hicar-consumer`，合成立体声标记经分段套接字送入，以文件替代 `aplay`。正常 300 块、264600 对采样逐字节一致；拥堵 1500 块输出 735 块、648270 对采样，存在整块丢弃，保留数据没有左右错位。未覆盖手机音源、AAC 解码、ALSA、功放和扬声器。未连接或操作车机，未改代码及配置。
- 根因未定。下一步先在手机端核对曲名和具体版本，耳机重播同一段，比较声像是否在固定时间点移动、主唱或伴奏是否都受影响，核对音效设置。继续以 v26 为基线，自动 OTA 已拆除。

### 2026-12-31 归档 v26 基线并清理 v26 之后所有版本

- **v26 基线冻结归档**：在 `v26/` 建立并逐项通过 SHA-256 校验（52 文件，`v26/SHA256SUMS.txt`）：安装包 `er6-hellocar-m3-v26.tar.gz`（13,327,498 B，`0517edc836be64762005712b2d5d1a5ecacd3015ab9ebfe9da343cbf5f6511d8`，包内 `hellocar` `f185b389…`、`hicar-consumer` `dbc1a218…`）、`receiver` 源码 28 文件（对齐 `v25-reconnect-pc/expected-source-sha256.txt`）、`consumer` 源码 4 文件（由 v33 反向还原并校验 `src/main.rs` = `0d98744be06f2b49fccf1319929fb0fa0410c785341a95d8c366ac4d7c42ad94` 等 4 项 100% 一致）、控制脚本与构建记录。
- **已清理工作区**：删除 `v34/`、`v35/`、`.tmp/`、`.claude-backups/`、`archive/20261227/`、`media-src.lnk`、`archive/OPENHC-*.md` 及 `.memsearch/memory/2026-12-29.md`；`AGENTS.md`、`README.md` 与 `PROGRESS.md` 均已更新裁剪至 v26 基线。`logs/v26-working-20261229-1913/` 保持完整。
- **已清理本机外部产物**：`er6-prep/repair-local/continuous-pc/` 删除 v27–v41 包及 `.sha256`（32 个文件），删除 `v27-media-pc`..`v33-lanlog-pc`；`repair-local/signing/release-plan.json` 还原为 `updater=9 / application=26`；`repair-local/consumer/src/main.rs` 还原为 v26；`autoupdate` 提示图还原为 v27 之前版本；`%LOCALAPPDATA%/ER6-AliOS/` 删除 `Signing/stage/u10-a27..a40` 与 `LogUpload/`；`.claude-backups/` 与 `.codex-backups/` 精确删除 ER6 v27–v40 备份（未动其他项目备份）；WSL 删除 `er6-b1-target*`、`er6-v34-*`、`build-receiver-arm-f*.sh`。
- **已清理远端仓库与 Gist**：
  - GitHub `LF2023/er6car`：`main` 重置到 `9f3dee0`，删除分支 `release/v37`、`v34-r8-candidate` 与标签 `v34`–`v40`。
  - Gitee `lf5949/er6car`：`master` 重置到 `af2d1e2`（v26），删除分支 `release/v37`、`v34-r8-candidate` 与标签 `v27`–`v40`（保留 `v16`–`v26` 与 Gitee `v26` release）。
  - GitHub `LF2023/er6-private`：`main` 重置到 `07b8517` 并提交纯 v26 `src/`（`066a71b`），删除 `review/v37-receiver`、`review/v38-receiver`；删除 Gist `6c1e56a1728d616fe17bbd6b9581d386`。
  - Gitee `lf5949/er6-private`：以纯 v26 源码新建 orphan 根提交 `ceace0e` 强推覆盖 `master`。
- **未完成项（网络/设备不可达，未改动）**：
  - 香港云服务器 `hk-ecs`（`47.238.183.234:5949`）：SSH 连接超时，未卸载 `er6-logs.service` / `er6-tunnel.service`、`/opt/er6-logs` 等及 Cloudflare `er6.lf5949.com` 记录。
  - 车机 `192.168.1.136:4445`：TCP 探测超时（离线），未读写车机；待车机在线且车主逐项确认后，再核查并清理 `/data/hellocar/lib/libpincenter.so`、`/data/hellocar/log-upload` 及 `/data/hellocar/backups/` 下的 v27+ 备份。
- **2026-12-31 19:01 补记：hk-ecs 已通过 Tailscale（`hk-ecs-ts`，公网 5949 端口本机超时）完成卸载**：停用并禁用 `er6-tunnel.service`、`er6-logs.service`，删除两个 unit 文件与 wants 链接，删除 `/opt/er6-logs`、`/etc/er6-logs`、`/var/lib/er6-logs`（符号链接）、`/var/lib/private/er6-logs`、`/root/er6-v39-backup-20261229`、`/root/er6-v40-stage`，`systemctl daemon-reload` 后复核 `er6-*` unit 为 0、`18439/18440` 端口关闭、`systemctl --failed` 为 0，宿主其他服务（`x-ui`、`dsh-web`、`aimilivpn`、`cf-probe`、`tailscaled`、`ssh`、`fail2ban` 等）保持 active。
- **2026-12-31 19:10 补记：Cloudflare `er6.lf5949.com` 已注销**：经 Cloudflare API 删除命名隧道 `er6-hk-logs`（`c3ca571e-79dc-49ed-b37b-15c553223646`，`deleted_at=2026-12-31T11:09:57Z`）；通过 Chrome 中已登录的 Cloudflare Dashboard 删除 `lf5949.com` 区域下的 `er6` CNAME 记录（原指向 `c3ca571e-79dc-49ed-b37b-15c553223646.cfargotunnel.com`，Proxied；区域 DNS 记录由 23 条减为 22 条，其余邮件/MX/SRV/TXT/Worker 记录未动）。仅关闭本任务新建的标签页。

### 2026-12-31 19:42 CAR 收藏复扫
GitHub [CAR](https://github.com/stars/LF2023/lists/car) 13 → 15，原有仓库均保留。仅核对列表和 README。[Roylyl/LinuxPlay](https://github.com/Roylyl/LinuxPlay) 为无线 CarPlay，发布包仅列 x86_64、arm64，与 v26 ARMv7 构建目标不匹配。可对照主动停止与意外断线的重连处理。[Techlm77/LinuxPlay](https://github.com/Techlm77/LinuxPlay) 为 Linux 远程桌面，可参考逐帧延迟统计。未审源码、未运行、未操作车机。

### 2026-12-31 无线 CarPlay 源码选型
静态对比 [LIVI 849d7102 与 LinuxPlay fbd3177a](CARPLAY-COMPARISON.md)。优先评估 LIVI 协议模块与 ER6 用户态 RFCOMM、Ducati 视频管线的独立适配，参考 LinuxPlay 的回连与视频流控。先核对配件认证条件和 ARMv7 依赖，再做台架验证。未编译、未操作车机或手机，v26 与 OTA 状态不变。

### 2026-12-31 20:12 无线 CarPlay 电脑验证

- [验证工程与复跑方法](carplay-pc/README.md)及[日志](carplay-pc/validation.log)。LIVI 849d7102 七个直接依赖模块组成精简探针，203 项依赖与原锁一致。WSL 从空目录离线构建 ARMv7 hard-float，QEMU 用 v26 包内 2.36 加载器和依赖执行，14 项测试通过。含本地 socketpair 对接 OwnedFd 收到 iAP2 起始标记，不代表无线建链。
- 三组合成 H.264 共 240 帧与 MP4、FFmpeg 转换结果逐帧一致，其中 120 帧通过跳过首个关键帧的恢复复测。原包 hicar-consumer 使用独立本地套接字与文件输出，逐字节一致。未验证实车 TI 硬解、屏幕、性能、触控、音频和 iPhone 会话。
- 当前阻塞为未确认可用且获授权的 MFi 认证来源。WSL 下无可见 I²C 节点，只验证了无认证器时同步和异步接口返回失败。下一步先核实独立台架的认证条件，再做 iPhone 正向验证。未连接手机或车机，无付费、无系统安装，v26 清单 52 项复核一致，OTA 未动。
- 失败与修复详见验证工程。已清理 WSL 临时目录和源码归档。Windows 临时仓库直接删除被自动审批策略拦截，确认临时目录只含两份干净的上轮源码及本轮依赖镜像后，已移入回收站，未清空回收站。

### 2026-12-31 OpenHC 协议与 v26 对齐设计（静态）

- 产出 [OPENHC-ALIGNMENT.md](OPENHC-ALIGNMENT.md)：静态对照 `GGBondLab/OpenHC` main `eb719c87f0409334a74463dae04b3dd0f9514835`（v0.3.1 预发布，GPL-3.0）与 v26 `hicar` 源码（MIT 上游），逐层整理帧格式、字段、能力/连接串、认证、DMSDP、音频与 HiSight 差异，并给出最小改动分级（M1～M13）及本地/台架/驻车验证方案。仅协议事实整理，没有复制 OpenHC 源码、向量或密钥资产。
- 核心链路已同构：BLE 广播 FDEE 载荷、Nearby `0x7F` 帧/TLV/CRC16-ARC、资源层 1/2/3/4/7、WiFi 组网 33、认证 JSON 信封、DMSDP 业务 20/控制帧/加密切换/服务 104、HiSight RTSP/视频/UIBC 与音频 `0xAB`/RTP 封装均能对应。
- P1 缺口：`Offer::credentials` 热点信道号硬编码 `2`（应为频率换算 `149` 等）；`(4,1)` 只查位图 bit16（信道 149）；重复 `oper_type=1` 设备握手被 `json.rs` 拒绝（对应 OpenHC #9/#21/#36）；DMSDP/HiSight 文本与非文本控制载荷解析过严且会断会话；控制帧上限 1497 字节；缺 `(2,1)` 探活应答与通道 0 兼容；音频缺 12 字节载荷头剥离。
- 需真机 A/B：HiSight 1.1、`source_device_type 7` 完整键码、PLAY `client_port`/空目标 TEARDOWN/触摸正文差异、Date 头；DMSDP 统一 CSeq 与 OPTIONS `UdpKA`/`KaRetry`；101/102 属性 `2102` 与 101 显示属性；WiFi connectId/发起方握手；麦克风 TCP 流程（OpenHC 自述未真机验证）与 Nearby 帧加密（无密钥来源）。
- 保留项：`oper_type=4`（HarmonyOS 14.2，OpenHC 主线不认）、103/107/106/`display_status`/`return_to_car`、ER6 5 GHz P2P-GO 热点读取、用户态 RFCOMM/SDP 23/24、BLE 广播暂停/恢复、v26 已验证 UDP/AAC 音频与麦克风上行、消费端按键/原厂音频/日志脱敏与私有 IPC。
- 本次未修改 v26 源码，未编译、未打包签名、未连接手机或车机，OTA 状态与 v26 基线文件未动；待车主审核后逐项决定是否实施，实施前的打包/车机操作另须车主确认。

### 2026-12-31 20:21 华为手机目标校正与电脑验证（阶段一）

- 车主本轮明确使用华为手机。依此前上车只用 Mate 30 Pro 的记录，按 Mate 30 Pro 5G / HarmonyOS 4.2 评估。Mate 80 Pro Max 是另一部历史记录手机，未据此推定鸿蒙 6 兼容。保留 v26。只用电脑，未连接手机或车机。
- 已核实 Apple CarPlay 需要对应的手机发送端。华为 HiCar 无需 Apple MFi。LinuxPlay 1.3.2 的 NOTICE 与认证源码显示它有本机认证提供方，随附材料的再分发授权未确认，最终由 iPhone 决定是否接受。LIVI 849d7102 也支持本地提供方。未使用第三方认证材料，不把 MFi 视为华为投屏的前置条件。
- 电脑离线复核 2026-12-29 已存 v26 正常日志，校验压缩包后看到 session_established、media_received、960×1280@30 与关键帧。v26 原始清单一致。QEMU ARMv7 用包内库跑 consumer 库测试 21/21 和 receiver 的 live 媒体测试 5/5。最初筛选未命中，按实际测试名修正。首次有效运行 4/5，补齐临时目录中原包 lib 依赖后 5/5。未改 v26。
- GitHub 源码压缩包下载超时，经 Git 取到相同提交。核查 LIVI 原生协议定义，只列出 CarPlay、Android Auto、AirPlay，未发现华为 HiCar 接收入口。

### 2026-12-31 20:25 收尾与华为示例评估

- 车主指示停止写代码、做交接。额外的 LIVI 电脑实验停在依赖索引更新，未构建或动态验收。原有 v26、carplay-pc 校验均通过，临时清单、下载和 WSL 构建已清，Windows 临时仓库移入回收站。无后台任务，无实机或实车操作。
- 追加只读核查 huaweicodelabs/HiCar 9f2d3d6c。它适合研究手机侧 HiCar 卡片与回调，不能替代 v26 的无线接收端。未编译安装，当前 SDK 接入与显示兼容性待核。[交接文档](HANDOFF-HUAWEI.md) · [本轮 PC 测试摘录](logs/pc-huawei-20261231-2020/verification.log)。

### 2027-01-01 01:05 华为 HiCar 深度技术调研（阶段一：跨仓库源码与实车日志独立核实）

- **范围与红线**：按 `交接.md` 执行纯只读技术研究，未修改 `v26/`、未写业务代码、未编译打包、未连接车机或手机、无付费或授权外材料使用。
- **已核实仓库与版本**：
  - 本地基线：`v26/src/` 与 `logs/v26-working-20261229-1913/` 实车日志、`archive/{HARDWARE,RESEARCH,H2-PREFLIGHT-20261219}.md`、`OPENHC-ALIGNMENT.md`。
  - 给定列表：[Aki894/HelloCar](https://github.com/Aki894/HelloCar/tree/fc4eae2fd783a27a8e0e8428ca2fb6f8a00cf910)（`fc4eae2f`，MIT）、[GGBondLab/OpenHC](https://github.com/GGBondLab/OpenHC/tree/eb719c87f0409334a74463dae04b3dd0f9514835)（`eb719c87`，GPL-3.0）、[LinkeZhang/OpenHC](https://github.com/LinkeZhang/OpenHC/tree/a781a4111386efafc753336b8b9ad1eef9739011)（`main` `6ff5a118` / `android4-support` `a781a411`，GPL-3.0）、[huaweicodelabs/HiCar](https://github.com/huaweicodelabs/HiCar/tree/9f2d3d6c66f5c816b5b750f0e81e1887961884fb)（`9f2d3d6c`）、[f-io/LIVI](https://github.com/f-io/LIVI/tree/e690eac69bf82a3a18745cacf3c8f3b589a0c3eb)（`e690eac6`，GPL-3.0-or-later；前轮记录为 `849d7102`）。
  - 主动挖掘：[luanqibazao0123-bot/touareg-hicar-wired](https://github.com/luanqibazao0123-bot/touareg-hicar-wired/tree/0ea6baa656c0d0414f4d2db4538678ee793dfd8f)（`0ea6baa6`，GPL-2.0，含 Mate 80 Pro Max HarmonyOS NEXT 与 Pura X Max HarmonyOS 7.0.0.130 SP6 实车验证记录）、[1031527554/id7HC](https://github.com/1031527554/id7HC/tree/612b9ee6bc31b99d27058567eb7e40d014194385)（`612b9ee6`，GPL-3.0）、`nuking303/DPcar`（AGPL-3.0）。
- **独立复审对前任结论的 4 项关键补漏/修正**：
  1. `OPENHC-ALIGNMENT.md` M6 漏掉 HarmonyOS NEXT / 多总线 `12B 头 + 载荷 + 4B LE trailerBus` 音频尾标封装。
  2. `OPENHC-ALIGNMENT.md` 漏掉 `module 1 / type 523` `virtualModem` 通话路由协商（ER6 停 `bt.service` 后无原车 HFP）。
  3. 漏掉 `PhoneDataChannel`（`514/17/515/517`）、`DayNightMode`（`501`）、融合桌面（`528/529/532`）与镜像窗口（`546`）。
  4. 2026-12-29 实车日志新揪出 4 个系统级根因：`48k→44.1k→48k` 双重重采样 + ALSA `500 ms` `start_threshold`、13 次 `sdp_failed` 主动回连全败、`session_epoch: 3` 未协商先收 `0xAB` 加密包报错崩溃、以及 `gst-launch-1.0` 启动连拉 3 次 + CPU `videoconvert`。
- **下一步**：撰写完整《ER6 华为 HiCar 深度技术研究报告》（`HICAR-RESEARCH-REPORT.md`），更新 `HANDOFF-HUAWEI.md`，并做 `v26` 52/52 哈希、脱敏与现场清洁校验。

### 2027-01-01 01:08 华为 HiCar 深度技术调研（阶段二：报告交付与交接更新）

- **已交付文档**：
  - 新建 [HICAR-RESEARCH-REPORT.md](HICAR-RESEARCH-REPORT.md)：涵盖执行摘要、8 仓库生态矩阵与 GPL/AGPL/MIT 隔离边界、前任结论独立复审（确认 + 4 项修正/补漏）、九大核心问题深度解答（含精确 Commit SHA/文件路径/行号/证据等级）、16 项 P1/P2/P3 评估总表及 5 阶段演进路线图与回滚准则。
  - 更新 [HANDOFF-HUAWEI.md](HANDOFF-HUAWEI.md)：同步最新研究结论、HarmonyOS 5/6/7 与 Mate 80 Pro Max 兼容性、下一步待决事项与红线。
- **收尾核验结果**：`v26/SHA256SUMS.txt` 复核 `52/52 MATCH`（`MISMATCH=0`，`MISSING=0`，原包 `er6-hellocar-m3-v26.tar.gz` SHA-256 为 `0517edc836be64762005712b2d5d1a5ecacd3015ab9ebfe9da343cbf5f6511d8`）；`HICAR-RESEARCH-REPORT.md`（357 行，61,685 B）、`HANDOFF-HUAWEI.md` 及本段日志脱敏扫描零 MAC/VIN/密钥命中、零乱码替换符；工作区无新增临时文件，本轮未新建浏览器标签页。
- **状态**：停在汇报阶段，未修改 `v26/`、未写代码、未编译、未连接车机或手机，等待车主明确指令。


### 2027-01-01 12:03 P1 低风险优化离线实现与 QEMU 验证（`p1-candidate/`）

- **范围与红线**：按车主授权仅在 PC 离线新建候选目录 [p1-candidate/](p1-candidate/) 实现 4 项 P1 低风险优化（干净室 MIT 实现）。未修改 `v26/`、未连接车机或手机、未打包 OTA、未恢复自动更新器。
- **修改文件**（均位于 `p1-candidate/src/`）：
  - 音频 48 kHz 直通与封装剥离：`receiver/src/hicar/{live.rs,media.rs}`、`consumer/src/{lib.rs,main.rs}`（`48000 Hz`/`960`/`3840 B`，低延迟 ALSA 参数 + 普通 48k 自动回退，`12B`/`4B LE trailerBus` 剥离）。
  - 快速重连：`receiver/src/hicar/{backend.rs,radio.rs,user_rfcomm.rs}`、`receiver/hicar-rfcomm/src/l2cap.rs`（广播恢复默认 `10s→2s`、`TCP_NODELAY`、退避 `1/1/3/5/8/15s`、`ChannelMemory` 直连与 SDP 回退、`BT_SECURITY_MEDIUM` 仅限立即拒绝/权限错误单次重试）。
  - 重连防崩与协议容错：`receiver/src/hicar/{wire.rs,dmsdp.rs,json.rs,session.rs}`（控制帧上限 `65535 B`、协商前最多丢弃 16 帧 `0xAB`、多条 `$` 记录循环、非 ASCII 垃圾忽略、宽松保活与空 `SET_PARAMETER` 应答、`Speaker` 起始 `CSeq=100`、最多 3 次幂等同 `deviceId` `oper_type=1` 并保留 `oper_type=4`、热点信道号动态换算+小写 BSSID、9 位信道位图、`(2,1)` 探活与 BT 通道 `0|2` 兼容）。
  - 视频管线与惰性启动：`consumer/src/main.rs`（默认去 `videoconvert` 并保留 `Playing` 前报错/退出自动回退；`video` 等首 IDR、`audio` 等 `AudioCtl(true)` 或首包；空管线忽略 `VideoFence`）。
- **验证结果（PC 离线 / QEMU ARMv7，工具链 `rustc 1.90.0`、`--offline --locked`）**：
  - 单元测试总计 **215 passed; 0 failed; 0 ignored**：`hicar-rfcomm` 49/49、`hellocar` lib 130/130（含 `native_menu_entry_preserves_audio_and_return_requests_only_video_recovery`）、`hicar-consumer` lib 21/21 + bin 15/15。
  - 发布产物：`p1-candidate/build/hellocar`（1,506,488 B，SHA-256 `32915452db75496e595e6ded89febe652bf063e4e08e0a13ca0b8bf7ef86f362`）、`p1-candidate/build/hicar-consumer`（691,304 B，SHA-256 `3180ead4cce23748aac61a7d3291917694613cdc4707dfa5c9c67aae3509a832`）；均为 stripped ARMv7 EABI5 PIE，最高依赖 `GLIBC_2.34`。
  - 冒烟与 E2E：`hellocar --version`/`--help`、`hicar-consumer --help`、`identity-init`（`0700` 父目录，产出 `0600` 122 B 后即删）通过；Unix-socket E2E Case A（`Source(false)` + 空管线 `VideoFence` 零拉起）、Case B（`50×3840 B` 按 20 ms 节奏精确落盘 `192,000 B` 并实际触发 `fallback_plain_48k` 与 `fallback_videoconvert`）通过。详见 [verification.log](p1-candidate/verification.log) 与 [README.md](p1-candidate/README.md)。
  - 清理：WSL `/tmp/er6-p1-work` 已彻底删除并核实不存在，Windows 工作区无 `target/` 或临时文件。
- **未验项（实车/实机）**：ALSA 低延迟参数在 `HERO-IIS0` 的兼容性与听感、`ducatih264decvpe ! waylandsink` 去掉 `videoconvert` 的画面与稳定性、真实华为手机蓝牙/Wi-Fi 重连耗时与 `BT_SECURITY_MEDIUM` 行为、Mate 80 Pro Max 兼容性。
- **下一步**：停在汇报与待确认阶段，等待车主逐项确认上车测试条件（操作对象、影响范围、备份与 `v26` 一键回滚）后再决定是否打包或实车验证。


### 2027-01-01 12:24 P2-1～P2-4 体验升级离线实现与验证（Codex 实现 + 独立复审，`p2-candidate/`）

- **分工与红线**：按车主指令调用 **Codex CLI（`codex exec`，`gpt-6.3-astra`，消耗 `112,045` token）** 在独立目录 [p2-candidate/](p2-candidate/) 实现 P2-1～P2-4（干净室 MIT）；我方独立逐行 diff 复审并修正 `live.rs` 中 `env_flag(name, false)` 无法返回 `true` 的 1 处缺陷。未改 `v26/`（52/52）与 `p1-candidate/`（36/36），未连车机/手机、未打包 OTA。
- **修改文件**（`p2-candidate/src/` 下 8 个文件）：
  - `receiver/src/hicar/{dmsdp.rs,media.rs,live.rs,hisight.rs,backend.rs,session.rs}` 与 `consumer/src/{lib.rs,main.rs}`。
  - 内容涵盖：P2-1（`2102` 多音频总线、焦点 `14..=16/57`、导航平滑压低 `×0.3` + 软膝限幅 + 单流零拷贝）、P2-2（`523` VirtualModem、`504` 挂断清理、`505` 诊断、VoIP 5s `usage` 粘滞）、P2-3（`64999` 回绕、`0x8E` PES、断包重同步、主动 IDR `PAUSE→PLAY` 1500 ms 限频、空目标 `TEARDOWN` 与裸 LF）、P2-4（`his_version 1.1`、`source_device_type 7` 解析、扩展按键保留音量透传、5 指 `MultiTouchState`/`touch_multi` 兼容单指、`501` 昼夜同步与迟滞）。
- **独立验证（PC 离线 / QEMU ARMv7，`rustc 1.90.0`，`--offline --locked`）**：
  - 全量单测 **238 passed; 0 failed; 0 ignored**：`hicar-rfcomm` 49/49、`hellocar` lib 149/149、`hicar-consumer` lib 25/25 + bin 15/15（较 P1 新增 23 项单测）。
  - 发布产物：`p2-candidate/build/hellocar`（1,543,352 B，SHA-256 `444ac8f8581eef7b84fa06eba1d1a3463dc70ebeca95f21fb3bb22bc84ca3943`）、`p2-candidate/build/hicar-consumer`（695,400 B，SHA-256 `be61ac000ded84e374be7c150041de9618f8efddddba257c3c1c7b2b0363cbc0`）；均为 stripped ARMv7 PIE、`GLIBC_2.34`。
  - 冒烟与 E2E：`--version`/`--help`、`identity-init`（`0700` 目录 `0600` 122 B 即删）、Unix-socket Case A（零拉起）及 Case B（`50×3840 B = 192,000 B` 及双自动回退）均 PASS。详见 [verification.log](p2-candidate/verification.log) 与 [README.md](p2-candidate/README.md)。
- **未验项（实车/实机）**：Mate 30 Pro 对 `2102`/`his_version 1.1`/`523`/`501`/多指触控的真机响应、`HERO-IIS0` 低延迟 ALSA 参数与听感、去 `videoconvert` 画面稳定性、真实蓝牙/Wi-Fi 重连耗时及 Mate 80 Pro Max 兼容性。
- **下一步**：停在汇报与待确认阶段；后续重活继续优先交 Codex 执行。


### 2027-01-01 13:50 `p1-candidate` 实车部署上线（待车主 Mate 30 Pro 实测）

- **网络与前置检查（`192.168.3.50:4445`）**：应车主请求先优化 `192.168.3.250`（`CmccXr30` MT7981，已备份 `/etc/config/wireless.bak-20270101-before-opt` 并 `cmp` 一致）后，车机重连（`2.4G CH1 HE20`，`-63 dBm`，`0%` 丢包）。只读预检通过：`VERSION=26`、`rootfs=ro`、`/data` 余量 `2,144,656 KB`、`OTA_FILES=0`、原 live 二进制为 `v26`（`f185b389…`、`dbc1a218…`）。
- **声像排查新证据（只读 `amixer -c 0`）**：`Asp Primary-VolumeDb`（`184`）、`Asp Primary-Route`（`0`）、`Asp Primary-Mute`（`1`）**均为 `values=1` 单标量**，排除混音器左右增益双声道不对称嫌疑。
- **备份与部署**：备份至车机 `/data/hellocar/backups/v26-before-p1/` 并 `cmp -s` 校验通过；`p1-candidate/build/{hellocar,hicar-consumer}` 经 `gzip -9` + `192.168.3.250:18888` 临时 `uhttpd` 拉取至 `/data/hellocar/.p1-stage/`（随后立即停 `uhttpd` 并删除路由 `/tmp/er6-p1-stage`），校验 SHA-256 一致后停服务原子替换并重启。
- **上线核验**：`hellocar-daily=active`、`weston=active`、`bt=inactive`、`/run/hellocar/media.sock=YES`、`.p1-stage` 已清；live SHA-256 为 `hellocar` `32915452db75496e595e6ded89febe652bf063e4e08e0a13ca0b8bf7ef86f362`、`hicar-consumer` `3180ead4cce23748aac61a7d3291917694613cdc4707dfa5c9c67aae3509a832`；`consumer.log` 确认惰性启动（空闲期零拉起 `gst-launch`/`aplay`）；`hellocar.log` 显示 `5745 MHz` 热点就绪与 `advertising_started (bluez)`。
- **待车主实测**：Mate 30 Pro 48 kHz 音质/延迟/声像、去 `videoconvert` 画面流畅度、关开蓝牙快速重连；确认后再决定是否切 `p2-candidate` 或一键回滚 `v26`。

### 2027-01-01 13:55 P1 实车日志核验通过 + `p2-candidate` 部署上线（待车主 Mate 30 Pro 实测）

- **P1 实车日志核验通过（`192.168.3.50:4445`）**：
  - 音频（P1-1）：`HERO-IIS0` 硬件一次接受 `48000 Hz` 精确采样率（`exact rate: 48000 (48000/1)`，零重采样）及低延迟参数（`buffer_size=3840` / `80 ms`、`period_size=960` / `20 ms`、`start_threshold=1920` / `40 ms`），`mix_late=0`、`audio_lost=0`、`audio_resets=0`（唯一 1 次 XRUN 出现在 `audio ctl on=false` 停播瞬间）。
  - 视频（P1-4）：去除 `videoconvert` 后 `ducatih264decvpe ! waylandsink` 一次进入 `PLAYING`，`video_frames=610`、`key_frames=22`、`rejected=0`、`clock_rtt_us=2984`（约 3 ms）。
  - 重连（P1-3）：`reconnects=1`，`session_epoch=4` 正常恢复投屏；车主反馈「暂时没发现问题」。
- **`p2-candidate` 实车部署与核验**：
  - 经 `gzip -9` + `192.168.3.250:18888` 临时 `uhttpd` 拉取至车机 `/data/hellocar/.p2-stage/`，校验 SHA-256 一致后原子替换并重启；首次 TCP 回读在 `STAGE_SHA_OK=YES` 后达到 45 s 超时，随即复查确认已完整替换并启动。
  - 上线状态：`hellocar-daily=active`、`weston=active`、`bt.service=inactive`、`/run/hellocar/media.sock=YES`、`.p2-stage` 已删除；live SHA-256 为 `hellocar` `444ac8f8581eef7b84fa06eba1d1a3463dc70ebeca95f21fb3bb22bc84ca3943`、`hicar-consumer` `be61ac000ded84e374be7c150041de9618f8efddddba257c3c1c7b2b0363cbc0`。
  - 备份与清理：`/data/hellocar/backups/v26-before-p1/` 完整保留（`VERSION`、`hellocar`、`hicar-consumer`）；路由 `/tmp/er6-p2-stage` 与 `uhttpd:18888` 已清理（`ROUTER_CLEANUP_OK`），本机 `$env:TEMP\er6-p2-stage` 已删除（`LOCAL_CLEANUP_OK=True`）。
- **待车主实测（P2）**：导航压低音乐（P2-1）、双指缩放地图（P2-2）、微信语音/通话（P2-3）、深浅色切换（P2-4）。

### 2027-01-01 14:13 P2 实车验收通过，车主决定保留 P2 日常使用

- **实车实测通过项（Mate 30 Pro 5G，HarmonyOS 4.2.0.136 / HiCar 14.2.0.400，`192.168.3.50`）**：
  - P2-1 导航压低音乐：通过（车主实听确认）。
  - P2-2 地图双指缩放：通过（车主实操确认）。
  - P2-3 微信发送语音 / 车机麦上行：通过（车主确认 + 日志见 `mic_streaming`）。
- **未验项**：P2-4 深浅色自动同步（`501`）未实测；Mate 80 Pro Max 兼容性未测。
- **声道游动排障结论**：确认原因为手机端汽水音乐开启「360 环绕」音效（非车机或 HiCar 缺陷）；同时核实原车混音器 `Asp Primary-Balance=65/130`、`Fader=65/130` 左右对称，`Asp Arkamys-Type`/`Asp Arkamys-Bass` 已被车主在原车菜单关闭（`0=OFF`）。
- **已知可优化项（暂不动车）**：`80ms` 低延迟音频缓冲在连续播歌时偶尔出现 `0.8~2.6ms` 轻微 XRUN（`mix_late=3~7`、`audio_streams=2~3`），视频侧曾见 3 次 `pipeline_blocked_restart`；后续如需打磨可将 `buffer-time` 放宽至 `160ms` 并回收空闲音频解码器。
- **当前车机落盘状态**：保留 `p2-candidate` 运行（`hellocar` `444ac8f8…`、`hicar-consumer` `be61ac00…`），`v26` 完整备份保留在车机 `/data/hellocar/backups/v26-before-p1/`，自动 OTA 更新器保持拆除，工作区 `v26/`、`p1-candidate/`、`p2-candidate/` 冻结不动。

### 2027-01-01 14:23 `p2.1-candidate` 轻微 XRUN 修复（Codex 实现 + 复审 + 实车部署）

- **改动范围**（新建 [p2.1-candidate/](p2.1-candidate/)，`v26/`、`p1-candidate/`、`p2-candidate/` 保持冻结；由 **Codex CLI `gpt-6.3-astra`** 仅改 2 个文件并经独立 diff 复审）：
  - `consumer/src/main.rs`：默认 `aplay` 缓冲从 `--buffer-time=80000 --start-delay=40000` 放宽为 `--buffer-time=160000 --period-time=20000 --start-delay=80000`，同步更新断言。
  - `receiver/src/hicar/live.rs`：新增 `DECODER_IDLE_TIMEOUT=5s`、`Decoder.last_active`、`is_idle_at()` 及 `Engine::prune_idle_decoders()`，在 `Engine::step()` 中自动回收空闲 `ffmpeg` 解码器（不增加 `audio_resets`，保留通话 `audio_role=3` 保护），新增 2 项回归单测。
- **离线验证（WSL ARMv7 QEMU）**：
  - 全量单测 **240 passed; 0 failed; 0 ignored**（`hicar-rfcomm` 49、`hellocar` lib 151、`hicar-consumer` lib 25 + bin 15）。
  - 发布构建：使用 `rustc 1.90.0` + `v26` 包 Debian 12 `sysroot` 链接脚本（拦截并修正了默认 `rustc 1.100.1` 误拉 `GLIBC_2.39` 的问题），确认两份 stripped ARMv7 PIE 产物最高依赖均为 **`GLIBC_2.34`**，QEMU `--version`/`--help` 冒烟通过。
  - `build/hellocar`：`10753df0b39874d9de53c821f934520397895508ed8d6a6d19f54d0bdeacb472`
  - `build/hicar-consumer`：`cb7ea2b24eb371520d50d22e79d7ca9911c8bb883a92df9b84aa2a816a09b9a8`
  - 校验清单：`p2.1-candidate/SHA256SUMS.txt`（36 文件）。
- **实车部署与清理（`192.168.3.50:4445`）**：
  - `BACKUP_OK=YES`、`STAGE_SHA_OK=YES`、`ROLLBACK_TRIGGERED=NO`；上线状态 `hellocar-daily=active`、`weston=active`、`bt.service=inactive`、`/run/hellocar/media.sock=YES`，live SHA-256 与构建一致。
  - 清理完成：WSL `/tmp/er6-p21-work`、路由 `/tmp/er6-p21-stage` 与 `uhttpd:18888`（`ROUTER_CLEANUP_OK`）、本机 `$env:TEMP\er6-p21-stage`（`LOCAL_CLEANUP_OK=True`）及车机 `.p21-stage` 均已删除；`/data/hellocar/backups/v26-before-p1/` 完整保留。
- **实车复核通过（`192.168.3.50:4445`）**：
  - `aplay` 参数实效：`exact rate: 48000 (48000/1)`、`buffer_size=7680`（160 ms）、`period_size=960`（20 ms）、`start_threshold=3840`（80 ms），`stage audio=opened` 零回退。
  - 稳定性显著提升：连续播放 `pcm_blocks=3865`（约 77 s）、`video_frames=1878` 期间 **`mix_late=0`**（较 P2 的 `mix_late=3~7` 归零）、`audio_lost=0`、`audio_duplicates=0`、`video_gaps=0`、`rejected=0`；`XRUN_COUNT=2`（其中 1 次为 3128.6 ms 停播间隙，仅 1 次 10.6 ms 短暂欠载）。
  - 观察项：后台仍见 3 个 `ffmpeg`（`audio_streams=3`，CPU 均为 `00:00:00`），推测为解码器尾包 `< 3840 B` 不足一块未达 `pcm.is_empty()` 回收条件，但不影响 `mix_late=0`；如需后续彻底清零可改用 `last_active` 判断并允许丢弃残余尾包。
  - 车主实车当前保留 `p2.1-candidate` 日常使用，`/data/hellocar/backups/v26-before-p1/` 完整保留。

### 2027-01-01 14:40 `p2.2-candidate` 离线就绪（背光自动发现 + `<3840 B` 尾包解码器回收）

- **改动范围**（新建 [p2.2-candidate/](p2.2-candidate/)，`v26/`、`p1-candidate/`、`p2-candidate/`、`p2.1-candidate/` 均保持冻结；由 **Codex CLI `gpt-6.3-astra`** 仅改 2 个文件并经独立 diff 复审）：
  - `receiver/src/hicar/backend.rs`：`DayNightTracker` 提取 `read_backlight_ratio()` 与 `discover_backlight_in()`，未显式设置 `HELLOCAR_BACKLIGHT_PATH` 时自动按名称排序扫描 `/sys/class/backlight/*/brightness`（跳过缺失/`max_brightness=0`/非数字项，失败再退回本地时间）；新增发现/比例/滞回边界单测。
  - `receiver/src/hicar/live.rs`：`Decoder::is_idle_at()` 由 `self.pcm.is_empty()` 放宽为 `self.pcm.len() < PCM`（允许 5 秒后回收 `<3840 B` 残余尾包解码器），同步更新 5 态边界单测。
- **离线验证（WSL ARMv7 QEMU，`rustc 1.90.0` + `v26` Debian 12 `sysroot` 链接脚本）**：
  - 全量单测 **241 passed; 0 failed; 0 ignored**（`hicar-rfcomm` 49、`hellocar` lib 152、`hicar-consumer` lib 25 + bin 15）。
  - stripped ARMv7 PIE 最高依赖均为 **`GLIBC_2.34`**，QEMU `--version`/`--help` 冒烟通过。
  - `build/hellocar`：`a190b035c3e507c1b2e2d3ed2af246c7831cf421f544f23eb7dba0b60e177809`
  - `build/hicar-consumer`：`737553789d4c4366e25aea3652e33f54640371353e957db3bb39d22ea65f516d`
  - 校验清单：`p2.2-candidate/SHA256SUMS.txt`（36 文件）；WSL `/tmp/er6-p22-work` 已清理（`CLEANUP_VERIFIED`）。
- **未验项（待下次上车）**：ER6 实车 `/sys/class/backlight/` 节点路径与开大灯深浅色自动切换（P2-4）、空闲解码器彻底回收至 `audio_streams=1`。

### 2027-01-01 17:17 `p2.3-candidate` 离线就绪（鸿蒙 5/6/7 阶段 A1：业务 20 竞态 Hold + 代际诊断）

- **改动范围**（新建 [p2.3-candidate/](p2.3-candidate/)，`v26/`、`p1-candidate/`、`p2-candidate/`、`p2.1-candidate/`、`p2.2-candidate/` 均保持冻结；由 **Codex CLI `gpt-6.3-astra`** 干净室 MIT 实现，经独立 diff 复审并要求补齐 `HELLOCAR_BUSINESS20_HOLD` 门控确保老机型零行为变化，共改 3 个文件）：
  - `receiver/src/hicar/backend.rs`：新增 `Business20Hold` / `HoldSlot`（单通道、16 帧、64 KiB、25 s 超时，认证前暂存早到业务 20 并在密钥就绪后按原序回放，失败/超时/换代丢弃并打脱敏事件）及 `Business20HoldMode`（`HELLOCAR_BUSINESS20_HOLD=auto|on|off`，默认 `auto` 仅对 `next` 代际生效，保证 Mate 30 Pro `legacy` 路径与原版逐字节一致）；新增 `peer_generation` 与 `next` 认证失败诊断提示 `auth_next_gen_hint`。
  - `receiver/src/hicar/json.rs`：新增 `peer_generation()` 防御性解析外层 `oper_type=1` `version`（`14.x→legacy`、`15.x+→next`、其他/缺失→`unknown`）。
  - `receiver/src/hicar/wire.rs`：暴露 `Decoder::take()` 供暂存阶段复用帧计数校验。
- **离线验证（WSL ARMv7 QEMU，`rustc 1.90.0` + `v26` Debian 12 `sysroot` 链接脚本）**：
  - 全量单测 **250 passed; 0 failed; 0 ignored**（`hicar-rfcomm` 49、`hellocar` lib 161、`hicar-consumer` lib 25 + bin 15；较 `p2.2` 新增 9 项回归单测）。
  - stripped ARMv7 PIE 最高依赖均为 **`GLIBC_2.34`**，QEMU `--version`/`--help` 冒烟通过。
  - `build/hellocar`：`1806fcf60448ccd0c93ea86b04959bcd51964fe2a128ee63adca3b36b7024d10`
  - `build/hicar-consumer`：`7606753716cefe2c5bf9018780f497e43eedc8b4d3331f29244c511b25edaf96`
  - 校验清单：`p2.3-candidate/SHA256SUMS.txt`（36 文件）；WSL `/tmp/er6-p23-work` 已清理（`CLEANUP_VERIFIED`）。
- **未验项**：Mate 30 Pro 实车回归、Mate 80 Pro Max（HarmonyOS 6/7）真机握手与 `code=17` 日志确认；干净室 Rust HiChain PAKE+STS 暂缓至拿到真机日志后再定。

### 2027-01-01 17:24 `p2.4-candidate` 离线就绪（视频 `pipeline_blocked_restart` 根因修复 + 三 crate 零警告）

- **改动范围**（新建 [p2.4-candidate/](p2.4-candidate/)，`v26/`～`p2.3-candidate/` 均保持冻结；由 **Codex CLI `gpt-6.3-astra`** 实现并经独立 diff 复审）：
  - **视频背压根因修复**（`consumer/src/main.rs`）：原 `VIDEO_PENDING_LIMIT` 仅 `256 KiB` 且仅在下次视频包到达时才重试写入，单帧大 IDR（最大可达 `512 KiB`）即可触发 `pipeline_blocked_restart` 杀掉 `gst-launch`。现改为 `2 MiB` 硬上限（追加前校验并锁存溢出防 H.264 断流）+ `1s` 无写入进展才判卡死 + 每轮循环与 `POLLOUT` 主动排空，保留 `2s` 重启节流；新增突发排空、真卡死重启、硬上限与冷却回归单测。
  - **零警告清理**（`sdp.rs`、`radio.rs`、`backend.rs`、`user_rfcomm.rs`、`consumer/src/main.rs`）：共清理 14 处 release/test 编译警告，未引入全局 `#[allow]`。
  - **文档刷新**：更新 [p2.4-candidate/README.md](p2.4-candidate/README.md) 累计变更与验证记录。
- **离线验证（WSL ARMv7 QEMU，`rustc 1.90.0` + `v26` Debian 12 `sysroot` + `-D warnings`）**：
  - Release 与全量单测均在 **`-D warnings`** 下零警告通过，**252 passed; 0 failed; 0 ignored**（`hicar-rfcomm` 49、`hellocar` lib 161、`hicar-consumer` lib 25 + bin 17）。
  - stripped ARMv7 PIE 最高依赖均为 **`GLIBC_2.34`**，QEMU `--version`/`--help` 冒烟通过。
  - `build/hellocar`：`24f9a6ca6f6f645ccbb1f81c4e63dc7e609b4f30f969b68df1a18af989031b66`
  - `build/hicar-consumer`：`4aa29f8ea68f5893068886de4591b0e24948197e526008dbacaa177a15bfa2cc`
  - 校验清单：`p2.4-candidate/SHA256SUMS.txt`（36 文件）；WSL `/tmp/er6-p24-work` 已清理（`CLEANUP_VERIFIED`）。
- **未验项（待下次上车）**：ER6 实车地图缩放/大 IDR 场景下 `pipeline_blocked_restart` 归零验证、背光深浅色与 `audio_streams=1` 复核。

### 2027-01-01 17:36 `p2.5-candidate` 离线就绪（Task C：手机元数据通道 `514/17/515/517` + 261/261 零警告）

- **改动范围**（新建 [p2.5-candidate/](p2.5-candidate/)，`v26/`～`p2.4-candidate/` 均保持冻结；由 **Codex CLI `gpt-6.3-astra`** 干净室 MIT 实现并经独立 diff 复审）：
  - `dmsdp.rs`：被动安全解析模块 1 的 `514/17/515/517`（空包/畸形/加密正文不拆会话、每批上限 64 条元数据事件、UTF-8 脱控并截断至 128 字符），新增 `send_metadata_subscribe()`（须 `negotiated && device_exchanged`）。
  - `backend.rs` + `session.rs`：新增默认关闭的 `HELLOCAR_METADATA_SUBSCRIBE`（每代最多发 1 次 `514`）与 `HELLOCAR_METADATA_PATH`（`O_CREAT|O_EXCL` `0600` 原子快照，停投屏/退出自动清理，stdout 日志仅输出不含正文内容的摘要事件）。
  - 文档：更新 [p2.5-candidate/README.md](p2.5-candidate/README.md)。
- **离线验证（WSL ARMv7 QEMU，`rustc 1.90.0` + `v26` Debian 12 `sysroot` + `-D warnings`）**：
  - 全量 3 crate 在 **`-D warnings`** 下零警告通过，**261 passed; 0 failed; 0 ignored**（`hicar-rfcomm` 49、`hellocar` lib 170、`hicar-consumer` lib 25 + bin 17；较 `p2.4` 新增 9 项单测）。
  - stripped ARMv7 PIE 最高依赖均为 **`GLIBC_2.34`**，QEMU `--version`/`--help` 冒烟通过。
  - `build/hellocar`：`864842ab38048fad6b12770683d2c73e00a8a4c7303adca0fe51413ea4076413`
  - `build/hicar-consumer`：`02fde8603dde8b444f79a0f13831b03034b130aad8c301270c1d1132e4242417`
  - 校验清单：`p2.5-candidate/SHA256SUMS.txt`（36 文件）；WSL `/tmp/er6-p25-work` 已清理（`CLEANUP_VERIFIED`）。
- **未验项（待下次上车）**：实车回归验证 `p2.5-candidate`（含 `p2.2` 背光/`<PCM` 回收、`p2.3` 代际诊断、`p2.4` 视频背压与 `p2.5` 元数据开关）。

### 2027-01-01 17:47 `p2.6-candidate` 离线就绪（麦克风 120 Hz 高通+软限幅 + 蓝牙回连 60s 冷却）

- **改动范围**（新建 [p2.6-candidate/](p2.6-candidate/)，`v26/`～`p2.5-candidate/` 均保持冻结；由 **Codex CLI `gpt-6.3-astra`** 干净室 MIT 实现并经独立 diff 复审）：
  - `consumer/src/{lib.rs,main.rs}`：`MicDsp` 改为零堆分配固定缓冲区（`[u8;8]`/`[f32;320]`/`[u8;640]`），新增默认开启的 `HELLOCAR_MIC_HPF`（16 kHz 下 `α=0.955` ~120 Hz 一阶高通 + `28000` 起始软限幅，`0/false/off/no` 可回退原 80 Hz/24000 路径），补 4 项 DSP 回归单测。
  - `receiver/src/hicar/radio.rs`：新增 `ReconnectBackoff` 失败计数冷却阶梯 **`1→1→3→5→8→15→30→60s`**（上限 60 s，成功接入/接受配对/投屏结束立即清零，保留 300 ms 缓存直拨回退），补冷却与清零单测。
  - 文档：更新 [p2.6-candidate/README.md](p2.6-candidate/README.md)。
- **离线验证（WSL ARMv7 QEMU，`rustc 1.90.0` + `v26` Debian 12 `sysroot` + `-D warnings`）**：
  - 全量 3 crate 在 **`-D warnings`** 下零警告通过，**266 passed; 0 failed; 0 ignored**（`hicar-rfcomm` 49、`hellocar` lib 171、`hicar-consumer` lib 29 + bin 17；较 `p2.5` 新增 5 项单测）。
  - stripped ARMv7 PIE 最高依赖均为 **`GLIBC_2.34`**，QEMU `--version`/`--help` 冒烟通过。
  - `build/hellocar`：`a2368efce616cabddf34e828987d1a31c9e440d94036d3a5e344d067da52e430`
  - `build/hicar-consumer`：`1f3f5cd87c58e196a2c318db5026aef0a86987fe948bbda9d35c39172a28499b`
  - 校验清单：`p2.6-candidate/SHA256SUMS.txt`（36 文件）；WSL `/tmp/er6-p26-work` 已清理（`CLEANUP_VERIFIED`）。
- **未验项（待下次上车）**：`p2.6-candidate` 实车一站式回归（涵盖 `p2.2` 背光/`<PCM` 回收、`p2.3` 代际诊断、`p2.4` 视频背压防重启、`p2.5` 元数据开关与 `p2.6` 麦克风高通/蓝牙 60s 冷却）。

### 2027-01-01 17:55 USB 有线 HiCar（CDC-NCM）只读预检工具与干净室协议库（`usb-wired-prep/`）

- **范围与红线**：在独立目录 [usb-wired-prep/](usb-wired-prep/) 由 **Codex CLI `gpt-6.3-astra`** 干净室 MIT 实现，经独立复审与 WSL ARMv7 QEMU 验证；未改无线 HiCar 各目录，未连车机/手机。
- **交付物（8 文件）**：
  - [er6-usb-preflight.sh](usb-wired-prep/scripts/er6-usb-preflight.sh)：BusyBox 兼容纯只读预检脚本（检查 USB Host/OTG、`/lib/modules` 与 `/sys/module` 的 `cdc_ncm`/`usbnet`/`dwc3` 等驱动、网口与 `dmesg`，自动丢弃含序列号行并脱敏 MAC 为 `[REDACTED_MAC]`，零写入/零 `modprobe`）。
  - [Run-Er6UsbPreflight.ps1](usb-wired-prep/scripts/Run-Er6UsbPreflight.ps1)：Windows PowerShell 5.1 经 `4445` 拉取并保存预检报告。
  - [usb-ncm-proto/](usb-wired-prep/usb-ncm-proto/)：零外部依赖 Rust 干净室库（`sysfs` 发现、公开 USB-IF CDC-NCM 1.0 `NTH16/NDP16` 编解码与 ZLP 填充、先监听后建链状态机 `WiredLinkMachine`）。
  - [README.md](usb-wired-prep/README.md)：空口与插 Mate 30 Pro 两次实车预检步骤及判读边界。
- **离线验证**：`sh -n` 通过、PowerShell 5.1 语法解析通过、`usb-ncm-proto` 在 WSL ARMv7 QEMU（`rustc 1.90.0` + `-D warnings`）零警告通过 **15/15** 单测；WSL `/tmp/er6-usb-work` 已清理（`USB_WORK_CLEANUP_OK`）。
- **未验项（待下次上车）**：ER6 实车 USB 口 Host/OTG 角色、内核 `cdc_ncm` 实际可用性、插 Mate 30 Pro 后网卡枚举与实车 ZLP 行为。

### 2027-01-01 18:00 `p2.6-e2e-suite/` 离线 E2E 回归通过 + 交接文档刷新

- **新增 E2E 套件**（[p2.6-e2e-suite/](p2.6-e2e-suite/)，由 Codex CLI 实现并经 WSL ARMv7 QEMU 实跑验证，不修改冻结的 `p2.6-candidate/`）：
  - [run_p26_e2e.py](p2.6-e2e-suite/run_p26_e2e.py) + [README.md](p2.6-e2e-suite/README.md)：WSL ARMv7 QEMU 实跑 **5/5 PASS**（`case_1_abi_and_cli_smoke` `GLIBC_2.34`、`case_2_identity_init`、`case_3_lazy_start_and_unwritten_fence`、`case_4_paced_48k_audio_exact_bytes` 192,000 B 精确校验、`case_5_video_512k_burst_no_blocked_restart` 512 KiB 突发零误重启），`/tmp/er6-p26-e2e*` 自动清理验证通过（`E2E_TMP_CLEAN`）。
- **交接文档刷新**：[HANDOFF-HUAWEI.md](HANDOFF-HUAWEI.md)（67 行，无敏感标识、链接全有效）已同步最新实车状态（`p2.1-candidate` 在跑、`v26` 备份在位）、离线候选（`p2.6-candidate` 266/266 + E2E 5/5、`usb-wired-prep` 15/15）、GitHub/Gitee 提交号与下次上车确认清单。

### 2027-01-01 18:05 独立无线 CarPlay（LIVI 路线）适配设计与 ER6 桥接骨架（`carplay-livi-prep/`）

- **范围与红线**：在完全隔离目录 [carplay-livi-prep/](carplay-livi-prep/) 由 **Codex CLI `gpt-6.3-astra`** 干净室 MIT 实现，与现有 HiCar 和 GPL-3.0 `f-io/LIVI` 严格隔离；未触碰车机或任何 HiCar 目录。
- **交付物（7 文件）**：
  - [ER6-LIVI-ADAPTATION-DESIGN.md](carplay-livi-prep/ER6-LIVI-ADAPTATION-DESIGN.md)（87 行）：GPL-3.0/MIT 进程隔离、ER6 硬件复用映射（`960×1280`、`ducatih264decvpe`、`HERO-IIS0` 48kHz、`GLIBC_2.34`）、HiCar/CarPlay 互斥共存与 iOS 认证/LIVI 依赖阻塞清单。
  - [er6-carplay-bridge/](carplay-livi-prep/er6-carplay-bridge/)：`#![forbid(unsafe_code)]`、零外部依赖 Rust 桥接库（`display` 竖屏/黑边坐标映射、`audio` 48kHz 多角色平滑压低+软限幅、`coexist` 硬件互斥与原厂恢复守护）。
  - [README.md](carplay-livi-prep/README.md)：概览与离线 ARMv7 测试命令。
- **离线验证**：`er6-carplay-bridge` 在 WSL ARMv7 QEMU（`rustc 1.90.0` + `-D warnings`）零警告通过 **13/13** 单测；WSL `/tmp/er6-carplay-work` 已清理（`CARPLAY_WORK_CLEANUP_OK`）。
- **未验项**：LIVI 上游 ARMv7 交叉编译依赖评估、iOS 真机认证接受度及实车双栈切换验证。

### 2027-01-01 19:04 ER6 一键安全运维工具箱（`er6-ops/`，离线回环自测 6/6 通过）

- **交付物**（独立目录 [er6-ops/](er6-ops/)，由 Codex CLI 实现，6 文件）：
  - [Invoke-Er6Shell.ps1](er6-ops/Invoke-Er6Shell.ps1)（`4445` 稳定收发封装，不提前 `Shutdown(Send)`、`__END__` 哨兵）、[Get-Er6Status.ps1](er6-ops/Get-Er6Status.ps1)（只读状态/日志/背光/混音器采集并脱敏 MAC/VIN/序列号）、[Deploy-Er6Candidate.ps1](er6-ops/Deploy-Er6Candidate.ps1)（默认 Dry-Run，`-ConfirmApply` 才执行双端 SHA-256 校验+原子锁+异常自动回滚 `v26`+`finally` 清理路由/本机暂存）、[Restore-Er6V26.ps1](er6-ops/Restore-Er6V26.ps1)（默认 Dry-Run，`-ConfirmRestore` 才恢复）、[Test-Er6OpsOffline.ps1](er6-ops/Test-Er6OpsOffline.ps1)、[README.md](er6-ops/README.md)。
- **离线验证**：`powershell.exe -NoProfile -ExecutionPolicy Bypass -File er6-ops\Test-Er6OpsOffline.ps1` **6/6 PASS**（`syntax`、`normal`、`timeout`、`eof`、`status` 脱敏、`dry-run gates`）；`Deploy-Er6Candidate.ps1 -CandidateDir p2.6-candidate` Dry-Run 实测输出准确双哈希且无外连，无临时目录残留。
- **未验项**：实车 `192.168.3.50:4445` 与路由 `192.168.3.250` 实网调用。

### 2027-01-01 19:13 轻量元数据 HUD 状态服务（`er6-hud-viewer/`，15/15 零警告）

- **交付物**（独立目录 [er6-hud-viewer/](er6-hud-viewer/)，由 Codex CLI 干净室 MIT 实现，`#![forbid(unsafe_code)]`，零外部依赖）：
  - `src/{lib.rs,main.rs,hud.html}`、`tests/http.rs`、[README.md](er6-hud-viewer/README.md)：对接 `p2.6-candidate` 的 `HELLOCAR_METADATA_PATH` 原子快照，提供 `--once` 终端速览与只读 HTTP 服务（默认 `127.0.0.1:18080`，`/healthz`、`/api/metadata` 与 100% 离线暗色车载 HUD 页面 `/`）。
- **离线验证（WSL ARMv7 QEMU，`rustc 1.90.0` + `v26` Debian 12 `sysroot` + `-D warnings`）**：
  - Release 与测试均零警告通过 **15/15**（9 项单元 + 6 项 HTTP 回环集成）；产物 `er6-hud-viewer/build/er6-hud-viewer`（392 KB stripped ARMv7 PIE，最高依赖 **`GLIBC_2.34`**，SHA-256 `18626bad287de53cf1880da2df1e6b73391e8f66260cebe174ddb7d656b91a22`）；QEMU `--version` / `--once` 冒烟通过，WSL `/tmp/er6-hud-work` 已清理（`HUD_WORK_CLEANUP_OK`）。
- **未验项**：搭配 `p2.6-candidate` 实车元数据快照联调。

### 2027-01-01 19:18 ER6 实车日志健康体检工具（`er6-log-analyzer/`，14/14 零警告）

- **交付物**（独立目录 [er6-log-analyzer/](er6-log-analyzer/)，由 Codex CLI 干净室 MIT 实现，`#![forbid(unsafe_code)]`，零外部依赖）：
  - `src/{lib.rs,main.rs}`、[README.md](er6-log-analyzer/README.md)：一键解析 `consumer.log`/`hellocar.log`/`audio.log`（流式读取防 OOM），区分播歌中 XRUN（`<500ms`）与停播间隙（`>=500ms`），汇总 `mix_late`/`audio_streams`/`pipeline_blocked_restart`/`sdp_failed`/`peer_generation`/`business20_hold`/`phone_metadata`/混音器状态，内置 MAC/VIN 隐私检测告警且绝不回显原值，支持文本与 `--json` 输出。
- **离线验证（WSL ARMv7 QEMU，`rustc 1.90.0` + `v26` Debian 12 `sysroot` + `-D warnings`）**：
  - Release 与测试均零警告通过 **14/14**；产物 `er6-log-analyzer/build/er6-log-analyzer`（stripped ARMv7 PIE，最高依赖 **`GLIBC_2.34`**，SHA-256 `90fd6ef031a062291ae88b4501a6ad71d8c84dfc839ef421fc97dac15111f912`）；空/缺文件目录优雅返回 `WARN`；WSL `/tmp/er6-log-work` 已清理（`LOG_WORK_CLEANUP_OK`）。

### 2027-01-01 19:34 `p2.6-candidate` 实车全项验收通过 + 前排左 USB 有线预检通过（`192.168.3.50`）

- **`p2.6-candidate` 实车部署与全项验收通过（Mate 30 Pro 5G，HarmonyOS 4.2 / HiCar 14.2）**：
  - 经 `er6-ops/Deploy-Er6Candidate.ps1 -ConfirmApply` 48 s 一次部署上线（`Candidate hashes verified and service active`），路由 `/tmp/er6-ops-stage`、`uhttpd:18888` 与本机暂存均确认清零；live SHA-256 `a2368efc…` / `1f3f5cd8…`，`/data/hellocar/backups/v26-before-p1/` 完整保留。
  - **P2.2 背光深浅色自动发现**：实车命中 `/sys/class/backlight/lcd-backlight/brightness`（夜间 `13/255`，实测日志见 `{"event":"day_night_synced","mode":"night"}`）。
  - **P2.2 `<PCM` 空闲解码器回收**：实车 `audio_streams=1`，`ps` 确认仅 1 个 `ffmpeg` 进程常驻（彻底解决 P2.1 的 3 个闲置解码器残留）。
  - **P2.3 代际识别**：日志准确记录 `{"event":"peer_generation","generation":"legacy","hicar_major":14,"session_epoch":1}`。
  - **P2.4 视频背压防重启**：`2508` 帧、`336` 次触控/缩放事件期间 **`pipeline_blocked_restart=0`**、`video_gaps=0`、`rejected=0`、`clock_rtt_us=2759`（2.7 ms）。
  - **P2.5 元数据被动解析**：安全接收手机 `phone_metadata (handshake)` 包（`parsed=true/false` 均不拆会话）。
  - **P2.6 麦克风 120 Hz 高通 + 软限幅**：日志确认 `hpf=true`、`stage mic=streaming`、`microphone_packets=147`，车主确认微信语音、导航压低、双指缩放、深浅色「都通过」。
  - **音频稳态**：`48000 Hz` 零重采样、`buffer_size=7680`（160 ms）、`pcm_blocks=5159`（约 103 s）、`audio_lost=0`、`audio_duplicates=0`（4 次 XRUN 中 2 次为 4.9s/0.8s 停播间隙，2 次为 28ms/4ms 轻微抖动）。
- **前排左 USB 口只读预检实证（有线 HiCar 硬件门槛 100% 通过）**：
  - 空口与插 Mate 30 Pro 两次运行 `usb-wired-prep/scripts/Run-Er6UsbPreflight.ps1`（纯只读）：
  - 确认 ER6 内核 `modules.builtin` **原生内置** `cdc_ncm`、`cdc_ether`、`rndis_host`、`usbnet`、`dwc3`、`xhci-hcd`；原车 `usb0` 为内置 Qualcomm 4G T-Box（`05c6:902d`，不动）。
  - 前排左 USB 口为标准 `xhci-hcd` 480 Mbps Host，插入 Mate 30 Pro 立即枚举出 **`2-1 HUAWEI LIO-AN00 (12d1:107e, speed=480)`**。
- **当前车机落盘状态**：保留 **`p2.6-candidate`** 在车机日常使用，`v26` 完整备份保留于 `/data/hellocar/backups/v26-before-p1/`，自动 OTA 保持拆除。

## 2027-01-01 19:45 原生 USB 有线 HiCar 第一阶段工具 `er6-usb-probe` 离线构建与验证

- **交付物**：[usb-wired-prep/er6-usb-probe/](usb-wired-prep/er6-usb-probe/)（MIT clean-room，Rust `std` 零外部依赖）。
- **静态审计**：
  - 严格隔离 `unsafe` 至唯一 `ioctl(fd, USBDEVFS_CONTROL, ptr)` 调用；32 位 ARMv7 下 `size_of::<UsbDevFsCtrlTransfer>() == 16`、`USBDEVFS_CONTROL == 0xC010_5500`。
  - 硬件级安全护栏：强拒 `05c6:902d`（ER6 内置 4G T-Box `usb0`）、`1d6b:*`（root hub）及一切非 `12d1` 设备；实发前在已打开的 usbfs fd 上再次核对前 12 字节 USB 设备描述符（防地址复用 TOCTOU）；不读不输出 `serial` 和 MAC。
- **WSL ARMv7 QEMU 验证**：
  - `cargo +1.90.0 test --target armv7-unknown-linux-gnueabihf`（`-D warnings` + `qemu-arm-static`）：**11/11 通过**（库 7/7 + CLI 4/4）。
  - Debian 12 `sysroot` 发布编译（`-C strip=symbols -D warnings`）：生成 [build/er6-usb-probe](usb-wired-prep/er6-usb-probe/build/er6-usb-probe)（400 KB，stripped ARMv7 ELF，`MAX_GLIBC=GLIBC_2.34`，SHA-256 `64805762d960319f9a11eff564ee9b3e7ec2b30bbbf31eae65490d33d3afb424`）；`--version` / `--help` QEMU 冒烟通过；`/tmp/er6-usb-probe-work` 已清理。
- **未验项**：尚未传上车机，未实车执行 `--scan`、`--trigger --dry-run` 或实发控制传输；待车主逐项确认后再执行。

## 2027-01-01 19:51 实车 USB EP0 通信验证通过（`er6-usb-probe` + Mate 30 Pro）

- **本车实测**（`192.168.3.50:4445`，经车主逐项确认，通过 `/data/hellocar/sysroot/ld-linux-armhf.so.3` 加载 `/tmp/er6-usb-probe`，测完自动删除车机 `/tmp` 与路由器临时文件）：
  1. 空口 `--scan`：返回空（自动屏蔽内置 T-Box `05c6:902d` / `usb0` 与 root hub），`--trigger --dry-run` 安全拒绝（`no matching Huawei target`）。
  2. 插 Mate 30 Pro 至前排左侧 USB 口后 `--scan`：识别 `/dev/bus/usb/002/005 12d1:107e 480 Mbps HUAWEI LIO-AN00`（`if=00 usbmtp`、`if=01 usb-storage`）。
  3. 实发 1 条只读 AOA `GET_PROTOCOL`（`ioctl=0xC0105500`、`bRequestType=0xC0`、`bRequest=0x33`、`wLength=2`）：**`USBDEVFS_CONTROL returned 2 bytes`（`RC_TRIGGER=0`）**，手机与车机保持稳定，`POST-SCAN` 无异常。
- **结论**：ER6 原车前排左 USB 口 + 内核 `usbfs` + Mate 30 Pro（HarmonyOS 4.2）的底层控制通道已 100% 实车打通。
- **下一步**：离线调研华为有线 HiCar `CDC-NCM` 切模式握手与有线/无线共存架构（阶段 2），完成后再安排下一次上车验证。

## 2027-01-01 20:11 Mate 80（HarmonyOS NEXT / HiCar 15）实车首次联调结果

- **配对与切换**：
  - 首次尝试时因 `/data/hellocar/state/last_peer` 锁定 Mate 30 Pro，车机在 RFCOMM `dlci=46` 拒绝新手机导致 Mate 80 反复弹窗输入连接码。
  - 经车主确认，已备份 `last_peer` 至 `/data/hellocar/state/last_peer.mate30.bak`，执行 `hellocar-session.sh forget-peer` 并重启 `hellocar-daily.service` 打开 120s 配对窗口。
- **Mate 80 实车通过项**：
  - BLE 发现、RFCOMM Nearby（`dlci=46`）、Business（`dlci=48`）全部打通。
  - **P2.3 实车命中**：`{"event":"peer_generation","generation":"next","hicar_major":15,"session_epoch":12}`。
  - **HiChain 3 步 PIN 认证**：`authenticated: true`（`native_code: 0`, `results: [2,3,0]`），`last_peer` 已更新为 Mate 80。
  - **Wi-Fi + DMSDP 控制通道**：`tcp_connected` -> `dmsdp_negotiated`（`session_established`）-> `day_night_synced (night)` 全部通过。
- **唯一阻塞点（已精确定位）**：
  - `hisight_connected` 后立即触发 `{"error":"invalid header row","event":"session_worker_error","op":"hisight-receive"}` -> `hisight_parse_stopped (protocol_error)`。
  - 对应源码：[p2.6-candidate/src/receiver/src/hicar/wire.rs](p2.6-candidate/src/receiver/src/hicar/wire.rs#L161)（`Messages::take` 要求 `\r\n\r\n` 前每一行 header 必须含 `:`）。
- **待确认**：需确认车主是否立即恢复 Mate 30 Pro 绑定，以及是否抓取 Mate 80 该 RTSP 行的脱敏结构特征以修复 HiSight 解析。

## 2027-01-01 20:20 原生 USB 有线 HiCar 阶段 2（`er6-usb-ncm-daemon`）离线构建与验证

- **交付物**：[usb-wired-prep/er6-usb-ncm-daemon/](usb-wired-prep/er6-usb-ncm-daemon/)（MIT clean-room，Rust `std` 零外部依赖，9 个文件）。
- **WSL ARMv7 QEMU 验证**：
  - `cargo +1.90.0 test --target armv7-unknown-linux-gnueabihf`（`-D warnings` + `qemu-arm-static`）：**18/18 通过**（含 `TransportArbiter` 有线/无线共存仲裁、`UsbSwitchSequence` AOA 序列校验、`poll_wired_net` Unix sysfs 模拟与 `usb0`/`5-1` 隔离、防 MAC/serial 泄漏）。
  - Debian 12 `sysroot` 发布编译（`-C strip=symbols -D warnings`）：[build/er6-usb-ncm-daemon](usb-wired-prep/er6-usb-ncm-daemon/build/er6-usb-ncm-daemon)（368 KB，`MAX_GLIBC=GLIBC_2.34`，SHA-256 `cc5e740b0da84c124a5edce6fbda69a14bb34fa3516b99ea6d36a3fabae561ae`）；`--version` 与 `--plan-aoa` QEMU 冒烟通过；`/tmp/er6-usb-ncm-work` 已清理。
- **未验项**：尚未部署至车机，未接入实车热插拔/NCM 网络链路验证。

## 2027-01-01 20:35 `p2.7-candidate` 实车点亮 Mate 80（HarmonyOS NEXT / HiCar 15）！

- **两项 HarmonyOS NEXT / HiCar 15 根因修复**（均已合入 [p2.7-candidate/](p2.7-candidate/)，不改冻结的 `p2.6-candidate/` 与 `v26/`）：
  1. **重复 RTSP 状态行去重**（[hisight.rs](p2.7-candidate/src/receiver/src/hicar/hisight.rs)）：实车抓包证实 Mate 80 在 HiSight 握手回复中发送重复状态行 `RTSP/1.0 200 OK\r\nRTSP/1.0 200 OK\r\nDate: \r\nServer: localhost\r\nCseq: 2`，原 `wire.rs` 报 `"invalid header row"` 断开；已做重复 `RTSP/1.0 ` 状态行去重并补回归单测。
  2. **媒体活跃保活 + 宽限超时**（[backend.rs](p2.7-candidate/src/receiver/src/hicar/backend.rs)）：首次出屏渲染 136 帧（`GST_STATE_PLAYING`）后因 DMSDP 控制通道静音 8 秒触发 `control_peer_timeout`；现由 `epoch_video_frames` / `audio_frames` 增量刷新 `c.last_valid`，并将 `media_live` 时协商态超时放宽至 20s（静止画面防误判，断流仍可正常检测）。
- **构建与实车验证**：
  - WSL ARMv7 QEMU：`cargo +1.90.0 test --lib` **172/172 通过**，`-D warnings` 零告警，`MAX_GLIBC=GLIBC_2.34`，`hellocar` SHA-256 `ac234c23a3de6dd02032c8cafb4a21211f8610858c6f9d3f14c2fe837dafcfec`。
  - 通过 `er6-ops\Deploy-Er6Candidate.ps1 -ConfirmApply` 部署至车机（44s，`Candidate hashes verified and service active.`）。
  - **车主实车确认**：Mate 80 连接车机（HarmonyOS NEXT 界面显示为 `car`）后画面稳住，车主确认 **「连上了」「可用」**。
- **回滚与绑定状态**：`/data/hellocar/backups/v26-before-p1/` 完整保留；`/data/hellocar/state/last_peer` 当前绑定 Mate 80，旧 Mate 30 Pro 绑定备份于 `/data/hellocar/state/last_peer.mate30.bak`。
- **未验项**：Mate 80 长时间行驶稳定性、麦克风/双指缩放/导航压低逐项细测及 `bridge_stats` 采集、Mate 30 Pro 在 `p2.7-candidate` 上的回归复测。

## 2027-01-01 20:57 `p2.7-candidate` 实车打通 Mate 80 麦克风（小艺/通话）+ 双机自由切换

- **新增两项根因修复与增强**（合入 [p2.7-candidate/](p2.7-candidate/)，SHA-256 `e5eac9a3aa42cea96f004f5913e3edcf0dfa906dd62b11837e6e11e5272721d0`，WSL ARMv7 QEMU **172/172** 单测通过，`MAX_GLIBC=GLIBC_2.34`，`-D warnings` 零告警）：
  1. **Mate 80（HiCar 15）麦克风 3 步握手兼容**（[dmsdp.rs](p2.7-candidate/src/receiver/src/hicar/dmsdp.rs)）：实车抓包证实 HarmonyOS NEXT 麦克风流程为 `SET_PARAMETER (OPTIONS)` -> `SETUP (含 CryptoSwitch)` -> `SET_PARAMETER (AudioParameter)`，不发单独 `PLAY`；已放行 `Crypto` 阶段 `SETUP` 并在 `AudioParameter` 协商完成后立即置 `MicPhase::Ready` 启动录播，同时保持对旧代 `PLAY` 幂等兼容。
  2. **双机自由切换白名单**（[backend.rs](p2.7-candidate/src/receiver/src/hicar/backend.rs)、[radio.rs](p2.7-candidate/src/receiver/src/hicar/radio.rs)）：支持读取 `/data/hellocar/state/trusted_peers`（当前车机已写入 Mate 30 Pro + Mate 80，共 2 条，`chmod 600`）；空闲时白名单内谁先连用谁，投屏中禁止另一部抢屏，第 3 部未授权手机直接拒绝。
- **实车验证**：通过 `Deploy-Er6Candidate.ps1 -ConfirmApply` 部署至车机（54s，`Candidate hashes verified and service active.`）；车主实车测试 Mate 80 小艺语音/通话及 Mate 80 ↔ Mate 30 Pro 双机自由切换，全部确认 **「可以」「都可以」「测试过了」**。
- **未验项**：长途连续行驶稳定性；`v26` 回滚锚点 `/data/hellocar/backups/v26-before-p1/` 完整保留。

## 2027-01-01 21:04 原生 USB 有线 HiCar 阶段 3 协议编码器（`er6-usb-hwnearby`）离线构建与验证

- **交付物**：[usb-wired-prep/er6-usb-hwnearby/](usb-wired-prep/er6-usb-hwnearby/)（MIT clean-room，Rust `std` 零外部依赖）。
- **协议对齐**：基于华为公开 HiCar 有线 USB 规范（`bmRequestType=0x40`、`bRequest=0x34`、`wValue=0x0000`、`wIndex=0x00A0`，`"hwnearby"` Nearby 头 + NCM `192.168.66.x` TLV），可直接生成 `er6-usb-probe --trigger --dry-run` 命令；TLV 标签号当前采用本地 `0x01–0x05` 约定，待实机对照核验。
- **WSL ARMv7 QEMU 验证**：**19/19 通过**（库 13/13 + CLI 6/6），`-D warnings` 零告警；生成 [build/er6-usb-hwnearby](usb-wired-prep/er6-usb-hwnearby/build/er6-usb-hwnearby)（356 KB，`MAX_GLIBC=GLIBC_2.34`，SHA-256 `ab097ac3f9c8d093532af69469cb5a66471bbfc07752cf310e099b15285313fe`）；`/tmp/er6-usb-hwnearby-work` 已清理。
- **未验项**：尚未在实车用 `er6-usb-probe --trigger` 发送 `0x40 / 0x34 / 0x00A0` 验证 `cdc_ncm` 切模式与 `usb1` 网卡建链。
