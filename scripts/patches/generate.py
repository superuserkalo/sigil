#!/usr/bin/env python3
"""Generate Deadlock patch diffs for sigilmods.app.

For every game build in SteamTracking/GameTracking-Deadlock that changed the hero, ability or
item data, compare it with the build before it, check each change against Valve's notes on
Steam, and write:

    site/data/patches/<id>.json   one patch
    site/data/patches/index.json  every patch, newest first

Run `python3 site/build.py` afterwards to render the pages.

    python3 scripts/patches/generate.py                      # new builds since the last run
    python3 scripts/patches/generate.py --git-dir <bare clone> --since 2025-01-01   # backfill

Standard library only. Output is deterministic: the same inputs give the same bytes. A file
that does not parse, or a build that looks incomplete, stops the run before anything is written.
"""

import argparse
import json
import os
import re
import sys
from datetime import datetime, timedelta, timezone
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import diff  # noqa: E402
import gamedata  # noqa: E402
import kv1  # noqa: E402
import notes  # noqa: E402
import source  # noqa: E402

SCHEMA = 1
ROOT = HERE.parent.parent
OUT = ROOT / "site" / "data" / "patches"
MAX_CHANGES = 20000
# Re-check notes for this long after a build: Valve sometimes posts after the build is live.
NOTES_WINDOW = timedelta(days=21)
STEAM_POST = "https://store.steampowered.com/news/app/1422450/view/{gid}"
REPO_URL = "https://github.com/" + source.REPO

try:
    from zoneinfo import ZoneInfo
    VALVE_TZ = ZoneInfo("America/Los_Angeles")
except Exception:  # pragma: no cover - tzdata missing
    VALVE_TZ = timezone(timedelta(hours=-8))

_ID = re.compile(r"^\d{4}-\d{2}-\d{2}-\d{3,7}(?:-\d{1,2})?$")


class GenerateError(RuntimeError):
    pass


def parse_time(iso):
    return datetime.fromisoformat(iso.replace("Z", "+00:00")).astimezone(timezone.utc)


