[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$CandidateDir,
    [ipaddress]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445,
    [ipaddress]$RouterIp='192.168.3.250',
    [ValidateScript({ $_ -eq 18888 })][int]$HttpPort=18888,
    [switch]$ConfirmApply
)
$ErrorActionPreference='Stop'
if ($RouterIp.AddressFamily -ne 'InterNetwork') { throw 'Router IPv4 required' }
$names='hellocar','hicar-consumer'
$local=@{}
$hash=@{}
foreach ($name in $names) {
    $file=Get-Item -LiteralPath (Join-Path $CandidateDir "build\$name")
    if ($file.PSIsContainer -or !$file.Length) { throw "Missing or empty build\$name" }
    $local[$name]=$file.FullName
    $hash[$name]=(Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
}
$carScript=@'
sh -s <<'ER6_APPLY'
set -e
cd /data/hellocar
backup=backups/v26-before-p1
unit=hellocar-daily.service
check_backup() {
    for n in hellocar hicar-consumer; do
        [ -f "$backup/$n" ] && [ -s "$backup/$n" ] || return 1
    done
}
rollback() {
    check_backup || return 1
    systemctl stop "$unit" || return 1
    for n in hellocar hicar-consumer; do
        cp "$backup/$n" ".ops-lock/$n" || return 1
        chmod 755 ".ops-lock/$n" || return 1
        src=$(sha256sum "$backup/$n") || return 1
        dst=$(sha256sum ".ops-lock/$n") || return 1
        [ "${src%% *}" = "${dst%% *}" ] || return 1
        mv -f ".ops-lock/$n" "./$n" || return 1
    done
    systemctl start "$unit" || return 1
    sleep 3
    [ "$(systemctl is-active "$unit")" = active ] || return 1
}
finish() {
    trap - EXIT
    set +e
    if [ "$changed" = yes ]; then
        if rollback; then echo ER6_ROLLBACK_OK; else echo ER6_ROLLBACK_FAILED; fi
    fi
    if [ "$staged" = yes ]; then rm -rf .ops-stage; fi
    rm -rf .ops-lock
}
check_backup
mkdir .ops-lock
changed=no
staged=no
trap finish EXIT
mkdir .ops-stage
staged=yes
for name in hellocar hicar-consumer; do
    wget -O ".ops-stage/$name.gz" "http://@HOST@:@PORT@/$name.gz"
    gunzip ".ops-stage/$name.gz"
    chmod 755 ".ops-stage/$name"
    actual=$(sha256sum ".ops-stage/$name")
    case "$name" in
        hellocar) expected=@MAIN@ ;;
        hicar-consumer) expected=@CONSUMER@ ;;
    esac
    test "${actual%% *}" = "$expected"
    test ! -d "$name"
