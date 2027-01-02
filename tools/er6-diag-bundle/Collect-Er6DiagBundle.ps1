# SPDX-License-Identifier: MIT
[CmdletBinding()]
param(
    [ipaddress]$CarIp = '192.168.3.50',
    [ValidateRange(1,65535)][int]$Port = 4445,
    [ValidateRange(1,86400)][int]$TimeoutSec = 30,
    [string]$OutFile
)

# Common subset of POSIX ERE and .NET regex. Expand repeats for older awk.
function Get-Er6SensitivePattern {
    $pair = '[0-9a-f][0-9a-f]'
    $mac = ($pair + '[:_ .-]') * 5 + $pair
    $dot = ($pair + $pair + '[.]') * 2 + $pair + $pair
    $compact = $pair * 6
    $vin = '(^|[^a-z0-9])' + ('[a-z0-9]' * 17) + '([^a-z0-9]|$)'
    $pin = ('[0-9]' * 6)
    $fields = 'serial[ _-]*number|pass[ _-]*(phrase|word|wd|code)|psk|pwd|key|(^|[^a-z])pass([^a-z]|$)|wi[ _-]*fi.*(pass|:.*p:)'
    return "$fields|$mac|$dot|$compact|$vin|$pin"
}

function Sanitize-Er6DiagText {
    param([Parameter(Mandatory)][AllowEmptyString()][string]$Text)
    $pattern = Get-Er6SensitivePattern
    $lines = $Text -split '\r?\n'
    for ($i=0; $i -lt $lines.Length; $i++) {
        $line = $lines[$i]
        if ($line -cmatch '^sha256 (live|backup)/(hellocar|hicar-consumer)=[a-f0-9]{64}$') { continue }
        if ($line.ToLowerInvariant() -cmatch $pattern -or $line -match '[\x00-\x08\x0b-\x1f\x7f]') {
            $lines[$i] = '[REDACTED]'
        }
    }
    return $lines -join [Environment]::NewLine
}

function Get-Er6DiagQuery {
    $query = @'
(
export LC_ALL=C
base=/data/hellocar
backup=$base/backups/v26-before-p1
printf 'hellocar-daily.service='
active=$(systemctl is-active hellocar-daily.service)
echo "${active:-unavailable}"
if [ -d "$backup" ]; then echo v26-before-p1=present; else echo v26-before-p1=missing; fi
digest() {
    if [ -f "$1" ] && sum=$(sha256sum < "$1"); then
        printf '%s' "${sum%% *}"
    else
        printf unavailable
    fi
}
for name in hellocar hicar-consumer; do
    live=$(digest "$base/$name")
    saved=$(digest "$backup/$name")
    echo "sha256 live/$name=$live"
    echo "sha256 backup/$name=$saved"
    if [ ! -f "$backup/$name" ]; then result=missing
    elif [ "$saved" = unavailable ] || [ "$live" = unavailable ]; then result=unavailable
    elif [ "$live" = "$saved" ]; then result=match
    else result=different
    fi
    echo "v26-before-p1/$name=$result"
done
peers=$base/state/trusted_peers
count=missing
if [ -f "$peers" ]; then
    count=$(awk 'END {print NR+0}' < "$peers") || count=unavailable
fi
echo "trusted_peers_count=$count"
for net in /sys/class/net/*; do
    [ -d "$net" ] && printf 'interface=%s\n' "${net##*/}"
done
state=missing
if [ -d /sys/class/net/wwan0 ]; then
    state=$(cat /sys/class/net/wwan0/operstate) || state=unavailable
fi
echo "wwan0=$state"
for control in 'Asp Primary-Balance' 'Asp Primary-Fader' 'Asp Arkamys-Type'; do
    echo "[$control]"
    amixer -c 0 cget "name='$control'" || echo unavailable
done
log=$base/logs/hellocar.log
echo "[hellocar.log]"
awk '/bridge_stats/ {b[nb++ % 10]=$0; next}
     {a[na++ % 120]=$0}
     END {
         for(i=na>120?na-120:0;i<na;i++) print a[i%120]
         print "[bridge_stats]"
         for(i=nb>10?nb-10:0;i<nb;i++) print b[i%10]
     }' "$log" || echo unavailable
echo "[consumer.log]"
tail -n 60 "$base/logs/consumer.log" || echo unavailable
printf '\n[session.log]\n'
tail -n 30 "$base/logs/session.log" || echo unavailable
) 2>/dev/null | LC_ALL=C awk '
/^sha256 (live|backup)\/(hellocar|hicar-consumer)=[a-f0-9]+$/ {
    split($0,d,"="); if(length(d[2])==64) {print; next}
}
{sub(/\r$/, ""); check=$0; gsub(/\t/," ",check)}
tolower(check) ~ /__PATTERN__/ || check ~ /[[:cntrl:]]/ {print "[REDACTED]"; next}
{print}
' 2>/dev/null && echo ER6_DIAG_COMPLETE
'@
    return $query.Replace('__PATTERN__',(Get-Er6SensitivePattern)).Replace("`r",'')
}

if ($MyInvocation.InvocationName -eq '.') { return }
$ErrorActionPreference = 'Stop'
$temp = Join-Path $PSScriptRoot ("query-" + [guid]::NewGuid().ToString('N') + '.sh')
try {
    $utf8 = [Text.UTF8Encoding]::new($false)
    [IO.File]::WriteAllText($temp,(Get-Er6DiagQuery),$utf8)
    $raw = & "$PSScriptRoot\..\er6-ops\Invoke-Er6Shell.ps1" -ScriptPath $temp -CarIp $CarIp -Port $Port -TimeoutSec $TimeoutSec
    if ($raw -cnotmatch '(?m)^ER6_DIAG_COMPLETE\z') { throw 'Incomplete diagnostic response' }
    $safe = Sanitize-Er6DiagText ($raw -creplace '(?:\r?\n)?ER6_DIAG_COMPLETE\z','')
    if ($OutFile) {
        [IO.File]::WriteAllText($ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OutFile),$safe,$utf8)
    } else { $safe }
} finally {
    if (Test-Path -LiteralPath $temp) { Remove-Item -LiteralPath $temp -Force }
}
