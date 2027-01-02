# SPDX-License-Identifier: MIT
$ErrorActionPreference = 'Stop'
$collector = Join-Path $PSScriptRoot 'Collect-Er6DiagBundle.ps1'
function Assert-Er6Test($ok, $label) {
    if (!$ok) { throw "FAIL: $label" }
}
foreach ($file in @($collector,$PSCommandPath)) {
    $errors = $null
    [void][Management.Automation.Language.Parser]::ParseFile($file,[ref]$null,[ref]$errors)
    Assert-Er6Test ($errors.Count -eq 0) "AST $file"
}
Write-Output "PASS AST $($PSVersionTable.PSVersion)"
. $collector
$cases = @(
    'AA:BB:CC:DD:EE:FF','/org/bluez/hci0/dev_Aa_bb_CC_DD_EE_01',
    'enxabcdef123abc','11-22-33-44-55-66','aabb.ccdd.eeff','aabbccddeeff',
    'PIN=012345','987654','Wi-Fi passphrase="a tricky value!"','wpa_psk=hidden',
    'wifiKey: my secret','{"SerialNumber":"Secret123"}','VIN=LSJW74098LS123ABC',
    'lsjw74098ls123abc','WIFI:T:WPA;S:home;P:secret;;','password: abc','key=abc',
    'wifiPass=hidden','WIFI:P:secret;S:home;;','AA BB CC DD EE FF','dev_AABBCCDDEEFF01'
)
foreach ($sample in $cases) {
    Assert-Er6Test ((Sanitize-Er6DiagText $sample) -ceq '[REDACTED]') 'sensitive sample'
}
$hashLine = 'sha256 live/hellocar=' + ('01234567' * 8)
Assert-Er6Test ((Sanitize-Er6DiagText $hashLine) -ceq $hashLine) 'hash preservation'
Assert-Er6Test ((Sanitize-Er6DiagText 'wwan0=up') -ceq 'wwan0=up') 'safe status'
Write-Output "PASS local sanitizer ($($cases.Count) sensitive cases)"
$query = Get-Er6DiagQuery
$dirName = 'offline-' + [guid]::NewGuid().ToString('N')
$dir = Join-Path $PSScriptRoot $dirName
$before = @(Get-ChildItem $PSScriptRoot -Filter 'query-*.sh').Name
$utf8 = [Text.UTF8Encoding]::new($false)
function Write-Er6Fixture($name,$rows) {
    [IO.File]::WriteAllText((Join-Path $dir $name),(($rows -join "`n") + "`n"),$utf8)
}
function Invoke-Er6Mock([string]$reply,[string]$target) {
    $listener = [Net.Sockets.TcpListener]::new([ipaddress]::Loopback,0)
    $server = [powershell]::Create()
    try {
        $listener.Start()
        [void]$server.AddScript({
            param($socket,$data)
            $client = $socket.AcceptTcpClient()
            try {
                $stream = $client.GetStream()
                $stream.ReadTimeout = 5000
                $reader = [IO.StreamReader]::new($stream)
                $request = [Text.StringBuilder]::new()
                while ($null -ne ($line=$reader.ReadLine())) {
                    if ($line -eq 'exit') { break }
                    [void]$request.AppendLine($line)
                }
                $bytes = [Text.Encoding]::UTF8.GetBytes($data + "`n__END__`n")
                $stream.Write($bytes,0,$bytes.Length)
                $request.ToString()
            } finally { $client.Dispose() }
        }).AddArgument($listener).AddArgument($reply)
        $job = $server.BeginInvoke()
        $result = & $collector -CarIp 127.0.0.1 -Port $listener.LocalEndpoint.Port -TimeoutSec 5 -OutFile $target
        $sent = [string]($server.EndInvoke($job)[0])
        Assert-Er6Test ($sent.Replace("`r",'') -ceq "$query`necho __END__`n") 'wire query'
        return $result
    } finally {
        $listener.Stop()
        $server.Dispose()
    }
}
Push-Location $PSScriptRoot
try {
    foreach ($sub in 'logs','state','backups/v26-before-p1','net/wwan0','net/enxabcdef123abc') {
        [void][IO.Directory]::CreateDirectory((Join-Path $dir $sub))
    }
    $reply = 'wwan0=up'
    $sh = Join-Path $env:ProgramFiles 'Git\usr\bin\sh.exe'
    if (Test-Path -LiteralPath $sh) {
        Write-Er6Fixture 'state/trusted_peers' @('AA:BB:CC:DD:EE:FF','peer2')
        Write-Er6Fixture 'net/wwan0/operstate' 'up'
        Write-Er6Fixture 'hellocar' 'same'
        Write-Er6Fixture 'backups/v26-before-p1/hellocar' 'same'
        Write-Er6Fixture 'hicar-consumer' 'new'
        Write-Er6Fixture 'backups/v26-before-p1/hicar-consumer' 'old'
        Write-Er6Fixture 'logs/hellocar.log' @((1..130 | ForEach-Object { "event $_"; "bridge_stats $_" }))
        Write-Er6Fixture 'logs/consumer.log' @(1..70 | ForEach-Object { "consumer $_" })
        Write-Er6Fixture 'logs/session.log' (@(1..32 | ForEach-Object { "session $_" }) + $cases)
        $stub = @'
PATH=/usr/bin
systemctl() { echo active; }
amixer() { echo "$@"; }
'@
        $local = $query.Replace('/data/hellocar',$dirName).Replace('/sys/class/net',"$dirName/net")
        Write-Er6Fixture 'run.sh' @($stub.Replace("`r",''),$local)
        $rows = @(& $sh "$dirName/run.sh")
        Assert-Er6Test ($LASTEXITCODE -eq 0 -and $rows[-1] -ceq 'ER6_DIAG_COMPLETE') 'shell completion'
        foreach ($line in 'hellocar-daily.service=active','trusted_peers_count=2','wwan0=up','v26-before-p1/hellocar=match','v26-before-p1/hicar-consumer=different') {
            Assert-Er6Test ($rows -ccontains $line) $line
        }
        Assert-Er6Test (@($rows -cmatch '^sha256 .+=[a-f0-9]{64}$').Count -eq 4) 'hashes'
        Assert-Er6Test (@($rows -match 'cget name=').Count -eq 3) 'mixer'
        foreach ($prefix in 'event','bridge_stats','consumer','session') {
            $expected = @{event=120;bridge_stats=10;consumer=60;session=(30-$cases.Count)}[$prefix]
            $end = @{event=130;bridge_stats=130;consumer=70;session=32}[$prefix]
            $actual = @($rows -match "^$prefix ")
            Assert-Er6Test ($actual.Count -eq $expected -and $actual[0] -eq "$prefix $($end-$expected+1)" -and $actual[-1] -eq "$prefix $end") $prefix
        }
        Assert-Er6Test (@($rows -ceq '[REDACTED]').Count -eq ($cases.Count+1)) 'remote sanitizer'
        $reply = $rows[0..($rows.Count-2)] -join "`n"
        Write-Output 'PASS fixture shell, hashes, counts, mixer, log windows and remote sanitizer'
    } else { Write-Output 'SKIP shell fixtures (Git for Windows unavailable)' }
    $wire = $reply + "`n" + ($cases -join "`n") + "`nER6_DIAG_COMPLETE"
    $stdout = Invoke-Er6Mock $wire
    Assert-Er6Test ($stdout.Contains('wwan0=up') -and $stdout.EndsWith('[REDACTED]')) 'stdout'
    foreach ($sample in $cases) { Assert-Er6Test (!$stdout.Contains($sample)) 'local leakage' }
    $out = Join-Path $dir 'report.txt'
    $result = Invoke-Er6Mock $wire $out
    Assert-Er6Test ($null -eq $result -and [IO.File]::ReadAllText($out) -ceq $stdout) 'OutFile'
    $failed = $false
    try { Invoke-Er6Mock 'partial' $out } catch { $failed = $_.Exception.Message -eq 'Incomplete diagnostic response' }
    Assert-Er6Test ($failed -and [IO.File]::ReadAllText($out) -ceq $stdout) 'incomplete reply'
    Assert-Er6Test ((@(Get-ChildItem $PSScriptRoot -Filter 'query-*.sh').Name -join ',') -eq ($before -join ',')) 'temp cleanup'
    Write-Output 'PASS loopback TCP, stdout, OutFile, incomplete reply and cleanup'
} finally {
    Pop-Location
    if ((Split-Path $dir -Parent) -eq $PSScriptRoot -and $dirName -match '^offline-[a-f0-9]{32}$' -and (Test-Path -LiteralPath $dir)) {
        Remove-Item -LiteralPath $dir -Recurse -Force
    }
}
