[CmdletBinding()]
param(
    [ipaddress]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445,
    [switch]$ConfirmRestore
)
$ErrorActionPreference='Stop'
$restore=@'
sh -s <<'ER6_RESTORE'
set -e
cd /data/hellocar
backup=backups/v26-before-p1
for name in hellocar hicar-consumer; do
    test -f "$backup/$name" && test -s "$backup/$name" || exit 1
done
mkdir .ops-lock
trap 'rm -rf .ops-lock' EXIT
for name in hellocar hicar-consumer; do
    test ! -d "$name"
    cp "$backup/$name" ".ops-lock/$name"
    chmod 755 ".ops-lock/$name"
    expected=$(sha256sum "$backup/$name")
    staged=$(sha256sum ".ops-lock/$name")
    test "${expected%% *}" = "${staged%% *}"
done
systemctl stop hellocar-daily.service
for name in hellocar hicar-consumer; do
    mv -f ".ops-lock/$name" "./$name"
done
systemctl start hellocar-daily.service
sleep 3
test "$(systemctl is-active hellocar-daily.service)" = active
test -S /run/hellocar/media.sock
for name in hellocar hicar-consumer; do
    expected=$(sha256sum "$backup/$name")
    actual=$(sha256sum "$name")
    test "${expected%% *}" = "${actual%% *}"
    echo "$actual"
done
echo ER6_RESTORE_OK
ER6_RESTORE
'@
if (!$ConfirmRestore) {
    "DRY-RUN $CarIp port $Port - restore /data/hellocar/backups/v26-before-p1 (requires -ConfirmRestore)"
    $restore
    return
}
$result=& "$PSScriptRoot\Invoke-Er6Shell.ps1" -CarIp $CarIp -Port $Port -Script $restore -TimeoutSec 90
if ($result -cnotmatch '(?m)^ER6_RESTORE_OK\r?$') { throw 'Restore failed or unverified. Check service, media.sock and hashes.' }
$result -split '\r?\n' | Where-Object { $_ -cmatch '^[a-f0-9]{64}  (hellocar|hicar-consumer)$' }
'v26 restored. Service active, media.sock present, SHA-256 verified.'
