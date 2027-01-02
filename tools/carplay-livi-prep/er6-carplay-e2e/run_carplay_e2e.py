#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Local ARMv7 contract checks. No device scans or service commands."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

PREP = Path(__file__).resolve().parent.parent
MODULES = ("session", "usb", "media", "daemon", "display", "alsa")
QEMU = ("qemu-arm-static", "-L", "/usr/arm-linux-gnueabihf")
SCREEN = [960, 1280]

LEAKS = {
    "MAC": r"(?i)(?<![0-9a-f])(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}(?![0-9a-f])"
           r"|\b(?:[0-9a-f]{4}\.){2}[0-9a-f]{4}\b|\b[0-9a-f]{12}\b",
    "VIN": r"(?i)\b[A-HJ-NPR-Z0-9]{17}\b",
    "identifier": r"""(?ix)\b(?:pin(?:[_ -]?code)?|vin|serial(?:[_ -]?(?:number|no))?|
                    s/n|sn|mac(?:[_ -]?address)?|private[_ -]?key)\b["']?
                    (?:\s*[:=]\s*|\s+)["']?[a-z0-9_+/.-]+""",
    "private key": r"(?i)-----BEGIN [A-Z0-9 -]*PRIVATE KEY-----",
}


def require(ok, message):
    if not ok:
        raise ValueError(message)


def privacy(*streams):
    for stream in streams:
        for kind, pattern in LEAKS.items():
            require(not re.search(pattern, stream), "possible " + kind + " leak")


def abi(header, info):
    for key, value in (("Class", "ELF32"), ("Machine", "ARM"), ("Tag_CPU_arch", "v7")):
        require(re.search(r"(?m)^\s*" + key + r":\s*" + value + r"\s*$", header),
                "expected " + value)
    versions = re.findall(r"\bGLIBC_([\w.]+)", info)
    require(versions and all(re.fullmatch(r"\d+(?:\.\d+)+", v) for v in versions),
            "missing or unsupported GLIBC requirement")
    highest = max(tuple(map(int, v.split("."))) for v in versions)
    result = ".".join(map(str, highest))
    require(highest <= (2, 34), "GLIBC too new: " + result)
    return result


def fields(obj, **expected):
    for key, value in expected.items():
        require(type(obj.get(key)) is type(value) and obj[key] == value,
                "unexpected or missing " + key)


def source(module, filename):
    path = PREP / ("er6-carplay-" + module) / "src" / filename
    code = path.read_text(encoding="utf-8").split("#[cfg(test)]")[0]
    return re.sub(r"\s+", "", re.sub(r"//[^\n]*|/\*.*?\*/", "", code, flags=re.S))


def isolation(binary):
    code = source("usb", "device.rs")
    guard = ('letvid=matchread_id(&path,"idVendor"){'
             'Some(0x05c6|0x1d6b|0x12d1|0x339b)=>continue,'
             'Some(0x1314)=>0x1314,_=>continue,};'
             'ifletSome(pid@(0x1520|0x1521))=read_id(&path,"idProduct"){'
             'found.push(Dongle{vid,pid});}')
    require(guard in code and code.count("found.push") == 1, "USB source allowlist")
    require(all(s in binary for s in (b"idVendor", b"idProduct", b"--plan-init",
                                      b"/sys/bus/usb/devices")), "USB binary strings")
    require(not any(s in binary.lower() for s in
                    (b"05c6", b"902d", b"1d6b", b"12d1", b"339b", b"usb0",
                     b"/dev/bus/usb", b"/data/hellocar")), "protected USB target")
    # Current ARM little-endian scanner: MOVW 0x1314, CMP, BNE.
    # BIC clears PID bit zero before comparison with 0x1520 (also accepts 1521).
    vid = bytes.fromhex("141301e3 010050e1")
    pid = bytes.fromhex("0100c1e3 0180a0e1 201501e3 7000ffe6 010050e1")
    require(re.search(vid + rb"...\x1a.{0,96}" + re.escape(pid) + rb"...\x1a",
                      binary, re.S), "USB ARM allowlist changed; review scanner")
    init = source("usb", "init.rs")
    require("letwords=[self.width,self.height," in init and
            "Frame{msg_type:OPEN,payload:open}" in init, "Open dimensions")


