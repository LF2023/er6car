# SPDX-License-Identifier: MIT
function Read-WiredText([string]$Name) {
    $text=[IO.File]::ReadAllText((Join-Path $PSScriptRoot $Name)).Replace("`r`n","`n")
    if ($text -match '[^\x0A\x20-\x7E]') { throw "Invalid shell payload: $Name" }
    return $text.TrimEnd([char]10)
}

function Invoke-WiredServicePlan {
    param([string]$Action,[string]$Mode,[ipaddress]$CarIp,[int]$Port,[switch]$Preview)
    if ($CarIp.AddressFamily -ne 'InterNetwork') { throw 'IPv4 required' }
    $systemd=$Mode -eq 'Systemd'
    $name=if ($systemd) { 'er6-wired-ctl.service' } else { 'start-wired-ctl.sh' }
    $target=if ($systemd) { "/etc/systemd/system/$name" } else { "/data/hellocar/scripts/$name" }
    $payload=Read-WiredText $name
    $sha=[Security.Cryptography.SHA256]::Create()
    try {
        $bytes=[Text.Encoding]::ASCII.GetBytes($payload+"`n")
        $digest=[BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-','').ToLowerInvariant()
    } finally { $sha.Dispose() }
    $plan=(Read-WiredText 'manage.sh').Replace('@ACTION@',$Action).Replace('@TARGET@',$target)
    $plan=$plan.Replace('@SHA@',$digest).Replace('@PAYLOAD@',$payload)
    if ($Preview) {
        "DRY-RUN $Action $Mode -> $target (offline, -ConfirmApply required)"
        $plan
        return
    }
    Send-WiredPlan $CarIp $Port $plan
}

# Send one LF-only script to an existing trusted TCP shell. No staging server.
function Send-WiredPlan([ipaddress]$CarIp,[int]$Port,[string]$Plan) {
    $id=[guid]::NewGuid().ToString('N')
    $wire="sh -s <<'END_$id' && echo OK_''$id || echo FAIL_''$id`n$Plan`nEND_$id`n"
    $client=New-Object Net.Sockets.TcpClient
    try {
        $pending=$client.BeginConnect($CarIp,$Port,$null,$null)
        if (!$pending.AsyncWaitHandle.WaitOne(8000)) { throw 'Connect timeout' }
        $client.EndConnect($pending)
        $stream=$client.GetStream()
        $stream.WriteTimeout=10000
        $bytes=[Text.Encoding]::ASCII.GetBytes($wire)
        $stream.Write($bytes,0,$bytes.Length)
        $clock=[Diagnostics.Stopwatch]::StartNew()
        $buf=New-Object byte[] 4096
        $reply=''
        while ($clock.ElapsedMilliseconds -lt 60000 -and $reply.Length -lt 65536) {
            $stream.ReadTimeout=[Math]::Max(1,60000-[int]$clock.ElapsedMilliseconds)
            $count=$stream.Read($buf,0,$buf.Length)
            if (!$count) { break }
            $reply += [Text.Encoding]::ASCII.GetString($buf,0,$count)
            if ($reply.Contains("FAIL_$id")) { throw 'Remote operation failed. Inspect target and lock before retrying.' }
            if ($reply.Contains("OK_$id")) { "Verified remote operation: $CarIp"; return }
        }
        throw 'Result unknown. Inspect target and lock before retrying.'
    } finally { $client.Close() }
}
