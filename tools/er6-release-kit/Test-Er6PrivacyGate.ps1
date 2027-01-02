# SPDX-License-Identifier: MIT
[CmdletBinding()]
param(
    [string[]]$Paths,
    [switch]$AllowTestFixtures
)
$ErrorActionPreference = 'Stop'
if (!$PSBoundParameters.ContainsKey('Paths')) {
    $Paths = foreach ($dir in 'p2.8-candidate','p2.8-e2e-suite','usb-wired-prep',
        'carplay-livi-prep','er6-ops','er6-diag-bundle','er6-release-kit',
        'er6-docs-site','er6-hud-viewer','er6-log-analyzer','er6-sim-lab',
        'er6-audio-lab','er6-cockpit-hud','er6-log-timeline','er6-usb-bench',
        'er6-verify-all','er6-h264-probe','er6-sw-keys','er6-preflight','er6-field-kit') {
        Join-Path (Split-Path $PSScriptRoot -Parent) $dir
    }
}
$fixture = '02:00:00:' + '00:00:01'
$rules = [ordered]@{
    DeviceId = '(?i)(?<![a-z0-9])dev_(?:[a-f0-9]{2}_){5}[a-f0-9]{2}(?![a-f0-9])'
    MAC = '(?i)(?<![a-f0-9])(?<![a-f0-9]{2}[:-])(?:[a-f0-9]{2}[:-]){5}[a-f0-9]{2}(?![a-f0-9]|[:-][a-f0-9]{2})'
    VIN = '(?i)(?<![a-z0-9])(?=[a-z0-9]{0,16}[0-9])(?=[a-z0-9]{0,16}[a-z])[a-hj-npr-z0-9]{17}(?![a-z0-9])'
    SerialNumber =
        '(?i)\bserial[_ -]?number["'']?\s*[:=]\s*["'']?[^\s"'',;<>]+'
    PrivateKey = '-----BEGIN (?:[A-Z0-9-]+ )*PRIVATE KEY-----'
    WiFiKey =
        '(?i)(?<![a-z0-9])(?:(?:wi[-_ ]?fi|wlan|wpa[23]?|hotspot)[._ -]*)?(?:pass[_ -]?phrase|pass[_ -]?word|passwd|psk|pre[_ -]?shared[_ -]?key|key[_ -]?material|pwd|(?:wi[-_ ]?fi|wlan|wpa[23]?)[._ -]*key)["'']?\s*[:=]\s*(?:"[^"]+"|''[^'']+''|[^\s"'',;<>]+)'
}
$findings = New-Object System.Collections.ArrayList
$errors = New-Object System.Collections.ArrayList
$seen = @{}
$stats = @{ scanned = 0; skipped = 0 }

function Get-ReportPath([string]$path) {
    foreach ($pattern in $rules.Values) { $path = $path -replace $pattern,'[redacted]' }
    return $path
}

function Read-SourceFile([IO.FileInfo]$file) {
    if ($file.Name -match '\.(elf|png|jpe?g|gif|bmp|ico|webp|zip|gz|tar|7z|rar|pdf|exe|dll|pdb|obj|o|a|so|bin|class|jar|woff2?|ttf|mp[34]|wav|pyc)$') {
        $stats.skipped++; return
    }
    $bytes = [IO.File]::ReadAllBytes($file.FullName)
    $bom = [BitConverter]::ToString($bytes,0,[Math]::Min(4,$bytes.Length))
    if ($bom -eq '7F-45-4C-46') { $stats.skipped++; return }
    if ($bom -match '^(FF-FE|FE-FF|00-00-FE-FF|EF-BB-BF)') {
        $content = [IO.File]::ReadAllText($file.FullName)
    } else {
        if ([Array]::IndexOf($bytes,[byte]0) -ge 0) { $stats.skipped++; return }
        try { $content = [Text.UTF8Encoding]::new($false,$true).GetString($bytes) }
        catch [Text.DecoderFallbackException] { $content = [Text.Encoding]::GetEncoding(936).GetString($bytes) }
    }
    $stats.scanned++
    $number = 0
    $testScript = $AllowTestFixtures -and $file.Name -like 'Test-*.ps1'
    foreach ($line in ($content -split '\r\n?|\n')) {
        $number++
        foreach ($rule in $rules.Keys) {
            foreach ($hit in [regex]::Matches($line,$rules[$rule])) {
                # Only the documented, locally administered fixture and its device ID.
                if ($testScript -and $line -match '# er6-synthetic\s*$' -and
                    $hit.Value -in @($fixture,('dev_' + $fixture.Replace(':','_')))) { continue }
                [void]$findings.Add([ordered]@{file=Get-ReportPath $file.FullName; line=$number; rule=$rule})
                break
            }
        }
    }
}

function Visit-Source([string]$path) {
    try {
        $item = Get-Item -LiteralPath $path -Force
        if ($seen.ContainsKey($item.FullName)) { return }
        $seen[$item.FullName] = $true
        if ($item.FullName -match '[\\/](?:\.git|target)(?:[\\/]|$)') { return }
        if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Link' }
        if ($item.PSIsContainer) {
            foreach ($child in $item.GetFileSystemInfos()) { Visit-Source $child.FullName }
        } else { Read-SourceFile $item }
    } catch { [void]$errors.Add((Get-ReportPath $path)) }
}
foreach ($path in $Paths) { Visit-Source $path }
[ordered]@{
    filesScanned=$stats.scanned; filesSkipped=$stats.skipped
    findingsCount=$findings.Count; findings=$findings; scanErrors=$errors
} | ConvertTo-Json -Depth 5
if ($errors.Count -or !$stats.scanned) { exit 2 }
if ($findings.Count) { exit 1 }
exit 0
