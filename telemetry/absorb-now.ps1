# Absorb live Gaia GPU profiles into the all-games desk (sourDough).
# Pass -Evolve to masticate via local tongue after absorb.
param(
  [switch]$Evolve,
  [string]$Title = ''
)
$ErrorActionPreference = 'Stop'
$py = 'C:\Users\mokke\AppData\Local\Programs\Python\Python312\python.exe'
$assist = Join-Path $PSScriptRoot '..\engine\sourDough\organs_assist.py'
& $py $assist | Out-Null
$script = Join-Path $PSScriptRoot '..\engine\sourDough\absorb_all_games.py'
$extra = @()
if ($Evolve) { $extra += '--evolve' }
if ($Title) { $extra += @('--title', $Title) }
& $py $script @extra @args
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Get-Content (Join-Path $PSScriptRoot 'game-desk.json') -Raw
