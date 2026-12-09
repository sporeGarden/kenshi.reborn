# ORC seat · Phase 6a proxy · 2026-12-09

## Two seats

| Seat | Role |
|---|---|
| **GaiaMind.mod** + nerve | Play culture / cortex (keep) |
| **ORC RenderSystem** (`RenderSystem_Vulkan_x64.dll` **v0.9.1**) | **Ingest** D3D11 → one dropdown row labeled ORC |

## What's missing for fully native ORC draw

See `docs/REAL_ORC_RENDERSYSTEM.md`.

**Have:** mesh eat · Phase 4 DrawList · Phase 5 wgpu (desk) · dllStart · **Phase 6a proxy**.  
**Need next:** 6b window/slot map · 6c wgpu behind proxy · managers · Meitou study.

## Prove 6a / ingest 0.9.1

1. Steam → Kenshi config (fully quit first)  
2. *Rendering system* should show **one** row: **ORC (Gaia)** (D3D11 guts, ORC face)  
3. Select it → OK → play  
4. Log: `kenshi_reborn.log` → `INGEST` · `Renderers (should be 1)` · ascii patch hits

If launcher dies: remove `Plugin=RenderSystem_Vulkan_x64` from `Plugins_x64.cfg`.
