#!/usr/bin/env python3
"""Generate Deadlock patch diffs for sigilmods.app.

For every game build in SteamTracking/GameTracking-Deadlock, compare the tracked data files
(gamedata.DATA_FILES) with the build before it, check each change against Valve's notes on
Steam, and write:

    site/data/patches/<id>.json    one patch
    site/data/patches/index.json   every patch, newest first
    site/data/patches/builds.json  every build checked: its page, or why it has none

A build gets a page when it changed a tracked data file, or when a Steam post from Valve pairs
with it. Every other build is listed in builds.json with the reason.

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

import ai  # noqa: E402
import diff  # noqa: E402
import enrich  # noqa: E402
import gamedata  # noqa: E402
import kv1  # noqa: E402
import notes  # noqa: E402
import present  # noqa: E402
import source  # noqa: E402

SCHEMA = 2  # 2: summary, global, notes, kind, files, entities, layers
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


class Reader:
    """Reads tracked files at a commit, reusing parsed trees of files a build did not touch."""

    def __init__(self, src):
        self.src = src
        self.texts = {}   # path -> text at the last commit read
        self.trees = {}   # path -> (text, tree)

    def snapshot(self, sha, touched=None):
        """touched: tracked paths that changed since the last call, or None to read all."""
        files = {}
        for key, path in gamedata.DATA_FILES.items():
            if touched is None or path in touched or path not in self.texts:
                self.texts[path] = self.src.read(sha, path)
            text = self.texts[path]
            if text is None and key in gamedata.REQUIRED_FILES:
                raise GenerateError(f"{path} missing at {sha[:10]}")
            cached = self.trees.get(path)
            if text is not None and cached and cached[0] is text:
                files[key] = cached[1]
                continue
            try:
                tree, err = gamedata.parse(key, text)
            except ValueError as exc:
                raise GenerateError(f"could not read {path} at {sha[:10]}: {exc}") from None
            if tree is not None:
                self.trees[path] = (text, tree)
                files[key] = tree
            else:
                self.trees.pop(path, None)
                files[key] = text  # unparsed: snapshot() records the error again
        loc = {}
        for key, path in gamedata.LOC_FILES.items():
            if touched is None or path in touched or path not in self.texts:
                self.texts[path] = self.src.read(sha, path)
            text = self.texts[path]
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
        return snap


def load_snapshot(src, sha, cache_dir=None):
    """One build's snapshot (kept for tests and one-off use)."""
    return Reader(src).snapshot(sha)


def counts(changes):
    return enrich.counts(changes)


CHANGE_KEYS = ("id", "group", "entity", "entity_name", "section", "section_name", "item_tier",
               "stat", "label", "ai_label", "raw_label", "tier", "is_bonus", "upgrade_type",
               "kind", "layer", "old", "new", "old_display", "new_display", "unit", "direction",
               "trend", "technical", "folded", "count", "children", "notes", "note",
               "note_index", "note_ref", "text")


def clean_change(ch):
    out = {}
    for k in CHANGE_KEYS:
        if k in ch and ch[k] is not None:
            out[k] = ch[k]
    for flag in ("technical", "folded"):
        if out.get(flag) is False:
            del out[flag]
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
        return {}, None, []
    index = json.loads(index_path.read_text())
    patches = {}
    for entry in index.get("patches", []):
        pid = entry.get("id", "")
        if not _ID.match(pid):
            raise GenerateError(f"bad patch id in index: {pid!r}")
        path = out_dir / f"{pid}.json"
        if path.exists():
            patches[pid] = json.loads(path.read_text())
    builds_path = out_dir / "builds.json"
    builds = json.loads(builds_path.read_text())["builds"] if builds_path.exists() else []
    return patches, index.get("checked"), builds


def notes_block(item):
    return {
        "title": item["title"],
        "url": STEAM_POST.format(gid=item["gid"]) if re.match(r"^\d+$", item["gid"]) else None,
        "posted": iso(datetime.fromtimestamp(item["date"], timezone.utc)),
        "gid": item["gid"],
    }


def _build_key(b):
    return f"{b['build']}@{b['commit'][:12]}"


def _rank(p):
    if p is None:
        return 2
    return 0 if p.get("kind") == "data" else 1


