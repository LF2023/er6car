# er6-usb-hwnearby

MIT · Rust 2021 · 仅用标准库。离线构造和解析 HiCarNearbyHead 报文，不访问 USB，也不启动探针。

```sh
er6-usb-hwnearby --build-ncm --model-id 00041400 \
  --bt-mac-file /sys/class/bluetooth/hci0/address \
  --ip 192.168.66.100 --port 50000 --name ER6Car
er6-usb-hwnearby --decode-hex "$HEX" --endian be
```

地址文件取首个非空行，格式为 `AA:BB:CC:DD:EE:FF`，也支持 hciconfig 首个适配器的 `BD Address:` 行。默认输出带 `--dry-run` 的探针命令，追加 `--raw-hex` 仅输出小写十六进制。两种输出均含可还原的 MAC 和 DeviceID，请在设备本地处理，避免记录日志、命令历史或传回 PC。解码和 Debug、Display 仅显示包头、标签和长度。

包头共 16 字节，依次为 `hwnearby`、含头总长（最多 256 字节）、消息类型 0001、版本 0100、子类型 0001。后四项均为 u16，与端口共用 `--endian be|le`，默认大端，解码时须选相同字节序。

每项使用单字节标签和单字节长度，按下表排列。示例总长 99 字节。

| 标签 | 字节数 | 值 |
| --- | ---: | --- |
| 0 | 1 | `--mode` 1 NCM（默认）、2 AOA、3 两者 |
| 1 | 3 | 8 位十六进制型号的前 3 字节 |
| 2 | 1 | 型号末字节 |
| 3 | 32 | 大写型号文本拼接去冒号的大写 MAC 文本，取 SHA-256 原始摘要 |
| 4 | 6 | 蓝牙 MAC 原始字节 |
| 5 | 1–32 | ASCII 设备名 |
| 6 | 14 | ASCII 地址 192.168.66.100 至 192.168.66.255 |
| 7 | 4 | 非零 u32 端口 |

解码校验结构和字段范围，不验证设备身份。尚未进行手机或实车验证。
