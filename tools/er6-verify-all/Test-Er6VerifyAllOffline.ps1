# SPDX-License-Identifier: MIT
#requires -Version 5.1
[CmdletBinding()]
param()
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Assert-Check($Condition, [string]$Label) {
    if (!$Condition) { throw "Failed: $Label" }
}
Assert-Check ($PSVersionTable.PSVersion.ToString() -like '5.1.*') 'Run with Windows PowerShell 5.1'
foreach ($file in Get-ChildItem -LiteralPath $PSScriptRoot -Filter *.ps1 -File -Recurse) {
    $tokens = $null
    $issues = $null
    $null = [Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$tokens,[ref]$issues)
    Assert-Check (!$issues.Count) "AST $($file.Name) $issues"
}
'PASS Windows PowerShell 5.1 AST'

$runner = Join-Path $PSScriptRoot 'Invoke-Er6VerifyAll.ps1'
$paths = [ordered]@{
    'er6-ops' = 'er6-ops\Test-Er6OpsOffline.ps1'
    'er6-wired-service' = 'usb-wired-prep\er6-wired-service\Test-Er6WiredServiceOffline.ps1'
    'er6-diag-bundle' = 'er6-diag-bundle\Test-Er6DiagOffline.ps1'
    'er6-release-kit' = 'er6-release-kit\Test-Er6ReleaseKitOffline.ps1'
    'er6-docs-site' = 'er6-docs-site\Test-Er6DocsOffline.ps1'
    'er6-carplay-service' = 'carplay-livi-prep\er6-carplay-service\Test-Er6CarplayServiceOffline.ps1'
    'p2.8-e2e-suite' = 'p2.8-e2e-suite\run_p28_e2e.py'
    'er6-wired-e2e' = 'usb-wired-prep\er6-wired-e2e\Run-Er6WiredE2E.ps1'
    'er6-carplay-e2e' = 'carplay-livi-prep\er6-carplay-e2e\Run-Er6CarplayE2E.ps1'
    'er6-h264-probe' = 'er6-h264-probe\build\er6-h264-probe'
    'er6-sw-keys' = 'er6-sw-keys\build\er6-sw-keys'
    'er6-preflight' = 'er6-preflight\build\er6-preflight'
}
$temp = Join-Path ([IO.Path]::GetTempPath()) ('er6 mock ' + [guid]::NewGuid().ToString('N'))
$json = Join-Path $temp 'results file.json'
function Invoke-Check([int]$Expected, [string[]]$Options) {
    if ([IO.File]::Exists($json)) { [IO.File]::Delete($json) }
    # PS 5.1 promotes redirected native stderr to NativeCommandError.
    try {
        if ($Expected -eq 2) { $ErrorActionPreference = 'Continue' }
        $output = & "$PSHOME\powershell.exe" -NoProfile -NonInteractive -ExecutionPolicy Bypass -File $runner -Root $temp -JsonOut $json @Options 2>$null
    } finally {
        $ErrorActionPreference = 'Stop'
    }
    Assert-Check ($LASTEXITCODE -eq $Expected) "exit $Expected (got $LASTEXITCODE) $Options"
    if ($Expected -eq 2) {
        Assert-Check (![IO.File]::Exists($json)) 'rejected before report'
        return
    }
    $bytes = [IO.File]::ReadAllBytes($json)
    Assert-Check ($bytes[0] -eq 123) 'JSON object without BOM'
    $raw = [Text.UTF8Encoding]::new($false,$true).GetString($bytes)
    foreach ($secret in $secrets) {
        Assert-Check (!(($raw + ($output -join ' ')).Contains($secret))) 'private value in output'
    }
    $data = ConvertFrom-Json -InputObject $raw
    if ($Options -contains '-List') {
        Assert-Check (($output.Count -eq 12) -and (($output -replace '\s+.*$','') -join ',') -eq ($paths.Keys -join ',')) 'list stdout'
    } else {
        Assert-Check ($output[0] -match '^Suite\s+Kind\s+Status\s+DurationMs\s+ExitCode$') 'table'
        Assert-Check ($output[-1] -eq "passed=$($data.passed) failed=$($data.failed) skipped=$($data.skipped) total=$($data.total)") 'totals'
    }
    return $data
}
$secrets = @(('A4:B5:C6:' + 'D7:E8:F9'), ('1HGCM8263' + '3A004352'), 'MockUnit9988', 'Mock Key 716')
try {
    [void][IO.Directory]::CreateDirectory($temp)
    $list = Invoke-Check 0 @('-List')
    Assert-Check (($list.suites.path -join ',') -eq ($paths.Values -join ',')) 'configured paths'
    'PASS list without installed suites'
    foreach ($name in $paths.Keys) {
        $path = Join-Path $temp $paths[$name]
        [void][IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($path))
        $body = "'ran $name'; exit 0"
        if ($name -like '*e2e*') { $body = 'exit 91' }
        [IO.File]::WriteAllText($path,$body)
    }
    $first = Join-Path $temp $paths['er6-ops']
    [IO.File]::WriteAllLines($first, [string[]]@(
        "'discard me'"
        "'$($secrets[0]) $($secrets[1])'"
        "'Serial' + 'Number=$($secrets[2])'"
        "[Console]::Error.WriteLine('wpa_psk=""$($secrets[3])""')"
    ))
    $ok = Invoke-Check 0 @('-SkipWsl')
    Assert-Check ("$($ok.passed),$($ok.failed),$($ok.skipped),$($ok.total)" -eq '6,0,6,12') 'counts'
    Assert-Check (($ok.suites.name -join ',') -eq ($paths.Keys -join ',')) 'order'
    Assert-Check (($ok.suites.kind -join ',') -eq 'ps1,ps1,ps1,ps1,ps1,ps1,wsl-py,wsl-ps1,wsl-ps1,wsl-arm,wsl-arm,wsl-arm') 'kinds'
    Assert-Check (($ok.suites.status -join ',') -eq 'PASS,PASS,PASS,PASS,PASS,PASS,SKIPPED,SKIPPED,SKIPPED,SKIPPED,SKIPPED,SKIPPED') 'statuses'
    Assert-Check ($ok.suites[0].summary -eq '[REDACTED] [REDACTED] | [REDACTED] | [REDACTED]') "tail and redaction: $($ok.suites[0].summary)"
    foreach ($row in $ok.suites) {
        if ($row.status -eq 'PASS') {
            Assert-Check ($row.exit_code -eq 0 -and $row.duration_ms -ge 0) 'process fields'
        } else {
            Assert-Check ($null -eq $row.exit_code -and $row.duration_ms -eq 0) 'skip fields'
        }
    }
    'PASS counts, UTF-8, privacy, WSL skips'
    [IO.File]::WriteAllText($first,"'synthetic failure'; exit 17")
    $bad = Invoke-Check 1 @('-SkipWsl')
    Assert-Check ($bad.failed -eq 1 -and $bad.passed -eq 5 -and $bad.suites[0].status -eq 'FAIL' -and $bad.suites[0].exit_code -eq 17) 'failure'
    Assert-Check ($bad.suites[5].summary -eq 'ran er6-carplay-service') 'continued after failure'
    $one = Invoke-Check 0 @('-Only','er6-docs-site')
    Assert-Check ($one.total -eq 1 -and $one.suites[0].name -eq 'er6-docs-site') 'single filter'
    $none = Invoke-Check 1 @('-Only','er6-wired-e2e,p2.8-e2e-suite,er6-preflight','-SkipWsl')
    Assert-Check ($none.skipped -eq 3 -and $none.failed -eq 0 -and $none.total -eq 3) 'all skipped'
    Invoke-Check 2 @('-Only','er6-ops,unknown')
    [IO.File]::Delete($first)
    $missing = Invoke-Check 1 @('-Only','er6-ops')
    Assert-Check ($missing.failed -eq 1 -and $missing.suites[0].status -eq 'MISSING' -and $null -eq $missing.suites[0].exit_code) 'missing'
    $armBin = Join-Path $temp $paths['er6-h264-probe']
    [IO.File]::Delete($armBin)
    $missingArm = Invoke-Check 1 @('-Only','er6-h264-probe')
    Assert-Check ($missingArm.failed -eq 1 -and $missingArm.suites[0].status -eq 'MISSING' -and $null -eq $missingArm.suites[0].exit_code) 'missing wsl-arm'
    'PASS failure isolation, filters, invalid selection, missing script'
} finally {
    if ([IO.Directory]::Exists($temp)) { Remove-Item -LiteralPath $temp -Recurse -Force }
}
