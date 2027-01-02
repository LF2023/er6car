$ErrorActionPreference = 'Stop'
if ($PSVersionTable.PSVersion.Major -ne 5 -or $PSVersionTable.PSVersion.Minor -ne 1) { throw 'Run with Windows PowerShell 5.1.' }
$kit = $PSScriptRoot
$entry = Join-Path $kit 'Invoke-Er6FieldSession.ps1'
$collector = Join-Path $kit 'field-collect.sh'
$work = Join-Path $kit ('offline-' + [guid]::NewGuid().ToString('N'))
$utf = [Text.UTF8Encoding]::new($false,$true)
$checks = 0
function Assert-Kit($Value,$Label) {
    if (!$Value) { throw "FAIL $Label" }
    $script:checks++
}
function Write-Fixture($Name,$Content) {
    [IO.File]::WriteAllText((Join-Path $work $Name),$Content,$utf)
}
function Get-FixtureState {
    (Get-ChildItem -LiteralPath $work -File -Recurse | Sort-Object FullName | ForEach-Object {
        $_.FullName + $_.LastWriteTimeUtc.Ticks + (Get-FileHash -LiteralPath $_.FullName).Hash
    }) -join '|'
}
$git = (Get-Command git.exe -CommandType Application | Select-Object -First 1).Source
$base = Split-Path (Split-Path $git -Parent) -Parent
$sh = @("$base\bin\sh.exe","$base\usr\bin\sh.exe","$env:ProgramFiles\Git\bin\sh.exe","$env:LOCALAPPDATA\Programs\Git\bin\sh.exe") |
    Where-Object { [IO.File]::Exists($_) } | Select-Object -First 1
