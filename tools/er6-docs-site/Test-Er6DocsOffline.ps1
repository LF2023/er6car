#requires -Version 5.1
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest
$utf8 = New-Object System.Text.UTF8Encoding($false,$true)
function Assert-Docs([bool]$ok,[string]$message) {
    if (-not $ok) { throw $message }
}
$files = @{}
$rules = [ordered]@{
    Network = 'https?\s*:|(?:src|href)\s*=\s*["'']\s*//|@import|url\(\s*["'']?//|\b(?:fetch|WebSocket|XMLHttpRequest)\s*\('
    MAC = '(?i)(?<![0-9a-f])(?:(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}|(?:[0-9a-f]{4}\.){2}[0-9a-f]{4}|[0-9a-f]{12})(?![0-9a-f])'
    VIN = '(?i)(?<![a-z0-9])(?=[a-hj-npr-z0-9]{0,16}\d)[a-hj-npr-z0-9]{17}(?![a-z0-9])'
    PIN = '(?i)(?:\bpin(?:_?code)?|配对码|验证码|口令|密码|pass(?:word|phrase)|\bpsk\b)["''\s:=：-]*[a-z0-9]{4,}|(?<![#\w.])\d{6,8}(?![\w.])'
    Key = '(?i)-----BEGIN [^-\r\n]*PRIVATE KEY-----|(?:private[_-]?key|serial[_-]?number|bssid)["''\s]*[:=]'
    Address = '(?<![\d.])(?:\d{1,3}\.){3}\d{1,3}(?![\d.])'
}
foreach ($name in 'index.html','style.css','app.js','data/handbook.json','README.md') {
    $path = Join-Path $PSScriptRoot $name
    $s = [IO.File]::ReadAllText($path,$utf8)
    Assert-Docs ($s.Trim().Length -gt 0) "Empty file: $name"
    $files[$name] = $s
    foreach ($rule in $rules.Keys) {
        Assert-Docs ($s -notmatch $rules[$rule]) "Rejected $rule pattern in $name"
    }
}
Write-Output 'PASS offline and privacy patterns (5 files)'
$json = $files['data/handbook.json'].Trim()
$data = ConvertFrom-Json -InputObject $json -ErrorAction Stop
$js = $files['app.js']
$html = $files['index.html']
Assert-Docs ($js.Contains(('/*DATA*/'+$json+'/*END*/'))) 'Embedded data is stale'
Assert-Docs ($data.phones.Count -eq 2 -and $data.checks.Count -eq 5 -and $data.tools.Count -ge 16 -and $data.sequence.Count -eq 4 -and $data.architecture.Count -eq 3 -and $data.rollback.Count -ge 4) 'Incomplete handbook data'
foreach ($id in 'regression','fieldcard','tasks') {
    Assert-Docs ($html.Contains(('id="'+$id+'"'))) "Missing element: $id"
}
Assert-Docs ($data.regression_summary.Count -eq 3 -and $data.field_card.Count -eq 4) 'Incomplete regression summary or field card'
$toolNames = foreach ($row in $data.tools) { $row[0] }
foreach ($term in 'er6-carplay-service','er6-audio-lab','er6-cockpit-hud','er6-log-timeline','er6-usb-bench','er6-h264-probe','er6-sw-keys','er6-preflight','er6-field-kit','er6-verify-all','er6-release-kit','er6-docs-site') {
    Assert-Docs ($json.Contains($term) -and $toolNames -ccontains $term) "Missing tool: $term"
}
foreach ($row in $data.task_index) {
    Assert-Docs ($toolNames -ccontains $row[1]) "Unknown tool: $($row[1])"
}
Assert-Docs (($data.tools.Count + $data.task_index.Count) -eq 28) 'Incomplete index'
Write-Output "PASS $($data.tools.Count) tools, $($data.task_index.Count) tasks, regression summary and field card"
Write-Output 'PASS JSON and offline embedded copy'
$ids = 'architecture','matrix','usb','rollback'
$titles = '架构总览','双机实车矩阵','有线 USB 解析器','工具链与回滚手册'
Assert-Docs ($data.tabs.Count -eq 4 -and [regex]::Matches($html,'role="tab"').Count -eq 4) 'Expected four tabs'
for ($i=0;$i -lt 4;$i++) {
    $id=$ids[$i]
    Assert-Docs ($data.tabs[$i] -ceq $titles[$i] -and $html.Contains(('aria-controls="'+$id+'">'+$titles[$i]+'</button>')) -and $html.Contains(('<section role="tabpanel" id="'+$id+'"'))) "Invalid section: $id"
}
foreach ($id in 'cards','phones','hex','fields','detail','flow','tools','steps','backup','theme') {
    Assert-Docs ($html.Contains(('id="'+$id+'"'))) "Missing element: $id"
}
foreach ($term in 'style.css','app.js','2020','620 智享版','p2.8-candidate','v26','0x40','0x34','wValue=0x0000','wIndex=0x00A0','DeviceID = SHA-256(model_hex + bt_mac)') {
    Assert-Docs ($html.Contains($term)) "Missing page content: $term"
}
foreach ($term in '4.4.84','ARMv7','Debian 12','GLIBC_2.34','05c6:902d','usb0','Mate 30 Pro 5G','Mate 80','HarmonyOS NEXT','HarmonyOS 4.2','HiCar 14','HiCar 15','RTSP','静默刷新','3 步麦克风','白名单','第 3 台','wwan0','4005','ch=6 biz=19','4008','usb_connection: true','4006/4007','er6-ops','er6-usb-wired-ctl','er6-wired-service','er6-diag-bundle','er6-carplay-*','/data/hellocar/backups/v26-before-p1/') {
    Assert-Docs ($json.Contains($term)) "Missing data: $term"
}
Write-Output 'PASS 4 tabs, architecture, matrix, USB sequence, tools and rollback'
$m = [regex]::Match($js,'\[([\d, ]+)\]\.forEach\(\(length,tag\)')
Assert-Docs ($m.Success -and $js.Contains('field("HiCarNearbyHead",16,') -and $js.Contains('new Uint8Array(99)')) 'Missing sample layout'
$lengths = $m.Groups[1].Value.Split(',')
$total = 16
foreach ($n in $lengths) { $total += 2 + [int]$n }
Assert-Docs ($lengths.Count -eq 8 -and $total -eq 99) 'Invalid sample length'
Write-Output "PASS sample structure: 16 B + 8 TLVs = $total B (not wire validation)"
Write-Output "PASS Windows PowerShell $($PSVersionTable.PSVersion)"
