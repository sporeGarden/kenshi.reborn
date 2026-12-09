#!/usr/bin/env python3
"""Evolve the all-games desk with local Gaia tongue (Ollama tissues).

Reads telemetry/game-profiles/*.json + optional live envelope,
asks a local model for evolutionary next moves (shadow-cast / sourDough / joules),
writes telemetry/evolutions/<Title>.md + updates game-desk.json.

Mouth order: Fleet :11435 → Polaris :11434 (local-first).
Default model: gaia-tissue-code:2026-12-07 or qwen3.6:35b-a3b.
"""
from __future__ import annotations

import argparse
import json
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PROFILES = ROOT / "telemetry" / "game-profiles"
DESK = ROOT / "telemetry" / "game-desk.json"
EVO_DIR = ROOT / "telemetry" / "evolutions"
ENVELOPE = Path(r"C:\ProgramData\Gaia\gpu-envelope.json")

MOUTHS = (
    "http://127.0.0.1:11435/api/generate",  # Fleet spine (if up)
    "http://127.0.0.1:11434/api/generate",  # Polaris nest tongue
)
# Engine/desk code first; creative flavors after (Vitruvian tongue variance)
MODELS = (
    "gaia-tissue-code:2026-12-07",
    "gaia-tissue-code:2026-12-05",
    "qwen3.6:35b-a3b",
    "qwen4:35b-a3b",
    "hermes4:14b",
    "moonlight-dusk:26b-a4b",
    "rpmax:12b",
    "qwen3:8b",
)


def post_generate(url: str, model: str, prompt: str, timeout: int = 180) -> str:
    body = json.dumps(
        {
            "model": model,
            "prompt": prompt,
            "stream": False,
            "options": {"temperature": 0.35, "num_predict": 700},
        }
    ).encode()
    req = urllib.request.Request(
        url, data=body, headers={"Content-Type": "application/json"}, method="POST"
    )
    with urllib.request.urlopen(req, timeout=timeout) as resp:
        data = json.loads(resp.read().decode())
    return (data.get("response") or "").strip()


def ask(prompt: str) -> tuple[str, str, str]:
    last_err = ""
    for url in MOUTHS:
        for model in MODELS:
            try:
                text = post_generate(url, model, prompt)
                if text:
                    return text, model, url
            except Exception as e:  # noqa: BLE001 — try next mouth/model
                last_err = f"{url} {model}: {e}"
                continue
    raise RuntimeError(f"no local mouth answered: {last_err}")


def build_prompt(profile: dict, envelope: dict | None) -> str:
    title = profile.get("title", "unknown")
    return f"""You are Gaia tissue on the all-games mantle (ludoSpring science → Kenshi desk → every title).
Doctrine: shadow_invert (cast, don't path-trace). Goal: evolve play → knowledge → engine.

TITLE PROFILE (JSON):
{json.dumps(profile, indent=2)}

LIVE ENVELOPE (may be empty):
{json.dumps(envelope or {}, indent=2)}

Write a tight evolutionary brief in markdown with these exact sections:
## Sense
## Joules / thermal
## Shadow-cast angle
## sourDough next culture
## Desk actions (3 concrete local steps)
## Cross-title generalization

Be specific to this title's numbers. No fluff. Prefer local organs (Fleet/Ollama tissues, Comfy, nestGate) over cloud.
"""


def main() -> int:
    ap = argparse.ArgumentParser()
    ap.add_argument("--title", help="Only evolve this title slug/name")
    args = ap.parse_args()

    EVO_DIR.mkdir(parents=True, exist_ok=True)
    env = None
    if ENVELOPE.exists():
        try:
            env = json.loads(ENVELOPE.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            env = None

    profiles = sorted(PROFILES.glob("*.json"))
    if not profiles:
        print("no profiles — run absorb_all_games.py first")
        return 1

    desk = {}
    if DESK.exists():
        desk = json.loads(DESK.read_text(encoding="utf-8"))

    evolutions = []
    for path in profiles:
        profile = json.loads(path.read_text(encoding="utf-8"))
        title = profile.get("title") or path.stem
        if args.title and args.title.lower() not in (title.lower(), path.stem.lower()):
            continue
        print(f"evolving {title} ...")
        text, model, mouth = ask(build_prompt(profile, env if (env or {}).get("game") == title else None))
        out = EVO_DIR / f"{path.stem}.md"
        header = (
            f"# Evolution — {title}\n\n"
            f"_ts: {datetime.now(timezone.utc).isoformat()}_\n"
            f"_model: `{model}`_\n"
            f"_mouth: `{mouth}`_\n\n"
        )
        out.write_text(header + text + "\n", encoding="utf-8")
        evolutions.append(
            {
                "title": title,
                "path": str(out.relative_to(ROOT)).replace("\\", "/"),
                "model": model,
                "mouth": mouth,
            }
        )
        print(f"  → {out.name} via {model}")

    desk["evolutions"] = evolutions
    desk["evolved_at"] = datetime.now(timezone.utc).isoformat()
    desk["mantle"] = "all-games"
    DESK.write_text(json.dumps(desk, indent=2), encoding="utf-8")
    print(f"desk updated ({len(evolutions)} evolutions)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
