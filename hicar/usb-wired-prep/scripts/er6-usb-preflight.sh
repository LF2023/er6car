#!/bin/sh
# Run in a subshell so the TCP shell can still emit its completion marker.
(
LC_ALL=C
export LC_ALL
scrub() {
    awk '
    {
        # Discard whole serial-bearing lines, including descriptors and logs.
        if (tolower($0) ~ /serial|(^|[^a-z])s\/?n[ :=]/) next
        gsub(/[[:xdigit:]][[:xdigit:]][:-][[:xdigit:]][[:xdigit:]][:-][[:xdigit:]][[:xdigit:]][:-][[:xdigit:]][[:xdigit:]][:-][[:xdigit:]][[:xdigit:]][:-][[:xdigit:]][[:xdigit:]]/, "[REDACTED_MAC]")
        print
    }'
}
attr() {
    if [ -r "$1" ]; then
        tr '\r\n' '  ' < "$1" | scrub
    fi
}
hosts=0
echo '[usb]'
for dev in /sys/bus/usb/devices/*; do
    [ -r "$dev/idVendor" ] && [ -r "$dev/idProduct" ] || continue
    case "$dev" in */usb*) ;; *) hosts=$((hosts + 1)) ;; esac
    printf '%s' "${dev##*/}"
    for key in idVendor idProduct bDeviceClass product manufacturer speed; do
        printf ' %s=%s' "$key" "$(attr "$dev/$key")"
    done
    echo
done
for role in /sys/class/usb_role/*/role /sys/class/dual_role_usb/*/mode /sys/class/udc/*/state; do
    [ -r "$role" ] && printf '%s=%s\n' "$role" "$(attr "$role")"
done

echo '[drivers]'
drivers='cdc[-_]ncm|cdc[-_]ether|usbnet|rndis[-_]host|dwc3|xhci|ehci|musb'
base="/lib/modules/$(uname -r)"
ncm=unknown
for file in "$base/modules.dep" "$base/modules.builtin"; do
    [ -r "$file" ] || continue
    echo "[$file]"
    grep -Ei "$drivers" "$file" | scrub
    if grep -Eq '(^|/)cdc[-_]ncm\.ko([.:[:space:]]|$)' "$file"; then
        case "$file" in *.builtin) ncm=builtin ;; *) ncm=indexed ;; esac
    fi
done
if [ -d /lib/modules ]; then
    matches=$(find /lib/modules -type f -name '*.ko*' | grep -Ei "/($drivers)[^/]*$" | scrub)
    printf '%s\n' "$matches"
    if [ "$ncm" != builtin ] && printf '%s\n' "$matches" | grep -F "$base/" | grep -Eq '/cdc[-_]ncm\.ko(\.|$)'; then
        ncm=on_disk
    fi
fi
echo '[kernel present]'
for mod in /sys/module/*; do
    printf '%s\n' "${mod##*/}"
done | grep -Ei "$drivers" | scrub
[ -d /sys/module/cdc_ncm ] && ncm=present
[ -d /sys/bus/usb/drivers/cdc_ncm ] && ncm=registered

echo '[links]'
(ip -o link || ifconfig -a || echo 'link listing unavailable') | scrub
interfaces=
for net in /sys/class/net/*; do
    name=${net##*/}
    case "$name" in
        usb*) ;;
        *) [ -r "$net/device/../idVendor" ] || continue ;;
    esac
    printf '%s state=%s carrier=%s\n' "$name" "$(attr "$net/operstate")" "$(attr "$net/carrier")" | scrub
    interfaces="${interfaces}${interfaces:+,}$name"
done
echo '[kernel log]'
dmesg | grep -Ei 'usb|ncm|dwc3|xhci|ehci|rndis' | scrub | tail -n 40
echo '[verdict]'
printf 'USB_HOST_DEVICES=%s\nCDC_NCM_DRIVER=%s\nUSB_NET_IFACES=%s\n' "$hosts" "$ncm" "${interfaces:-none}" | scrub
) 2>/dev/null
