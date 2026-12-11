"""Rows read the way a player knows the game: directions, labels, units, upgrades, clusters
and note matching (the owner's review of the first preview, 2026-12-11)."""

import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import ai  # noqa: E402
import diff  # noqa: E402
import notes  # noqa: E402
import present  # noqa: E402


def game_row(path, old, new, **kw):
    ch = {"group": "general", "entity": "game", "entity_name": "Game", "section": "game",
          "section_name": "Economy and objectives", "stat": f"general:{path}",
          "label": diff.general_label(f"general:{path}"), "tier": None, "kind": "changed",
          "old": old, "new": new, "unit": "", "layer": "value",
          "direction": diff.direction(diff.general_label(f"general:{path}"), old, new)}
    ch.update(kw)
    return ch


def rejuv_rows():
    rows = [game_row("m_RejuvParams.m_flRejuvinatorDropDuration", 7.5, 6.5),
            game_row("m_RejuvParams.m_flRejuvinatorDropDurationLeading", 9, None),
            game_row("m_RejuvParams.m_flRejuvinatorDropDurationTrailing", 6, None)]
    rows += [game_row(f"m_RejuvParams.m_vecRejuvinatorDropStingers[{i}].m_flDropDuration",
                      6 + i * 0.5, None) for i in range(6)]
    for i, r in enumerate(rows):
        r["id"] = f"game-r{i}"
    return rows


NOTE_LINES = ["Mid-Boss: Rejuvenator crystal drop time no longer depends on the net worth lead "
              "of the team that killed the Mid-Boss",
              "Mid-Boss: Rejuvenator crystal drop time reduced from 7.5s to 6.5s"]


class GameRowTests(unittest.TestCase):
    def test_game_rows_have_no_better_or_worse(self):
        rows, _ = present.finish(rejuv_rows())
        drop = rows[0]
        self.assertEqual(drop["label"], "Rejuvenator drop time")
        self.assertEqual(drop["unit"], "s")
        self.assertIsNone(drop["direction"])  # was "nerf"
        self.assertEqual(drop["trend"], "down")
        self.assertNotIn("raw_label", drop)

    def test_removed_siblings_become_one_cluster(self):
        rows, made = present.finish(rejuv_rows())
        self.assertEqual(made, 1)
        self.assertEqual(len(rows), 2)
        cluster = rows[1]
        self.assertEqual((cluster["kind"], cluster["count"], cluster["label"]),
                         ("removed", 8, "Rejuvenator: 8 values removed"))
        self.assertEqual(cluster["children"][0]["label"],
                         "Rejuvenator drop time when the killing team is ahead")
        self.assertEqual(cluster["children"][2]["label"], "Rejuvenator drop time, step 1")

    def test_cluster_and_pair_match_their_own_note_lines(self):
        rows, _ = present.finish(rejuv_rows())
        rows[1]["id"] = "game-rejuv"
        notes.annotate(rows, NOTE_LINES, set())
        self.assertEqual((rows[0]["notes"], rows[0]["note_index"]), (notes.IN_NOTES, 1))
        self.assertEqual((rows[1]["notes"], rows[1]["note_index"]), (notes.IN_NOTES, 0))

    def test_soul_share_is_percent(self):
        rows, _ = present.finish([game_row("m_flHeroKillGoldShareFrac[1]", 0.575, 0.6)])
        self.assertEqual((rows[0]["old"], rows[0]["new"], rows[0]["unit"]), (57.5, 60, "%"))


class UnitTests(unittest.TestCase):
    def test_stamina_regen_reads_as_stamina_cooldown(self):
        ch = {"group": "heroes", "entity": "hero_x", "entity_name": "X", "section": "base",
              "section_name": "Base stats", "stat": "stat:EStaminaRegenPerSecond",
              "label": "Stamina regen", "tier": None, "kind": "changed", "old": 0.2222,
              "new": 0.1905, "unit": "/s", "layer": "value", "direction": "nerf"}
        rows, _ = present.finish([ch])
        self.assertEqual((rows[0]["label"], rows[0]["old"], rows[0]["new"], rows[0]["unit"]),
                         ("Stamina cooldown", 4.5, 5.249, "s"))
        self.assertEqual(rows[0]["direction"], "nerf")