def mutex():
    code = source("daemon", "arbiter.rs")
    for fragment in ('letdir=fs::canonicalize(parent)?;ifdir.starts_with("/data/hellocar")'
                     '||path.extension().is_none_or(|e|e!="lock"){returnErr(',
                     '.create_new(true).open(&path)', 'file.lock().and_then(',
                     'iffile.try_lock().is_err()||!same_file(&path,&file)?'
                     '||!stale(&record(&file)?){returnOk(None);}',
                     'ifself.owns()?{fs::remove_file(&self.path)?;'):
        require(fragment in code, "daemon lock guard changed: " + fragment)
    sim = source("session", "main.rs")
    require("lock.claim_hicar()" in sim and
            "ifsession.step(Negotiate,1)!=Err(Error::Busy(Projection::HiCar))" in sim
            and "drop(hicar);" in sim, "HiCar lease simulation")


def layout(view, plan):
    fields(view, screen=SCREEN, safe_xywh=[0, 80, 960, 1080],
           source=[1280, 720], dst_xywh=[0, 350, 960, 540])
    opening, settings = plan["messages"]
    fields(opening, name="Open", msg_type=1, payload_len=28)
    fields(settings, name="BoxSettings", msg_type=25)
    w, h = view["screen"]
    fields(settings["payload"], width=w, height=h)


def touch(point, rect, session, media=None):
    x, y, w, h = rect
    px = [min(max(p, start), start + size - 1)
          for p, start, size in zip(point, (x, y), (w, h))]
    fields(session, viewport=rect, pixel=px)
    uv = session["normalized"]
    require(len(uv) == 2, "touch axes")
    for axis, (start, size) in enumerate(((x, w), (y, h))):
        offset = px[axis] - start
        u = uv[axis]
        require(type(u) in (float, int) and 0 <= u <= 1 and
                abs(u - offset / (size - 1)) <= 1e-9, "session normalization")
        if media is not None:
            # Media uses full dimensions except at the inclusive last pixel.
            expected = 10000 if offset == size - 1 else offset * 10000 // size
            key = ("x_norm", "y_norm")[axis]
            fields(media, **{key: expected})
            require(abs(media[key] / 10000 - u) <= 1 / size + .0001,
                    "media/session disagreement")


def audit(data, faults):
    fields(data, dry_run=True, state="Shutdown", faults=faults)
    states, ms = ["Idle"], 0
    for event in data["audit"]:
        fields(event, **{"from": states[-1]})
        require(ms <= event["ms"] <= data["ms"], "audit time")
        ms = event["ms"]
        states.append(event["to"])
    require(states[-1] == "Shutdown" and "Streaming" in states and
            ("HiCarBusyBackoff" in states) == faults and
            ("Reconnecting" in states) == faults, "audit trail")
    for counter in ("busy", "timeouts", "disconnects", "corrupt", "underruns"):
        require(data[counter] > 0 if faults else data[counter] == 0, counter)


def duck(plan):
    fields(plan, dry_run=True, rate=48000, duck_db=-12)
    controls = set()
    for tool, action, control in plan["snapshot"]:
        require((tool, action) == ("amixer", "cget"), "snapshot command")
        controls.add(control)
    require({"name=Asp Primary-Balance", "name=Asp Primary-Fader"} <= controls,
            "missing primary mixer controls")


