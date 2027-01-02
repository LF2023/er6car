[CmdletBinding()]
param(
    [ValidateSet('Inspect','RebuildFromBackups','Disable','Restore')][string]$Action='Inspect',
    [ipaddress]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445,
    [switch]$DryRun,
    [switch]$ConfirmApply
)
$ErrorActionPreference='Stop'
if ($CarIp.AddressFamily -ne 'InterNetwork') { throw 'Car IPv4 required' }
$operation=switch ($Action) {
    Inspect { '' }
    RebuildFromBackups {
@'
for src in last_peer.mate30.bak last_peer; do
    test -s "$src"
done
tmp=$(mktemp ./trusted_peers.XXXXXX)
awk '
    FNR==1 { files++ }
    {
        sub(/\r$/, "")
        key=tolower($0)
        gsub(/[:-]/, "", key)
        if (FNR!=1 || length(key)!=12 || key ~ /[^0-9a-f]/ ||
            (length($0)!=12 && $0 !~ /^([[:xdigit:]][[:xdigit:]][:-])+[[:xdigit:]][[:xdigit:]]$/)) exit 1
        if (!seen[key]++) print
    }
    END { if (files!=2) exit 1 }
' last_peer.mate30.bak last_peer > "$tmp"
test -s "$tmp"
chmod 600 "$tmp"
mv -f "$tmp" trusted_peers
'@
    }
    Disable {
@'
test -f trusted_peers
test ! -e trusted_peers.disabled.bak
chmod 600 trusted_peers
mv trusted_peers trusted_peers.disabled.bak
'@
    }
    Restore {
@'
test -f trusted_peers.disabled.bak
test ! -e trusted_peers
chmod 600 trusted_peers.disabled.bak
mv trusted_peers.disabled.bak trusted_peers
'@
    }
}
$script=@'
sh -s <<'ER6_PEERS'
set -e
cd /data/hellocar/state
@OPERATION@
count=0
if [ -f trusted_peers ]; then
    count=$(awk 'END {print NR+0}' trusted_peers)
fi
echo "TRUSTED_PEERS_COUNT=$count"
for f in last_peer last_peer.mate30.bak trusted_peers.disabled.bak; do
    if [ -f "$f" ]; then echo "$f=present"; else echo "$f=missing"; fi
done
echo ER6_PEERS_OK
ER6_PEERS
'@
if ($Action -ne 'Inspect') {
    $guard=@'
umask 077
mkdir .peers-lock
tmp=
trap 'if [ -n "$tmp" ]; then rm -f "$tmp"; fi; rmdir .peers-lock' EXIT
for f in trusted_peers trusted_peers.disabled.bak last_peer last_peer.mate30.bak; do
    test ! -L "$f"
    if [ -e "$f" ]; then test -f "$f"; fi
done
'@
    $operation=$guard+"`n"+$operation
}
$script=$script.Replace('@OPERATION@',$operation)
if ($DryRun -or ($Action -ne 'Inspect' -and !$ConfirmApply)) {
    "DRY-RUN $CarIp port $Port - $Action (changes require -ConfirmApply)"
    $script
    return
}
$path=Join-Path $PSScriptRoot ('.peers-'+[guid]::NewGuid().ToString('N')+'.sh')
try {
    [IO.File]::WriteAllText($path,$script,[Text.UTF8Encoding]::new($false))
    $reply=& "$PSScriptRoot\Invoke-Er6Shell.ps1" -CarIp $CarIp -Port $Port -ScriptPath $path
    if ($reply -cnotmatch '(?m)^ER6_PEERS_OK\r?$') { throw "Peer action unconfirmed: $Action. Inspect before retrying." }
    $reply -split '\r?\n' | Where-Object {
        $_ -cmatch '^(TRUSTED_PEERS_COUNT=[0-9]+|(last_peer(\.mate30\.bak)?|trusted_peers\.disabled\.bak)=(present|missing))$'
    }
} finally {
    if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path -Force }
}
