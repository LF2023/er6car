# ER6 HUD Viewer

独立的中文投屏信息页，采用 MIT 许可。Rust 2021，仅使用标准库。页面内嵌在程序中，每秒刷新音乐与导航，无需外网。

## 使用

```sh
er6-hud-viewer
er6-hud-viewer --metadata-path /run/hellocar/metadata.json --once
er6-hud-viewer --bind 127.0.0.1:18080
er6-hud-viewer --help
er6-hud-viewer --version
```

默认只监听本机，浏览器打开 `http://127.0.0.1:18080/`。仅支持 GET，提供页面、`/healthz` 和 `/api/metadata`。服务无鉴权，绑定非回环地址会向可访问该端口的设备公开行程与媒体信息。

`--metadata-path` 默认指向 `/run/hellocar/metadata.json`。使用可读取该 0600 文件的账号运行。每次重新只读打开文件，缺失、不可读、损坏或超过 32 KiB 时返回空闲状态及原因。`--once` 打印一次摘要并正常退出，无需启动服务。

有媒体信息（含暂停）或导航开启时，`active` 为真。时间戳与本机时钟相差超过 30 秒时，`stale` 为真，页面隐藏旧信息。预计到达时间以快照时间加剩余秒数计算，按浏览器本地时区显示。

## 离线 ARMv7 测试

在 WSL 中预装 Rust ARMv7 标准库、交叉链接器和 qemu-arm，令 `ARM_SYSROOT` 指向与目标机匹配的 glibc 2.34 ARM 硬浮点根目录。交叉链接器也需使用匹配的库。

```sh
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUNNER="qemu-arm -L ${ARM_SYSROOT:?请指定目标根目录}"
RUSTFLAGS="-D warnings" cargo test --offline --target armv7-unknown-linux-gnueabihf
```

QEMU 用于核验目标架构下的程序行为。实机动态链接兼容性与车机显示效果仍需分别验证。
