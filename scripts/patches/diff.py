"""Compare two snapshots (see gamedata.py) and describe each change in plain words.

Every change is a dict with stable keys; `compare` returns them in a stable order so the same
two builds always give the same output.
"""

import re

import gamedata
import present
import structdiff

HERO_STATS = {
    "EMaxHealth": ("Max health", ""),
    "EBaseHealthRegen": ("Health regen", "/s"),
    "EMaxMoveSpeed": ("Move speed", "m/s"),
    "ESprintSpeed": ("Sprint speed", "m/s"),
    "ECrouchSpeed": ("Crouch speed", "m/s"),
    "EMoveAcceleration": ("Move acceleration", ""),
    "ELightMeleeDamage": ("Light melee damage", ""),
    "EHeavyMeleeDamage": ("Heavy melee damage", ""),
    "EStamina": ("Stamina", ""),
    "EStaminaRegenPerSecond": ("Stamina regen", "/s"),
    "EReloadSpeed": ("Reload speed", ""),
    "EWeaponPower": ("Weapon power", ""),
    "EWeaponPowerScale": ("Weapon power scale", ""),
    "ETechDuration": ("Ability duration scale", ""),
    "ETechRange": ("Ability range scale", ""),
    "ECritDamageReceivedScale": ("Headshot damage taken", "x"),
    "ECritDamageBonusScale": ("Headshot damage bonus", "x"),
    "EAbilityResourceMax": ("Ability resource max", ""),
    "EAbilityResourceRegenPerSecond": ("Ability resource regen", "/s"),
    "EGroundDashDistanceInMeters": ("Dash distance", "m"),
    "EGroundDashDuration": ("Dash duration", "s"),
    "EAirDashDistanceInMeters": ("Air dash distance", "m"),
    "EAirDashDuration": ("Air dash duration", "s"),
    "EOOCHealthRegen": ("Out of combat health regen", "/s"),
    "EBulletArmorDamageReduction": ("Bullet resist", "%"),
    "ETechArmorDamageReduction": ("Spirit resist", "%"),
}

LEVEL_STATS = {
    "MODIFIER_VALUE_BASE_BULLET_DAMAGE_FROM_LEVEL": ("Bullet damage per boon", ""),
    "MODIFIER_VALUE_BASE_BULLET_DAMAGE_FROM_LEVEL_ALT_FIRE": ("Alt fire damage per boon", ""),
    "MODIFIER_VALUE_BASE_HEALTH_FROM_LEVEL": ("Health per boon", ""),
    "MODIFIER_VALUE_BASE_MELEE_DAMAGE_FROM_LEVEL": ("Melee damage per boon", ""),
    "MODIFIER_VALUE_TECH_POWER": ("Spirit power per boon", ""),
    "MODIFIER_VALUE_BULLET_ARMOR_DAMAGE_RESIST": ("Bullet resist per boon", "%"),
    "MODIFIER_VALUE_TECH_RESIST": ("Spirit resist per boon", "%"),
}

WEAPON_STATS = {
    "m_flBulletDamage": ("Bullet damage", ""),
    "m_iBullets": ("Bullets per shot", ""),
    "m_flCycleTime": ("Time between shots", "s"),
    "m_reloadDuration": ("Reload time", "s"),
    "m_iClipSize": ("Ammo", ""),
    "m_flBulletSpeed": ("Bullet speed", ""),
    "m_flDamageFalloffStartRange": ("Falloff start range", ""),
    "m_flDamageFalloffEndRange": ("Falloff end range", ""),
    "m_flDamageFalloffStartScale": ("Damage at falloff start", "x"),
    "m_flDamageFalloffEndScale": ("Damage at falloff end", "x"),
    "m_flCritBonusStart": ("Headshot multiplier (near)", "x"),
    "m_flCritBonusEnd": ("Headshot multiplier (far)", "x"),
    "m_flCritBonusStartRange": ("Headshot bonus start range", ""),
    "m_flCritBonusEndRange": ("Headshot bonus end range", ""),
    "m_iBurstShotCount": ("Shots per burst", ""),
    "m_flIntraBurstCycleTime": ("Time between burst shots", "s"),
    "m_flRange": ("Range", ""),
    "m_flShootMoveSpeedPercent": ("Move speed while shooting", "x"),
    "m_flZoomMoveSpeedPercent": ("Move speed while zoomed", "x"),
    "m_StandingSpread": ("Spread (standing)", ""),
    "m_Spread": ("Spread", ""),
    "m_flBulletRadius": ("Bullet radius", ""),
    "m_flBulletGravityScale": ("Bullet gravity", "x"),
    "m_flBulletLifetime": ("Bullet lifetime", "s"),
    "m_bReloadSingleBullets": ("Reloads one bullet at a time", ""),
    "m_flReloadSingleBulletsInitialDelay": ("Single bullet reload delay", "s"),
    "m_flMaxSpinCycleTime": ("Time between shots at full spin", "s"),
    "m_flSpinIncreaseRate": ("Spin up rate", ""),
    "m_flSpinDecayRate": ("Spin down rate", ""),
    "m_flVerticalPunch": ("Vertical recoil", ""),
    "m_flHorizontalPunch": ("Horizontal recoil", ""),
}

