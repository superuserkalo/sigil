"""Make change rows read the way a player knows the game (applied at the end of diff.compare).

- Game-wide values get hand-written labels (GAME_LABELS); a row whose label is still the file's
  own key path is marked `raw_label: true`, so the optional AI step can offer a plain one.
- Values the game shows differently than it stores are converted: stamina regen per second is
  the stamina cooldown Valve writes about (its reciprocal); soul share fractions and the weapon
  fractions in PERCENT_FRACTIONS are percent.
- Rows of entities that are not a hero or an item (the game, NPCs, objectives, map objects)
  get no better or worse direction: there is no single player it is better or worse for. They
  get a neutral `trend` ("up" or "down") instead.
- Upgrade rows (T1 to T3) carry `is_bonus: true` and values as the game shows them, with sign
  and unit ("+50", "-8s"), and a sentence that cannot be read as the ability's own value.
- Sibling values added or removed together under one game-wide block become one cluster row
  with the raw rows as `children`.
"""

import math
import re

# Entities whose rows are about the player of a hero or an item.
PLAYER_ENTITIES = {"all_heroes", "corrupted_items", "in_development", "other_abilities",
                   "items_not_in_shop"}

# Game-wide blocks, as a player names them.
BLOCK_NAMES = {
    "m_RejuvParams": "Rejuvenator",
    "m_ObjectiveParams": "Objectives",
    "m_IdolParams": "Soul Urn",
    "m_KothParams": "Unstable Rift",
    "m_StreetBrawl": "Street Brawl",
    "m_LaneInfo": "Lanes",
    "m_BreakableSpawnTimeDesc": "Breakable crates",
    "m_BreakablePowerupLootParams": "Breakable crate drops",
    "m_flLanePhaseGoldShareFrac": "Soul share in the lane phase",
    "m_flPostLanePhaseGoldShareFrac": "Soul share after the lane phase",
    "m_flTrooperKillGoldShareFrac": "Soul share on trooper kills",
    "m_flHeroKillGoldShareFrac": "Soul share on hero kills",
    "m_nItemPricePerTier": "Item cost",
    "m_TeleporterParams": "Teleporters",
}

# general:<path> with list indexes written as [*]; {n} is the index plus one.
# (label, unit). Wording stays close to the field where its exact effect is not certain.
GAME_LABELS = {
    "m_RejuvParams.m_flRejuvinatorDropDuration": ("Rejuvenator drop time", "s"),
    "m_RejuvParams.m_flRejuvinatorDropDurationLeading":
        ("Rejuvenator drop time when the killing team is ahead", "s"),
    "m_RejuvParams.m_flRejuvinatorDropDurationTrailing":
        ("Rejuvenator drop time when the killing team is behind", "s"),
    "m_RejuvParams.m_vecRejuvinatorDropStingers[*].m_flDropDuration":
        ("Rejuvenator drop time, step {n}", "s"),
    "m_RejuvParams.m_flRejuvinatorBuffDuration": ("Rejuvenator buff duration", "s"),
    "m_RejuvParams.m_flRejuvinatorRebirthDuration[*]": ("Rejuvenator rebirth time, {n}", "s"),
    "m_RejuvParams.m_PlayerRespawnMult[*]": ("Rejuvenator: player respawn time multiplier, {n}", "x"),
    "m_RejuvParams.m_TrooperHealthMult[*]": ("Rejuvenator: trooper health multiplier, {n}", "x"),
    "m_RejuvParams.m_nRejuvinatorBreakGold": ("Souls for breaking a Rejuvenator crystal", ""),
    "m_RejuvParams.m_nRejuvinatorBreakGoldPerMinute":
        ("Souls for breaking a Rejuvenator crystal, per match minute", ""),
    "m_RejuvParams.m_nRejuvinatorDropCount": ("Rejuvenator crystals dropped", ""),
    "m_RejuvParams.m_flRejuvinatorDropHeight": ("Rejuvenator crystal drop height", ""),
    "m_RejuvParams.m_flRejuvinatorDropSpreadRadius": ("Rejuvenator crystal spread", ""),
    "m_RejuvParams.m_flRejuvinatorDropWallClearance": ("Rejuvenator crystal wall clearance", ""),
    "m_RejuvParams.m_flRejuvinatorExpirationWarningTiming":
        ("Rejuvenator expiry warning, seconds before", "s"),
    "m_ObjectiveParams.m_nTier1GoldKill": ("Souls for killing a Guardian", ""),
    "m_ObjectiveParams.m_nTier1GoldOrbs": ("Soul orbs from a Guardian", ""),
    "m_ObjectiveParams.m_nTier2GoldKill": ("Souls for killing a Walker", ""),
    "m_ObjectiveParams.m_nTier2GoldOrbs": ("Soul orbs from a Walker", ""),
    "m_ObjectiveParams.m_nBaseGuardiansGoldKill": ("Souls for killing a Base Guardian", ""),
    "m_ObjectiveParams.m_nBaseGuardiansGoldOrbs": ("Soul orbs from a Base Guardian", ""),
    "m_ObjectiveParams.m_nShrinesGoldKill": ("Souls for destroying a Shrine", ""),
    "m_ObjectiveParams.m_nShrinesGoldOrbs": ("Soul orbs from a Shrine", ""),
    "m_ObjectiveParams.m_nPatronPhase1GoldKill": ("Souls for the Patron's first phase", ""),
    "m_ObjectiveParams.m_nPatronPhase1GoldOrbs": ("Soul orbs from the Patron's first phase", ""),
    "m_ObjectiveParams.m_GoldPerOrb": ("Souls per objective soul orb", ""),
    "m_ObjectiveParams.m_NearPlayerSplitPct": ("Objective souls shared with nearby players", "%"),
    "m_ObjectiveParams.m_flTrooperObjectiveDamageBonusStartTime":
        ("Trooper bonus damage to objectives starts at (match time)", "s"),
    "m_ObjectiveParams.m_flTrooperObjectiveDamageBonusEndTime":
        ("Trooper bonus damage to objectives is full at (match time)", "s"),
    "m_ObjectiveParams.m_flTrooperObjectiveDamageBonusMaxPct":
        ("Trooper bonus damage to objectives, maximum", "%"),
    "m_BreakableSpawnTimeDesc[*].m_flInitialSpawnTime":
        ("Breakable crates, group {n}: first spawn (match time)", "s"),
    "m_BreakableSpawnTimeDesc[*].m_flRespawnInterval": ("Breakable crates, group {n}: respawn time", "s"),
}

