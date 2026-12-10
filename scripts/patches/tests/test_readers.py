import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import kv1  # noqa: E402
import kv3  # noqa: E402

SAMPLE = """<!-- kv3 encoding:text:version{e21c7f3c-8a33-41c5-9977-a76d3a32aa0d} format:generic:version{7412167c-06e9-4698-aff2-e63eb59037e7} -->
{
\tgeneric_data_type = "CitadelHeroData_t"
\thero_haze =
\t{
\t\t_class = "CitadelHeroData_t"
\t\tm_bDisabled = false
\t\tm_HeroID = 13
\t\tm_flScale = -0.5
\t\tm_flExp = 1e-3
\t\tm_strModelName = resource_name:"models/heroes_staging/haze/haze.vmdl"
\t\tm_list = [ 1, 2.5, "three", ]
\t\tm_nested = subclass:
\t\t{
\t\t\t_class = "scale_function_single_stat"
\t\t\tm_eSpecificStatScaleType = "ETechCooldown"
\t\t}
\t\t// a comment with = and { braces
\t\t/* a block
\t\t   comment */
\t\tm_strEscaped = "say \\"hi\\""
\t\tm_strMulti = \"\"\"
line one
line two
\"\"\"
\t\tm_empty = {}
\t\tm_null = null
\t\tm_enum = EMaxHealth
\t}
}
"""


class KV3Tests(unittest.TestCase):
    def test_parses_values(self):
        d = kv3.loads(SAMPLE)
        h = d["hero_haze"]
        self.assertEqual(d["generic_data_type"], "CitadelHeroData_t")
        self.assertIs(h["m_bDisabled"], False)
        self.assertEqual(h["m_HeroID"], 13)
        self.assertIsInstance(h["m_HeroID"], int)
        self.assertEqual(h["m_flScale"], -0.5)
        self.assertEqual(h["m_flExp"], 0.001)
        self.assertEqual(h["m_list"], [1, 2.5, "three"])
        self.assertEqual(h["m_nested"]["m_eSpecificStatScaleType"], "ETechCooldown")
        self.assertEqual(h["m_strEscaped"], 'say "hi"')
        self.assertEqual(h["m_strMulti"], "line one\nline two")
        self.assertEqual(h["m_empty"], {})
        self.assertIsNone(h["m_null"])
        self.assertEqual(h["m_enum"], "EMaxHealth")

    def test_typed_strings_keep_their_kind(self):
        h = kv3.loads(SAMPLE)["hero_haze"]
        self.assertEqual(h["m_strModelName"], "models/heroes_staging/haze/haze.vmdl")
        self.assertEqual(h["m_strModelName"].kind, "resource_name")

    def test_malformed_input_fails(self):
        bad = [
            "{ a = }",
            "{ a = 1",
            "{ a 1 }",
            "{ a = [1, 2 }",
            "{ a = \"unterminated }",
            "{ a = 1 } trailing = 2",
            "a = 1",
            "{ a = @ }",
        ]
        for text in bad:
            with self.subTest(text=text):
                with self.assertRaises(kv3.KV3Error):
                    kv3.loads(text)

    def test_depth_limit(self):
        text = "{ a = " + "{ b = " * 100 + "1" + " }" * 100 + " }"
        with self.assertRaises(kv3.KV3Error):
            kv3.loads(text)

    def test_number_glued_to_a_word_is_rejected(self):
        with self.assertRaises(kv3.KV3Error):
            kv3.loads("{ a = 1.5m }")
        self.assertEqual(kv3.loads('{ a = "1.5m" b = 12 }'), {"a": "1.5m", "b": 12})


LOC = """﻿"lang"
{
\t"Language"\t\t"english"
\t"Tokens"
\t{
\t\t// Hero names
\t\t"hero_haze:n" "Haze"
\t\t"ability_sleep_dagger"\t\t\t"Sleep Dagger"
\t\t"quoted" "a \\"quoted\\" word"
\t\t"multi" "first line
second line"
\t\t"platform" "Windows only" [$WIN32]
\t\t"slashes" "http://example.com // not a comment"
\t}
}
"""


class KV1Tests(unittest.TestCase):
    def test_tokens(self):
        t = kv1.tokens(LOC)
        self.assertEqual(t["hero_haze:n"], "Haze")
        self.assertEqual(t["ability_sleep_dagger"], "Sleep Dagger")
        self.assertEqual(t["quoted"], 'a "quoted" word')
        self.assertEqual(t["multi"], "first line\nsecond line")
        self.assertEqual(t["platform"], "Windows only")
        self.assertEqual(t["slashes"], "http://example.com // not a comment")
        self.assertNotIn("Language", t)

    def test_malformed(self):
        for text in ['"lang" { "Tokens" { "a" "b" }', '"lang" }', '{ "a" "b" }']:
            with self.subTest(text=text):
                with self.assertRaises(kv1.KV1Error):
                    kv1.tokens(text)


if __name__ == "__main__":
    unittest.main()