FLAG_FIELDS = {
    "m_AbilityBehaviorsBits": "Behaviour flag",
    "m_bitsInterruptingStates": "Interrupted by",
    "m_bitsChannelEnabledStateMask": "State while channeling",
    "m_bitsPreCastEnabledStateMask": "State before cast",
    "m_bitsPostCastEnabledStateMask": "State after cast",
}

UPGRADE_TYPES = {
    "EAddToScale": "spirit scaling",
    "EMultiplyScale": "scaling multiplier",
    "EMultiplyBase": "multiplier",
}

SLOT_NAMES = {
    "EItemSlotType_WeaponMod": "Weapon",
    "EItemSlotType_Armor": "Vitality",
    "EItemSlotType_Tech": "Spirit",
}

HERO_SLOTS = (
    "ESlot_Weapon_Primary", "ESlot_Weapon_Melee", "ESlot_Signature_1", "ESlot_Signature_2",
    "ESlot_Signature_3", "ESlot_Signature_4",
)

# Internal ability properties that never mean anything to a player.
SKIP_PROPS = {
    "AbilityUnitTargetLimit", "TechPower", "WeaponPower", "ChannelMoveSpeed",
    "AbilityCooldownBetweenCharge", "AbilityPostCastDuration",
}

_CAMEL = re.compile(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])")
_PREFIX = re.compile(r"^(?:m_)?(?:fl|n|i|b|e|str|vec|map|un|f)?(?=[A-Z])")


def humanize(name):
    name = _PREFIX.sub("", name.replace("MODIFIER_VALUE_", ""))
    name = re.sub(r"^E(?=[A-Z][a-z])", "", name)  # enum names: EHeroBulletLifesteal
    if name.isupper():
        words = name.lower().split("_")
    else:
        words = [w for w in _CAMEL.sub(" ", name.replace("_", " ")).split() if w]
        words = [w if w.isupper() and len(w) > 1 else w.lower() for w in words]
    text = " ".join(words).strip()
    return text[:1].upper() + text[1:] if text else name


def slug(text):
    s = re.sub(r"[^a-z0-9]+", "-", str(text).lower()).strip("-")
    return s or "x"


def fmt(value, unit=""):
    if value is None:
        return "none"
    if isinstance(value, bool):
        return "yes" if value else "no"
    if isinstance(value, float):
        text = f"{value:.4f}".rstrip("0").rstrip(".")
        if text in ("-0", ""):
            text = "0"
    else:
        text = str(value)
    if unit in ("%", "s", "m", "x", "/s", "m/s"):
        return f"{text}{unit}"
    return text


def tier_number(value):
    m = re.search(r"(\d+)$", str(value or ""))
    return int(m.group(1)) if m else None


def prop_label(prop, labels):
    lab = labels.get(prop) or {}
    label = lab.get("label") or humanize(prop)
    postfix = (lab.get("postfix") or "").strip()
    if postfix not in ("%", "s", "m"):
        postfix = ""
    return label, postfix


def stat_label(key, labels):
    """Return (label, unit, tier) for a stat key."""
    parts = key.split(":")
    head = parts[0]
    if head == "prop":
        label, unit = prop_label(parts[1], labels)
        return label, unit, None
    if head == "scale":
        label, _ = prop_label(parts[1], labels)
        if len(parts) > 2:
            return f"{label} scaling with {humanize(parts[2]).lower()}", "", None
        return f"{label} spirit scaling", "", None
    if head == "upgrade":
        label, unit = prop_label(parts[2], labels)
        if len(parts) > 3:
            label = f"{label} {UPGRADE_TYPES.get(parts[3], humanize(parts[3][1:]).lower())}"
            unit = ""
        return label, unit, int(parts[1])
    if head == "weapon":
        field = parts[-1]
        label, unit = WEAPON_STATS.get(field, (humanize(field), ""))
        if len(parts) > 2:
            label = f"{label} ({humanize(parts[1]).lower()})"
        return label, unit, None
    if head == "stat":
        label, unit = HERO_STATS.get(parts[1], (humanize(parts[1]), ""))
        return label, unit, None
    if head == "level":
        label, unit = LEVEL_STATS.get(parts[1], (humanize(parts[1]) + " per boon", ""))
        return label, unit, None
    if head == "scaling":
        base = HERO_STATS.get(parts[1], (humanize(parts[1]), ""))[0]
        if parts[1] == "EClipSize":
            base = "Ammo"
        return f"{base} spirit scaling", "", None
    if head == "flag":
        field = FLAG_FIELDS.get(parts[1], humanize(parts[1]))
        flag = re.sub(r"^(CITADEL_ABILITY_BEHAVIOR_|MODIFIER_STATE_)", "", parts[2])
        return f"{field}: {flag.replace('_', ' ').lower()}", "", None
    if head == "item":
        return {"m_iItemTier": "Tier", "m_eItemSlotType": "Shop category"}.get(
            parts[1], humanize(parts[1])), "", None
    return humanize(key), "", None


