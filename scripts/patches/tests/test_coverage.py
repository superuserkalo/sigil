"""Rules added after build 6905 (2026-12-10) was missed: every build that matters gets a page,
nothing in a tracked file is dropped silently, and the patch-level data for the pages.

The fixture in fixtures/build_6905 is cut from GameTracking-Deadlock build 6899 (commit
741383d8) and build 6905 (commit 37c2518b): the corrupted item downsides in generic_data.vdata,
the parry and Sticky Bomb entries of abilities.vdata, and Bebop's new keys in heroes.vdata,
trimmed to what the tests need (Haze is a second hero so parry counts as shared).
steam_post.json is the "Holiday Greetings from NYC" post as the Steam news API returned it,
shortened. Valve's data, used only as test input.
"""

import copy
import json
import os
import sys
import unittest
from datetime import datetime, timezone
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import diff  # noqa: E402
import enrich  # noqa: E402
import gamedata  # noqa: E402
import generate  # noqa: E402
import notes  # noqa: E402
import structdiff  # noqa: E402
import kv3  # noqa: E402

FIX = Path(__file__).resolve().parent / "fixtures" / "build_6905"
LOC = {"hero_names": {"hero_bebop:n": "Bebop", "hero_haze:n": "Haze"},
       "heroes": {"citadel_ability_sticky_bomb": "Sticky Bomb",
                  "citadel_ability_melee_parry": "Parry"}}


def build(v):
    files = {k: (FIX / f"{n}_{v}.vdata").read_text()
             for k, n in (("heroes", "heroes"), ("abilities", "abilities"),
                          ("generic", "generic_data"))}
    return gamedata.snapshot(files, LOC)


def changes_6905():
    return diff.compare(build("6899"), build("6905"))


class Build6905Tests(unittest.TestCase):
    def setUp(self):
        self.ch = changes_6905()
        self.by_text = {c["text"]: c for c in self.ch}

    def test_corrupted_item_downsides_by_tier(self):
        rows = [c for c in self.ch if c["entity"] == "corrupted_items"]
        texts = {c["text"] for c in rows}
        # The list index is the item tier, as in m_nItemPricePerTier (index 1 is 800 souls).
        for t in ("Corrupted items: Ability cooldown reduction, tier 1 items 0% to -2%",
                  "Corrupted items: Ability cooldown reduction, tier 2 items 0% to -4%",
                  "Corrupted items: Ability cooldown reduction, tier 3 items -13% to -8%",
                  "Corrupted items: Ability cooldown reduction, tier 4 items -17% to -11%",
                  "Corrupted items: Roll weight (chance to get this downside) 1 to 0.65"):
            self.assertIn(t, texts)
        row = self.by_text["Corrupted items: Ability cooldown reduction, tier 4 items -17% to -11%"]
        self.assertEqual((row["layer"], row["direction"]), ("value", "buff"))
        self.assertEqual(self.by_text["Corrupted items: Ability cooldown reduction, tier 1 items "
                                      "0% to -2%"]["direction"], "nerf")
        self.assertEqual(row["section_name"], "Downside: tech cooldown")

    def test_mechanics_are_not_dropped(self):
        parry = self.by_text["All heroes, Parry: Hold extension time none to 0.1"]
        self.assertEqual(parry["layer"], "mechanic")
        bomb = [c for c in self.ch if c["section"] == "citadel_ability_sticky_bomb"]
        self.assertEqual(len(bomb), 1)
        self.assertEqual(bomb[0]["kind"], "added")
        self.assertEqual(bomb[0]["entity"], "hero_bebop")
        self.assertTrue(bomb[0]["label"].startswith("New modifier: sticky bomb bonus damage"))
        self.assertIn("Bebop: Slippery accel resistance none to 0.5", self.by_text)

    def test_internal_noise_is_kept_but_marked(self):
        anim = self.by_text["Bebop: Animate low friction from velocity none to yes"]
        self.assertEqual(anim["layer"], "internal")

    def test_page_data(self):
        p = generate.make_patch(
            {"sha": "37c2518b18fb51058f81f08dbe153e1a8cfa2e63", "date": "2026-12-10T20:25:16Z",
             "build": 6905},
            {"sha": "741383d8ab9953c63d42ebff59b51ea180805e1f", "build": 6899},
            self.ch, [], {"hero_bebop": "Bebop", "hero_haze": "Haze"},
            playable=["hero_bebop", "hero_haze"])
        self.assertEqual(p["id"], "2026-12-10-6905")
        self.assertEqual(p["kind"], "data")
        self.assertEqual(p["summary"]["adjusted"], ["hero_bebop"])
        self.assertEqual(p["entities"]["hero_bebop"]["slug"], "bebop")
        c = p["counts"]
        self.assertEqual(c["changes"], c["values"] + c["mechanic"] + c["internal"])
        self.assertGreater(c["values"], 40)

    def test_holiday_post_pairs_and_shows(self):
        post = json.loads((FIX / "steam_post.json").read_text())
        news = [{"gid": str(post["gid"]), "title": post["title"], "date": post["date"],
                 "tags": post.get("tags") or [], "contents": post["contents"]}]
        self.assertFalse(notes.is_patch_post(news[0]))
        patches = {}
        p = generate.make_patch(
            {"sha": "37c2518b18fb51058f81f08dbe153e1a8cfa2e63", "date": "2026-12-10T20:25:16Z",
             "build": 6905},
            {"sha": "741383d8ab9953c63d42ebff59b51ea180805e1f", "build": 6899},
            self.ch, [], {}, playable=())
        patches[p["id"]] = p
        builds = [{"build": 6899, "time": "2026-12-07T00:20:32Z", "commit": "741383d8" + "0" * 32,
                   "patch": None, "reason": generate.REASON_NO_FILES},
                  {"build": 6905, "time": "2026-12-10T20:25:16Z",
                   "commit": "37c2518b18fb51058f81f08dbe153e1a8cfa2e63", "patch": p["id"],
                   "reason": None}]
        generate.apply_notes(patches, builds, news,
                             datetime(2026, 12, 10, 21, 0, tzinfo=timezone.utc))
        p = patches["2026-12-10-6905"]
        self.assertEqual(p["official_notes"]["title"], "Holiday Greetings from NYC")
        self.assertIn("Winter winds have breezed through Manhattan", p["notes"]["lines"][0])
        self.assertFalse(any(ln.startswith("{STEAM_CLAN") for ln in p["notes"]["lines"]))
        self.assertFalse(p["notes"]["checked"])
        # An event post is not patch notes: nothing is called "not in notes" against it.
        self.assertEqual(p["counts"]["not_in_notes"], 0)


