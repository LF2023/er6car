[CmdletBinding()]
param(
    [switch]$DryRun,
    [switch]$ConfirmApply,
    [string]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'CarplayService.Common.ps1')
$previewOnly = $DryRun -or !$ConfirmApply
Invoke-CarplayService -Action 'uninstall' -CarIp $CarIp -Port $Port -Preview:$previewOnly
