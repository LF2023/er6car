#!/usr/bin/env python3
# SPDX-License-Identifier: MIT
"""Synthetic fixtures only. No ARM artifacts, subprocesses or WSL required."""
import subprocess
import unittest
from unittest.mock import patch

import run_carplay_e2e as e2e

HEADER = "  Class: ELF32\n  Machine: ARM\n  Tag_CPU_arch: v7\n"


class Offline(unittest.TestCase):
    def test_numeric_versions(self):
        self.assertEqual(e2e.abi(HEADER, "GLIBC_2.9 GLIBC_2.34 GLIBC_2.3.4"), "2.34")

    def test_invalid_elf(self):
        for field in ("ELF32", "ARM", "v7"):
            with self.subTest(field=field), self.assertRaises(ValueError):
                e2e.abi(HEADER.replace(field, field + "X"), "GLIBC_2.34")

    def test_invalid_versions(self):
        for info in ("", "GLIBC_2.9 GLIBC_PRIVATE", "GLIBC_2.34 GLIBC_ABI_DT_RELR",
                     "GLIBC_2.35", "GLIBC_2.34.1", "GLIBC_2.9 GLIBC_unknown"):
            with self.subTest(info=info), self.assertRaises(ValueError):
                e2e.abi(HEADER, info)

    def test_private_output(self):
        for value in ("02:00:00:" + "00:00:01", "02-00-00-" + "00-00-01", "020000000001",
                      "0200.0000.0001", '{"pin":"1234"}', "PIN code 123456",
                      "TEST00000" + "00000001", "VIN=TEST", "serial_" + "number: AA001",
                      '{"serial":"demo"}', "S/N: dummy", "-----BEGIN " + "RSA PRIVATE KEY-----",
                      "-----BEGIN " + "PRIVATE KEY-----", "private_key=example"):
            with self.subTest(value=value), self.assertRaises(ValueError):
                e2e.privacy(value)

    def test_public_output(self):
        e2e.privacy('{"sample_rate":48000,"ms":12000}', "1314:1521 --version 0.1.0")

    def test_stderr_on_expected_failure(self):
        result = subprocess.CompletedProcess([], 2, b"", b"serial=DO_NOT_PRINT")
        with patch.object(subprocess, "run", return_value=result):
            with self.assertRaises(ValueError) as error:
                e2e.Suite(".").run(["dummy"], 2)
        self.assertNotIn("DO_NOT_PRINT", str(error.exception))

    def test_layout(self):
        view = dict(screen=[960, 1280], safe_xywh=[0, 80, 960, 1080],
                    source=[1280, 720], dst_xywh=[0, 350, 960, 540])
        payload = dict(width=960, height=1280)
        plan = dict(messages=[dict(name="Open", msg_type=1, payload_len=28),
                              dict(name="BoxSettings", msg_type=25, payload=payload)])
        e2e.layout(view, plan)
        for key in view:
            with self.subTest(key=key), self.assertRaises(ValueError):
                e2e.layout(dict(view, **{key: [0, 0]}), plan)
        payload.update(width=1280, height=960)
        with self.assertRaises(ValueError):
            e2e.layout(view, plan)

    def test_center(self):
        rect = [0, 0, 960, 1280]
        data = dict(viewport=rect, pixel=[480, 640], normalized=[.500521376, .500390930])
        media = dict(x_norm=5000, y_norm=5000)
        e2e.touch((480, 640), rect, data, media)
        with self.assertRaises(ValueError):
            e2e.touch((480, 640), rect, data, dict(media, x_norm=5001))
        with self.assertRaises(ValueError):
            e2e.touch((480, 640), rect, dict(data, normalized=[.5, .5]), media)

    def test_letterbox(self):
        rect = [0, 370, 960, 540]
        data = dict(viewport=rect, pixel=[959, 370], normalized=[1, 0])
        e2e.touch((1050, 30), rect, data)
        for change in (dict(pixel=[960, 370]), dict(normalized=[1, -.01]),
                       dict(viewport=[0, 350, 960, 540])):
            with self.assertRaises(ValueError):
                e2e.touch((1050, 30), rect, dict(data, **change))

    def test_strict_boolean(self):
        with self.assertRaises(ValueError):
            e2e.fields({"ok": 1}, ok=True)

    def test_broken_audit(self):
        data = dict(dry_run=True, faults=False, state="Shutdown", ms=100,
                    audit=[{"from": "Streaming", "to": "Shutdown", "ms": 100}])
        with self.assertRaises(ValueError):
            e2e.audit(data, False)

    def test_mutating_snapshot(self):
        plan = dict(dry_run=True, rate=48000, duck_db=-12,
                    snapshot=[["amixer", "cset", "name=Asp Primary-Balance"]])
        with self.assertRaisesRegex(ValueError, "snapshot command"):
            e2e.duck(plan)


if __name__ == "__main__":
    unittest.main(verbosity=2)
