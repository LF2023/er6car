[CmdletBinding()]
param(
    [ipaddress]$CarIp='192.168.3.50',
    [ValidateRange(1,65535)][int]$Port=4445,
    [string]$OutFile
)
$ErrorActionPreference='Stop'
$query=@'
(
base=/data/hellocar
for unit in hellocar-daily weston bt; do
    printf '%s.service=' "$unit"
    systemctl is-active "$unit.service"
done
if [ -S /run/hellocar/media.sock ]; then echo media.sock=present; else echo media.sock=missing; fi
sha256sum "$base/hellocar" "$base/hicar-consumer"
for name in hellocar hicar-consumer; do
    if [ -s "$base/backups/v26-before-p1/$name" ]; then
        echo "v26-before-p1/$name=present"
    else
        echo "v26-before-p1/$name=missing"
    fi
done
for name in consumer hellocar; do
    log=
    for f in "$base/$name.log" "$base/logs/$name.log" "$base/log/$name.log" "/run/hellocar/$name.log" "/var/log/hellocar/$name.log" "/tmp/$name.log"; do
        [ -f "$f" ] && [ -r "$f" ] || continue
        if [ -z "$log" ] || [ "$f" -nt "$log" ]; then log=$f; fi
    done
    if [ -z "$log" ]; then echo "$name.log=unavailable"; continue; fi
    echo "log=$log"
    if [ "$name" = consumer ]; then
        awk '/XRUN/{x++} /pipeline_blocked_restart/{r++}
             /started audio/{a=$0} /buffer_size/{b=$0}
             END{print "XRUN=" x+0, "pipeline_blocked_restart=" r+0
                 print (a?a:"started audio=unavailable")
                 print (b?b:"buffer_size=unavailable")}' "$log"
    else
        awk '/bridge_stats/{line=$0}
             END{split("mix_late audio_streams audio_lost video_gaps rejected peer_generation",keys," ")
                 printf "bridge_stats"
                 for(i=1;i<=6;i++){
                     k=keys[i]; v="unavailable"
                     if(match(line,"(^|[^a-zA-Z0-9_])" k "[\" :=\t]+-?[0-9]+")){
                         v=substr(line,RSTART,RLENGTH); sub(/^.*[ :=\t]/,"",v)
                     }
                     printf " %s=%s",k,v
                 }
                 print ""}' "$log"
    fi
done
for d in /sys/class/backlight/*; do
    if [ ! -d "$d" ]; then echo backlight=unavailable; break; fi
    for f in "$d/brightness" "$d/max_brightness" "$d/actual_brightness"; do
        if value=$(cat "$f" 2>/dev/null); then echo "$f=$value"; else echo "$f=unreadable"; fi
    done
done
peers="$base/state/trusted_peers"
count=0
if [ -f "$peers" ]; then
    count=$(awk 'END {print NR+0}' "$peers" 2>/dev/null) || count=unavailable
elif [ -e "$peers" ]; then count=unavailable; fi
echo "TRUSTED_PEERS_COUNT=$count"
if [ -e /sys/class/net/wwan0 ]; then echo wwan0=present; else echo wwan0=missing; fi
for control in 'Asp Arkamys-Type' 'Asp Primary-Balance' 'Asp Primary-Fader'; do
    amixer -c 0 cget "name='$control'" 2>/dev/null ||
        amixer -c 0 sget "$control" 2>/dev/null ||
        { [ "$control" != 'Asp Arkamys-Type' ] && amixer -c 0 sget "${control#Asp Primary-}" 2>/dev/null; } ||
        echo "$control=unavailable"
done
) 2>&1
'@
$raw=& "$PSScriptRoot\Invoke-Er6Shell.ps1" -CarIp $CarIp -Port $Port -Script $query
$safe=$raw -replace '(?im)^.*(?:serial|vin|\u8f66\u67b6\u53f7|\u5e8f\u5217\u53f7|\bS/?N\b|(?<![a-z0-9])[a-hj-npr-z0-9]{17}(?![a-z0-9])).*$', '[REDACTED]'
$safe=$safe -replace '(?i)(?:[0-9a-f]{2}[:-]){5}[0-9a-f]{2}|(?:[0-9a-f]{4}\.){2}[0-9a-f]{4}|(?<![0-9a-f])[0-9a-f]{12}(?![0-9a-f])', '[MAC]'
if ($OutFile) { Set-Content -LiteralPath $OutFile -Value $safe -Encoding UTF8 }
$safe
