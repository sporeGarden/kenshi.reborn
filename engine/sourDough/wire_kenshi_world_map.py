#!/usr/bin/env python3
"""Build FootPrint Kenshi world plate ON GANYMEDE (Jupiter III).

Law: Kenshi.Reborn = moon of Jupiter = Ganymede.
Solar-moons SSOT: Ganymede · Kenshi.Reborn @ (180, 30).
Biomemap.png = Lo-Fi game art — local cache only, never commit.
"""
from __future__ import annotations

import json
import os
import shutil
from datetime import datetime, timezone
from pathlib import Path

KENSHI_BIOME = Path(r"M:\SteamLibrary\steamapps\common\Kenshi\data\newland\land\biomemap.png")
CACHE = Path(r"C:\ProgramData\Gaia\kenshi")
PLANNER_LIVE = Path(r"C:\Users\mokke\Desktop\KenshiReborn\data\planner\live.json")
LIVE_PROFILE = Path(os.environ.get("LOCALAPPDATA", r"C:\Users\mokke\AppData\Local")) / "Gaia" / "kenshi" / "live_profile.json"
OUT_GEO = Path(r"N:\Gaia\data\reality\kenshi-world.geojson")
OUT_META = Path(r"N:\Gaia\data\reality\kenshi-world-ingest.json")
OUT_LAW = Path(r"N:\Gaia\data\reality\kenshi-jupiter-moon.json")
FP_REALITY = Path(r"N:\Gaia\gardens\proto\footPrint\public\data\reality")
FP_GAME = Path(r"N:\Gaia\gardens\proto\footPrint\public\data\game")
GAIA_GAME = Path(r"N:\Gaia\data\game")
PLATE = Path(r"N:\Gaia\gardens\proto\footPrint\public\data\game\kenshi-plate.json")

# Ganymede seat (solar-moons.geojson) — Kenshi plate nests here, not Earth Atlantic.
# Globe law 2026-12-09: FULL map on day face · dark face = ocean → Jupiter · sky = Galilean siblings.
GANYMEDE_LON, GANYMEDE_LAT = 180.0, 30.0
# Full Ganymede globe pad (room for squads / factions / animals / beasts)
# Leaflet antimeridian law: keep day face WEST of 180 so biomemap is visible (lon>180 wraps to −180).
GLOBE_WEST, GLOBE_EAST = 161.0, 189.0
GLOBE_SOUTH, GLOBE_NORTH = 20.0, 40.0
# Day face = FULL Kenshi map (biomemap) — west of dateline, spaced
DAY_WEST, DAY_EAST = 171.0, 179.5
DAY_SOUTH, DAY_NORTH = 25.5, 34.5
# Dark face = ocean pointing at Jupiter — further west
DARK_WEST, DARK_EAST = 161.5, 170.5
DARK_SOUTH, DARK_NORTH = 25.5, 34.5
JUPITER_LON, JUPITER_LAT = 158.0, 30.0
# Legacy aliases used by meta.bounds (full globe)
WEST, EAST = GLOBE_WEST, GLOBE_EAST
SOUTH, NORTH = GLOBE_SOUTH, GLOBE_NORTH
ZX_MAX, ZY_MAX = 45.0, 55.0

# Sky moons (Callisto + siblings) — orbit outside the globe rim
SKY_MOONS: list[tuple[str, float, float, str, str]] = [
    ("Io", 172.0, 36.5, "Jupiter I", "Kenshi sky · Mercury"),
    ("Europa", 174.5, 37.8, "Jupiter II", "Kenshi sky · Venus"),
    ("Callisto", 186.5, 22.5, "Jupiter IV", "Kenshi sky · Earth · untaken plate"),
    ("Amalthea", 171.0, 24.0, "Jupiter V", "inner shepherd"),
    ("Himalia", 188.5, 37.0, "Jupiter VI", "outer wanderer"),
]