def iso(dt):
    return dt.astimezone(timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ")


def patch_id(commit):
    """Valve's calendar day (Pacific, as in their post titles) plus the build number."""
    day = parse_time(commit["date"]).astimezone(VALVE_TZ).strftime("%Y-%m-%d")
    return f"{day}-{commit['build']}"


def load_snapshot(src, sha, cache_dir=None):
    if cache_dir:
        p = Path(cache_dir) / f"{sha}.json"
        if p.exists():
            return json.loads(p.read_text())
    files = {}
    for key, path in gamedata.DATA_FILES.items():
        text = src.read(sha, path)
        if text is None and key != "generic":
            raise GenerateError(f"{path} missing at {sha[:10]}")
        files[key] = text
    loc = {}
    for key, path in gamedata.LOC_FILES.items():
        text = src.read(sha, path)
        loc[key] = kv1.tokens(text) if text else {}
    try:
        snap = gamedata.snapshot(files, loc)
    except ValueError as exc:
        raise GenerateError(f"could not read the game data at {sha[:10]}: {exc}") from None
    playable = sum(1 for h in snap["heroes"].values() if h["playable"])
    shop = sum(1 for i in snap["items"].values() if not i["disabled"])
    if playable < 10 or shop < 50 or len(snap["abilities"]) < 100:
        raise GenerateError(
            f"build at {sha[:10]} looks incomplete ({playable} heroes, {shop} items)")
    if cache_dir:
        Path(cache_dir).mkdir(parents=True, exist_ok=True)
        (Path(cache_dir) / f"{sha}.json").write_text(json.dumps(snap))
    return snap


def counts(changes):
    c = {"changes": len(changes), "buffs": 0, "nerfs": 0, "added": 0, "removed": 0,
         "in_notes": 0, "not_in_notes": 0, "unmatched": 0, "heroes": 0, "items": 0}
    heroes, items = set(), set()
    for ch in changes:
        if ch.get("direction") == "buff":
            c["buffs"] += 1
        elif ch.get("direction") == "nerf":
            c["nerfs"] += 1
        if ch["kind"] in ("added", "removed"):
            c[ch["kind"]] += 1
        if ch.get("notes") in ("in_notes", "not_in_notes", "unmatched"):
            c[ch["notes"]] += 1
        if ch["group"] == "heroes":
            heroes.add(ch["entity"])
        elif ch["group"] == "items":
            items.add(ch["entity"])
    c["heroes"], c["items"] = len(heroes), len(items)
    return c


CHANGE_KEYS = ("id", "group", "entity", "entity_name", "section", "section_name", "item_tier",
               "stat", "label", "tier", "kind", "old", "new", "unit", "direction", "technical",
               "notes", "note", "text")


def clean_change(ch):
    out = {}
    for k in CHANGE_KEYS:
        if k in ch and ch[k] is not None:
            out[k] = ch[k]
    if out.get("technical") is False:
        del out["technical"]
    return out


def dump_patch(patch):
    """JSON with one change per line: small, stable and readable in a diff."""
    head = {k: v for k, v in patch.items() if k != "changes"}
    body = json.dumps(head, ensure_ascii=False, indent=1, sort_keys=False)
    rows = ",\n".join(" " + json.dumps(c, ensure_ascii=False, separators=(",", ":"))
                      for c in patch["changes"])
    return body[:-2] + ',\n "changes": [\n' + rows + "\n ]\n}\n"


def read_existing(out_dir):
    index_path = out_dir / "index.json"
    if not index_path.exists():
        return {}, None
    index = json.loads(index_path.read_text())
    patches = {}
    for entry in index.get("patches", []):
        pid = entry.get("id", "")
        if not _ID.match(pid):
            raise GenerateError(f"bad patch id in index: {pid!r}")
        path = out_dir / f"{pid}.json"
        if path.exists():
            patches[pid] = json.loads(path.read_text())
    return patches, index.get("checked")


def notes_block(item):
    return {
        "title": item["title"],
        "url": STEAM_POST.format(gid=item["gid"]) if re.match(r"^\d+$", item["gid"]) else None,
        "posted": iso(datetime.fromtimestamp(item["date"], timezone.utc)),
        "gid": item["gid"],
    }


def apply_notes(patches, news, now):
    """Pair Steam posts with patches and check every change against its post."""
    builds = sorted(({"id": p["id"], "time": parse_time(p["time"]).timestamp()}
                     for p in patches.values()), key=lambda b: (b["time"], b["id"]))
    pairs = notes.pair_with_builds(news, builds)
    by_patch = {pid: gid for gid, pid in pairs.items()}
    by_gid = {n["gid"]: n for n in news}
    names = set()
    for p in patches.values():
        names |= notes.names_for(p["changes"])
    for pid, p in patches.items():
        recent = now - parse_time(p["time"]) <= NOTES_WINDOW
        has_notes = p.get("official_notes") is not None
        if not recent and (has_notes or pid not in by_patch) and p.get("notes_checked"):
            continue  # settled: keep what was decided when the build was recent
        gid = by_patch.get(pid)
        if gid:
            item = by_gid[gid]
            notes.annotate(p["changes"], notes.lines_from_bbcode(item["contents"]), names)
            p["official_notes"] = notes_block(item)
        else:
            notes.annotate(p["changes"], [], names)
            p["official_notes"] = None
        p["notes_checked"] = True
        p["changes"] = [clean_change(c) for c in p["changes"]]
        p["counts"] = counts(p["changes"])


def make_patch(commit, prev, changes):
    changes = sorted(changes, key=diff.sort_key)
    return {
        "schema": SCHEMA,
        "id": patch_id(commit),
        "build": commit["build"],
        "previous_build": prev["build"],
        "date": patch_id(commit)[:10],
        "time": iso(parse_time(commit["date"])),
        "source": {
            "repository": REPO_URL,
            "commit": commit["sha"],
            "previous_commit": prev["sha"],
            "compare": f"{REPO_URL}/compare/{prev['sha'][:12]}...{commit['sha'][:12]}",
        },
        "official_notes": None,
        "notes_checked": False,
        "counts": counts(changes),
        "changes": [clean_change(c) for c in changes],
    }


def write_all(out_dir, patches, checked):
    out_dir.mkdir(parents=True, exist_ok=True)
    ordered = sorted(patches.values(), key=lambda p: (p["time"], p["build"]), reverse=True)
    for p in ordered:
        (out_dir / f"{p['id']}.json").write_text(dump_patch(p))
    index = {
        "schema": SCHEMA,
        "about": "Deadlock game data changes per build, read from the game files. "
                 "https://sigilmods.app/patches",
        "source": REPO_URL,
        "updated": ordered[0]["time"] if ordered else None,
        "checked": checked,
        "patches": [{
            "id": p["id"],
            "build": p["build"],
            "date": p["date"],
            "time": p["time"],
            "title": (p.get("official_notes") or {}).get("title"),
            "counts": p["counts"],
            "url": f"https://sigilmods.app/patches/{p['id']}",
            "json": f"https://sigilmods.app/data/patches/{p['id']}.json",
        } for p in ordered],
    }
    (out_dir / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=1) + "\n")
    keep = {f"{p['id']}.json" for p in ordered} | {"index.json"}
    for f in out_dir.glob("*.json"):
        if f.name not in keep and _ID.match(f.stem):
            f.unlink()


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--git-dir", help="read a local bare clone instead of GitHub")
    ap.add_argument("--since", help="only builds after this date (YYYY-MM-DD), for a backfill")
    ap.add_argument("--out", default=str(OUT))
    ap.add_argument("--cache", help="folder to cache parsed builds in (backfill)")
    ap.add_argument("--news-file", help="read Steam news from this JSON file instead of the API")
    ap.add_argument("--max-new", type=int, default=40, help="most new builds in one run")
    ap.add_argument("--new-ids", help="write the ids of new patches to this file")
    args = ap.parse_args(argv)

    out_dir = Path(args.out)
    patches, checked = read_existing(out_dir)
    src = (source.LocalGitSource(args.git_dir) if args.git_dir
           else source.GitHubSource(os.environ.get("GITHUB_TOKEN")))

    paths = list(gamedata.DATA_FILES.values())
    since = args.since
    if not since and checked:
        since = iso(parse_time(checked["time"]) - timedelta(days=3))
    commits = [c for c in src.commits(paths, since=since) if c["build"]]
    commits.sort(key=lambda c: (c["date"], c["build"]))
    if checked:
        commits = [c for c in commits if (c["date"], c["build"]) >= (checked["time"], checked["build"])
                   or c["sha"] == checked["commit"]]
    # The first commit in the list is the baseline; the rest are compared with the one before.
    if checked and commits and commits[0]["sha"] != checked["commit"]:
        base = {"sha": checked["commit"], "date": checked["time"], "build": checked["build"]}
        commits.insert(0, base)
    todo = commits[1:]
    if len(todo) > args.max_new:
        raise GenerateError(f"{len(todo)} new builds: more than --max-new {args.max_new}; "
                            "run a backfill on purpose")
    new_ids = []
    prev_snap = None
    for i, commit in enumerate(todo):
        prev = commits[i]
        if prev_snap is None:
            prev_snap = load_snapshot(src, prev["sha"], args.cache)
        snap = load_snapshot(src, commit["sha"], args.cache)
        changes = diff.compare(prev_snap, snap)
        prev_snap = snap
        if len(changes) > MAX_CHANGES:
            raise GenerateError(f"build {commit['build']}: {len(changes)} changes, over the cap")
        print(f"build {commit['build']} {commit['date']}: {len(changes)} changes", file=sys.stderr)
        if changes:
            p = make_patch(commit, prev, changes)
            n = 2
            base_id = p["id"]
            while p["id"] in patches and patches[p["id"]]["source"]["commit"] != commit["sha"]:
                p["id"] = f"{base_id}-{n}"  # two tracking commits for one build number
                n += 1
            if p["id"] not in patches:
                new_ids.append(p["id"])
            patches[p["id"]] = p
        checked = {"commit": commit["sha"], "time": iso(parse_time(commit["date"])),
                   "build": commit["build"]}

    try:
        if args.news_file:
            raw = json.loads(Path(args.news_file).read_text())
            items = raw["appnews"]["newsitems"] if "appnews" in raw else raw
            news = [{"gid": str(n["gid"]), "title": n["title"], "url": n.get("url", ""),
                     "date": int(n["date"]), "tags": n.get("tags") or [],
                     "contents": n.get("contents", "")} for n in items]
        else:
            news = source.steam_news()
    except (source.SourceError, ValueError, KeyError) as exc:
        print(f"official notes unavailable this run: {exc}", file=sys.stderr)
        news = None
    if news is not None:
        now = max([parse_time(p["time"]) for p in patches.values()] or [datetime.now(timezone.utc)])
        now = max(now, datetime.now(timezone.utc)) if not args.git_dir else now
        apply_notes(patches, news, now)
    else:
        for p in patches.values():
            if not p.get("notes_checked"):
                notes.annotate(p["changes"], [])
                p["changes"] = [clean_change(c) for c in p["changes"]]
                p["counts"] = counts(p["changes"])

    write_all(out_dir, patches, checked)
    if args.new_ids:
        Path(args.new_ids).write_text("".join(f"{i}\n" for i in new_ids))
    print(f"{len(new_ids)} new patches, {len(patches)} in total", file=sys.stderr)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (GenerateError, source.SourceError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        sys.exit(1)
