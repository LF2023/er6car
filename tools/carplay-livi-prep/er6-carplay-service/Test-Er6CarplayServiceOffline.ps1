[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2.0
. (Join-Path $PSScriptRoot 'CarplayService.Common.ps1')
function Assert-Test($Condition,[string]$Message) {
    if (!$Condition) { throw $Message }
}
function Assert-Rejected([scriptblock]$Test) {
    $rejected = $false
    try { & $Test | Out-Null } catch { $rejected = $true }
    Assert-Test $rejected "Expected refusal: $Test"
}
function Test-Reply([string]$Text) {
    $stream = [IO.MemoryStream]::new([Text.Encoding]::ASCII.GetBytes($Text))
    try { Receive-CarplayReply $stream 'test' ([Diagnostics.Stopwatch]::StartNew()) 2000 }
    finally { $stream.Dispose() }
}
Get-ChildItem -LiteralPath $PSScriptRoot -Filter '*.ps1' | ForEach-Object {
    $parseErrors = $null
    $tokens = $null
    [void][Management.Automation.Language.Parser]::ParseFile($_.FullName,[ref]$tokens,[ref]$parseErrors)
    Assert-Test (!$parseErrors) "AST failed: $($_.Name) $parseErrors"
}
$forbidden = 'remount|systemctl\s+(stop|restart|disable|enable)|v26-before-p1|usb0|05c6:902d|/etc/systemd/system/'
foreach ($name in 'manage.sh','check-mutex.sh','start-carplay.sh','CarplayService.Common.ps1','Install-Er6CarplayService.ps1','Uninstall-Er6CarplayService.ps1') {
    if ($name.EndsWith('.sh')) { $source = Read-CarplayTemplate $name }
    else { $source = [IO.File]::ReadAllText((Join-Path $PSScriptRoot $name)) }
    Assert-Test ($source -notmatch $forbidden) "Forbidden operation in $name"
}
foreach ($name in 'Install','Uninstall') {
    $entry = Join-Path $PSScriptRoot "$name-Er6CarplayService.ps1"
    $a = & $entry
    $b = & $entry -DryRun -ConfirmApply
    Assert-Test ($a.Preview -and $b.Preview -and $a.Endpoint -eq '192.168.3.50:4445' -and
        $a.Target -ceq '/data/carplay/scripts/start-carplay.sh' -and $a.Action -eq $name) 'DryRun'
    Assert-Test ($a.Sha256 -eq (Get-FileHash (Join-Path $PSScriptRoot 'start-carplay.sh')).Hash) 'Launcher SHA'
    Assert-Test ($a.MutexSha256 -eq (Get-FileHash (Join-Path $PSScriptRoot 'check-mutex.sh')).Hash) 'Mutex SHA'
}
Assert-Test ((Invoke-CarplayService check-mutex).Preview) 'Preview'
foreach ($bad in 'example.invalid','127.1','01.2.3.4','256.2.3.4','::1',"1.2.3.4`n") {
    Assert-Rejected { Invoke-CarplayService install -CarIp $bad }
}
Assert-Rejected { Invoke-CarplayService install -Port 0 }
Test-Reply "OK_test`r`nEND_test`n"
Assert-Rejected { Test-Reply "FAIL_test`nEND_test`n" }
Assert-Rejected { Test-Reply "OK_test`n" }
Assert-Rejected { Test-Reply "OK_other`nEND_test`n" }
Assert-Rejected { Test-Reply "OK_test`nFAIL_test`nEND_test`n" }
Write-Output "PASS PowerShell $($PSVersionTable.PSVersion) AST, templates, static safety, previews, IPv4, SHA and protocol"

$git = Get-Command git.exe -ErrorAction SilentlyContinue
$candidates = @()
if ($git) { $candidates += Join-Path (Split-Path (Split-Path $git.Source)) 'bin\sh.exe' }
$candidates += "$env:ProgramFiles\Git\bin\sh.exe","$env:LOCALAPPDATA\Programs\Git\bin\sh.exe"
$pathSh = Get-Command sh.exe -ErrorAction SilentlyContinue
if ($pathSh -and $pathSh.Source -match '\\Git\\') { $candidates += $pathSh.Source }
$sh = $candidates | Where-Object { Test-Path -LiteralPath $_ } | Select-Object -First 1
if (!$sh) { throw 'Git sh.exe required. Install Git for Windows.' }
$leaf = '.offline-' + [guid]::NewGuid().ToString('N')
$temp = Join-Path $PSScriptRoot $leaf
$oldMsys = $env:MSYS
$oldTmp = $env:TMPDIR
Push-Location $PSScriptRoot
try {
    [void](New-Item -ItemType Directory -Path $temp)
    $env:MSYS = 'winsymlinks:lnk'
    $env:TMPDIR = $temp
    $root = & $sh -c 'pwd -P'
    if ($LASTEXITCODE -ne 0 -or !$root) { throw 'Cannot run Git sh.exe' }
    $root = "$root/$leaf"
    if ($root -cnotmatch '^/[a-zA-Z0-9_./ -]+$') { throw 'Unsupported simulation path' }
    function Write-Simulation([string]$Name,[string]$Body) {
        [IO.File]::WriteAllText((Join-Path $temp $Name),$Body.Replace("`r",'') + "`n",[Text.Encoding]::ASCII)
    }
    $mock = @'
mock_term() {
    [ "$1" = -TERM ] && [ "$2" = 2345 ] || exit 91
    echo "$2" >> signal
    if [ ! -f hang ]; then rm "$proc/$2/cmdline"; rmdir "$proc/$2"; fi
}
sleep() { :; }
'@
    foreach ($action in 'install','uninstall') {
        $body = (New-CarplayPlan $action).Script
        # Keep both payloads byte-exact. Substitute only management paths.
        $body = $body.Replace("target='/data/carplay/scripts/start-carplay.sh'","target='$root/carplay/scripts/start-carplay.sh'")
        $body = $body.Replace("base=/data/carplay`n","base='$root/carplay'`n").Replace("proc=/proc`n","proc='$root/proc'`n")
        $body = $body.Replace('unset CARPLAY_BASE HELLOCAR_BASE PROJ_LOCK PROC_ROOT SYSTEMCTL_BIN; ','')
        Assert-Test ($body.Contains("base='$root/carplay'") -and $body.Contains("proc='$root/proc'") -and !$body.Contains('unset CARPLAY_BASE')) 'Isolation'
        $body = $body.Replace('kill -TERM','mock_term -TERM')
        Write-Simulation "$action.sh" ($body.Replace("umask 077`n`naction=", "umask 077`n$mock`naction="))
    }
    $requestId = [guid]::NewGuid().ToString('N')
    $installBody = [IO.File]::ReadAllText((Join-Path $temp 'install.sh'))
    Write-Simulation 'wire.sh' (New-CarplayWire $installBody $requestId)
    Write-Simulation 'expected' ("OK_$requestId`nEND_$requestId")
    Write-Simulation 'race.sh' ((Read-CarplayTemplate 'start-carplay.sh').Replace("`nguard`n",("`nguard`n" + 'echo 2345 > "$pidfile"' + "`n")))
    Write-Simulation 'run.sh' @'
#!/bin/sh
set -eu
umask 077
cd "$1"
export CARPLAY_BASE="$PWD/carplay" HELLOCAR_BASE="$PWD/hello" PROC_ROOT="$PWD/proc"
export SYSTEMCTL_BIN="$PWD/ctl" PROJ_LOCK="$PWD/projection"
d=$CARPLAY_BASE
s=$d/scripts
p=$s/carplay.pid
t=$s/start-carplay.sh
c=$s/check-mutex.sh
l=$d/sysroot/ld-linux-armhf.so.3
a=$d/er6-carplay-daemon
deny() {
    if "$@" >out 2>&1; then echo "unexpected success: $*" >&2; exit 1; fi
    grep -F "$expected" out >/dev/null || { cat out >&2; exit 1; }
}
for f in ../*.sh install.sh uninstall.sh; do sh -n "$f"; done
mkdir -p "$d/sysroot" "$d/logs" hello proc/2345
echo keep > "$d/logs/carplay.log"
printf '%s\n' '#!/bin/sh' 'test "$1 $2" = "is-active hellocar-daily.service" || exit 2' 'if [ -f late ] && [ -f "$CARPLAY_BASE/scripts/carplay.pid" ]; then echo active; else cat state; fi' > ctl
echo inactive > state
printf '%s\n' '#!/bin/sh' 'exit 0' > "$a"
printf '%s\n' '#!/bin/sh' 'printf "%s\n" "$@" > launched' > "$l"
chmod 755 ctl "$a" "$l"
: > proc/2345/cmdline
sh ../check-mutex.sh
for status in active activating; do
    echo "$status" > state
    expected="hellocar-daily $status" deny sh ../check-mutex.sh
    expected="hellocar-daily $status" deny sh install.sh
    test ! -e "$d/.ops-lock"
done
echo inactive > state
printf '%s\000' /x/loader /x/hellocar private-argument > proc/2345/cmdline
expected='hellocar process' deny sh ../check-mutex.sh
if grep private-argument out; then exit 1; fi
: > proc/2345/cmdline
mkdir hello/.ops-lock
expected='hellocar operations' deny sh ../check-mutex.sh
rmdir hello/.ops-lock
echo 2345 > projection
expected='projection lock' deny sh ../check-mutex.sh
rm projection
echo 'PASS mutex states, process, locks and empty case'
mkdir "$d/.ops-lock"
expected='operations lock' deny sh install.sh
rmdir "$d/.ops-lock"
mv "$a" saved
expected='missing executable' deny sh install.sh
mv saved "$a"
ln -s "$a" "$t"
test -L "$t"
expected='unsafe file' deny sh install.sh
rm "$t"
sh wire.sh > response
tail -n 2 response > markers
cmp expected markers
sh install.sh
cmp "$t" ../start-carplay.sh
cmp "$c" ../check-mutex.sh
echo changed >> "$t"
expected='SHA-256 mismatch' deny sh install.sh
expected='SHA-256 mismatch' deny sh uninstall.sh
rm "$t"
sh install.sh
echo 'PASS install, idempotence, symlink, prerequisites and SHA refusal'
mkdir "$d/.ops-lock"
expected='operations lock' deny sh "$t"
rmdir "$d/.ops-lock"
echo active > state
expected='hellocar-daily' deny sh "$t"
echo inactive > state
echo 2345 > "$p"
expected='carplay.pid conflict' deny sh "$t"
test ! -e launched
test "$(cat "$p")" = 2345
rm "$p"
chmod 755 race.sh
expected='PID occupied' deny sh ./race.sh
test "$(cat "$p")" = 2345
rm "$p"
touch late
expected='hellocar-daily active' deny sh "$t"
test ! -e "$p"
test ! -e launched
rm late
sh "$t"
printf '%s\n' --library-path "$d/sysroot" "$a" --dry-run > wanted
cmp wanted launched
test -s "$p"
echo 'PASS launcher refusals, PID creation and dry-run arguments'
printf '2345\nother\n' > "$p"
expected='invalid PID' deny sh uninstall.sh
test ! -e signal
echo 2345 > "$p"
printf '%s\000' "$l" --library-path "$d/sysroot" "$a" --dry-run extra > proc/2345/cmdline
expected='PID command mismatch' deny sh uninstall.sh
test ! -e signal && test -f "$t" && test -f "$p" || exit 1
printf '%s\000' "$l" --library-path "$d/sysroot" "$a" --dry-run > proc/2345/cmdline
touch hang
expected='exit timeout' deny sh uninstall.sh
test -f "$p"
test -f "$t"
rm hang signal
sh uninstall.sh
test "$(cat signal)" = 2345
test ! -e "$p"
test ! -e "$t"
test ! -e "$c"
sh install.sh
sh uninstall.sh
test ! -e "$t"
test ! -e "$d/.ops-lock"
test -f "$a"
test -f "$l"
test "$(cat "$d/logs/carplay.log")" = keep
echo 'PASS simulated TERM, mismatch, timeout, removal with and without PID, preservation'
'@
    & $sh "$leaf/run.sh" $leaf
    if ($LASTEXITCODE -ne 0) { throw "Shell simulation failed ($LASTEXITCODE)" }
} finally {
    $env:MSYS = $oldMsys
    $env:TMPDIR = $oldTmp
    Pop-Location
    if (Test-Path -LiteralPath $temp) {
        $resolved = (Resolve-Path -LiteralPath $temp).ProviderPath
        if ((Split-Path $resolved) -ne $PSScriptRoot -or (Split-Path $resolved -Leaf) -cne $leaf) { throw 'Invalid cleanup path' }
        Remove-Item -LiteralPath $resolved -Recurse -Force
    }
}
Write-Output 'PASS offline suite and cleanup'
