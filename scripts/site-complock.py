#!/usr/bin/env python3
"""Write site/data/configs/complock.json: CompLock for the config builder's Pack mode.

CompLock (deadlockconfig.com, by jcStani and HoppCX) publishes its pack data, gameinfo.gi
included, in jcStani's Complock-App repository under the MIT licence
(assets/pack-data.json). This script reads that file at a pinned commit and writes:

  config  CompLock's gameinfo.gi as a config the page patches with (the same diff and
          classification as every community config: deadlock-core's export_complock test)
  rows    CompLock's own rows: title, line, catch, numbers, versions and gameinfo.gi lines.
          The mods themselves (the .vpk files) are never copied: the zip's setup downloads them
          from deadlockconfig.com by the name kept here.
  bench   where CompLock's numbers come from, and its scale for the pack estimate

Images, clips and the mods' files are left out on purpose: they are on CompLock's site, not
in the MIT repository, and the site has no licence for them.

  python3 -I scripts/site-complock.py              # the pinned commit
  python3 -I scripts/site-complock.py <commit>     # another commit (then update PIN)

Network: api.github.com and raw.githubusercontent.com (Complock-App and the stock gameinfo.gi
OptimizationLock keeps), nothing else. Runs cargo for the diff. Review and commit the output.
"""

import json
import os
import re
import subprocess
import sys
import tempfile
import urllib.request
from pathlib import Path

REPO = "jcStanii/Complock-App"
PIN = "7e02cbc21446ecb44ba08a62a11ca078e2111dd3"
# The stock gameinfo.gi every community config is diffed against (perf.json's OptimizationLock commit).
BASELINE = ("https://raw.githubusercontent.com/Sqooky/OptimizationLock/"
            "895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/clean%20gameinfo.gi/gameinfo.gi")
SITE = "https://deadlockconfig.com"
ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "site" / "data" / "configs" / "complock.json"


def get(url):
    req = urllib.request.Request(url, headers={"User-Agent": "sigil-site-export"})
    with urllib.request.urlopen(req, timeout=30) as r:
        return r.read()


def commit_date(sha):
    data = json.loads(get(f"https://api.github.com/repos/{REPO}/commits/{sha}"))
    return data["commit"]["committer"]["date"][:10]


def export_config(gameinfo, baseline):
    with tempfile.TemporaryDirectory() as tmp:
        gi, base, out = Path(tmp, "gameinfo.gi"), Path(tmp, "stock.gi"), Path(tmp, "config.json")
        gi.write_text(gameinfo)
        base.write_text(baseline)
        env = dict(os.environ, DAH_COMPLOCK_GI=str(gi), DAH_COMPLOCK_BASELINE=str(base), DAH_COMPLOCK_OUT=str(out))
        subprocess.run(["cargo", "test", "-q", "-p", "deadlock-core", "--test", "site_export", "--",
                        "--ignored", "export_complock", "--exact"], cwd=ROOT / "rust", env=env, check=True)
        return json.loads(out.read_text())


def pct(v):
    """CompLock writes gains as text ("+7.9%", "±0%"), kept as written: the page shows them. Its
    placeholder for "not measured" (a dash) becomes None, so the page shows nothing there."""
    return v if isinstance(v, str) and re.search(r"\d", v) else None


def lines(d):
    return [[k, str(v)] for k, v in (d or {}).items()]


def pak(files, name):
    """The mod's name in CompLock's list and the bytes to download: what the zip's setup fetches."""
    return {"file": name, "size": sum(p["csize"] for p in files[name]["parts"])} if name else None


