#!/usr/bin/env python3
"""Fetch small ability and item icons for the patch pages, once, by hand.

Reads the abilities and items that appear in site/data/patches/*.json, looks up their pictures
in deadlock-api's public asset list (https://api.deadlock-api.com/v1/assets/items, which points
at assets-bucket.deadlock-api.com), downloads only those, and writes 64 x 64 WebP files to
site/img/abilities/<key>.webp and site/img/items/<key>.webp plus scripts/patches/game_icons.json
({key: "/img/..."}), which generate.py reads. The site never loads them from deadlock-api.

The pictures are Valve's game art, which deadlock-api redistributes from the game files, on the
same basis as the hero portraits (docs/provenance.md). The scheduled job never runs this.
Needs ImageMagick (`magick`). Fetched data is untrusted: fixed hosts, size caps, the image is
re-encoded and nothing in it is run.

    python3 scripts/patches/game_icons.py
"""

import argparse
import json
import re
import subprocess
import sys
import tempfile
import urllib.parse
import urllib.request
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent.parent
DATA = ROOT / "site" / "data" / "patches"
OUT = ROOT / "site" / "img"
LIST_URL = "https://api.deadlock-api.com/v1/assets/items"
HOSTS = {"api.deadlock-api.com", "assets-bucket.deadlock-api.com"}
SIZE = 64
_KEY = re.compile(r"^[a-z0-9_]{1,80}$")


def get(url, cap):
    parts = urllib.parse.urlsplit(url)
    if parts.scheme != "https" or parts.hostname not in HOSTS or parts.port or parts.username:
        raise ValueError(f"host not allowed: {parts.hostname}")
    req = urllib.request.Request(url, headers={"User-Agent": "python-urllib"})
    with urllib.request.urlopen(req, timeout=60) as resp:
        data = resp.read(cap + 1)
    if len(data) > cap:
        raise ValueError("too large")
    return data


def wanted(data_dir):
    """({ability keys}, {item keys}) that appear in the patch data."""
    abilities, items = set(), set()
    for f in sorted(Path(data_dir).glob("*.json")):
        if f.name in ("index.json", "builds.json"):
            continue
        p = json.loads(f.read_text())
        for c in p.get("changes", []):
            if c["group"] == "items":
                items.add(c["entity"])
            elif c["group"] in ("heroes", "general") and c.get("section") not in (
                    None, "base", "hero", "game") and _KEY.match(c["section"]):
                abilities.add(c["section"])
    return abilities, items


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--data", default=str(DATA))
    args = ap.parse_args(argv)
    abilities, items = wanted(args.data)
    catalog = json.loads(get(LIST_URL, 32 * 1024 * 1024))
    urls = {}
    for it in catalog:
        key = it.get("class_name")
        if not isinstance(key, str) or not _KEY.match(key):
            continue
        if key in items and it.get("type") == "upgrade":
            urls[key] = ("items", it.get("shop_image_webp") or it.get("image_webp"))
        elif key in abilities and it.get("type") in ("ability", "weapon"):
            urls[key] = ("abilities", it.get("image_webp"))
    mapping, missing, size = {}, [], 0
    with tempfile.TemporaryDirectory() as tmp:
        for key in sorted(urls):
            kind, url = urls[key]
            if not isinstance(url, str):
                missing.append(key)
                continue
            try:
                raw = get(url, 4 * 1024 * 1024)
            except Exception as exc:  # one bad picture does not stop the rest
                print(f"skip {key}: {exc.__class__.__name__}", file=sys.stderr)
                missing.append(key)
                continue
            if raw[:4] == b"RIFF" and raw[8:12] == b"WEBP":
                fmt = "webp"
            elif raw[:8] == b"\x89PNG\r\n\x1a\n":
                fmt = "png"
            else:
                print(f"skip {key}: not a WebP or PNG picture", file=sys.stderr)
                missing.append(key)
                continue
            src = Path(tmp) / f"in.{fmt}"
            src.write_bytes(raw)
            dest = OUT / kind / f"{key}.webp"
            dest.parent.mkdir(parents=True, exist_ok=True)
            done = subprocess.run(["magick", f"{fmt}:{src}", "-strip", "-resize",
                                   f"{SIZE}x{SIZE}", "-quality", "80", "-define",
                                   "webp:method=6", str(dest)], capture_output=True)
            if done.returncode != 0:
                print(f"skip {key}: could not convert", file=sys.stderr)
                missing.append(key)
                dest.unlink(missing_ok=True)
                continue
            size += dest.stat().st_size
            mapping[key] = f"/img/{kind}/{key}.webp"
    (HERE / "game_icons.json").write_text(json.dumps(mapping, indent=1, sort_keys=True) + "\n")
    print(f"{len(mapping)} icons, {size} bytes; wanted {len(abilities)} abilities and "
          f"{len(items)} items; no picture for {len(abilities | items) - len(mapping)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
