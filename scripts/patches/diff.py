"""Compare two snapshots (see gamedata.py) and describe each change in plain words.

Every change is a dict with stable keys; `compare` returns them in a stable order so the same
two builds always give the same output.
"""

import re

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


def direction(label, old, new):
    """'up' is better for the owner, 'down' is worse; None when the stat is ambiguous."""
    if not isinstance(old, (int, float)) or not isinstance(new, (int, float)):
        return None
    if isinstance(old, bool) or isinstance(new, bool) or old == new:
        return None
    lower = bool(_LOWER_BETTER.search(label))
    higher = bool(_HIGHER_BETTER.search(label))
    if lower == higher:
        return None
    if _AMBIGUOUS.search(label) and not re.search(r"cooldown reduction", label, re.I):
        return None
    # A sign flip (for example a bonus becoming a penalty) is never read as a direction.
    if old != 0 and new != 0 and (old > 0) != (new > 0):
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

    for hk in hero_keys:
        oh, nh = old["heroes"].get(hk), new["heroes"].get(hk)
        name = (nh or oh)["name"]
        base = {"group": "heroes", "entity": hk, "entity_name": name}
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
        ch["text"] = describe(ch)
    _assign_ids(changes)
    return changes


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
    if ch["tier"]:
        label = f"{label} (upgrade {ch['tier']})"
    return f"{where}: {label} {fmt(ch['old'], ch['unit'])} to {fmt(ch['new'], ch['unit'])}"


def _assign_ids(changes):
    used = set()
    for ch in changes:
        if ch["stat"].startswith("general:"):
            ch["label"] = general_label(ch["stat"])
            ch["text"] = f"{ch['entity_name']}: {ch['label']} {fmt(ch['old'])} to {fmt(ch['new'])}"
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


def sort_key(ch):
    order = {"heroes": 0, "items": 1, "general": 2}
    return (order.get(ch["group"], 9), ch["entity_name"].lower(), ch["entity"], ch["section"],
            ch["tier"] or 0, ch["label"].lower(), ch["stat"])
