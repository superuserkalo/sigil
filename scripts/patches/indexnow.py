#!/usr/bin/env python3
"""Tell search engines which sigilmods.app pages a patch diffs publish changed (IndexNow).

    python3 -I scripts/patches/indexnow.py changes.patch new-ids.txt

Run by the notify job of .github/workflows/patch-diffs.yml after the publish job pushed. It reads
the paths the generated change touched, turns the pages among them into URLs on sigilmods.app
(patch pages, hero pages, the /patches index), leaves out pages marked noindex, waits until the
newest patch page is live, and sends one IndexNow request to api.indexnow.org, which shares it
with the search engines that take part (Bing, Yandex, Seznam, Naver and others).

The key is public by design: it is the file site/<key>.txt, served at the site root, which proves
the site asked for the request. No secret is read. Any failure prints one line and exits 0: a
missed ping never fails the job, and the sitemap still lists every page.
"""

import json
import re
import sys
import time
import urllib.error
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
SITE_DIR = ROOT / "site"
HOST = "sigilmods.app"
SITE = "https://" + HOST
ENDPOINT = "https://api.indexnow.org/indexnow"
MAX_URLS = 10000
WAIT_SECONDS = 480

_DIFF = re.compile(r"^diff --git a/(\S+) b/(\S+)$")
_PATCH_PAGE = re.compile(r"^site/patches/(\d{4}-\d{2}-\d{2}-\d{3,7}(?:-\d{1,2})?)\.html$")
_HERO_PAGE = re.compile(r"^site/patches/hero/([a-z0-9-]+)\.html$")
_ID = re.compile(r"^\d{4}-\d{2}-\d{2}-\d{3,7}(?:-\d{1,2})?$")
_KEY = re.compile(r"^[a-f0-9]{32}$")


def changed_paths(patch_text):
    """Every path a git patch touches (both sides of a rename)."""
    paths = []
    for line in patch_text.splitlines():
        m = _DIFF.match(line)
        if m:
            for p in m.groups():
                if p not in paths:
                    paths.append(p)
    return paths


def url_for(path):
    """The page URL for a generated file, or None for anything that is not a page."""
    if path == "site/patches.html":
        return SITE + "/patches"
    if path == "site/patches/undocumented.html":
        return SITE + "/patches/undocumented"
    m = _PATCH_PAGE.match(path)
    if m:
        return f"{SITE}/patches/{m.group(1)}"
    m = _HERO_PAGE.match(path)
    if m:
        return f"{SITE}/patches/hero/{m.group(1)}"
    return None


def is_noindex(path, root=ROOT):
    """True for a page the site asks search engines not to list. A removed page is not noindex:
    telling the engines it is gone is part of IndexNow."""
    f = root / path
    if not f.is_file():
        return False
    head = f.read_text(errors="replace")[:6000]
    return bool(re.search(r'<meta name="robots" content="[^"]*noindex', head))


def urls(patch_text, root=ROOT):
    out = []
    for path in changed_paths(patch_text):
        u = url_for(path)
        if u and u not in out and not is_noindex(path, root):
            out.append(u)
    # Sorted, so the same change always sends the same request.
    return sorted(out)[:MAX_URLS]


def find_key(site_dir=SITE_DIR):
    for f in sorted(site_dir.glob("*.txt")):
        if _KEY.match(f.stem) and f.read_text().strip() == f.stem:
            return f.stem
    return None


def wait_live(url, seconds=WAIT_SECONDS):
    """Wait until the host serves the page (the deploy after the push takes a minute or two)."""
    deadline = time.time() + seconds
    while True:
        try:
            req = urllib.request.Request(url, method="HEAD", headers={"User-Agent": "sigil-indexnow"})
            with urllib.request.urlopen(req, timeout=20) as r:
                if r.status == 200:
                    return True
        except (urllib.error.URLError, OSError):
            pass
        if time.time() >= deadline:
            return False
        time.sleep(15)


def main(argv):
    if len(argv) < 2:
        print("usage: indexnow.py changes.patch [new-ids.txt]")
        return 0
    try:
        patch_text = Path(argv[1]).read_text(errors="replace")
        new_ids = []
        if len(argv) > 2 and Path(argv[2]).is_file():
            new_ids = [x.strip() for x in Path(argv[2]).read_text().split() if _ID.match(x.strip())]
        key = find_key()
        if not key:
            print("indexnow: no key file in site/; skipping")
            return 0
        found = urls(patch_text)
        if not found:
            print("indexnow: no indexable page changed; nothing to send")
            return 0
        probe = f"{SITE}/patches/{sorted(new_ids)[-1]}" if new_ids else SITE + "/patches"
        if not wait_live(probe):
            print(f"indexnow: {probe} is not live after {WAIT_SECONDS} s; sending anyway")
        body = json.dumps({"host": HOST, "key": key, "keyLocation": f"{SITE}/{key}.txt",
                           "urlList": found}).encode()
        req = urllib.request.Request(ENDPOINT, data=body, method="POST",
                                     headers={"Content-Type": "application/json; charset=utf-8",
                                              "User-Agent": "sigil-indexnow"})
        with urllib.request.urlopen(req, timeout=30) as r:
            print(f"indexnow: sent {len(found)} URLs, HTTP {r.status}")
    except urllib.error.HTTPError as e:
        print(f"indexnow: HTTP {e.code} from the endpoint; not retried")
    except Exception as e:  # never fail the job over a ping
        print(f"indexnow: {type(e).__name__}: {e}")
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
