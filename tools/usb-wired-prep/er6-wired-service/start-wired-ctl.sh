#!/bin/sh
# SPDX-License-Identifier: MIT
set -eu
umask 077
cd /data/hellocar
pidfile=/data/hellocar/scripts/wired-ctl.pid
test ! -L scripts
test ! -e .ops-lock
test ! -e /etc/systemd/system/er6-wired-ctl.service
test -x sysroot/ld-linux-armhf.so.3
test -x er6-usb-wired-ctl
# Refuse concurrent starts, including a stale PID until verified by uninstall.
test ! -L "$pidfile"
(set -C; echo "$$" > "$pidfile") || exit 1
if [ -e .ops-lock ] || [ -e /etc/systemd/system/er6-wired-ctl.service ]; then
    rm -f "$pidfile"
    exit 1
fi
exec /data/hellocar/sysroot/ld-linux-armhf.so.3 --library-path /data/hellocar/sysroot /data/hellocar/er6-usb-wired-ctl --watch --apply --interval-ms 1000 --ncm-wait-secs 15