_LOWER_BETTER = re.compile(
    r"(cooldown|cast ?delay|reload|time between|resource cost|cost|spread|recoil|"
    r"headshot damage taken|charge ?time|windup|cast time)", re.I)
_HIGHER_BETTER = re.compile(
    r"(damage|dps|health|heal|regen|radius|range|charges|ammo|bullets|speed|lifesteal|"
    r"resist|shield|barrier|duration|scaling|stamina|bonus|spirit power|multiplier|"
    r"distance|stun|slow|silence|sleep|max stacks|bullet radius|fire rate|spirit amp)", re.I)
_AMBIGUOUS = re.compile(
    r"(reduction|penalty|self|taken|reduce|delay|loss|decay|interval|threshold|falloff|"
    r"min|requirement|lockout|limit|gravity|lifetime|cost per|drain|tier)", re.I)


# Labels whose direction is clear but which the word lists above cannot tell (both lists match,
# or an ambiguous word does). Lower case label to the better way. Checked by hand, 2026-12-11.
LABEL_DIRECTIONS = {
    "headshot damage taken": "lower",
    "health cost": "lower",
    "arming duration": "lower",
    "time to max debuff": "lower",
    "stamina cooldown": "lower",  # present.py: stamina regen per second, as Valve writes it
}


def direction(label, old, new):
    """'buff' is better for the owner, 'nerf' is worse; None when the stat is ambiguous."""
    if not isinstance(old, (int, float)) or not isinstance(new, (int, float)):
        return None
    if isinstance(old, bool) or isinstance(new, bool) or old == new:
        return None
    # A sign flip (for example a bonus becoming a penalty) is never read as a direction.
    if old != 0 and new != 0 and (old > 0) != (new > 0):
        return None
    fixed = LABEL_DIRECTIONS.get(label.strip().lower())
    if fixed:
        lower = fixed == "lower"
    else:
        lower = bool(_LOWER_BETTER.search(label))
        higher = bool(_HIGHER_BETTER.search(label))
        if lower == higher:
            return None
        if _AMBIGUOUS.search(label) and not re.search(r"cooldown reduction", label, re.I):
            return None
    better = new < old if lower else new > old
    return "buff" if better else "nerf"


def _section_name(kind):
    return {"weapon": "Weapon", "melee": "Melee"}.get(kind)


def _change(base, key, old, new, labels):
    label, unit, tier = stat_label(key, labels)
    if key == "item:m_iItemTier":
        old, new = tier_number(old), tier_number(new)
    if key == "item:m_eItemSlotType":
        old, new = SLOT_NAMES.get(old, old), SLOT_NAMES.get(new, new)
    flag = key.startswith("flag:")
    if flag:
        old, new = ("on" if old else "off"), ("on" if new else "off")
    ch = dict(base)
    ch.update({
        "technical": flag,
        "stat": key,
        "label": label,
        "tier": tier,
        "kind": "changed",
        "old": old,
        "new": new,
        "unit": unit,
        "direction": direction(label, old, new),
    })
    return ch


def _value_changes(base, old_vals, new_vals, labels):
    out = []
    for key in sorted(set(old_vals) | set(new_vals)):
        parts = key.split(":")
        if parts[0] in ("prop", "scale") and parts[1] in SKIP_PROPS:
            continue
        if key == "item:m_bDisabled":
            continue
        old = old_vals.get(key)
        new = new_vals.get(key)
        if old == new:
            continue
        if old is None and new in (0, False, ""):
            continue
        if new is None and old in (0, False, ""):
            continue
        if isinstance(old, float) and isinstance(new, (int, float)) and abs(old - new) < 1e-6:
            continue
        out.append(_change(base, key, old, new, labels))
    return out


def _event(base, kind, label):
    ch = dict(base)
    ch.update({"technical": False, "stat": f"entity:{kind}", "label": label, "tier": None, "kind": kind,
               "old": None, "new": None, "unit": "", "direction": None})
    return ch


