#!/usr/bin/env python3
"""Write site/data/configs/crosshair-codes.json: the game's `DL.` share code for each crosshair in
site/data/configs/crosshairs.json, for the gallery on sigilmods.app/deadlock-crosshair-codes.

The codes are made the way Sigil's Copy code makes them (`deadlock_core::crosshair::fetch_share_code`):
a GET to api.deadlock-api.com with the crosshair's values and nothing else. Each code is then decoded
again through the same service and kept only when every value comes back as it went in. Run it by
hand after crosshairs.json changes (scripts/export-site-configs.sh does), then review and commit.
The site build reads the file and never calls the network.

    python3 -I scripts/site-crosshair-codes.py
"""

import json
import sys
import time
import urllib.parse
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "site" / "data" / "configs"
ENCODE = "https://api.deadlock-api.com/v1/crosshair/settings/code"
DECODE = "https://api.deadlock-api.com/v1/crosshair/code/settings"

# (share code name, crosshairs.json name, kind), in Crosshair::share_code_query's order.
FIELDS = [
    ("pip_gap", "pipGap", "int"), ("pip_gap_static", "pipGapStatic", "bool"),
    ("pip_height", "pipHeight", "int"), ("pip_width", "pipWidth", "int"),
    ("pip_opacity", "pipOpacity", "float"), ("pip_outline_border", "pipOutlineBorder", "int"),
    ("pip_outline_gap", "pipOutlineGap", "int"), ("pip_outline_opacity", "pipOutlineOpacity", "float"),
    ("dot_size", "dotSize", "int"), ("dot_opacity", "dotOpacity", "float"),
    ("dot_outline_border", "dotOutlineBorder", "int"), ("dot_outline_gap", "dotOutlineGap", "int"),
    ("dot_outline_opacity", "dotOutlineOpacity", "float"),
    ("color_r", "colorR", "int"), ("color_g", "colorG", "int"), ("color_b", "colorB", "int"),
    ("outline_color_r", "outlineColorR", "int"), ("outline_color_g", "outlineColorG", "int"),
    ("outline_color_b", "outlineColorB", "int"),
]


def text(value, kind):
    """A value as Rust's share_code_query writes it: `1` and `0.7`, not `1.00`."""
    if kind == "bool":
        return "true" if value else "false"
    if kind == "float":
        v = round(float(value) * 100) / 100
        return str(int(v)) if v == int(v) else repr(v)
    return str(int(value))


def get(url, query):
    req = urllib.request.Request(url + "?" + urllib.parse.urlencode(query),
                                 headers={"User-Agent": "sigil-site-export", "Accept": "application/json"})
    with urllib.request.urlopen(req, timeout=20) as res:
        return json.loads(res.read().decode("utf-8"))


def same(decoded, config):
    for name, field, kind in FIELDS:
        got = decoded.get(name)
        if kind == "bool":
            if bool(got) != bool(config[field]):
                return False
        elif got is None or abs(float(got) - float(config[field])) > 0.005:
            return False
    return True


def main():
    crosshairs = json.loads((DATA / "crosshairs.json").read_text())["crosshairs"]
    codes = {}
    for c in crosshairs:
        query = [("themed", "false")] + [(n, text(c["config"][f], k)) for n, f, k in FIELDS]
        code = get(ENCODE, query).get("code", "")
        if not (code.startswith("DL.") and len(code) > 8):
            sys.exit(f"{c['id']}: no code in the reply")
        time.sleep(0.5)
        if not same(get(DECODE, [("code", code)]), c["config"]):
            sys.exit(f"{c['id']}: the code does not decode to the same crosshair")
        codes[c["id"]] = code
        time.sleep(0.5)
    out = {"note": "The game's DL. share code for each crosshair in crosshairs.json, made through "
                   "api.deadlock-api.com and checked by decoding it again (scripts/site-crosshair-codes.py).",
           "codes": codes}
    (DATA / "crosshair-codes.json").write_text(json.dumps(out, indent=1, sort_keys=True) + "\n")
    print(f"Wrote {len(codes)} codes to {DATA / 'crosshair-codes.json'}")


if __name__ == "__main__":
    main()
