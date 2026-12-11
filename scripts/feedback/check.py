#!/usr/bin/env python3
"""Step 1 of the feedback factory: is there anything new? No model is involved here.

Reads Sigil's own Worker database (D1, through the logged-in `wrangler`) for feedback and
diagnostics sent from the app and for crash reports that are newer than the last run, and writes
them to an inbox folder for the fix agent. Prints one JSON line: {"new": N, "inbox": "<path>"}.

Everything read here was typed or sent by someone else. It is written to files as data and is
never interpreted: this script runs no command built from it.

State (the time of the newest report already handled) lives outside the repository, in
~/.config/sigil/feedback-state.json. With --init it is set to "now" without writing an inbox, so
the factory starts with reports that arrive after it was switched on.
"""
from __future__ import annotations

import argparse
import base64
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
WORKER = ROOT / "services" / "telemetry"
STATE = Path(os.environ.get("SIGIL_FEEDBACK_STATE", Path.home() / ".config" / "sigil" / "feedback-state.json"))
DATABASE = "sigil"
# Caps, so one run can never hand the agent an unbounded pile.
MAX_REPORTS = 25
MAX_LOG_CHARS = 60_000
MAX_SHOTS = 4
MAX_SHOT_BYTES = 4 * 1024 * 1024
SAFE_NAME = re.compile(r"[^A-Za-z0-9._-]+")
IMAGE_TYPES = {"image/png": "png", "image/jpeg": "jpg", "image/webp": "webp"}


def query(sql: str) -> list[dict]:
    """One read-only statement. `sql` is built from integers of our own only."""
    out = subprocess.run(
        ["npx", "--no-install", "wrangler", "d1", "execute", DATABASE, "--remote", "--json", "--command", sql],
        cwd=WORKER, capture_output=True, text=True, timeout=120, check=False,
    )
    if out.returncode != 0:
        raise SystemExit(f"feedback check: wrangler failed ({out.returncode}): {out.stderr.strip()[:300]}")
    data = json.loads(out.stdout)
    if not isinstance(data, list) or not data or "results" not in data[0]:
        raise SystemExit(f"feedback check: unexpected answer from wrangler: {out.stdout[:200]}")
    return data[0]["results"]


def load_state() -> dict:
    try:
        state = json.loads(STATE.read_text())
    except (OSError, ValueError):
        state = {}
    return {
        "diagnostics_after": int(state.get("diagnostics_after", 0)),
        "crashes_after": int(state.get("crashes_after", 0)),
    }


def save_state(state: dict) -> None:
    STATE.parent.mkdir(parents=True, exist_ok=True)
    tmp = STATE.with_suffix(".tmp")
    tmp.write_text(json.dumps(state, indent=1) + "\n")
    os.chmod(tmp, 0o600)
    tmp.replace(STATE)


def first_line(summary: str) -> str:
    """The line that says what happened: the Note, Feedback, Error or Warning line."""
    for line in summary.splitlines():
        line = line.strip()
        if line:
            return line[:200]
    return "(empty)"


def write_report(folder: Path, row: dict, shots: list[dict]) -> dict:
    code = SAFE_NAME.sub("-", str(row.get("code") or f"id-{row.get('id')}"))[:40]
    target = folder / code
    target.mkdir(parents=True, exist_ok=True)
    summary = str(row.get("summary") or "")
    log = str(row.get("log") or "")
    (target / "summary.txt").write_text(summary)
    (target / "log.txt").write_text(log[-MAX_LOG_CHARS:])
    saved = []
    for n, shot in enumerate(shots[:MAX_SHOTS]):
        ext = IMAGE_TYPES.get(str(shot.get("mime")))
        if not ext:
            continue
        try:
            data = base64.b64decode(str(shot.get("data") or ""), validate=True)
        except ValueError:
            continue
        if not data or len(data) > MAX_SHOT_BYTES:
            continue
        name = f"screenshot-{n + 1}.{ext}"
        (target / name).write_bytes(data)
        saved.append(name)
    return {
        "code": code,
        "kind": "feedback",
        "created_at": int(row.get("created_at") or 0),
        "version": str(row.get("version") or "")[:20],
        "os": str(row.get("os") or "")[:20],
        "first_line": first_line(summary),
        "folder": str(target),
        "screenshots": saved,
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--init", action="store_true", help="mark everything up to now as handled")
    parser.add_argument("--inbox", default=str(ROOT / ".scratch" / "feedback" / "inbox"))
    parser.add_argument("--keep-state", action="store_true", help="do not move the marker (dry run)")
    args = parser.parse_args()

    state = load_state()
    if args.init:
        now = int(time.time() * 1000)
        save_state({"diagnostics_after": now, "crashes_after": now})
        print(json.dumps({"new": 0, "init": now}))
        return

    reports = query(
        "SELECT id, created_at, code, version, os, summary, log FROM diagnostics "
        f"WHERE created_at > {state['diagnostics_after']} ORDER BY created_at ASC LIMIT {MAX_REPORTS}"
    )
    crashes = query(
        "SELECT id, created_at, last_seen_at, version, os, kind, repeats, message, backtrace, context FROM crashes "
        f"WHERE last_seen_at > {state['crashes_after']} ORDER BY last_seen_at ASC LIMIT {MAX_REPORTS}"
    )
    if not reports and not crashes:
        print(json.dumps({"new": 0}))
        return

    run = time.strftime("%Y%m%d-%H%M%S")
    folder = Path(args.inbox) / run
    folder.mkdir(parents=True, exist_ok=True)
    items = []
    for row in reports:
        rid = int(row["id"])
        shots = query(f"SELECT name, mime, bytes, data FROM diagnostic_attachments WHERE diagnostic_id = {rid} LIMIT {MAX_SHOTS}")
        items.append(write_report(folder, row, shots))
    for row in crashes:
        code = f"crash-{int(row['id'])}"
        target = folder / code
        target.mkdir(parents=True, exist_ok=True)
        (target / "summary.txt").write_text(str(row.get("message") or ""))
        (target / "log.txt").write_text((str(row.get("backtrace") or "") + "\n\n" + str(row.get("context") or ""))[-MAX_LOG_CHARS:])
        items.append({
            "code": code, "kind": "crash", "created_at": int(row.get("last_seen_at") or 0),
            "version": str(row.get("version") or "")[:20], "os": str(row.get("os") or "")[:20],
            "first_line": first_line(str(row.get("message") or "")), "repeats": int(row.get("repeats") or 1),
            "crash_kind": str(row.get("kind") or "")[:40], "folder": str(target), "screenshots": [],
        })

    # Identical first lines are almost always the same problem sent again: group them for the agent.
    groups: dict[str, list[str]] = {}
    for item in items:
        groups.setdefault(item["first_line"], []).append(item["code"])
    (folder / "index.json").write_text(json.dumps({"run": run, "items": items, "groups": groups}, indent=1) + "\n")

    if not args.keep_state:
        save_state({
            "diagnostics_after": max([state["diagnostics_after"]] + [int(r.get("created_at") or 0) for r in reports]),
            "crashes_after": max([state["crashes_after"]] + [int(r.get("last_seen_at") or 0) for r in crashes]),
        })
    print(json.dumps({"new": len(items), "inbox": str(folder), "run": run, "codes": [i["code"] for i in items]}))


if __name__ == "__main__":
    try:
        main()
    except subprocess.TimeoutExpired:
        sys.exit("feedback check: wrangler timed out")
