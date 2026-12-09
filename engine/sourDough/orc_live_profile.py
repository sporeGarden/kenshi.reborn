#!/usr/bin/env python3
"""orc_live_profile.py — sip live squad/locale samples while Kevin plays.

Reads GaiaMind stamps:
  %LOCALAPPDATA%\\Gaia\\kenshi\\live_profile.json   (every ~3s from Lua)
  optional nerve :7741 profile/locale lines

Writes ORC-facing sinks:
  Desktop\\KenshiReborn\\telemetry\\orc_live_profile.jsonl
  Desktop\\KenshiReborn\\data\\planner\\live.json     (here zones from squad)
  %LOCALAPPDATA%\\Gaia\\kenshi\\orc_locale_stats.json

Law: play stays D3D11. This feeds ORC backend waves (what locales/meshes fire)
without touching RenderSystem.
"""
from __future__ import annotations

import json
import os
import socket
import time
from collections import Counter
from datetime import datetime, timezone
from pathlib import Path

LOCAL = Path(os.environ.get("LOCALAPPDATA", ".")) / "Gaia" / "kenshi"
LIVE = LOCAL / "live_profile.json"
STATS = LOCAL / "orc_locale_stats.json"
DESK = Path(r"C:\Users\mokke\Desktop\KenshiReborn")
JSONL = DESK / "telemetry" / "orc_live_profile.jsonl"
PLANNER = DESK / "data" / "planner" / "live.json"
NEST_JSONL = Path(r"N:\Gaia\data\kenshi-reborn\orc_live_profile.jsonl")

NERVE_HOST = "127.0.0.1"
NERVE_PORT = int(os.environ.get("KENSHI_NERVE_PORT", "7741"))
POLL_S = float(os.environ.get("ORC_LIVE_POLL", "2.0"))


def utc_now() -> str:
    return datetime.now(timezone.utc).isoformat(timespec="seconds")


def load_live() -> dict | None:
    if not LIVE.is_file():
        return None
    try:
        raw = LIVE.read_text(encoding="utf-8")
        if not raw.strip():
            return None
        return json.loads(raw)
    except (OSError, json.JSONDecodeError):
        return None


def append_jsonl(path: Path, row: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("a", encoding="utf-8") as f:
        f.write(json.dumps(row, ensure_ascii=False) + "\n")


def update_planner(snap: dict) -> None:
    PLANNER.parent.mkdir(parents=True, exist_ok=True)
    prev: dict = {}
    if PLANNER.is_file():
        try:
            prev = json.loads(PLANNER.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            prev = {}
    opened = list(prev.get("opened") or [])
    here = list(snap.get("here") or [])
    for z in here:
        if z not in opened:
            opened.append(z)
    opened = sorted(set(opened))
    body = {
        "save": prev.get("save") or "live-profile",
        "when": float(snap.get("when") or time.time()),
        "opened": opened,
        "here": here,
        "next": prev.get("next") or [],
        "squad": snap.get("squad") or [],
        "locale": snap.get("locale"),
        "town": snap.get("town"),
        "centroid": snap.get("centroid"),
        "camera": snap.get("camera"),
        "line": (
            f"live squad profile · {len(snap.get('squad') or [])} members · "
            f"locale {snap.get('locale') or '?'} · ORC backend feed"
        ),
        "source": "gaia_mind.live_profile",
    }
    PLANNER.write_text(json.dumps(body, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def bump_stats(snap: dict, stats: dict) -> dict:
    stats.setdefault("locales", {})
    stats.setdefault("towns", {})
    stats.setdefault("transitions", 0)
    stats.setdefault("samples", 0)
    stats["samples"] = int(stats.get("samples") or 0) + 1
    stats["last"] = utc_now()
    loc = snap.get("locale") or "?"
    locales: dict = stats["locales"]
    locales[loc] = int(locales.get(loc) or 0) + 1
    town = snap.get("town") or ""
    if town:
        towns: dict = stats["towns"]
        towns[town] = int(towns.get(town) or 0) + 1
    prev = stats.get("prev_locale")
    if prev and prev != loc:
        stats["transitions"] = int(stats.get("transitions") or 0) + 1
    stats["prev_locale"] = loc
    # Top locales for ORC wave priority (dense play = redox first)
    top = sorted(locales.items(), key=lambda kv: -kv[1])[:12]
    stats["orc_priority_locales"] = [{"locale": k, "hits": v} for k, v in top]
    return stats


def try_nerve_once() -> list[str]:
    lines: list[str] = []
    try:
        with socket.create_connection((NERVE_HOST, NERVE_PORT), timeout=0.4) as s:
            s.settimeout(0.3)
            buf = b""
            # Nerve pushes Lua→clients; just drain briefly
            deadline = time.time() + 0.35
            while time.time() < deadline:
                try:
                    chunk = s.recv(4096)
                    if not chunk:
                        break
                    buf += chunk
                except socket.timeout:
                    break
            for raw in buf.split(b"\n"):
                t = raw.decode("utf-8", errors="replace").strip()
                if t:
                    lines.append(t)
    except OSError:
        pass
    return lines


def main() -> int:
    LOCAL.mkdir(parents=True, exist_ok=True)
    JSONL.parent.mkdir(parents=True, exist_ok=True)
    NEST_JSONL.parent.mkdir(parents=True, exist_ok=True)

    print("◆ ORC live profile sip")
    print(f"  watch {LIVE}")
    print(f"  jsonl {JSONL}")
    print(f"  planner {PLANNER}")
    print("  move squads through locales — samples feed ORC backend priority")

    stats: dict = {}
    if STATS.is_file():
        try:
            stats = json.loads(STATS.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            stats = {}

    last_when = None
    while True:
        snap = load_live()
        if snap and snap.get("when") != last_when:
            last_when = snap.get("when")
            row = {
                "ts": utc_now(),
                "source": "live_profile.json",
                "when": last_when,
                "locale": snap.get("locale"),
                "town": snap.get("town"),
                "here": snap.get("here"),
                "squad_n": len(snap.get("squad") or []),
                "centroid": snap.get("centroid"),
                "squad": snap.get("squad"),
                "orc": snap.get("orc"),
            }
            append_jsonl(JSONL, row)
            append_jsonl(NEST_JSONL, row)
            update_planner(snap)
            stats = bump_stats(snap, stats)
            STATS.write_text(json.dumps(stats, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
            print(
                f"  [{row['ts']}] locale={row['locale']} town={row['town'] or '-'} "
                f"squad={row['squad_n']} here={','.join(row['here'] or [])}"
            )

        for line in try_nerve_once():
            if line.startswith("profile\t") or line.startswith("locale\t"):
                append_jsonl(
                    JSONL,
                    {"ts": utc_now(), "source": "nerve", "line": line},
                )

        time.sleep(POLL_S)


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except KeyboardInterrupt:
        print("\n◆ live profile stopped")
        raise SystemExit(0)