class Suite:
    def __init__(self, work):
        self.work = work
        self.paths = {}
        self.calls = 0
        self.label = "preflight"

    def run(self, command, expected=0):
        proc = subprocess.run(command, cwd=self.work, stdin=subprocess.DEVNULL,
                              stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              timeout=20, env={"LC_ALL": "C", "TMPDIR": self.work,
                                               "PATH": "/usr/bin:/bin"})
        out, err = (s.decode("utf-8", "replace") for s in (proc.stdout, proc.stderr))
        privacy(out, err)
        require(proc.returncode == expected,
                "exit %d, expected %d" % (proc.returncode, expected))
        return out

    def cli(self, module, *args, expected=0):
        self.label = module + " " + " ".join(map(str, args))
        out = self.run([*QEMU, self.paths[module], *map(str, args)], expected)
        self.calls += 1
        return out

    def result(self, module, *args):
        data = json.loads(self.cli(module, *args))
        require(isinstance(data, dict), "expected JSON object")
        privacy(json.dumps(data, ensure_ascii=False))
        return data

    def check(self):
        for module in MODULES:
            name = "er6-carplay-" + module
            self.label = name
            path = PREP / name / "build" / name
            self.paths[module] = path
            binary = path.read_bytes()
            version = abi(self.run(["readelf", "-hA", path]),
                          self.run(["readelf", "-V", path]))
            print(name, "SHA-256=" + hashlib.sha256(binary).hexdigest(),
                  "MAX_GLIBC=" + version)
            if module == "usb":
                isolation(binary)
        self.label = "mutex"
        mutex()
        print("PASS ABI, USB isolation and lock source contracts")
        for module in MODULES:
            help_text = self.cli(module, "--help")
            require("--help" in help_text and "--version" in help_text, "help flags")
            require(re.search(r"\b\d+\.\d+\.\d+\b", self.cli(module, "--version")),
                    "missing version")
            self.cli(module, "--invalid-flag", expected=2)
        print("PASS 6 CLI help/version/invalid (exit 2)")
        fields(self.result("session", "--simulate-session"), hicar_blocked=True,
               released=True, sample_rate=48000, call_preempted=True, debounced=True)
        for faults in (False, True):
            audit(self.result("daemon", "--simulate-" + ("faults" if faults else "session")),
                  faults)
        print("PASS session, HiCar exclusion, daemon normal/fault audit")
        fields(self.result("media", "--selftest"), ok=True, h264=True, audio=True, touch=True)
        fields(self.result("display", "--selftest"), selftest=True)
        fields(self.result("alsa", "--selftest"), ok=True, dry_run=True)
        duck(self.result("alsa", "--plan-duck"))
        print("PASS media/display/ALSA selftests and duck plan")
        view = self.result("display", "--layout")
        layout(view, self.result("usb", "--plan-init"))
        screen = view["screen"]
        for point in ((480, 640), (0, 0), (959, 1279), (-1, 1280), (960, -1), (240, 320)):
            session = self.result("session", "--map-touch", *screen, *point)
            media = self.result("media", "--map-touch", *point)
            touch(point, [0, 0, *screen], session, media)
        # Translate the safe-area destination to the session's full-screen center.
        x, y, w, h = view["dst_xywh"]
        top = (screen[1] - h) // 2
        for point in ((x, y), (480, y + h // 2), (959, y + h - 1),
                      (480, 0), (480, 1279)):
            mapped = (point[0], point[1] + top - y)
            session = self.result("session", "--map-touch", *view["source"], *mapped)
            touch(mapped, [x, top, w, h], session)
        print("PASS USB/display geometry, 6 portrait and 5 letterbox points")
        print("PASS %d QEMU calls, no privacy pattern matches" % self.calls)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--selftest", action="store_true", help="run without WSL tools")
    if parser.parse_args().selftest:
        import runpy
        import unittest
        tests = runpy.run_path(str(Path(__file__).with_name("Test-Er6CarplayE2EOffline.py")))
        suite = unittest.defaultTestLoader.loadTestsFromTestCase(tests["Offline"])
        return int(not unittest.TextTestRunner(verbosity=2).run(suite).wasSuccessful())
    suite = None
    try:
        with tempfile.TemporaryDirectory(prefix="er6-carplay-") as work:
            suite = Suite(work)
            suite.check()
    except (OSError, subprocess.TimeoutExpired, ValueError, TypeError, LookupError,
            AttributeError) as exc:
        detail = str(exc) if type(exc) in (ValueError, FileNotFoundError) else type(exc).__name__
        print("FAIL", suite.label if suite else "temporary directory", detail, file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