def row(o, group, files):
    out = {
        "id": o["id"],
        "group": group,
        "title": o["title"],
        "text": o.get("text", ""),
        "by": o.get("by", "").removeprefix("By ").strip(),
        "warn": o.get("warn", ""),
        "how": o.get("how", ""),
        "avg": pct(o.get("avg")),
        "low": pct(o.get("low")),
        "estAvg": pct(o.get("est_avg")),
        "estLow": pct(o.get("est_low")),
        "vs": o.get("vs", ""),
        "on": bool(o.get("on")),
        # A pak to download from deadlockconfig.com, or none (a gameinfo.gi line only).
        "mod": bool(o.get("pak") or o.get("choice") and any(c.get("pak") for c in o["choice"])),
        "pak": pak(files, o.get("pak")),
        "gameinfo": lines(o.get("gameinfo")),
        "updated": (o.get("updated") or {}).get("date", ""),
        "changelog": SITE + (o.get("updated") or {}).get("href", "") if (o.get("updated") or {}).get("href") else "",
    }
    if o.get("choice"):
        out["choiceLabel"] = o.get("choice_label", "")
        out["choice"] = [{
            "id": c["id"],
            "title": c["title"],
            "text": c.get("text", ""),
            "avg": pct(c.get("avg")),
            "low": pct(c.get("low")),
            "default": bool(c.get("default")),
            "pak": pak(files, c.get("pak") or (o.get("variants") or {}).get(c.get("flag"))),
            "gameinfo": lines(c.get("gameinfo")),
        } for c in o["choice"]]
    return out


def main():
    sha = sys.argv[1] if len(sys.argv) > 1 else PIN
    raw = f"https://raw.githubusercontent.com/{REPO}/{sha}"
    data = json.loads(get(f"{raw}/assets/pack-data.json"))
    licence = get(f"{raw}/LICENSE").decode("utf-8")
    convars = json.loads((ROOT / "site" / "data" / "configs" / "convars.json").read_text())["convars"]
    date = commit_date(sha)
    config = export_config(data["gameinfo"], get(BASELINE).decode("utf-8"))

    # The Pack Builder adds its base row's lines to every gameinfo.gi it writes.
    base_gi = next((b for b in data["base"] if b["id"] == "gameinfo"), {})
    have = {k for k, _ in config["convars"]}
    for k, v in (base_gi.get("gameinfo") or {}).items():
        if k not in have:
            config["convars"].append([k, str(v)])
    keys = [k for k, _ in config["convars"]] + [o["key"] for o in config["optIns"]]
    config.update({
        "name": "CompLock",
        "author": "HoppCX",
        "note": base_gi.get("text", "CompLock's engine settings."),
        "source": {"name": "CompLock", "url": f"https://github.com/{REPO}", "license": "MIT"},
        "credit": "CompLock by HoppCX and jcStani",
        "link": f"https://github.com/{REPO}/blob/{sha}/assets/pack-data.json",
        "version": sha[:7],
        "commit": sha,
        "date": date,
        "ignored": [k for k in keys if k in convars and not convars[k][5]],
        "unknown": [k for k in keys if k not in convars],
        "featured": False,
        "site": True,
    })
    hud = next(b for b in data["base"] if b["id"] == "hud")
    groups = {g["id"]: g for g in data["group"]}
    files = data["files"]
    rows = [row(hud, "hud", files)] + [row(o, o["group"], files) for o in data["option"]]
    out = {
        "about": "CompLock for /deadlock-config's Pack mode, from " + REPO + " (MIT) by scripts/site-complock.py. "
                 "The mods are downloaded from deadlockconfig.com by the zip's setup, never copied here.",
        "source": {
            "repo": REPO,
            "commit": sha,
            "date": date,
            "license": "MIT",
            "licenseText": licence,
            "url": f"https://github.com/{REPO}/tree/{sha}",
            "site": SITE,
            "builder": SITE + "/#build",
            "kofi": "https://ko-fi.com/deadlockconfig",
            "authors": "jcStani and HoppCX",
            "game": data.get("game", ""),
        },
        "bench": {
            "url": SITE + "/docs/benchmarks/",
            "gameinfo": {"avg": pct(base_gi.get("avg")), "low": pct(base_gi.get("low")), "vs": base_gi.get("vs", "")},
            "scale": data.get("est_scale"),
        },
        "groups": [{"id": g["id"], "title": g["title"]} for g in groups.values()],
        "config": config,
        "rows": rows,
    }
    OUT.write_text(json.dumps(out, ensure_ascii=False, indent=1) + "\n")
    print(f"Wrote {OUT.relative_to(ROOT)}: {len(config['convars'])} settings, {len(rows)} rows, commit {sha[:7]}")


if __name__ == "__main__":
    main()
