# Masticate absorbed game profiles through local Gaia tongue → evolutions/
$ErrorActionPreference = 'Stop'
$py = 'C:\Users\mokke\AppData\Local\Programs\Python\Python312\python.exe'
& $py (Join-Path $PSScriptRoot '..\engine\sourDough\evolve_game_desk.py') @args
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Get-ChildItem (Join-Path $PSScriptRoot 'evolutions') -Filter *.md | Select-Object Name, LastWriteTime
