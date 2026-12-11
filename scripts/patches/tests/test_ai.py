"""The optional AI step, against a fake HTTP layer: nothing here reaches the network."""

import copy
import json
import os
import sys
import unittest
from datetime import datetime, timezone

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import ai  # noqa: E402
import diff  # noqa: E402

NOW = datetime(2026, 12, 11, tzinfo=timezone.utc)
KEY = {"AI_GATEWAY_API_KEY": "test-key-not-real"}


def row(hero, name, section, section_name, label, old, new, direction, **kw):
    ch = {"group": "heroes", "entity": hero, "entity_name": name, "section": section,
          "section_name": section_name, "stat": f"prop:{label}", "label": label, "tier": None,
          "kind": "changed", "old": old, "new": new, "unit": "", "direction": direction,
          "layer": "value"}
    ch.update(kw)
    return ch


def patch():
    rows = [
        # Baba: one better, one worse: the models decide
        row("hero_baba", "Baba", "ab_feed", "Feed The Birds", "Barrage max damage", 450, 650,
            "buff"),
        row("hero_baba", "Baba", "ab_thread", "Threadsap", "Debuff Duration", 16, 10, "nerf"),
        # Holliday: all worse: the rules decide
        row("hero_astro", "Holliday", "ab_bounce", "Bounce Pad", "Cooldown", 26, 30, "nerf"),
        row("hero_astro", "Holliday", "base", "Base stats", "Max health", 800, 735, "nerf",
            folded=True, stat="stat:EMaxHealth"),
        # Apollo: a row of unknown direction: the models decide
        row("hero_orion", "Apollo", "ab_rip", "Riposte", "Dash grace window", 1.3, 1.8, None),
    ]
    return {
        "id": "2026-11-26-6871", "build": 6871, "time": "2026-11-26T17:24:05Z", "kind": "data",
        "summary": {"buffed": [], "nerfed": ["hero_astro"],
                    "adjusted": ["hero_baba", "hero_orion"], "added": [], "removed": []},
        "entities": {"hero_baba": {"name": "Baba", "group": "heroes", "slug": "baba"},
                     "hero_astro": {"name": "Holliday", "group": "heroes", "slug": "holliday"},
                     "hero_orion": {"name": "Apollo", "group": "heroes", "slug": "apollo"}},
        "global": [{"id": "global-base-emaxhealth", "label": "Max health",
                    "section_name": "Base stats", "stat": "stat:EMaxHealth", "unit": "",
                    "count": 44, "heroes": [], "except": [], "delta_pct_range": [-9, -8],
                    "direction": "nerf"},
                   {"id": "global-break-even-max-health", "kind": "break_even",
                    "text": "Max health is lower than before until about boon 25 to 33, "
                            "depending on the hero (base health down, health per boon up)"}],
        "notes": {"title": "Minor Update", "checked": True,
                  "lines": ["Base health reduced by 8%, health per boon increased by 6%."]},
        "changes": rows,
    }


GOOD = {"headline": "Health moves into boons; Baba's birds hit harder",
        "summary": "Base health is down 8% and comes back through boons. Baba's Feed The Birds "
                   "now deals up to 650. Holliday's Bounce Pad cooldown went up.",
        "game_wide": "Heroes start with less health and catch up by about boon 25 to 33.",
        "heroes": [
            {"hero": "Baba", "verdict": "buff", "size": "medium",
             "why": "Feed The Birds barrage damage 450 to 650 outweighs a shorter Threadsap debuff"},
            {"hero": "Holliday", "verdict": "nerf", "size": "small",
             "why": "Bounce Pad cooldown 26s to 30s"},
            {"hero": "Apollo", "verdict": "buff", "size": "small",
             "why": "Riposte dash grace window 1.3 to 1.8 gives more room to dodge"}]}


class FakeHTTP:
    def __init__(self, reply=None, error=None):
        self.reply, self.error, self.calls = reply, error, []

    def __call__(self, url, payload, key):
        self.calls.append((url, payload))
        if self.error:
            raise ai.AIError(self.error)
        content = self.reply if isinstance(self.reply, str) else \
            "Here you go:\n" + json.dumps(self.reply)
        return {"choices": [{"message": {"content": content}}],
                "usage": {"prompt_tokens": 900, "completion_tokens": 300}}


