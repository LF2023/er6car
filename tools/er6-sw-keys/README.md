# er6-sw-keys

MIT · Rust 2021 · 零依赖。只分析离线文件并输出仲裁建议，不接触设备、不执行切源或投影控制。请在项目目录运行，回放只接受当前目录及子目录内的普通文件相对路径，不支持符号链接。建议仅使用可信、大小适合内存的合成文件。

```sh
cargo run --offline -- --selftest --json
cargo run --offline -- --replay sample.bin --mode hicar --call-active --call-mode carplay
```

## 键码与仲裁

| 按键 | 默认码及别名 | native | hicar | carplay |
|---|---|---|---|---|
| 下一首 / 上一首 / 播放暂停 | 163 / 165 / 164 | Native | HiCar | CarPlay |
| 接听 / 挂断 | 444 或 169 / 445 | Native | HiCar | CarPlay |
| 语音 | 582 或 217 | 原厂 | 小艺 | Siri |
| SRC | 373 或 148 | Native | Native | Native |
| Unknown(code) | 其余 | Native | Native | Native |
| DebouncedDrop | 任意 | Drop | Drop | Drop |

默认 `native`。`--call-active` 时接听和挂断优先交给 `--call-mode native|hicar|carplay`，省略通话端时跟随前台。SRC 短按建议原厂切源，长按仅提示调用方处理（`switch_hint=true`）。库中用 `cfg.overrides.insert(42, Key::Voice)` 逐码覆盖，再调用 `replay(&bytes, &cfg)`。

## 回放规则

ARM32 小端每条 16 字节，依次为秒和微秒（两个 u32）、类型和键码（两个 u16）、值（i32）。跳过非法微秒、倒退及跨越半个秒计数空间以上的跳变，正常回绕延展为单调时间。尾部残片计一次异常。

- 按物理码独立计时。`--debounce-ms 40` 内松开又按下合并为一次持续按压，两个抖动边沿均记 Drop。重复按下不重置计时，窗口内重复松开丢弃。单次快速点按有效。
- 松开时持续时间达到 `--long-ms 600` 记 LongPress，否则记 ShortPress。两参数均接受 u32 毫秒，0 分别关闭合并或令所有有效按压判长。触发时间和时长向下取整到毫秒。
- 默认单行 JSON，`--json` 可省略。`stats.dropped` 合计异常、repeat 和抖动。repeat、未配对松开和末尾悬空按下只统计，不触发动作。`events` 按触发顺序列出语义与去向。
- 成功（含可统计的输入异常）、`--help`、`--version` 退出 0。参数、文件或自检失败向 stderr 写 JSON，退出 2。

## ARMv7 离线验证

需预装 Rust ARMv7 目标、交叉 GCC、ARM sysroot 和 QEMU。在 WSL 项目目录运行以下命令。

```sh
export RUSTFLAGS='-D warnings'
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER='qemu-arm-static -L /usr/arm-linux-gnueabihf'
arm=armv7-unknown-linux-gnueabihf
cargo test --locked --offline
cargo test --locked --offline --target "$arm"
cargo build --locked --offline --release --target "$arm"
bin=target/$arm/release/er6-sw-keys
arm-linux-gnueabihf-readelf -V "$bin" | grep 'Name: GLIBC_'
qemu-arm-static -L /usr/arm-linux-gnueabihf "$bin" --selftest --mode hicar --json
```

本次 ARM 发布版所需 GLIBC 符号最高为 2.34，QEMU 使用 GLIBC 2.39。未在 2.34 运行库或实车上验证。
