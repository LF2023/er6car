[CmdletBinding()]
param(
    [Parameter(Mandatory)][string]$BinaryPath,
    [ipaddress]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445,
    [ipaddress]$RouterIp='192.168.3.250',
    [ValidateScript({ $_ -eq 18888 })][int]$HttpPort=18888,
    [switch]$DryRun,
    [switch]$ConfirmApply
)
$ErrorActionPreference='Stop'
if ($RouterIp.AddressFamily -ne 'InterNetwork') { throw 'Router IPv4 required' }
if ($CarIp.AddressFamily -ne 'InterNetwork') { throw 'Car IPv4 required' }
$name='er6-usb-wired-ctl'
$file=Get-Item -LiteralPath $BinaryPath
if ($file.PSIsContainer -or $file.Length -lt 52) { throw 'Expected an ARM ELF binary' }
$source=[IO.File]::OpenRead($file.FullName)
try {
    $header=[byte[]]::new(52)
    if ($source.Read($header,0,52) -ne 52 -or
        [BitConverter]::ToString($header,0,7) -ne '7F-45-4C-46-01-01-01' -or
        [BitConverter]::ToUInt16($header,16) -notin 2,3 -or
        [BitConverter]::ToUInt16($header,18) -ne 40) {
        throw 'Expected a little-endian ELF32 ARM executable or PIE'
    }
    $source.Position=0
    $hash=(Get-FileHash -InputStream $source -Algorithm SHA256).Hash.ToLowerInvariant()
} finally { $source.Dispose() }
$carScript=@'
sh -s <<'ER6_WIRED'
set -e
cd /data/hellocar
name=er6-usb-wired-ctl
backup=backups/er6-usb-wired-ctl.bak
mkdir .ops-lock
trap 'rm -rf .ops-lock' EXIT
test ! -L backups
for f in "$name" "$backup"; do
    test ! -L "$f"
    if [ -e "$f" ]; then test -f "$f"; fi
done
verify() {
    actual=$(sha256sum "$1")
    test "${actual%% *}" = "$2"
}
wget -O ".ops-lock/$name.gz" "http://@HOST@:@PORT@/$name.gz"
gunzip ".ops-lock/$name.gz"
chmod 755 ".ops-lock/$name"
verify ".ops-lock/$name" @HASH@
if [ -f "$name" ]; then
    mkdir -p backups
    old=$(sha256sum "$name")
    if [ "${old%% *}" = @HASH@ ]; then
        test -x "$name"
        echo ER6_WIRED_OK
        exit 0
    fi
    cp -p "$name" .ops-lock/previous
    verify .ops-lock/previous "${old%% *}"
    mv -f .ops-lock/previous "$backup"
    verify "$backup" "${old%% *}"
fi
mv -f ".ops-lock/$name" "./$name"
verify "$name" @HASH@
test -x "$name"
echo ER6_WIRED_OK
ER6_WIRED
'@
$carScript=$carScript.Replace('@HOST@',"$RouterIp").Replace('@PORT@',"$HttpPort").Replace('@HASH@',$hash)
$router="root@$RouterIp"
$remote='/tmp/er6-ops-stage'
$stage=Join-Path $PSScriptRoot ('.wired-'+[guid]::NewGuid().ToString('N'))
if ($DryRun -or !$ConfirmApply) {
    "DRY-RUN $CarIp port $Port - requires -ConfirmApply"
    "gzip $($file.FullName) -> $stage\$name.gz SHA256=$hash"
    "scp -O -> ${router}:$remote/ then uhttpd -f -p 0.0.0.0:$HttpPort -h $remote"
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
    $source=[IO.File]::OpenRead($file.FullName)
    try {
        $dest=[IO.File]::Create((Join-Path $stage "$name.gz"))
        try {
            $gzip=[IO.Compression.GZipStream]::new($dest,[IO.Compression.CompressionMode]::Compress)
            try { $source.CopyTo($gzip) } finally { $gzip.Dispose() }
        } finally { $dest.Dispose() }
    } finally { $source.Dispose() }
    $routerAttempted=$true
    Invoke-Er6Router @'
set -e
umask 077
mkdir /tmp/er6-ops-stage
echo @TOKEN@ > /tmp/er6-ops-stage/.owner
'@
    & scp.exe -O @options (Join-Path $stage "$name.gz") "${router}:$remote/"
    if ($LASTEXITCODE -ne 0) { throw "scp failed for $name" }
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
    if ($result -cnotmatch '(?m)^ER6_WIRED_OK\r?$') { throw 'Wired deployment unconfirmed. Check target and backup before retrying.' }
    "Wired controller installed and verified. SHA256=$hash"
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
