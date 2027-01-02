#!/bin/sh
set -eu
umask 077

base=${CARPLAY_BASE:-/data/carplay}
hello=${HELLOCAR_BASE:-/data/hellocar}
proj=${PROJ_LOCK:-/tmp/er6-projection.lock}
proc=${PROC_ROOT:-/proc}
ctl=${SYSTEMCTL_BIN:-systemctl}

busy() { echo "mutex: $1" >&2; exit 1; }
absent() { [ ! -e "$1" ] && [ ! -L "$1" ]; }

if command -v "$ctl" >/dev/null 2>&1; then
    state=$("$ctl" is-active hellocar-daily.service 2>/dev/null) || :
    case "$state" in
        inactive|failed|unknown) ;;
        active|activating) busy "hellocar-daily $state" ;;
        *) busy "hellocar-daily status unavailable or busy" ;;
    esac
fi
[ -d "$proc" ] && [ -r "$proc" ] && [ -x "$proc" ] || busy "proc unavailable"
for cmd in "$proc"/[0-9]*/cmdline; do
    [ -f "$cmd" ] || continue
    # Match executable basenames, including a loader's program argument.
    args=$(LC_ALL=C tr '\000' '\n' < "$cmd" 2>/dev/null) || {
        [ ! -e "$cmd" ] && continue
        busy "cannot inspect process"
    }
    case "
$args
" in
        *"/hellocar
"*|*"
hellocar
"*) busy "hellocar process" ;;
    esac
done
absent "$hello/.ops-lock" || busy "hellocar operations lock"
# A stale or unidentifiable owner cannot safely be assumed idle.
absent "$proj" || busy "projection lock (HiCar or unknown owner)"
pidfile=$base/scripts/carplay.pid
if ! absent "$pidfile"; then
    # Only a sourced second pass in the launching shell can own this PID.
    [ "${1:-}" = --recheck ] && [ ! -L "$pidfile" ] && [ -f "$pidfile" ] &&
        printf '%s\n' "$$" | cmp -s - "$pidfile" || busy "carplay.pid conflict"
fi
