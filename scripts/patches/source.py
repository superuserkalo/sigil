"""Where game files and official notes come from.

Two sources of game files with the same interface:

- `GitHubSource` reads SteamTracking/GameTracking-Deadlock over HTTPS (the scheduled job).
- `LocalGitSource` reads a local bare clone of it (backfill; the clone is data only, nothing in
  it is run).

Everything fetched is untrusted data: hosts are fixed, sizes are capped, nothing is executed.
"""

import json
import os
import re
import subprocess
import urllib.parse
import urllib.request

REPO = "SteamTracking/GameTracking-Deadlock"
ALLOWED_HOSTS = {"api.github.com", "raw.githubusercontent.com", "api.steampowered.com"}
MAX_BYTES = 40 * 1024 * 1024  # abilities.vdata is about 8 MB today
USER_AGENT = "sigilmods-patch-diffs/1 (+https://sigilmods.app/patches)"
STEAM_NEWS = ("https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/"
              "?appid=1422450&count={count}&maxlength=0&feeds=steam_community_announcements")
_SHA = re.compile(r"^[0-9a-f]{40}$")
_BUILD = re.compile(r"^(\d{3,7})\b")


class SourceError(RuntimeError):
    pass


def http_get(url, token=None, max_bytes=MAX_BYTES, timeout=60):
    host = urllib.parse.urlsplit(url).hostname
    if urllib.parse.urlsplit(url).scheme != "https" or host not in ALLOWED_HOSTS:
        raise SourceError(f"host not allowed: {host}")
    req = urllib.request.Request(url, headers={"User-Agent": USER_AGENT})
    if token and host == "api.github.com":
        req.add_header("Authorization", f"Bearer {token}")
        req.add_header("Accept", "application/vnd.github+json")
    try:
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            data = resp.read(max_bytes + 1)
    except Exception as exc:  # network errors carry no secrets; keep the message short
        raise SourceError(f"fetch failed for {url.split('?')[0]}: {exc.__class__.__name__}") from None
    if len(data) > max_bytes:
        raise SourceError(f"response too large: {url.split('?')[0]}")
    return data


def decode(data, what):
    try:
        return data.decode("utf-8-sig")
    except UnicodeDecodeError:
        raise SourceError(f"{what} is not UTF-8 text") from None


def build_number(message):
    m = _BUILD.match(message or "")
    return int(m.group(1)) if m else None


class GitHubSource:
    def __init__(self, token=None):
        self.token = token

    def commits(self, paths, since=None, limit=300):
        """Commits that touched any of `paths`, newest first: [{sha, date, build}]."""
        seen = {}
        for path in (paths or [None]):
            page = 1
            while page <= 20:
                q = {"per_page": "100", "page": str(page)}
                if path:
                    q["path"] = path
                if since:
                    q["since"] = since
                url = f"https://api.github.com/repos/{REPO}/commits?" + urllib.parse.urlencode(q)
                items = json.loads(http_get(url, self.token, max_bytes=8 * 1024 * 1024))
                if not isinstance(items, list):
                    raise SourceError("unexpected commits response")
                for it in items:
                    sha = it.get("sha", "")
                    if not _SHA.match(sha):
                        continue
                    commit = it.get("commit") or {}
                    date = (commit.get("committer") or {}).get("date") or ""
                    seen[sha] = {"sha": sha, "date": date,
                                 "build": build_number(commit.get("message"))}
                if len(items) < 100 or len(seen) >= limit:
                    break
                page += 1
        return sorted(seen.values(), key=lambda c: c["date"], reverse=True)[:limit]

    def builds(self, paths, since=None):
        """Every build commit since `since`, oldest first, with the tracked paths it touched:
        [{sha, date, build, touched}]. One commit list per path tells which files changed."""
        touched = {}
        for path in paths:
            for c in self.commits([path], since=since):
                touched.setdefault(c["sha"], set()).add(path)
        out = []
        for c in self.commits([], since=since, limit=2000):
            if c["build"]:
                c["touched"] = sorted(touched.get(c["sha"], ()))
                out.append(c)
        out.sort(key=lambda c: (c["date"], c["build"]))
        return out

    def parent(self, sha):
        url = f"https://api.github.com/repos/{REPO}/commits/{sha}"
        data = json.loads(http_get(url, self.token, max_bytes=16 * 1024 * 1024))
        parents = data.get("parents") or []
        if not parents or not _SHA.match(parents[0].get("sha", "")):
            raise SourceError("commit has no parent")
        return parents[0]["sha"]

    def read(self, sha, path):
        if not _SHA.match(sha):
            raise SourceError("bad commit id")
        url = f"https://raw.githubusercontent.com/{REPO}/{sha}/{urllib.parse.quote(path)}"
        try:
            return decode(http_get(url), path)
        except SourceError as exc:
            if "HTTPError" in str(exc):
                return None
            raise