def upgrade_row(stat, label, old, new, unit=""):
    ch = {"group": "heroes", "entity": "hero_warden", "entity_name": "Warden",
          "section": "ab_last_stand", "section_name": "Last Stand", "stat": stat,
          "label": label, "tier": int(stat.split(":")[1]), "kind": "changed", "old": old,
          "new": new, "unit": unit, "layer": "value", "direction": diff.direction(label, old, new)}
    rows, _ = present.finish([ch])
    rows[0]["text"] = diff.describe(rows[0])
    return rows[0]


class UpgradeTests(unittest.TestCase):
    def test_bonus_changed(self):
        r = upgrade_row("upgrade:2:DPS", "DPS", 50, 40)
        self.assertTrue(r["is_bonus"])
        self.assertEqual((r["old_display"], r["new_display"]), ("+50", "+40"))
        self.assertEqual(r["text"], "Warden, Last Stand T2 upgrade: +50 DPS to +40 DPS")

    def test_bonus_removed(self):
        r = upgrade_row("upgrade:3:AbilityCooldownBetweenCharge", "Charge Delay", 14, None, "s")
        self.assertEqual(r["text"],
                         "Warden, Last Stand T3 upgrade no longer changes Charge Delay (was +14s)")

    def test_bonus_added_and_negative(self):
        r = upgrade_row("upgrade:1:AbilityCooldown", "Cooldown", None, -8, "s")
        self.assertEqual(r["text"], "Warden, Last Stand T1 upgrade now changes Cooldown by -8s")

    def test_multiplier_and_unknown_types(self):
        r = upgrade_row("upgrade:2:Damage:EMultiplyBase", "Damage multiplier", 1.2, 1.3)
        self.assertEqual((r["old_display"], r["new_display"]), ("x1.2", "x1.3"))
        r = upgrade_row("upgrade:2:Damage:ESomethingNew", "Damage something new", 1, 2)
        self.assertEqual(r["text"],
                         "Warden, Last Stand T2 upgrade value (Damage something new): 1 to 2")


class NoteMatchTests(unittest.TestCase):
    def setUp(self):
        self.lines = ["Warden:",
                      "Last Stand - Hero Lifesteal reduced from 90% to 70%",
                      "Last Stand - DPS reduced from 70 to 65"]

    def row(self, label, old, new, rid, tier=None):
        return {"group": "heroes", "entity": "hero_warden", "entity_name": "Warden",
                "section": "ab", "section_name": "Last Stand", "stat": f"prop:{label}",
                "label": label, "tier": tier, "kind": "changed", "old": old, "new": new,
                "id": rid}

    def test_a_from_to_line_matches_only_that_pair(self):
        rows = [self.row("Hero Lifesteal", None, 20, "a", tier=2),
                self.row("DPS", 50, 40, "b", tier=2),
                self.row("DPS", 70, 65, "c"),
                self.row("Hero Lifesteal", 0.9, 0.7, "d")]
        notes.annotate(rows, self.lines, {"Warden", "Last Stand"})
        self.assertEqual(rows[0]["notes"], notes.UNMATCHED)
        self.assertEqual(rows[1]["notes"], notes.UNMATCHED)
        self.assertEqual((rows[2]["notes"], rows[2]["note_index"]), (notes.IN_NOTES, 2))
        self.assertEqual((rows[3]["notes"], rows[3]["note_index"]), (notes.IN_NOTES, 1))

    def test_sound_fix_heading_and_name_words_do_not_match(self):
        # From 2025-05-08: a weapon-sound line matched a lifesteal value.
        lines = ["Remastered several characters' weapon fire sounds (Wraith, Dynamo, Abrams).",
                 "Crippling Headshot",
                 "Hyper Beam: Effect revisions for projections on vertical surfaces."]
        rows = [dict(self.row("Hero bullet lifesteal effectiveness", None, 1, "a"),
                     entity_name="Abrams", section="base", section_name="Base stats"),
                {"group": "items", "entity": "upgrade_x", "entity_name": "Crippling Headshot",
                 "section": "weapon", "section_name": "Weapon", "stat": "struct:x",
                 "label": "New modifier: x", "tier": None, "kind": "added", "old": None,
                 "new": None, "id": "b", "layer": "mechanic"},
                dict(self.row("Beam lifesteal", 80, 65, "c"), entity_name="Bebop",
                     section_name="Hyper Beam")]
        notes.annotate(rows, lines, {"Abrams", "Wraith", "Dynamo", "Crippling Headshot",
                                     "Bebop", "Hyper Beam"})
        self.assertEqual([r["notes"] for r in rows], [notes.UNMATCHED] * 3)

    def test_one_line_is_shown_once(self):
        rows = [self.row("Lifesteal", 1, 2, "x"), self.row("DPS", 70, 65, "y"),
                self.row("Range", 3, 4, "z")]
        notes.annotate(rows, ["Last Stand: lifesteal, DPS and range tuned"], {"Warden", "Last Stand"})
        self.assertEqual(rows[0]["note_index"], 0)
        self.assertEqual([r["note_ref"] for r in rows], [None, "x", "x"])
        self.assertIsNone(rows[1]["note"])