def compare(old, new):
    """Return the list of changes between two snapshots, in a stable order."""
    labels = dict(old.get("labels", {}))
    labels.update(new.get("labels", {}))
    changes = []

    # When the roster fields change format between two builds, a hero in both builds counts
    # as playable in both if it is playable in either; no hero is reported added or removed.
    schema_moved = ({h.get("has_state") for h in old["heroes"].values()}
                    != {h.get("has_state") for h in new["heroes"].values()})

    def playable(snap, key):
        h = snap["heroes"].get(key)
        if schema_moved and key in old["heroes"] and key in new["heroes"]:
            return old["heroes"][key]["playable"] or new["heroes"][key]["playable"]
        return bool(h and h["playable"])

    hero_keys = sorted(k for k in set(old["heroes"]) | set(new["heroes"])
                       if playable(old, k) or playable(new, k))

    # Which abilities belong to exactly one playable hero (in either build).
    owners = {}
    for snap in (old, new):
        for hk in hero_keys:
            h = snap["heroes"].get(hk)
            if not h:
                continue
            for slot in HERO_SLOTS:
                ab = h["slots"].get(slot)
                if ab:
                    owners.setdefault(ab, {}).setdefault(hk, slot)

    done = {}  # ability or item key -> the row base its semantic rows used
    hero_base = {}
    for hk in hero_keys:
        oh, nh = old["heroes"].get(hk), new["heroes"].get(hk)
        name = (nh or oh)["name"]
        base = {"group": "heroes", "entity": hk, "entity_name": name}
        hero_base[hk] = (dict(base, section="base", section_name="Base stats"),
                         playable(old, hk) and playable(new, hk))
        if not playable(old, hk):
            changes.append(_event(dict(base, section="hero", section_name="Hero"),
                                  "added", "New hero"))
            continue
        if not playable(new, hk):
            changes.append(_event(dict(base, section="hero", section_name="Hero"),
                                  "removed", "Hero removed"))
            continue
        changes.extend(_value_changes(dict(base, section="base", section_name="Base stats"),
                                      oh["values"], nh["values"], labels))
        seen = set()
        for slot in HERO_SLOTS:
            for ab in (nh["slots"].get(slot), oh["slots"].get(slot)):
                if not ab or ab in seen:
                    continue
                if len([o for o in owners.get(ab, {}) if o in hero_keys]) != 1:
                    continue
                seen.add(ab)
                oa, na = old["abilities"].get(ab), new["abilities"].get(ab)
                ent = na or oa
                if not ent:
                    continue
                sname = _section_name(ent["kind"]) or ent["name"]
                sbase = dict(base, section=ab, section_name=sname)
                done[ab] = sbase
                in_old = ab in oh["slots"].values() and oa is not None
                in_new = ab in nh["slots"].values() and na is not None
                if in_new and not in_old:
                    changes.append(_event(sbase, "added", "New ability"))
                elif in_old and not in_new:
                    changes.append(_event(sbase, "removed", "Ability removed"))
                else:
                    changes.extend(_value_changes(sbase, oa["values"], na["values"], labels))

    shared = sorted(ab for ab, hs in owners.items()
                    if len([h for h in hs if h in hero_keys]) > 1)
    for ab in shared:
        oa, na = old["abilities"].get(ab), new["abilities"].get(ab)
        if not oa or not na:
            continue
        base = {"group": "general", "entity": "all_heroes", "entity_name": "All heroes",
                "section": ab, "section_name": na["name"]}
        done[ab] = base
        changes.extend(_value_changes(base, oa["values"], na["values"], labels))

    def in_shop(snap, key):
        it = snap["items"].get(key)
        return bool(it and not it["disabled"] and it["name"] != key)

    for ik in sorted(set(old["items"]) | set(new["items"])):
        oi, ni = old["items"].get(ik), new["items"].get(ik)
        was, now = in_shop(old, ik), in_shop(new, ik)
        if not was and not now:
            continue
        ent = ni or oi
        base = {"group": "items", "entity": ik, "entity_name": ent["name"],
                "section": SLOT_NAMES.get(ent["slot"], "Other").lower(),
                "section_name": SLOT_NAMES.get(ent["slot"], "Other"),
                "item_tier": tier_number((ni or oi)["tier"])}
        done[ik] = base
        if now and not was:
            changes.append(_event(base, "added", "Added to the shop"))
        elif was and not now:
            changes.append(_event(base, "removed", "Removed from the shop"))
        else:
            changes.extend(_value_changes(base, oi["values"], ni["values"], labels))

    gbase = {"group": "general", "entity": "game", "entity_name": "Game",
             "section": "game", "section_name": "Economy and objectives"}
    for ch in _value_changes(gbase, _general_keys(old), _general_keys(new), labels):
        changes.append(ch)
    for ch in changes:
        ch["layer"] = "mechanic" if ch.get("technical") else "value"

    # Everything below was added in December 2026. It comes after the rows above so their ids
    # stay as published.
    extra = []
    extra += _corrupted_changes(old.get("corrupted", {}), new.get("corrupted", {}))
    extra += _other_abilities(old, new, hero_keys, done, labels)
    extra += _structural(old, new, hero_keys, hero_base, done)
    changes += extra

    for ch in changes:
        ch["text"] = describe(ch)
    _assign_ids(changes)
    changes, _ = present.finish(changes)
    used = {ch["id"] for ch in changes if ch.get("id")}
    for ch in changes:
        if not ch.get("id"):  # cluster rows
            base = f"{slug(ch['entity_name'])}-{slug(ch['stat'].split(':', 1)[1])}"[:90]
            cid, n = base, 2
            while cid in used:
                cid, n = f"{base}-{n}", n + 1
            used.add(cid)
            ch["id"] = cid
        ch["text"] = describe(ch)
    return changes


