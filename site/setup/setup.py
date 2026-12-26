#!/usr/bin/env python3
"""Installs a config built on sigilmods.app/deadlock-config into Deadlock on Linux, or takes it out
again (--uninstall). The same job as setup.ps1, step for step; build.json holds what the config is.

The mods (CompLock's) are in the zip's mods folder; one that is not is downloaded from
deadlockconfig.com, their own site. Each is checked by SHA-256 before anything is written.
Python 3.8 and later, no packages.
"""
import argparse
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import zlib
from pathlib import Path

HERE = Path(__file__).resolve().parent
STOCK = "https://raw.githubusercontent.com/SteamTracking/GameTracking-Deadlock/master/game/citadel/gameinfo.gi"
MODS = "sigil-config-mods.json"
SAVED = ".before-config"
BEGIN, END = "// sigil config begin", "// sigil config end"
SLOT_FILE = re.compile(r"pak\d\d_(dir|\d{3})\.vpk")
MOUNT = re.compile(r'^[ \t]*Game[ \t]+"?(citadel[/\\][^\s"]+)"?', re.I | re.M)


class Stop(Exception):
    pass


def read(path):
    return Path(path).read_bytes().decode("utf-8-sig", "surrogateescape")


def write(path, text):
    tmp = Path(str(path) + ".new")
    tmp.write_bytes(text.encode("utf-8", "surrogateescape"))
    os.replace(tmp, path)


