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
                        $reply="XRUN=7 AA:bb:cc:DD:ee:ff aa-bb-cc-dd-ee-ff aabb.ccdd.eeff AABBCCDDEEFF`nVIN: PRIVATE1`nSerialNumber=PRIVATE2`n__EN"
                    } elseif ($Mode -like 'peers*') {
                        $reply="TRUSTED_PEERS_COUNT=2`nlast_peer=present`nlast_peer.mate30.bak=missing`nAA:BB:CC:DD:EE:FF`n"
                        if ($Mode -eq 'peers') { $reply+="ER6_PEERS_OK`n" }
                        $reply+="__EN"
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
            } elseif ($Mode -like 'peers*') {
                $answer=& "$PSScriptRoot\Manage-Er6TrustedPeers.ps1" -CarIp 127.0.0.1 -Port $port
            } else {
                $answer=& "$PSScriptRoot\Invoke-Er6Shell.ps1" -CarIp 127.0.0.1 -Port $port -Script "echo a`r`necho b" -TimeoutSec 1
            }
        } catch { $failure=$_.Exception.Message }
        Assert-Er6Test ($job.AsyncWaitHandle.WaitOne(6000)) "Mock stalled: $Mode $failure"
        $frames=$worker.EndInvoke($job)
        Assert-Er6Test (!$worker.HadErrors -and $frames.Count -eq 1) "Mock failed: $Mode $($worker.Streams.Error)"
        if ($Mode -eq 'status') {
            Assert-Er6Test (!$failure -and $frames[0].Contains('bridge_stats')) "Status failed: $failure"
            foreach ($key in 'Asp Primary-Balance','Asp Primary-Fader','Asp Arkamys-Type','TRUSTED_PEERS_COUNT','/sys/class/net/wwan0') {
                Assert-Er6Test ($frames[0].Contains($key)) "Missing status field: $key"
            }
            Assert-Er6Test ($frames[0] -match '(?s)amixer -c 0 cget "name=.*?amixer -c 0 sget.*?control=unavailable') 'Mixer fallback failed'
            foreach ($snapshot in $answer,(Get-Content -LiteralPath $Report -Raw)) {
                Assert-Er6Test ($snapshot -match 'XRUN=7' -and $snapshot -notmatch 'aa[:-]?bb|PRIVATE|SerialNumber|VIN:|__END__') 'Redaction failed'
            }
        } elseif ($Mode -like 'peers*') {
            Assert-Er6Test ($frames[0] -match 'TRUSTED_PEERS_COUNT' -and $frames[0] -notmatch '\b(mv|chmod|mkdir|rm|mktemp|cat)\b|>') 'Unsafe inspection'
            if ($Mode -eq 'peers') {
                Assert-Er6Test (!$failure -and ($answer -join ',') -ceq 'TRUSTED_PEERS_COUNT=2,last_peer=present,last_peer.mate30.bak=missing') 'Peer output leaked or incomplete'
            } else {
                Assert-Er6Test ($failure -match 'unconfirmed') 'Missing peer success marker accepted'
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
    foreach ($mode in 'normal','timeout','eof','status','peers','peers-fail') {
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
        $manage=Join-Path $PSScriptRoot 'Manage-Er6TrustedPeers.ps1'
        $deploy=Join-Path $PSScriptRoot 'Deploy-Er6WiredCtl.ps1'
        $inspect=(& $manage @params -DryRun) -join "`n"
        Assert-Er6Test ($inspect -match '^DRY-RUN' -and $inspect -notmatch 'chmod|mkdir') 'Inspection preview failed'
        foreach ($action in 'RebuildFromBackups','Disable','Restore') {
            $preview=(& $manage @params -Action $action) -join "`n"
            $forced=(& $manage @params -Action $action -DryRun -ConfirmApply) -join "`n"
            Assert-Er6Test ($preview -ceq $forced -and $preview -match '^DRY-RUN' -and $preview.Contains('chmod 600')) "Unsafe preview: $action"
            switch ($action) {
                RebuildFromBackups { Assert-Er6Test ($preview.Contains('seen[key]++') -and $preview.Contains('mv -f "$tmp" trusted_peers')) 'Rebuild failed' }
                Disable { Assert-Er6Test ($preview.Contains('mv trusted_peers trusted_peers.disabled.bak')) 'Disable failed' }
                Restore { Assert-Er6Test ($preview.Contains('mv trusted_peers.disabled.bak trusted_peers')) 'Restore failed' }
            }
        }
        $rejected=$false
        try { & $manage -CarIp ::1 -DryRun } catch { $rejected=$true }
        Assert-Er6Test $rejected 'Invalid car IP accepted'
        $binary=Join-Path $build.FullName 'er6-usb-wired-ctl'
        $header=[byte[]]::new(52)
        [IO.File]::WriteAllBytes($binary,$header)
        $rejected=$false
        try { & $deploy @params -BinaryPath $binary -RouterIp 127.0.0.1 } catch { $rejected=$true }
        Assert-Er6Test $rejected 'Non-ELF accepted'
        [byte[]]$magic=127,69,76,70,1,1,1
        $magic.CopyTo($header,0)
        $header[16]=2
        $header[18]=40
        [IO.File]::WriteAllBytes($binary,$header)
        $sha=(Get-FileHash -LiteralPath $binary -Algorithm SHA256).Hash.ToLowerInvariant()
        foreach ($explicit in $false,$true) {
            $wired=(& $deploy @params -RouterIp 127.0.0.1 -BinaryPath $binary -DryRun:$explicit -ConfirmApply:$explicit) -join "`n"
            Assert-Er6Test ($wired -match '^DRY-RUN' -and $wired.Contains('uhttpd -f -p 0.0.0.0:18888') -and $wired.Contains('http://127.0.0.1:18888/')) 'Wired preview failed'
            Assert-Er6Test ($wired.Contains('verify ".ops-lock/$name" '+$sha) -and $wired.Contains('verify "$name" '+$sha) -and $wired.Contains('backups/er6-usb-wired-ctl.bak')) 'Wired verification missing'
            Assert-Er6Test ($wired -notmatch 'systemctl|v26-before-p1|hicar-consumer|hellocar-daily|/hellocar/hellocar') 'Unexpected deployment target'
        }
        'PASS peer and wired previews'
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
