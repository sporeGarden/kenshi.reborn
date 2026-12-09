# ORC dual seat · diagnose vanilla · 2026-12-09

## Why we crashed

Ingest (0.9.1–0.9.3) **rewrote D3D11’s static name strings** and left `kenshi.cfg` on `Render System=ORC (Gaia)`. That killed play. Observe wrap (0.9.2) also killed play.

## Law now (v0.9.4)

| Choice | What it is |
|---|---|
| **Direct3D 11** | Untouched vanilla — **spot-check / play baseline** |
| **ORC (Gaia)** | Separate RS object · owned name · **proxies to D3D11** · experiment |

**Never patch D3D11 module memory for the face.**

## What you do

1. Open launcher → *Rendering system*  
2. Pick **Direct3D 11** → Save → OK → confirm vanilla lives  
3. Later: pick **ORC (Gaia)** only when diagnosing the proxy path  
4. Log: `kenshi_reborn.log` should list both names under `list[0]` / `list[1]`

Note: Kenshi UI sometimes paints a short “Direct3D 11” label even for ORC; trust the log / `kenshi.cfg` section name after Save. Ogre’s real names are in the log.
