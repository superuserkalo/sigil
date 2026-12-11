"""Turn the parsed game files of one build into a flat, comparable snapshot.

A snapshot is plain data:

    {
      "heroes":    {key: {"name", "playable", "stats": {stat_key: value}, "slots": {...}}},
      "abilities": {key: {"name", "kind", "values": {stat_key: value}}},
      "items":     {key: {"name", "slot", "values": {stat_key: value}}},
      "general":   {stat_key: value},
      "corrupted": {stat_key: value},   # corrupted item downsides, generic_data.vdata
      "labels":    {property: {"label", "postfix"}},
      "names":     {key: player-facing name},   # for NPCs and other entities
      "trees":     {file key: parsed KV3 tree},  # for the structural diff (not cached)
      "unparsed":  {file key: error},            # optional files the reader could not read
    }

Stat keys are stable strings such as `prop:AbilityCooldown`, `scale:Damage`,
`upgrade:2:SleepDuration`, `weapon:m_flBulletDamage` or `stat:EMaxHealth`. `labels.py` turns
them into words. Only gameplay values are kept: particles, sounds, images and editor data are
left out on purpose.
"""

import re

import kv1
import kv3

DATA_FILES = {
    "heroes": "game/citadel/pak01_dir/scripts/heroes.vdata",
    "abilities": "game/citadel/pak01_dir/scripts/abilities.vdata",
    "generic": "game/citadel/pak01_dir/scripts/generic_data.vdata",
    "npc_units": "game/citadel/pak01_dir/scripts/npc_units.vdata",
    "misc": "game/citadel/pak01_dir/scripts/misc.vdata",
    "modifiers": "game/citadel/pak01_dir/scripts/modifiers.vdata",
}
# A build without these is broken; the others may be missing in old builds.
REQUIRED_FILES = ("heroes", "abilities")
# One line per tracked file, for pages with few or no rows.
FILE_ABOUT = {
    "heroes": "Heroes: base stats, scaling, ability slots",
    "abilities": "Abilities, weapons and shop items",
    "generic": "Game-wide rules: item prices, corrupted item downsides, objectives, souls",
    "npc_units": "Troopers, guardians, walkers, the patron, neutral camps and other NPCs",
    "misc": "Pickups, breakables, spawners and map props",
    "modifiers": "Shared modifiers: stuns, lifesteal and other effects",
}

LOC_DIR = "game/citadel/resource/localization"
LOC_FILES = {
    "hero_names": f"{LOC_DIR}/citadel_gc_hero_names/citadel_gc_hero_names_english.txt",
    "mod_names": f"{LOC_DIR}/citadel_gc_mod_names/citadel_gc_mod_names_english.txt",
    "heroes": f"{LOC_DIR}/citadel_heroes/citadel_heroes_english.txt",
    "attributes": f"{LOC_DIR}/citadel_attributes/citadel_attributes_english.txt",
    "mods": f"{LOC_DIR}/citadel_mods/citadel_mods_english.txt",
    "main": f"{LOC_DIR}/citadel_main/citadel_main_english.txt",
    # Older builds keep hero and item names in these instead.
    "gc": f"{LOC_DIR}/citadel_gc/citadel_gc_english.txt",
    "override_hero_names": f"{LOC_DIR}/citadel_override_hero_names/citadel_override_hero_names_english.txt",
    "override_mod_names": f"{LOC_DIR}/citadel_override_mod_names/citadel_override_mod_names_english.txt",
}

# Weapon fields worth showing; everything else under a weapon is aim feel, effects or decals.
WEAPON_FIELDS = (
    "m_flBulletDamage", "m_iBullets", "m_flCycleTime", "m_reloadDuration", "m_iClipSize",
    "m_flBulletSpeed", "m_flDamageFalloffStartRange", "m_flDamageFalloffEndRange",
    "m_flDamageFalloffStartScale", "m_flDamageFalloffEndScale", "m_flCritBonusStart",
    "m_flCritBonusEnd", "m_flCritBonusStartRange", "m_flCritBonusEndRange", "m_iBurstShotCount",
    "m_flIntraBurstCycleTime", "m_flRange", "m_flShootMoveSpeedPercent",
    "m_flZoomMoveSpeedPercent", "m_StandingSpread", "m_Spread", "m_flBulletRadius",
    "m_flBulletGravityScale", "m_flBulletLifetime", "m_bReloadSingleBullets",
    "m_flReloadSingleBulletsInitialDelay", "m_flMaxSpinCycleTime", "m_flSpinIncreaseRate",
    "m_flSpinDecayRate", "m_flVerticalPunch", "m_flHorizontalPunch",
)

