# Engine teachers · Ogre + Meitou → ORC

**Law:** Learn from both. Paste from neither when license forbids. ORC stays sovereign.

**Play seat (2026-12-09):** **vanilla Kenshi** + `gaia_nerve.dll` (GaiaMind).  
**MeitouClient = TARGET** (study / ORC destination) — not the daily play loop. See `docs/PLAY.md` · `telemetry/vanilla-play-arm.ps1`.

| Teacher | What it is | What we take |
|---------|------------|--------------|
| **Ogre** | Stock Kenshi (OgreMain + D3D11/Vulkan plugins, MeshSerializer) | Scene graph shape, `.mesh` chunks, Plugins.cfg ABI · **live play body** |
| **MeitouClient** | [VlcekM/MeitouClient](https://github.com/VlcekM/MeitouClient) — C#/.NET Vulkan reimplementation (GPL-3) | Frame-loop ideas, eye-relative origin, resource-layer vocabulary, format research docs · **TARGET only** |
| **ORC** | This tree — Rust + wgpu | SceneManager → DrawList (Phase 4) → wgpu (Phase 5) |
| **Nerve** | `gaia_nerve.dll` via RE_Kenshi + KenshiLua | In-process TCP `:7741` — slots cortex / model gen / organs into vanilla |

Site: [meitou.kenshi.wiki](https://meitou.kenshi.wiki/) · Releases: GitHub `VlcekM/MeitouClient`

## Boundary

- MeitouClient is **GPL-3**. Read their docs. Evolve ORC. **Do not** copy their sources into `kenshi-reborn`.
- Gaia’s older garden note `gardens/spore/meitou` is *our* Meitou-grade naming for KenshiReborn — not VlcekM’s binary. Dual meaning is fine; be explicit in stamps.
- Daily culture = Steam Kenshi. Meitou sessions are optional teacher drinks, not the default arm.

## Absorb

```powershell
cd C:\Users\mokke\Desktop\KenshiReborn
python engine\sourDough\absorb_engine_targets.py
cargo run --release --manifest-path engine\kenshi-reborn\Cargo.toml -- --orc
```

Outputs: `telemetry/engine-targets.json`, `telemetry/engine-lessons/*.md`, `telemetry/orc-phase4.json`

## Play → mantle

```powershell
cd C:\Users\mokke\Desktop\KenshiReborn
.\telemetry\play-absorb.ps1 -Evolve
```

Vanilla Kenshi sessions land in `gpu-game-profile.jsonl` → desk.  
MeitouClient optional teacher sessions also stamp if Kevin runs them.  
Engine structure → `engine-targets` · joules → `game-desk` · detail → `docs/PLAY.md`.