def apply_notes(patches, builds, news, now):
    """Pair Steam posts with builds and check every change against its post.

    A post that pairs with a build without a page makes a "notes-only" page for it."""
    by_key = {}
    for p in patches.values():
        by_key[f"{p['build']}@{p['source']['commit'][:12]}"] = p["id"]
    cands = sorted(({"id": _build_key(b), "time": parse_time(b["time"]).timestamp(),
                     "rank": _rank(patches.get(by_key.get(_build_key(b))))}
                    for b in builds), key=lambda b: (b["time"], b["id"]))
    pairs = notes.pair_with_builds(news, cands, now=now.timestamp())
    by_build = {bk: gid for gid, bk in pairs.items()}
    by_gid = {n["gid"]: n for n in news}

    # Posts that pair with a build without a page give it a notes-only page.
    for i, b in enumerate(builds):
        bk = _build_key(b)
        if bk in by_build and bk not in by_key and i > 0:
            prev = builds[i - 1]
            commit = {"sha": b["commit"], "date": b["time"], "build": b["build"]}
            p = make_patch(commit, {"sha": prev["commit"], "build": prev["build"]}, [], [], {})
            p["id"] = unique_id(patches, p["id"], b["commit"])
            patches[p["id"]] = p
            by_key[bk] = p["id"]
            b["patch"], b["reason"] = p["id"], None

    names = set()
    for p in patches.values():
        names |= notes.names_for(p["changes"])
    for bk, pid in sorted(by_key.items()):
        p = patches[pid]
        recent = now - parse_time(p["time"]) <= NOTES_WINDOW
        gid = by_build.get(bk)
        has_notes = p.get("official_notes") is not None
        if not recent and (has_notes or gid is None) and p.get("notes_checked"):
            continue  # settled: keep what was decided when the build was recent
        if gid:
            item = by_gid[gid]
            lines = notes.lines_from_bbcode(item["contents"])
            checked = notes.is_patch_post(item)
            notes.annotate(p["changes"], lines if checked else [], names)
            p["official_notes"] = notes_block(item)
            p["notes"] = dict(notes_block(item), lines=lines, checked=checked)
        else:
            notes.annotate(p["changes"], [], names)
            p["official_notes"] = None
            p["notes"] = None
        p["notes_checked"] = True
        p["changes"] = [clean_change(c) for c in p["changes"]]
        p["counts"] = counts(p["changes"])
        p["kind"] = enrich.patch_kind(p["changes"], p.get("files"))

    # A notes-only page whose post moved to a better build goes away again.
    for b in builds:
        pid = b.get("patch")
        p = patches.get(pid) if pid else None
        if p and p.get("kind") == "notes-only" and not p.get("official_notes"):
            del patches[pid]
            b["patch"], b["reason"] = None, REASON_NO_FILES


REASON_NO_FILES = "no tracked data file changed"


def _log(msg):
    print(msg, file=sys.stderr)


def refresh_directions(patches):
    """Give stored rows a direction the rules have learned since (diff.LABEL_DIRECTIONS) and
    update the rules-only summary and the counts. Rows that have a direction are not touched."""
    for p in patches.values():
        changed = False
        for c in p.get("changes", []):
            if c.get("direction") or c.get("technical") or c.get("layer", "value") != "value":
                continue
            if c.get("group") == "general" and c.get("entity") not in present.PLAYER_ENTITIES:
                continue  # no better or worse for the game, NPCs or objectives
            d = diff.direction(c.get("label", ""), c.get("old"), c.get("new"))
            if d:
                c["direction"] = d
                changed = True
        if changed:
            rules = enrich.hero_summary(p["changes"])
            p["summary_rules" if "summary_rules" in p else "summary"] = rules
            p["counts"] = counts(p["changes"])


def unique_id(patches, base_id, sha):
    pid, n = base_id, 2
    while pid in patches and patches[pid]["source"]["commit"] != sha:
        pid = f"{base_id}-{n}"  # two tracking commits for one build number
        n += 1
    return pid