class StructDiffTests(unittest.TestCase):
    def test_scalars_keys_and_blocks(self):
        old = kv3.loads('{ a = { m_flX = 1 m_strParticle = resource_name:"p.vpcf" } '
                        'l = [ subclass: { _class = "modifier_a" }, ] }')
        new = kv3.loads('{ a = { m_flX = 2 m_flY = 3 m_strParticle = resource_name:"q.vpcf" } '
                        'l = [ subclass: { _class = "modifier_a" }, subclass: { _class = "modifier_b" }, ] }')
        found = {(c.path, c.op) for c in structdiff.diff(old, new)}
        self.assertIn((("a", "m_flX"), "changed"), found)
        self.assertIn((("a", "m_flY"), "added"), found)
        self.assertIn((("l", "[=modifier_b]"), "added"), found)
        layers = {c.path: structdiff.layer(c) for c in structdiff.diff(old, new)}
        self.assertEqual(layers[("a", "m_strParticle")], "internal")
        self.assertEqual(layers[("a", "m_flX")], "mechanic")

    def test_covered_paths_are_skipped(self):
        old = {"m_mapAbilityProperties": {"Damage": {"m_strValue": "1", "m_eDisplayType": "A"}}}
        new = {"m_mapAbilityProperties": {"Damage": {"m_strValue": "2", "m_eDisplayType": "B"}}}
        found = structdiff.diff(old, new, covered=diff._ability_covered)
        self.assertEqual([c.path for c in found],
                         [("m_mapAbilityProperties", "Damage", "m_eDisplayType")])

    def test_name_lists(self):
        found = structdiff.diff({"r": ["A"]}, {"r": ["A", "FireRateSlow"]})
        self.assertEqual([(c.path, c.op) for c in found], [(("r", "[=FireRateSlow]"), "added")])

    def test_big_tables_collapse(self):
        base = {"group": "general", "entity": "x", "entity_name": "X", "section": "base",
                "section_name": ""}
        old = {"m_PopularItems": {f"i{n}": n for n in range(40)}}
        new = {"m_PopularItems": {f"i{n}": n + 1 for n in range(40)}}
        rows = diff._struct_rows(base, structdiff.diff(old, new))
        self.assertEqual(len(rows), 1)
        self.assertEqual(rows[0]["count"], 40)
        self.assertEqual(rows[0]["layer"], "internal")


