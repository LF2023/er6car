# SPDX-License-Identifier: MIT
[CmdletBinding()]
param()
$ErrorActionPreference = 'Stop'
function Assert-Check($condition,[string]$label) {
    if (!$condition) { throw "Failed: $label" }
}
function Invoke-Report([string]$script,[int]$expected,[string[]]$options) {
    $lines = & "$PSHOME\powershell.exe" -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot $script) @options
    Assert-Check ($LASTEXITCODE -eq $expected) "$script exit $expected (got $LASTEXITCODE)"
    $lines -join [Environment]::NewLine
}
Assert-Check ($PSVersionTable.PSVersion.ToString() -like '5.1.*') 'requires Windows PowerShell 5.1'
foreach ($script in Get-ChildItem -LiteralPath $PSScriptRoot -Filter *.ps1 -File -Recurse) {
    $tokens = $null
    $issues = $null
    $null = [Management.Automation.Language.Parser]::ParseFile($script.FullName,[ref]$tokens,[ref]$issues)
    Assert-Check (!$issues.Count) "AST $($script.Name) line $($issues.Extent.StartLineNumber)"
}
'PASS Windows PowerShell 5.1 AST'
$gate = 'Test-Er6PrivacyGate.ps1'
$manifest = 'New-Er6ReleaseManifest.ps1'
$temp = Join-Path $PSScriptRoot ('.offline-' + [guid]::NewGuid().ToString('N'))
try {
    $source = [IO.Directory]::CreateDirectory("$temp\source").FullName
    $file = "$source\Test-Data.ps1"
    $mac = 'A4:B5:C6:' + 'D7:E8:F9'
    $device = 'dev_' + $mac.Replace(':','_')
    $vin = '1HGCM8263' + '3A004352'
    $pem = '-----BEGIN ' + 'RSA PRIVATE KEY-----'
    $wifi = 'Offline' + 'Secret42!'
    $serial = 'Unit' + '998877'
    $lines = @($mac,$device,$vin,$pem,('wifi_passphrase' + '="' + $wifi + '"'),('SerialNumber' + '=' + $serial))
    [IO.File]::WriteAllLines($file,[string[]]$lines)
    $raw = Invoke-Report $gate 1 @('-Paths',$source,'-AllowTestFixtures')
    foreach ($value in $mac,$device,$vin,$pem,$wifi,$serial) {
        Assert-Check (!$raw.Contains($value)) 'redaction'
    }
    $report = $raw | ConvertFrom-Json
    Assert-Check ($report.findingsCount -eq 6) 'finding count'
    $i = 0
    foreach ($rule in 'MAC','DeviceId','VIN','PrivateKey','WiFiKey','SerialNumber') {
        $hit = $report.findings[$i++]
        Assert-Check ($hit.rule -eq $rule -and $hit.line -eq $i -and $hit.file -eq $file) $rule
    }
    'PASS six leak rules, locations and redaction'
    $fixture = '02:00:00:' + '00:00:01 # er6-synthetic'
    [IO.File]::WriteAllText($file,$fixture)
    $null = Invoke-Report $gate 1 @('-Paths',$source)
    $null = Invoke-Report $gate 0 @('-Paths',$source,'-AllowTestFixtures')
    [IO.File]::WriteAllText($file,"$mac # er6-synthetic")
    $null = Invoke-Report $gate 1 @('-Paths',$source,'-AllowTestFixtures')
    [IO.File]::WriteAllText($file,'# clean')
    foreach ($folder in '.git','target') {
        $null = [IO.Directory]::CreateDirectory("$source\$folder")
        [IO.File]::WriteAllText("$source\$folder\hidden.txt",$mac)
    }
    [IO.File]::WriteAllText("$source\image.png",$mac)
    $null = [IO.Directory]::CreateDirectory("$source\build")
    [IO.File]::WriteAllBytes("$source\build\app",([byte[]](127,69,76,70) + [Text.Encoding]::ASCII.GetBytes($mac)))
    $clean = Invoke-Report $gate 0 @('-Paths',$source) | ConvertFrom-Json
    Assert-Check ($clean.filesScanned -eq 1 -and !$clean.findingsCount) 'clean scan'
    $null = Invoke-Report $gate 2 @('-Paths',"$source\absent")
    'PASS fixture limits, clean scan, exclusions and missing path'

    $elf = New-Object byte[] 52
    ([byte[]](127,69,76,70,1,1,1)).CopyTo($elf,0)
    $elf[18] = 40
    foreach ($project in 'usb-wired-prep\one','p2.8-candidate','carplay-livi-prep\two') {
        $build = [IO.Directory]::CreateDirectory("$temp\$project\build").FullName
        [IO.File]::WriteAllBytes("$build\app",$elf)
    }
    $json = Invoke-Report $manifest 0 @('-Root',$temp)
    $index = $json | ConvertFrom-Json
    Assert-Check ($index.files.Count -eq 3 -and $index.files[0].path -ceq 'carplay-livi-prep/two/build/app') 'paths'
    $entry = $index.files[0]
    Assert-Check ($entry.bytes -eq 52 -and $entry.sha256 -eq (Get-FileHash -LiteralPath "$build\app").Hash) 'size/hash'
    $out = "$temp\manifest.json"
    $null = Invoke-Report $manifest 0 @('-Root',$temp,'-OutFile',$out)
    Assert-Check ([IO.File]::ReadAllText($out) -ceq $json) 'deterministic output'
    [IO.File]::WriteAllText("$build\bad",'not an ELF')
    $elf[18] = 62
    [IO.File]::WriteAllBytes("$build\wrong",$elf)
    $bad = Invoke-Report $manifest 1 @('-Root',$temp,'-OutFile',"$temp\invalid.json") | ConvertFrom-Json
    Assert-Check ($bad.files.Count -eq 3 -and $bad.rejected.Count -eq 2 -and !(Test-Path "$temp\invalid.json")) 'reject invalid'
    'PASS ARM32 indexing, SHA-256, length, stable JSON, non-ELF and wrong machine rejection'
} finally {
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Recurse -Force }
}
'PASS cleanup'
