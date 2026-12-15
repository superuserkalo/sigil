import json
import os
import sys
import tempfile
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import dump  # noqa: E402
import generate  # noqa: E402

CONVARS = """_fov 0 (developmentonly clientdll defensive)
\tAutomates fov command to server.

adsp_debug 0 (archive)
\t<no description>

citadel_camera_hero_fov 90 (min: 75, max: 90, clientdll archive per_user)
\tHero field of view.
\tSecond help line.

cc_lang "" (clientdll archive)
\t<no description>

sc_stats_sections "A|B" (enum: SceneStatsSections_t, developmentonly archive cheat enum_value)
\t<no description>

only_max 1 (max: 4, cheat)
\tCapped.

citadel_play_stats_laning_end_time UNKNOWN VALUE TYPE
\t<no description>
"""

COMMANDS = """+chatwheel (clientdll release)
\tOpens the comms wheel instantly while held

bind (release)
\tBind a key.
"""


class ParseTest(unittest.TestCase):
    def test_convars(self):
        by = {e["name"]: e for e in dump.parse(CONVARS, "var")}
        self.assertEqual(len(by), 7)
        fov = by["citadel_camera_hero_fov"]
        self.assertEqual((fov["default"], fov["min"], fov["max"]), ("90", "75", "90"))
        self.assertEqual(fov["flags"], ["archive", "clientdll", "per_user"])
        self.assertEqual(fov["help"], "Hero field of view.\nSecond help line.")
        self.assertEqual(by["adsp_debug"]["help"], "")
        self.assertEqual(by["cc_lang"]["default"], "")
        self.assertEqual(by["sc_stats_sections"]["default"], "A|B")
        self.assertNotIn("enum:", " ".join(by["sc_stats_sections"]["flags"]))
        self.assertIn("enum_value", by["sc_stats_sections"]["flags"])
        self.assertEqual((by["only_max"]["min"], by["only_max"]["max"]), (None, "4"))
        self.assertIsNone(by["citadel_play_stats_laning_end_time"]["default"])

    def test_commands(self):
        by = {e["name"]: e for e in dump.parse(COMMANDS, "command")}
        self.assertEqual(set(by), {"+chatwheel", "bind"})
        self.assertIsNone(by["bind"]["default"])
        self.assertEqual(by["bind"]["kind"], "command")
        self.assertEqual(by["+chatwheel"]["flags"], ["clientdll", "release"])

    def test_rejects_garbage(self):
        for bad in ["no_flags_here 1\n", "\torphan help\n", "bad!name 1 (cheat)\n", "x 1 (Cheat!)\n"]:
            with self.assertRaises(dump.DumpError, msg=bad):
                dump.parse(bad, "var")


def entries(text, kind="var"):
    return dump.parse(text, kind)


class HistoryTest(unittest.TestCase):
    def test_added_changed_was(self):
        v1 = entries("a 1 (archive)\n\tA.\n\nb 0 (cheat)\n\tB.\n\nu UNKNOWN VALUE TYPE\n")
        cur = generate.apply_version({}, v1, "var", None)
        self.assertIsNone(cur[("var", "a")]["added"])
        v2 = entries("a 2 (archive)\n\tA.\n\nb 0 (cheat)\n\tB changed.\n\nc 5 (release)\n\tC.\n\nu 3 (archive)\n")
        cur = generate.apply_version(cur, v2, "var", 6500)
        self.assertEqual(cur[("var", "c")]["added"], 6500)
        self.assertEqual((cur[("var", "a")]["changed"], cur[("var", "a")]["was"]), (6500, "1"))
        self.assertEqual((cur[("var", "b")]["changed"], cur[("var", "b")]["was"]), (6500, None))
        # A value the old dump could not read is not a change.
        self.assertIsNone(cur[("var", "u")]["changed"])
        v3 = entries("a 2 (archive)\n\tA.\n\nc 5 (release)\n\tC.\n")
        cur = generate.apply_version(cur, v3, "var", 6600)
        self.assertNotIn(("var", "b"), cur)  # removed from the game
        self.assertEqual(cur[("var", "a")]["changed"], 6500)  # unchanged keeps its history

    def test_kinds_are_separate(self):
        cur = generate.apply_version({}, entries("bind (release)\n", "command"), "command", None)
        cur = generate.apply_version(cur, entries("a 1 (archive)\n"), "var", None)
        cur = generate.apply_version(cur, entries("a 1 (archive)\n\nb 1 (archive)\n"), "var", 7000)
        self.assertIn(("command", "bind"), cur)
        self.assertEqual(cur[("var", "b")]["added"], 7000)


