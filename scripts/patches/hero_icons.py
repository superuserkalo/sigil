#!/usr/bin/env python3
"""Copy small hero portraits for the patch pages and map hero ids to them.

The pictures are the Locker's 64 x 64 chip icons in rust/crates/desktop/assets/locker/
hero_portraits/chip-icons (Valve's art, as Grimoire distributes it; see docs/provenance.md).
This copies each one a hero of the newest build has to site/img/heroes/<slug>.webp and writes
scripts/patches/hero_icons.json ({hero id: "/img/heroes/<slug>.webp"}), which generate.py reads.

Run it by hand when a hero is added and the Locker has its art; the scheduled job never does.

    python3 scripts/patches/hero_icons.py --git-dir .scratch/patches/src/repo.git
"""

import argparse
import json
import re
import shutil
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import enrich  # noqa: E402
import generate  # noqa: E402
import source  # noqa: E402

ROOT = HERE.parent.parent
CHIPS = ROOT / "rust" / "crates" / "desktop" / "assets" / "locker" / "hero_portraits" / "chip-icons"
OUT = ROOT / "site" / "img" / "heroes"


def chip_name(name):
    """The Locker's file name for a hero name: "Mo & Krill" is mo_and_krill.webp."""
    return re.sub(r"[^a-z0-9]+", "_", name.lower().replace("&", "and")).strip("_") + ".webp"


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--git-dir", help="read a local bare clone instead of GitHub")
    args = ap.parse_args(argv)
    src = source.LocalGitSource(args.git_dir) if args.git_dir else source.GitHubSource()
    data = list(generate.gamedata.DATA_FILES.values())
    newest = src.builds(data[:1], since=None)[-1] if args.git_dir else \
        sorted(src.commits(data[:1]), key=lambda c: c["date"])[-1]
    snap = generate.Reader(src).snapshot(newest["sha"])
    OUT.mkdir(parents=True, exist_ok=True)
    mapping, missing = {}, []
    for key, hero in sorted(snap["heroes"].items()):
        if not hero["playable"]:
            continue
        chip = CHIPS / chip_name(hero["name"])
        if not chip.exists():
            missing.append(hero["name"])
            continue
        slug = enrich.slug(hero["name"])
        shutil.copyfile(chip, OUT / f"{slug}.webp")
        mapping[key] = f"/img/heroes/{slug}.webp"
    (HERE / "hero_icons.json").write_text(json.dumps(mapping, indent=1, sort_keys=True) + "\n")
    size = sum(f.stat().st_size for f in OUT.glob("*.webp"))
    print(f"{len(mapping)} hero icons, {size} bytes; no art for: {', '.join(missing) or 'none'}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
