# er6-carplay-display

2020 荣威 ER6（Linux 4.4.84 ARMv7）显示合成与触摸适配库。Rust 2021，MIT，仅用标准库，禁止 unsafe。调用方提供帧缓冲切片和输入字节流，库不打开或独占设备。

## 画面与触摸

默认布局以左上角为原点，坐标区间左闭右开。下图以 1280×720 视频为例。

```text
              960 px
   0 ┌────────────────────────┐
     │ AliOS 状态栏 80        │ 保留
  80 ├────────────────────────┤ ┐
     │ 黑边 270               │ │
 350 ├────────────────────────┤ │
     │ CarPlay 960×540        │ │ 安全区 960×1080
 890 ├────────────────────────┤ │
     │ 黑边 270               │ │
1160 ├────────────────────────┤ ┘
     │ HVAC 120               │ 保留
1280 └────────────────────────┘
```

- `yuv::convert` 按 BT.601 或 BT.709 有限范围定点转换。宽高均为 2 到 1920 的偶数。紧排 NV12（Y、UV 交错）或 YUV420p（Y、U、V 分平面）输入恰好占 1.5 字节/像素，输出每像素为 `[B,G,R,255]`。
- `compositor::blit` 接收紧排 XRGB8888 和 4,915,200 字节画布。用 `Rect::insets` 或 `Rect::new` 指定安全区，按像素中心做最近邻或整数双线性缩放。仅清黑安全区内的留边，返回实际画面矩形。
- 将返回矩形传给 `Calibration::new`，前两个参数分别为整屏原始坐标的左右、上下端点，可反向。若交互覆盖整个安全区，可传安全区矩形。触摸坐标归一到 0..=10000。原生栏内起按会被过滤，滑出目标区只发一次 Up，抬手前不再接入。调用方需保留 AliOS 原有输入路径。
- `Decoder::feed` 接收任意长度分片，按 16 字节小端 ARM32 input_event 解码，支持 Type-B 槽 0..31，仅在 SYN_REPORT 回调。流结束调用 `finish` 检查残片和未提交报告。发生丢同步、非法槽位或截断时，调用方应取消已转发的触点，重新同步设备状态后重建解码器。

## ARMv7 QEMU 验证

在已装 Rust ARMv7 目标、交叉链接器和 qemu-arm 的 Linux 环境中运行。示例假设 ARM hard-float sysroot 位于下列路径。针对 GLIBC_2.34 验收时，交叉链接和 QEMU 运行均需使用相应版本的目标库。

```sh
export RUSTFLAGS='-D warnings'
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER='qemu-arm -L /usr/arm-linux-gnueabihf'
target=armv7-unknown-linux-gnueabihf
cargo test --offline --target "$target" --lib --bins
cargo build --offline --release --target "$target"
for flag in --layout --selftest --help --version; do
  qemu-arm -L /usr/arm-linux-gnueabihf "target/$target/release/er6-carplay-display" "$flag" || exit 1
done
```

CLI 每次接受一个选项，输出单行 JSON。自检成功输出 `{"selftest":true}`。成功退出码为 0，内部检查失败为 1，参数错误为 2。QEMU 只验证程序逻辑，实车帧缓冲行距、触控量程及原生控件响应仍需单独确认。
