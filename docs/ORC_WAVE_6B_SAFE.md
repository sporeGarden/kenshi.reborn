# Wave 6b-safe · ORC-only slot hit map · 2026-12-09

**Piece 1 of remaining ORC backend gaps.**

## What landed

Bridge **v0.9.5**:
- Dual seat unchanged (D3D11 virgin + ORC proxy)
- Hit counters on **ORC tramps only** (never wrap D3D11 vtable)
- Shallow clone of teacher object body into ORC (gap: empty zeros)
- Flush → `orc_slot_hits.json` every 5s + on stop

## Arm (Kenshi must be closed)

```powershell
cd C:\Users\mokke\Desktop\KenshiReborn
.\telemetry\orc-6b-arm.ps1
# play on Direct3D 11; optional one ORC experiment session
# quit → read M:\SteamLibrary\steamapps\common\Kenshi\orc_slot_hits.json
.\telemetry\orc-6b-arm.ps1 -Park
```

Staged without arming: `RenderSystem_Vulkan_x64.dll.orc-6b-ready`

## Next bits (after hits exist)

2. Config map ownership from hottest launcher slots  
3. Window / `_initialise`  
4. Managers  
5. Weld desk wgpu  
6. Cutover  

Live squad locale profile stays orthogonal (`vanilla-play-arm.ps1`).
