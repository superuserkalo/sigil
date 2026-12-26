#!/usr/bin/env python3
"""The scripts in the config builder's zip (site/setup/), run against a made-up Deadlock folder and
a local stand-in for deadlockconfig.com. Runs setup.ps1 on Windows and setup.py elsewhere:

  python3 -I site/test/setup_test.py

CI runs it on both (.github/workflows/config-setup.yml). No network beyond this machine.
"""
import functools
import hashlib
import http.server
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
import zlib
from pathlib import Path

SETUP = Path(__file__).resolve().parent.parent / "setup"
WINDOWS = os.name == "nt"
STOCK = '"GameInfo"\n{\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\t\t\t\tcitadel\n\t\t}\n\t}\n}\n'
BUILT = STOCK.replace("\t\t\tGame\t\t\t\tcitadel\n", "\t\t\tGame citadel/addons\n\t\t\tGame\t\t\t\tcitadel\n") + '// sigil-perf r_farz "7000"\n'
VIDEO = '"video.cfg"\n{\n\t"Version"\t\t"16"\n\t"setting.shaderquality"\t\t"1"\n}\n'


class Quiet(http.server.SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def put(path, text):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(text if isinstance(text, bytes) else text.encode())


def get(path):
    return path.read_bytes().decode()


def deflate(data):
    c = zlib.compressobj(9, zlib.DEFLATED, -15)
    return c.compress(data) + c.flush()


class World:
    def __init__(self, tmp, name):
        self.root = tmp / name
        self.www, self.zip, self.steam = self.root / "www", self.root / "my zip", self.root / "Steam"
        self.game = self.root / "Library 2" / "steamapps" / "common" / "Deadlock"
        self.citadel = self.game / "game" / "citadel"
        self.addons, self.gi = self.citadel / "addons", self.citadel / "gameinfo.gi"
        self.auto = self.citadel / "cfg" / "autoexec.cfg"
        self.video = self.steam / "userdata" / "42" / "1422450" / "local" / "cfg" / "video.txt"
        library = str(self.root / "Library 2").replace("\\", "\\\\")
        put(self.steam / "steamapps" / "libraryfolders.vdf", '"libraryfolders"\n{\n\t"1"\n\t{\n\t\t"path"\t\t"%s"\n\t}\n}\n' % library)
        put(self.gi, STOCK)
        # The list as CompLock writes it: one mod in one download, one in two.
        self.hud, self.cloth = os.urandom(300_000), os.urandom(5000) * 40
        packed = deflate(self.cloth)
        half = len(packed) // 2
        put(self.www / "dl/pack/hud.aa.z", deflate(self.hud))
        put(self.www / "dl/pack/cloth.0.z", packed[:half])
        put(self.www / "dl/pack/cloth.1.z", packed[half:])
        self.list = {"files": {
            "hud.vpk": self.entry(1, "HUD++", "pak01_dir.vpk", self.hud, "/dl/pack/hud.aa.z"),
            "nocloth_dir.vpk": self.entry(7, "No Cloth", "pak07_dir.vpk", self.cloth, ["/dl/pack/cloth.0.z", "/dl/pack/cloth.1.z"])}}
        self.publish()
        put(self.www / "stock.gi", STOCK)
        self.build = {"link": "https://sigilmods.app/deadlock-config#config", "stock": hashlib.sha256(STOCK.encode()).hexdigest(), "lines": 1,
                      "mods": [{"title": "Cloth simulation off", "pak": "nocloth_dir.vpk"}, {"title": "HUD++", "pak": "hud.vpk"}],
                      "video": [["shaderquality", "0"], ["r_low_latency", "2"]], "wholeAutoexec": False, "launch": ""}
        shutil.copytree(SETUP, self.zip / "setup")
        put(self.zip / "setup/files/gameinfo.gi", BUILT)
        put(self.zip / "setup/files/autoexec.cfg", "fps_max 240\n")
        handler = functools.partial(Quiet, directory=str(self.www))
        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), handler)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    @staticmethod
    def entry(num, title, name, data, url):
        return {"num": num, "title": title, "parts": [{"name": name, "size": len(data), "sha256": hashlib.sha256(data).hexdigest(), "url": url}]}

    def publish(self):
        put(self.www / "docs/pack/pack-data.json", json.dumps(self.list))

    def run(self, uninstall=False):
        put(self.zip / "setup" / "build.json", json.dumps(self.build))
        url = "http://127.0.0.1:%d" % self.server.server_port
        if WINDOWS:
            cmd = ["powershell", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", str(self.zip / "setup" / "setup.ps1"),
                   "-Source", url, "-Stock", url + "/stock.gi", "-Steam", str(self.steam), "-NoPause"] + (["-Uninstall"] if uninstall else [])
        else:
            cmd = [sys.executable, str(self.zip / "setup" / "setup.py"), "--source", url, "--stock", url + "/stock.gi",
                   "--steam", str(self.steam)] + (["--uninstall"] if uninstall else [])
        r = subprocess.run(cmd, capture_output=True, text=True, timeout=120, stdin=subprocess.DEVNULL)
        self.out = r.stdout + r.stderr
        return r.returncode

    def tree(self):
        return {str(p.relative_to(self.root)): p.read_bytes() for base in (self.game, self.steam) for p in base.rglob("*") if p.is_file()}

    def close(self):
        self.server.shutdown()
        self.server.server_close()


