#Requires -Version 5.1
# SPDX-License-Identifier: MIT
[CmdletBinding()]
param(
    [ValidateSet('ForegroundWatch','Systemd')][string]$Mode='ForegroundWatch',
    [ipaddress]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445,
    [switch]$DryRun,
    [switch]$ConfirmApply
)
$ErrorActionPreference='Stop'
. "$PSScriptRoot\WiredService.Common.ps1"
Invoke-WiredServicePlan -Action uninstall -Mode $Mode -CarIp $CarIp -Port $Port -Preview:($DryRun -or !$ConfirmApply)
