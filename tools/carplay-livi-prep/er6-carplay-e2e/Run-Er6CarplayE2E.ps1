# SPDX-License-Identifier: MIT
#requires -Version 5.1
$ErrorActionPreference = 'Stop'
$scriptPath = Join-Path $PSScriptRoot 'run_carplay_e2e.py'
if ($scriptPath -notmatch '^([A-Za-z]):\\(.+)$') {
    throw 'Expected a local drive path mounted under /mnt in WSL.'
}
$linuxPath = '/mnt/' + $Matches[1].ToLowerInvariant() + '/' + $Matches[2].Replace('\', '/')
& wsl.exe --exec python3 -B $linuxPath @args
exit $LASTEXITCODE
