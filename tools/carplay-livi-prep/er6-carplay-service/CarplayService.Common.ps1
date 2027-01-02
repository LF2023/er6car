Set-StrictMode -Version 2.0

function Read-CarplayTemplate([string]$Name) {
    $bytes = [IO.File]::ReadAllBytes((Join-Path $PSScriptRoot $Name))
    foreach ($b in $bytes) {
        if (($b -ne 10 -and $b -lt 32) -or $b -gt 126) { throw "Invalid ASCII/LF template: $Name" }
    }
    $s = [Text.Encoding]::ASCII.GetString($bytes)
    if (!$s.StartsWith("#!/bin/sh`nset -eu`numask 077`n") -or !$s.EndsWith("`n")) {
        throw "Invalid shell header or missing final LF: $Name"
    }
    return $s
}

function Get-CarplaySha256([string]$Payload) {
    $hash = [Security.Cryptography.SHA256]::Create()
    try {
        $bytes = $hash.ComputeHash([Text.Encoding]::ASCII.GetBytes($Payload))
        return [BitConverter]::ToString($bytes).Replace('-','').ToLowerInvariant()
    } finally { $hash.Dispose() }
}

function ConvertTo-CarplayLiteral([string]$Value) {
    return "'" + $Value.Replace("'", "'\''") + "'"
}

function New-CarplayPlan {
    param([Parameter(Mandatory)][ValidateSet('install','uninstall','check-mutex')][string]$Action)
    $Action = $Action.ToLowerInvariant()
    $target = '/data/carplay/scripts/start-carplay.sh'
    $check = Read-CarplayTemplate 'check-mutex.sh'
    $checkSha = Get-CarplaySha256 $check
    if ($Action -eq 'check-mutex') {
        $scriptText = $check
        $sha = $checkSha
        $target = '/data/carplay/scripts/check-mutex.sh'
    } else {
        $payload = Read-CarplayTemplate 'start-carplay.sh'
        $sha = Get-CarplaySha256 $payload
        $scriptText = Read-CarplayTemplate 'manage.sh'
        $scriptText = $scriptText.Replace('@ACTION@',$Action).Replace('@TARGET@',$target).Replace('@SHA@',$sha)
        $scriptText = $scriptText.Replace('@CHECK_SHA@',$checkSha).Replace('@CHECK_PAYLOAD@',(ConvertTo-CarplayLiteral $check))
        $scriptText = $scriptText.Replace('@PAYLOAD@',(ConvertTo-CarplayLiteral $payload))
        if ($scriptText -cmatch '@[A-Z_]+@') { throw 'Unexpanded template' }
    }
    [pscustomobject]@{Action=$Action; Target=$target; Sha256=$sha; MutexSha256=$checkSha; Script=$scriptText}
}

function Assert-CarplayIPv4([string]$CarIp) {
    if ($CarIp -cnotmatch '\A(?:[0-9]{1,3}\.){3}[0-9]{1,3}\z' -or
        ([ipaddress]$CarIp).ToString() -cne $CarIp) { throw 'Expected canonical IPv4 address' }
}

function Receive-CarplayReply($Stream,[string]$Id,$Clock,[int]$TimeoutMs) {
    $line = ''
    $result = ''
    $reason = ''
    for ($i=0; $i -lt 65536; $i++) {
        $left = $TimeoutMs - $Clock.ElapsedMilliseconds
        if ($left -le 0) { throw 'Reply timeout' }
        if ($Stream.CanTimeout) { $Stream.ReadTimeout = [int]$left }
        $byte = $Stream.ReadByte()
        if ($byte -lt 0) { throw 'Missing END marker' }
        if ($byte -ne 10) { $line += [char]$byte; continue }
        $line = $line.TrimEnd([char]13)
        if ($line -ceq "END_$Id") {
            if ($result -cne "OK_$Id") { throw "Remote action failed or incomplete. $reason" }
            return
        }
        if ($line -ceq "OK_$Id" -or $line -ceq "FAIL_$Id") {
            if ($result) { throw 'Conflicting response markers' }
            $result = $line
        } elseif ($line -cmatch '^(manage|mutex): [a-zA-Z0-9 .()/_-]{1,100}$') { $reason = $line }
        $line = ''
    }
    throw 'Reply too large'
}

function New-CarplayWire([string]$ScriptText,[string]$Id) {
    if ($Id -cnotmatch '\A[a-f0-9]{32}\z') { throw 'Invalid request ID' }
    $literal = ConvertTo-CarplayLiteral $ScriptText
    return "if printf '%s' $literal | sh; then printf '\nOK_$Id\n'; else printf '\nFAIL_$Id\n'; fi; printf 'END_$Id\n'`n"
}

function Invoke-CarplayService {
    param(
        [Parameter(Mandatory)][string]$Action,
        [string]$CarIp='192.168.3.50',
        [ValidateRange(1,65535)][int]$Port=4445,
        [switch]$Preview=$true,
        [ValidateRange(100,120000)][int]$TimeoutMs=20000
    )
    Assert-CarplayIPv4 $CarIp
    $plan = New-CarplayPlan $Action
    if (!$Preview) {
        $id = [guid]::NewGuid().ToString('N')
        $wire = New-CarplayWire $plan.Script $id
        $bytes = [Text.Encoding]::ASCII.GetBytes($wire)
        $client = New-Object Net.Sockets.TcpClient
        $clock = [Diagnostics.Stopwatch]::StartNew()
        try {
            $pending = $client.BeginConnect([ipaddress]$CarIp,$Port,$null,$null)
            try {
                if (!$pending.AsyncWaitHandle.WaitOne($TimeoutMs)) { throw 'Connect timeout' }
                $client.EndConnect($pending)
            } finally { $pending.AsyncWaitHandle.Close() }
            $stream = $client.GetStream()
            $stream.WriteTimeout = $TimeoutMs
            $stream.Write($bytes,0,$bytes.Length)
            Receive-CarplayReply $stream $id $clock $TimeoutMs
        } finally { $client.Close() }
    }
    [pscustomobject]@{Action=$plan.Action; Preview=[bool]$Preview; Target=$plan.Target; Endpoint="$CarIp`:$Port"; Sha256=$plan.Sha256; MutexSha256=$plan.MutexSha256}
}
