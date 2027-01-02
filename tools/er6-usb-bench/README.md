# er6-usb-bench

MIT-licensed Rust 2021 TCP benchmark for loopback and isolated USB NCM links.
Uses only the standard library. Both endpoints must run this benchmark.
It simulates traffic sizes and timing only. Never point it at a live HiCar
service or use production ports already occupied on a vehicle.

## Run

```sh
cargo test --offline
cargo run --release --offline -- --selftest
# Two terminals on one host
er6-usb-bench --server --base-port 14005
er6-usb-bench --client --target 127.0.0.1 --base-port 14005 --duration-ms 5000 --video-kbps 8000 --json
# Isolated NCM bench example, if the server owns 192.168.66.100
er6-usb-bench --server --bind 192.168.66.100:4005
er6-usb-bench --client --target 192.168.66.100 --duration-ms 5000 --video-bytes 16384
```

The server defaults to 127.0.0.1:4005 and listens on four consecutive
ports until interrupted. It handles one connection per channel at a time
without authentication. Use a trusted network. Choose a base from 1 to
65532. Only `--selftest` uses base 0, requesting four independent ephemeral
loopback ports. It always emits one JSON line in logical port order.
The JSON schema and order are deterministic. Timing and counts vary.

Run `--help` for ranges and defaults or `--version` for the package version.
Exit codes are 0 for success, 1 for runtime or measurement failure and 2 for
invalid arguments. Diagnostics go to stderr.

## Traffic and measurements

| Logical port | Profile | Payload | Period |
| --- | --- | --- | --- |
| 4005 | Heartbeat | 32 B | 100 ms |
| 4006 | Video | `--video-bytes` | Payload bits / requested bit rate, minimum 1 ms |
| 4007 | 48 kHz stereo 16-bit PCM | 3840 B | 20 ms |
| 4008 | Auth/control echo | 64 B | 50 ms |

Four threads share a monotonic start time. Each sends immediately and
waits for a verified full echo before its next frame. RTT and scheduling
can limit the achieved rate. Short runs include at least one attempt per
channel. The client uses 3 s connect and socket I/O timeouts. Server reads
allow 65 s for sparse video, with 3 s writes.

Each frame contains a big-endian u32 length excluding the prefix, u32
sequence, u64 microseconds since start and 1 to 1,048,576 synthetic payload
bytes. The receiver checks the length before resizing its buffer.

- `bytes` counts validated payload once per round trip. Mbps uses decimal
  millions of bits per second over the shared elapsed time including the
  final echo. Reverse traffic and headers are excluded.
- Packets are application frames. Loss counts fully sent frames without
  valid echoes. An I/O or validation error stops that channel and increments
  errors. TCP retransmissions are invisible to these counters.
- P50, P95 and P99 are exact nearest ranks of sorted RTTs in microseconds,
  zero for no samples. The aggregate pools all samples.
- RFC 3550-style jitter starts at zero and adds (absolute change in RTT
  minus current jitter) / 16 per successive echo. Aggregate jitter averages
  final channel estimates weighted by the number of adjacent sample pairs.

## ARMv7 Linux hard-float

With the Rust ARMv7 target and GNU cross-linker installed, run

```sh
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export RUSTFLAGS="-D warnings"
cargo build --offline --release --target armv7-unknown-linux-gnueabihf
```

The binary requires a compatible Linux dynamic loader and glibc. A QEMU
loopback run checks the executable and protocol only. Physical USB
performance and vehicle compatibility require separate validation.
