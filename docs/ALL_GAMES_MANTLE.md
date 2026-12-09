# All-games mantle · 2026-12-09

Kenshi was the **first proof**. The desk is now the **all-games mantle**.

## Lineage

| Seat | Repo / path | Job |
|------|-------------|-----|
| Science parent | `syntheticChemistry/ludoSpring` | Validated play science, shadow-cast doctrine |
| Living desk | `sporeGarden/kenshi.reborn` · `C:\Users\mokke\Desktop\KenshiReborn` | Engine, mods, telemetry, sourDough |
| Chair envelope | `C:\ProgramData\Gaia\gpu-game-profile.jsonl` | Live title joules (any Steam/exe) |

## Law

1. **Shadow cast** — GPU is the sun; displays absorb. RT is garnish.
2. **sourDough** — every title ferments into a profile (thermal, watts, VRAM, phases).
3. **Title-agnostic desk** — Kenshi planner spine generalizes: plates → light volumes → any world.
4. **Parent stays science** — do not shove engines into `ludoSpring`. Child absorbs games.
5. **Envelope owns joules** — GaiaGpuEnvelope + MACM; desk digests, does not fight ASUS for fun.

## Organs

| Organ | Path | Role |
|-------|------|------|
| Live ferment | `engine/sourDough/live_ferment.py` | Watch GPU shifts while Kevin plays |
| Digest | `engine/sourDough/digest.py` | Session → knowledge |
| **Absorb all** | `engine/sourDough/absorb_all_games.py` | `gpu-game-profile.jsonl` → per-title profiles |
| Game desk index | `telemetry/game-desk.json` | Living catalog of absorbed titles |
| Shadow cast | `engine/shadowCast/` | Paradigm code |
| Kenshi proof | `engine/kenshi-reborn/` | First mesh/world product |

## Evolve path

```
play any game
  → ProgramData\Gaia\gpu-game-profile.jsonl  (already writing)
  → absorb_all_games.py
  → telemetry/game-profiles/<Title>.json
  → telemetry/game-desk.json
  → (later) sourDough → shadowCast / engine learning
```

## Kenshi engine teachers (structure, not just joules)

| Teacher | Path / URL | Use |
|---------|------------|-----|
| Ogre (stock) | Kenshi install DLLs + `.mesh` | Scene graph + MeshSerializer + plugin ABI |
| MeitouClient | https://github.com/VlcekM/MeitouClient | Vulkan frame ideas / format docs (GPL — learn, don't paste) |
| ORC | `engine/kenshi-reborn/src/orc.rs` | Sovereign Rust+wgpu student |

Stamp: `python engine/sourDough/absorb_engine_targets.py` → `telemetry/engine-targets.json`  
Detail: `docs/ENGINE_TARGETS.md`

## First live culture (this chair)

- **Satisfactory** — active session under `shadow_invert` doctrine
- Prior culture: **S.T.A.L.K.E.R. 2** (SESSION-001)
- Next: library titles + MeitouClient / stock Kenshi play → same absorb path

## Remotes (cleaned 2026-12-09)

- Parent forge URL no longer embeds credentials; GitHub SSOT
- This tree `origin` → `https://github.com/sporeGarden/kenshi.reborn.git`
