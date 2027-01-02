#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Offline P2.8 ARMv7 binary and codec regressions (run in WSL)."""

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tempfile


BUILD = Path(__file__).resolve().parents[1] / "p2.8-candidate" / "build"
QEMU = ["qemu-arm-static", "-L", "/usr/arm-linux-gnueabihf"]


def require(condition, message):
    if not condition:
        raise AssertionError(message)


def run(command, data=b""):
    with tempfile.TemporaryDirectory(prefix="p28-") as cwd:
        proc = subprocess.run(command, input=data, cwd=cwd, timeout=30,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              env=dict(os.environ, LC_ALL="C"))
    require(proc.returncode == 0,
            f"{command[-1]} exit {proc.returncode}: {proc.stderr[-500:]!r}")
    return proc.stdout


def codec(*requests):
    data = "".join(json.dumps(r) + "\n" for r in requests).encode()
    lines = run(QEMU + [BUILD / "hellocar", "codec"], data).splitlines()
    require(len(lines) == len(requests),
            f"codec: expected {len(requests)} replies, got {len(lines)}")
    results = []
    for i, (request, line) in enumerate(zip(requests, lines), 1):
        reply = json.loads(line)
        require(reply.get("ok") is True and "error" not in reply,
                f"{request['op']} #{i}: {reply.get('error', 'invalid reply')}")
        results.append(reply["result"])
    return results


def binary_glibc_and_hashes():
    for name in ("hellocar", "hicar-consumer"):
        path = BUILD / name
        require(path.is_file(), f"missing {path}")
        digest = hashlib.sha256()
        with path.open("rb") as stream:
            for block in iter(lambda: stream.read(1024 * 1024), b""):
                digest.update(block)
        info = run(["file", "-b", path]).decode().strip()
        require(info.startswith("ELF 32-bit LSB ") and "executable" in info
                and re.search(r"\bARM,\s+EABI5\b", info)
                and re.search(r",\s*stripped(?:,|$)", info), f"{name}: {info}")
        versions = [tuple(map(int, v.split(b"."))) for v in re.findall(
            rb"\bGLIBC_(\d+(?:\.\d+)+)\b", run(["readelf", "-V", path]))]
        require(versions, f"{name}: no GLIBC version requirements")
        maximum = ".".join(map(str, max(versions)))
        print(f"{name}  GLIBC_{maximum}  SHA256 {digest.hexdigest()}")
        require(max(versions) <= (2, 36), f"{name}: GLIBC_{maximum} > 2.36")


def mate80_hisight_dup_status_regression():
    raw = (b"RTSP/1.0 200 OK\r\nRTSP/1.0 200 OK\r\n"
           b"Date: \r\nServer: localhost\r\nCseq: 2\r\n\r\n")
    record = len(raw).to_bytes(4, "big") + raw
    result, = codec(dict(op="hisight-session", key="01" * 16,
                         steps=[{"receive": record.hex()}]))
    step, = result["steps"]
    event, = step["events"]
    require(step["plaintexts"] == [raw.hex()] and event["method"] == "RTSP/1.0"
            and event["cseq"] == 2 and event["body_bytes"] == 0
            and not event.get("error") and not step.get("errors"),
            f"unexpected RTSP parse: {event}")


def mate80_mic_3step_no_play_regression():
    # Negotiate the control channel before the three mic1 messages.
    mic = "ServiceID: mic1\r\nServiceType: 2\r\nDataSessionID: 8\r\n"
    messages = [
        "SET_PARAMETER * DMSDP/1.0\r\nCSeq: 1\r\nCryptoVer: 1\r\n"
        "CryptoSwitch: 222\r\nCryptoAlg: null\r\n\r\n",
        f"SET_PARAMETER * DMSDP/1.0\r\nCSeq: 14\r\n{mic}"
        "Simple: 1\r\nContent-Length: 28\r\n\r\nmsdp_trigger_method: OPTIONS",
        f"SETUP * DMSDP/1.0\r\nCSeq: 15\r\n{mic}"
        "CryptoVer: 1\r\nCryptoSwitch: 222\r\nCryptoAlg: aes128-ctr\r\n"
        "Transport: RTP/AVP/UDP;unicast;client_port=43000--1\r\n\r\n",
        f"SET_PARAMETER * DMSDP/1.0\r\nCSeq: 16\r\n{mic}"
        "AudioParameter: SampleRate=48000;Format=16;ChannelNum=2;Codec=0\r\n\r\n",
    ]
    frames = codec(*(dict(op="encode", format="control", kind=0,
                          payload=m.encode().hex()) for m in messages))
    steps = [{"receive": f["hex"]} for f in frames]
    steps[0]["ports"] = [41000, -1]
    result, = codec(dict(op="dmsdp-session", key="", audio=True, steps=steps,
                         device_info={"properties": {"5002": True}}))
    control, trigger, setup, params = result["steps"]
    require(control["state"]["negotiated"] is True, "control negotiation failed")
    require(any(e.get("microphone_setup_sent") is True for e in trigger["events"]),
            "mic OPTIONS not sent")
    require(any(e.get("method") == "SETUP" and e.get("cryptoswitch") == 222
                for e in setup["events"]), "missing mic SETUP with CryptoSwitch")
    ready = [(i, e) for i, step in enumerate(result["steps"])
             for e in step["events"] if e.get("microphone_ready") is True]
    require(len(ready) == 1 and ready[0][0] == 3
            and any(e.get("audio_negotiated") is True for e in params["events"]),
            f"expected ready only at AudioParameter, got {ready}")
    event = ready[0][1]
    require((event["service"], event["session"], event["port"]) == ("mic1", 8, 43000),
            f"wrong mic endpoint: {event}")


