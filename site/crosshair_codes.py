"""The crosshair gallery on /deadlock-crosshair-codes, for build.py.

A port of the parts of configs-crosshair.js the gallery needs (the convar set, the console line and
the HUD layout), so each preview is drawn at build time as inline SVG from the same numbers the
config builder's canvas uses, and the page needs no script to show it. The crosshairs are the ones
in site/data/configs/crosshairs.json (Sigil's own, flagged `official`); their `DL.` share codes are
in crosshair-codes.json (scripts/site-crosshair-codes.py). Every name from the data is escaped.
site/test/crosshair_codes_test.py checks the layout against configs-crosshair.js.
"""

import json
import math
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DATA = ROOT / "data" / "configs"

# [field, convar suffix, kind, min, max], as configs-crosshair.js FIELDS.
FIELDS = [
    ("pipGap", "pip_gap", "int", 0, 64),
    ("pipGapStatic", "pip_gap_static", "bool", 0, 0),
    ("pipHeight", "pip_height", "int", 0, 64),
    ("pipWidth", "pip_width", "int", 0, 64),
    ("pipOpacity", "pip_opacity", "opacity", 0, 1),
    ("pipOutlineBorder", "pip_outline_border", "int", 0, 16),
    ("pipOutlineGap", "pip_outline_gap", "int", 0, 16),
    ("pipOutlineOpacity", "pip_outline_opacity", "opacity", 0, 1),
    ("dotSize", "dot_size", "int", 0, 64),
    ("dotOpacity", "dot_opacity", "opacity", 0, 1),
    ("dotOutlineBorder", "dot_outline_border", "int", 0, 16),
    ("dotOutlineGap", "dot_outline_gap", "int", 0, 16),
    ("dotOutlineOpacity", "dot_outline_opacity", "opacity", 0, 1),
    ("colorR", "color_r", "int", 0, 255),
    ("colorG", "color_g", "int", 0, 255),
    ("colorB", "color_b", "int", 0, 255),
    ("outlineColorR", "outline_color_r", "int", 0, 255),
    ("outlineColorG", "outline_color_g", "int", 0, 255),
    ("outlineColorB", "outline_color_b", "int", 0, 255),
    ("disableHeroSpecificCrosshairs", "disable_hero_specific_crosshairs", "bool", 0, 0),
]

DEFAULTS = {
    "pipGap": 5, "pipGapStatic": True, "pipHeight": 10, "pipWidth": 2, "pipOpacity": 1, "pipOutlineBorder": 1,
    "pipOutlineGap": 0, "pipOutlineOpacity": 1, "dotOpacity": 0, "dotSize": 8, "dotOutlineBorder": 2,
    "dotOutlineGap": 0, "dotOutlineOpacity": 0, "colorR": 0, "colorG": 255, "colorB": 0, "outlineColorR": 0,
    "outlineColorG": 0, "outlineColorB": 0, "disableHeroSpecificCrosshairs": False,
}

# The preview: a square of this many 1080p layout units around the centre, drawn at 2 device
# pixels per unit (the builder's 2x zoom), on the builder's dark backdrop.
VIEW = 72
ZOOM = 2
BACKDROP = "#1c1c1c"


def _round_half_up(x):
    return math.floor(x + 0.5)


def normalize(raw):
    """configs-crosshair.js normalize then clamp: every field present, in range."""
    out = {}
    for field, snake, kind, lo, hi in FIELDS:
        v = raw.get(field, raw.get(snake, DEFAULTS[field])) if isinstance(raw, dict) else DEFAULTS[field]
        if kind == "bool":
            out[field] = v is True or v == "true" or v == 1
            continue
        try:
            v = float(v)
        except (TypeError, ValueError):
            v = float(DEFAULTS[field])
        if not math.isfinite(v):
            v = float(DEFAULTS[field])
        v = min(hi, max(lo, v))
        out[field] = int(_round_half_up(v)) if kind == "int" else _round_half_up(v * 100) / 100
    return out


