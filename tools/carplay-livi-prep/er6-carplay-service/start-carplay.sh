#!/bin/sh
set -eu
umask 077

base=${CARPLAY_BASE:-/data/carplay}
dir=$base/scripts
daemon=$base/er6-carplay-daemon
loader=$base/sysroot/ld-linux-armhf.so.3
check=$dir/check-mutex.sh
pidfile=$dir/carplay.pid
fail() { echo "start: $1" >&2; exit 1; }
[ "$#" -eq 0 ] || fail "arguments refused"
case "$base" in /*) ;; *) fail "absolute base required" ;; esac
[ "$base" != / ] && [ "$(CDPATH= cd -P "$base" && pwd -P)" = "$base" ] || fail "unsafe base"
for path in "$dir" "$base/sysroot"; do
    [ -d "$path" ] && [ ! -L "$path" ] || fail "unsafe directory"
done
for path in "$0" "$dir/start-carplay.sh" "$check" "$daemon" "$loader"; do
    [ ! -L "$path" ] && [ -f "$path" ] && [ -x "$path" ] || fail "unsafe or missing executable"
done
guard() {
    [ ! -e "$base/.ops-lock" ] && [ ! -L "$base/.ops-lock" ] || fail "operations lock"
    ( . "$check" )
    [ ! -e "$base/.ops-lock" ] && [ ! -L "$base/.ops-lock" ] || fail "operations lock"
}
guard
[ ! -L "$pidfile" ] && (set -C; printf '%s\n' "$$" > "$pidfile") || fail "PID occupied"
cleanup() {
    if [ ! -L "$pidfile" ] && [ -f "$pidfile" ] && printf '%s\n' "$$" | cmp -s - "$pidfile"; then
        rm -f "$pidfile"
    fi
}
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
guard --recheck
# Foreground only. Never forward arbitrary flags or request hardware access.
exec "$loader" --library-path "$base/sysroot" "$daemon" --dry-run
