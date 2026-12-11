import copy
import json
import os
import sys
import unittest

sys.path.insert(0, os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

import diff  # noqa: E402
import gamedata  # noqa: E402
import generate  # noqa: E402
import kv1  # noqa: E402
import notes  # noqa: E402

HEROES = """{
\thero_base = { m_mapStartingStats = { EMaxHealth = 1 } }
\thero_haze =
\t{
\t\tm_bDisabled = false
\t\tm_eHeroDevelopmentState = "EHeroDevState_Release"
\t\tm_mapStartingStats = { EMaxHealth = 670.0 EMaxMoveSpeed = 8.2 }
\t\tm_mapStandardLevelUpUpgrades = { MODIFIER_VALUE_BASE_HEALTH_FROM_LEVEL = 35.0 }
\t\tm_mapBoundAbilities =
\t\t{
\t\t\tESlot_Weapon_Primary = "citadel_weapon_haze_set"
\t\t\tESlot_Signature_1 = "ability_sleep_dagger"
\t\t\tESlot_Ability_Innate_1 = "citadel_ability_dash"
\t\t}
\t}
\thero_wip =
\t{
\t\tm_bDisabled = true
\t\tm_eHeroDevelopmentState = "EHeroDevState_Release"
\t\tm_mapStartingStats = { EMaxHealth = 500.0 }
\t\tm_mapBoundAbilities = { ESlot_Signature_1 = "ability_wip" }
\t}
}"""

ABILITIES = """{
\tability_sleep_dagger =
\t{
\t\tm_eAbilityType = "EAbilityType_Signature"
\t\tm_AbilityBehaviorsBits = "CITADEL_ABILITY_BEHAVIOR_PROJECTILE | CITADEL_ABILITY_BEHAVIOR_NO_TARGET"
\t\tm_mapAbilityProperties =
\t\t{
\t\t\tAbilityCooldown = { m_strValue = "30.0" }
\t\t\tAbilityCastRange = { m_strValue = "20m" }
\t\t\tDamage = { m_strValue = "65" m_subclassScaleFunction = subclass: { _class = "scale_function_tech_damage" m_flStatScale = 2.2 } }
\t\t}
\t\tm_vecAbilityUpgrades =
\t\t[
\t\t\t{ m_vecPropertyUpgrades = [ { m_strPropertyName = "Damage" m_strBonus = "20" }, ] },
\t\t\t{ m_vecPropertyUpgrades = [ { m_strPropertyName = "AbilityCooldown" m_strBonus = "-17" }, ] },
\t\t]
\t}
\tcitadel_weapon_haze_set =
\t{
\t\tm_eAbilityType = "EAbilityType_Weapon"
\t\tm_mapWeaponInfos = { primary = { m_flBulletDamage = 5.26 m_iClipSize = 25 m_flCycleTime = 0.105 } }
\t}
\tcitadel_ability_dash = { m_eAbilityType = "EAbilityType_Innate" }
\tability_wip = { m_eAbilityType = "EAbilityType_Signature" m_mapAbilityProperties = { Damage = { m_strValue = "1" } } }
\tupgrade_headshot_booster =
\t{
\t\tm_eAbilityType = "EAbilityType_Item"
\t\tm_eItemSlotType = "EItemSlotType_WeaponMod"
\t\tm_iItemTier = "EModTier_1"
\t\tm_mapAbilityProperties = { HeadShotBonusDamage = { m_strValue = "45" } }
\t}
}"""

GENERIC = "{ m_nItemPricePerTier = [ 0, 800, 1600 ] }"

LOC = {
    "hero_names": {"hero_haze:n": "Haze", "hero_wip:n": "Wip"},
    "mod_names": {"upgrade_headshot_booster": "Headshot Booster"},
    "heroes": {"ability_sleep_dagger": "Sleep Dagger", "AbilityCooldown_label": "Cooldown",
               "AbilityCooldown_postfix": "s", "Damage_label": "Damage",
               "AbilityCastRange_label": "Cast Range", "AbilityCastRange_postfix": "m"},
    "attributes": {"HeadShotBonusDamage_label": "Headshot Damage"},
    "mods": {}, "main": {},
}


def snap(heroes=HEROES, abilities=ABILITIES, generic=GENERIC):
    return gamedata.snapshot({"heroes": heroes, "abilities": abilities, "generic": generic}, LOC)


class SnapshotTests(unittest.TestCase):
    def test_values_and_names(self):
        s = snap()
        self.assertEqual(s["heroes"]["hero_haze"]["name"], "Haze")
        self.assertTrue(s["heroes"]["hero_haze"]["playable"])
        self.assertFalse(s["heroes"]["hero_wip"]["playable"])
        v = s["abilities"]["ability_sleep_dagger"]["values"]
        self.assertEqual(v["prop:AbilityCooldown"], 30)
        self.assertEqual(v["prop:AbilityCastRange"], 20)
        self.assertEqual(v["scale:Damage"], 2.2)
        self.assertEqual(v["upgrade:2:AbilityCooldown"], -17)
        self.assertTrue(v["flag:m_AbilityBehaviorsBits:CITADEL_ABILITY_BEHAVIOR_PROJECTILE"])
        w = s["abilities"]["citadel_weapon_haze_set"]["values"]
        self.assertEqual(w["weapon:m_flBulletDamage"], 5.26)
        self.assertEqual(s["items"]["upgrade_headshot_booster"]["name"], "Headshot Booster")
        self.assertEqual(s["general"]["m_nItemPricePerTier[2]"], 1600)

    def test_legacy_roster_field(self):
        legacy = HEROES.replace('m_eHeroDevelopmentState = "EHeroDevState_Release"',
                                "m_bPlayerSelectable = true")
        self.assertTrue(snap(heroes=legacy)["heroes"]["hero_haze"]["playable"])


class CompareTests(unittest.TestCase):
    def test_no_change_is_empty(self):
        self.assertEqual(diff.compare(snap(), snap()), [])

    def test_changes_are_described(self):
        new = (ABILITIES.replace('m_strValue = "30.0"', 'm_strValue = "25.0"')
               .replace('m_strBonus = "-17"', 'm_strBonus = "-20"')
               .replace("m_flBulletDamage = 5.26", "m_flBulletDamage = 5.5")
               .replace('m_strValue = "45"', 'm_strValue = "40"')
               .replace(' | CITADEL_ABILITY_BEHAVIOR_NO_TARGET', '')
               .replace('{ m_strValue = "1" }', '{ m_strValue = "9" }'))
        heroes = HEROES.replace("EMaxHealth = 670.0", "EMaxHealth = 695.0")
        changes = diff.compare(snap(), snap(heroes=heroes, abilities=new))
        by_text = {c["text"]: c for c in changes}
        self.assertIn("Haze: Max health 670 to 695", by_text)
        self.assertEqual(by_text["Haze: Max health 670 to 695"]["direction"], "buff")
        self.assertIn("Haze, Sleep Dagger: Cooldown 30s to 25s", by_text)
        self.assertEqual(by_text["Haze, Sleep Dagger: Cooldown 30s to 25s"]["direction"], "buff")
        up = by_text["Haze, Sleep Dagger T2 upgrade: -17s Cooldown to -20s Cooldown"]
        self.assertEqual((up["tier"], up["direction"], up["is_bonus"]), (2, "buff", True))
        self.assertEqual((up["old_display"], up["new_display"]), ("-17s", "-20s"))
        self.assertIn("Haze, Weapon: Bullet damage 5.26 to 5.5", by_text)
        self.assertIn("Headshot Booster: Headshot Damage 45 to 40", by_text)
        self.assertEqual(by_text["Headshot Booster: Headshot Damage 45 to 40"]["direction"], "nerf")
        flag = [c for c in changes if c.get("technical")]
        self.assertEqual(len(flag), 1)
        self.assertEqual((flag[0]["old"], flag[0]["new"]), ("on", "off"))
        # A hero who is not in the roster is not a hero row; its ability is listed with the
        # heroes in development.
        self.assertFalse(any(c["entity"] == "hero_wip" for c in changes))
        wip = [c for c in changes if c["section"] == "ability_wip"]
        self.assertEqual([(c["entity"], c["old"], c["new"]) for c in wip],
                         [("in_development", 1, 9)])
        ids = [c["id"] for c in changes]
        self.assertEqual(len(ids), len(set(ids)))

    def test_added_and_removed(self):
        new_heroes = HEROES.replace("m_bDisabled = true", "m_bDisabled = false")
        changes = diff.compare(snap(), snap(heroes=new_heroes))
        self.assertTrue(any(c["kind"] == "added" and c["entity"] == "hero_wip" for c in changes))
        gone = ABILITIES.replace('m_eItemSlotType = "EItemSlotType_WeaponMod"',
                                 'm_eItemSlotType = "EItemSlotType_WeaponMod" m_bDisabled = true')
        changes = diff.compare(snap(), snap(abilities=gone))
        self.assertEqual([c["text"] for c in changes], ["Headshot Booster: Removed from the shop"])

    def test_stable_output(self):
        new = ABILITIES.replace('m_strValue = "30.0"', 'm_strValue = "25.0"')
        a = diff.compare(snap(), snap(abilities=new))
        b = diff.compare(snap(), snap(abilities=new))
        self.assertEqual(json.dumps(a, sort_keys=True), json.dumps(b, sort_keys=True))

    def test_direction_is_neutral_when_unclear(self):
        self.assertIsNone(diff.direction("Slow Duration Reduction", 1, 2))
        self.assertIsNone(diff.direction("Bonus Health", -5, 5))
        self.assertEqual(diff.direction("Cooldown", 30, 25), "buff")
        self.assertEqual(diff.direction("Damage", 30, 25), "nerf")
        self.assertIsNone(diff.direction("Charge Delay", 1, 2))


def change(**kw):
    base = {"group": "heroes", "entity": "hero_haze", "entity_name": "Haze", "section": "base",
            "section_name": "Base stats", "label": "Max health", "tier": None,
            "kind": "changed", "old": 670, "new": 695}
    base.update(kw)
    return base


class NotesTests(unittest.TestCase):
    def test_bbcode_lines(self):
        text = "[p]- Haze: Sleep Dagger cooldown reduced from 30s to 25s[/p][p][/p][list][*]Base health increased by 25[/list][p]&amp; more[/p]"
        self.assertEqual(notes.lines_from_bbcode(text), [
            "Haze: Sleep Dagger cooldown reduced from 30s to 25s",
            "Base health increased by 25", "& more"])

    def check(self, lines, ch, names=("Haze", "Sleep Dagger", "Abrams", "Kelvin")):
        return notes.Matcher(lines, set(names)).check(ch)[0]

    def test_named_line_with_stat(self):
        ch = change(section="ability_sleep_dagger", section_name="Sleep Dagger", label="Cooldown",
                    old=30, new=25)
        self.assertEqual(self.check(["Haze: Sleep Dagger cooldown reduced from 30s to 25s"], ch),
                         notes.IN_NOTES)

    def test_game_wide_line(self):
        self.assertEqual(self.check(["Base health increased by 25"], change()), notes.IN_NOTES)
        gun = change(section="citadel_weapon_haze_set", section_name="Weapon",
                     label="Bullet damage", old=6.08, new=6.32)
        line = "Base gun damage increased by 4% (except for Haze, Abrams, Kelvin and Wraith)"
        self.assertEqual(self.check([line], gun, ("Haze", "Abrams", "Kelvin", "Wraith", "McGinnis")),
                         notes.IN_NOTES)

    def test_entity_named_without_this_stat_is_unclear(self):
        ch = change(section="ability_sleep_dagger", section_name="Sleep Dagger",
                    label="Radius", old=4, new=5)
        self.assertEqual(self.check(["Haze: Sleep Dagger now wakes targets faster"], ch),
                         notes.UNMATCHED)

    def test_not_in_notes(self):
        ch = change(section="ability_sleep_dagger", section_name="Sleep Dagger",
                    label="Radius", old=4, new=5)
        self.assertEqual(self.check(["Abrams: Siphon Life damage from 35 to 40"], ch),
                         notes.NOT_IN_NOTES)

    def test_game_wide_percentage_line_is_unclear(self):
        line = "All ultimate base and upgrade cooldowns nerfed by 15% (rounded to the nearest multiple of 5)"
        ch = change(section="x", section_name="Singularity", label="Cooldown", old=230, new=265)
        self.assertEqual(self.check([line], ch), notes.IN_NOTES)
        ch = change(section="x", section_name="Spirit Lasso", label="Cooldown", old=100, new=110)
        self.assertEqual(self.check([line], ch), notes.UNMATCHED)

    def test_the_prefix(self):
        ch = change(entity="hero_doorman", entity_name="The Doorman", label="Max health")
        self.assertEqual(self.check(["Doorman: Base health increased by 25"], ch,
                                    ("The Doorman",)), notes.IN_NOTES)

    def test_general_is_never_called_missing(self):
        ch = change(group="general", entity="game", entity_name="Game", section="game",
                    section_name="Economy and objectives", label="Rejuv: drop count", old=None, new=3)
        self.assertEqual(self.check(["Haze: nothing related"], ch), notes.UNMATCHED)

    def test_annotate_without_notes(self):
        chs = [change()]
        notes.annotate(chs, [])
        self.assertEqual(chs[0]["notes"], notes.NO_NOTES)

    def test_pairing(self):
        news = [{"gid": "1", "title": "Minor Update - 11-29-2026", "date": 1000, "tags": ["patchnotes"],
                 "contents": "[p]- Haze: health from 1 to 2[/p]"},
                {"gid": "2", "title": "Fan art contest", "date": 5000, "tags": []},
                {"gid": "3", "title": "10-24-2024 Update", "date": 5050, "tags": [],
                 "contents": "Hero Labs. For the full patch notes, visit the forums: a: b: c:"}]
        builds = [{"id": "a", "time": 900}, {"id": "b", "time": 1100}, {"id": "c", "time": 5100}]
        # Every post from Valve's feed pairs (since build 6905); the patch notes go first.
        self.assertEqual(notes.pair_with_builds(news, builds), {"1": "a", "2": "b", "3": "c"})
        self.assertTrue(notes.is_patch_post(news[0]))
        self.assertFalse(notes.is_patch_post(news[2]))  # links to the forum: shown, not checked


class GenerateTests(unittest.TestCase):
    def test_patch_id_uses_valve_day(self):
        self.assertEqual(generate.patch_id({"date": "2026-11-30T02:06:01Z", "build": 6889}),
                         "2026-11-29-6889")
        self.assertEqual(generate.patch_id({"date": "2026-07-01T12:00:00Z", "build": 6612}),
                         "2026-07-01-6612")

    def test_dump_is_valid_and_stable(self):
        p = {"schema": 1, "id": "2026-11-29-6889", "counts": {"changes": 1},
             "changes": [{"id": "a", "text": "x"}, {"id": "b", "text": "y"}]}
        text = generate.dump_patch(copy.deepcopy(p))
        self.assertEqual(json.loads(text), p)
        self.assertEqual(text, generate.dump_patch(copy.deepcopy(p)))

    def test_loc_reader_on_names(self):
        t = kv1.tokens('"lang" { "Tokens" { "hero_haze:n" "Haze" } }')
        self.assertEqual(gamedata.localise({"hero_names": t})[0], {"hero_haze": "Haze"})


if __name__ == "__main__":
    unittest.main()