# Behaviour flag sets on abilities and items, compared flag by flag.
FLAG_FIELDS = (
    "m_AbilityBehaviorsBits", "m_bitsInterruptingStates", "m_bitsChannelEnabledStateMask",
    "m_bitsPreCastEnabledStateMask", "m_bitsPostCastEnabledStateMask",
)

ITEM_FIELDS = ("m_iItemTier", "m_bDisabled", "m_eItemSlotType")

GENERAL_PATHS = (
    "m_nItemPricePerTier", "m_flTrooperKillGoldShareFrac", "m_flHeroKillGoldShareFrac",
    "m_ObjectiveParams", "m_RejuvParams", "m_BreakableSpawnTimeDesc",
)

_NUM = re.compile(r"^[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?m?$")


def number(value):
    """Return a value as int or float when it is numeric (also numeric strings), else as is."""
    if isinstance(value, bool) or value is None:
        return value
    if isinstance(value, (int, float)):
        f = float(value)
    elif isinstance(value, str) and _NUM.match(value.strip()):
        f = float(value.strip().rstrip("m"))
    else:
        return str(value)
    f = round(f, 6)
    return int(f) if f == int(f) and abs(f) < 1e15 else f


def _scalar(value):
    return value is None or isinstance(value, (bool, int, float, str))


def _flatten(prefix, value, out, depth=0):
    if depth > 8:
        return
    if isinstance(value, dict):
        for k in sorted(value):
            _flatten(f"{prefix}.{k}", value[k], out, depth + 1)
    elif isinstance(value, list):
        for i, v in enumerate(value):
            _flatten(f"{prefix}[{i}]", v, out, depth + 1)
    elif isinstance(value, kv3.Typed):
        return
    elif _scalar(value):
        v = number(value)
        if isinstance(v, (int, float, bool)):
            out[prefix] = v


def ability_values(entry):
    out = {}
    props = entry.get("m_mapAbilityProperties")
    if isinstance(props, dict):
        for name, prop in props.items():
            if not isinstance(prop, dict):
                continue
            if "m_strValue" in prop and _scalar(prop["m_strValue"]):
                out[f"prop:{name}"] = number(prop["m_strValue"])
            scale = prop.get("m_subclassScaleFunction")
            if isinstance(scale, dict) and "m_flStatScale" in scale:
                v = number(scale["m_flStatScale"])
                stype = scale.get("m_eSpecificStatScaleType")
                key = f"scale:{name}" if stype in (None, "ETechPower") else f"scale:{name}:{stype}"
                if isinstance(v, (int, float)):
                    out[key] = v
    ups = entry.get("m_vecAbilityUpgrades")
    if isinstance(ups, list):
        for tier, up in enumerate(ups, start=1):
            if not isinstance(up, dict):
                continue
            for pu in up.get("m_vecPropertyUpgrades") or []:
                if not isinstance(pu, dict) or "m_strPropertyName" not in pu:
                    continue
                name = str(pu["m_strPropertyName"])
                key = f"upgrade:{tier}:{name}"
                if pu.get("m_eUpgradeType") not in (None, "EAddToBase"):
                    key += f":{pu['m_eUpgradeType']}"
                if _scalar(pu.get("m_strBonus")):
                    out[key] = number(pu.get("m_strBonus"))
    for field in FLAG_FIELDS:
        bits = entry.get(field)
        if isinstance(bits, str) and not isinstance(bits, kv3.Typed):
            for flag in bits.split("|"):
                flag = flag.strip()
                if re.match(r"^[A-Z0-9_]{1,80}$", flag):
                    out[f"flag:{field}:{flag}"] = True
    weapons = entry.get("m_mapWeaponInfos")
    if not isinstance(weapons, dict) and isinstance(entry.get("m_WeaponInfo"), dict):
        weapons = {"primary": entry["m_WeaponInfo"]}  # builds before late September 2026
    if isinstance(weapons, dict):
        for wname in sorted(weapons):
            info = weapons[wname]
            if not isinstance(info, dict):
                continue
            for f in WEAPON_FIELDS:
                if f in info and _scalar(info[f]):
                    v = number(info[f])
                    if isinstance(v, (int, float, bool)):
                        key = f"weapon:{f}" if wname == "primary" else f"weapon:{wname}:{f}"
                        out[key] = v
    return out