class OptionalFileTests(unittest.TestCase):
    def test_unparsed_optional_file_is_recorded(self):
        files = {k: (FIX / f"{n}_6905.vdata").read_text()
                 for k, n in (("heroes", "heroes"), ("abilities", "abilities"),
                              ("generic", "generic_data"))}
        files["misc"] = "{ broken = "
        s = gamedata.snapshot(files, LOC)
        self.assertIn("misc", s["unparsed"])
        rows = generate.file_rows({gamedata.DATA_FILES["misc"]}, s, s)
        self.assertEqual(rows[0]["status"], "changed, not parsed")

    def test_required_file_still_fails(self):
        with self.assertRaises(ValueError):
            gamedata.snapshot({"heroes": "{ x = ", "abilities": "{}"}, LOC)


def hero_row(hero, old, new, **kw):
    ch = {"group": "heroes", "entity": hero, "entity_name": hero, "section": "base",
          "section_name": "Base stats", "stat": "stat:EMaxHealth", "label": "Max health",
          "tier": None, "kind": "changed", "old": old, "new": new, "unit": "",
          "direction": diff.direction("Max health", old, new), "layer": "value"}
    ch.update(kw)
    return ch


class EnrichTests(unittest.TestCase):
    def test_global_same_change(self):
        heroes = [f"hero_{i:02d}" for i in range(20)]
        rows = [hero_row(h, 700, 725) for h in heroes[:18]] + [hero_row("hero_18", 700, 690)]
        g = enrich.fold_global(rows, heroes)
        self.assertEqual(len(g), 1)
        self.assertEqual((g[0]["old"], g[0]["new"], g[0]["count"]), (700, 725, 18))
        self.assertEqual(g[0]["except"], ["hero_18", "hero_19"])
        self.assertEqual(g[0]["direction"], "buff")
        self.assertTrue(all(r.get("folded") for r in rows[:18]))
        self.assertFalse(rows[18].get("folded"))

    def test_global_delta_and_percent(self):
        heroes = [f"hero_{i:02d}" for i in range(12)]
        rows = [hero_row(h, 600 + i * 10, 625 + i * 10) for i, h in enumerate(heroes)]
        self.assertEqual(enrich.fold_global(rows, heroes)[0]["delta"], 25)
        rows = [hero_row(h, 100 + i * 10, (100 + i * 10) * 1.04) for i, h in enumerate(heroes)]
        self.assertEqual(enrich.fold_global(rows, heroes)[0]["delta_pct"], 4)

    def test_global_percentage_range(self):
        heroes = [f"hero_{i:02d}" for i in range(12)]
        rows = [hero_row(h, 700 + i * 10, round((700 + i * 10) * (0.91 + i * 0.001)))
                for i, h in enumerate(heroes)]
        g = enrich.fold_global(rows, heroes)
        self.assertEqual(len(g), 1)
        lo, hi = g[0]["delta_pct_range"]
        self.assertTrue(-9.1 <= lo <= hi <= -7.8)
        self.assertEqual((g[0]["count"], g[0]["direction"]), (12, "nerf"))

    def test_break_even(self):
        heroes = [f"hero_{i:02d}" for i in range(12)]
        rows = []
        for i, h in enumerate(heroes):
            rows.append(hero_row(h, 800, 735 if i else 745))
            rows.append(hero_row(h, 49, 51, stat="level:MODIFIER_VALUE_BASE_HEALTH_FROM_LEVEL",
                                 label="Health per boon"))
        be = [g for g in enrich.fold_global(rows, heroes) if g.get("kind") == "break_even"]
        self.assertEqual(len(be), 1)
        self.assertEqual((be[0]["min"], be[0]["max"]), (28, 33))  # 55/2 and 65/2, rounded up
        self.assertEqual(be[0]["text"], "Max health is lower than before until about boon 28 to "
                         "33, depending on the hero (base health down, health per boon up)")

    def test_no_global_for_few_heroes(self):
        heroes = [f"hero_{i:02d}" for i in range(30)]
        rows = [hero_row(h, 700, 725) for h in heroes[:9]]
        self.assertEqual(enrich.fold_global(rows, heroes), [])

    def test_summary(self):
        rows = [hero_row("hero_a", 700, 725), hero_row("hero_b", 700, 650),
                hero_row("hero_c", 700, 725), hero_row("hero_c", 1, 2, stat="x", label="Thing",
                                                       direction=None),
                hero_row("hero_d", 700, 725), hero_row("hero_d", 9, 8, stat="y",
                                                       label="Damage", direction="nerf"),
                hero_row("hero_e", 700, 725, folded=True),
                hero_row("hero_f", None, None, kind="added", section="hero", direction=None)]
        s = enrich.hero_summary(rows)
        self.assertEqual(s, {"buffed": ["hero_a", "hero_c"], "nerfed": ["hero_b"],
                             "adjusted": ["hero_d"], "added": ["hero_f"], "removed": []})

    def test_kind(self):
        self.assertEqual(enrich.patch_kind([{"layer": "value"}], []), "data")
        self.assertEqual(enrich.patch_kind([{"layer": "internal"}], []), "files-only")
        self.assertEqual(enrich.patch_kind([], [{"file": "misc.vdata"}]), "files-only")
        self.assertEqual(enrich.patch_kind([], []), "notes-only")


