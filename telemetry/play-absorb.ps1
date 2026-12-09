# After Kevin plays stock Kenshi (Ogre) and/or MeitouClient — absorb → desk → optional evolve.
# Usage:
#   .\telemetry\play-absorb.ps1
#   .\telemetry\play-absorb.ps1 -Evolve
#   .\telemetry\play-absorb.ps1 -Title Kenshi
#   .\telemetry\play-absorb.ps1 -Title MeitouClient -Evolve
param(
  [switch]$Evolve,
  [string]$Title = ''
)
$ErrorActionPreference = 'Stop'
$Root = Split-Path $PSScriptRoot -Parent
$py = 'C:\Users\mokke\AppData\Local\Programs\Python\Python312\python.exe'
if (-not (Test-Path $py)) { $py = 'python' }

Write-Host "◆ ENGINE TEACHERS"
& $py (Join-Path $Root 'engine\sourDough\absorb_engine_targets.py')
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "`n◆ ALL-GAMES MANTLE"
$absorb = Join-Path $Root 'telemetry\absorb-now.ps1'
$args = @()
if ($Evolve) { $args += '-Evolve' }
if ($Title) { $args += @('-Title', $Title) }
& $absorb @args
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "`n◆ DESK"
$desk = Join-Path $Root 'telemetry\game-desk.json'
if (Test-Path $desk) {
  Get-Content $desk -Raw
} else {
  Write-Host "no game-desk.json yet — play a session first (envelope writes ProgramData\Gaia\gpu-game-profile.jsonl)"
}

Write-Host "`n◆ ORC tip: cargo run --release --manifest-path engine\kenshi-reborn\Cargo.toml -- --desk"
Write-Host "  Play stock Kenshi + MeitouClient. Then re-run this script."
