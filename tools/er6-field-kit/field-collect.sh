#!/bin/sh
set -eu
umask 077
export LC_ALL=C

sys=${SYS_ROOT:-/sys}
route=${ROUTE_FILE:-/proc/net/route}
log=${HELLOCAR_LOG:-/data/hellocar/hellocar.log}
dm=${DMESG_BIN:-dmesg}
pre=${PREFLIGHT_BIN:-}
out=${OUT_DIR:-}

# Only create a fresh private directory. Relative names are for fixture runs.
if [ -n "$out" ]; then
    case "$out" in
        /data/er6-field-*) name=${out#/data/} ;;
        er6-field-*) [ "$sys" != /sys ] || exit 2; name=$out ;;
        *) exit 2 ;;
    esac
    case "$name" in *[!A-Za-z0-9_-]*) exit 2 ;; esac
    mkdir "$out" || exit 2
    set -C
    exec >"$out/field-collect.txt"
fi

# Suppress sensitive lines before any file or transport output.
filter() {
    awk '
    {
        l=tolower($0)
        if (l ~ /-----begin/) key=1
        if (key) { if (l ~ /-----end/) key=0; next }
        n=split(l,words,/[^a-z0-9]+/)
        suspect=0
        for (i=1; i<=n; i++) {
            if (length(words[i]) >= 17 ||
                (length(words[i]) == 12 && words[i] ~ /^[a-f0-9]+$/)) suspect=1
        }
        if (suspect || l ~ /serial|pass|pwd|psk|pin|vin|private.key|usb0|05c6:902d|address|dev_/ ||
            l ~ /[0-9a-f][0-9a-f][:-][0-9a-f][0-9a-f][:-][0-9a-f][0-9a-f][:-]/ ||
            l ~ /[a-f0-9][a-f0-9][a-f0-9][a-f0-9]\.[a-f0-9][a-f0-9][a-f0-9][a-f0-9]\./) {
            print "| [REDACTED]"; next
        }
        gsub(/[^ -~]/, "?")
        print "| " substr($0,1,512)
    }'
}

snapshot() {
    case "$1" in
        preflight)
            if [ -n "$pre" ] && [ -x "$pre" ]; then
                "$pre" || echo UNAVAILABLE
            else echo SKIPPED; fi ;;
        wwan0)
            dev=$sys/class/net/wwan0
            if [ -d "$dev" ]; then
                echo present=yes
                for attr in operstate carrier mtu; do
                    val=$(cat "$dev/$attr") || val=UNAVAILABLE
                    printf '%s=%s\n' "$attr" "$val"
                done
            else echo present=no; fi ;;
        route)
            awk 'NR==1 || $1=="wwan0"' "$route" || echo UNAVAILABLE ;;
        hellocar) tail -n 60 "$log" || echo UNAVAILABLE ;;
        dmesg) { "$dm" || echo UNAVAILABLE; } | tail -n 60 ;;
    esac
}

for part in preflight wwan0 route hellocar dmesg; do
    echo "BEGIN $part"
    snapshot "$part" 2>/dev/null | filter
    echo "END $part"
done