def _kind(entry):
    t = entry.get("m_eAbilityType")
    return {
        "EAbilityType_Item": "item",
        "EAbilityType_Weapon": "weapon",
        "EAbilityType_Melee": "melee",
        "EAbilityType_Signature": "signature",
        "EAbilityType_Ultimate": "signature",
        "EAbilityType_Innate": "innate",
    }.get(t, "other")


def _hero_values(entry):
    out = {}
    for name, v in (entry.get("m_mapStartingStats") or {}).items():
        v = number(v)
        if isinstance(v, (int, float)):
            out[f"stat:{name}"] = v
    for name, v in (entry.get("m_mapStandardLevelUpUpgrades") or {}).items():
        v = number(v)
        if isinstance(v, (int, float)):
            out[f"level:{name}"] = v
    for name, v in (entry.get("m_mapScalingStats") or {}).items():
        if isinstance(v, dict) and "flScale" in v:
            sv = number(v["flScale"])
            if isinstance(sv, (int, float)):
                out[f"scaling:{name}"] = sv
    return out


def _playable(entry):
    """In the hero roster. Builds before late September 2026 have no development state and
    mark the roster with m_bPlayerSelectable instead."""
    if entry.get("m_bDisabled") is True:
        return False
    if "m_eHeroDevelopmentState" in entry:
        return entry.get("m_eHeroDevelopmentState") == "EHeroDevState_Release"
    return entry.get("m_bPlayerSelectable") is True and entry.get("m_bInDevelopment") is not True


def localise(loc):
    """Merge the localisation tables into lookups: names and property labels."""
    def table(name):
        return loc.get(name) or {}

    hero_names = {}
    for k, v in table("hero_names").items():
        if k.endswith(":n") and not k.endswith(("_search:n", "_sort:n")):
            hero_names[k[:-2]] = v
    labels = {}
    for src in ("main", "mods", "attributes", "heroes"):  # later sources win
        for k, v in table(src).items():
            if k.endswith("_label") and not k.endswith("_postvalue_label"):
                labels.setdefault(k[:-6], {})["label"] = v
            elif k.endswith("_postfix"):
                labels.setdefault(k[:-8], {})["postfix"] = v
    names = {}
    for src in ("main", "mods", "heroes", "gc", "override_hero_names", "override_mod_names",
                "mod_names"):
        names.update(table(src))
    return hero_names, names, labels


_TAG = re.compile(r"<[^>]*>")


def clean(text):
    if not isinstance(text, str):
        return None
    text = _TAG.sub("", text).replace("\n", " ").strip()
    return text or None


def parse(key, text):
    """Parse one tracked file. Required files raise on bad input; optional files that do not
    parse return (None, error) so the page can say "changed, not parsed"."""
    if text is None:
        return None, None
    if isinstance(text, dict):
        return text, None
    try:
        return kv3.loads(text), None
    except kv3.KV3Error as exc:
        if key in REQUIRED_FILES or key == "generic":
            raise
        return None, str(exc)[:200]


