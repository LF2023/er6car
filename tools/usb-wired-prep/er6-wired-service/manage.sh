#!/bin/sh
# SPDX-License-Identifier: MIT
# Template expanded by WiredService.Common.ps1
set -eu
umask 077
action=@ACTION@
target=@TARGET@
expected=@SHA@
unit=er6-wired-ctl.service
service=/etc/systemd/system/er6-wired-ctl.service
launcher=/data/hellocar/scripts/start-wired-ctl.sh
pidfile=/data/hellocar/scripts/wired-ctl.pid
base=/data/hellocar
loader=$base/sysroot/ld-linux-armhf.so.3
binary=$base/er6-usb-wired-ctl
cd "$base"
test "$(pwd -P)" = "$base"
test ! -L scripts
test ! -L "$target"
verify() {
    test -f "$1" && test ! -L "$1" || return 1
    sum=$(sha256sum "$1") || return 1
    test "${sum%% *}" = "$expected"
}
absent() {
    test ! -e "$1" && test ! -L "$1"
}
if [ "$action" = install ]; then
    for file in "$binary" "$loader"; do
        test -f "$file" && test -x "$file" || exit 1
    done
fi
if [ "$target" = "$service" ]; then
    # Fail closed on ro or unrecognized root. Never change mount flags.
    awk '$2 == "/" { ok = ($4 ~ /(^|,)rw(,|$)/) } END { exit !ok }' /proc/mounts
    test -w "${service%/*}"
    command -v systemctl >/dev/null
fi
tmp=
mkdir .ops-lock
cleanup() {
    rc=$?
    trap - 0
    if [ -n "$tmp" ]; then rm -f "$tmp" || rc=1; fi
    rmdir .ops-lock || rc=1
    exit "$rc"
}
trap cleanup 0
trap 'exit 1' HUP INT TERM
if ! absent "$target"; then verify "$target"; fi

if [ "$action" = install ]; then
    if [ "$target" = "$service" ]; then
        absent "$launcher"
        absent "$pidfile"
        test ! -L logs
        mkdir -p logs
        test ! -L logs/wired-ctl.log
        mode=644
    else
        absent "$service"
        mkdir -p scripts
        mode=755
    fi
    if absent "$target"; then
        tmp=$(mktemp "$target.tmp.XXXXXX")
        cat > "$tmp" <<'ER6_FILE'
@PAYLOAD@
ER6_FILE
        chmod "$mode" "$tmp"
        verify "$tmp"
        # Same-directory hard link publishes atomically without overwriting.
        ln "$tmp" "$target"
        verify "$target"
    fi
    if [ "$target" = "$service" ]; then
        systemctl daemon-reload
    else
        test -x "$target"
    fi
    exit 0
fi
test "$action" = uninstall
if [ "$target" = "$service" ]; then
    if ! absent "$target"; then
        test "$(systemctl show -p FragmentPath --value "$unit")" = "$service"
        overrides=$(systemctl show -p DropInPaths --value "$unit")
        test -z "$overrides"
        systemctl stop "$unit"
        test "$(systemctl show -p ActiveState --value "$unit")" = inactive
        rm "$target"
    fi
    systemctl daemon-reload
else
    if ! absent "$pidfile"; then
        verify "$target"
        test -f "$pidfile" && test ! -L "$pidfile" || exit 1
        pid=$(cat "$pidfile")
        case "$pid" in ''|*[!0-9]*|0*|1|??????????*) exit 1 ;; esac
        test -r /proc/self/cmdline
        if [ -d "/proc/$pid" ]; then
            wanted=$(printf '%s\000' "$loader" --library-path "$base/sysroot" "$binary" --watch --apply --interval-ms 1000 --ncm-wait-secs 15 | sha256sum)
            actual=$(sha256sum "/proc/$pid/cmdline")
            test "${wanted%% *}" = "${actual%% *}"
            kill -TERM "$pid"
            n=0
            while [ -d "/proc/$pid" ]; do
                test "$n" -lt 25
                sleep 1
                n=$((n+1))
            done
        fi
        rm "$pidfile"
    fi
    rm -f "$target"
    absent "$pidfile"
fi
absent "$target"