OUT_LIFE = Path(r"N:\Gaia\data\reality\kenshi-life.geojson")
PRIORITY = Path(r"C:\Users\mokke\Desktop\KenshiReborn\telemetry\orc_priority_locales.json")
SAVE_SLIM = Path(r"C:\Users\mokke\Desktop\KenshiReborn\telemetry\orc_save_mine_slim.json")

TOWNS: list[tuple[str, float, float, str, str]] = [
    ("Rebirth", 15.0, 28.0, "Holy Nation", "slave-start · mark zero · moon of Jupiter"),
    ("The Hub", 20.0, 32.5, "Holy Nation Outlaws", "zone.20.32 / 20.33"),
    ("Squin", 18.0, 35.0, "Shek Kingdom", "zone.18.35 · Fragment Axe"),
    ("Bad Teeth", 18.0, 29.0, "Holy Nation", "Okran's Pride gate"),
    ("Stack", 19.0, 30.0, "Holy Nation", "edge of Holy Nation"),
    ("Blister Hill", 17.0, 27.0, "Holy Nation", "capital"),
    ("Admag", 17.0, 36.0, "Shek Kingdom", "Northern Stenn"),
    ("Last Stand", 16.0, 37.0, "Shek Kingdom", ""),
    ("World's End", 25.0, 22.0, "Tech Hunters", ""),
    ("Mongrel", 21.0, 26.0, "Mongrel", "Fog Islands"),
    ("Shark", 22.0, 40.0, "The Swamp", ""),
    ("Heft", 28.0, 34.0, "United Cities", ""),
    ("Stoat", 27.0, 33.0, "United Cities", ""),
    ("Heng", 30.0, 35.0, "United Cities", ""),
    ("Eyesocket", 32.0, 42.0, "Slave Traders", "slave coast"),
    ("Slave Markets", 33.0, 43.0, "Slave Traders", ""),
    ("Spring", 24.0, 38.0, "Anti-Slavers", "Stobe's Gamble"),
    ("Black Desert City", 23.0, 30.0, "Skeletons", "Deadlands"),
    ("Flats Lagoon", 26.0, 28.0, "Tech Hunters", ""),
    ("Mourn", 27.0, 26.0, "Tech Hunters", "Bonefields"),
]


def zone_to_lonlat(zx: float, zy: float) -> tuple[float, float]:
    """Map Kenshi zone → day-face lon/lat (eastern hemisphere of Ganymede globe)."""
    lon = DAY_WEST + (zx / ZX_MAX) * (DAY_EAST - DAY_WEST)
    lat = DAY_SOUTH + (zy / ZY_MAX) * (DAY_NORTH - DAY_SOUTH)
    return lon, lat


def _poly_box(w: float, s: float, e: float, n: float) -> list[list[float]]:
    return [[w, s], [e, s], [e, n], [w, n], [w, s]]


BEAST_TOKENS = (
    "Wolf", "Wolves", "Spider", "Herbivore", "Crab", "Gorillo", "Skimmer",
    "Gutter", "Hound", "Raptor", "Fishmen", "Beak", "Whale", "Pack",
    "Bull", "Goat", "Duck", "Frog", "Insect", "Beast", "Wildlife",
    "Parasite", "Skimmer", "Bone", "Turtle", "Elephant",
)
SQUAD_TOKENS = ("Drifter", "Nameless", "Mercenary", "Tech Hunter", "Adventurer", "Player")


def parse_zone(token: str) -> tuple[float, float] | None:
    parts = token.replace("zone.", "").split(".")
    if len(parts) != 2:
        return None
    try:
        return float(parts[0]), float(parts[1])
    except ValueError:
        return None


def camera_centroid(live: dict) -> tuple[float, float] | None:
    here = live.get("here") or []
    pts = [p for z in here if (p := parse_zone(z))]
    if not pts:
        return None
    return sum(p[0] for p in pts) / len(pts), sum(p[1] for p in pts) / len(pts)