def file_rows(touched, old, new):
    """The tracked files a build changed, each with one line about it."""
    out = []
    for key, path in gamedata.DATA_FILES.items():
        if path not in touched:
            continue
        name = path.rsplit("/", 1)[-1]
        if key in (new or {}).get("unparsed", {}):
            status = "changed, not parsed"
        elif (old or {}).get("trees", {}).get(key) == (new or {}).get("trees", {}).get(key):
            status = "changed, same values after reading (formatting or order only)"
        else:
            status = "changed"
        out.append({"file": name, "about": gamedata.FILE_ABOUT[key], "status": status})
    if any(path in touched for path in gamedata.LOC_FILES.values()):
        out.append({"file": "localization (English)", "about": "Names and descriptions shown in the game",
                    "status": "changed"})
    return out


def make_patch(commit, prev, changes, files, hero_names, playable=(), slots=None):
    changes = sorted(changes, key=diff.sort_key)
    global_rows = enrich.fold_global(changes, playable)
    changes = [clean_change(c) for c in changes]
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
        "kind": enrich.patch_kind(changes, files),
        "official_notes": None,
        "notes": None,
        "notes_checked": False,
        "summary": enrich.hero_summary(changes),
        "global": global_rows,
        "files": files,
        "entities": enrich.entities(changes, hero_names, global_rows),
        "abilities": enrich.abilities(changes, slots or {}),
        "counts": counts(changes),
        "changes": changes,
    }


