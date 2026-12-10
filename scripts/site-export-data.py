#!/usr/bin/env python3
"""Shape public data for site/data/configs (run by scripts/export-site-configs.sh).

Reads one JSON or text document on stdin and writes the site's compact JSON to stdout:

  crosshairs   Sigil's Worker crosshair list -> crosshairs.json
  commands     Valve's DumpSource2/commands.txt -> commands.json
  hudmods      GameBanana's Mod/Index for Deadlock's HUD category -> hud-mods.json
"""

import json
import re
import sys


def dump(value):
    json.dump(value, sys.stdout, separators=(",", ":"), ensure_ascii=False)
    sys.stdout.write("\n")


def crosshairs():
    data = json.load(sys.stdin)
    keep = [
        {"id": c["id"], "name": c["name"], "config": c["config"], "uses": c.get("uses", 0),
         "official": bool(c.get("official"))}
        for c in data.get("crosshairs", [])
    ]
    dump({"note": "Public crosshairs from Sigil's community library, most used first.", "crosshairs": keep})


def commands():
    # `name (flags)` lines, each followed by an indented description. Keep what a retail client
    # may run: not developmentonly, cheat or hidden.
    out = {}
    lines = sys.stdin.read().split("\n")
    for i, line in enumerate(lines):
        m = re.match(r"^([+\-]?[A-Za-z_][\w.]*) \(([^()]*)\)\s*$", line)
        if not m:
            continue
        flags = m.group(2).split()
        if any(f in flags for f in ("developmentonly", "cheat", "hidden")) or m.group(1).startswith("-"):
            continue
        desc = lines[i + 1].strip() if i + 1 < len(lines) else ""
        out[m.group(1)] = "" if desc == "<no description>" else desc
    dump({"note": "Console commands a retail client runs, as Valve's game data lists them "
                  "(DumpSource2/commands.txt via SteamTracking/GameTracking-Deadlock).", "commands": out})


def hudmods():
    data = json.load(sys.stdin)
    out = []
    for r in data.get("_aRecords", []):
        # Mods with content ratings, hidden previews or marked obsolete stay off the site.
        if (r.get("_sModelName") != "Mod" or not r.get("_bHasFiles", True) or r.get("_bHasContentRatings")
                or r.get("_sInitialVisibility") != "show" or r.get("_bIsObsolete")):
            continue
        out.append({
            "id": r["_idRow"],
            "name": r["_sName"],
            "author": (r.get("_aSubmitter") or {}).get("_sName", ""),
            "category": (r.get("_aSubCategory") or r.get("_aRootCategory") or {}).get("_sName", ""),
            "updated": r.get("_tsDateModified") or r.get("_tsDateAdded"),
        })
    dump({"note": "Deadlock HUD mods on GameBanana, most downloaded first: names, authors and links only.",
          "mods": out[:24]})


if __name__ == "__main__":
    {"crosshairs": crosshairs, "commands": commands, "hudmods": hudmods}[sys.argv[1]]()
