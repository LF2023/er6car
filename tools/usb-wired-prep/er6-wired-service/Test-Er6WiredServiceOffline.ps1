#Requires -Version 5.1
# SPDX-License-Identifier: MIT
$ErrorActionPreference='Stop'
function Assert-WiredCheck($Pass,[string]$Label) {
    if (!$Pass) { throw "Failed: $Label" }
}
function Read-OfflineFile($Name) {
    [IO.File]::ReadAllText((Join-Path $PSScriptRoot $Name)).Replace("`r`n","`n").TrimEnd([char]10)
}
"PowerShell $($PSVersionTable.PSVersion)"
$source=''
foreach ($file in Get-ChildItem -LiteralPath $PSScriptRoot -Filter '*.ps1') {
    $errors=$null
    $tokens=$null
    [void][Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$tokens,[ref]$errors)
    Assert-WiredCheck (!$errors) "$file AST $errors"
    if ($file.FullName -ne $PSCommandPath) { $source+=Read-OfflineFile $file.Name }
}
'PASS PowerShell AST'
$plans=@{}
foreach ($action in 'Install','Uninstall') {
    $entry=Join-Path $PSScriptRoot "$action-Er6WiredService.ps1"
    $default=& $entry
    Assert-WiredCheck ($default.Count -eq 2 -and $default[0].StartsWith("DRY-RUN $($action.ToLowerInvariant()) ForegroundWatch -> /data/hellocar/scripts/start-wired-ctl.sh")) "$action default"
    foreach ($mode in 'ForegroundWatch','Systemd') {
        $a=& $entry -Mode $mode -DryRun
        $b=& $entry -Mode $mode -DryRun -ConfirmApply
        Assert-WiredCheck ($a[0] -like "DRY-RUN $action $mode *" -and ($a -join '') -ceq ($b -join '')) "$action $mode precedence"
        $target=if ($mode -eq 'Systemd') { '/etc/systemd/system/er6-wired-ctl.service' } else { '/data/hellocar/scripts/start-wired-ctl.sh' }
        Assert-WiredCheck ($a[1].Contains("target=$target`n") -and $a[1].Contains("action=$($action.ToLowerInvariant())`n")) "$action $mode plan"
        $plans["$action-$mode"]=$a[1]
        $source+=$a[1]
    }
}
'PASS offline previews, both modes, DryRun precedence'
$unit=Read-OfflineFile 'er6-wired-ctl.service'
$launcher=Read-OfflineFile 'start-wired-ctl.sh'
$cmd='/data/hellocar/sysroot/ld-linux-armhf.so.3 --library-path /data/hellocar/sysroot /data/hellocar/er6-usb-wired-ctl --watch --apply --interval-ms 1000 --ncm-wait-secs 15'
$log='append:/data/hellocar/logs/wired-ctl.log'
$expected=@('[Unit]','Description=ER6 Native USB Wired HiCar Hotplug Controller','After=hellocar-daily.service','Wants=hellocar-daily.service','','[Service]','Type=simple',"ExecStart=$cmd",'Restart=on-failure','RestartSec=5',"StandardOutput=$log","StandardError=$log")
Assert-WiredCheck ($unit -ceq ($expected -join "`n") -and $launcher.EndsWith("exec $cmd")) 'unit and launcher command'
$source+="`n$unit`n$launcher`n"
Assert-WiredCheck ($source -notmatch '(?i)remount|v26-before-p1|auto-ota') 'protected paths and mounts'
foreach ($line in $source.Split([char]10)) {
    if ($line -match 'hellocar-daily') {
        Assert-WiredCheck ($line -cmatch '^(After|Wants)=hellocar-daily\.service$') 'daily dependency only'
    }
}
'PASS unit, launcher, protected paths and no remount'
$sh=Join-Path $env:ProgramFiles 'Git\bin\sh.exe'
if (!(Test-Path -LiteralPath $sh)) { 'SKIP optional shell simulation (Git sh unavailable)'; return }
$work=Join-Path $PSScriptRoot ('.offline-'+[guid]::NewGuid().ToString('N'))
$oldTmp=$env:TMPDIR
[void](New-Item -ItemType Directory -Path $work)
Push-Location -LiteralPath $work
try {
    $env:TMPDIR=$work.Replace('\','/')
    function Invoke-Simulation($Key,[bool]$Success) {
        # Redirect only the template header, preserving embedded file bytes.
        $parts=$plans[$Key] -split 'cd "\$base"',2
        Assert-WiredCheck ($parts.Count -eq 2) 'simulation boundary'
        $header=$parts[0].Replace('/data/hellocar','$PWD/car').Replace('/etc/systemd/system','$PWD/etc')
        $mock=@'
systemctl() {
    case "$*" in
        daemon-reload|"stop er6-wired-ctl.service") return 0 ;;
        "show -p FragmentPath --value er6-wired-ctl.service") echo "$service" ;;
        "show -p DropInPaths --value er6-wired-ctl.service") return 0 ;;
        "show -p ActiveState --value er6-wired-ctl.service") echo inactive ;;
        *) exit 2 ;;
    esac
}
kill() {
    test "$*" = "-TERM 12345" || exit 2
    echo "$*" > signal
    mv proc/12345 proc/exited
}
'@
        $script=$header+$mock.Replace("`r",'')+"`n"+'cd "$base"'+$parts[1].Replace('/proc/','proc/')
        [IO.File]::WriteAllText("$work\plan.sh",$script+"`n",[Text.Encoding]::ASCII)
        & $sh -n plan.sh
        Assert-WiredCheck ($LASTEXITCODE -eq 0) "$Key sh syntax"
        & $sh plan.sh
        Assert-WiredCheck (($LASTEXITCODE -eq 0) -eq $Success) "$Key expected success=$Success"
        Assert-WiredCheck (!(Test-Path car\.ops-lock) -and !(Get-ChildItem car -Filter '*.tmp.*' -Recurse)) 'remote cleanup'
    }
    & $sh -c 'mkdir -p car/sysroot etc car/proc/self car/proc/12345 && echo dev / ext4 ro 0 0 > car/proc/mounts && touch car/sysroot/ld-linux-armhf.so.3 car/proc/self/cmdline'
    Assert-WiredCheck ($LASTEXITCODE -eq 0) 'prepare simulation'
    Invoke-Simulation Install-ForegroundWatch $false
    foreach ($stub in 'er6-usb-wired-ctl','sysroot\ld-linux-armhf.so.3') {
        [IO.File]::WriteAllText("$work\car\$stub","#!/bin/sh`nexit 2`n")
    }
    & $sh -c 'chmod +x car/er6-usb-wired-ctl car/sysroot/ld-linux-armhf.so.3'
    Invoke-Simulation Install-Systemd $false
    Invoke-Simulation Uninstall-Systemd $false
    Invoke-Simulation Install-ForegroundWatch $true
    Invoke-Simulation Install-ForegroundWatch $true
    $path="$work\car\scripts\start-wired-ctl.sh"
    Assert-WiredCheck ([IO.File]::ReadAllText($path) -ceq "$launcher`n") 'installed launcher'
    & $sh -n car/scripts/start-wired-ctl.sh
    Assert-WiredCheck ($LASTEXITCODE -eq 0) 'launcher sh syntax'
    [IO.File]::AppendAllText($path,'foreign')
    Invoke-Simulation Install-ForegroundWatch $false
    Invoke-Simulation Uninstall-ForegroundWatch $false
    Assert-WiredCheck ([IO.File]::ReadAllText($path).EndsWith('foreign')) 'foreign file preserved'
    [IO.File]::WriteAllText($path,"$launcher`n")
    [IO.File]::WriteAllText("$work\car\scripts\wired-ctl.pid",'1')
    Invoke-Simulation Uninstall-ForegroundWatch $false
    [IO.File]::WriteAllText("$work\car\scripts\wired-ctl.pid",'12345')
    $argsFile="$work\car\proc\12345\cmdline"
    [IO.File]::WriteAllText($argsFile,'different process')
    Invoke-Simulation Uninstall-ForegroundWatch $false
    Assert-WiredCheck (!(Test-Path car\signal) -and (Test-Path $path)) 'PID reuse refused'
    $base=& $sh -c 'cd car && pwd -P'
    $argv=($cmd.Split(' ') -join [char]0).Replace('/data/hellocar',$base)+[char]0
    [IO.File]::WriteAllText($argsFile,$argv)
    Invoke-Simulation Uninstall-ForegroundWatch $true
    Assert-WiredCheck ((Get-Content car\signal) -eq '-TERM 12345' -and !(Test-Path car\scripts\wired-ctl.pid)) 'mock TERM and PID cleanup'
    Invoke-Simulation Uninstall-ForegroundWatch $true
    Assert-WiredCheck (!(Test-Path $path)) 'launcher removed'
    [IO.File]::WriteAllText("$work\car\proc\mounts","dev / ext4 rw 0 0`n")
    Invoke-Simulation Install-Systemd $true
    Assert-WiredCheck ([IO.File]::ReadAllText("$work\etc\er6-wired-ctl.service") -ceq "$unit`n") 'unit installed'
    Invoke-Simulation Uninstall-Systemd $true
    Assert-WiredCheck (!(Test-Path etc\er6-wired-ctl.service)) 'unit removed'
    'PASS sh syntax and isolated simulation (missing binary, ro/rw, idempotence, conflict, invalid/reused PID, mock TERM, removal)'
} finally {
    Pop-Location
    $env:TMPDIR=$oldTmp
    if ((Split-Path $work -Parent) -eq $PSScriptRoot -and (Split-Path $work -Leaf) -match '^\.offline-[a-f0-9]{32}$') {
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
