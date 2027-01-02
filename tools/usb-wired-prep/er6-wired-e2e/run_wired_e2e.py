#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Offline ER6 wired stack checks. Never execute service commands."""
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

HERE = Path(__file__).resolve().parent
PREP = HERE.parent
SERVICE = PREP / "er6-wired-service"
CTL = "er6-usb-wired-ctl"
PROBE = "er6-usb-probe"
NAMES = (PROBE, "er6-usb-hwnearby", "er6-usb-ncm-daemon", CTL)
QEMU = ["qemu-arm-static", "-L", "/usr/arm-linux-gnueabihf"]
SECRET = "SENSITIVE_SERIAL_999"
COMMAND = ("/data/hellocar/sysroot/ld-linux-armhf.so.3 --library-path "
           "/data/hellocar/sysroot /data/hellocar/er6-usb-wired-ctl "
           "--watch --apply --interval-ms 1000 --ncm-wait-secs 15")


def require(condition, message):
    if not condition:
        raise ValueError(message)


def run(args):
    proc = subprocess.run([str(a) for a in args], stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                          timeout=20, env=dict(os.environ, LC_ALL="C"))
    streams = [s.decode("utf-8", "replace") for s in (proc.stdout, proc.stderr)]
    require(all(SECRET not in s for s in streams), "serial leaked in output")
    require(proc.returncode == 0, "{} exited {}".format(args[-1], proc.returncode))
    return streams


def flags(text):
    return set(re.findall(r"(?<![\w-])--[a-z][a-z0-9-]*(?![\w-])", text))


def integrity(tools):
    errors, versions = [], []
    for name in NAMES:
        try:
            paths = [p for p in PREP.glob("*/build/" + name) if p.is_file()]
            require(len(paths) == 1, "expected one build artifact, found %d" % len(paths))
            path = paths[0]
            header, _ = run(["readelf", "-h", path])
            for key, value in (("Class", "ELF32"), ("Machine", "ARM")):
                require(re.search(r"(?m)^\s*" + key + r":\s*" + value + r"\s*$", header),
                        "expected " + value)
            info, _ = run(["readelf", "-V", path])
            found = re.findall(r"\bGLIBC_(\d+(?:\.\d+)+)\b", info)
            require(found and "GLIBC_PRIVATE" not in info and "GLIBC_ABI_" not in info,
                    "missing or unbounded GLIBC requirements")
            highest = max(tuple(map(int, v.split("."))) for v in found)
            require(highest <= (2, 34), "requires GLIBC_" + ".".join(map(str, highest)))
            help_text = "\n".join(run(QEMU + [path, "--help"])).strip()
            require(help_text, "empty --help")
            supported = flags(help_text)
            if "--version" in supported:
                require("".join(run(QEMU + [path, "--version"])).strip(), "empty --version")
            tools[name] = (path, supported)
            versions.append(highest)
        except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
            errors.append(name + ": " + str(exc))
    require(not errors, " | ".join(errors))
    return "4 ELF32 ARM, MAX_GLIBC=GLIBC_" + ".".join(map(str, max(versions)))


def attrs(directory, **values):
    directory.mkdir(parents=True, exist_ok=True)
    for key, value in values.items():
        (directory / key).write_text(str(value) + "\n", encoding="ascii")


def fake_bus(root, phone):
    usb = root / "bus/usb/devices"
    net = root / "class/net"
    net.mkdir(parents=True)
    attrs(usb / "usb1", idVendor="1d6b", idProduct="0002", busnum=1, devnum=1,
          bDeviceClass="09", product="Root hub")
    devices = [("5-1", "05c6", "902d", 5, 2, "usb0", "qmi_wwan")]
    if phone:
        devices.append(("1-2", "12d1", "107e", 1, 3, "wwan0", "cdc_ncm"))
    for slot, vid, pid, bus, dev, iface, driver in devices:
        node = usb / slot
        attrs(node, idVendor=vid, idProduct=pid, busnum=bus, devnum=dev,
              bDeviceClass="00", bConfigurationValue=1, bNumInterfaces=1,
              manufacturer="Huawei" if vid == "12d1" else "Qualcomm",
              product="Huawei Phone" if vid == "12d1" else "T-Box")
        if vid == "12d1":
            attrs(node, serial=SECRET)
        interface = node / (slot + ":1.0")
        attrs(interface, bInterfaceClass="02", bInterfaceSubClass="0d",
              bInterfaceProtocol="00", bInterfaceNumber="00", uevent="DRIVER=" + driver)
        (usb / interface.name).symlink_to(interface, target_is_directory=True)
        driver_dir = root / "bus/usb/drivers" / driver
        driver_dir.mkdir(parents=True)
        (interface / "driver").symlink_to(driver_dir, target_is_directory=True)
        port = interface / "net" / iface
        attrs(port, operstate="down", carrier=0, ifindex=dev, type=1)
        (port / "device").symlink_to(interface, target_is_directory=True)
        (net / iface).symlink_to(port, target_is_directory=True)
    # Some CLIs call the USB devices directory itself --sysfs.
    for node in usb.iterdir():
        (root / node.name).symlink_to(node, target_is_directory=True)
    return usb, net


