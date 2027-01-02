[CmdletBinding(DefaultParameterSetName='Text')]
param(
    [Parameter(Mandatory,ParameterSetName='Text')][string]$Script,
    [Parameter(Mandatory,ParameterSetName='File')][string]$ScriptPath,
    [ipaddress]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445,
    [ValidateRange(1,86400)][int]$TimeoutSec=30
)
$ErrorActionPreference='Stop'
if ($PSCmdlet.ParameterSetName -eq 'File') {
    $Script=[IO.File]::ReadAllText((Get-Item -LiteralPath $ScriptPath).FullName)
}
$encoding=[Text.UTF8Encoding]::new($false)
$bytes=$encoding.GetBytes($Script.Replace("`r",'') + "`necho __END__`nexit`n")
$client=[Net.Sockets.TcpClient]::new($CarIp.AddressFamily)
$clock=[Diagnostics.Stopwatch]::StartNew()
$limit=$TimeoutSec*1000
try {
    $pending=$client.BeginConnect($CarIp,$Port,$null,$null)
    try {
        if (!$pending.AsyncWaitHandle.WaitOne($limit)) { throw 'ER6 connect timeout' }
        $client.EndConnect($pending)
    } finally { $pending.AsyncWaitHandle.Close() }
    $stream=$client.GetStream()
    $stream.WriteTimeout=[Math]::Max(1, [int]($limit-$clock.ElapsedMilliseconds))
    $stream.Write($bytes,0,$bytes.Length)
    $stream.Flush()
    $reader=[IO.StreamReader]::new($stream,$encoding,$false)
    $buffer=[char[]]::new(4096)
    $output=[Text.StringBuilder]::new()
    while ($true) {
        $remaining=$limit-$clock.ElapsedMilliseconds
        if ($remaining -le 0) { throw 'ER6 timeout waiting for __END__' }
        $stream.ReadTimeout=[int]$remaining
        try { $n=$reader.Read($buffer,0,$buffer.Length) }
        catch { throw 'ER6 read failed or timed out waiting for __END__' }
        if (!$n) { throw 'ER6 connection closed without __END__' }
        $offset=[Math]::Max(0,$output.Length-16)
        [void]$output.Append($buffer,0,$n)
        $tail=$output.ToString($offset,$output.Length-$offset)
        $marker=[regex]::new('(?<!echo )__END__(?=\r?\n|\z)').Match($tail,[Math]::Max(0,$tail.Length-$n-8))
        if ($marker.Success) {
            return $output.ToString(0,$offset+$marker.Index).TrimEnd([char[]]"`r`n")
        }
    }
} finally { $client.Dispose() }
