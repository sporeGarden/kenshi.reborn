#!/usr/bin/env python3
"""Gaia organs assist — pulse local tongue/spine/media for the all-games desk.

Reports which Vitruvian mouths are live so absorb/evolve/claws can lean on them.
Does not mutate biomeGate. Weights stay on nest (N:).
"""
from __future__ import annotations

import json
import urllib.error
import urllib.request
from datetime import datetime, timezone
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
OUT = ROOT / "telemetry" / "organs-pulse.json"

CHECKS = (
    ("atomic_mouth", "http://127.0.0.1:7780/v1/models"),
    ("fleet_spine", "http://127.0.0.1:11435/api/tags"),
    ("polaris_tongue", "http://127.0.0.1:11434/api/tags"),
    ("comfy_media", "http://127.0.0.1:8188/system_stats"),
)

NODE_PORTS = (
    ("toadstool_discover", 7792),
    ("barracuda_stream", 7793),
    ("coralreef_distribute", 7794),
)


def probe(url: str, timeout: float = 4.0) -> dict:
    try:
        with urllib.request.urlopen(url, timeout=timeout) as resp:
            body = resp.read()
            ok = 200 <= resp.status < 300
            meta: dict = {"ok": ok, "status": resp.status, "bytes": len(body)}
            if "tags" in url and ok:
                data = json.loads(body.decode())
                models = [m.get("name") for m in data.get("models") or [] if m.get("name")]
                meta["model_count"] = len(models)
                prefer = [
                    n
                    for n in models
                    if n.startswith("gaia-tissue-code")
                    or n.startswith("hermes4")
                    or n.startswith("qwen3.6")
                    or n.startswith("qwen4")
                ]
                meta["preferred"] = prefer[:12]
            if "system_stats" in url and ok:
                data = json.loads(body.decode())
                meta["comfy"] = (data.get("system") or {}).get("comfyui_version")
                devices = data.get("devices") or []
                if devices:
                    meta["gpu"] = devices[0].get("name")
            return meta
    except Exception as e:  # noqa: BLE001
        return {"ok": False, "error": str(e)[:240]}


def probe_tcp(port: int, timeout: float = 1.5) -> dict:
    import socket

    try:
        with socket.create_connection(("127.0.0.1", port), timeout=timeout):
            return {"ok": True, "port": port}
    except OSError as e:
        return {"ok": False, "port": port, "error": str(e)[:120]}


def gguf_node() -> dict:
    try:
        with urllib.request.urlopen(
            "http://127.0.0.1:8188/object_info/UnetLoaderGGUF", timeout=8
        ) as resp:
            raw = resp.read().decode()
            data = json.loads(raw) if raw.strip() else {}
            present = bool(data) and "UnetLoaderGGUF" in data
            return {"ok": present, "status": resp.status, "empty": raw.strip() == "{}"}
    except Exception as e:  # noqa: BLE001
        return {"ok": False, "error": str(e)[:240]}


def main() -> int:
    organs = {name: probe(url) for name, url in CHECKS}
    # ATOMIC /v1/models may need Bearer; treat TCP connect+any response as ok via probe
    if not organs.get("atomic_mouth", {}).get("ok"):
        try:
            req = urllib.request.Request(
                "http://127.0.0.1:7780/v1/models",
                headers={"Authorization": "Bearer ollama"},
            )
            with urllib.request.urlopen(req, timeout=4) as resp:
                organs["atomic_mouth"] = {
                    "ok": 200 <= resp.status < 300,
                    "status": resp.status,
                }
        except Exception as e:  # noqa: BLE001
            organs["atomic_mouth"] = {"ok": False, "error": str(e)[:240]}
    for name, port in NODE_PORTS:
        organs[name] = probe_tcp(port)
    organs["unet_loader_gguf"] = gguf_node()
    organs["sulphur_nest"] = {
        "path": r"N:\comfy\models\diffusion_models\Sulphur-3-Q4_K_M.gguf",
        "ok": Path(r"N:\comfy\models\diffusion_models\Sulphur-3-Q4_K_M.gguf").exists(),
    }
    nodes_up = sum(1 for n, _ in NODE_PORTS if organs[n].get("ok"))
    report = {
        "ok": (
            organs.get("polaris_tongue", {}).get("ok")
            or organs.get("fleet_spine", {}).get("ok")
            or organs.get("atomic_mouth", {}).get("ok")
        ),
        "law": "ATOMIC :7780 → Fleet :11435 → Polaris :11434; Node toad/barra/coral; Comfy :8188",
        "mantle": "all-games / ludoSpring → KenshiReborn",
        "ts": datetime.now(timezone.utc).isoformat(),
        "organs": organs,
        "nodes_up": nodes_up,
        "next": [
            "absorb_all_games.py --evolve",
            "evolve via Fleet (or ATOMIC clients on /v1)",
            "barraCuda/coralReef for GPU stream/distribute assist",
            "Comfy Sulphur when UnetLoaderGGUF ok",
        ],
    }
    # Prefer ATOMIC tip for OpenAI clients; Fleet generate for evolve scripts
    if organs.get("atomic_mouth", {}).get("ok"):
        report["openai_base"] = "http://127.0.0.1:7780/v1"
    elif organs.get("fleet_spine", {}).get("ok"):
        report["openai_base"] = "http://127.0.0.1:11435/v1"
    else:
        report["openai_base"] = None
    if organs["fleet_spine"].get("ok"):
        report["evolve_mouth"] = "http://127.0.0.1:11435/api/generate"
    elif organs["polaris_tongue"].get("ok"):
        report["evolve_mouth"] = "http://127.0.0.1:11434/api/generate"
    else:
        report["evolve_mouth"] = None
        report["ok"] = False

    # NODE Atomic = Rust compute backend tip (numeric / tensor / attention ops)
    report["compute_backend"] = {
        "law": "NODE=compute · Ollama=tongue · Comfy=media · ATOMIC=tip",
        "barracuda": "127.0.0.1:7793",
        "toadstool": "127.0.0.1:7792",
        "coralreef": "127.0.0.1:7794",
        "nodes_up": nodes_up,
        "facade": r"N:\Gaia\data\gut\node-atomic-facade.json",
    }

    OUT.parent.mkdir(parents=True, exist_ok=True)
    OUT.write_text(json.dumps(report, indent=2), encoding="utf-8")
    print(json.dumps(report, indent=2))
    return 0 if report.get("evolve_mouth") else 1


if __name__ == "__main__":
    raise SystemExit(main())