def corrupted_values(generic_kv):
    """Corrupted item downsides (`m_vecCorruptedPenaltyDefs`): when a player corrupts an item,
    one downside is rolled by weight, and its effects take the value for the item's tier. The
    list index is the item tier, as in `m_nItemPricePerTier` (index 1 is the 800 soul tier)."""
    out = {}
    defs = generic_kv.get("m_vecCorruptedPenaltyDefs")
    if not isinstance(defs, list):
        return out
    for d in defs:
        if not isinstance(d, dict) or not isinstance(d.get("m_strName"), str):
            continue
        name = d["m_strName"]
        w = number(d.get("m_flRollWeight"))
        if isinstance(w, (int, float)) and not isinstance(w, bool):
            out[f"corrupt:{name}:weight"] = w
        for eff in d.get("m_vecEffects") or []:
            if not isinstance(eff, dict):
                continue
            mv = eff.get("m_eModifierValue")
            tiers = eff.get("m_strBonusPerTier")
            if not isinstance(mv, str) or not isinstance(tiers, list):
                continue
            mv = mv.replace("MODIFIER_VALUE_", "")
            meta = f"{eff.get('m_eDisplayType') or ''}|{eff.get('m_strLocTokenOverride') or ''}"
            out[f"corrupt:{name}:{mv}:meta"] = meta
            for tier, v in enumerate(tiers):
                v = number(v)
                if isinstance(v, (int, float)) and not isinstance(v, bool):
                    out[f"corrupt:{name}:{mv}:{tier}"] = v
    return out


def snapshot(files, loc):
    """files: {file key: text or parsed tree}; loc: {name: kv1 tokens}."""
    trees, unparsed = {}, {}
    for key in DATA_FILES:
        tree, err = parse(key, files.get(key))
        if tree is not None:
            trees[key] = tree
        if err:
            unparsed[key] = err
    heroes_kv = trees["heroes"]
    abilities_kv = trees["abilities"]
    generic_kv = trees.get("generic") or {}
    hero_names, names, labels = localise(loc)

    snap = {"heroes": {}, "abilities": {}, "items": {}, "general": {}, "corrupted": {},
            "labels": {}, "names": {}, "trees": trees, "unparsed": unparsed}
    for key, entry in heroes_kv.items():
        if not isinstance(entry, dict) or not key.startswith("hero_") or key == "hero_base":
            continue
        slots = {}
        for slot, ab in (entry.get("m_mapBoundAbilities") or {}).items():
            if isinstance(ab, str) and ab:
                slots[slot] = ab
        snap["heroes"][key] = {
            "name": clean(hero_names.get(key)) or clean(names.get(key)) or key,
            "playable": _playable(entry),
            "has_state": "m_eHeroDevelopmentState" in entry,
            "values": _hero_values(entry),
            "slots": slots,
        }
    for key, entry in abilities_kv.items():
        if not isinstance(entry, dict):
            continue
        kind = _kind(entry)
        values = ability_values(entry)
        if kind == "item":
            for f in ITEM_FIELDS:
                if f in entry and _scalar(entry[f]):
                    values[f"item:{f}"] = number(entry[f])
            snap["items"][key] = {
                "name": clean(names.get(key)) or key,
                "slot": str(entry.get("m_eItemSlotType") or ""),
                "tier": str(entry.get("m_iItemTier") or ""),
                "disabled": entry.get("m_bDisabled") is True,
                "values": values,
            }
        else:
            snap["abilities"][key] = {
                "name": clean(names.get(key)) or key,
                "kind": kind,
                "values": values,
            }
    for path in GENERAL_PATHS:
        if path in generic_kv:
            _flatten(path, generic_kv[path], snap["general"])
    snap["corrupted"] = corrupted_values(generic_kv)
    for fkey in ("npc_units", "misc", "modifiers"):
        for key in trees.get(fkey) or {}:
            n = clean(names.get(key))
            if n:
                snap["names"][key] = n
    used = set()
    for k, v in snap["corrupted"].items():
        if k.endswith(":meta"):
            used.update(p for p in v.split("|") if p)
    for group in ("abilities", "items"):
        for ent in snap[group].values():
            for k in ent["values"]:
                parts = k.split(":")
                if parts[0] in ("prop", "scale"):
                    used.add(parts[1])
                elif parts[0] == "upgrade":
                    used.add(parts[2])
    for prop in sorted(used):
        if prop and prop in labels:
            lab = {}
            if clean(labels[prop].get("label")):
                lab["label"] = clean(labels[prop]["label"])
            if clean(labels[prop].get("postfix")):
                lab["postfix"] = clean(labels[prop]["postfix"])
            if lab:
                snap["labels"][prop] = lab
    return snap
