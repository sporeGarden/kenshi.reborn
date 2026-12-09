# Play → absorb · vanilla Kenshi seat · 2026-12-09

## Law (chair)

| Seat | Role |
|------|------|
| **Vanilla Kenshi** (Steam · Ogre · RE_Kenshi · KenshiLua · **GaiaMind DLL**) | **PLAY LOOP** — daily culture |
| **Direct3D 11** | **Only** launcher *Rendering system* — real frames |
| **ORC** | **MOD seat** = `GaiaMind.mod` + `gaia_nerve.dll` (not the dropdown). See `docs/ORC_SEAT.md` |
| **MeitouClient** | **TARGET** — Vulkan teacher / format docs (GPL — learn, don’t paste). Not the play vehicle. |
| **ORC desk** (`kenshi-reborn`) | Student wgpu engine — eats Ogre ABI + Meitou patterns over time |

Slot path into the game:

```text
kenshi_x64 → RE_Kenshi → KenshiLua → GaiaMind/gaia_mind.lua
         → gaia_nerve.dll (:7741)
         → kenshi_cortex.py (open Ollama models) → dialogue back in
```

**Model generator** = cortex / thinking_squads (open tags only — `hermes4:14b` · `qwen3:8b`).  
No `gaia-tissue-*` (melted). FootPrint + sourDough watch ride beside the same session.

## What you do

1. Arm the slot (syncs DLL + starts cortex + world watch):

```powershell
cd C:\Users\mokke\Desktop\KenshiReborn
.\telemetry\vanilla-play-arm.ps1
# optional: -Thinking -Organs
```

2. **Launch Steam Kenshi** (vanilla). Play a real session.
3. When done:

```powershell
.\telemetry\play-absorb.ps1 -Title Kenshi -Evolve
```

Envelope already writes `C:\ProgramData\Gaia\gpu-game-profile.jsonl`.

## What Gaia does

| Step | Tool |
|------|------|
| Nerve | `gaia_nerve.dll` inside GaiaMind mod |
| Lines | `kenshi_cortex.py` · `thinking_squads.py` |
| Teachers stamp | `absorb_engine_targets.py` → `engine-targets.json` (Meitou path still scanned as target) |
| Joules | `absorb-now.ps1` → `game-desk.json` |
| World plate | `play-watch.ps1` → FootPrint `kenshi-world` |
| Live ORC feed | `orc_live_profile.py` ← squad/locale every ~3s (`live_profile.json`) |

## Engine smoke (optional · ORC desk, not play)

```powershell
cargo run --release --manifest-path engine\kenshi-reborn\Cargo.toml -- --orc
cargo run --release --manifest-path engine\kenshi-reborn\Cargo.toml -- --desk
```

## FootPrint while you play

| Face | URL |
|------|-----|
| Snowglobe + model + FP | http://127.0.0.1:3847/static/kenshi-reborn-live.html |
| FootPrint · Ganymede | LAN tip / `?view=…` as armed |

**Law:** Kenshi.Reborn GIS seat = **Ganymede**; vanilla exe = the body you play.