def commands(c):
    """The full convar set, as Crosshair::commands writes it."""
    lines = []
    for field, snake, kind, _, _ in FIELDS:
        v = c[field]
        text = ("true" if v else "false") if kind == "bool" else f"{v:.2f}" if kind == "opacity" else str(int(v))
        lines.append(f"citadel_crosshair_{snake} {text}")
    return lines


def console_line(c):
    """Every command on one line: the in-game console runs only the first line of a paste."""
    return "; ".join(commands(c))


def _f(x):
    """Round to an f32, as Math.fround and the Rust original do."""
    return struct.unpack("f", struct.pack("f", x))[0]


def _round_away(x):
    """Rust's f32 round: half away from zero."""
    return -_round_half_up(-x) if x < 0 else _round_half_up(x)


def layout(c, scale=1.0):
    """Crosshair::layout: 1080p layout units scaled once to pixels. Rects are dicts x, y, w, h."""
    f = _f
    scale = f(scale)
    pip_width = f(max(0, c["pipWidth"]))
    pip_height = f(max(0, c["pipHeight"]))
    gap = f(max(0, c["pipGap"]))
    outline_gap = f(max(0, c["pipOutlineGap"]))
    outline_border = f(max(0, c["pipOutlineBorder"]))
    dot = f(max(0, c["dotSize"]))
    dot_gap = f(max(0, c["dotOutlineGap"]))
    dot_border = f(max(0, c["dotOutlineBorder"]))
    distance = f(4 + gap)

    def dev(v):
        return _round_away(f(v * scale))

    def edge(centre, size):
        return _round_away(f(f(centre * scale) - f(size / 2)))

    if pip_width > 0 and pip_height > 0:
        specs = [(0, -distance, pip_width, pip_height), (0, distance, pip_width, pip_height),
                 (-distance, 0, pip_height, pip_width), (distance, 0, pip_height, pip_width)]
    else:
        specs = [(0, 0, 0, 0)] * 4

    def rect(cx, cy, w, h, grow):
        width = dev(f(w + grow))
        height = dev(f(h + grow))
        return {"x": edge(cx, width), "y": edge(cy, height), "w": width, "h": height}

    pip_grow = f(outline_gap + f(2 * outline_border))
    dot_grow = f(dot_gap + f(2 * dot_border))
    reach_pips = f(f(f(distance + f(pip_height / 2)) + f(outline_gap / 2)) + outline_border)
    reach_dot = f(f(f(dot + dot_gap) / 2) + dot_border)
    return {
        "pips": [rect(*s, 0) for s in specs],
        "pipOutlines": [rect(*s, pip_grow) for s in specs],
        "pipOutlineBorder": dev(outline_border),
        "dot": rect(0, 0, dot, dot, 0),
        "dotOutline": rect(0, 0, dot, dot, dot_grow),
        "dotOutlineBorder": dev(dot_border),
        "reach": f(max(reach_pips, reach_dot) + 4),
    }


def _num(v):
    return str(int(v)) if float(v) == int(v) else f"{v:g}"


