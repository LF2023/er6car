#!/bin/sh
set -eu
umask 077

action='@ACTION@'
target='@TARGET@'
sha='@SHA@'
checksha='@CHECK_SHA@'
base=/data/carplay
dir=$base/scripts
check=$dir/check-mutex.sh
lock=$base/.ops-lock
pidfile=$dir/carplay.pid
daemon=$base/er6-carplay-daemon
loader=$base/sysroot/ld-linux-armhf.so.3
proc=/proc
fail() { echo "manage: $1" >&2; exit 1; }
absent() { [ ! -e "$1" ] && [ ! -L "$1" ]; }
regular() { [ ! -L "$1" ] && [ -f "$1" ]; }
verify() {
    regular "$1" || fail "unsafe file"
    digest=$(sha256sum < "$1") || fail "hash failed"
    [ "${digest%% *}" = "$2" ] || fail "SHA-256 mismatch"
}
case "$action" in install|uninstall) ;; *) fail "invalid action" ;; esac
[ "$target" = "$dir/start-carplay.sh" ] && [ "$base" != / ] || fail "unsafe target"
[ ! -L "$base" ] && [ "$(CDPATH= cd -P "$base" && pwd -P)" = "$base" ] || fail "unsafe base"
tmp=
staged=
added=no
cleanup() {
    [ -z "$tmp" ] || rm -f "$tmp"
    if [ "$added" = yes ] && [ "$staged" -ef "$check" ] && absent "$target"; then
        rm -f "$check"
    fi
    [ -z "$staged" ] || rm -f "$staged"
    rmdir "$lock"
}
mkdir "$lock" || fail "operations lock"
trap cleanup EXIT
trap 'exit 1' HUP INT TERM
if absent "$dir"; then
    [ "$action" = install ] || exit 0
    mkdir "$dir"
fi
[ -d "$dir" ] && [ ! -L "$dir" ] || fail "unsafe scripts directory"
absent "$target" || verify "$target" "$sha"
absent "$check" || verify "$check" "$checksha"

if [ "$action" = install ]; then
    [ -d "$base/sysroot" ] && [ ! -L "$base/sysroot" ] || fail "unsafe sysroot"
    for file in "$daemon" "$loader"; do
        regular "$file" && [ -x "$file" ] || fail "missing executable"
    done
    staged=$(mktemp "$dir/.mutex.XXXXXX")
    printf '%s' @CHECK_PAYLOAD@ > "$staged"
    verify "$staged" "$checksha"
    chmod 755 "$staged"
    ( unset CARPLAY_BASE HELLOCAR_BASE PROJ_LOCK PROC_ROOT SYSTEMCTL_BIN; sh "$staged" )
    tmp=$(mktemp "$dir/.start.XXXXXX")
    printf '%s' @PAYLOAD@ > "$tmp"
    verify "$tmp" "$sha"
    chmod 755 "$tmp"
    if absent "$check"; then
        ln -T "$staged" "$check"
        added=yes
    fi
    if absent "$target"; then ln -T "$tmp" "$target"; fi
    verify "$check" "$checksha"
    verify "$target" "$sha"
    [ -x "$target" ] && [ -x "$check" ] || fail "not executable"
    exit 0
fi

same_pid() {
    regular "$pidfile" && printf '%s\n' "$pid" | cmp -s - "$pidfile"
}
if ! absent "$pidfile"; then
    verify "$target" "$sha"
    regular "$pidfile" || fail "unsafe PID file"
    IFS= read -r pid < "$pidfile" || fail "invalid PID"
    case "$pid" in ''|0*|1|*[!0-9]*) fail "invalid PID" ;; esac
    [ "${#pid}" -le 7 ] && [ "$pid" -le 4194304 ] && same_pid || fail "invalid PID"
    [ -d "$proc/$pid" ] && [ ! -L "$proc/$pid" ] && regular "$proc/$pid/cmdline" ||
        fail "unverifiable PID"
    printf '%s\000' "$loader" --library-path "$base/sysroot" "$daemon" --dry-run |
        cmp -s - "$proc/$pid/cmdline" || fail "PID command mismatch"
    kill -TERM "$pid" || fail "TERM failed"
    count=0
    while ! absent "$proc/$pid"; do
        [ "$count" -lt 10 ] || fail "exit timeout"
        sleep 1
        count=$((count + 1))
    done
    same_pid || fail "PID file changed"
    rm "$pidfile"
fi
if ! absent "$target"; then verify "$target" "$sha"; rm "$target"; fi
if ! absent "$check"; then verify "$check" "$checksha"; rm "$check"; fi