USB_FLAGS = ("--usb-root", "--sysfs-usb", "--usb-sysfs", "--usb-devices",
             "--sys-usb", "--usb-dir", "--usb-sysfs-root", "--usb-devices-root",
             "--sysfs-usb-root", "--sys-usb-root")
SYS_FLAGS = ("--sysfs", "--sysfs-root", "--sys-root")
NET_FLAGS = ("--net-root", "--sysfs-net", "--net-sysfs", "--sys-net",
             "--net-dir", "--net-sysfs-root", "--sysfs-net-root", "--sys-net-root")
PHONE = re.compile(r"\b(?:0x)?12d1\b|\bHuawei\b|\bwwan0\b|\b1-2\b|"
                   r'"(?:vid|vendor_id)"\s*:\s*4817\b', re.I)
GUARD = re.compile(r"\b(?:0x)?0?5c6\b|\busb0\b|\b5-1\b|"
                   r'"(?:vid|vendor_id)"\s*:\s*1478\b', re.I)
ACTION = re.compile(r"\b(?:target|select|candidate|ifconfig|configur|send|switch|apply|plan)"
                    r"[a-z]*\b", re.I)


def check_probe_line(line):
    if not GUARD.search(line):
        return
    try:
        record = json.loads(line)
    except ValueError:
        record = None
    if isinstance(record, list):
        for item in record:
            check_probe_line(json.dumps(item))
        return
    if isinstance(record, dict):
        record = {k: v for k, v in record.items() if v not in (None, False, "", "none")}
        line = json.dumps(record)
    require(not ACTION.search(line.replace("_", " ")), "protected probe target")


def scan(name, tool, root, phone):
    path, opts = tool
    usb, net = fake_bus(root, phone)
    args = [f for f in ("--dry-run", "--once") if f in opts]
    if name == CTL:
        require("--dry-run" in args, "controller lacks --dry-run")
    for choices, value in ((SYS_FLAGS, root), (USB_FLAGS, usb), (NET_FLAGS, net)):
        option = next((f for f in choices if f in opts), None)
        if option:
            args.extend([option, value])
    if "--port" in opts and name == CTL:
        args.extend(["--port", "4005"])
    out, err = run(QEMU + [path] + args)
    if name == CTL:
        # Controller output is action-oriented JSON. Fail closed on protected IDs.
        records = [json.loads(line) for line in out.splitlines() if line.strip()]
        out = "\n".join(json.dumps(record) for record in records)
        require(not GUARD.search(out + "\n" + err), "protected device in controller output")
    else:
        # A read-only probe can inventory the protected device.
        for line in (out + "\n" + err).splitlines():
            check_probe_line(line)
    require(bool(PHONE.search(out)) == phone,
            "phone missing" if phone else "phone reported on control bus")


