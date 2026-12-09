# Watch Meitou/Kenshi play → sip absorb + refresh Kenshi world plate for FootPrint.
# Usage: .\telemetry\play-watch.ps1
#        .\telemetry\play-watch.ps1 -IntervalSec 90
param(
  [int]$IntervalSec = 120,
  [switch]$Once
)
$ErrorActionPreference = 'Continue'
$Root = Split-Path $PSScriptRoot -Parent
$py = 'C:\Users\mokke\AppData\Local\Programs\Python\Python312\python.exe'
if (-not (Test-Path $py)) { $py = 'python' }
$wire = Join-Path $Root 'engine\sourDough\wire_kenshi_world_map.py'
$organs = Join-Path $Root 'engine\sourDough\organs_assist.py'
$log = Join-Path $PSScriptRoot 'play-watch.log'

function Write-Watch([string]$msg) {
  $line = "[{0}] {1}" -f (Get-Date -Format 'HH:mm:ss'), $msg
  Add-Content -Path $log -Value $line
  Write-Host $line
}

function Invoke-Sip {
  $meitou = Get-Process MeitouClient -ErrorAction SilentlyContinue
  $kenshi = Get-Process kenshi_x64,kenshi -ErrorAction SilentlyContinue
  $alive = @($meitou) + @($kenshi)
  $names = ($alive | Select-Object -ExpandProperty ProcessName -Unique) -join ','
  if (-not $names) { $names = 'none' }

  Write-Watch "pulse games=$names"

  & $py $wire 2>&1 | Out-String | ForEach-Object { if ($_) { Write-Watch ("wire " + $_.Trim().Split("`n")[0]) } }

  $liveProf = Join-Path $env:LOCALAPPDATA 'Gaia\kenshi\live_profile.json'
  if (Test-Path $liveProf) {
    try {
      $lp = Get-Content $liveProf -Raw | ConvertFrom-Json
      $here = @($lp.here) -join ','
      Write-Watch ("live locale=$($lp.locale) town=$($lp.town) squad=$($lp.squad.Count) here=$here")
    } catch {
      Write-Watch 'live_profile.json present but unreadable'
    }
  }

  if ($alive) {
    & $py $organs 2>&1 | Out-Null
    $envelope = 'C:\ProgramData\Gaia\gpu-game-profile.jsonl'
    if (Test-Path $envelope) {
      $tail = Get-Content $envelope -Tail 1
      Write-Watch ("gpu " + $tail.Substring(0, [Math]::Min(160, $tail.Length)))
    }
    $orcLive = Join-Path $PSScriptRoot 'orc_live_profile.jsonl'
    if (Test-Path $orcLive) {
      $ot = Get-Content $orcLive -Tail 1
      Write-Watch ("orc " + $ot.Substring(0, [Math]::Min(160, $ot.Length)))
    }
  } else {
    Write-Watch 'no Meitou/Kenshi process — still refreshing world plate'
  }
}

Write-Watch "play-watch start interval=${IntervalSec}s"
do {
  Invoke-Sip
  if ($Once) { break }
  Start-Sleep -Seconds $IntervalSec
} while ($true)