def post(gid, date, title="Event", patch=False, text="Snow in the city."):
    return {"gid": gid, "title": title, "date": date, "tags": ["patchnotes"] if patch else [],
            "contents": text}


class PairingTests(unittest.TestCase):
    def test_every_post_pairs_patch_notes_first(self):
        news = [post("ev", 1000), post("pn", 1500, "Minor Update", patch=True,
                                       text="[p]- Haze: health from 1 to 2[/p]")]
        builds = [{"id": "a", "time": 1100, "rank": 0}, {"id": "b", "time": 1600, "rank": 0}]
        self.assertEqual(notes.pair_with_builds(news, builds), {"pn": "a", "ev": "b"})

    def test_data_build_preferred(self):
        builds = [{"id": "files", "time": 900, "rank": 1}, {"id": "data", "time": 1200, "rank": 0}]
        self.assertEqual(notes.pair_with_builds([post("1", 1000)], builds), {"1": "data"})

    def test_build_without_page_only_after_a_wait(self):
        builds = [{"id": "none", "time": 1100, "rank": 2}]
        self.assertEqual(notes.pair_with_builds([post("1", 1000)], builds, now=2000), {})
        self.assertEqual(notes.pair_with_builds([post("1", 1000)], builds,
                                                now=1000 + notes.FALLBACK_AFTER), {"1": "none"})

    def test_notes_only_page(self):
        builds = [{"build": 1, "time": "2026-12-01T10:00:00Z", "commit": "a" * 40, "patch": None,
                   "reason": "first build read (the baseline)"},
                  {"build": 2, "time": "2026-12-02T10:00:00Z", "commit": "b" * 40, "patch": None,
                   "reason": generate.REASON_NO_FILES}]
        ts = int(datetime(2026, 12, 2, 10, 30, tzinfo=timezone.utc).timestamp())
        news = [post("9", ts, "Winter event")]
        patches = {}
        generate.apply_notes(patches, builds, news,
                             datetime(2026, 12, 3, tzinfo=timezone.utc))
        self.assertEqual(list(patches), ["2026-12-02-2"])
        p = patches["2026-12-02-2"]
        self.assertEqual((p["kind"], p["changes"], p["official_notes"]["title"]),
                         ("notes-only", [], "Winter event"))
        self.assertEqual(builds[1]["patch"], "2026-12-02-2")
        # Too early for a page with only a post: the real build may still come.
        patches, b2 = {}, copy.deepcopy(builds)
        for b in b2:
            b["patch"] = None
        generate.apply_notes(patches, b2, news, datetime(2026, 12, 2, 11, tzinfo=timezone.utc))
        self.assertEqual(patches, {})


class NotesCheckTests(unittest.TestCase):
    def test_layers_and_note_index(self):
        rows = [hero_row("hero_haze", 670, 695, entity_name="Haze"),
                hero_row("hero_haze", 1, 2, entity_name="Haze", stat="struct:x",
                         label="Hold extension time", direction=None, layer="mechanic",
                         section="parry", section_name="Parry"),
                hero_row("hero_haze", "a", "b", entity_name="Haze", stat="struct:y",
                         label="Particle", direction=None, layer="internal")]
        lines = ["Intro", "Haze: Max health increased from 670 to 695"]
        notes.annotate(rows, lines, {"Haze", "Parry"})
        self.assertEqual((rows[0]["notes"], rows[0]["note_index"]), (notes.IN_NOTES, 1))
        self.assertEqual(rows[1]["notes"], notes.UNMATCHED)  # never "not in notes"
        self.assertIsNone(rows[2]["notes"])


if __name__ == "__main__":
    unittest.main()
