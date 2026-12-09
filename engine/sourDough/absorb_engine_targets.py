#!/usr/bin/env python3
"""Absorb dual Kenshi engine teachers: Ogre (stock) + MeitouClient.

Law: learn patterns / formats / frame-loop ideas. Do NOT paste Meitou GPL
sources into KenshiReborn. ORC stays sovereign Rust + wgpu.

Writes:
  telemetry/engine-targets.json
  telemetry/engine-lessons/<teacher>.md

Usage:
  python absorb_engine_targets.py
  python absorb_engine_targets.py --meitou-path PATH
"""
from __future__ import annotations

import argparse
import json
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "telemetry" / "engine-targets.json"
LESSONS = ROOT / "telemetry" / "engine-lessons"

KENSHI = Path(r"M:\SteamLibrary\steamapps\common\Kenshi")

OGRE_MARKERS = [
    KENSHI / "OgreMain_x64.dll",
    KENSHI / "RenderSystem_Direct3D11_x64.dll",
    KENSHI / "RenderSystem_Vulkan_x64.dll",
    KENSHI / "Plugins_x64.cfg",
    KENSHI / "data",
]

MEITOU_CANDIDATES = [
    Path(r"C:\Users\mokke\Desktop\Meitou"),
    Path(r"C:\Users\mokke\Desktop\Gaia\gardens\spore\meitou"),
    Path.home() / "AppData" / "Local" / "Meitou",
    Path.home() / "AppData" / "Local" / "Programs" / "Meitou",
]

TEACHERS = {
    "ogre": {
        "role": "stock Kenshi renderer + MeshSerializer teacher",
        "upstream": "Lo-Fi Games Kenshi install (Ogre 1.x)",
        "lessons": [
            "SceneNode hierarchy + MovableObject attach",
            "MeshSerializer_v1.8 / v1.100 chunk layout (mesh3d.rs)",
            "Plugins_x64.cfg RenderSystem dropdown ABI",
            ".mesh + .skeleton pairing for characters/animals",
            "Material scripts under data/",
        ],
        "orc_hooks": ["mesh3d.rs", "ogre_plugin.rs", "orc.rs Phase 1-3 ABI"],
    },
    "meitou": {
        "role": "open reimplementation teacher (Vulkan / formats research)",
        "upstream": "https://github.com/VlcekM/MeitouClient",
        "site": "https://meitou.kenshi.wiki/",
        "license_law": "GPL-3 — read docs, evolve ideas; never paste their sources here",
        "lessons": [
            "Native Vulkan frame loop: pre-frame uploads → draw primary",
            "Eye-relative render origin for large Kenshi world precision",
            "Neutral GPU resource layer (handles, not API objects in renderers)",
            "Documented Ogre mesh/material/skeleton format research",
            "Bindless tables + pipeline creation logging for driver faults",
            "Faithful vs Meitou-default graphics switches",
        ],
        "orc_hooks": ["orc.rs Phase 4 DrawList", "Phase 5 wgpu issue", "resource layer vocabulary"],
    },
    "orc": {
        "role": "sovereign third path — KenshiReborn",
        "upstream": "engine/kenshi-reborn (Rust + wgpu)",
        "lessons": [
            "SceneManager::flatten → DrawList (Phase 4)",
            "Dual-teacher absorb without GPL contamination",
            "All-games mantle drinks GPU joules while engines teach structure",
        ],
        "orc_hooks": ["--orc", "telemetry/orc-phase4.json"],
    },
}


def probe_ogre() -> dict:
    hits = []
    for p in OGRE_MARKERS:
        hits.append({"path": str(p), "alive": p.exists()})
    return {
        "teacher": "ogre",
        "alive": any(h["alive"] for h in hits),
        "kenshi_root": str(KENSHI),
        "markers": hits,
        **TEACHERS["ogre"],
    }


def probe_meitou(extra: Path | None) -> dict:
    paths = list(MEITOU_CANDIDATES)
    if extra:
        paths.insert(0, extra)
    found = []
    for p in paths:
        if not p.exists():
            continue
        kids = []
        try:
            kids = [c.name for c in p.iterdir()][:12]
        except OSError:
            pass
        found.append({"path": str(p), "entries": kids})
    return {
        "teacher": "meitou",
        "alive": bool(found),
        "installs": found,
        "releases": "https://github.com/VlcekM/MeitouClient/releases",
        **TEACHERS["meitou"],
    }


def write_lesson(teacher: str, blob: dict) -> Path:
    LESSONS.mkdir(parents=True, exist_ok=True)
    path = LESSONS / f"{teacher}.md"
    lines = [
        f"# Engine teacher — {teacher}",
        "",
        f"Absorbed: {datetime.now(timezone.utc).isoformat()}",
        f"Role: {blob.get('role', '')}",
        f"Upstream: {blob.get('upstream', '')}",
        "",
        "## Lessons",
    ]
    for L in blob.get("lessons", []):
        lines.append(f"- {L}")
    lines.append("")
    lines.append("## ORC hooks")
    for h in blob.get("orc_hooks", []):
        lines.append(f"- {h}")
    if blob.get("license_law"):
        lines += ["", f"**Law:** {blob['license_law']}"]
    lines.append("")
    path.write_text("\n".join(lines), encoding="utf-8")
    return path


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument("--meitou-path", type=Path, help="Extra MeitouClient / launcher path")
    args = ap.parse_args()

    ogre = probe_ogre()
    meitou = probe_meitou(args.meitou_path)
    orc = {"teacher": "orc", "alive": True, **TEACHERS["orc"]}

    desk = {
        "law": "Ogre + MeitouClient are teachers; ORC is the sovereign student",
        "absorbed_at": datetime.now(timezone.utc).isoformat(),
        "teachers": [ogre, meitou, orc],
        "next": [
            "cargo run --release -- --orc",
            "Play stock Kenshi (Ogre) and MeitouClient sessions → absorb_all_games",
            "Phase 5: DrawList → wgpu command encode",
            "Keep MeitouClient sources out of this tree (GPL boundary)",
        ],
    }

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(desk, indent=2), encoding="utf-8")

    for name, blob in (("ogre", ogre), ("meitou", meitou), ("orc", orc)):
        p = write_lesson(name, blob)
        print(f"lesson → {p}")

    print(f"targets → {OUT}")
    print(
        f"ogre={'ALIVE' if ogre['alive'] else 'missing'}  "
        f"meitou={'ALIVE' if meitou['alive'] else 'missing'}  "
        f"orc=ALIVE"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