class SummaryTests(unittest.TestCase):
    def run_one(self, reply, env=KEY):
        p = patch()
        http = FakeHTTP(reply)
        logs = []
        n = ai.enrich({"p": p}, max_ai=5, env=env, http=http, log=logs.append, now=NOW)
        return p, http, n, logs

    def test_valid_reply_is_stored_and_its_verdicts_lead(self):
        p, http, n, logs = self.run_one(GOOD)
        self.assertEqual((n, len(http.calls)), (1, 1))
        b = p["ai"]
        self.assertEqual(b["model"], ai.DEFAULT_MODEL)
        heroes = {h["hero"]: h for h in b["heroes"]}
        self.assertEqual(heroes["Baba"], {"id": "hero_baba", "hero": "Baba", "verdict": "buff",
                                          "size": "medium", "rules": "mixed",
                                          "why": GOOD["heroes"][0]["why"]})
        self.assertEqual(heroes["Apollo"]["rules"], "unknown")
        self.assertEqual(heroes["Holliday"]["rules"], "nerf")
        self.assertEqual(p["summary"], {"buffed": ["hero_baba", "hero_orion"],
                                        "nerfed": ["hero_astro"], "adjusted": [],
                                        "added": [], "removed": []})
        self.assertEqual(p["summary_rules"]["adjusted"], ["hero_baba", "hero_orion"])
        self.assertEqual(b["input_hash"], ai.input_hash(ai.DEFAULT_MODEL, ai.compact_input(p)))
        self.assertIn("1 verdicts differ from the automatic tags", logs[-1])

    def test_request(self):
        _, http, _, _ = self.run_one(GOOD)
        url, payload = http.calls[0]
        self.assertEqual(url, ai.CHAT_URL)
        self.assertNotIn("response_format", payload)  # anthropic models get none
        self.assertNotIn("user", payload)
        text = json.dumps(payload).lower()
        for word in ("sigil", "sigilmods", "dl-harness", "github"):
            self.assertNotIn(word, text)
        self.assertEqual(payload["messages"][0]["content"], ai.SYSTEM)
        msg = payload["messages"][1]["content"]
        self.assertTrue(msg.startswith("VALVE NOTES:\nBase health reduced by 8%"))
        self.assertIn("GAME-WIDE | Base stats | Max health: changed on 44 heroes, by -9% to -8%",
                      msg)
        self.assertIn("until about boon 25 to 33", msg)
        self.assertNotIn("800 -> 735", msg)  # folded rows stay out
        self.assertIn("Holliday | Bounce Pad | Cooldown: 26 -> 30 (+15%) | -", msg)

    def test_other_models_get_json_mode(self):
        p = patch()
        http = FakeHTTP(GOOD)
        ai.enrich({"p": p}, env=dict(KEY, PATCH_AI_MODEL="deepseek/deepseek-v4-flash"),
                  http=http, log=lambda m: None, now=NOW)
        self.assertEqual(http.calls[0][1]["response_format"], {"type": "json_object"})
        self.assertEqual(p["ai"]["model"], "deepseek/deepseek-v4-flash")

    def test_number_from_valve_notes_passes(self):
        good = copy.deepcopy(GOOD)
        good["summary"] = "Health per boon goes up by 6%. Base health is down. Baba gains."
        self.assertIn("ai", self.run_one(good)[0])

    def test_invented_number_is_rejected(self):
        bad = copy.deepcopy(GOOD)
        bad["summary"] = "Baba's birds now deal up to 700. Holliday is slower. Health moved."
        p, _, _, logs = self.run_one(bad)
        self.assertNotIn("ai", p)
        self.assertIn("numbers not in the input", logs[0])

    def test_invented_number_in_a_reason_is_rejected(self):
        bad = copy.deepcopy(GOOD)
        bad["heroes"][0]["why"] = "Barrage damage up by 200"
        self.assertNotIn("ai", self.run_one(bad)[0])

    def test_reversed_pair_drops_that_reason(self):
        bad = copy.deepcopy(GOOD)
        bad["heroes"][1]["why"] = "Bounce Pad cooldown 30s to 26s"
        p, _, _, logs = self.run_one(bad)
        holliday = next(h for h in p["ai"]["heroes"] if h["hero"] == "Holliday")
        self.assertNotIn("why", holliday)
        self.assertEqual(holliday["verdict"], "nerf")
        self.assertTrue(any("30 to 26" in m for m in logs))

    def test_long_reason_is_dropped_alone(self):
        bad = copy.deepcopy(GOOD)
        bad["heroes"][0]["why"] = "x " * 80
        p = self.run_one(bad)[0]
        self.assertNotIn("why", next(h for h in p["ai"]["heroes"] if h["hero"] == "Baba"))

    def test_hero_with_only_game_wide_changes_is_accepted(self):
        good = copy.deepcopy(GOOD)
        good["heroes"] = [h for h in good["heroes"] if h["hero"] != "Holliday"] + [
            {"hero": "Holliday", "verdict": "nerf", "size": "small",
             "why": "Only the game-wide health change"}]
        p = patch()
        p["changes"] = [c for c in p["changes"] if c["entity"] != "hero_astro" or c.get("folded")]
        http = FakeHTTP(good)
        ai.enrich({"p": p}, env=KEY, http=http, log=lambda m: None, now=NOW)
        holliday = next(h for h in p["ai"]["heroes"] if h["hero"] == "Holliday")
        self.assertEqual((holliday["id"], holliday["rules"]), ("hero_astro", "unknown"))

    def test_raw_file_key_in_a_reason_is_dropped_alone(self):
        bad = copy.deepcopy(GOOD)
        bad["heroes"][0]["why"] = "weapon_info_base changed"
        p = self.run_one(bad)[0]
        self.assertNotIn("why", next(h for h in p["ai"]["heroes"] if h["hero"] == "Baba"))

    def test_markdown_or_tilde_in_a_reason(self):
        bad = copy.deepcopy(GOOD)
        bad["heroes"][0]["why"] = "**Feed The Birds** hits harder"
        bad["heroes"][2]["why"] = "Riposte grace window 1.3 -> 1.8, ~1.8 now"
        p = self.run_one(bad)[0]
        heroes = {h["hero"]: h for h in p["ai"]["heroes"]}
        self.assertNotIn("why", heroes["Baba"])
        self.assertEqual(heroes["Apollo"]["why"], "Riposte grace window 1.3 to 1.8, ~1.8 now")

    def test_unknown_hero_entry_is_dropped(self):
        bad = copy.deepcopy(GOOD)
        bad["heroes"].append({"hero": "Haunt", "verdict": "buff", "size": "small",
                              "why": "Not a hero"})
        p = self.run_one(bad)[0]
        self.assertEqual(sorted(h["hero"] for h in p["ai"]["heroes"]),
                         ["Apollo", "Baba", "Holliday"])

    def test_url_html_and_markdown_are_rejected(self):
        for text in ("See https://example.com for more.", "Read <b>this</b> now.",
                     "**Big** changes."):
            bad = copy.deepcopy(GOOD)
            bad["summary"] = text
            self.assertNotIn("ai", self.run_one(bad)[0], text)

    def test_em_dash_becomes_a_comma(self):
        good = copy.deepcopy(GOOD)
        good["summary"] = "Health moved \u2014 boons are worth more."
        self.assertEqual(self.run_one(good)[0]["ai"]["summary"],
                         "Health moved, boons are worth more.")

    def test_wrong_shape_or_verdict_is_rejected(self):
        self.assertNotIn("ai", self.run_one(dict(GOOD, winners=[]))[0])
        bad = copy.deepcopy(GOOD)
        bad["heroes"][0]["verdict"] = "great"
        self.assertNotIn("ai", self.run_one(bad)[0])
        self.assertNotIn("ai", self.run_one("Sure! Here is a summary")[0])

    def test_cache_hit_makes_no_call(self):
        p, _, _, _ = self.run_one(GOOD)
        http2 = FakeHTTP(GOOD)
        n = ai.enrich({"p": p}, max_ai=5, env=KEY, http=http2, now=NOW)
        self.assertEqual((n, http2.calls), (0, []))

    def test_no_key_makes_no_call_and_keeps_blocks(self):
        p, _, _, _ = self.run_one(GOOD)
        stored = copy.deepcopy(p["ai"])
        p["changes"][0]["new"] = 700  # the data moved on; without a key the block stays
        http = FakeHTTP(GOOD)
        n = ai.enrich({"p": p}, max_ai=5, env={}, http=http, now=NOW)
        self.assertEqual((n, http.calls, p["ai"]), (0, [], stored))

    def test_no_key_and_no_block_changes_nothing(self):
        p = patch()
        before = copy.deepcopy(p)
        ai.enrich({"p": p}, max_ai=5, env={}, http=FakeHTTP(GOOD), now=NOW)
        self.assertEqual(p, before)

    def test_api_error_leaves_output_unchanged(self):
        p = patch()
        before = copy.deepcopy(p)
        http = FakeHTTP(error="HTTP 500")
        logs = []
        ai.enrich({"p": p}, max_ai=5, env=KEY, http=http, log=logs.append, now=NOW)
        self.assertEqual(p, before)
        self.assertEqual(len(http.calls), 1)  # no retry for an HTTP error
        self.assertTrue(logs[0].startswith("ai summary skipped"))

    def test_network_error_retries_once(self):
        http = FakeHTTP(error="network: TimeoutError")
        ai.enrich({"p": patch()}, max_ai=5, env=KEY, http=http, log=lambda m: None, now=NOW)
        self.assertEqual(len(http.calls), 2)

    def test_cap_per_run_newest_first(self):
        patches = {}
        for i in range(4):
            p = patch()
            p["id"], p["time"] = f"x{i}", f"2026-11-2{i}T00:00:00Z"
            patches[p["id"]] = p
        http = FakeHTTP(GOOD)
        n = ai.enrich(patches, max_ai=2, env=KEY, http=http, log=lambda m: None, now=NOW)
        self.assertEqual(n, 2)
        self.assertIn("ai", patches["x3"])
        self.assertNotIn("ai", patches["x0"])

    def test_workers_give_the_same_result(self):
        out = []
        for workers in (1, 4):
            patches = {}
            for i in range(4):
                p = patch()
                p["id"], p["time"] = f"x{i}", f"2026-11-2{i}T00:00:00Z"
                patches[p["id"]] = p
            ai.enrich(patches, max_ai=10, env=KEY, http=FakeHTTP(GOOD), log=lambda m: None,
                      now=NOW, workers=workers)
            out.append(json.dumps(patches, sort_keys=True))
        self.assertEqual(out[0], out[1])

    def test_endpoint_allow_list(self):
        with self.assertRaises(ai.AIError):
            ai.post_json("https://example.com/v1/chat/completions", {}, "k")


class LabelDirectionTests(unittest.TestCase):
    def test_hand_checked_labels(self):
        self.assertEqual(diff.direction("Headshot damage taken", 1.2, 1.1), "buff")
        self.assertEqual(diff.direction("Health Cost", 60, 50), "buff")
        self.assertEqual(diff.direction("Arming Duration", 1, 0.75), "buff")
        self.assertEqual(diff.direction("Time To Max Debuff", 3, 4), "nerf")
        self.assertIsNone(diff.direction("Arming Duration", -1, 2))  # sign flips stay neutral

    def test_stored_rows_learn_new_directions(self):
        import generate
        p = patch()
        p["changes"].append(row("hero_orion", "Apollo", "base", "Base stats",
                                "Headshot damage taken", 1, 0.9, None))
        generate.refresh_directions({"p": p})
        self.assertEqual(p["changes"][-1]["direction"], "buff")
        # one better row and no worse one: the rules now call Apollo buffed
        self.assertEqual(p["summary"]["buffed"], ["hero_orion"])


if __name__ == "__main__":
    unittest.main()