class FakeSource:
    """Commits newest first, as GitHubSource returns them, and file text per sha."""

    def __init__(self):
        self.files = {}
        self.log = {"DumpSource2/convars.txt": [], "DumpSource2/commands.txt": []}

    def push(self, build, date, convars=None, commands=None):
        sha = f"{build:040d}"
        for path, text in (("DumpSource2/convars.txt", convars), ("DumpSource2/commands.txt", commands)):
            if text is not None:
                self.files[(sha, path)] = text
                self.log[path].insert(0, {"sha": sha, "date": date, "build": build})

    def commits(self, paths, limit=1000):
        return list(self.log[paths[0]])

    def read(self, sha, path):
        return self.files.get((sha, path))


class RunTest(unittest.TestCase):
    def setUp(self):
        generate.MIN_ENTRIES = {"var": 1, "command": 1}
        self.tmp = tempfile.TemporaryDirectory()
        self.out = Path(self.tmp.name) / "cvars.json"
        self.src = FakeSource()
        self.quiet = lambda *_: None

    def tearDown(self):
        self.tmp.cleanup()

    def read(self):
        data = json.loads(self.out.read_text())
        return data, {r[0]: dict(zip(data["fields"], r)) for r in data["items"]}

    def test_incremental_and_deterministic(self):
        self.src.push(6395, "2026-03-14T00:00:00Z", convars="a 1 (archive)\n\tA.\n", commands="bind (release)\n")
        self.src.push(6400, "2026-03-20T00:00:00Z", convars="a 2 (archive cheat)\n\tA.\n\nnew_one 0 (release)\n")
        self.assertTrue(generate.run(self.src, self.out, log=self.quiet))
        data, by = self.read()
        self.assertEqual(data["build"], 6400)
        self.assertEqual(data["updated"], "2026-03-20")
        self.assertEqual(by["new_one"]["added"], 6400)
        self.assertEqual((by["a"]["changed"], by["a"]["was"]), (6400, "1"))
        flags = data["flags"]
        self.assertEqual([f for i, f in enumerate(flags) if by["a"]["flags"] >> i & 1], ["archive", "cheat"])
        self.assertEqual(by["bind"]["kind"], "c")
        first = self.out.read_text()
        # Nothing new: nothing written.
        self.assertFalse(generate.run(self.src, self.out, log=self.quiet))
        # A new build is folded into what is stored, reading only that build.
        self.src.push(6410, "2026-03-25T00:00:00Z", commands="bind (release)\n\nunbind (release)\n\tUnbind a key.\n")
        reads = []
        orig = self.src.read
        self.src.read = lambda sha, path: reads.append(sha) or orig(sha, path)
        self.assertTrue(generate.run(self.src, self.out, log=self.quiet))
        self.assertEqual(reads, [f"{6410:040d}"])
        data, by = self.read()
        self.assertEqual(by["unbind"]["added"], 6410)
        self.assertEqual(by["a"]["changed"], 6400)  # history survives the round trip
        # A full rebuild gives the same bytes as the incremental runs.
        incremental = self.out.read_text()
        self.out.unlink()
        generate.run(self.src, self.out, rebuild=True, log=self.quiet)
        self.assertEqual(self.out.read_text(), incremental)
        self.assertNotEqual(first, incremental)

    def test_broken_dump_writes_nothing(self):
        self.src.push(6395, "2026-03-14T00:00:00Z", convars="a 1 (archive)\n", commands="bind (release)\n")
        generate.run(self.src, self.out, log=self.quiet)
        before = self.out.read_text()
        self.src.push(6400, "2026-03-20T00:00:00Z", convars="a 1 archive\n")
        with self.assertRaises(dump.DumpError):
            generate.run(self.src, self.out, log=self.quiet)
        self.assertEqual(self.out.read_text(), before)


if __name__ == "__main__":
    unittest.main()