Assert-Kit $sh 'Git sh'
[void][IO.Directory]::CreateDirectory($work)
Push-Location -LiteralPath $work
try {
    foreach ($file in Get-ChildItem -LiteralPath $kit -Filter '*.ps1' -File) {
        $tokens = $null
        $errors = $null
        [void][Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$tokens,[ref]$errors)
        Assert-Kit ($errors.Count -eq 0) $file.Name
    }
    . (Join-Path $kit 'FieldKit.Common.ps1')
    $payload = Get-Er6Payload $collector
    Assert-Kit ($payload.SHA256 -eq (Get-FileHash $collector -Algorithm SHA256).Hash) 'SHA256'
    foreach ($invalid in @("`r`n",[char]233)) {
        Write-Fixture 'invalid' ($payload.Text + $invalid + "`n")
        $failed = $false
        try { Get-Er6Payload "$work\invalid" | Out-Null } catch { $failed = $true }
        Assert-Kit $failed 'reject invalid bytes'
    }
    foreach ($ip in '192.168.3.50','0.0.0.0','255.255.255.255') { Assert-Kit (Test-Er6IPv4 $ip) 'valid IP' }
    foreach ($ip in '256.1.2.3','01.2.3.4','1.2.3','1.2.3.4;','::1','host','') { Assert-Kit (!(Test-Er6IPv4 $ip)) 'bad IP' }

    $pairs = @('ab','02','cd','04','ef','06')
    $cases = @(($pairs -join ':'),($pairs -join '-'),('dev_' + ($pairs -join '_')),('LHG' + ('A' * 8) + ('7' * 6)))
    foreach ($key in 'serial_number','password','psk','passwd','pwd','pin') {
        $cases += ($key + '=' + ('ab' + 'cd') + ('7' * 3))
    }
    $cases += (('-----' + 'BEGIN ' + 'PRIVATE ' + 'KEY' + '-----') + "`n" + ('body' + 'part'))
    foreach ($case in $cases) { Assert-Kit ((Protect-Er6Text $case) -ceq '[REDACTED]') 'redaction' }
    Assert-Kit ((Protect-Er6Text 'mtu=1500') -ceq 'mtu=1500') 'preserve diagnostics'

    $src = $payload.Text + [IO.File]::ReadAllText($entry) + [IO.File]::ReadAllText("$kit\FieldKit.Common.ps1")
    foreach ($rule in '\bremount\b','systemctl|hellocar-daily\.service','v26-before-p1','usb_modeswitch|modprobe|/sys/.+/authorized','\b(ip|ifconfig|mount|reboot|shutdown|service)\s+','/address\b') {
        Assert-Kit ($src -notmatch $rule) "safety $rule"
    }
    Assert-Kit (($src -split "`n" | Where-Object { $_ -match 'usb0|05c6:902d' -and $_ -notmatch '^\s*if \(suspect \|\| l ~ /[^/]+/ \|\|$' } | Measure-Object).Count -eq 0) 'excluded devices'
    Assert-Kit ($payload.Text -notmatch '(?m)>(?!/dev/null)\s*["'']?/|\b(rm|mv|cp|tee|chmod|chown|touch)\b') 'writes'
    & $sh -n $collector
    Assert-Kit ($LASTEXITCODE -eq 0) 'sh syntax'
    $header = "#!/bin/sh`nset -eu`numask 077`n"
    Write-Fixture 'probe.sh' ($header + "echo 'probe-ok'`n")
    $id = [guid]::NewGuid().ToString('N')
    $wire = New-Er6Wire (Get-Er6Payload "$work\probe.sh") $id
    Write-Fixture 'wire.sh' ($header + $wire)
    $ok = & $sh ./wire.sh
    Assert-Kit (($ok -join ',') -ceq "probe-ok,OK_$id,END_$id") 'verified wire'
    Write-Fixture 'wire.sh' ($header + $wire.Replace('probe-ok','altered'))
    $bad = & $sh ./wire.sh
    Assert-Kit (($bad -join ',') -ceq "FAIL_$id,END_$id") 'corrupt wire'

    [void][IO.Directory]::CreateDirectory("$work\sys\class\net\wwan0")
    foreach ($pair in @{operstate='up';carrier='1';mtu='1500';address='forbidden'}.GetEnumerator()) {
        Write-Fixture ('sys\class\net\wwan0\' + $pair.Key) ($pair.Value + "`n")
    }
    Write-Fixture 'route' "Iface Destination`nwwan0 00000000`nother forbidden`n"
    Write-Fixture 'log' ("oldrow`n" + ("event`n" * 59) + "lastrow`n")
    Write-Fixture 'dm.sh' ($header + "echo kernel-ok`n")
    Write-Fixture 'run.sh' ($header + @'
export PREFLIGHT_BIN=./probe.sh SYS_ROOT=./sys ROUTE_FILE=./route HELLOCAR_LOG=./log DMESG_BIN=./dm.sh
export OUT_DIR=${1:-}
exec sh ../field-collect.sh
'@ + "`n")
    $before = Get-FixtureState
    $rows = & $sh ./run.sh ''
    Assert-Kit ($LASTEXITCODE -eq 0) 'mock shell'
    Assert-Kit ($before -ceq (Get-FixtureState)) 'unchanged inputs'
    $marks = foreach ($part in 'preflight','wwan0','route','hellocar','dmesg') { "BEGIN $part"; "END $part" }
    Assert-Kit ((($rows -match '^(BEGIN|END) ') -join ',') -ceq ($marks -join ',')) 'sections'
    Assert-Kit (!(($rows -join ',') -match 'forbidden|address|oldrow')) 'excluded fields'
    foreach ($line in 'probe-ok','present=yes','operstate=up','carrier=1','mtu=1500','wwan0 00000000','lastrow','kernel-ok') {
        Assert-Kit ($rows -ccontains "| $line") "snapshot $line"
    }
    $body = $rows -join "`n"
    $reply = "$body`nOK_$id`nEND_$id`n"
    Assert-Kit ((ConvertFrom-Er6Response $reply $id) -ceq $body) 'response'
    foreach ($broken in @($reply.Replace('OK_', 'FAIL_'),$reply.Replace('END route',''),$reply.Replace('END_', 'UNKNOWN_'))) {
        $rejected = $false
        try { ConvertFrom-Er6Response $broken $id | Out-Null } catch { $rejected = $true }
        Assert-Kit $rejected 'reject bad response'
    }
    $sensitive = $reply.Replace('kernel-ok',$cases[0])
    Assert-Kit ((ConvertFrom-Er6Response $sensitive $id) -ceq $body.Replace('kernel-ok','[REDACTED]')) 'response privacy'
    $quiet = & $sh ./run.sh er6-field-test
    Assert-Kit (!$quiet -and $LASTEXITCODE -eq 0) 'OUT_DIR'
    Assert-Kit (((Get-Content .\er6-field-test\field-collect.txt) -join ',') -ceq ($rows -join ',')) 'file snapshot'

    Assert-Kit ((Invoke-Er6Collector).status -eq 'PREVIEW') 'helper default'
    $default = & $entry -OutDir $work
    Assert-Kit ($default.dry_run -and $default.steps[0].status -eq 'PREVIEW' -and $default.steps.Count -eq 5) 'default'
    Assert-Kit ($default.steps[0].sha256 -eq $payload.SHA256 -and $default.steps[1].phase -eq 'p2.8') 'plan'
    $both = & $entry -DryRun -ConfirmApply -OutDir $work
    Assert-Kit ($both.dry_run -and $both.steps[0].status -eq 'PREVIEW') 'DryRun precedence'
    $missing = & $entry -Stage Analyze -ConfirmApply -Root $work -OutDir $work -LogFile "$work\log"
    Assert-Kit (!$missing.dry_run -and $missing.steps[0].reason -eq 'missing tool' -and $missing.steps[1].reason -eq 'missing sample') 'missing inputs'
    $null = & $entry -Stage Analyze -SkipWsl -Root $work -OutDir $work -LogFile "$work\log"
    $bytes = [IO.File]::ReadAllBytes("$work\field-summary.json")
    $json = $utf.GetString($bytes)
    $report = $json | ConvertFrom-Json
    Assert-Kit ($bytes[0] -eq 123 -and $report.stage -eq 'Analyze' -and $report.privacy_redacted -and $report.dry_run) 'UTF8 no BOM'
    Assert-Kit ($report.steps.Count -eq 3 -and !($report.steps.status -ne 'SKIPPED') -and $report.steps[0].reason -eq 'SkipWsl') 'skip'
    Assert-Kit (!$json.Contains('offline-') -and $json -ceq (Protect-Er6Text $json)) 'clean report'
} finally {
    Pop-Location
    if ((Split-Path $work -Parent) -eq $kit -and (Split-Path $work -Leaf) -match '^offline-[a-f0-9]{32}$') {
        Remove-Item -LiteralPath $work -Force -Recurse
    }
}
Assert-Kit (!(Test-Path -LiteralPath $work)) 'cleanup'
"PASS $checks checks (Windows PowerShell 5.1, Git sh)"