def main() -> int:
    for d in (CACHE, FP_REALITY, FP_GAME, GAIA_GAME):
        d.mkdir(parents=True, exist_ok=True)

    if KENSHI_BIOME.is_file():
        for dest in (CACHE / "biomemap.png", FP_GAME / "biomemap.png", GAIA_GAME / "biomemap.png"):
            shutil.copy2(KENSHI_BIOME, dest)

    # Plate law: Ganymede chosen (Jupiter moon). Callisto stays untaken candidate.
    if PLATE.is_file():
        plate = json.loads(PLATE.read_text(encoding="utf-8"))
        plate["choice"] = "Ganymede"
        plate["untaken"] = "Callisto"
        plate["parent"] = "Jupiter"
        plate["designation"] = "Jupiter III"
        plate["law"] = (
            "Kenshi.Reborn is a moon of Jupiter — Ganymede, tidally locked. "
            "Jupiter hangs on the dark side. "
            "Planetary bodies in the Kenshi sky ARE the other moons of Jupiter. "
            "Cities are labels on the Ganymedean plate. Not Earth Atlantic."
        )
        plate["tidal_lock"] = True
        plate["jupiter_face"] = "dark"
        plate["when"] = "2026-12-09"
        PLATE.write_text(json.dumps(plate, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    features: list[dict] = []

    # Ganymede heart pin
    features.append(
        {
            "type": "Feature",
            "geometry": {"type": "Point", "coordinates": [GANYMEDE_LON, GANYMEDE_LAT]},
            "properties": {
                "id": "ganymede-kenshi-heart",
                "name": "Ganymede · Kenshi.Reborn",
                "kind": "kenshi-moon",
                "parent": "jupiter",
                "designation": "Jupiter III",
                "tidal_lock": True,
                "layer": "kenshi-world",
                "law": "KENSHI is a moon of Jupiter · tidally locked",
            },
        }
    )

    # Jupiter on the DARK SIDE (west of ocean face) — tidal lock
    features.append(
        {
            "type": "Feature",
            "geometry": {"type": "Point", "coordinates": [JUPITER_LON, JUPITER_LAT]},
            "properties": {
                "id": "jupiter-dark-face",
                "name": "Jupiter · dark face",
                "kind": "tidal-lock",
                "parent": "ganymede",
                "layer": "kenshi-world",
                "law": "Tidally locked — Jupiter hangs off the ocean dark side",
            },
        }
    )
    features.append(
        {
            "type": "Feature",
            "geometry": {
                "type": "LineString",
                "coordinates": [[JUPITER_LON, JUPITER_LAT], [GANYMEDE_LON, GANYMEDE_LAT]],
            },
            "properties": {
                "id": "tidal-lock-axis",
                "name": "Tidal lock axis · Jupiter ↔ Ganymede",
                "kind": "tidal-lock",
                "layer": "kenshi-world",
            },
        }
    )

    # Full Ganymede globe rim — spacing frame for all life
    features.append(
        {
            "type": "Feature",
            "geometry": {"type": "Polygon", "coordinates": [_poly_box(GLOBE_WEST, GLOBE_SOUTH, GLOBE_EAST, GLOBE_NORTH)]},
            "properties": {
                "id": "ganymede-globe",
                "name": "Ganymede globe",
                "kind": "ganymede-globe",
                "parent": "jupiter",
                "moon": "ganymede",
                "layer": "kenshi-world",
                "law": "Full moon disk — day=Kenshi · dark=ocean→Jupiter · sky=Callisto+siblings",
            },
        }
    )

    # Dark ocean hemisphere — points at Jupiter
    features.append(
        {
            "type": "Feature",
            "geometry": {"type": "Polygon", "coordinates": [_poly_box(DARK_WEST, DARK_SOUTH, DARK_EAST, DARK_NORTH)]},
            "properties": {
                "id": "ganymede-dark-ocean",
                "name": "Dark ocean · Jupiter face",
                "kind": "dark-ocean",
                "parent": "ganymede",
                "layer": "kenshi-world",
                "law": "Ocean hemisphere permanently faces Jupiter",
            },
        }
    )

    # Day face = FULL Kenshi map (biomemap) — spaced pad
    features.append(
        {
            "type": "Feature",
            "geometry": {"type": "Polygon", "coordinates": [_poly_box(DAY_WEST, DAY_SOUTH, DAY_EAST, DAY_NORTH)]},
            "properties": {
                "id": "kenshi-world-bounds",
                "name": "Kenshi day face · full map",
                "kind": "kenshi-world-bounds",
                "parent": "jupiter",
                "moon": "ganymede",
                "layer": "kenshi-world",
                "crs": "kenshi-zone→ganymede-day-face",
                "zx_max": ZX_MAX,
                "zy_max": ZY_MAX,
                "biomemap": "/data/game/biomemap.png",
                "day_bounds": {"west": DAY_WEST, "east": DAY_EAST, "south": DAY_SOUTH, "north": DAY_NORTH},
                "law": "FULL Kenshi map on day face · spaced for squads/factions/beasts",
            },
        }
    )

    # Sky moons — Callisto + other Jovians outside the globe
    for name, lon, lat, designation, note in SKY_MOONS:
        features.append(
            {
                "type": "Feature",
                "geometry": {"type": "Point", "coordinates": [lon, lat]},
                "properties": {
                    "id": f"sky-{name.lower()}",
                    "name": name,
                    "kind": "sky-moon",
                    "designation": designation,
                    "note": note,
                    "parent": "jupiter",
                    "seen_from": "ganymede",
                    "layer": "kenshi-world",
                    "law": "Planetary bodies in Kenshi sky ARE moons of Jupiter",
                },
            }
        )

    for name, zx, zy, faction, note in TOWNS:
        lon, lat = zone_to_lonlat(zx, zy)
        features.append(
            {
                "type": "Feature",
                "geometry": {"type": "Point", "coordinates": [lon, lat]},
                "properties": {
                    "id": f"kenshi-world-{name.lower().replace(' ', '-').replace(chr(39), '')}",
                    "name": name,
                    "kind": "kenshi-town",
                    "faction": faction,
                    "note": note,
                    "zx": zx,
                    "zy": zy,
                    "parent": "jupiter",
                    "moon": "ganymede",
                    "layer": "kenshi-world",
                    "crs": "kenshi-zone",
                },
            }
        )

    live: dict = {}
    if PLANNER_LIVE.is_file():
        live = json.loads(PLANNER_LIVE.read_text(encoding="utf-8"))
    # Prefer GaiaMind live_profile (squad moving through locales) over stale save zones
    if LIVE_PROFILE.is_file():
        try:
            lp = json.loads(LIVE_PROFILE.read_text(encoding="utf-8"))
            if lp.get("here"):
                live["here"] = lp["here"]
            if lp.get("squad"):
                live["squad"] = lp["squad"]
            if lp.get("locale"):
                live["locale"] = lp["locale"]
            if lp.get("town"):
                live["town"] = lp["town"]
            live["source"] = "live_profile"
        except (OSError, json.JSONDecodeError):
            pass
    if live:
        cam = camera_centroid(live)
        if cam:
            lon, lat = zone_to_lonlat(*cam)
            features.append(
                {
                    "type": "Feature",
                    "geometry": {"type": "Point", "coordinates": [lon, lat]},
                    "properties": {
                        "id": "kenshi-camera",
                        "name": "camera / live squad",
                        "kind": "kenshi-camera",
                        "zx": cam[0],
                        "zy": cam[1],
                        "save": live.get("save"),
                        "locale": live.get("locale"),
                        "town": live.get("town"),
                        "zones_here": live.get("here"),
                        "moon": "ganymede",
                        "layer": "kenshi-world",
                    },
                }
            )
        for i, m in enumerate(live.get("squad") or []):
            zx, zy = m.get("zx"), m.get("zy")
            if zx is None or zy is None:
                continue
            lon, lat = zone_to_lonlat(float(zx), float(zy))
            features.append(
                {
                    "type": "Feature",
                    "geometry": {"type": "Point", "coordinates": [lon, lat]},
                    "properties": {
                        "id": f"kenshi-squad-{i}",
                        "name": m.get("name") or f"squad-{i}",
                        "kind": "kenshi-squad",
                        "zx": zx,
                        "zy": zy,
                        "town": m.get("town"),
                        "indoors": m.get("indoors"),
                        "moon": "ganymede",
                        "layer": "kenshi-world",
                    },
                }
            )

    hub = zone_to_lonlat(20.0, 32.5)
    squin = zone_to_lonlat(18.0, 35.0)
    rebirth = zone_to_lonlat(15.0, 28.0)
    features.append(
        {
            "type": "Feature",
            "geometry": {"type": "LineString", "coordinates": [list(hub), list(squin)]},
            "properties": {
                "id": "hub-squin",
                "name": "Hub–Squin",
                "kind": "kenshi-route",
                "moon": "ganymede",
                "layer": "kenshi-world",
            },
        }
    )
    features.append(
        {
            "type": "Feature",
            "geometry": {
                "type": "LineString",
                "coordinates": [list(rebirth), list(hub), list(squin)],
            },
            "properties": {
                "id": "rebirth-hub-squin",
                "name": "Rebirth–Hub–Squin",
                "kind": "kenshi-route",
                "moon": "ganymede",
                "layer": "kenshi-world",
            },
        }
    )

    ts = datetime.now(timezone.utc).isoformat()

    # Life layer — squads / factions / animals / beasts with spacing on day face
    life_features = _build_life_features(live)
    features.extend(life_features)

    fc = {
        "type": "FeatureCollection",
        "name": "kenshi-world",
        "meta": {
            "ts": ts,
            "principle": "KENSHI is a moon of Jupiter · Ganymede = Kenshi.Reborn · full map = day face globe",
            "parent": "jupiter",
            "moon": "ganymede",
            "designation": "Jupiter III",
            "ganymede": {"lon": GANYMEDE_LON, "lat": GANYMEDE_LAT},
            "globe": {"west": GLOBE_WEST, "east": GLOBE_EAST, "south": GLOBE_SOUTH, "north": GLOBE_NORTH},
            "day_face": {"west": DAY_WEST, "east": DAY_EAST, "south": DAY_SOUTH, "north": DAY_NORTH},
            "dark_ocean": {"west": DARK_WEST, "east": DARK_EAST, "south": DARK_SOUTH, "north": DARK_NORTH},
            "bounds": {"west": WEST, "east": EAST, "south": SOUTH, "north": NORTH},
            "biomemap": "/data/game/biomemap.png",
            "life": "/data/reality/kenshi-life.geojson",
            "solar_moons": "/data/reality/solar-moons.geojson",
            "planner_save": live.get("save"),
            "home_scrubbed": True,
        },
        "features": features,
    }
    OUT_GEO.write_text(json.dumps(fc), encoding="utf-8")
    shutil.copy2(OUT_GEO, FP_REALITY / "kenshi-world.geojson")

    life_fc = {
        "type": "FeatureCollection",
        "name": "kenshi-life",
        "meta": {
            "ts": ts,
            "law": "All squads · factions · animals · beasts on Ganymede day face — spaced",
            "moon": "ganymede",
            "count": len(life_features),
        },
        "features": life_features,
    }
    OUT_LIFE.write_text(json.dumps(life_fc), encoding="utf-8")
    shutil.copy2(OUT_LIFE, FP_REALITY / "kenshi-life.geojson")

    # Mirror sky plates into FootPrint public
    for name in (
        "solar-moons.geojson",
        "jovian-system.geojson",
        "jovian-kenshi-sky.json",
        "kenshi-life.geojson",
    ):
        src = Path(r"N:\Gaia\data\reality") / name
        if src.is_file():
            shutil.copy2(src, FP_REALITY / name)

    law = {
        "ts": ts,
        "law": (
            "KENSHI is a moon of Jupiter · Ganymede · tidally locked. "
            "FULL map = day face. Dark side = ocean pointing at Jupiter. "
            "Sky moons = Callisto + other Jovians. Life (squads/factions/beasts) spaced on day face."
        ),
        "moon": "Ganymede",
        "designation": "Jupiter III",
        "alias": "Kenshi.Reborn",
        "tidal_lock": True,
        "jupiter_face": "dark-ocean",
        "kenshi_sky": "Callisto · Io · Europa · siblings",
        "seat": {"lon": GANYMEDE_LON, "lat": GANYMEDE_LAT},
        "jupiter_dark": {"lon": JUPITER_LON, "lat": JUPITER_LAT},
        "globe": {"west": GLOBE_WEST, "east": GLOBE_EAST, "south": GLOBE_SOUTH, "north": GLOBE_NORTH},
        "day_face": {"west": DAY_WEST, "east": DAY_EAST, "south": DAY_SOUTH, "north": DAY_NORTH},
        "plate_choice": "Ganymede",
        "untaken": "Callisto",
        "ssot": "data/reality/solar-moons.geojson",
        "jovian": "data/reality/jovian-system.geojson",
        "sky_map": "data/reality/jovian-kenshi-sky.json",
        "life": "data/reality/kenshi-life.geojson",
        "world": str(OUT_GEO),
    }
    OUT_LAW.write_text(json.dumps(law, indent=2), encoding="utf-8")
    shutil.copy2(OUT_LAW, FP_REALITY / "kenshi-jupiter-moon.json")

    meta = {
        "ts": ts,
        "feature_count": len(features),
        "life_count": len(life_features),
        "towns": len(TOWNS),
        "sky_moons": len(SKY_MOONS),
        "moon": "ganymede",
        "parent": "jupiter",
        "seat": [GANYMEDE_LON, GANYMEDE_LAT],
        "day_face": [DAY_WEST, DAY_SOUTH, DAY_EAST, DAY_NORTH],
        "biomemap_cached": (CACHE / "biomemap.png").is_file(),
        "out": str(OUT_GEO),
        "life": str(OUT_LIFE),
    }
    OUT_META.write_text(json.dumps(meta, indent=2), encoding="utf-8")
    print(json.dumps(meta, indent=2))
    return 0


def _classify_platoon(name: str) -> str:
    low = name.lower()
    for tok in BEAST_TOKENS:
        if tok.lower() in low:
            return "beast"
    for tok in SQUAD_TOKENS:
        if tok.lower() in low:
            return "squad"
    return "faction"


def _build_life_features(live: dict) -> list[dict]:
    """Space squads / factions / animals / beasts across the day face."""
    import math

    feats: list[dict] = []
    town_xy = {t[0]: (t[1], t[2]) for t in TOWNS}

    # Priority zones from save mine → animal/beast density pins
    if PRIORITY.is_file():
        try:
            prio = json.loads(PRIORITY.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            prio = {}
        for i, z in enumerate((prio.get("priority_locales") or [])[:40]):
            zx, zy = float(z["x"]), float(z["y"])
            lon, lat = zone_to_lonlat(zx, zy)
            # slight spiral jitter so markers don't stack
            ang = i * math.pi * (3 - 5**0.5)
            jitter = 0.04
            lon += jitter * math.cos(ang)
            lat += jitter * math.sin(ang)
            feats.append(
                {
                    "type": "Feature",
                    "geometry": {"type": "Point", "coordinates": [lon, lat]},
                    "properties": {
                        "id": f"life-zone-{z['zone']}",
                        "name": z["zone"],
                        "kind": "kenshi-locale",
                        "life": "locale",
                        "heat": z.get("heat"),
                        "town": z.get("nearest_town"),
                        "zx": zx,
                        "zy": zy,
                        "moon": "ganymede",
                        "layer": "kenshi-life",
                    },
                }
            )
        for i, t in enumerate((prio.get("town_heat") or [])[:15]):
            name = t.get("town")
            if not name or name not in town_xy:
                continue
            zx, zy = town_xy[name]
            lon, lat = zone_to_lonlat(zx, zy)
            feats.append(
                {
                    "type": "Feature",
                    "geometry": {"type": "Point", "coordinates": [lon, lat]},
                    "properties": {
                        "id": f"life-town-heat-{name.lower().replace(' ', '-')}",
                        "name": name,
                        "kind": "kenshi-faction-heat",
                        "life": "faction",
                        "heat": t.get("heat"),
                        "zones": t.get("zones"),
                        "moon": "ganymede",
                        "layer": "kenshi-life",
                    },
                }
            )

    # Faction / beast aggregates from @ saves (platoon name stems)
    if SAVE_SLIM.is_file():
        try:
            slim = json.loads(SAVE_SLIM.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            slim = {}
        # Prefer widest @ save centroid for beast ring
        at = [s for s in (slim.get("saves") or []) if s.get("is_at")]
        at.sort(key=lambda s: -(s.get("zone_count") or 0))
        anchor = at[0] if at else None
        # Known faction / beast seats around Hub with spacing
        rings = [
            ("Shek Kingdom", "faction", 18.0, 35.0),
            ("United Cities", "faction", 28.0, 34.0),
            ("Holy Nation", "faction", 17.0, 27.0),
            ("Western Hive", "faction", 15.0, 40.0),
            ("Slave Traders", "faction", 32.0, 42.0),
            ("Tech Hunters", "faction", 25.0, 22.0),
            ("Swampers", "faction", 22.0, 40.0),
            ("Wolves", "beast", 12.0, 40.0),
            ("Spiders", "beast", 16.0, 32.0),
            ("Crab Raiders", "beast", 30.0, 20.0),
            ("Gorillos", "beast", 24.0, 28.0),
            ("Skimmers", "beast", 21.0, 26.0),
            ("Fishmen", "beast", 26.0, 42.0),
            ("Herbivores", "beast", 22.0, 30.0),
            ("Pack Beasts", "beast", 19.0, 28.0),
            ("Drifters", "squad", 20.0, 32.5),
            ("Nameless", "squad", 20.5, 33.0),
            ("Mercenary Guild", "squad", 21.0, 32.0),
        ]
        for i, (name, life, zx, zy) in enumerate(rings):
            lon, lat = zone_to_lonlat(zx, zy)
            # push outward a hair from centroid so markers breathe
            lon += 0.06 * math.cos(i * 0.7)
            lat += 0.06 * math.sin(i * 0.7)
            feats.append(
                {
                    "type": "Feature",
                    "geometry": {"type": "Point", "coordinates": [lon, lat]},
                    "properties": {
                        "id": f"life-{life}-{name.lower().replace(' ', '-')}",
                        "name": name,
                        "kind": f"kenshi-{life}",
                        "life": life,
                        "zx": zx,
                        "zy": zy,
                        "anchor_save": anchor.get("name") if anchor else None,
                        "moon": "ganymede",
                        "layer": "kenshi-life",
                    },
                }
            )

    # Live squad members already added in world layer; mirror as life too if present
    for i, m in enumerate(live.get("squad") or []):
        zx, zy = m.get("zx"), m.get("zy")
        if zx is None or zy is None:
            continue
        lon, lat = zone_to_lonlat(float(zx), float(zy))
        feats.append(
            {
                "type": "Feature",
                "geometry": {"type": "Point", "coordinates": [lon, lat]},
                "properties": {
                    "id": f"life-squad-live-{i}",
                    "name": m.get("name") or f"squad-{i}",
                    "kind": "kenshi-squad",
                    "life": "squad",
                    "zx": zx,
                    "zy": zy,
                    "moon": "ganymede",
                    "layer": "kenshi-life",
                },
            }
        )
    return feats


if __name__ == "__main__":
    raise SystemExit(main())