def svg(c, label):
    """The crosshair drawn as configs.js paint() draws it on the canvas: the outline as four
    border strips, then the pips, then the dot outline and the dot, each a filled rectangle."""
    lay = layout(c, 1)
    half = VIEW // 2
    parts = []

    def fill(r, g, b, a):
        return f'fill="rgb({r},{g},{b})"' + (f' fill-opacity="{_num(a)}"' if a < 1 else "")

    def box(x, y, w, h, paint):
        if w > 0 and h > 0:
            parts.append(f'<rect x="{_num(x)}" y="{_num(y)}" width="{_num(w)}" height="{_num(h)}" {paint}/>')

    def outline(r, border, a):
        if border <= 0 or a <= 0:
            return
        paint = fill(c["outlineColorR"], c["outlineColorG"], c["outlineColorB"], a)
        box(r["x"], r["y"], r["w"], border, paint)
        box(r["x"], r["y"] + r["h"] - border, r["w"], border, paint)
        box(r["x"], r["y"] + border, border, r["h"] - 2 * border, paint)
        box(r["x"] + r["w"] - border, r["y"] + border, border, r["h"] - 2 * border, paint)

    if c["pipWidth"] > 0 and c["pipHeight"] > 0:
        for r in lay["pipOutlines"]:
            outline(r, lay["pipOutlineBorder"], c["pipOutlineOpacity"])
        if c["pipOpacity"] > 0:
            paint = fill(c["colorR"], c["colorG"], c["colorB"], c["pipOpacity"])
            for r in lay["pips"]:
                box(r["x"], r["y"], r["w"], r["h"], paint)
    if c["dotSize"] > 0:
        outline(lay["dotOutline"], lay["dotOutlineBorder"], c["dotOutlineOpacity"])
        if c["dotOpacity"] > 0:
            d = lay["dot"]
            box(d["x"], d["y"], d["w"], d["h"], fill(c["colorR"], c["colorG"], c["colorB"], c["dotOpacity"]))
    size = VIEW * ZOOM
    return (f'<svg class="xh__pic" viewBox="{-half} {-half} {VIEW} {VIEW}" width="{size}" height="{size}" '
            f'shape-rendering="crispEdges" role="img" aria-label="{label}" data-probe-ok="overlap">'
            f'<rect x="{-half}" y="{-half}" width="{VIEW}" height="{VIEW}" fill="{BACKDROP}"/>'
            + "".join(parts) + "</svg>")


def load():
    """[(id, name, settings, code)] in the data's order. A crosshair without a code keeps its
    console line; the code is left out rather than guessed."""
    path = DATA / "crosshairs.json"
    if not path.exists():
        return []
    rows = json.loads(path.read_text()).get("crosshairs") or []
    codes_path = DATA / "crosshair-codes.json"
    codes = json.loads(codes_path.read_text()).get("codes", {}) if codes_path.exists() else {}
    out = []
    for r in rows:
        if not isinstance(r, dict) or not r.get("id") or not r.get("name"):
            continue
        code = codes.get(r["id"], "")
        if not (isinstance(code, str) and code.startswith("DL.")):
            code = ""
        out.append((str(r["id"]), str(r["name"]), normalize(r.get("config") or {}), code))
    return out


def _slug(text):
    return "".join(ch if ch.isalnum() else "-" for ch in text.lower()).strip("-")


def gallery_html(esc):
    """The gallery: one card per crosshair with its preview, its name, the console line and the
    share code. The text sits in the page (selectable without script); site.js shows the Copy
    buttons."""
    cards = []
    for cid, name, c, code in load():
        hid = "xh-" + _slug(cid)
        line = console_line(c)
        copy = (f'<button type="button" class="linkbtn" data-copy="#{hid}-line" hidden>Copy console line</button>')
        rows = [f'<p class="xh__k" id="{hid}-line-k">Console line</p>'
                f'<pre class="xh__pre" aria-labelledby="{hid}-line-k"><code id="{hid}-line">{esc(line)}</code></pre>']
        if code:
            copy += f'<button type="button" class="linkbtn" data-copy="#{hid}-code" hidden>Copy code</button>'
            rows.append(f'<p class="xh__k" id="{hid}-code-k">Share code</p>'
                        f'<pre class="xh__pre" aria-labelledby="{hid}-code-k"><code id="{hid}-code">{esc(code)}</code></pre>')
        cards.append(
            f'<li class="xh" id="{hid}">{svg(c, esc("Preview of the " + name + " crosshair"))}'
            f'<div class="xh__b"><h3 class="xh__n">{esc(name)}</h3><p class="xh__acts">{copy}</p>'
            f'<details class="fold xh__more"><summary><span>Show the line{" and the code" if code else ""}</span>'
            f'<span class="qa__mark" aria-hidden="true"></span></summary>{"".join(rows)}</details></div></li>')
    return f'<ul class="xh-grid" id="gallery-list">{"".join(cards)}</ul>' if cards else ""


def gallery_md():
    out = []
    for _, name, c, code in load():
        out.append(f"### {name}\n\nConsole line:\n\n```\n{console_line(c)}\n```\n")
        if code:
            out.append(f"Share code:\n\n```\n{code}\n```\n")
    return "\n".join(out)