def dual_phone_trusted_peers_regression():
    peers = [f"02:00:00:00:00:0{i}" for i in (1, 2, 3)]
    a, b, other = ["/org/bluez/hci0/dev_" + p.replace(":", "_") for p in peers]
    config = dict(model="12345678", trusted_peers=peers[:2], network=False,
                  pair_seconds=0)
    paths = [a, b, other, a, b, other, a]
    requests = [dict(device=path, now_ms=i, select=i >= 2)
                for i, path in enumerate(paths)]
    # The API exposes only the final selection, so replay successive prefixes.
    expected = [None, None, None, a, b, b, a]
    results = codec(*(dict(op="radio-contract", config=config, requests=requests[:n])
                      for n in range(1, len(paths) + 1)))
    for n, (result, selected) in enumerate(zip(results, expected), 1):
        require(result["allowed"] == [p != other for p in paths[:n]]
                and result["selected"] == selected,
                f"radio prefix {n}: {result}")


def wired_usb_hichain_and_channel6_regression():
    base = 32000
    offer = dict(ssid="Synthetic", bssid="02:00:00:00:01:01", password="test-only",
                 owner_ip="192.168.49.1", client_ip="192.168.49.2",
                 frequency=5180, port=base)
    # Build reference TLVs with the public wire primitives. The expected
    # status, port and exact echoed request are independent of session replies.
    numbers = (0, 1, 6, 19, 20, base + 3, base + 1)
    encoded = codec(*(dict(op="uint", value=n) for n in numbers))
    uint = {n: item["hex"] for n, item in zip(numbers, encoded)}
    auth, data = [uint[6] + uint[biz] + uint[0] + uint[1] for biz in (19, 20)]
    fields = [(1, "02"), (3, "41"), (5, "00"), (3, auth), (3, data),
              (4, uint[0] + uint[base + 3] + auth),
              (4, uint[0] + uint[base + 1] + data)]
    tlvs = codec(*(dict(op="tlv", tag=t, data=v) for t, v in fields))
    version, summary, mode, req19, req20, reply19, reply20 = [t["hex"] for t in tlvs]

    def session(authenticated, payload):
        return dict(op="nearby-session", summary="42", offer=offer,
                    authenticated=authenticated, frames=[
                        dict(kind=0, flags=0, payload=version + summary + mode),
                        dict(kind=4, flags=0, payload=payload)])

    identity = {"deviceId": "synthetic-usb"}
    outer = dict(version="A_0", discover_type=1, oper_type=1,
                 usb_connection=True, data=json.dumps(identity))
    pre, post, envelope = codec(session(False, req19), session(True, req20),
                                dict(op="envelope", identity_seen=False,
                                     data=json.dumps(outer)))
    for result, expected, biz in ((pre, reply19, 19), (post, reply20, 20)):
        hello, resource = result["steps"]
        require(hello["complete"] is True and resource["reply"] == expected
                and resource["credentials_sent"] is False,
                f"ch=6 biz={biz}: expected {expected}, got {resource}")
    require(envelope == {"operation": 1, "data": identity},
            f"USB envelope mismatch: {envelope}")


def consumer_smoke_and_hpf_env():
    run(QEMU + [BUILD / "hicar-consumer", "--help"])


def main():
    checks = (binary_glibc_and_hashes, mate80_hisight_dup_status_regression,
              mate80_mic_3step_no_play_regression, dual_phone_trusted_peers_regression,
              wired_usb_hichain_and_channel6_regression, consumer_smoke_and_hpf_env)
    failures = {}
    for check in checks:
        try:
            check()
        except Exception as exc:
            failures[check] = f"{type(exc).__name__}: {exc}"
    print("\nRESULT  CHECK")
    for check in checks:
        status = "FAIL" if check in failures else "PASS"
        print(f"{status:6}  {check.__name__}")
        if check in failures:
            print("        " + " ".join(failures[check].splitlines()))
    print(f"{len(checks) - len(failures)}/{len(checks)} passed")
    return int(bool(failures))


if __name__ == "__main__":
    raise SystemExit(main())