_IDX = re.compile(r"\[(\d+)\]")

# Weapon fields stored as fractions that the game and the notes give in percent.
PERCENT_FRACTIONS = {"m_flShootMoveSpeedPercent", "m_flZoomMoveSpeedPercent",
                     "m_flDamageFalloffStartScale", "m_flDamageFalloffEndScale"}


def game_label(stat):
    """(label, unit) from GAME_LABELS for a general:<path> stat, else None."""
    if not stat.startswith("general:"):
        return None
    path = stat.split(":", 1)[1]
    idx = _IDX.findall(path)
    entry = GAME_LABELS.get(_IDX.sub("[*]", path))
    if not entry:
        return None
    label, unit = entry
    return label.replace("{n}", str(int(idx[-1]) + 1) if idx else ""), unit


def block_of(stat):
    """The top-level key of a game-wide row: general:m_RejuvParams.x and struct:m_X/... ."""
    if stat.startswith("general:"):
        return re.split(r"[.\[]", stat.split(":", 1)[1])[0]
    if stat.startswith("struct:"):
        return stat.split(":", 1)[1].split("/")[0]
    return None


def _num(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def _round(v, digits=3):
    v = round(v, digits)
    return int(v) if v == int(v) else v


# ---------------------------------------------------------------- upgrades

def bonus_text(value, unit, utype):
    """An upgrade value as the game shows it: "+50", "-8s", "x1.25"."""
    if not _num(value):
        return None
    from diff import fmt  # noqa: PLC0415 (diff imports this module)
    text = fmt(value, unit if unit in ("%", "s", "m") else "")
    if utype in (None, "EAddToBase", "EAddToScale"):
        return text if text.startswith("-") else f"+{text}"
    if utype in ("EMultiplyBase", "EMultiplyScale"):
        return f"x{text}"
    return text


def upgrade_fields(ch):
    parts = ch["stat"].split(":")
    utype = parts[3] if len(parts) > 3 else None
    known = utype in (None, "EAddToBase", "EAddToScale", "EMultiplyBase", "EMultiplyScale")
    ch["is_bonus"] = True
    ch["upgrade_type"] = utype or "EAddToBase"
    if known:
        ch["old_display"] = bonus_text(ch.get("old"), ch.get("unit"), utype)
        ch["new_display"] = bonus_text(ch.get("new"), ch.get("unit"), utype)


# ---------------------------------------------------------------- clusters

CLUSTER_MIN = 3


def clusters(changes):
    """Replace 3 or more sibling game-wide rows added or removed together under one block
    with one row; the raw rows go in its `children`."""
    groups = {}
    for ch in changes:
        if ch["group"] != "general" or ch["entity"] in PLAYER_ENTITIES:
            continue
        if ch.get("layer") == "internal" or ch["kind"] != "changed":
            continue
        if (ch.get("old") is None) == (ch.get("new") is None):
            continue
        op = "added" if ch.get("old") is None else "removed"
        block = block_of(ch["stat"])
        if block:
            groups.setdefault((ch["entity"], ch["section"], block, op), []).append(ch)
    out_ids, made = set(), []
    for (entity, section, block, op), rows in sorted(groups.items()):
        if len(rows) < CLUSTER_MIN:
            continue
        first = rows[0]
        name = BLOCK_NAMES.get(block)
        label = f"{name or _humanize(block)}: {len(rows)} values {op}"
        row = {k: first[k] for k in ("group", "entity", "entity_name", "section",
                                     "section_name")}
        row.update({
            "stat": f"cluster:{block}:{op}", "label": label, "tier": None, "kind": op,
            "old": None, "new": None, "unit": "", "direction": None, "technical": False,
            "layer": "value", "count": len(rows),
            "children": [{k: r.get(k) for k in ("id", "stat", "label", "old", "new", "unit")}
                         for r in rows],
        })
        row["raw_label"] = True  # a count, not a name: the AI step may offer a plain one
        row["_at"] = min(changes.index(r) for r in rows)
        out_ids |= {id(r) for r in rows}
        made.append(row)
    if not made:
        return changes, 0
    kept = []
    for i, ch in enumerate(changes):
        for row in made:
            if row["_at"] == i:
                kept.append(row)
        if id(ch) not in out_ids:
            kept.append(ch)
    for row in made:
        del row["_at"]
    return kept, len(made)


def _humanize(key):
    from diff import humanize  # noqa: PLC0415
    return humanize(key)


# ---------------------------------------------------------------- the pass

def finish(changes):
    """Apply the rules above to the rows of one comparison. Returns (rows, clusters made)."""
    for ch in changes:
        stat = ch["stat"]
        if stat.startswith("general:"):
            hit = game_label(stat)
            if hit:
                ch["label"], unit = hit
                if unit and not ch.get("unit"):
                    ch["unit"] = unit
            elif not re.match(r"general:m_(nItemPricePerTier|fl(Hero|Trooper)KillGoldShareFrac|"
                              r"BreakableSpawnTimeDesc)\[", stat):
                ch["raw_label"] = True
            if re.match(r"general:m_fl(Hero|Trooper)KillGoldShareFrac\[", stat):
                for k in ("old", "new"):
                    if _num(ch.get(k)):
                        ch[k] = _round(ch[k] * 100, 2)
                ch["unit"] = "%"
        elif stat.startswith("struct:"):
            ch["raw_label"] = True
            block = block_of(stat)
            if ch["group"] == "general" and block in BLOCK_NAMES and ch["entity"] == "game":
                head = _humanize(block)
                if ch["label"].startswith(head):
                    ch["label"] = BLOCK_NAMES[block] + ch["label"][len(head):]
        elif stat == "stat:EStaminaRegenPerSecond":
            # Valve writes about the stamina cooldown (seconds per stamina point), the reciprocal
            ch["label"], ch["unit"] = "Stamina cooldown", "s"
            for k in ("old", "new"):
                if _num(ch.get(k)) and ch[k]:
                    ch[k] = _round(1 / ch[k], 3)
            from diff import direction  # noqa: PLC0415
            ch["direction"] = direction(ch["label"], ch.get("old"), ch.get("new"))
        elif stat.split(":")[-1] in PERCENT_FRACTIONS and stat.startswith("weapon:"):
            # stored as a fraction (0.75), shown in game and in notes as a percentage (75%)
            for k in ("old", "new"):
                if _num(ch.get(k)):
                    ch[k] = _round(ch[k] * 100, 2)
            ch["unit"] = "%"
        elif stat.startswith("upgrade:"):
            upgrade_fields(ch)
        elif re.match(r"^(stat|level|scaling):", stat):
            from diff import HERO_STATS, LEVEL_STATS  # noqa: PLC0415
            known = HERO_STATS if not stat.startswith("level:") else LEVEL_STATS
            if stat.split(":")[1] not in known:
                ch["raw_label"] = True  # a humanised enum name: the AI step may offer a plain one
        if ch["group"] == "general" and ch["entity"] not in PLAYER_ENTITIES:
            ch["direction"] = None
            o, n = ch.get("old"), ch.get("new")
            if _num(o) and _num(n) and o != n:
                ch["trend"] = "up" if n > o else "down"
    return clusters(changes)