class LabelAITests(unittest.TestCase):
    def patch(self):
        rows, _ = present.finish(rejuv_rows())
        rows[1]["id"] = "game-rejuv"
        return {"id": "p", "time": "2026-11-30T15:25:25Z", "build": 6890, "kind": "data",
                "notes": {"lines": NOTE_LINES}, "changes": rows}

    def fake(self, labels):
        calls = []

        def http(url, payload, key):
            calls.append(payload)
            return {"choices": [{"message": {"content": json.dumps({"labels": labels})}}]}
        return http, calls

    def test_cluster_gets_a_plain_label(self):
        p = self.patch()
        http, calls = self.fake([{"i": 0, "label": "Rejuvenator drop time by net worth lead"}])
        ai.enrich({"p": p}, env={"AI_GATEWAY_API_KEY": "k"}, http=http, log=lambda m: None)
        self.assertEqual(p["changes"][1]["ai_label"], "Rejuvenator drop time by net worth lead")
        self.assertEqual(p["changes"][1]["label"], "Rejuvenator: 8 values removed")
        self.assertEqual(p["ai_labels"]["count"], 1)
        self.assertIn("group of: general:m_RejuvParams", calls[0]["messages"][1]["content"])
        # cached: a second run asks nothing
        http2, calls2 = self.fake([])
        ai.enrich({"p": p}, env={"AI_GATEWAY_API_KEY": "k"}, http=http2, log=lambda m: None)
        self.assertEqual(calls2, [])

    def test_raw_file_key_label_is_dropped_alone(self):
        p = self.patch()
        http, _ = self.fake([{"i": 0, "label": "Multibase: weapon_info_base"}])
        ai.enrich({"p": p}, env={"AI_GATEWAY_API_KEY": "k"}, http=http, log=lambda m: None)
        self.assertNotIn("ai_label", p["changes"][1])
        self.assertEqual(p["ai_labels"]["count"], 0)

    def test_invented_number_drops_all_labels(self):
        p = self.patch()
        http, _ = self.fake([{"i": 0, "label": "Rejuvenator drop time, 12 steps"}])
        ai.enrich({"p": p}, env={"AI_GATEWAY_API_KEY": "k"}, http=http, log=lambda m: None)
        self.assertNotIn("ai_label", p["changes"][1])
        self.assertNotIn("ai_labels", p)


if __name__ == "__main__":
    unittest.main()