def write_all(out_dir, patches, checked, builds):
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
            "kind": p.get("kind"),
            "title": (p.get("official_notes") or {}).get("title"),
            "counts": p["counts"],
            "url": f"https://sigilmods.app/patches/{p['id']}",
            "json": f"https://sigilmods.app/data/patches/{p['id']}.json",
        } for p in ordered],
    }
    (out_dir / "index.json").write_text(json.dumps(index, ensure_ascii=False, indent=1) + "\n")
    blog = {"about": "Every Deadlock build checked, oldest first: its patch page, or why it has "
                     "none.", "builds": builds}
    rows = ",\n".join(" " + json.dumps(b, ensure_ascii=False, separators=(",", ":"))
                      for b in builds)
    (out_dir / "builds.json").write_text(
        '{\n "about": ' + json.dumps(blog["about"]) + ',\n "builds": [\n' + rows + "\n ]\n}\n")
    keep = {f"{p['id']}.json" for p in ordered} | {"index.json", "builds.json"}
    for f in out_dir.glob("*.json"):
        if f.name not in keep and _ID.match(f.stem):
            f.unlink()


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ap.add_argument("--git-dir", help="read a local bare clone instead of GitHub")
    ap.add_argument("--since", help="only builds after this date (YYYY-MM-DD), for a backfill")
    ap.add_argument("--out", default=str(OUT))
    ap.add_argument("--news-file", help="read Steam news from this JSON file instead of the API")
    ap.add_argument("--max-new", type=int, default=40, help="most new builds in one run")
    ap.add_argument("--new-ids", help="write the ids of new patches to this file")
    ap.add_argument("--max-ai", type=int, default=5,
                    help="most AI calls in one run (only with AI_GATEWAY_API_KEY)")
    ap.add_argument("--ai-workers", type=int, default=1, help="AI calls at a time (backfill)")
    args = ap.parse_args(argv)

    out_dir = Path(args.out)
    patches, checked, builds = read_existing(out_dir)
    src = (source.LocalGitSource(args.git_dir) if args.git_dir
           else source.GitHubSource(os.environ.get("GITHUB_TOKEN")))

    data_paths = list(gamedata.DATA_FILES.values())
    paths = data_paths + list(gamedata.LOC_FILES.values())
    since = args.since
    if not since and checked:
        since = iso(parse_time(checked["time"]) - timedelta(days=3))
    commits = src.builds(paths, since=since)
    if checked:
        commits = [c for c in commits if (c["date"], c["build"]) >= (checked["time"], checked["build"])
                   or c["sha"] == checked["commit"]]
    # The first commit in the list is the baseline; the rest are compared with the one before.
    if checked and commits and commits[0]["sha"] != checked["commit"]:
        base = {"sha": checked["commit"], "date": checked["time"], "build": checked["build"],
                "touched": []}
        commits.insert(0, base)
    if not checked and commits and not builds:
        b = commits[0]  # the baseline of a backfill is listed, with no page of its own
        builds.append({"build": b["build"], "time": iso(parse_time(b["date"])), "commit": b["sha"],
                       "patch": None, "reason": "first build read (the baseline)"})
    todo = commits[1:]
    if len(todo) > args.max_new:
        raise GenerateError(f"{len(todo)} new builds: more than --max-new {args.max_new}; "
                            "run a backfill on purpose")
    known = {b["commit"] for b in builds}
    new_ids = []
    reader = Reader(src)
    prev_snap = None
    for i, commit in enumerate(todo):
        prev = commits[i]
        touched = set(commit.get("touched") or ())
        record = {"build": commit["build"], "time": iso(parse_time(commit["date"])),
                  "commit": commit["sha"], "patch": None, "reason": None}
        if not touched & set(data_paths):
            record["reason"] = REASON_NO_FILES + (
                " (English text only)" if touched else "")
            print(f"build {commit['build']} {commit['date']}: no tracked data file changed",
                  file=sys.stderr)
        else:
            if prev_snap is None:
                prev_snap = reader.snapshot(prev["sha"])
            snap = reader.snapshot(commit["sha"], touched)
            changes = diff.compare(prev_snap, snap)
            if len(changes) > MAX_CHANGES:
                raise GenerateError(f"build {commit['build']}: {len(changes)} changes, over the cap")
            print(f"build {commit['build']} {commit['date']}: {len(changes)} changes",
                  file=sys.stderr)
            files = file_rows(touched, prev_snap, snap)
            hero_names = {k: h["name"] for k, h in snap["heroes"].items() if h["playable"]}
            slots = {}
            for h in snap["heroes"].values():
                for slot, ab in h["slots"].items():
                    m = re.match(r"^ESlot_Signature_([1-4])$", slot)
                    if m:
                        slots.setdefault(ab, int(m.group(1)))
            p = make_patch(commit, prev, changes, files, hero_names, playable=hero_names,
                           slots=slots)
            p["id"] = unique_id(patches, p["id"], commit["sha"])
            if p["id"] not in patches:
                new_ids.append(p["id"])
            patches[p["id"]] = p
            record["patch"] = p["id"]
            prev_snap = snap
        if commit["sha"] not in known:
            builds.append(record)
            known.add(commit["sha"])
        else:
            for b in builds:
                if b["commit"] == commit["sha"]:
                    b.update(record)
        checked = {"commit": commit["sha"], "time": iso(parse_time(commit["date"])),
                   "build": commit["build"]}
    builds.sort(key=lambda b: (b["time"], b["build"]))

    try:
        if args.news_file:
            raw = json.loads(Path(args.news_file).read_text())
            items = raw["appnews"]["newsitems"] if "appnews" in raw else raw
            news = [{"gid": str(n["gid"]), "title": n["title"], "url": n.get("url", ""),
                     "date": int(n["date"]), "tags": n.get("tags") or [],
                     "contents": n.get("contents", "")} for n in items
                    if n.get("feedname") in (None, "steam_community_announcements")]
        else:
            news = source.steam_news()
    except (source.SourceError, ValueError, KeyError) as exc:
        print(f"official notes unavailable this run: {exc}", file=sys.stderr)
        news = None
    if news is not None:
        now = max([parse_time(b["time"]) for b in builds] or [datetime.now(timezone.utc)])
        now = max(now, datetime.now(timezone.utc)) if not args.git_dir else now
        before = set(patches)
        apply_notes(patches, builds, news, now)
        new_ids += sorted(set(patches) - before)
        new_ids = [i for i in new_ids if i in patches]
    else:
        for p in patches.values():
            if not p.get("notes_checked"):
                notes.annotate(p["changes"], [])
                p["changes"] = [clean_change(c) for c in p["changes"]]
                p["counts"] = counts(p["changes"])

    refresh_directions(patches)
    ai.enrich(patches, max_ai=args.max_ai, log=_log, workers=max(1, min(args.ai_workers, 16)))

    write_all(out_dir, patches, checked, builds)
    if args.new_ids:
        Path(args.new_ids).write_text("".join(f"{i}\n" for i in new_ids))
    print(f"{len(new_ids)} new patches, {len(patches)} in total, {len(builds)} builds checked",
          file=sys.stderr)
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (GenerateError, source.SourceError) as exc:
        print(f"error: {exc}", file=sys.stderr)
        sys.exit(1)
