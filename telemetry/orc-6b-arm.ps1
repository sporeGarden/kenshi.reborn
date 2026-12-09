# Wave 6b-safe — opt-in dual ORC seat with slot hit map.
# PLAY default stays Direct3D 11. Close Kenshi before arming.
#
#   .\telemetry\orc-6b-arm.ps1          # install DLL + enable plugin (cfg stays D3D11)
#   .\telemetry\orc-6b-arm.ps1 -Park    # disable plugin again (vanilla-only)
param(
  [switch]$Park
)
$ErrorActionPreference = 'Stop'
$Kenshi = 'M:\SteamLibrary\steamapps\common\Kenshi'
$Plugins = Join-Path $Kenshi 'Plugins_x64.cfg'
$DllName = 'RenderSystem_Vulkan_x64.dll'
$Dll = Join-Path $Kenshi $DllName
$Built = 'C:\Users\mokke\Desktop\KenshiReborn\engine\kenshi-bridge\target\release\RenderSystem_Vulkan_x64.dll'
$Parked = Join-Path $Kenshi ($DllName + '.orc-parked')
$Ready = Join-Path $Kenshi ($DllName + '.orc-6b-ready')

$alive = Get-Process kenshi_x64,kenshi -ErrorAction SilentlyContinue
if ($alive) {
  Write-Host "STOP: Kenshi is running (pid $($alive.Id -join ',')). Exit game first."
  exit 1
}

if ($Park) {
  if (Test-Path $Dll) {
    Copy-Item -Force $Dll $Parked
    Remove-Item -Force $Dll
    Write-Host "parked → $Parked"
  }
  $cfg = Get-Content $Plugins -Raw
  $cfg2 = ($cfg -split "`r?`n" | Where-Object { $_ -notmatch 'RenderSystem_Vulkan' }) -join "`r`n"
  if ($cfg2 -notmatch 'ORC RenderSystem DISABLED') {
    $cfg2 = $cfg2 -replace '(# Defines plugins to load)', "`$1`r`n# Gaia: ORC RenderSystem DISABLED (6b parked)."
  }
  Set-Content -Path $Plugins -Value $cfg2 -Encoding ASCII
  Write-Host "Plugins_x64.cfg: Vulkan/ORC line removed. Play = D3D11 only."
  exit 0
}

if (-not (Test-Path $Built)) {
  Write-Host "Building bridge…"
  cargo build --release --manifest-path (Join-Path (Split-Path $PSScriptRoot -Parent) 'engine\kenshi-bridge\Cargo.toml')
}
if (-not (Test-Path $Built)) {
  Write-Host "ERROR: missing $Built"
  exit 1
}

Copy-Item -Force $Built $Ready
Copy-Item -Force $Built $Dll
Write-Host "installed $($Dll) ($((Get-Item $Dll).Length) B) from bridge release (6b+bit2)"

$cfg = Get-Content $Plugins -Raw
if ($cfg -notmatch 'Plugin=RenderSystem_Vulkan_x64') {
  # Insert AFTER Direct3D11 so teacher exists before dllStartPlugin
  $lines = $cfg -split "`r?`n"
  $out = New-Object System.Collections.Generic.List[string]
  $added = $false
  foreach ($line in $lines) {
    $out.Add($line) | Out-Null
    if (-not $added -and $line -match 'Plugin=RenderSystem_Direct3D11') {
      $out.Add('Plugin=RenderSystem_Vulkan_x64') | Out-Null
      $added = $true
    }
  }
  if (-not $added) { $out.Add('Plugin=RenderSystem_Vulkan_x64') | Out-Null }
  Set-Content -Path $Plugins -Value ($out -join "`r`n") -Encoding ASCII
  Write-Host "Plugins_x64.cfg: added Plugin=RenderSystem_Vulkan_x64 (after D3D11)"
} else {
  Write-Host "Plugins_x64.cfg: Vulkan/ORC already listed"
}

# Keep play on D3D11
$kenshiCfg = Join-Path $Kenshi 'kenshi.cfg'
if (Test-Path $kenshiCfg) {
  $kc = Get-Content $kenshiCfg -Raw
  if ($kc -match 'Render System=ORC') {
    $kc = $kc -replace 'Render System=ORC \(Gaia\)', 'Render System=Direct3D11 Rendering Subsystem'
    Set-Content -Path $kenshiCfg -Value $kc -NoNewline -Encoding ASCII
    Write-Host "kenshi.cfg forced back to Direct3D11 for play"
  }
}

Write-Host @"

◆ 6b ARMED (opt-in)
  1. Launch Kenshi — Rendering system still Direct3D 11 for play
  2. Dropdown may list ORC (Gaia) — leave D3D11 selected for daily play
  3. One experiment: select ORC (Gaia) → short session → quit
  4. Read: $Kenshi\orc_slot_hits.json + kenshi_reborn.log
  5. Park again: .\telemetry\orc-6b-arm.ps1 -Park

  Live squad profile (orthogonal): .\telemetry\vanilla-play-arm.ps1
"@
