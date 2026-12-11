"""Patch-level data built from the change rows, for pages that read like game patch notes:

- `global`: one line for a change many heroes got identically (base health +25 on all 44);
  the per-hero rows stay and get `folded: true`,
- `summary`: heroes buffed, nerfed, adjusted, added and removed, by the net direction of their
  own rows,
- `entities`: a stable slug and, where Sigil has one, an icon for each hero and item,
- `counts` and `kind` ("data", "files-only" or "notes-only").

Everything here is computed from the rows alone, so it is deterministic.
"""

import json
import math
import re
from collections import Counter
from pathlib import Path

HERE = Path(__file__).resolve().parent
HERO_ICONS = HERE / "hero_icons.json"
GAME_ICONS = HERE / "game_icons.json"  # abilities and items, from game_icons.py
ITEM_CATEGORY = {"Weapon": "weapon", "Vitality": "vitality", "Spirit": "spirit"}
GLOBAL_MIN = 10        # at least this many heroes
GLOBAL_SHARE = 0.5     # and at least this share of the playable roster


def slug(text):
    s = re.sub(r"[^a-z0-9]+", "-", str(text).lower()).strip("-")
    return s or "x"


def _num(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def _sig_key(ch):
    if ch.get("group") != "heroes" or ch.get("layer") != "value" or ch.get("kind") != "changed":
        return None
    if not (_num(ch.get("old")) and _num(ch.get("new"))):
        return None
    if ch["section"] == "base":
        sec = "base"
    elif ch.get("section_name") in ("Weapon", "Melee"):
        sec = ch["section_name"]
    else:
        return None  # hero abilities are not shared
    return (sec, ch["stat"], ch.get("tier") or 0)


def fold_global(changes, playable):
    """Find changes that hit many heroes identically; mark their rows folded."""
    playable = sorted(playable)
    need = max(GLOBAL_MIN, math.ceil(GLOBAL_SHARE * len(playable)))
    groups = {}
    for ch in changes:
        key = _sig_key(ch)
        if key:
            groups.setdefault(key, []).append(ch)
    out = []
    for key in sorted(groups):
        rows = groups[key]
        heroes = [r["entity"] for r in rows]
        if len(rows) < need or len(set(heroes)) != len(heroes):
            continue
        best = None
        for rank, kind in enumerate(("same", "delta", "pct")):
            sigs = Counter()
            for r in rows:
                sig = _signature(kind, r["old"], r["new"])
                if sig is not None:
                    sigs[sig] += 1
            if not sigs:
                continue
            sig, n = sorted(sigs.items(), key=lambda kv: (-kv[1], str(kv[0])))[0]
            if best is None or n > best[2]:
                best = (kind, sig, n)
        if not best or best[2] < need:
            entry = _range_entry(key, rows, playable, need)
            if entry:
                out.append(entry)
            continue
        kind, sig, n = best
        hit = sorted(r["entity"] for r in rows if _signature(kind, r["old"], r["new"]) == sig)
        sample = next(r for r in rows if r["entity"] == hit[0])
        entry = {
            "id": "global-" + slug(f"{key[0]}-{key[1].split(':', 1)[-1]}-{key[2] or ''}"),
            "label": sample["label"],
            "section_name": "Base stats" if key[0] == "base" else key[0],
            "stat": key[1],
            "unit": sample.get("unit") or "",
            "count": len(hit),
            "heroes": hit,
            "except": [h for h in playable if h not in hit],
        }
        if sample.get("tier"):
            entry["tier"] = sample["tier"]
        if kind == "same":
            entry["old"], entry["new"] = sample["old"], sample["new"]
        elif kind == "delta":
            entry["delta"] = sig
        else:
            entry["delta_pct"] = sig
        dirs = {r.get("direction") for r in rows if r["entity"] in hit}
        if len(dirs) == 1 and None not in dirs:
            entry["direction"] = dirs.pop()
        for r in rows:
            if r["entity"] in hit:
                r["folded"] = True
        out.append(entry)
    return out + break_even(changes, playable)


# A base value and its per-boon growth that moved opposite ways: the number of boons until the
# old value is back is computed here, so no page and no model has to do the arithmetic.
BREAK_EVEN = (
    ("stat:EMaxHealth", "level:MODIFIER_VALUE_BASE_HEALTH_FROM_LEVEL", "Max health", "health"),
    ("weapon:m_flBulletDamage", "level:MODIFIER_VALUE_BASE_BULLET_DAMAGE_FROM_LEVEL",
     "Bullet damage", "bullet damage"),
)


def break_even(changes, playable):
    """[{kind: "break_even", ...}]: per hero ceil(base change / per-boon change) where the two
    moved opposite ways on at least as many heroes as a global line needs."""
    playable = sorted(playable)
    need = max(GLOBAL_MIN, math.ceil(GLOBAL_SHARE * len(playable)))
    out = []
    for base_stat, boon_stat, label, word in BREAK_EVEN:
        base, boon = {}, {}
        for ch in changes:
            if ch.get("group") != "heroes" or ch.get("kind") != "changed":
                continue
            if not (_num(ch.get("old")) and _num(ch.get("new"))):
                continue
            if ch["stat"] == base_stat and (ch["section"] == "base"
                                             or ch.get("section_name") == "Weapon"):
                base[ch["entity"]] = ch["new"] - ch["old"]
            elif ch["stat"] == boon_stat:
                boon[ch["entity"]] = ch["new"] - ch["old"]
        down = {h: math.ceil(round(-base[h] / boon[h], 6)) for h in base
                if h in boon and base[h] < 0 < boon[h]}
        up = {h: math.ceil(round(base[h] / -boon[h], 6)) for h in base
              if h in boon and boon[h] < 0 < base[h]}
        hit, lower = (down, True) if len(down) >= len(up) else (up, False)
        if len(hit) < need:
            continue
        lo, hi = min(hit.values()), max(hit.values())
        span = f"boon {lo}" if lo == hi else f"boon {lo} to {hi}, depending on the hero"
        text = (f"{label} is {'lower' if lower else 'higher'} than before until about {span} "
                f"(base {word} {'down' if lower else 'up'}, {word} per boon "
                f"{'up' if lower else 'down'})")
        out.append({
            "id": "global-break-even-" + slug(label),
            "kind": "break_even",
            "label": f"{label}: boons until the old value is back",
            "section_name": "Base stats",
            "stat": base_stat,
            "boon_stat": boon_stat,
            "count": len(hit),
            "heroes": sorted(hit),
            "except": [h for h in playable if h not in hit],
            "boons": {h: hit[h] for h in sorted(hit)},
            "min": lo,
            "max": hi,
            "text": text,
        })
    return out


def _range_entry(key, rows, playable, need):
    """The same stat moved the same way on many heroes by different amounts (max health -8%
    to -9% on all 44): one line with the percentage range."""
    pct = {}
    for r in rows:
        if r["old"] == 0 or r["old"] == r["new"]:
            continue
        pct[r["entity"]] = (r["new"] - r["old"]) / abs(r["old"]) * 100
    up = sorted(h for h, v in pct.items() if v > 0)
    down = sorted(h for h, v in pct.items() if v < 0)
    hit = up if len(up) >= len(down) else down
    if len(hit) < need:
        return None
    vals = [pct[h] for h in hit]
    sample = next(r for r in rows if r["entity"] == hit[0])
    entry = {
        "id": "global-" + slug(f"{key[0]}-{key[1].split(':', 1)[-1]}-{key[2] or ''}"),
        "label": sample["label"],
        "section_name": "Base stats" if key[0] == "base" else key[0],
        "stat": key[1],
        "unit": sample.get("unit") or "",
        "count": len(hit),
        "heroes": hit,
        "except": [h for h in playable if h not in hit],
        "delta_pct_range": [_round1(min(vals)), _round1(max(vals))],
    }
    if sample.get("tier"):
        entry["tier"] = sample["tier"]
    dirs = {r.get("direction") for r in rows if r["entity"] in hit}
    if len(dirs) == 1 and None not in dirs:
        entry["direction"] = dirs.pop()
    for r in rows:
        if r["entity"] in hit:
            r["folded"] = True
    return entry


def _round1(v):
    v = round(v, 1)
    return int(v) if v == int(v) else v


def _signature(kind, old, new):
    if kind == "same":
        return (old, new)
    if kind == "delta":
        d = round(new - old, 4)
        return int(d) if d == int(d) else d
    if old == 0:
        return None
    p = round((new - old) / abs(old) * 100, 1)
    return int(p) if p == int(p) else p


def hero_summary(changes):
    """{"buffed", "nerfed", "adjusted", "added", "removed"}: hero ids.

    A hero is buffed when every one of its own rows (not folded into a global line, not
    internal) that has a direction is better, and there is at least one; nerfed the same way
    round; any other hero with rows is adjusted."""
    out = {"buffed": [], "nerfed": [], "adjusted": [], "added": [], "removed": []}
    rows = {}
    for ch in changes:
        if ch.get("group") != "heroes":
            continue
        if ch.get("section") == "hero" and ch.get("kind") in ("added", "removed"):
            out[ch["kind"]].append(ch["entity"])
            continue
        if ch.get("folded") or ch.get("layer") == "internal":
            continue
        rows.setdefault(ch["entity"], []).append(ch)
    for hero in sorted(rows):
        if hero in out["added"] or hero in out["removed"]:
            continue
        rs = rows[hero]
        buffs = sum(1 for r in rs if r.get("direction") == "buff")
        nerfs = sum(1 for r in rs if r.get("direction") == "nerf")
        if buffs and not nerfs:
            out["buffed"].append(hero)
        elif nerfs and not buffs:
            out["nerfed"].append(hero)
        else:
            out["adjusted"].append(hero)
    for k in out:
        out[k] = sorted(set(out[k]))
    return out


def load_icons(path=HERO_ICONS):
    try:
        return json.loads(Path(path).read_text())
    except (OSError, ValueError):
        return {}


def entities(changes, hero_names, global_rows=(), icons=None, game_icons=None):
    """{entity id: {"name", "slug", "group", "icon"?}} for every hero and item on the page;
    items also carry "category" (weapon, vitality, spirit) and "tier"."""
    icons = load_icons() if icons is None else icons
    game_icons = load_icons(GAME_ICONS) if game_icons is None else game_icons
    out = {}
    for ch in changes:
        if ch.get("group") in ("heroes", "items") and ch["entity"] not in out:
            out[ch["entity"]] = {"name": ch["entity_name"], "group": ch["group"]}
            if ch["group"] == "items":
                if ITEM_CATEGORY.get(ch.get("section_name")):
                    out[ch["entity"]]["category"] = ITEM_CATEGORY[ch["section_name"]]
                if ch.get("item_tier"):
                    out[ch["entity"]]["tier"] = ch["item_tier"]
    for g in global_rows:
        for hk in list(g["heroes"]) + list(g["except"]):
            if hk not in out and hk in hero_names:
                out[hk] = {"name": hero_names[hk], "group": "heroes"}
    for key, e in out.items():
        e["slug"] = slug(e["name"])
        icon = (icons if e["group"] == "heroes" else game_icons).get(key)
        if icon:
            e["icon"] = icon
    return {k: out[k] for k in sorted(out)}


def abilities(changes, slots, game_icons=None):
    """{ability key: {"name", "hero"?, "slot"?, "icon"?}} for every ability section on the page;
    slot is 1 to 4 for a hero's signature abilities."""
    game_icons = load_icons(GAME_ICONS) if game_icons is None else game_icons
    out = {}
    for ch in changes:
        sec = ch.get("section")
        if ch.get("group") == "heroes" and sec not in ("base", "hero"):
            hero = ch["entity"]
        elif ch.get("group") == "general" and ch.get("entity") in (
                "all_heroes", "in_development", "other_abilities"):
            hero = None
        else:
            continue
        if sec in out:
            continue
        e = {"name": ch.get("section_name") or sec}
        if hero:
            e["hero"] = hero
        if slots.get(sec):
            e["slot"] = slots[sec]
        if game_icons.get(sec):
            e["icon"] = game_icons[sec]
        out[sec] = e
    return {k: out[k] for k in sorted(out)}


def counts(changes):
    c = {"changes": len(changes), "buffs": 0, "nerfs": 0, "added": 0, "removed": 0,
         "in_notes": 0, "not_in_notes": 0, "unmatched": 0, "heroes": 0, "items": 0,
         "values": 0, "mechanic": 0, "internal": 0, "folded": 0}
    heroes, items = set(), set()
    for ch in changes:
        if ch.get("direction") == "buff":
            c["buffs"] += 1
        elif ch.get("direction") == "nerf":
            c["nerfs"] += 1
        if ch["kind"] in ("added", "removed"):
            c[ch["kind"]] += 1
        if ch.get("notes") in ("in_notes", "not_in_notes", "unmatched"):
            c[ch["notes"]] += 1
        layer = ch.get("layer", "value")
        c["values" if layer == "value" else layer] += 1
        if ch.get("folded"):
            c["folded"] += 1
        if ch["group"] == "heroes":
            heroes.add(ch["entity"])
        elif ch["group"] == "items":
            items.add(ch["entity"])
    c["heroes"], c["items"] = len(heroes), len(items)
    return c


def patch_kind(changes, files):
    if any(ch.get("layer", "value") == "value" for ch in changes):
        return "data"
    if changes or files:
        return "files-only"
    return "notes-only"
