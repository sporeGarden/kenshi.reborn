# ORC ← Ogre wave redox · 2026-12-09

## Law (chair)

**ORC is the face.** **Ogre/D3D11 does everything we do not have yet.**  
Each play session teaches us which RenderSystem slots fire. We **redox those INTO ORC** in waves (desk `orc.rs` wgpu is the sink). Meitou stays TARGET for Vulkan patterns — learn, don’t paste.

```text
Kenshi → ORC (Gaia) seat
       → Ogre D3D11 guts (today)
       → slot hits logged
       → hottest ABI → next ORC wave
```

## Proven

| Step | Result |
|---|---|
| 0.9.1 ingest | Single dropdown **ORC (Gaia)** · `kenshi.cfg` = `Render System=ORC (Gaia)` |
| 0.9.2 observe | **CRASHED play** (in-place vtable wrap) — parked |
| **0.9.3 stable** | Ingest face only · **no** vtable wrap · play again |

## Waves

| Wave | Name | Job |
|---|---|---|
| **6a** ✅ | Face | Ingest D3D11 labels → one ORC row |
| **6b** | Map | Slot hit map — **safer** hook (not full vtable wrap); after stable play |
| **6c** | Window | Own/adopt HWND · `_initialise` / createWindow redox |
| **6d** | Managers | HardwareBuffer / Texture / GpuProgram → ORC factories |
| **6e** | Draw | Phase 4 DrawList → Phase 5 wgpu on ORC swapchain |
| **6f** | Cutover | Drop D3D11 frame path · Ogre fallback only |

## Play loop (culture)

1. Launcher: **ORC (Gaia)** selected (already in your cfg).  
2. Play a real session.  
3. Quit → read:
   - `M:\SteamLibrary\steamapps\common\Kenshi\kenshi_reborn.log`
   - `M:\SteamLibrary\steamapps\common\Kenshi\orc_slot_hits.json`
4. Next coding wave = implement the hottest slots inside ORC.

## GaiaMind

MOD nerve stays for cortex / squads — orthogonal to the GPU redox path.