def sha(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def step(name, what):
    print(f"  {name:<34} {what}", flush=True)


def saved(path):
    return Path(str(path) + SAVED)


def save_before(path):
    if path.exists():
        shutil.copyfile(path, saved(path))


# ---------------------------------------------------------------- finding the game

def steam_dirs(given):
    home = Path.home()
    dirs = [Path(given)] if given else [home / p for p in (
        ".local/share/Steam", ".steam/steam", ".steam/root",
        ".var/app/com.valvesoftware.Steam/.local/share/Steam", "snap/steam/common/.local/share/Steam")]
    return [d for d in dirs if d.is_dir()]


def is_game(path):
    return (Path(path) / "game" / "citadel").is_dir()


def find_game(given, steams):
    if given:
        if is_game(given):
            return Path(given)
        raise Stop(f"No Deadlock in {given}")
    for steam in steams:
        libraries = [steam]
        vdf = steam / "steamapps" / "libraryfolders.vdf"
        if vdf.is_file():
            libraries += [Path(m) for m in re.findall(r'"path"\s+"([^"]+)"', read(vdf))]
        for library in libraries:
            path = library / "steamapps" / "common" / "Deadlock"
            if is_game(path):
                return path
    raise Stop("Deadlock was not found. Run ./install.sh --game <the Deadlock folder>")


def running():
    try:
        out = subprocess.run(["ps", "-eo", "args"], capture_output=True, text=True, check=False).stdout
    except OSError:
        return False
    return re.search(r"(?i)win64[/\\](deadlock|project8)\.exe", out) is not None


# ---------------------------------------------------------------- the mods

def fetch(url, path):
    req = urllib.request.Request(url, headers={"User-Agent": "sigilmods-config-setup"})
    with urllib.request.urlopen(req, timeout=60) as r, open(path, "wb") as f:
        shutil.copyfileobj(r, f)


def get_mod(files, key, source, tmp):
    """One mod's files, downloaded, joined, inflated and checked: [(suffix, path, sha256)]."""
    if key not in files:
        raise Stop(f"CompLock no longer has {key}. Build the config again on sigilmods.app/deadlock-config")
    out = []
    for i, part in enumerate(files[key]["parts"]):
        name = re.fullmatch(r"pak\d\d(_(?:dir|\d{3})\.vpk)", part["name"])
        if not name:
            raise Stop("CompLock's list names a file this setup does not know: " + part["name"])
        urls = part["url"] if isinstance(part["url"], list) else [part["url"]]
        inflate = zlib.decompressobj(-15)
        vpk = tmp / f"{key}.{i}.vpk"
        with open(vpk, "wb") as out_file:
            for url in urls:
                if not re.fullmatch(r"/dl/pack/[A-Za-z0-9._-]+", url):
                    raise Stop("CompLock's list has an address this setup does not know: " + url)
                piece = tmp / "piece"
                fetch(source + url, piece)
                with open(piece, "rb") as f:
                    for block in iter(lambda: f.read(1 << 20), b""):
                        out_file.write(inflate.decompress(block))
            out_file.write(inflate.flush())
        if vpk.stat().st_size != part["size"] or sha(vpk) != part["sha256"]:
            raise Stop(files[key]["title"] + " did not download correctly. Run this again.")
        out.append((name.group(1), vpk, part["sha256"]))
    return out


def packed_mod(mod, tmp):
    """One mod's files out of the zip, checked: [(suffix, path, sha256)]."""
    out = []
    for i, f in enumerate(mod["files"]):
        if not re.fullmatch(r"mods/[^/\\]+\.vpk", f["file"]) or not re.fullmatch(r"_(dir|\d{3})\.vpk", f["suffix"]):
            raise Stop("This zip names a file this setup does not know: " + f["file"])
        path, copy = HERE.parent / f["file"], tmp / f"{mod['num']}.{i}.vpk"
        if not path.is_file() or path.stat().st_size != f["size"] or sha(path) != f["sha256"]:
            raise Stop(f"{f['file']} is missing or damaged. Extract the whole zip again.")
        shutil.copyfile(path, copy)
        out.append((f["suffix"], copy, f["sha256"]))
    return out


def remove_mods(addons):
    """Takes out the mods an earlier run put in. A file changed since stays."""
    record = addons / MODS
    if not record.is_file():
        return 0
    gone = 0
    for mod in json.loads(read(record))["mods"]:
        if not SLOT_FILE.fullmatch(mod["file"]):
            continue
        for path in (addons / mod["file"], addons / (mod["file"] + ".disabled")):
            if path.is_file() and sha(path) == mod["sha256"]:
                path.unlink()
                gone += 1
    record.unlink()
    return gone


# ---------------------------------------------------------------- the text files

def add_mounts(text, old):
    """Folders other mod managers mounted in the player's gameinfo.gi go into the new one."""
    have = {m.replace("\\", "/").lower() for m in MOUNT.findall(text)}
    extra = []
    for m in MOUNT.findall(old):
        if m.replace("\\", "/").lower() not in have:
            have.add(m.replace("\\", "/").lower())
            extra.append(m)
    at = re.search(r"^([ \t]*)Game[ \t]+citadel/addons[ \t]*(\r?\n)", text, re.I | re.M)
    if not extra or not at:
        return text
    return text[:at.end()] + "".join(f"{at[1]}Game\t\t{m}{at[2]}" for m in extra) + text[at.end():]


# The player keeps their own gameinfo.gi: only the settings they picked go into it, each marked, with
# the value it had, so they can be taken out again.
OWN = "// sigil-own"


def convars_at(text):
    """Where the ConVars section's settings start and end, or None."""
    head = re.search(r'^[ \t]*"?ConVars"?[ \t]*(?://.*)?\r?\n\s*\{[^\n]*\n', text, re.I | re.M)
    if not head:
        return None
    depth, at = 1, head.end()
    for line in text[head.end():].splitlines(keepends=True):
        bare = re.sub(r'"[^"]*"|//.*', "", line)
        depth += bare.count("{") - bare.count("}")
        if depth <= 0:
            return head.end(), at
        at += len(line)
    return None


def drop_own(text):
    out = []
    for line in text.splitlines(keepends=True):
        if OWN in line:
            was = re.search(re.escape(OWN) + r" was (.*?)\r?\n?$", line)
            if not was:
                continue
            line = was[1] + ("\r\n" if line.endswith("\r\n") else "\n")
        out.append(line)
    return "".join(out)


def add_own(text, settings, mount):
    eol = "\r\n" if "\r\n" in text else "\n"
    if mount and not re.search(r"^[ \t]*Game[ \t]+\"?citadel[/\\]addons\"?[ \t]*(?://.*)?\r?$", text, re.I | re.M):
        game = re.search(r"^([ \t]*)Game[ \t]+\"?citadel\"?[ \t]*(?://.*)?\r?$", text, re.I | re.M)
        if not game:
            raise Stop("gameinfo.gi has no line for the game's own files. Verify the game files in Steam, then run this again.")
        text = text[:game.start()] + f"{game[1]}Game citadel/addons {OWN}{eol}" + text[game.start():]
    for key, value in settings:
        if not re.fullmatch(r"[A-Za-z0-9_.]+", key) or not re.fullmatch(r"[A-Za-z0-9_. -]*", value):
            continue
        at = convars_at(text)
        if not at:
            raise Stop("gameinfo.gi has no ConVars section. Verify the game files in Steam, then run this again.")
        have = re.compile(r'^([ \t]*)"?' + re.escape(key) + r'"?[ \t]+"?[^"\s{]*"?[ \t]*(?://.*)?$', re.I | re.M).search(text.replace("\r", " "), *at)
        if have:
            text = text[:have.start()] + f'{have[1]}"{key}" "{value}" {OWN} was {have[0].rstrip()}' + ("\r" if eol == "\r\n" else "") + text[have.end():]
        else:
            text = text[:at[0]] + f'\t\t"{key}" "{value}" {OWN}{eol}' + text[at[0]:]
    return text


def remove_block(text):
    a = text.find(BEGIN)
    b = text.find(END, a) if a != -1 else -1
    return text if b == -1 else (text[:a] + text[b + len(END):]).rstrip("\r\n ")


def is_ours(path):
    return path.is_file() and "sigil-perf" in read(path)


def find_video(steams, citadel):
    found = [p for s in steams for p in s.glob("userdata/*/1422450/local/cfg/video.txt")]
    if found:
        return max(found, key=lambda p: p.stat().st_mtime)
    path = citadel / "cfg" / "video.txt"
    return path if path.is_file() else None


def set_video(text, settings):
    for key, value in settings:
        if not re.fullmatch(r"[A-Za-z0-9_.]+", key) or not re.fullmatch(r"[A-Za-z0-9_.-]*", value):
            continue
        pattern = r'("setting\.' + re.escape(key) + r'"\s+")[^"]*"'
        if re.search(pattern, text):
            text = re.sub(pattern, lambda m: m[1] + value + '"', text)
        elif "}" in text:
            at = text.rindex("}")
            text = text[:at] + f'\t"setting.{key}"\t\t"{value}"\n' + text[at:]
    return text


# ---------------------------------------------------------------- the two jobs

def install(citadel, steams, args):
    build = json.loads(read(HERE / "build.json"))
    new = HERE / "files"
    addons, gi = citadel / "addons", citadel / "gameinfo.gi"
    with tempfile.TemporaryDirectory(prefix="sigil-config-") as tmp:
        tmp = Path(tmp)
        # Everything is downloaded and checked first: a failure here leaves the game as it was.
        if build.get("stock"):
            try:
                fetch(args.stock, tmp / "stock.gi")
                same = sha(tmp / "stock.gi") == build["stock"]
            except OSError:
                same = True
            if not same:
                raise Stop("Deadlock was updated after this config was made. Download it again:\n" + build["link"])
        mods = []
        for mod in build["mods"]:
            if mod.get("files"):
                mods.append((int(mod["num"]), mod["title"], packed_mod(mod, tmp)))
        missing = [mod for mod in build["mods"] if not mod.get("files")]
        if missing:
            fetch(args.source + "/docs/pack/pack-data.json", tmp / "list.json")
            files = json.loads(read(tmp / "list.json"))["files"]
            for mod in missing:
                step(mod["title"], "downloading")
                parts = get_mod(files, mod["pak"], args.source, tmp)
                mods.append((int(files[mod["pak"]]["num"]), mod["title"], parts))
        print()

        addons.mkdir(parents=True, exist_ok=True)
        remove_mods(addons)
        used = {int(m[1]) for m in (re.match(r"pak(\d\d)_", p.name) for p in addons.iterdir()) if m}
        record = []
        for num, title, parts in sorted(mods, key=lambda m: m[0]):
            slot = max(1, num)
            while slot in used:
                slot += 1
            if slot > 99:
                raise Stop(f"No free mod slot is left in {addons}")
            used.add(slot)
            for suffix, path, digest in parts:
                name = f"pak{slot:02d}{suffix}"
                record.append({"file": name, "sha256": digest})
                # Written before the file, so a run that stops half way can still be taken out.
                write(addons / MODS, json.dumps({"mods": record}, indent=1))
                shutil.move(str(path), addons / name)
            step(title, f"addons/pak{slot:02d}_dir.vpk")

        if build.get("own"):
            if build["set"] or build["mods"]:
                write(gi, add_own(drop_own(read(gi)), build["set"], bool(build["mods"])))
                step("gameinfo.gi", f"yours, {len(build['set'])} settings added")
        else:
            text = read(new / "gameinfo.gi")
            if gi.is_file():
                had = drop_own(read(gi))
                text = add_mounts(text, had)
                if not is_ours(gi):
                    write(saved(gi), had)
            write(gi, text)
            step("gameinfo.gi", f"{build['lines']} settings")

        if (new / "autoexec.cfg").is_file():
            to = citadel / "cfg" / "autoexec.cfg"
            to.parent.mkdir(parents=True, exist_ok=True)
            ours = BEGIN + "\n" + read(new / "autoexec.cfg").strip() + "\n" + END + "\n"
            old = ""
            if to.is_file():
                had = read(to)
                if BEGIN not in had:
                    save_before(to)
                if not build.get("wholeAutoexec"):
                    old = remove_block(had)
            write(to, old.rstrip() + "\n\n" + ours if old.strip() else ours)
            step("autoexec.cfg", "written")

        if build["video"]:
            video = find_video(steams, citadel)
            if video:
                if not saved(video).exists():
                    save_before(video)
                write(video, set_video(read(video), build["video"]))
                step("video.txt", f"{len(build['video'])} settings")
            else:
                step("video.txt", "not found: start Deadlock once, then run this again")
        if build.get("launch"):
            step("Steam > Deadlock > Properties", build["launch"])
    print("\nInstalled. Start Deadlock.")


def uninstall(citadel, steams):
    step("Mods", f"{remove_mods(citadel / 'addons')} removed")
    gi = citadel / "gameinfo.gi"
    if is_ours(gi):
        if saved(gi).is_file():
            os.replace(saved(gi), gi)
            step("gameinfo.gi", "put back")
        else:
            step("gameinfo.gi", "Steam > Deadlock > Properties > Installed Files > Verify puts it back")
    elif gi.is_file() and OWN in read(gi):
        write(gi, drop_own(read(gi)))
        step("gameinfo.gi", "put back")
    else:
        step("gameinfo.gi", "has no config in it")
    if saved(gi).is_file():
        saved(gi).unlink()
    auto = citadel / "cfg" / "autoexec.cfg"
    if auto.is_file() and BEGIN in read(auto):
        rest = remove_block(read(auto))
        if rest.strip():
            write(auto, rest + "\n")
        elif saved(auto).is_file():
            os.replace(saved(auto), auto)
        else:
            auto.unlink()
        if saved(auto).is_file():
            saved(auto).unlink()
        step("autoexec.cfg", "put back")
    video = find_video(steams, citadel)
    if video and saved(video).is_file():
        os.replace(saved(video), video)
        step("video.txt", "put back")
    print("\nRemoved.")


def main():
    ap = argparse.ArgumentParser(description="Install or remove a Deadlock config from sigilmods.app")
    ap.add_argument("--uninstall", action="store_true")
    ap.add_argument("--game", default="", help="the Deadlock folder, when Steam does not know it")
    ap.add_argument("--steam", default="", help=argparse.SUPPRESS)
    ap.add_argument("--source", default="https://deadlockconfig.com", help=argparse.SUPPRESS)
    ap.add_argument("--stock", default=STOCK, help=argparse.SUPPRESS)
    args = ap.parse_args()
    print("\nDeadlock config, sigilmods.app\n")
    try:
        if running():
            raise Stop("Deadlock is running. Close it, then run this again.")
        steams = steam_dirs(args.steam)
        root = find_game(args.game, steams)
        print(f"  {root}\n")
        if args.uninstall:
            uninstall(root / "game" / "citadel", steams)
        else:
            install(root / "game" / "citadel", steams, args)
    except (Stop, OSError, ValueError, KeyError, zlib.error) as error:
        print(f"\n{error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
