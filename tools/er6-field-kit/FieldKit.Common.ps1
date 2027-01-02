function Test-Er6IPv4 {
    param([string]$Value)
    if ($Value -cnotmatch '\A(?:0|[1-9][0-9]{0,2})(?:\.(?:0|[1-9][0-9]{0,2})){3}\z') { return $false }
    foreach ($part in $Value.Split('.')) { if ([int]$part -gt 255) { return $false } }
    return $true
}

function Get-Er6Payload {
    param([Parameter(Mandatory)][string]$Path)
    $bytes = [IO.File]::ReadAllBytes($Path)
    foreach ($b in $bytes) {
        if ($b -gt 126 -or ($b -lt 32 -and $b -notin 9,10)) { throw 'Expected ASCII LF.' }
    }
    $body = [Text.Encoding]::ASCII.GetString($bytes)
    if (!$body.StartsWith("#!/bin/sh`nset -eu`numask 077`n") -or !$body.EndsWith("`n")) {
        throw 'Invalid shell prologue or missing final LF.'
    }
    $sha = [Security.Cryptography.SHA256]::Create()
    try { $hash = [BitConverter]::ToString($sha.ComputeHash($bytes)).Replace('-','').ToLowerInvariant() }
    finally { $sha.Dispose() }
    [pscustomobject]@{ Text = $body; SHA256 = $hash }
}

function Protect-Er6Text {
    param([AllowEmptyString()][string]$Text)
    $mask = '[REDACTED]'
    $Text = $Text -replace '(?is)-{2,}\s*BEGIN [^-\r\n]*PRIVATE KEY-{2,}.*?(?:-{2,}END [^-\r\n]*PRIVATE KEY-{2,}|\z)', $mask
    $Text = $Text -replace '(?i)dev_(?:[a-f0-9]{2}_){5}[a-f0-9]{2}|(?:[a-f0-9]{2}[:-]){5}[a-f0-9]{2}|(?:[a-f0-9]{4}\.){2}[a-f0-9]{4}|(?<![a-f0-9])[a-f0-9]{12}(?![a-f0-9])', $mask
    $Text = $Text -replace '(?i)(?<![a-z0-9])[a-hj-npr-z0-9]{17}(?![a-z0-9])', $mask
    $Text -replace '(?im)(?:serial[_ -]?number|password|passwd|pwd|psk|passphrase|pin\b|vin\b)["''\s]*[:=]\s*[^\r\n]*', $mask
}

function ConvertFrom-Er6Response([string]$raw,[string]$id) {
    if ($id -cnotmatch '\A[a-f0-9]{32}\z') { throw 'Invalid response id.' }
    if ($raw -cnotmatch "(?ms)\A.*?^END_$id\r?\n") { throw 'Missing end marker.' }
    $raw = $Matches[0]
    if ($raw -cnotmatch "(?m)^OK_$id\r?\nEND_$id\r?\n" -or $raw -cmatch "(?m)^FAIL_$id\r?$") { throw 'Invalid response.' }
    $lines = @($raw -split '\r?\n' | Where-Object { $_ -cmatch '^\| |^(BEGIN|END) (preflight|wwan0|route|hellocar|dmesg)$' })
    $marks = @($lines | Where-Object { $_ -cnotmatch '^\| ' })
    $expected = foreach ($part in 'preflight','wwan0','route','hellocar','dmesg') { "BEGIN $part"; "END $part" }
    if (($marks -join ',') -cne ($expected -join ',')) { throw 'Invalid response.' }
    Protect-Er6Text ($lines -join "`n")
}

function New-Er6Wire($payload,$id) {
    if ($id -cnotmatch '\A[a-f0-9]{32}\z' -or $payload.SHA256 -cnotmatch '\A[a-f0-9]{64}\z') { throw 'Invalid header.' }
    $quoted = $payload.Text.Replace("'", "'\''")
    $cmd = @'
(
p='@BODY@'
sum=$(printf '%s' "$p" | sha256sum) &&
[ "${sum%% *}" = '@HASH@' ] &&
printf '%s' "$p" | env -i PATH=/usr/bin:/bin:/usr/sbin:/sbin sh &&
echo OK_@ID@ || echo FAIL_@ID@
echo END_@ID@
)
'@
    $wire = $cmd.Replace('@HASH@',$payload.SHA256).Replace('@ID@',$id).Replace('@BODY@',$quoted).Replace("`r",'') + "`n"
    return $wire
}

function Invoke-Er6Collector {
    param([string]$CarIp='192.168.3.50',[ValidateRange(1,65535)][int]$Port=4445,
          [switch]$Preview=$true,[ValidateRange(100,60000)][int]$TimeoutMs=12000)
    if (!(Test-Er6IPv4 $CarIp)) { throw 'Invalid IPv4 address.' }
    $payload = Get-Er6Payload (Join-Path $PSScriptRoot 'field-collect.sh')
    $result = [ordered]@{ name='Preflight'; status='PREVIEW'; sha256=$payload.SHA256; target="$CarIp`:$Port" }
    if ($Preview) { return [pscustomobject]$result }

    $id = [guid]::NewGuid().ToString('N')
    $wire = New-Er6Wire $payload $id
    $client = New-Object Net.Sockets.TcpClient
    $timer = [Diagnostics.Stopwatch]::StartNew()
    try {
        if (!$client.ConnectAsync([ipaddress]$CarIp,$Port).Wait($TimeoutMs)) { throw 'Connect timeout.' }
        $stream = $client.GetStream()
        $stream.WriteTimeout = [Math]::Max(1,($TimeoutMs - [int]$timer.ElapsedMilliseconds))
        $data = [Text.Encoding]::ASCII.GetBytes($wire)
        $stream.Write($data,0,$data.Length)
        $buf = New-Object byte[] 4096
        $raw = ''
        while ($raw.Length -lt 262144) {
            $left = $TimeoutMs - [int]$timer.ElapsedMilliseconds
            if ($left -le 0) { throw 'Read timeout.' }
            $stream.ReadTimeout = $left
            $n = $stream.Read($buf,0,$buf.Length)
            if (!$n) { break }
            $raw += [Text.Encoding]::UTF8.GetString($buf,0,$n)
            if ($raw -cmatch "(?m)^END_$id\r?\n") {
                $result.snapshot = ConvertFrom-Er6Response $raw $id
                $result.status = 'OK'
                return [pscustomobject]$result
            }
        }
        throw 'Collector failed or incomplete response.'
    } finally { $client.Close() }
}
