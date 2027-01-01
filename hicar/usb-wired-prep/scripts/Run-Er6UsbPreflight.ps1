[CmdletBinding()]
param(
    [ipaddress]$CarIp = '192.168.3.50',
    [ValidateRange(1,65535)][int]$Port = 4445,
    [string]$OutFile
)
$ErrorActionPreference = 'Stop'
$utf8 = [Text.UTF8Encoding]::new($false)
$source = [IO.File]::ReadAllText((Join-Path $PSScriptRoot 'er6-usb-preflight.sh'))
$payload = $utf8.GetBytes($source.Replace([string][char]13, '') + [char]10 + 'echo __END__' + [char]10 + 'exit' + [char]10)
$client = [Net.Sockets.TcpClient]::new($CarIp.AddressFamily)
$clock = [Diagnostics.Stopwatch]::StartNew()
$reply = [IO.MemoryStream]::new()
try {
    $pending = $client.BeginConnect($CarIp, $Port, $null, $null)
    if (!$pending.AsyncWaitHandle.WaitOne(30000)) { throw 'Connect timeout' }
    $client.EndConnect($pending)
    $stream = $client.GetStream()
    $stream.WriteTimeout = [Math]::Max(1, 30000 - [int]$clock.ElapsedMilliseconds)
    $stream.Write($payload, 0, $payload.Length)
    $buffer = [byte[]]::new(8192)
    while ($true) {
        $remaining = 30000 - [int]$clock.ElapsedMilliseconds
        if ($remaining -le 0) { throw 'Preflight timeout (30s)' }
        $stream.ReadTimeout = $remaining
        $count = $stream.Read($buffer, 0, $buffer.Length)
        if (!$count) { throw 'Connection closed before __END__' }
        $reply.Write($buffer, 0, $count)
        $message = $utf8.GetString($reply.ToArray())
        if ($message -match '(?m)^__END__\r?\n') {
            $result = $message.Substring(0, $message.IndexOf($Matches[0], [StringComparison]::Ordinal))
            Write-Output $result
            if ($OutFile) {
                $path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile)
                [IO.File]::WriteAllText($path, $result, $utf8)
            }
            break
        }
    }
} finally {
    $client.Close()
    $reply.Dispose()
}
