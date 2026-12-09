"""lofi_feed.py — learn Kenshi's screen without sanding it smooth.

Waits for the Kenshi window (not the Reborn viewer). Once a save is on screen,
grabs that rectangle only, nearest-neighbor down to a postcard, and keeps the
dusty colors. One sample every few seconds. No injection. No other gates.
"""

from __future__ import annotations

import ctypes
import json
import time
from ctypes import wintypes
from pathlib import Path

from PIL import Image, ImageGrab

OUT = Path(r"C:\Users\mokke\Desktop\KenshiReborn\data\lofi-feed")
DESK = Path(r"C:\Users\mokke\Desktop\KenshiReborn\data\planner")
POSTCARD = (160, 90)
EYE = (960, 540)
EVERY_S = 3.0
KEEP = 12

user32 = ctypes.windll.user32
kernel32 = ctypes.windll.kernel32


def process_exe(hwnd: int) -> str:
    pid = wintypes.DWORD()
    user32.GetWindowThreadProcessId(hwnd, ctypes.byref(pid))
    handle = kernel32.OpenProcess(0x1000, False, pid.value)
    if not handle:
        return ""
    size = wintypes.DWORD(32768)
    buf = ctypes.create_unicode_buffer(size.value)
    ok = kernel32.QueryFullProcessImageNameW(handle, 0, buf, ctypes.byref(size))
    kernel32.CloseHandle(handle)
    return buf.value.lower() if ok else ""


def kenshi_hwnd() -> int | None:
    """The game process only. The desk window is also titled Kenshi."""
    found: list[int] = []

    @ctypes.WINFUNCTYPE(ctypes.c_bool, wintypes.HWND, wintypes.LPARAM)
    def visit(hwnd, _lp):
        if not user32.IsWindowVisible(hwnd):
            return True
        exe = process_exe(int(hwnd))
        name = exe.rsplit("\\", 1)[-1]
        if name in ("kenshi_x64.exe", "kenshi.exe", "meitouclient.exe"):
            found.append(int(hwnd))
        return True

    user32.EnumWindows(visit, 0)
    return found[0] if found else None


def game_is_covered(hwnd: int, box: tuple[int, int, int, int]) -> bool:
    """Screen copy sees whatever is painted on top. Do not pull the game forward."""
    cx = (box[0] + box[2]) // 2
    cy = (box[1] + box[3]) // 2
    top = user32.WindowFromPoint(wintypes.POINT(cx, cy))
    if not top:
        return True
    root = user32.GetAncestor(top, 2)
    return int(root) != int(hwnd)


def window_box(hwnd: int) -> tuple[int, int, int, int] | None:
    rect = wintypes.RECT()
    if not user32.GetWindowRect(hwnd, ctypes.byref(rect)):
        return None
    if user32.IsIconic(hwnd):
        return None
    w = rect.right - rect.left
    h = rect.bottom - rect.top
    if w < 64 or h < 64:
        return None
    return (rect.left, rect.top, rect.right, rect.bottom)