def test_install_again_and_remove(w):
    put(w.addons / "pak01_dir.vpk", b"the player's own mod")
    put(w.auto, "bind F5 toggleconsole\n")
    put(w.video, VIDEO)
    before = w.tree()
    for _ in range(2):  # a second run replaces the first
        assert w.run() == 0, w.out
        assert (w.addons / "pak01_dir.vpk").read_bytes() == b"the player's own mod"
        assert (w.addons / "pak02_dir.vpk").read_bytes() == w.hud, "HUD++ is not in the next free slot"
        assert (w.addons / "pak07_dir.vpk").read_bytes() == w.cloth
        assert len(list(w.addons.glob("*.vpk"))) == 3
        assert get(w.gi) == BUILT
        auto = get(w.auto)
        assert auto.startswith("bind F5 toggleconsole") and auto.count("fps_max 240") == 1, auto
        assert '"setting.shaderquality"\t\t"0"' in get(w.video) and '"setting.r_low_latency"\t\t"2"' in get(w.video)
        assert get(w.video).rstrip().endswith("}")
    assert w.run(uninstall=True) == 0, w.out
    after = w.tree()
    assert {k: v.split() for k, v in after.items()} == {k: v.split() for k, v in before.items()}, sorted(set(after) ^ set(before))


def test_an_empty_game_folder(w):
    assert w.run() == 0, w.out
    assert (w.addons / "pak01_dir.vpk").read_bytes() == w.hud
    assert "fps_max 240" in get(w.auto)
    assert "video.txt" in w.out
    assert w.run(uninstall=True) == 0, w.out
    assert not w.auto.exists() and get(w.gi) == STOCK and not list(w.addons.iterdir())


def test_other_managers_folders_stay_mounted(w):
    put(w.gi, STOCK.replace("\t\t\tGame\t\t\t\tcitadel\n", "\t\t\tGame citadel/addons/profile_a\n\t\t\tGame\t\t\t\tcitadel\n"))
    assert w.run() == 0, w.out
    lines = [line.split() for line in get(w.gi).splitlines()]
    order = [line[1] for line in lines if line[:1] == ["Game"]]
    assert order == ["citadel/addons", "citadel/addons/profile_a", "citadel"], order


def test_no_mods_needs_no_list(w):
    w.build["mods"] = []
    w.build["video"] = []
    shutil.rmtree(w.www / "docs")
    assert w.run() == 0, w.out
    assert get(w.gi) == BUILT


