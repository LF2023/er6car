# ER6 CarPlay 离线桥接库

MIT，Rust 2021，零外部依赖。仅提供屏幕坐标映射、PCM 混音和投影互斥状态机。
不包含 LIVI、协议认证、设备驱动或服务操作，不改动现有 HiCar。
架构与待验证项见 [适配设计](ER6-LIVI-ADAPTATION-DESIGN.md)。

- `Viewport::new(w, h)` 按画面尺寸居中适配，`map_touch` 和 `normalized` 拒绝黑边。
- `CarPlayMixer::mix_block` 每次接收各活跃角色的 3840 字节块，格式为 48 kHz 双声道 S16_LE。
- `CoexistenceGuard` 由唯一管理进程持有。调用方须验证设备释放及原厂蓝牙恢复后再报告成功。

## WSL 离线 ARMv7 单测

以下命令在 WSL Bash 中运行。假设已安装对应 Rust 标准库、交叉链接器和 qemu-arm，
并已将 `ER6_SYSROOT` 设为 Debian 12 armhf 根目录，内含 `lib/ld-linux-armhf.so.3`。
直接用 rustc 构建测试，避免下载依赖。临时产物仅写入本项目，退出时清理。

```bash
(
  set -eu
  cd /mnt/c/WebDAV/ER6-AliOS/carplay-livi-prep/er6-carplay-bridge
  test -f "${ER6_SYSROOT:?}/lib/ld-linux-armhf.so.3"
  build=$(mktemp -d "$PWD/.arm-test.XXXXXX")
  trap 'rm -f -- "$build/tests"; rmdir -- "$build"' EXIT
  TMPDIR="$build" rustc --edition=2021 --test -D warnings \
    --target armv7-unknown-linux-gnueabihf -C linker=arm-linux-gnueabihf-gcc \
    src/lib.rs -o "$build/tests"
  qemu-arm -L "$ER6_SYSROOT" "$build/tests" --test-threads=1
)
```

交叉链接器需预先配置匹配的目标库。QEMU 通过后仍需独立核对 GLIBC 版本上限和实车行为。
