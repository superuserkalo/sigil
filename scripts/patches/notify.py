#!/usr/bin/env python3
"""Post new Deadlock patch diffs to a Discord channel (optional).

    DISCORD_WEBHOOK_URL=... python3 scripts/patches/notify.py new-ids.txt

Does nothing when DISCORD_WEBHOOK_URL is unset. The URL is a secret: it is never printed, and
only Discord's own webhook address is accepted.
"""

import json
import os
import re
import sys
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
DATA = ROOT / "site" / "data" / "patches"
HOOK = re.compile(r"^https://(?:discord\.com|discordapp\.com)/api/webhooks/\d+/[A-Za-z0-9_-]+$")
_ID = re.compile(r"^\d{4}-\d{2}-\d{2}-\d{3,7}(?:-\d{1,2})?$")
MAX_POSTS = 5


def message(p):
    c = p["counts"]
    on = p.get("official_notes")
    tail = (f", {c['not_in_notes']} not in the official notes" if on
            else ", no notes from Valve on Steam")
    return (f"Deadlock build {p['build']} ({p['date']}): {c['changes']} changes to "
            f"{c['heroes']} heroes and {c['items']} items{tail}.\n"
            f"https://sigilmods.app/patches/{p['id']}")


def main(argv):
    url = os.environ.get("DISCORD_WEBHOOK_URL", "").strip()
    if not url:
        print("no webhook configured; skipping")
        return 0
    if not HOOK.match(url):
        print("error: DISCORD_WEBHOOK_URL is not a Discord webhook address", file=sys.stderr)
        return 1
    ids = [i.strip() for i in Path(argv[1]).read_text().splitlines() if _ID.match(i.strip())]
    for pid in ids[-MAX_POSTS:]:
        p = json.loads((DATA / f"{pid}.json").read_text())
        body = json.dumps({"content": message(p), "allowed_mentions": {"parse": []}}).encode()
        req = urllib.request.Request(url, data=body, method="POST", headers={
            "Content-Type": "application/json", "User-Agent": "sigilmods-patch-diffs/1"})
        try:
            with urllib.request.urlopen(req, timeout=20) as resp:
                resp.read(1024)
        except Exception as exc:  # never echo the URL
            print(f"error: Discord post for {pid} failed ({exc.__class__.__name__})", file=sys.stderr)
            return 1
        print(f"posted {pid}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