# ---------------------------------------------------------------- corrupted item downsides

CORRUPT_STATS = {
    "ETechCooldown": ("Ability cooldown reduction", "%"),
    "ETechRange": ("Ability range", "%"),
    "ETechRadius": ("Ability radius", "%"),
    "EStamina": ("Stamina", ""),
    "EStaminaRegenPercent": ("Stamina regen", "%"),
    "EMaxMoveSpeed": ("Move speed", "m/s"),
    "EFireRate": ("Fire rate", "%"),
    "ETechDuration": ("Ability duration", "%"),
    "ETechPower": ("Spirit power", ""),
    "EBaseWeaponDamageIncrease": ("Weapon damage", "%"),
    "EMaxHealth": ("Max health", ""),
    "EBulletArmorDamageReduction": ("Bullet resist", "%"),
    "ETechArmorDamageReduction": ("Spirit resist", "%"),
}


def _corrupted_changes(old, new):
    """Rows for `m_vecCorruptedPenaltyDefs`: one per downside, effect and item tier."""
    out = []
    metas = {}
    for vals in (old, new):
        for k, v in vals.items():
            if k.endswith(":meta"):
                metas[k[:-5]] = v
    for key in sorted(set(old) | set(new)):
        if key.endswith(":meta"):
            continue
        o, n = old.get(key), new.get(key)
        if o == n:
            continue
        parts = key.split(":")
        name = parts[1]
        base = {"group": "general", "entity": "corrupted_items", "entity_name": "Corrupted items",
                "section": f"corrupt-{slug(name)}",
                "section_name": f"Downside: {humanize(name).lower()}"}
        if parts[2] == "weight":
            label, unit, tier, dirn = "Roll weight (chance to get this downside)", "", None, None
        else:
            display = (metas.get(":".join(parts[:3])) or "").split("|")[0]
            label, unit = CORRUPT_STATS.get(display, (humanize(parts[2]), ""))
            tier = int(parts[3])
            label = f"{label}, tier {tier} items"
            dirn = None
            if _num(o) and _num(n) and o <= 0 and n <= 0:
                dirn = "buff" if n > o else "nerf"  # a smaller downside is better for the owner
        ch = dict(base)
        ch.update({"technical": False, "stat": key, "label": label, "tier": None,
                   "kind": "changed", "old": o, "new": n, "unit": unit, "direction": dirn,
                   "layer": "value"})
        out.append(ch)
    return out


