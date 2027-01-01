#!/usr/bin/env python3
"""Offline ARMv7 process and media.sock regression tests for P2.6."""

import argparse
import json
import os
from pathlib import Path
import re
import shlex
import shutil
import signal
import socket
import stat
import struct
import subprocess
import tempfile
import time


def check(condition, message):
    if not condition:
        raise AssertionError(message)


def record(kind, data=b"", flags=0, pts_us=0):
    # N excludes its own u32, but includes kind, flags, reserved and PTS.
    return struct.pack("<IBBHQ", 12 + len(data), kind, flags, 0, pts_us) + data


def run(command, root):
    result = subprocess.run(command, cwd=root, capture_output=True, timeout=20)
    check(result.returncode == 0,
          f"{command[-1]} exited {result.returncode}: {result.stderr[-500:]!r}")
    return result.stdout


def case_1_abi_and_cli_smoke(args, root):
    for name in ("hellocar", "hicar-consumer"):
        binary = args.bin_dir / name
        check(binary.is_file(), f"missing {binary}")
        info = run(["readelf", "-V", binary], root)
        versions = [tuple(map(int, v.split(b"."))) for v in
                    re.findall(rb"\bGLIBC_(\d+(?:\.\d+)+)\b", info)]
        check(versions, f"{name}: no GLIBC versions")
        maximum = ".".join(map(str, max(versions)))
        check(max(versions) <= (2, 34), f"{name}: GLIBC_{maximum} exceeds 2.34")
        print(f"  {name} max GLIBC_{maximum}")
        run(args.runner + [binary, "--help"], root)
        if name == "hellocar":
            run(args.runner + [binary, "--version"], root)


def case_2_identity_init(args, root):
    check(stat.S_IMODE(root.stat().st_mode) == 0o700, "expected 0700 directory")
    key = root / "identity.json"
    output = run(args.runner + [args.bin_dir / "hellocar", "identity-init",
                                "--identity", key], root)
    check(json.loads(output).get("ok") is True, "identity-init did not return ok")
    info = key.lstat()
    check(stat.S_ISREG(info.st_mode) and info.st_size > 0
          and stat.S_IMODE(info.st_mode) == 0o600, "expected nonempty 0600 key")


def wait_for(proc, ready, description):
    deadline = time.monotonic() + 12
    while not ready():
        check(proc.poll() is None, f"consumer exited {proc.returncode}")
        if time.monotonic() >= deadline:
            raise TimeoutError(description)
        time.sleep(0.01)


def session(args, root, transmit, video_count, audio_count, slow=False):
    address = str(root / "media.sock")
    log = root / "consumer.log"
    video = ("sleep 0.150; " if slow else "") + "exec cat > vout"
    command = args.runner + [args.bin_dir / "hicar-consumer", "--no-input",
                             "--live-socket", address, "--video-cmd", video,
                             "--audio-cmd", "exec cat > aout"]

    def logs():
        return log.read_text(errors="replace")

    with log.open("wb") as output:
        proc = subprocess.Popen(command, cwd=root, stdout=output,
                                stderr=subprocess.STDOUT, start_new_session=True)
        try:
            wait_for(proc, lambda: "stage listening path=" in logs(), "listen")
            with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
                client.settimeout(12)
                client.connect(address)
                wait_for(proc, lambda: "stage receiver_connected" in logs(), "accept")
                transmit(client, proc, logs)
                # Keep the feedback side open until the consumer finishes teardown.
                client.shutdown(socket.SHUT_WR)
                end = f"stage session=end video={video_count} audio={audio_count}"
                wait_for(proc, lambda: end in logs().splitlines() or
                         f"[consumer] {end}\n" in logs(), end)
            proc.terminate()
            check(proc.wait(timeout=5) == 0, "unclean consumer shutdown")
            check("stage consumer=stopped" in logs(), "missing shutdown stage")
            return logs()
        except Exception as exc:
            raise RuntimeError(f"{exc}\n{logs()[-1600:]}") from exc
        finally:
            # Also reap slow sinks if the session never reached normal shutdown.
            try:
                os.killpg(proc.pid, signal.SIGKILL)
            except ProcessLookupError:
                pass
            proc.wait()