done
check_backup
changed=yes
systemctl stop "$unit"
mv -f .ops-stage/hellocar ./hellocar
mv -f .ops-stage/hicar-consumer ./hicar-consumer
rmdir .ops-stage
staged=no
systemctl start "$unit"
sleep 3
test "$(systemctl is-active "$unit")" = active
changed=no
echo ER6_DEPLOY_OK
ER6_APPLY
'@
$carScript=$carScript.Replace('@HOST@',"$RouterIp").Replace('@PORT@',"$HttpPort").Replace('@MAIN@',$hash.hellocar).Replace('@CONSUMER@',$hash['hicar-consumer'])
$router="root@$RouterIp"
$remote='/tmp/er6-ops-stage'
$stage=Join-Path $env:TEMP 'er6-ops-stage'
if (!$ConfirmApply) {
    "DRY-RUN $CarIp port $Port - requires -ConfirmApply"
    foreach ($name in $names) { "gzip $($local[$name]) -> $stage\$name.gz SHA256=$($hash[$name])" }
    "scp -O -> ${router}:$remote/ then uhttpd -f -p 0.0.0.0:$HttpPort -h $remote"
    'Rollback anchor: /data/hellocar/backups/v26-before-p1'
    $carScript
    "Finally stop temporary uhttpd and remove $remote and $stage"
    return
}
$token=[guid]::NewGuid().ToString('N')
$options='-o','BatchMode=yes','-o','ConnectTimeout=10','-o','StrictHostKeyChecking=yes'
function Invoke-Er6Router([string]$Command) {
    $body=$Command.Replace('@TOKEN@',$token).Replace('@PORT@',"$HttpPort")
    $body | & ssh.exe @options $router "tr -d '\r' | sh -s"
    if ($LASTEXITCODE -ne 0) { throw "Router SSH failed ($LASTEXITCODE)" }
}
$routerAttempted=$false
$cleanupErrors=@()
New-Item -Path $stage -ItemType Directory -ErrorAction Stop | Out-Null
try {
    foreach ($name in $names) {
        $source=[IO.File]::OpenRead($local[$name])
        try {
            $dest=[IO.File]::Create((Join-Path $stage "$name.gz"))
            try {
                $gzip=[IO.Compression.GZipStream]::new($dest,[IO.Compression.CompressionMode]::Compress)
                try { $source.CopyTo($gzip) } finally { $gzip.Dispose() }
            } finally { $dest.Dispose() }
        } finally { $source.Dispose() }
    }
    $routerAttempted=$true
    Invoke-Er6Router @'
set -e
umask 077
mkdir /tmp/er6-ops-stage
echo @TOKEN@ > /tmp/er6-ops-stage/.owner
'@
    foreach ($name in $names) {
        & scp.exe -O @options (Join-Path $stage "$name.gz") "${router}:$remote/"
        if ($LASTEXITCODE -ne 0) { throw "scp failed for $name" }
    }
    Invoke-Er6Router @'
set -e
cd /tmp/er6-ops-stage
test "$(cat .owner)" = @TOKEN@
uhttpd -f -p 0.0.0.0:@PORT@ -h /tmp/er6-ops-stage </dev/null >/dev/null 2>&1 &
pid=$!
echo "$pid" > .pid
sleep 1
kill -0 "$pid"
'@
    $result=& "$PSScriptRoot\Invoke-Er6Shell.ps1" -CarIp $CarIp -Port $Port -Script $carScript -TimeoutSec 180
    if ($result -cmatch '(?m)^ER6_ROLLBACK_OK\r?$') { throw 'Deployment failed. v26 restored and active.' }
    if ($result -cmatch '(?m)^ER6_ROLLBACK_FAILED\r?$') { throw 'Deployment and automatic rollback failed. Check v26 immediately.' }
    if ($result -cnotmatch '(?m)^ER6_DEPLOY_OK\r?$') { throw 'Deployment unconfirmed. Check status before retrying.' }
    'Candidate hashes verified and service active.'
} finally {
    if ($routerAttempted) {
        try {
            Invoke-Er6Router @'
dir=/tmp/er6-ops-stage
[ "$(cat "$dir/.owner" 2>/dev/null)" = @TOKEN@ ] || exit 0
rc=0
if [ -f "$dir/.pid" ]; then
    pid=$(cat "$dir/.pid")
    case "$pid" in
        ''|*[!0-9]*|0|1) rc=1 ;;
        *)
            if kill -0 "$pid" 2>/dev/null; then
                args=$(tr '\000' ' ' < "/proc/$pid/cmdline")
                case "$args" in
                    *"uhttpd -f -p 0.0.0.0:@PORT@ -h $dir "*) kill "$pid" || rc=1 ;;
                    *) rc=1 ;;
                esac
            fi ;;
    esac
fi
rm -rf "$dir" || rc=1
exit "$rc"
'@
        } catch { $cleanupErrors+='router'; Write-Warning 'Verify router process and staging cleanup.' }
    }
    try { Remove-Item -LiteralPath $stage -Recurse -Force }
    catch { $cleanupErrors+='local'; Write-Warning "Verify cleanup of $stage" }
}
if ($cleanupErrors.Count) { throw "Cleanup incomplete: $cleanupErrors" }