def _num(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


# ---------------------------------------------------------------- abilities no hero row covers

def _binders(snap_pair, hero_keys):
    """ability -> set of heroes binding it in any slot, in either build."""
    play, dev = {}, {}
    for snap in snap_pair:
        for hk, h in snap["heroes"].items():
            for ab in h["slots"].values():
                (play if hk in hero_keys else dev).setdefault(ab, set()).add(hk)
    return play, dev


def _ability_home(ab, ent, play, dev, heroes):
    """Where a row about an ability no earlier pass covered belongs."""
    sname = _section_name(ent["kind"]) or ent["name"]
    owners = sorted(play.get(ab, ()))
    if len(owners) == 1:
        h = heroes.get(owners[0])
        return {"group": "heroes", "entity": owners[0], "entity_name": h["name"],
                "section": ab, "section_name": sname}
    if len(owners) > 1:
        return {"group": "general", "entity": "all_heroes", "entity_name": "All heroes",
                "section": ab, "section_name": ent["name"]}
    if dev.get(ab):
        return {"group": "general", "entity": "in_development",
                "entity_name": "Heroes in development", "section": ab, "section_name": ent["name"]}
    return {"group": "general", "entity": "other_abilities", "entity_name": "Other abilities",
            "section": ab, "section_name": ent["name"]}


def _other_abilities(old, new, hero_keys, done, labels):
    out = []
    play, dev = _binders((old, new), hero_keys)
    heroes = dict(old["heroes"])
    heroes.update(new["heroes"])
    for ab in sorted(set(old["abilities"]) | set(new["abilities"])):
        if ab in done:
            continue
        oa, na = old["abilities"].get(ab), new["abilities"].get(ab)
        base = _ability_home(ab, na or oa, play, dev, heroes)
        done[ab] = base
        if oa and na:
            out.extend(_value_changes(base, oa["values"], na["values"], labels))
        elif na:
            out.append(_event(base, "added", "New ability"))
        else:
            out.append(_event(base, "removed", "Ability removed"))
    for ik in sorted(set(old["items"]) | set(new["items"])):
        if ik in done:
            continue
        oi, ni = old["items"].get(ik), new["items"].get(ik)
        base = {"group": "general", "entity": "items_not_in_shop",
                "entity_name": "Items not in the shop", "section": ik,
                "section_name": (ni or oi)["name"]}
        done[ik] = base
        if oi and ni:
            out.extend(_value_changes(base, oi["values"], ni["values"], labels))
        elif ni:
            out.append(_event(base, "added", "New item (not in the shop)"))
        else:
            out.append(_event(base, "removed", "Item removed"))
    for ch in out:
        ch.setdefault("layer", "mechanic" if ch.get("technical") else "value")
        if ch["kind"] in ("added", "removed"):
            ch["layer"] = "mechanic"
    return out


# ---------------------------------------------------------------- structural rows

HERO_COVERED = {"m_mapStartingStats", "m_mapStandardLevelUpUpgrades", "m_eHeroDevelopmentState",
                "m_bPlayerSelectable", "m_bDisabled", "m_bInDevelopment"}
ABILITY_COVERED = set(gamedata.FLAG_FIELDS) | set(gamedata.ITEM_FIELDS)
PROPERTY_UPGRADE_COVERED = {"m_strBonus", "m_strPropertyName", "m_eUpgradeType"}
MAX_STRUCT_ROWS = 60  # per entity and section; the rest is counted in one row
FILE_KIND = {"npc_units": "NPC", "misc": "map object", "modifiers": "modifier"}


def _hero_covered(path, old, new):
    head = path[0] if path else None
    if head in HERO_COVERED:
        return True
    if head == "m_mapScalingStats" and len(path) >= 3 and path[2] == "flScale":
        return True
    if head == "m_mapBoundAbilities" and len(path) == 2 and path[1] in HERO_SLOTS:
        return True  # reported as "New ability" or "Ability removed"
    return False


def _ability_covered(path, old, new):
    if not path:
        return False
    head = path[0]
    if head in ABILITY_COVERED:
        return True
    if head == "m_mapAbilityProperties" and len(path) == 2 and (old is None or new is None):
        return True  # a property added or removed is a value row already
    if head == "m_mapAbilityProperties" and len(path) >= 3:
        prop = path[1]
        if path[2] == "m_strValue":
            return True
        if path[2] == "m_subclassScaleFunction" and len(path) >= 4 and path[3] in (
                "m_flStatScale", "m_eSpecificStatScaleType"):
            return True
        if prop in SKIP_PROPS:
            return True  # internal properties, left out on purpose (see SKIP_PROPS)
    if head == "m_vecAbilityUpgrades" and len(path) >= 5 and path[2] == "m_vecPropertyUpgrades":
        return path[4] in PROPERTY_UPGRADE_COVERED
    if head in ("m_mapWeaponInfos", "m_WeaponInfo"):
        field = path[2] if head == "m_mapWeaponInfos" and len(path) >= 3 else (
            path[1] if head == "m_WeaponInfo" and len(path) >= 2 else None)
        if field in gamedata.WEAPON_FIELDS:
            return True
    return False


def _generic_covered(path, old, new):
    if not path:
        return False
    head = path[0]
    if head in gamedata.GENERAL_PATHS:
        return all(v is None or isinstance(gamedata.number(v), (int, float, bool))
                   for v in (old, new) if not isinstance(v, (dict, list)))
    if head == "m_vecCorruptedPenaltyDefs":
        return "m_strBonusPerTier" in path or path[-1] == "m_flRollWeight" or (
            len(path) >= 4 and path[2] == "m_vecEffects" and path[-1] == "m_strBonusPerTier")
    return False


def _struct_rows(base, found):
    rows = []
    for c in found:
        lay = structdiff.layer(c)
        label = structdiff.path_label(c.path)
        block = isinstance(c.new if c.op == "added" else c.old, dict) and c.op != "changed"
        ch = dict(base)
        if block and structdiff.block_name(c.new if c.op == "added" else c.old) is None:
            value = structdiff.summarise(c.new if c.op == "added" else c.old)
            ch.update({"kind": "changed", "label": label,
                       "old": value if c.op == "removed" else None,
                       "new": value if c.op == "added" else None})
        elif block:
            value = c.new if c.op == "added" else c.old
            name = structdiff.summarise(value)
            cls = str(value.get("_class") or "")
            noun = "modifier" if cls.startswith("modifier") else "block"
            where = structdiff.path_label(c.path[:-1]) if c.path[-1].startswith("[") else label
            text = (f"New {noun}: {name}" if c.op == "added" else f"Removed {noun}: {name}")
            if where and where.lower() != str(name).lower():
                text += f" ({where.lower()})"
            ch.update({"kind": c.op, "label": text, "old": None, "new": None})
        elif c.op != "changed" and c.path[-1].startswith("[=") and isinstance(
                c.new if c.op == "added" else c.old, str):
            # one name added to or removed from a list of names
            value = c.new if c.op == "added" else c.old
            ch.update({"kind": c.op, "old": None, "new": None,
                       "label": f"{structdiff.path_label(c.path[:-1])}: {value}"})
        else:
            ch.update({"kind": "changed", "label": label,
                       "old": _plain(c.old), "new": _plain(c.new)})
        stat = "struct:" + "/".join(str(p) for p in c.path)
        ch.update({"technical": False, "stat": stat[:300], "tier": None, "unit": "",
                   "direction": None, "layer": lay})
        rows.append(ch)
    rows.sort(key=lambda r: (r["layer"] != "mechanic", r["stat"]))
    rows = _collapse(base, rows)
    out, extra = [], {}
    for r in rows:
        key = r["layer"]
        if sum(1 for x in out if x["layer"] == key) < MAX_STRUCT_ROWS:
            out.append(r)
        else:
            extra[key] = extra.get(key, 0) + 1
    for key, n in sorted(extra.items()):
        ch = dict(base)
        ch.update({"kind": "changed", "label": f"{n} more {key} changes in this block (see the game files)",
                   "old": None, "new": None, "technical": False, "stat": f"struct:more-{key}",
                   "tier": None, "unit": "", "direction": None, "layer": key})
        out.append(ch)
    return out


COLLAPSE_OVER = 25  # rows under one top-level key; more become one counted row
COLLAPSE_INTERNAL_OVER = 5  # the same for keys with only internal rows


def _collapse(base, rows):
    """Big tables (draft pools, popularity data) become one row with a count each."""
    heads = {}
    for r in rows:
        head = r["stat"][len("struct:"):].split("/", 1)[0]
        heads.setdefault(head, []).append(r)
    out = []
    for r in rows:
        head = r["stat"][len("struct:"):].split("/", 1)[0]
        group = heads[head]
        limit = COLLAPSE_INTERNAL_OVER if all(g["layer"] == "internal" for g in group) \
            else COLLAPSE_OVER
        if len(group) <= limit:
            out.append(r)
        elif group[0] is r:
            n = len(group)
            added = sum(1 for g in group if g["kind"] == "added")
            removed = sum(1 for g in group if g["kind"] == "removed")
            layers = {g["layer"] for g in group}
            ch = dict(base)
            extra = ", ".join(x for x in (f"{added} added" if added else "",
                                          f"{removed} removed" if removed else "") if x)
            ch.update({"kind": "changed", "old": None, "new": None, "count": n,
                       "label": f"{structdiff.path_label((head,))}: {n} values changed"
                                + (f" ({extra})" if extra else ""),
                       "technical": False, "stat": f"struct:{head}/*", "tier": None,
                       "unit": "", "direction": None,
                       "layer": "mechanic" if "mechanic" in layers else "internal"})
            out.append(ch)
    return out


def _plain(v):
    v = structdiff.summarise(v)
    if isinstance(v, (int, float)) and not isinstance(v, bool):
        return gamedata.number(v)
    if isinstance(v, str):
        n = gamedata.number(v)
        return n if isinstance(n, (int, float)) and not isinstance(n, bool) else v
    return v


def _top(tree):
    return {k: v for k, v in (tree or {}).items() if k not in structdiff.META_KEYS}


def _structural(old, new, hero_keys, hero_base, done):
    """Rows for everything in the tracked files the semantic passes above do not read."""
    ot, nt = old.get("trees") or {}, new.get("trees") or {}
    if not ot or not nt:
        return []
    out = []

    # heroes.vdata
    oh, nh = _top(ot.get("heroes")), _top(nt.get("heroes"))
    for key in sorted(set(oh) | set(nh)):
        o, n = oh.get(key), nh.get(key)
        if o == n:
            continue
        if key in hero_base:
            base, both = hero_base[key]
            if not both:
                continue  # reported as a new or removed hero
            out += _struct_rows(base, structdiff.diff(o, n, covered=_hero_covered))
            continue
        h = new["heroes"].get(key) or old["heroes"].get(key)
        name = h["name"] if h else structdiff.humanize_name(key).capitalize()
        suffix = " (in development)" if key.startswith("hero_") and key != "hero_base" else ""
        if key == "hero_base":
            name = "Hero template (all heroes inherit it)"
        base = {"group": "general", "entity": key, "entity_name": name + suffix,
                "section": "base", "section_name": ""}
        out += _entity_rows(base, o, n)

    # abilities.vdata
    oa, na = _top(ot.get("abilities")), _top(nt.get("abilities"))
    for key in sorted(set(oa) | set(na)):
        o, n = oa.get(key), na.get(key)
        if o == n or o is None or n is None:
            continue  # whole entries added or removed are rows already (see _other_abilities)
        base = done.get(key)
        if base is None:
            base = {"group": "general", "entity": "other_abilities",
                    "entity_name": "Other abilities", "section": key,
                    "section_name": structdiff.humanize_name(key)}
        out += _struct_rows(base, structdiff.diff(o, n, covered=_ability_covered))

    # generic_data.vdata
    og, ng = _top(ot.get("generic")), _top(nt.get("generic"))
    gbase = {"group": "general", "entity": "game", "entity_name": "Game",
             "section": "game", "section_name": "Economy and objectives"}
    out += _struct_rows(gbase, structdiff.diff(og, ng, covered=_generic_covered))

    # npc_units, misc, modifiers: one entity per top-level entry
    for fkey, kind in FILE_KIND.items():
        if fkey not in ot or fkey not in nt:
            continue
        of, nf = _top(ot[fkey]), _top(nt[fkey])
        for key in sorted(set(of) | set(nf)):
            o, n = of.get(key), nf.get(key)
            if o == n:
                continue
            name = new.get("names", {}).get(key) or old.get("names", {}).get(key) or \
                structdiff.humanize_name(key).capitalize()
            base = {"group": "general", "entity": f"{fkey}-{key}",
                    "entity_name": f"{name} ({kind})", "section": "base", "section_name": ""}
            out += _entity_rows(base, o, n)
    return out


def _entity_rows(base, o, n):
    """Rows for one top-level entry; a whole entry added or removed is one row."""
    if o is None or n is None:
        value = n if o is None else o
        whole = structdiff.Change((base["entity"],), "added" if o is None else "removed", o, n)
        ch = dict(base)
        ch.update({"kind": whole.op, "label": "New entry" if o is None else "Entry removed",
                   "old": None, "new": None, "technical": False, "stat": "struct:entry",
                   "tier": None, "unit": "", "direction": None,
                   "layer": structdiff.layer(whole)})
        return [ch]
    return _struct_rows(base, structdiff.diff(o, n))


def _general_keys(snap):
    return {f"general:{k}": v for k, v in snap.get("general", {}).items()}


_IDX = re.compile(r"\[(\d+)\]")


def general_label(path):
    m = re.match(r"general:m_nItemPricePerTier\[(\d+)\]$", path)
    if m:
        return f"Item cost, tier {m.group(1)}"
    m = re.match(r"general:m_fl(Hero|Trooper)KillGoldShareFrac\[(\d+)\]$", path)
    if m:
        who = "hero kill" if m.group(1) == "Hero" else "trooper kill"
        return f"Soul share on {who}, {int(m.group(2)) + 1} players"
    m = re.match(r"general:m_BreakableSpawnTimeDesc\[(\d+)\]\.(\w+)$", path)
    if m:
        return f"Breakable crates, wave {int(m.group(1)) + 1}: {humanize(m.group(2)).lower()}"
    rest = path.split(":", 1)[1]
    parts = [humanize(_IDX.sub("", p)) for p in rest.split(".")]
    for i, p in enumerate(_IDX.findall(rest)):
        parts[-1] += f" {int(p) + 1}"
    group = parts[0].replace(" params", "")
    return f"{group}: {' '.join(parts[1:]).lower()}" if len(parts) > 1 else group


def describe(ch):
    """One plain sentence, for feeds, notes matching and search."""
    where = ch["entity_name"]
    if ch["group"] == "heroes" and ch["section"] not in ("base", "hero"):
        where = f"{where}, {ch['section_name']}"
    elif ch["group"] == "general" and ch["entity"] == "all_heroes":
        where = f"All heroes, {ch['section_name']}"
    if ch["kind"] in ("added", "removed"):
        return f"{where}: {ch['label']}"
    label = ch["label"]
    if ch.get("is_bonus"):
        # An upgrade's own bonus, not the ability's value (see present.py).
        t = f"{where} T{ch['tier']} upgrade"
        od, nd = ch.get("old_display"), ch.get("new_display")
        if ch.get("upgrade_type") not in ("EAddToBase", "EAddToScale", "EMultiplyBase",
                                          "EMultiplyScale"):
            return (f"{t} value ({label}): {fmt(ch['old'], ch['unit'])} to "
                    f"{fmt(ch['new'], ch['unit'])}")
        if ch.get("old") is None:
            return f"{t} now changes {label} by {nd}"
        if ch.get("new") is None:
            return f"{t} no longer changes {label} (was {od})"
        return f"{t}: {od} {label} to {nd} {label}"
    if ch["tier"]:
        label = f"{label} (upgrade {ch['tier']})"
    return f"{where}: {label} {fmt(ch['old'], ch['unit'])} to {fmt(ch['new'], ch['unit'])}"


def _assign_ids(changes):
    used = set()
    for ch in changes:
        if ch["stat"].startswith("general:"):
            ch["label"] = general_label(ch["stat"])
        parts = [slug(ch["entity_name"])]
        if ch["section"] not in ("base", "hero", "game") and ch["group"] != "items":
            parts.append(slug(ch["section_name"]))
        stat = ch["stat"].split(":", 1)[-1]
        parts.append(slug(stat))
        base = "-".join(parts)[:90].strip("-")
        cid = base
        n = 2
        while cid in used:
            cid = f"{base}-{n}"
            n += 1
        used.add(cid)
        ch["id"] = cid


LAYER_ORDER = {"value": 0, "mechanic": 1, "internal": 2}


def sort_key(ch):
    order = {"heroes": 0, "items": 1, "general": 2}
    return (order.get(ch["group"], 9), ch["entity_name"].lower(), ch["entity"], ch["section"],
            LAYER_ORDER.get(ch.get("layer"), 0), ch["tier"] or 0, ch["label"].lower(),
            ch["stat"])
