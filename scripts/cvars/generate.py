#!/usr/bin/env python3
"""Write site/data/cvars.json, the index behind sigilmods.app/deadlock-console-commands.

Reads Valve's DumpSource2/convars.txt and DumpSource2/commands.txt from
SteamTracking/GameTracking-Deadlock and keeps, for each console variable and command, its name,
default, range, flags and Valve's own help text. Only the game's own words are published.

Each run walks the commits that touched those two files since the last run, oldest first, so an
entry carries the build it first appeared in (`added`) and the last build that changed its
default, range, flags or help (`changed`, with the old default in `was` when the default moved).
Entries in the first dump the mirror has (build 6395, March 2026) have no `added`: they were
already in the game. The commits already read are stored in the output, so a scheduled run reads
only new builds.

    python3 scripts/cvars/generate.py              # new builds since the last run
    python3 scripts/cvars/generate.py --rebuild    # read the whole history again (about 80 files)

Standard library only. The same inputs give the same bytes. A dump that does not parse stops the
run before anything is written.
"""

import argparse
import json
import os
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
sys.path.insert(0, str(HERE.parent / "patches"))

import dump  # noqa: E402
import source  # noqa: E402  scripts/patches/source.py: fixed hosts, size caps

ROOT = HERE.parent.parent
OUT = ROOT / "site" / "data" / "cvars.json"
SCHEMA = 1
FILES = {"var": "DumpSource2/convars.txt", "command": "DumpSource2/commands.txt"}
FIELDS = ["name", "kind", "default", "min", "max", "flags", "help", "added", "changed", "was"]
# A sanity floor: a dump far smaller than this is a broken or partial file, not a game build.
MIN_ENTRIES = {"var": 1000, "command": 300}


def _facts(e):
    return (e["default"], e["min"], e["max"], tuple(e["flags"]), e["help"])


def apply_version(current, entries, kind, build):
    """Fold one dump of `kind` into `current` ({(kind, name): entry with history}) and return the
    new map. build is the version's build number, or None for the first dump (no history)."""
    nxt = {k: v for k, v in current.items() if k[0] != kind}
    for e in entries:
        key = (kind, e["name"])
        old = current.get(key)
        item = dict(e, added=None, changed=None, was=None)
        if old is None:
            item["added"] = build
        else:
            item["added"], item["changed"], item["was"] = old["added"], old["changed"], old["was"]
            # A var whose old dump could not read its value (no default) is not a change.
            known = not (kind == "var" and old["default"] is None)
            if build is not None and known and _facts(old) != _facts(e):
                item["changed"] = build
                item["was"] = old["default"] if old["default"] != e["default"] else None
        nxt[key] = item
    return nxt


def load(path):
    """The previous output as (entries map, history), or empty when there is none."""
    if not path.exists():
        return {}, {}
    data = json.loads(path.read_text())
    if data.get("schema") != SCHEMA:
        return {}, {}
    flags = data["flags"]
    current = {}
    for row in data["items"]:
        e = dict(zip(FIELDS, row))
        e["kind"] = "var" if e["kind"] == "v" else "command"
        e["flags"] = [flags[i] for i in range(len(flags)) if e["flags"] >> i & 1]
        e["help"] = e["help"] or ""
        current[(e["kind"], e["name"])] = e
    return current, data.get("history", {})


def render(current, history, build, updated):
    flag_names = sorted({f for e in current.values() for f in e["flags"]})
    bit = {f: 1 << i for i, f in enumerate(flag_names)}
    items = []
    # By name, a leading + or - ignored, so +attack sits beside attack.
    for key in sorted(current, key=lambda k: (k[1].lstrip("+-").lower(), k[1], k[0])):
        e = current[key]
        items.append([e["name"], "v" if e["kind"] == "var" else "c", e["default"], e["min"], e["max"],
                      sum(bit[f] for f in e["flags"]), e["help"] or None, e["added"], e["changed"],
                      e["was"]])
    data = {
        "schema": SCHEMA,
        "note": ("Deadlock's console variables and commands as the game's own data lists them "
                 "(DumpSource2 via SteamTracking/GameTracking-Deadlock). Names, defaults, flags "
                 "and help text are Valve's."),
        "build": build,
        "updated": updated,
        "fields": FIELDS,
        "flags": flag_names,
        "history": history,
        "items": items,
    }
    # One item per line: small diffs in git when a build changes a few entries.
    head = json.dumps({k: v for k, v in data.items() if k != "items"}, ensure_ascii=False,
                      separators=(",", ":"))[:-1]
    rows = ",\n".join(json.dumps(r, ensure_ascii=False, separators=(",", ":")) for r in items)
    return head + ',"items":[\n' + rows + "\n]}\n"


def run(src, out_path, rebuild=False, log=print):
    current, history = ({}, {}) if rebuild else load(out_path)
    versions = []  # (date, build, kind, sha, build)
    for kind, path in FILES.items():
        # Newest first. Only build commits: the mirror's first runs of its dumper (no build
        # number in the subject) hold empty or partial files.
        commits = [c for c in src.commits([path], limit=1000) if c["build"]]
        last = history.get(kind, {}).get("sha")
        new = []
        for c in commits:
            if c["sha"] == last:
                break
            new.append(c)
        else:
            if last:
                log(f"{path}: the last read commit is gone from the history; reading it all again")
                current = {k: v for k, v in current.items() if k[0] != kind}
                history.pop(kind, None)
        for c in reversed(new):
            versions.append((c["date"], c["build"], kind, c["sha"], c["build"]))
    versions.sort()
    if not versions:
        log("No new builds for the console lists.")
        return False
    for date, _, kind, sha, build in versions:
        text = src.read(sha, FILES[kind])
        if text is None:
            raise dump.DumpError(f"{FILES[kind]} missing at {sha[:10]}")
        entries = dump.parse(text, kind)
        if len(entries) < MIN_ENTRIES[kind]:
            raise dump.DumpError(f"{FILES[kind]} at {sha[:10]} has only {len(entries)} entries")
        first = kind not in history
        current = apply_version(current, entries, kind, None if first else build)
        history[kind] = {"sha": sha, "build": build, "date": date}
        log(f"{FILES[kind]} build {build or '?'}: {len(entries)} entries")
    builds = [h["build"] for h in history.values() if h.get("build")]
    dates = [h["date"] for h in history.values() if h.get("date")]
    text = render(current, history, max(builds) if builds else None, max(dates)[:10] if dates else None)
    if out_path.exists() and out_path.read_text() == text:
        log("cvars.json unchanged.")
        return False
    tmp = out_path.with_suffix(".tmp")
    tmp.parent.mkdir(parents=True, exist_ok=True)
    tmp.write_text(text)
    os.replace(tmp, out_path)
    log(f"Wrote {out_path.name}: {len(current)} entries.")
    return True


def main():
    ap = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    ap.add_argument("--rebuild", action="store_true", help="read the whole history again")
    ap.add_argument("--out", default=str(OUT))
    args = ap.parse_args()
    src = source.GitHubSource(os.environ.get("GITHUB_TOKEN") or None)
    run(src, Path(args.out), rebuild=args.rebuild)


if __name__ == "__main__":
    main()
