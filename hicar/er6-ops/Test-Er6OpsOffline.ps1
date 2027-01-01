[CmdletBinding()]
param()
$ErrorActionPreference='Stop'
function Assert-Er6Test($Condition,[string]$Message) {
    if (!$Condition) { throw $Message }
}
foreach ($file in Get-ChildItem -LiteralPath $PSScriptRoot -Filter '*.ps1' -File -Recurse) {
    $tokens=$null
    $errors=$null
    [void][Management.Automation.Language.Parser]::ParseFile($file.FullName,[ref]$tokens,[ref]$errors)
    if ($errors.Count) { throw "$file $errors" }
}
'PASS syntax'
function Invoke-Er6Fixture([string]$Mode,[string]$Report) {
    $listener=[Net.Sockets.TcpListener]::new([ipaddress]::Loopback,0)
    $worker=[powershell]::Create()
    try {
        $listener.Start()
        $port=$listener.LocalEndpoint.Port
        $server={
            param($Listener,$Mode)
            $ErrorActionPreference='Stop'
            $peer=$Listener.AcceptTcpClient()
            try {
                $wire=$peer.GetStream()
                $wire.ReadTimeout=5000
                $request=''
                while (!$request.EndsWith("`necho __END__`nexit`n")) {
                    $next=$wire.ReadByte()
                    if ($next -lt 0 -or $request.Length -gt 65536) { throw 'Incomplete frame' }
                    $request+=[char]$next
                }
                if ($Mode -eq 'timeout') {
                    Start-Sleep -Milliseconds 1600
                } elseif ($Mode -ne 'eof') {
                    $reply="answer`n__EN"
                    if ($Mode -eq 'status') {
                        $reply="XRUN=7 AA:bb:cc:DD:ee:ff`nVIN: PRIVATE1`nSerialNumber=PRIVATE2`n__EN"
                    }
                    foreach ($part in $reply,"D__`r`nignored") {
                        $data=[Text.Encoding]::ASCII.GetBytes($part)
                        $wire.Write($data,0,$data.Length)
                        $wire.Flush()
                        Start-Sleep -Milliseconds 20
                    }
                }
                $request
            } finally { $peer.Dispose() }
        }
        [void]$worker.AddScript($server.ToString()).AddArgument($listener).AddArgument($Mode)
        $job=$worker.BeginInvoke()
        $failure=''
        try {
            if ($Mode -eq 'status') {
                $answer=& "$PSScriptRoot\Get-Er6Status.ps1" -CarIp 127.0.0.1 -Port $port -OutFile $Report
            } else {
                $answer=& "$PSScriptRoot\Invoke-Er6Shell.ps1" -CarIp 127.0.0.1 -Port $port -Script "echo a`r`necho b" -TimeoutSec 1
            }
        } catch { $failure=$_.Exception.Message }
        Assert-Er6Test ($job.AsyncWaitHandle.WaitOne(6000)) "Mock stalled: $Mode $failure"
        $frames=$worker.EndInvoke($job)
        Assert-Er6Test (!$worker.HadErrors -and $frames.Count -eq 1) "Mock failed: $Mode $($worker.Streams.Error)"
        if ($Mode -eq 'status') {
            Assert-Er6Test (!$failure -and $frames[0].Contains('bridge_stats')) "Status failed: $failure"
            foreach ($snapshot in $answer,(Get-Content -LiteralPath $Report -Raw)) {
                Assert-Er6Test ($snapshot -match 'XRUN=7' -and $snapshot -notmatch 'aa:bb|PRIVATE|SerialNumber|VIN:|__END__') 'Redaction failed'
            }
        } else {
            Assert-Er6Test ($frames[0] -ceq "echo a`necho b`necho __END__`nexit`n") 'Incorrect LF framing'
            switch ($Mode) {
                normal { Assert-Er6Test (!$failure -and $answer -ceq 'answer') "Bad response: $failure" }
                timeout { Assert-Er6Test ($failure -match 'tim(e|ed) ?out.*__END__') "Bad timeout: $failure" }
                eof { Assert-Er6Test ($failure -match 'without __END__') "Bad EOF: $failure" }
            }
        }
        "PASS $Mode"
    } finally {
        $listener.Stop()
        $worker.Dispose()
    }
}
$fixture=Join-Path $PSScriptRoot ('.test-'+[guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $fixture | Out-Null
try {
    foreach ($mode in 'normal','timeout','eof','status') {
        Invoke-Er6Fixture $mode (Join-Path $fixture 'status.txt')
    }
    function ssh.exe { throw 'Unexpected SSH in dry-run' }
    function scp.exe { throw 'Unexpected SCP in dry-run' }
    $build=New-Item -ItemType Directory -Path (Join-Path $fixture 'build')
    foreach ($name in 'hellocar','hicar-consumer') {
        Set-Content -LiteralPath (Join-Path $build.FullName $name) -Value $name -Encoding ASCII
    }
    $gate=[Net.Sockets.TcpListener]::new([ipaddress]::Loopback,0)
    try {
        $gate.Start()
        $params=@{CarIp='127.0.0.1';Port=$gate.LocalEndpoint.Port}
        $plan=(& "$PSScriptRoot\Deploy-Er6Candidate.ps1" @params -RouterIp 127.0.0.1 -CandidateDir $fixture) -join "`n"
        $restore=(& "$PSScriptRoot\Restore-Er6V26.ps1" @params) -join "`n"
        Assert-Er6Test ($plan -match '^DRY-RUN.*-ConfirmApply' -and $plan.Contains('v26-before-p1')) 'Apply gate failed'
        foreach ($name in 'hellocar','hicar-consumer') {
            $digest=(Get-FileHash -LiteralPath (Join-Path $build.FullName $name) -Algorithm SHA256).Hash
            Assert-Er6Test ($plan -match $digest) "Missing digest: $name"
        }
        Assert-Er6Test ($restore -match '^DRY-RUN.*-ConfirmRestore' -and $restore.Contains('v26-before-p1')) 'Restore gate failed'
        Assert-Er6Test (!$gate.Pending()) 'Unexpected shell connection'
        'PASS dry-run gates'
    } finally { $gate.Stop() }
} finally { Remove-Item -LiteralPath $fixture -Recurse -Force }