def test_the_mods_in_the_zip(w):
    put(w.zip / "mods/HUD++ (Cumulative damage).vpk", w.hud)
    put(w.zip / "mods/Cloth's off.vpk", w.cloth)
    pack = lambda data, name: [{"file": name, "suffix": "_dir.vpk", "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}]
    w.build["mods"] = [{"title": "Cloth", "pak": "nocloth_dir.vpk", "num": 7, "files": pack(w.cloth, "mods/Cloth's off.vpk")},
                       {"title": "HUD++", "pak": "hud.vpk", "num": 1, "files": pack(w.hud, "mods/HUD++ (Cumulative damage).vpk")}]
    shutil.rmtree(w.www / "docs")  # nothing to download
    put(w.addons / "pak01_dir.vpk", b"the player's own mod")
    for _ in range(2):
        assert w.run() == 0, w.out
        assert (w.addons / "pak01_dir.vpk").read_bytes() == b"the player's own mod"
        assert (w.addons / "pak02_dir.vpk").read_bytes() == w.hud and (w.addons / "pak07_dir.vpk").read_bytes() == w.cloth
        assert (w.zip / "mods/HUD++ (Cumulative damage).vpk").is_file(), "the zip's own file was moved"
    assert w.run(uninstall=True) == 0, w.out
    before = w.tree()
    put(w.zip / "mods/Cloth's off.vpk", w.cloth[:-1])
    assert w.run() == 1 and "Extract the whole zip again" in w.out, w.out
    assert w.tree() == before


MINE = ('"GameInfo"\n{\n\tFileSystem\n\t{\n\t\tSearchPaths\n\t\t{\n\t\t\tGame\t\t\t\tcitadel\n\t\t}\n\t}\n'
        '\tConVars\n\t{\n\t\t"rate"\n\t\t{\n\t\t\t"min" "98304"\n\t\t}\n\t\t"r_farz" "3000" // mine\n\t\t"citadel_camera_hero_fov"\t"95"\n\t}\n'
        '\tOther\n\t{\n\t\t"r_aspectratio" "1"\n\t}\n}\n')


def test_the_players_own_gameinfo_stays(w):
    for eol in ("\n", "\r\n"):
        mine = MINE.replace("\n", eol)
        put(w.gi, mine)
        w.build.update(own=True, stock="", video=[], set=[["citadel_camera_hero_fov", "110"], ["r_aspectratio", "2.15"]])
        shutil.rmtree(w.zip / "setup/files", ignore_errors=True)
        for _ in range(2):  # a second run replaces the first
            assert w.run() == 0, w.out
            text = get(w.gi)
            assert '"r_farz" "3000" // mine' in text and '"min" "98304"' in text, text
            assert text.count("Game citadel/addons") == 1 and text.index("citadel/addons") < text.index("Game\t\t\t\tcitadel"), text
            assert text.count('"citadel_camera_hero_fov" "110"') == 1 and text.count('"r_aspectratio" "2.15"') == 1, text
            assert text.index('"r_aspectratio" "2.15"') < text.index("Other") and '"r_aspectratio" "1"' in text, text
            assert (w.addons / "pak01_dir.vpk").read_bytes() == w.hud
            assert not w.auto.exists(), "an autoexec.cfg nobody asked for"
        assert w.run(uninstall=True) == 0, w.out
        assert w.gi.read_bytes().decode() == mine, get(w.gi)


def test_a_full_config_over_kept_settings(w):
    put(w.gi, MINE)
    w.build.update(own=True, stock="", set=[["citadel_camera_hero_fov", "110"]])
    assert w.run() == 0, w.out
    w.build.update(own=False, set=[])
    assert w.run() == 0, w.out
    assert get(w.gi) == BUILT
    assert w.run(uninstall=True) == 0, w.out
    assert get(w.gi) == MINE, get(w.gi)


def test_a_bad_download_changes_nothing(w):
    before = w.tree()
    put(w.www / "dl/pack/hud.aa.z", deflate(os.urandom(300_000)))
    assert w.run() == 1 and "did not download correctly" in w.out, w.out
    assert w.tree() == before


def test_an_address_off_the_list_is_refused(w):
    before = w.tree()
    w.list["files"]["hud.vpk"]["parts"][0]["url"] = "/dl/pack/../../evil"
    w.publish()
    assert w.run() == 1, w.out
    w.list["files"]["hud.vpk"]["parts"][0].update(url="/dl/pack/hud.aa.z", name="..\\pak01_dir.vpk")
    w.publish()
    assert w.run() == 1, w.out
    assert w.tree() == before


def test_an_old_zip_after_a_game_update(w):
    before = w.tree()
    put(w.www / "stock.gi", STOCK + "// new\n")
    assert w.run() == 1 and w.build["link"] in w.out.replace("\n", ""), w.out
    assert w.tree() == before


def main():
    failed = 0
    tests = [(n, f) for n, f in globals().items() if n.startswith("test_")]
    for name, test in tests:
        # Not removed on failure: the folder shows what happened.
        tmp = Path(tempfile.mkdtemp(prefix="sigil-setup-test-"))
        w = World(tmp, name)
        try:
            test(w)
            print("ok   " + name)
            w.close()
            shutil.rmtree(tmp, ignore_errors=True)
        except Exception as error:  # noqa: BLE001
            failed += 1
            print(f"FAIL {name}: {type(error).__name__} {error}\n{getattr(w, 'out', '')}")
            w.close()
    print(f"{'FAILED' if failed else 'ok'}, {len(tests) - failed} of {len(tests)} passed ({'setup.ps1' if WINDOWS else 'setup.py'})")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
