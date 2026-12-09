#!/usr/bin/env python3
"""Absorb ALL titles from Gaia GPU envelope into the game desk.

Reads C:\\ProgramData\\Gaia\\gpu-game-profile.jsonl (title-agnostic).
Writes per-title profiles + telemetry/game-desk.json.

Usage:
  python absorb_all_games.py
  python absorb_all_games.py --jsonl PATH
"""
from __future__ import annotations

import argparse
import json
import statistics
from collections import defaultdict
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_JSONL = Path(r"C:\ProgramData\Gaia\gpu-game-profile.jsonl")
OUT_DIR = ROOT / "telemetry" / "game-profiles"
DESK = ROOT / "telemetry" / "game-desk.json"


def _num(d: dict, *keys: str, default: float = 0.0) -> float:
    for k in keys:
        if k in d and d[k] is not None:
            try:
                return float(d[k])
            except (TypeError, ValueError):
                continue
    return default


def load_jsonl(path: Path) -> list[dict]:
    rows: list[dict] = []
    if not path.exists():
        return rows
    with path.open(encoding="utf-8", errors="ignore") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            try:
                rows.append(json.loads(line))
            except json.JSONDecodeError:
                continue
    return rows


def title_of(row: dict) -> str:
    g = (row.get("game") or row.get("title") or "").strip()
    if not g or g.lower() in ("", "none", "unknown"):
        mode = str(row.get("mode") or "")
        if mode in ("idle_sip", "cruise", "") and _num(row, "util_gpu", "util_pct") < 15:
            return "_idle"
        return "_unnamed"
    return g


def digest_title(name: str, samples: list[dict]) -> dict:
    temps = [_num(s, "temp_c") for s in samples]
    watts = [_num(s, "watts", "power_w", "power") for s in samples]
    utils = [_num(s, "util_gpu", "util_pct", "gpu_pct") for s in samples]
    fans = [_num(s, "fan_pct") for s in samples]
    clocks = [_num(s, "clock_mhz", "clock_core_mhz") for s in samples]
    qpws = [_num(s, "qpw") for s in samples if _num(s, "qpw") > 0]
    modes = [str(s.get("mode") or "") for s in samples]
    doctrine = next((str(s.get("doctrine")) for s in samples if s.get("doctrine")), "shadow_invert")

    def avg(xs: list[float]) -> float:
        return round(statistics.mean(xs), 2) if xs else 0.0

    phases = {"idle": 0, "cruise": 0, "sustain": 0, "burst": 0, "other": 0}
    for m in modes:
        if m in phases:
            phases[m] += 1
        else:
            phases["other"] += 1

    return {
        "title": name,
        "samples": len(samples),
        "doctrine": doctrine,
        "thermal": {
            "avg_c": avg(temps),
            "peak_c": round(max(temps), 1) if temps else 0,
            "min_c": round(min(temps), 1) if temps else 0,
        },
        "power": {
            "avg_w": avg(watts),
            "peak_w": round(max(watts), 1) if watts else 0,
            "min_w": round(min(watts), 1) if watts else 0,
        },
        "gpu": {
            "avg_util_pct": avg(utils),
            "peak_util_pct": round(max(utils), 1) if utils else 0,
            "avg_clock_mhz": avg(clocks),
        },
        "fan": {"avg_pct": avg(fans), "peak_pct": round(max(fans), 1) if fans else 0},
        "efficiency": {
            "avg_qpw": avg(qpws),
            "note": "qpw = quality-per-watt proxy from envelope",
        },
        "mode_hist": phases,
        "updated": datetime.now(timezone.utc).isoformat(),
        "source": "ProgramData/Gaia/gpu-game-profile.jsonl",
    }


def main() -> int:
    ap = argparse.ArgumentParser(description="Absorb all game GPU profiles into the desk")
    ap.add_argument("--jsonl", type=Path, default=DEFAULT_JSONL)
    ap.add_argument(
        "--evolve",
        action="store_true",
        help="After absorb, run evolve_game_desk.py (local tissue mastication)",
    )
    ap.add_argument(
        "--title",
        help="When used with --evolve, only evolve this title",
    )
    args = ap.parse_args()

    rows = load_jsonl(args.jsonl)
    by: dict[str, list[dict]] = defaultdict(list)
    for r in rows:
        by[title_of(r)].append(r)

    OUT_DIR.mkdir(parents=True, exist_ok=True)
    catalog = []
    for name, samples in sorted(by.items(), key=lambda kv: (-len(kv[1]), kv[0])):
        if name.startswith("_") and name != "_idle":
            continue
        dig = digest_title(name, samples)
        slug = "".join(ch if ch.isalnum() or ch in "-_" else "_" for ch in name)
        out = OUT_DIR / f"{slug}.json"
        out.write_text(json.dumps(dig, indent=2), encoding="utf-8")
        catalog.append(
            {
                "title": name,
                "samples": dig["samples"],
                "avg_w": dig["power"]["avg_w"],
                "peak_c": dig["thermal"]["peak_c"],
                "avg_util": dig["gpu"]["avg_util_pct"],
                "profile": str(out.relative_to(ROOT)).replace("\\", "/"),
            }
        )
        print(f"absorbed {name}: {dig['samples']} samples → {out.name}")

    desk = {
        "ok": True,
        "mantle": "all-games",
        "law": "Kenshi was proof #1; sourDough absorbs every title",
        "parent": "https://github.com/syntheticChemistry/ludoSpring",
        "child": "https://github.com/sporeGarden/kenshi.reborn",
        "titles": catalog,
        "title_count": len(catalog),
        "jsonl": str(args.jsonl),
        "ts": datetime.now(timezone.utc).isoformat(),
    }
    DESK.parent.mkdir(parents=True, exist_ok=True)
    DESK.write_text(json.dumps(desk, indent=2), encoding="utf-8")
    print(f"desk → {DESK} ({len(catalog)} titles)")

    if args.evolve:
        import subprocess
        import sys

        evo = Path(__file__).with_name("evolve_game_desk.py")
        cmd = [sys.executable, str(evo)]
        if args.title:
            cmd.extend(["--title", args.title])
        print(f"evolve → {' '.join(cmd)}")
        rc = subprocess.call(cmd)
        if rc != 0:
            return rc
    return 0


if __name__ == "__main__":
    raise SystemExit(main())

