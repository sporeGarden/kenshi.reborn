# Arm vanilla Kenshi play loop — Meitou is TARGET only.
# Slots: gaia_nerve.dll + cortex (open models) + FootPrint world watch + optional organs.
#
# Usage (before / while launching Steam Kenshi):
#   .\telemetry\vanilla-play-arm.ps1
#   .\telemetry\vanilla-play-arm.ps1 -Cortex -Watch
#   .\telemetry\vanilla-play-arm.ps1 -Thinking
param(
  [switch]$Cortex,
  [switch]$Watch,
  [switch]$Thinking,
  [switch]$Organs,
  [switch]$LiveProfile
)
$ErrorActionPreference = 'Continue'
$Root = Split-Path $PSScriptRoot -Parent
$Gaia = 'N:\Gaia'
$NerveSrc = Join-Path $Gaia 'gardens\springs\ludoSpring\kenshi\gaia-nerve\target\release\gaia_nerve.dll'
$NerveDst = 'M:\SteamLibrary\steamapps\common\Kenshi\mods\GaiaMind\plugin\gaia_nerve.dll'
$LuaSrc = Join-Path $Gaia 'gardens\springs\ludoSpring\kenshi\GaiaMind\scripts\init\gaia_mind.lua'
$LuaDst = 'M:\SteamLibrary\steamapps\common\Kenshi\mods\GaiaMind\scripts\init\gaia_mind.lua'
$CortexPy = Join-Path $Gaia 'gardens\springs\ludoSpring\kenshi\kenshi_cortex.py'
$ThinkPy = Join-Path $Gaia 'gardens\springs\ludoSpring\kenshi\thinking_squads.py'
$LivePy = Join-Path $Gaia 'gardens\springs\ludoSpring\kenshi\orc_live_profile.py'
$py = 'C:\Users\mokke\AppData\Local\Programs\Python\Python312\python.exe'
if (-not (Test-Path $py)) { $py = 'python' }

Write-Host "◆ LAW: play = vanilla Kenshi · Meitou = TARGET (not this loop)"
Write-Host "◆ Slot = RE_Kenshi + KenshiLua + GaiaMind\plugin\gaia_nerve.dll :7741"

# Sync nerve DLL + Lua from Gaia nest
if (Test-Path $NerveSrc) {
  New-Item -ItemType Directory -Force -Path (Split-Path $NerveDst) | Out-Null
  Copy-Item -Force $NerveSrc $NerveDst
  Write-Host "  nerve DLL → $NerveDst ($((Get-Item $NerveDst).Length) B)"
} else {
  Write-Host "  WARN: build nerve first: cargo build --release -p gaia-nerve (in gaia-nerve/)"
  if (Test-Path $NerveDst) { Write-Host "  using existing $NerveDst" }
}
if (Test-Path $LuaSrc) {
  New-Item -ItemType Directory -Force -Path (Split-Path $LuaDst) | Out-Null
  Copy-Item -Force $LuaSrc $LuaDst
  Write-Host "  gaia_mind.lua synced"
}

# Prove mods.cfg includes GaiaMind + KenshiLua
$modsCfg = 'M:\SteamLibrary\steamapps\common\Kenshi\data\mods.cfg'
if (Test-Path $modsCfg) {
  $mc = Get-Content $modsCfg -Raw
  foreach ($need in @('KenshiLua.mod', 'GaiaMind.mod')) {
    if ($mc -notmatch [regex]::Escape($need)) {
      Write-Host "  WARN: $need missing from data\mods.cfg — enable in launcher"
    } else {
      Write-Host "  mods.cfg has $need"
    }
  }
}

# Open-model defaults (Polaris)
if (-not $env:KENSHI_OLLAMA) { $env:KENSHI_OLLAMA = 'http://127.0.0.1:11434' }
if (-not $env:KENSHI_MODEL_AGENT) { $env:KENSHI_MODEL_AGENT = 'hermes4:14b' }
if (-not $env:KENSHI_MODEL_FAST) { $env:KENSHI_MODEL_FAST = 'qwen3:8b' }
Write-Host "  ollama $($env:KENSHI_OLLAMA) · agent $($env:KENSHI_MODEL_AGENT) · fast $($env:KENSHI_MODEL_FAST)"

# Default: arm cortex + watch + live ORC profile when no flags
if (-not ($Cortex -or $Watch -or $Thinking -or $Organs -or $LiveProfile)) {
  $Cortex = $true
  $Watch = $true
  $LiveProfile = $true
}

if ($Organs) {
  Write-Host "`n◆ organs_assist"
  & $py (Join-Path $Root 'engine\sourDough\organs_assist.py')
}

if ($Watch) {
  Write-Host "`n◆ FootPrint kenshi-world watch"
  Start-Process -FilePath 'powershell' -ArgumentList @(
    '-NoProfile', '-ExecutionPolicy', 'Bypass',
    '-File', (Join-Path $PSScriptRoot 'play-watch.ps1')
  ) -WindowStyle Minimized
}

if ($Cortex) {
  Write-Host "`n◆ cortex (model generator → nerve DLL)"
  Start-Process -FilePath $py -ArgumentList @($CortexPy) -WorkingDirectory (Split-Path $CortexPy)
}

if ($Thinking) {
  Write-Host "`n◆ thinking_squads watch"
  Start-Process -FilePath $py -ArgumentList @($ThinkPy, 'watch') -WorkingDirectory (Split-Path $ThinkPy)
}

if ($LiveProfile) {
  Write-Host "`n◆ ORC live squad/locale profile"
  Start-Process -FilePath $py -ArgumentList @($LivePy) -WorkingDirectory (Split-Path $LivePy)
}

Write-Host @"

◆ READY
  1. Launch Steam Kenshi (vanilla Ogre / D3D11 — not MeitouClient)
  2. Confirm RE_Kenshi loads · GaiaMind nerve :7741
  3. Move squads through locales — live_profile.json stamps every ~3s
  4. Watch: telemetry\orc_live_profile.jsonl + data\planner\live.json
  5. After session: .\telemetry\play-absorb.ps1 -Title Kenshi -Evolve

  MeitouClient stays on Desktop\Meitou as the TARGET teacher for ORC —
  absorb patterns later; do not make it the daily play seat.
"@
