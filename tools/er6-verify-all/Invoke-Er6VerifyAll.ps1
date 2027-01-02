# SPDX-License-Identifier: MIT
#requires -Version 5.1
param(
    [string]$Root = (Split-Path -Parent $PSScriptRoot),
    [string]$JsonOut,
    [string[]]$Only,
    [switch]$SkipWsl,
    [switch]$List
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function New-Suite($Name, $Kind, $Path) {
    [pscustomobject]@{ name = $Name; kind = $Kind; path = $Path }
}
$suites = @(
    New-Suite er6-ops ps1 'er6-ops\Test-Er6OpsOffline.ps1'
    New-Suite er6-wired-service ps1 'usb-wired-prep\er6-wired-service\Test-Er6WiredServiceOffline.ps1'
    New-Suite er6-diag-bundle ps1 'er6-diag-bundle\Test-Er6DiagOffline.ps1'
    New-Suite er6-release-kit ps1 'er6-release-kit\Test-Er6ReleaseKitOffline.ps1'
    New-Suite er6-docs-site ps1 'er6-docs-site\Test-Er6DocsOffline.ps1'
    New-Suite er6-carplay-service ps1 'carplay-livi-prep\er6-carplay-service\Test-Er6CarplayServiceOffline.ps1'
    New-Suite p2.8-e2e-suite wsl-py 'p2.8-e2e-suite\run_p28_e2e.py'
    New-Suite er6-wired-e2e wsl-ps1 'usb-wired-prep\er6-wired-e2e\Run-Er6WiredE2E.ps1'
    New-Suite er6-carplay-e2e wsl-ps1 'carplay-livi-prep\er6-carplay-e2e\Run-Er6CarplayE2E.ps1'
    New-Suite er6-h264-probe wsl-arm 'er6-h264-probe\build\er6-h264-probe'
    New-Suite er6-sw-keys wsl-arm 'er6-sw-keys\build\er6-sw-keys'
    New-Suite er6-preflight wsl-arm 'er6-preflight\build\er6-preflight'
)

function Get-SafeTail([string]$OutputText) {
    # Scrub complete lines before truncating. Drop the entire credential line,
    # including quoted values with spaces and any trailing diagnostics.
    $clean = $OutputText -replace '\x1b\[[0-9;]*m',''
    $clean = $clean -replace '(?im)^.*(?:serial|s/n|\bsn\b|psk|pre[ _-]?shared[ _-]?key|pass[ _-]?(?:word|phrase|wd)|\bpwd\b|(?:wi[ _-]?fi|wlan|wpa[23]?)[ _-]?key|key[ _-]?material|\bvin\b|\bmac\b).*$', '[REDACTED]'
    # A VIN can end in twelve hex digits. Match the full VIN first.
    $clean = $clean -replace '(?i)(?<![a-z0-9])[a-hj-npr-z0-9]{17}(?![a-z0-9])','[REDACTED]'
    $clean = $clean -replace '(?i)(?:[a-f0-9]{2}[:_-]){5}[a-f0-9]{2}|(?:[a-f0-9]{4}\.){2}[a-f0-9]{4}|(?<![a-f0-9])[a-f0-9]{12}(?![a-f0-9])','[REDACTED]'
    $lines = @($clean -split '[\r\n]+' | Where-Object { $_.Trim() } | Select-Object -Last 3)
    $tail = (($lines -join ' | ') -replace '\p{Cc}', ' ').Trim()
    return $tail.Substring([Math]::Max(0, $tail.Length - 320))
}

function Invoke-Suite($Suite, [string]$File) {
    $result = [pscustomobject][ordered]@{
        name = $Suite.name
        kind = $Suite.kind
        status = 'FAIL'
        duration_ms = 0
        exit_code = $null
        summary = ''
    }
    if ($SkipWsl -and $Suite.kind -ne 'ps1') {
        $result.status = 'SKIPPED'
        $result.summary = 'WSL disabled'
        return $result
    }
    if (![IO.File]::Exists($File)) {
        $result.status = 'MISSING'
        $result.summary = 'Suite script missing'
        return $result
    }

    $timer = [Diagnostics.Stopwatch]::StartNew()
    $process = [Diagnostics.Process]::new()
    try {
        $info = $process.StartInfo
        $info.UseShellExecute = $false
        $info.CreateNoWindow = $true
        $info.RedirectStandardOutput = $true
        $info.RedirectStandardError = $true
        $info.WorkingDirectory = Split-Path -Parent $File
        if ($Suite.kind -eq 'wsl-py' -or $Suite.kind -eq 'wsl-arm') {
            if ($File -notmatch '^([A-Za-z]):\\(.+)$') { throw 'Invalid drive' }
            $linux = '/mnt/' + $Matches[1].ToLowerInvariant() + '/' + $Matches[2].Replace('\','/')
            $info.FileName = "$env:SystemRoot\System32\wsl.exe"
            if ($Suite.kind -eq 'wsl-py') {
                $info.Arguments = '--exec python3 -B "' + $linux + '"'
            } else {
                $info.Arguments = '--exec qemu-arm-static -L /nonexistent /usr/arm-linux-gnueabihf/lib/ld-linux-armhf.so.3 --library-path /usr/arm-linux-gnueabihf/lib "' + $linux + '" --selftest'
            }
            $info.StandardOutputEncoding = [Text.Encoding]::UTF8
            $info.StandardErrorEncoding = [Text.Encoding]::UTF8
        } else {
            $info.FileName = "$env:SystemRoot\System32\WindowsPowerShell\v1.0\powershell.exe"
            $info.Arguments = '-NoProfile -NonInteractive -ExecutionPolicy Bypass -File "' + $File + '"'
        }
        [void]$process.Start()
        $stdout = $process.StandardOutput.ReadToEndAsync()
        $stderr = $process.StandardError.ReadToEndAsync()
        $process.WaitForExit()
        $result.exit_code = $process.ExitCode
        $result.summary = Get-SafeTail ($stdout.Result + [Environment]::NewLine + $stderr.Result)
        if ($result.exit_code -eq 0) { $result.status = 'PASS' }
    } catch {
        $result.summary = 'Could not run suite or collect output'
    } finally {
        $timer.Stop()
        $result.duration_ms = $timer.ElapsedMilliseconds
        $process.Dispose()
    }
    return $result
}

try {
    if ($args.Count -or [string]::IsNullOrWhiteSpace($Root)) { throw 'Invalid arguments' }
    if ($PSBoundParameters.ContainsKey('Only')) {
        # powershell.exe -File passes a comma-separated list as one argument.
        $names = @(($Only -join ',') -split ',' | ForEach-Object { $_.Trim() })
        foreach ($name in $names) {
            if ($name -notin $suites.name) { throw 'Unknown suite' }
        }
        $suites = @($suites | Where-Object { $_.name -in $names })
    }
    if ($Root -match '^[\\/]{2}') { throw 'Local paths only' }
    $Root = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Root)
    if ($Root -notmatch '^[a-z]:\\' -or ![IO.Directory]::Exists($Root)) { throw 'Invalid root' }
    if ($PSBoundParameters.ContainsKey('JsonOut')) {
        if ([string]::IsNullOrWhiteSpace($JsonOut) -or $JsonOut -match '^[\\/]{2}') { throw 'Invalid report' }
        $JsonOut = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($JsonOut)
        if ($JsonOut -notmatch '^[a-z]:\\' -or [IO.Directory]::Exists($JsonOut) -or
            ![IO.Directory]::Exists([IO.Path]::GetDirectoryName($JsonOut)) -or
            $JsonOut -match '\.(ps1|py)$') { throw 'Invalid report' }
    }
} catch {
    [Console]::Error.WriteLine('Invalid parameters, local path or unknown -Only suite. Use -List for names.')
    exit 2
}

if ($List) {
    foreach ($suite in $suites) { '{0,-22} {1,-9} {2}' -f $suite.name,$suite.kind,$suite.path }
    $report = [ordered]@{ suites = $suites }
    $code = 0
} else {
    $rows = @(foreach ($suite in $suites) {
        Invoke-Suite $suite ([IO.Path]::Combine($Root, $suite.path))
    })
    $passed = @($rows | Where-Object status -eq PASS).Count
    $skipped = @($rows | Where-Object status -eq SKIPPED).Count
    $failed = $rows.Count - $passed - $skipped
    $report = [ordered]@{
        passed = $passed
        failed = $failed
        skipped = $skipped
        total = $rows.Count
        suites = $rows
    }
    $format = '{0,-22} {1,-9} {2,-8} {3,10} {4,9}'
    $format -f 'Suite','Kind','Status','DurationMs','ExitCode'
    foreach ($row in $rows) {
        $format -f $row.name,$row.kind,$row.status,$row.duration_ms,$row.exit_code
    }
    "passed=$passed failed=$failed skipped=$skipped total=$($rows.Count)"
    $code = if ($failed -or !$passed) { 1 } else { 0 }
}
if ($JsonOut) {
    try {
        $json = ConvertTo-Json -InputObject $report -Depth 5
        [IO.File]::WriteAllText($JsonOut, $json, [Text.UTF8Encoding]::new($false))
    } catch {
        [Console]::Error.WriteLine('Cannot write -JsonOut.')
        exit 2
    }
}
exit $code