class LocalGitSource:
    def __init__(self, git_dir):
        self.git_dir = os.path.abspath(git_dir)

    def _git(self, *args):
        env = {"PATH": os.environ.get("PATH", ""), "GIT_CONFIG_NOSYSTEM": "1",
               "HOME": os.environ.get("HOME", ""), "GIT_NO_LAZY_FETCH": "1"}
        out = subprocess.run(["git", f"--git-dir={self.git_dir}", *args], capture_output=True,
                             env=env, check=False)
        if out.returncode != 0:
            return None
        return out.stdout

    def commits(self, paths, since=None, limit=100000):
        args = ["log", "--format=%H%x09%cI%x09%s", "HEAD"]
        if since:
            args.insert(1, f"--since={since}")
        out = self._git(*args, "--", *paths)
        if out is None:
            raise SourceError("git log failed")
        res = []
        for line in out.decode("utf-8", "replace").splitlines():
            sha, date, subject = (line.split("\t", 2) + ["", ""])[:3]
            if _SHA.match(sha):
                res.append({"sha": sha, "date": date, "build": build_number(subject)})
        return res[:limit]

    def builds(self, paths, since=None):
        """Every build commit since `since`, oldest first, with the tracked paths it touched."""
        args = ["log", "--format=@%H%x09%cI%x09%s", "--name-only", "--no-renames", "HEAD"]
        if since:
            args.insert(1, f"--since={since}")
        out = self._git(*args)
        if out is None:
            raise SourceError("git log failed")
        res, cur, wanted = [], None, set(paths)
        for line in out.decode("utf-8", "replace").splitlines():
            if line.startswith("@"):
                sha, date, subject = (line[1:].split("\t", 2) + ["", ""])[:3]
                cur = None
                if _SHA.match(sha):
                    cur = {"sha": sha, "date": date, "build": build_number(subject),
                           "touched": set()}
                    res.append(cur)
            elif line and cur is not None and line in wanted:
                cur["touched"].add(line)
        out = []
        for c in res:
            if c["build"]:
                c["touched"] = sorted(c["touched"])
                out.append(c)
        out.sort(key=lambda c: (c["date"], c["build"]))
        return out

    def parent(self, sha):
        out = self._git("rev-parse", f"{sha}^")
        if not out:
            raise SourceError("commit has no parent")
        return out.decode().strip()

    def read(self, sha, path):
        out = self._git("cat-file", "blob", f"{sha}:{path}")
        if out is None:
            return None
        if len(out) > MAX_BYTES:
            raise SourceError(f"{path} too large")
        return decode(out, path)


def steam_news(count=300):
    data = json.loads(http_get(STEAM_NEWS.format(count=int(count)), max_bytes=16 * 1024 * 1024))
    items = ((data or {}).get("appnews") or {}).get("newsitems") or []
    out = []
    for it in items:
        if not isinstance(it, dict):
            continue
        if it.get("feedname") not in (None, "steam_community_announcements"):
            continue  # Valve's own announcements only, never third-party press feeds
        out.append({
            "gid": str(it.get("gid", ""))[:32],
            "title": str(it.get("title", ""))[:200],
            "url": str(it.get("url", ""))[:500],
            "date": int(it.get("date") or 0),
            "tags": [str(t) for t in (it.get("tags") or [])][:40],
            "contents": str(it.get("contents", ""))[:400000],
        })
    return out
