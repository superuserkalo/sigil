#!/usr/bin/env python3
"""Make the smaller WebP copies the site's srcset lists (site/build.py, srcset_attrs).

Every screenshot the site shows (a /img/<name>.webp named in site/build.py or site/content/*.md)
gets copies 640 and 960 px wide, and 1200 px when the original is 2000 px or wider, each written
next to it as /img/<name>-<width>.webp. Phones then fetch a copy close to the size they show
instead of the full screenshot. A width the original does not exceed is skipped.

Existing copies are left alone, so a second run changes nothing; pass --force to make them again
(after replacing a screenshot, run it with --force or delete that screenshot's copies first).
Needs cwebp (brew install webp). Quality 85 with sharp YUV keeps the text in the screenshots as
crisp as the originals.

    python3 scripts/site-image-variants.py [--force]
"""
import re
import shutil
import struct
import subprocess
import sys
from pathlib import Path

SITE = Path(__file__).resolve().parent.parent / "site"
WIDTHS = (640, 960)
WIDE_WIDTH, WIDE_FROM = 1200, 2000
CWEBP = ["cwebp", "-quiet", "-q", "85", "-m", "6", "-sharp_yuv", "-metadata", "none"]


def webp_width(path):
    data = path.read_bytes()[:40]
    chunk = data[12:16]
    if chunk == b"VP8X":
        return 1 + int.from_bytes(data[24:27], "little")
    if chunk == b"VP8 ":
        return struct.unpack("<H", data[26:28])[0] & 0x3FFF
    if chunk == b"VP8L":
        return (int.from_bytes(data[21:25], "little") & 0x3FFF) + 1
    raise ValueError(f"not a WebP: {path}")


def sources():
    texts = [(SITE / "build.py").read_text()] + [p.read_text() for p in sorted((SITE / "content").glob("*.md"))]
    names = set()
    for text in texts:
        names.update(re.findall(r"/img/([a-z0-9-]+)\.webp", text))
    # A name ending in -<digits> is itself a copy (hero-v2-1200).
    return sorted(n for n in names if not re.search(r"-\d+$", n))


def main():
    force = "--force" in sys.argv[1:]
    if not shutil.which("cwebp"):
        sys.exit("cwebp not found: brew install webp")
    made = 0
    for name in sources():
        src = SITE / "img" / f"{name}.webp"
        if not src.exists():
            continue
        width = webp_width(src)
        targets = list(WIDTHS) + ([WIDE_WIDTH] if width >= WIDE_FROM else [])
        for w in targets:
            if w >= width:
                continue
            out = SITE / "img" / f"{name}-{w}.webp"
            if out.exists() and not force:
                continue
            subprocess.run(CWEBP + ["-resize", str(w), "0", str(src), "-o", str(out)], check=True)
            print(f"{out.relative_to(SITE)}  {out.stat().st_size:>7} bytes  (from {src.stat().st_size})")
            made += 1
    print(f"made {made} copies")


if __name__ == "__main__":
    main()