def isolation(tools):
    base = Path(tempfile.mkdtemp(prefix=".wired-", dir=str(HERE)))
    try:
        tested = []
        for name in (CTL, PROBE):
            require(name in tools, name + " unavailable")
            path, opts = tools[name]
            if opts.intersection(SYS_FLAGS + USB_FLAGS):
                for phone in (True, False):
                    try:
                        scan(name, tools[name], base / (name + str(int(phone))), phone)
                    except ValueError as exc:
                        raise ValueError(name + ": " + str(exc)) from exc
                tested.append(name + "(fake-sysfs)")
            elif name == CTL:
                require("--dry-run" in opts and "--once" in opts, "controller lacks --dry-run/--once")
                proc = subprocess.run(QEMU + [path, "--once", "--dry-run"],
                                      capture_output=True, text=True, timeout=30)
                text = (proc.stdout or "") + "\n" + (proc.stderr or "")
                require(not GUARD.search(text), "protected device in controller output")
                if Path("/sys/bus/usb/devices").is_dir():
                    require(proc.returncode == 0, "ctl --once --dry-run failed with sysfs present")
                    records = [json.loads(line) for line in proc.stdout.splitlines() if line.strip()]
                    require(len(records) >= 1, "controller returned no JSON")
                    tested.append("ctl(qemu-dry-run)")
                else:
                    require("panicked" not in text.lower(), "controller panicked without sysfs")
                    tested.append("ctl(no-host-usb-sysfs-safe)")
        wd = PREP / "er6-wired-watchdog" / "build" / "er6-wired-watchdog"
        if wd.is_file():
            _, net = fake_bus(base / "watchdog", True)
            out, err = run(QEMU + [str(wd), "--once", "--dry-run", "--net-root", str(net)])
            require(not GUARD.search(out + "\n" + err), "protected device in watchdog output")
            require(SECRET not in (out + err), "secret leaked by watchdog")
            tested.append("watchdog(fake-net)")
        require(len(tested) >= 1, "no isolation check ran")
        return ", ".join(tested)
    finally:
        shutil.rmtree(base)


def contract(tools):
    unit = (SERVICE / "er6-wired-ctl.service").read_text(encoding="utf-8")
    script = (SERVICE / "start-wired-ctl.sh").read_text(encoding="utf-8")
    starts, section = [], ""
    for raw in unit.splitlines():
        line = raw.strip()
        if not line or line.startswith(("#", ";")):
            continue
        if line.startswith("["):
            section = line
            continue
        key, sep, value = line.partition("=")
        key, value = key.strip(), value.strip()
        require(sep and not line.endswith("\\"), "unsupported service syntax")
        if key == "ExecStart" and section == "[Service]":
            starts.append(value)
        else:
            require(key in {"Description", "After", "Wants", "Type", "Restart", "RestartSec",
                            "StandardOutput", "StandardError"}, "unexpected directive " + key)
            if key in ("StandardOutput", "StandardError"):
                require(value == "append:/data/hellocar/logs/wired-ctl.log", "unexpected log path")
            if key not in ("After", "Wants"):
                require("hellocar-daily.service" not in value, "protected service reference")
        require("v26-before-p1" not in line and not re.search(r"\bmount\s+-o\s+remount,rw", line),
                "unsafe unit content")
    require(starts == [COMMAND], "ExecStart mismatch")
    # Pin the complete executable shell preamble, including its only permitted writes.
    expected = """
set -eu
umask 077
cd /data/hellocar
pidfile=/data/hellocar/scripts/wired-ctl.pid
test ! -L scripts
test ! -e .ops-lock
test ! -e /etc/systemd/system/er6-wired-ctl.service
test -x sysroot/ld-linux-armhf.so.3
test -x er6-usb-wired-ctl
test ! -L "$pidfile"
(set -C; echo "$$" > "$pidfile") || exit 1
if [ -e .ops-lock ] || [ -e /etc/systemd/system/er6-wired-ctl.service ]; then
rm -f "$pidfile"
exit 1
fi
""".strip().splitlines()
    lines = [s.strip() for s in script.splitlines() if s.strip() and not s.lstrip().startswith("#")]
    require(script.splitlines()[:1] == ["#!/bin/sh"] and lines == expected + ["exec " + COMMAND],
            "unexpected launcher command or exec mismatch")
    require(CTL in tools, "controller help unavailable")
    missing = flags(COMMAND) - {"--library-path"} - tools[CTL][1]
    require(not missing, "unsupported flags: " + " ".join(sorted(missing)))
    return "unit + shell, 4 controller flags"


def main():
    tools = {}
    failed = False
    print("CHECK                RESULT  DETAIL")
    for label, check in (("ABI & integrity", integrity), ("Fake bus & guard", isolation),
                         ("Service contract", contract)):
        try:
            detail = check(tools)
            status = "PASS"
        except (OSError, ValueError, subprocess.TimeoutExpired) as exc:
            failed = True
            status, detail = "FAIL", str(exc).replace(SECRET, "[redacted]")
        print("{:<20} {:<7} {}".format(label, status, detail))
    return int(failed)


if __name__ == "__main__":
    sys.exit(main())