def case_3_lazy_start_and_unwritten_fence(args, root):
    def transmit(client, proc, logs):
        client.sendall(record(4, flags=0) + record(6))
        wait_for(proc, lambda: "stage video=fence" in logs(), "unprocessed fence")
        time.sleep(0.25)

    log = session(args, root, transmit, 0, 0)
    check("source active=false" in log, "Source(false) missing")
    for sink, filename in (("video", "vout"), ("audio", "aout")):
        check(f"started {sink}" not in log and not (root / filename).exists(),
              f"unexpected {sink} start")


def wait_bytes(proc, path, size):
    def received():
        return path.stat().st_size if path.exists() else 0
    try:
        wait_for(proc, lambda: received() >= size, "sink drain")
    except TimeoutError as exc:
        raise TimeoutError(f"{path.name}: received {received()}/{size} bytes") from exc


def case_4_paced_48k_audio_exact_bytes(args, root):
    path = root / "aout"
    blocks = [bytes((i + j) % 256 for j in range(256)) * 15 for i in range(50)]
    expected = b"".join(blocks)

    def transmit(client, proc, logs):
        client.sendall(record(5, b"\x01"))
        wait_for(proc, lambda: "started audio" in logs(), "audio start")
        for i, block in enumerate(blocks):
            client.sendall(record(3, block, pts_us=i * 20000))
            time.sleep(0.020)
        wait_bytes(proc, path, 192000)

    session(args, root, transmit, 0, 50)
    check(len(expected) == 192000 and path.read_bytes() == expected,
          "48 kHz stereo PCM length or content mismatch")


def annex_b_frame():
    # Baseline 16x16, POC type 2, one I_PCM macroblock (Y, Cb, Cr).
    start = b"\x00\x00\x00\x01"
    sps = start + bytes.fromhex("67 42 00 29 da 79")
    pps = start + bytes.fromhex("68 ce 38 80")
    idr = start + bytes.fromhex("65 b8 48 68") + bytes(range(16, 32)) * 16
    idr += b"\x80" * 128 + b"\x80"
    # Filler data NAL keeps padding out of the coded slice.
    prefix = sps + pps + idr + start + b"\x0c"
    return prefix + b"\xff" * (512 * 1024 - len(prefix) - 1) + b"\x80"


def case_5_video_512k_burst_no_blocked_restart(args, root):
    frame = annex_b_frame()
    path = root / "vout"

    def transmit(client, proc, logs):
        client.sendall(record(2, frame, flags=1))
        wait_bytes(proc, path, 512 * 1024)

    log = session(args, root, transmit, 1, 0, slow=True)
    check("pipeline_blocked_restart" not in log, "blocked video restart")
    check(len(frame) == 512 * 1024 and path.read_bytes() == frame,
          "512 KiB Annex-B length or content mismatch")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bin-dir", type=Path,
                        default="/mnt/c/WebDAV/ER6-AliOS/p2.6-candidate/build")
    parser.add_argument("--runner", default="qemu-arm-static -L /usr/arm-linux-gnueabihf")
    args = parser.parse_args()
    args.bin_dir = args.bin_dir.resolve()
    args.runner = shlex.split(args.runner)
    cases = (case_1_abi_and_cli_smoke, case_2_identity_init,
             case_3_lazy_start_and_unwritten_fence, case_4_paced_48k_audio_exact_bytes,
             case_5_video_512k_burst_no_blocked_restart)
    passed = 0
    for case in cases:
        try:
            root = Path(tempfile.mkdtemp(prefix="p26-", dir="/tmp"))
            try:
                case(args, root)
            finally:
                shutil.rmtree(root)
        except Exception as exc:
            print(f"FAIL {case.__name__}: {exc}", flush=True)
        else:
            print(f"PASS {case.__name__}", flush=True)
            passed += 1
    print(f"{passed}/{len(cases)} passed")
    return int(passed != len(cases))


if __name__ == "__main__":
    raise SystemExit(main())