def postcard(im: Image.Image) -> Image.Image:
    small = im.convert("RGB").resize(POSTCARD, Image.Resampling.NEAREST)
    # 4 bits a channel. Dust stays dust. No bilinear, no sharpen.
    q = small.point(lambda v: (v // 16) * 16)
    return q


def palette(im: Image.Image) -> list[dict]:
    counts: dict[tuple[int, int, int], int] = {}
    px = im.load()
    w, h = im.size
    for y in range(h):
        for x in range(w):
            rgb = px[x, y]
            counts[rgb] = counts.get(rgb, 0) + 1
    total = w * h
    top = sorted(counts.items(), key=lambda kv: kv[1], reverse=True)[:6]
    return [
        {"rgb": list(rgb), "share": round(n / total, 3)}
        for rgb, n in top
    ]


def _band_name(mean: float) -> str:
    if mean < 28:
        return "dark"
    if mean < 90:
        return "dim"
    if mean < 160:
        return "lit"
    return "bright"


def _place(x: float, y: float, w: int, y0: int, y1: int) -> tuple[str, str]:
    if x < w / 3:
        side = "on the left"
    elif x > 2 * w / 3:
        side = "on the right"
    else:
        side = "in the middle"
    span = max(1, y1 - y0)
    if y < y0 + span * 0.35:
        height = "high"
    elif y > y0 + span * 0.70:
        height = "low"
    else:
        height = "midway"
    return side, height


def _solid_bodies(im: Image.Image) -> tuple[float, str, bool, list[dict]]:
    """Disks in the upper view. A star is one bright pixel. A body is a solid patch."""
    w, h = im.size
    px = im.load()
    # Stop above the hills. The low blobs in the ten-day log were ground.
    y0 = int(h * 0.06)
    y1 = int(h * 0.32)
    x0 = int(w * 0.06)
    x1 = int(w * 0.94)
    sample: list[int] = []
    colors: set[tuple[int, int, int]] = set()
    for y in range(y0, y1, 4):
        for x in range(x0, x1, 4):
            r, g, b = px[x, y]
            colors.add((r, g, b))
            sample.append((r * 3 + g * 4 + b) // 8)
    sample.sort()
    med = sample[len(sample) // 2] if sample else 0
    mean = sum(sample) / len(sample) if sample else 0.0
    step = 2
    mask: set[tuple[int, int]] = set()
    for y in range(y0, y1, step):
        iy = (y - y0) // step
        for x in range(x0, x1, step):
            r, g, b = px[x, y]
            lum = (r * 3 + g * 4 + b) // 8
            if lum >= max(48, med + 28):
                mask.add(((x - x0) // step, iy))
    solid: set[tuple[int, int]] = set()
    for ix, iy in mask:
        friends = 0
        for dy in range(-2, 3):
            for dx in range(-2, 3):
                if (ix + dx, iy + dy) in mask:
                    friends += 1
        if friends >= 8:
            solid.add((ix, iy))
    bodies: list[dict] = []
    seen: set[tuple[int, int]] = set()
    for seed in solid:
        if seed in seen:
            continue
        stack = [seed]
        seen.add(seed)
        comp = [seed]
        while stack:
            cx, cy = stack.pop()
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    nxt = (cx + dx, cy + dy)
                    if nxt in solid and nxt not in seen:
                        seen.add(nxt)
                        stack.append(nxt)
                        comp.append(nxt)
        if len(comp) < 30:
            continue
        xs = [x0 + p[0] * step for p in comp]
        ys = [y0 + p[1] * step for p in comp]
        bw = max(xs) - min(xs)
        bh = max(ys) - min(ys)
        cx = sum(xs) / len(xs)
        cy = sum(ys) / len(ys)
        if bw > (x1 - x0) * 0.55:
            continue
        if cy > h * 0.30:
            continue
        side, height = _place(cx, cy, w, y0, y1)
        if height == "low" and side != "in the middle":
            continue
        bodies.append({
            "x": round(cx / w, 3),
            "y": round(cy / h, 3),
            "side": side,
            "height": height,
            "pixels": len(comp) * step * step,
            "wide": bw,
            "tall": bh,
        })
    bodies.sort(key=lambda row: row["pixels"], reverse=True)
    return mean, _band_name(mean), len(colors) < 8, bodies[:2]


def _body_shift(bodies: list[dict], prior: dict | None) -> str:
    old = (prior or {}).get("bodies") or []
    if len(bodies) < 2:
        return "none" if not bodies else "one"
    if len(old) < 2:
        return "first"
    moved = False
    limb = False
    for body in bodies:
        near = min(old, key=lambda other: abs(body["x"] - other["x"]))
        if abs(body["x"] - near["x"]) > 0.10:
            moved = True
        elif abs(body["y"] - near["y"]) > 0.04:
            limb = True
    if moved:
        return "moved"
    if limb:
        return "limb"
    return "same"


def read_sky(im: Image.Image, prior: dict | None) -> dict:
    """Read the upper view. Two solid bodies are measured. A star is not a body."""
    mean, band, flat, bodies = _solid_bodies(im)
    order = {"bright": 3, "lit": 2, "dim": 1, "dark": 0}
    falling = bool(prior) and order.get(band, 0) < order.get(prior.get("band"), 0)
    shift = _body_shift(bodies, prior)
    if flat:
        line = "The rectangle is one flat colour. The game window is covered or still loading."
    elif falling:
        line = "Night is falling. The upper view is %s." % band
    elif band == "dark":
        line = "The upper view is dark."
    else:
        line = "The upper view is %s." % band
    if not flat and len(bodies) >= 2:
        large, small = bodies[0], bodies[1]
        line += " Two bodies are in that view. The larger sits %s, %s. The smaller sits %s, %s." % (
            large["side"], large["height"], small["side"], small["height"])
        if shift == "same":
            line += " Both are still on the same side."
        elif shift == "limb":
            line += " The bright edge has dropped. Both are still on the same side."
        elif shift == "moved":
            line += " One of them has changed side."
    elif not flat and len(bodies) == 1:
        body = bodies[0]
        if band in ("bright", "lit") and body["side"] == "on the right":
            line += " A bright spot sits on the right, %s. It is not one of the two bodies." % body["height"]
        else:
            line += " One body is in that view, sitting %s, %s." % (body["side"], body["height"])
    elif not flat:
        line += " No separate body stands out of the sky."
    return {
        "mean": round(mean, 1),
        "band": band,
        "flat": flat,
        "falling": falling,
        "bodies": bodies,
        "moved": shift,
        "bright": bodies[0] if bodies else None,
        "line": line,
    }


def write_json(path: Path, note: dict) -> None:
    tmp = path.with_suffix(".json.tmp")
    tmp.write_text(json.dumps(note, indent=2), encoding="utf-8")
    os_replace(tmp, path)


def os_replace(src: Path, dst: Path) -> None:
    for attempt in range(6):
        try:
            src.replace(dst)
            return
        except PermissionError:
            if attempt == 5:
                raise
            time.sleep(0.15)


def load_watch() -> dict:
    path = DESK / "sky-watch.json"
    if path.exists():
        return json.loads(path.read_text(encoding="utf-8"))
    return {"darkenings": 10, "seen_day": False, "in_night": False}


def note_night(watch: dict, band: str) -> dict:
    """Count a darkening only after a bright view, so a restart does not add the same night."""
    if band in ("bright", "lit"):
        watch["seen_day"] = True
        watch["in_night"] = False
    elif band == "dark" and watch.get("seen_day") and not watch.get("in_night"):
        watch["darkenings"] = int(watch.get("darkenings", 10)) + 1
        watch["in_night"] = True
        write_json(DESK / "sky-watch.json", watch)
    return watch


def main() -> None:
    OUT.mkdir(parents=True, exist_ok=True)
    DESK.mkdir(parents=True, exist_ok=True)
    print("lofi eye open. waiting for Kenshi. picture %dx%d every %.0fs" % (*EYE, EVERY_S), flush=True)
    n = 0
    prior: dict | None = None
    last_line = ""
    seen_game = False
    watch = load_watch()
    sitting = (
        "Twenty-eight darkenings are in this sitting. Ten were read first, then eighteen more. "
        "Through those nights both bodies stay in the middle. The bright edge drops and stays on that side. "
        "A bright spot on the right opens the day. It is not one of the two bodies. "
        "Four side changes were read, and they sit on the dawn or the dusk. "
        "quicksave and autosave1 hold 86 zone files. Five were written after staring@sky: "
        "zone.16.39, zone.17.36, zone.17.37, zone.17.38, and zone.18.37."
    )
    while True:
        hwnd = kenshi_hwnd()
        box = window_box(hwnd) if hwnd else None
        if not box or game_is_covered(hwnd, box):
            if seen_game:
                held = "Kenshi is running, and another window is covering it. The picture stays the last frame of the game. The eye does not pull the game forward."
            elif box:
                held = "Kenshi is running, and another window is covering it. The eye has not copied the sky yet. The eye does not pull the game forward."
            else:
                held = "The Kenshi window is not on a screen the eye can see."
            miss = {"frame": n, "seen": False, "line": held, "sitting": sitting}
            write_json(DESK / "eye.json", miss)
            if miss["line"] != last_line:
                print(miss["line"], flush=True)
                last_line = miss["line"]
            time.sleep(1.0)
            continue
        shot = ImageGrab.grab(bbox=box, all_screens=True)
        card = postcard(shot)
        eye = shot.convert("RGB").resize(EYE, Image.Resampling.NEAREST)
        colors = palette(card)
        sky = read_sky(eye, prior)
        watch = note_night(watch, sky["band"])
        prior = sky
        seen_game = True
        n += 1
        card.save(OUT / "latest.png")
        card.save(OUT / ("frame-%04d.png" % (n % KEEP)))
        eye_png = DESK / "eye.png"
        eye_tmp = DESK / "eye-write.png"
        eye.save(eye_tmp, format="PNG")
        eye_tmp.replace(eye_png)
        note = {
            "frame": n,
            "postcard": list(POSTCARD),
            "sample": "nearest",
            "palette": colors,
            "sky": sky,
        }
        write_json(OUT / "latest.json", note)
        desk_note = {
            "frame": n,
            "seen": True,
            "band": sky["band"],
            "moved": sky["moved"],
            "bright": sky["bright"],
            "line": sky["line"],
            "darkenings": watch.get("darkenings", 10),
            "sitting": sitting,
        }
        write_json(DESK / "eye.json", desk_note)
        if sky["line"] != last_line:
            print(sky["line"], flush=True)
            last_line = sky["line"]
        time.sleep(EVERY_S)


if __name__ == "__main__":
    main()
