[CmdletBinding()]
param(
    [ValidateSet('All','Preflight','Capture','Analyze')][string]$Stage='All',
    [switch]$DryRun, [switch]$ConfirmApply,
    [string]$CarIp='192.168.3.50', [ValidateRange(1,65535)][int]$Port=4445,
    [string]$Root=(Split-Path -Parent $PSScriptRoot),
    [string]$OutDir, [string]$LogFile, [string]$H264File, [string]$AudioFile,
    [switch]$SkipWsl
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'FieldKit.Common.ps1')
if (!(Test-Er6IPv4 $CarIp)) { throw 'Invalid IPv4 address.' }
$preview = !$ConfirmApply -or $DryRun
if (!$OutDir) { $OutDir = Join-Path $PSScriptRoot 'reports' }

function Get-LocalPath([string]$Path) {
    $full = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
    if ($full -notmatch '^[A-Za-z]:\\') { throw 'Expected a local drive path.' }
    return $full
}
function ConvertTo-LinuxPath([string]$Path) {
    '/mnt/' + $Path.Substring(0,1).ToLowerInvariant() + $Path.Substring(2).Replace('\','/')
}
function Invoke-Analysis([string]$Name,[string]$Sample) {
    $item = [ordered]@{ name=$Name; status='SKIPPED'; reason='missing sample' }
    try {
        if (!$Sample) { return $item }
        $file = Get-LocalPath $Sample
        if (![IO.File]::Exists($file)) { return $item }
        if ($SkipWsl) { $item.reason='SkipWsl'; return $item }
        $item.reason='missing tool'
        $tool = Join-Path (Get-LocalPath $Root) "$Name\build\$Name"
        if (![IO.File]::Exists($tool)) { return $item }
        $item.reason='WSL unavailable'
        $wsl = Get-Command wsl.exe -CommandType Application -ErrorAction SilentlyContinue | Select-Object -First 1
        if (!$wsl) { return $item }
        if ($preview) { $item.status='PREVIEW'; $item.reason='DryRun'; return $item }
        $exe = ConvertTo-LinuxPath $tool
        $inputPath = ConvertTo-LinuxPath $file
        $item.reason='runtime or tool unavailable'
        & $wsl.Source --exec qemu-arm-static --version 2>$null | Out-Null
        if ($LASTEXITCODE -ne 0) { return $item }
        $item.status='FAILED'
        $item.reason='analysis failed'
        $output = & $wsl.Source --exec qemu-arm-static $exe $inputPath 2>$null
        $item.exit_code = $LASTEXITCODE
        if ($LASTEXITCODE -eq 0) {
            $item.summary = Protect-Er6Text (($output | Select-Object -First 80) -join "`n")
            $item.status='OK'
            $item.Remove('reason')
        }
    } catch { }
    return $item
}

$dest = Get-LocalPath $OutDir
$steps = @()
if ($Stage -in 'All','Preflight') {
    $plan = Invoke-Er6Collector -CarIp $CarIp -Port $Port
    if (!$preview) {
        try { $plan = Invoke-Er6Collector -CarIp $CarIp -Port $Port -Preview:$false }
        catch { $plan.status='FAILED' }
    }
    $steps += $plan
}
if ($Stage -in 'All','Capture') {
    $steps += [ordered]@{ name='Capture'; status='PLANNED'; phase='p2.8'; mode='wired read-only'
        sources=@('hellocar tail 60','wwan0 state, carrier, MTU and routes','dmesg tail 60')
        action='Use Preflight snapshot. Filter on device and redact before saving. No raw logs.' }
}
if ($Stage -in 'All','Analyze') {
    $steps += Invoke-Analysis 'er6-log-timeline' $LogFile
    $steps += Invoke-Analysis 'er6-h264-probe' $H264File
    $steps += Invoke-Analysis 'er6-audio-lab' $AudioFile
}
$report = [ordered]@{ stage=$Stage; dry_run=$preview; steps=$steps; privacy_redacted=$true }
$json = ConvertTo-Json -InputObject $report -Depth 8
[void][IO.Directory]::CreateDirectory($dest)
[IO.File]::WriteAllText((Join-Path $dest 'field-summary.json'),$json,[Text.UTF8Encoding]::new($false))
[pscustomobject]$report
