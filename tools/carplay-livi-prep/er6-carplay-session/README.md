# er6-carplay-session

MIT 授权的 Rust 2021 库和 CLI，仅使用标准库。提供 ER6 投影会话策略及离线模拟，不访问车机、USB、显示设备或 ALSA。

## 模块与接入约定

- `session` 管理空闲、接入、协商、播放、暂停和故障冷却。进程内所有入口必须共享同一个 `ExternalProjectionLock`，HiCar 端在使用显示和音频期间持有 `claim_hicar()` 返回的租约。CarPlay 协商前一次性申请两项资源，暂停保留，故障、拔出或销毁会话时释放。冷却从 500 ms 翻倍至 30 s，拔出重置。宿主负责同步外部 HiCar 状态，库无法自行发现其他进程。
- `geometry` 将视频等比居中放入 960×1280 屏幕，支持留黑边和裁切。归一化坐标覆盖完整视频，端点对应首末像素中心。黑边触点吸附到画面边缘，裁切区外的点映射到屏幕边缘。每帧最多 5 个不同 ID。
- `audio` 每次混合一帧 48 kHz 双声道 i16 PCM，20 ms 为 960 帧、3840 字节。输入顺序为媒体、导航、通话、Siri。通话立即独占，Siri 优先于导航，二者分别将媒体线性压低至 15% 和 30%。斜坡长度以帧计，输出饱和限幅。
- `keys` 对按下事件按键独立去抖，输出 HID Consumer 用法或语音、返回、主页命令。默认 Linux 键码依次为播放暂停 164、下一首 163、上一首 165、语音 582、返回 158、主页 102。实车键码待确认，可通过 `Mapper::new` 替换。去抖和会话均使用单调毫秒时间。

## ARMv7 离线验证

在项目根目录运行。需预装 Rust ARMv7 标准库、交叉链接器和 QEMU。将 `SYSROOT` 指向与目标 GLIBC 2.34 匹配的 ARM 硬浮点运行库目录，交叉链接工具链也需匹配该 ABI。

```sh
set -eu
target=armv7-unknown-linux-gnueabihf
SYSROOT=${SYSROOT:-/usr/arm-linux-gnueabihf}
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L $SYSROOT"
export RUSTFLAGS="-D warnings"
cargo test --offline --target "$target" --lib --bins
cargo build --offline --release --target "$target"
bin="target/$target/release/er6-carplay-session"
qemu-arm -L "$SYSROOT" "$bin" --simulate-session
qemu-arm -L "$SYSROOT" "$bin" --map-touch 1280 720 -10 2000
```

CLI 成功时输出单行 JSON，参数错误时向 stderr 输出 JSON 并返回 2。`--map-touch W H X Y` 接收视频宽高和屏幕整数坐标，默认留黑边。上例应得到视口 `[0,370,960,540]`、归一化坐标 `[0,1]` 和屏幕像素 `[0,909]`。另支持 `--help`、`--version`。模拟结果仅覆盖软件策略，实车互斥和按键、音频行为需另行验证。
