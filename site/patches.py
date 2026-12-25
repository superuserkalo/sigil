"""Deadlock patch diffs: the /patches section of the site.

Reads the generated data in site/data/patches/ (see scripts/patches/generate.py) and writes:

- patches.html and patches.md: every update, newest first, by month, and how to use the data,
- patches/<id>.html and patches/<id>.md: one update, laid out as patch notes,
- patches/feed.xml: an Atom feed of the latest updates,

then adds the pages to sitemap.xml, llms.txt and llms-full.txt, which build.py has already
written. Called from build.py's main(); it reuses build.py's header, footer and head so the pages
match the rest of the site. Its look is in patches.css and its filter in patches.js.

The pages are driven only by the JSON. What the renderer reads (everything but the first block is
optional, and a page degrades to what is there):

  patch    id, build, previous_build, date, time, source.compare, counts, changes
           official_notes {title, url, posted}        Valve's post (schema 1)
           notes {title, url, posted, lines[], checked}   the same with its lines (schema 2)
           kind "data" | "notes-only" | "files-only"  what the update consists of
           files [{file, about, status}]              what changed in the tracked game files
           summary {buffed, nerfed, adjusted, added, removed}   hero ids, for the glance block
           global [{id, label, section_name, unit, tier, count, heroes[], except[], direction,
                    and one of: old and new | delta | delta_pct | delta_pct_range [low, high]}]
           entities {id: {name, slug, group, icon}}   identity; icon is a site path
  change   id, group, entity, entity_name, section, section_name, label, old, new, unit, tier,
           direction, notes (status), item_tier
           kind "changed" | "added" | "removed"
           layer "value" | "mechanic" | "internal"    absent in schema 1, where technical true
                                                      marks the rows that are tucked away
           note                                       Valve's matching line (or note_index, its
                                                      place in notes.lines)
           folded true                                repeated per hero; said once under global
           count                                      a row that stands for many ("N values changed")

Without summary the glance block is worked out from the rows; without global nothing is folded;
without icons heroes are named only. A page with no rows shows Valve's lines and the files.
"""

import html
import json
import re
from collections import OrderedDict
from datetime import datetime, timezone

DATA_URL = "/data/patches"
FEED_PATH = "/patches/feed.xml"
FORUM = "https://forums.playdeadlock.com/forums/changelog.10/"
GAME_REPO = "https://github.com/SteamTracking/GameTracking-Deadlock"
AFTER_UPDATE = "/deadlock-mods-not-working-after-update"
FEED_SIZE = 40
MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August",
          "September", "October", "November", "December"]
NOT_IN_NOTES = "Not mentioned in the official notes (automatic check)."
# Reading order, as Valve orders its own notes: the game, then items, then heroes.
GROUP_NAMES = OrderedDict([("general", "General"), ("items", "Items"), ("heroes", "Heroes")])
ITEM_ORDER = {"weapon": 0, "vitality": 1, "spirit": 2}
# "Who changed", in the order a player asks.
WHO = [("buffed", "Buffed", "▲"), ("nerfed", "Nerfed", "▼"), ("adjusted", "Adjusted", "◆"),
       ("added", "New", "+"), ("removed", "Removed", "−")]
# Sections of an update with this many changes or fewer start open; larger ones start closed.
OPEN_LIMIT = 60
# More "Thing (kind)" entries than this in General go behind one closed row.
TAIL_LIMIT = 3
# Months of the index that start open: enough to show the newest updates without scrolling far.
OPEN_MONTHS = 2
CHIP_LIMIT = 8
# One page per hero with every change to it: /patches/hero/<slug>. build_all fills HERO_SLUGS
# (hero id to slug) before any page is written, so patch pages can link to them.
HERO_PATH = "/patches/hero"
HERO_SLUGS = {}
# Updates on a hero page that start open; older ones start closed (their rows are in the HTML).
HERO_OPEN = 5
# The entry in the Features menu's Tools group (build.py adds it after the tool pages).
MENU_ITEM = ('<li><a href="/patches"><span class="menu__name">Patch diffs</span>'
             '<span class="menu__line">Every Deadlock update, read from the game files</span></a></li>')
_ID = re.compile(r"^\d{4}-\d{2}-\d{2}-\d{3,7}(?:-\d{1,2})?$")


def esc(s):
    return html.escape(str(s), quote=True)


def long_date(day):
    y, m, d = (int(x) for x in day.split("-"))
    return f"{d} {MONTHS[m - 1]} {y}"


def short_date(day):
    y, m, d = (int(x) for x in day.split("-"))
    return f"{d} {MONTHS[m - 1][:3]} {y}"


def utc_time(iso):
    dt = datetime.fromisoformat(iso.replace("Z", "+00:00")).astimezone(timezone.utc)
    return f"{dt.day} {MONTHS[dt.month - 1][:3]} {dt.year}, {dt:%H:%M} UTC"


def when_html(iso, cls="pd-up__w2"):
    """When a build went out. The text is UTC; the page script rewrites it in the reader's own time
    zone, because an update's day (Valve's, Pacific) is the day before for much of the world."""
    if not iso:
        return ""
    return f'<time class="{cls}" datetime="{esc(iso)}" data-local>{esc(utc_time(iso))}</time>'


def later_builds(root, patches):
    """Builds newer than the newest update that changed nothing we track, newest first. They get
    no page, but the index says they were seen, so it is plain how current the page is."""
    path = root / "data" / "patches" / "builds.json"
    if not patches or not path.exists():
        return []
    try:
        builds = json.loads(path.read_text()).get("builds", [])
    except (ValueError, AttributeError):
        return []
    newest = patches[0]["time"]
    out = [x for x in builds if isinstance(x, dict) and not x.get("patch")
           and isinstance(x.get("build"), int) and str(x.get("time", "")) > newest]
    out.sort(key=lambda x: x["time"], reverse=True)
    return out[:6]


def count(n, one, many=None):
    return f"{n:,} {one if n == 1 else (many or one + 's')}"


def fmt(value, unit=""):
    if value is None:
        return ""
    if isinstance(value, bool):
        return "yes" if value else "no"
    if isinstance(value, float):
        text = f"{value:.4f}".rstrip("0").rstrip(".")
        text = "0" if text in ("-0", "") else text
    else:
        text = str(value)
    if unit in ("%", "s", "m", "x", "/s", "m/s") and re.match(r"^-?[\d.]+$", text):
        text += unit
    return text.replace("-", "−") if re.match(r"^-[\d.]", text) else text


def signed(value, unit=""):
    text = fmt(value, unit)
    return text if text.startswith("−") or not re.match(r"^[\d.]", text) else "+" + text


def load(root):
    folder = root / "data" / "patches"
    index_path = folder / "index.json"
    if not index_path.exists():
        return []
    index = json.loads(index_path.read_text())
    out = []
    for entry in index.get("patches", []):
        pid = entry.get("id", "")
        if not _ID.match(pid):
            raise ValueError(f"bad patch id {pid!r}")
        out.append(json.loads((folder / f"{pid}.json").read_text()))
    out.sort(key=lambda p: (p["time"], p["build"]), reverse=True)
    return out


# ---------------------------------------------------------------- reading the data

def official(p):
    """Valve's post for the update, under either name, or None."""
    n = p.get("notes")
    if isinstance(n, dict):
        return n
    n = p.get("official_notes")
    return n if isinstance(n, dict) else None


def checked(p):
    """True when the rows were compared with Valve's post (a post can exist without that)."""
    n = official(p)
    return n is not None and n.get("checked", True) is not False


def note_lines(p):
    n = official(p) or {}
    return [str(x) for x in n.get("lines") or [] if str(x).strip()]


def note_text(p, ch):
    """Valve's own line for a change: the row carries the text, or its index in notes.lines."""
    n = ch.get("note")
    if isinstance(n, str) and n.strip():
        return n
    i = ch.get("note_index", n)
    if isinstance(i, int) and not isinstance(i, bool):
        lines = (official(p) or {}).get("lines") or []
        return str(lines[i]) if 0 <= i < len(lines) else ""
    return ""


def row_class(ch):
    """value, mechanic (how the game plays, shown) or internal (engine detail, tucked away).
    Schema 1 has no layer and marks behaviour flags technical: those are tucked away."""
    layer = ch.get("layer")
    if layer in ("value", "mechanic", "internal"):
        return layer
    return "internal" if ch.get("technical") else "value"


def row_op(ch):
    k = ch.get("kind")
    return k if k in ("added", "removed") else "changed"


def is_counted(ch):
    """A row that stands for many, or has no values of its own: its label is the whole line."""
    return row_op(ch) == "changed" and ch.get("old") is None and ch.get("new") is None


def status(ch):
    s = ch.get("notes")
    if isinstance(s, str):
        return s
    return "in_notes" if ch.get("note") not in (None, "", False) else "no_notes"


def anchor(name):
    return re.sub(r"[^a-z0-9]+", "-", str(name).lower()).strip("-") or "x"


def short_key(entity):
    """A hero's id as the pages and the saved "My heroes" list use it."""
    return re.sub(r"^hero_", "", str(entity))


def icon_src(b, value, folder="heroes"):
    """A site path for an icon the data names, or "" when the file is not there."""
    if not value or not isinstance(value, str):
        return ""
    if value.startswith("/"):
        src = value
    elif "/" in value:
        src = "/img/" + value
    else:
        src = f"/img/{folder}/{value}"
    return src if (b.ROOT / src.lstrip("/")).is_file() else ""


def sections(rows):
    """[(ability or part name, [rows])] in reading order: base stats, weapon, melee, abilities."""
    def rank(ch):
        if ch["group"] == "items" or ch.get("section") in ("base", "hero", "game"):
            return 0
        return {"Weapon": 1, "Melee": 2}.get(ch.get("section_name"), 3)

    secs = OrderedDict()
    for ch in sorted(rows, key=lambda c: (rank(c), str(c.get("section_name", "")).lower(),
                                          c.get("tier") or 0, str(c.get("label", "")).lower())):
        name = ch.get("section_name", "")
        if ch["group"] == "items" or ch.get("section") in ("base", "game", "hero"):
            name = "Base stats" if ch["group"] == "heroes" and ch.get("section") == "base" else ""
        secs.setdefault(name, []).append(ch)
    return list(secs.items())


def view(b, p):
    """The update as the pages show it, worked out once per loaded patch (kept on the dict under
    a private key; nothing writes the patch back)."""
    if "_view" not in p:
        p["_view"] = _view(b, p)
    return p["_view"]


def _view(b, p):
    """The update as the pages show it: entities by group, the glance summary, global changes."""
    meta = p.get("entities") if isinstance(p.get("entities"), dict) else {}
    ents = OrderedDict()
    for ch in p.get("changes", []):
        key = (ch.get("group", "general"), ch.get("entity", ""))
        e = ents.get(key)
        if e is None:
            m = meta.get(ch.get("entity"), {}) if isinstance(meta.get(ch.get("entity")), dict) else {}
            e = ents[key] = {
                "group": key[0], "key": key[1], "name": ch.get("entity_name") or m.get("name") or key[1],
                "slug": ch.get("slug") or ch.get("entity_slug") or m.get("slug") or "",
                # A row's own icon is its ability's on a hero, and the item's on an item.
                "icon": icon_src(b, ch.get("entity_icon") or m.get("icon")
                                 or (ch.get("icon") if key[0] == "items" else None),
                                 "items" if key[0] == "items" else "heroes"),
                "cat": ch.get("section") if key[0] == "items" else "",
                "cat_name": ch.get("section_name", "") if key[0] == "items" else "",
                "tier": ch.get("item_tier") if key[0] == "items" else None,
                "rows": [], "internal": [], "folded": [], "buffs": 0, "nerfs": 0, "new": False, "gone": False,
            }
        if ch.get("folded"):
            e["folded"].append(ch)
            continue
        if row_class(ch) == "internal":
            e["internal"].append(ch)
            continue
        e["rows"].append(ch)
        e["buffs"] += ch.get("direction") == "buff"
        e["nerfs"] += ch.get("direction") == "nerf"
        if ch.get("section") == "hero" or key[0] == "items":
            e["new"] = e["new"] or row_op(ch) == "added"
            e["gone"] = e["gone"] or row_op(ch) == "removed"

    used = set()
    groups = OrderedDict((g, []) for g in GROUP_NAMES)
    for (g, _), e in ents.items():
        groups.setdefault(g, []).append(e)
    for g, items in groups.items():
        if g == "general":
            items.sort(key=lambda e: (e["key"] != "all_heroes", e["key"]))
            for e in items:
                # The data calls the game's own values "Game"; its section says what they are.
                first = (e["rows"] or e["internal"] or [{}])[0]
                if e["key"] == "game" and first.get("section") == "game" and first.get("section_name"):
                    e["name"] = first["section_name"]
        elif g == "items":
            items.sort(key=lambda e: (ITEM_ORDER.get(e["cat"], 9), e["tier"] or 0, e["name"].lower(), e["key"]))
        else:
            items.sort(key=lambda e: (e["name"].lower(), e["key"]))
        for e in items:
            eid = e["slug"] or anchor(e["name"] if g != "general" else e["key"].replace("_", "-"))
            if eid in used:
                eid = f"{eid}-{g}"
            used.add(eid)
            e["id"] = eid
            e["count"] = len(e["rows"]) + len(e["internal"])
    # Entities whose every row was folded into a global change have nothing of their own to show
    # on the update's page; the hero pages still list those shared changes.
    shared_only = [e for e in groups.get("heroes", []) if not e["count"] and e["folded"]]
    for g in list(groups):
        groups[g] = [e for e in groups[g] if e["count"]]

    heroes = groups.get("heroes", [])
    by_id = {}
    for e in heroes:
        for k in (e["key"], short_key(e["key"]), e["slug"], e["id"], e["name"].lower()):
            if k:
                by_id.setdefault(k, e)
    who = OrderedDict((k, []) for k, _, _ in WHO)
    given = p.get("summary") if isinstance(p.get("summary"), dict) else None
    if given:
        for k in who:
            for hid in given.get(k) or []:
                e = by_id.get(hid) or by_id.get(str(hid).lower())
                who[k].append(e or {"name": pretty_id(hid, meta), "key": str(hid), "id": "", "icon": ""})
    else:
        for e in heroes:
            if e["new"]:
                who["added"].append(e)
            elif e["gone"]:
                who["removed"].append(e)
            elif e["buffs"] and not e["nerfs"]:
                who["buffed"].append(e)
            elif e["nerfs"] and not e["buffs"]:
                who["nerfed"].append(e)
            else:
                who["adjusted"].append(e)

    # With an analysis, the largest changes lead each row of chips.
    size = {h.get("id"): {"large": 0, "medium": 1, "small": 2}.get(h.get("size"), 3)
            for h in analysis(p).get("heroes") or [] if isinstance(h, dict)}
    if size:
        for k in who:
            who[k].sort(key=lambda e: (size.get(e.get("key"), 3), e["name"].lower()))

    def names(ids):
        return [(by_id.get(x) or by_id.get(str(x).lower()) or {}).get("name") or pretty_id(x, meta)
                for x in ids or []]

    glob = []
    for g in p.get("global") or []:
        if not isinstance(g, dict) or not g.get("label"):
            continue
        unit = g.get("unit", "")
        rng = g.get("delta_pct_range")
        if g.get("delta") is not None:
            value = signed(g["delta"], unit)
        elif g.get("delta_pct") is not None:
            value = signed(g["delta_pct"], "%")
        elif isinstance(rng, (list, tuple)) and len(rng) == 2:
            lo, hi = sorted(rng, key=abs)
            value = signed(lo, "%") if lo == hi else f"{signed(lo, '%')} to {signed(hi, '%')}"
        elif g.get("old") is not None or g.get("new") is not None:
            value = f"{fmt(g.get('old'), unit) or 'none'} → {fmt(g.get('new'), unit) or 'removed'}"
        else:
            value = ""
        exc, only = names(g.get("except")), names(g.get("heroes"))
        n = g.get("count") or len(only)
        if exc and len(exc) <= 16:
            scope = "All heroes except " + ", ".join(exc)
        elif exc:
            scope = f"{n} of {n + len(exc)} heroes"
        elif only and len(only) <= 4:
            scope = ", ".join(only)
        else:
            scope = "All heroes" if not only or n >= 10 else count(n, "hero", "heroes")
        part = str(g.get("section_name") or "")
        label = str(g["label"]) + (f" (upgrade {g['tier']})" if g.get("tier") else "")
        glob.append({"label": label if part in ("", "Base stats") else f"{part}: {label}",
                     "value": value, "scope": scope, "direction": g.get("direction"),
                     "id": anchor(g.get("id") or "global-" + label)})
    shown = sum(len(e["rows"]) for es in groups.values() for e in es)
    return {"groups": groups, "who": who, "global": glob, "shown": shown, "shared_only": shared_only,
            "internal": sum(len(e["internal"]) for es in groups.values() for e in es)}


def pretty_id(hid, meta):
    m = meta.get(hid) if isinstance(meta, dict) else None
    if isinstance(m, dict) and m.get("name"):
        return m["name"]
    return short_key(hid).replace("_", " ").title()


# ---------------------------------------------------------------- HTML pieces

def chip(e, link=True):
    """A hero in the glance block: portrait when the data has one, and its name. On a patch page
    it links to the hero's section; on the index it is plain text, so 229 rows do not add
    thousands of links."""
    img = (f'<img src="{esc(e["icon"])}" width="20" height="20" alt="" loading="lazy" decoding="async">'
           if e.get("icon") else "")
    if link and e.get("id"):
        return f'<a class="chip" href="#{esc(e["id"])}" data-e="{esc(short_key(e["key"]))}">{img}{esc(e["name"])}</a>'
    return f'<span class="chip">{img}{esc(e["name"])}</span>'


def who_html(v, link=True, limit=None, cls="pd-who"):
    rows = []
    for k, title, glyph in WHO:
        es = v["who"].get(k) or []
        if not es:
            continue
        shown = es if limit is None or len(es) <= limit + 1 else es[:limit]
        more = len(es) - len(shown)
        tail = f'<span class="chip chip--more">+{more}<span class="vh"> more</span></span>' if more else ""
        rows.append(
            f'<div class="pd-who__g"><dt class="pd-who__l pd-k-{k}"><span aria-hidden="true">{glyph}</span> {title}'
            f'<span class="vh">: {len(es)}</span></dt>'
            f'<dd>{"".join(chip(e, link) for e in shown)}{tail}</dd></div>')
    return f'<dl class="{cls}">{"".join(rows)}</dl>' if rows else ""


def sec_meta(b, p, rows):
    """(icon path, slot) of the ability a group of rows belongs to. The data may carry them on
    the rows or in a map by section id; either way an icon that is not on disk is left out."""
    icon, slot = "", None
    for ch in rows:
        m = {}
        for name in ("sections", "abilities"):
            secs = p.get(name)
            if isinstance(secs, dict) and isinstance(secs.get(ch.get("section")), dict):
                m = secs[ch["section"]]
        found = ch.get("section_icon") or ch.get("ability_icon") or m.get("icon")
        if not found and ch.get("group") == "heroes":
            found = ch.get("icon")
        icon = icon or icon_src(b, found, "abilities")
        n = ch.get("slot") or ch.get("section_slot") or ch.get("ability_slot") or m.get("slot")
        if slot is None and isinstance(n, int) and not isinstance(n, bool):
            slot = n
    return icon, slot


def is_bonus(ch):
    """An upgrade row's value is the upgrade's own bonus, never the ability's value."""
    return bool(ch.get("tier")) and ch.get("is_bonus") is not False


def shown_value(ch, value):
    unit = ch.get("unit", "")
    return signed(value, unit) if is_bonus(ch) else fmt(value, unit)


def dir_mark(d):
    if d not in ("buff", "nerf"):
        return ""
    return (f'<span class="pd-dir pd-{d}" aria-hidden="true">{"▲" if d == "buff" else "▼"}</span>'
            f'<span class="vh"> ({"better" if d == "buff" else "worse"})</span>')


# ---- a run of changes as lines
#
# The data has one row per value. On the page, values that differ only by a tier or a number are
# one line with a cell each, rows of one block share its name as a small heading, and parts whose
# only change is the same are one line with their names. Every change keeps its own id on the page.

# Values up to these lengths sit in the number columns; longer ones get a line of their own.
# When both together stay under ONE_LINE they share that line, else each side has its own.
SHORT_OLD, SHORT_NEW, FREE_NEW, ONE_LINE = 12, 14, 40, 34
# This many parts (or entries) with the same single change become one line of names.
SAME_LIMIT = 3
# A run of cell lines gets one header row when it needs no more columns than this, and no more
# characters across them; a cell of more characters than CELL_WIDE gets more room.
HEAD_COLS, HEAD_CHARS, CELL_WIDE = 5, 42, 13
# Names for internal ids that some update's English text has: build_all fills it.
NAMES = {}
_RAW_ID = re.compile(r"^[a-z0-9]+(?:_[a-z0-9]+)+$")
_BLOCK = re.compile(r"^((?:New|Removed) (?:modifier|block)): (.+?) \((.+)\)$")
_TIER_ITEMS = re.compile(r"^(.+), tier (\d+)(?: items)?$")
_NUMBER = re.compile(r"(?<![\d.])\b(tier |T|t)?(\d+)\b(?![.%])|(?<=[a-z])(\d+)\b")
_GENERIC = {"x", "y", "z"}


def breakable(text):
    """Escaped text whose long words may break after "_", "/", "|", "." and ":" and before a
    capital, and nowhere else."""
    def word(m):
        w = m.group(0)
        if len(w) < 22:
            return w
        w = re.sub(r"([_/|:]+|\.(?=[A-Za-z]))(?=.)", "\\1\0", w)
        return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "\0", w)
    return esc(re.sub(r"\S+", word, str(text))).replace("\0", "<wbr>")


def sentence(text):
    return text[:1].upper() + text[1:]


def part_name(name):
    """A part's name for reading: an internal id becomes its English name when some update has one,
    else its words ("upgrade_candy_cane_hook" is "Candy cane hook")."""
    name = str(name)
    if not _RAW_ID.match(name):
        return name
    if NAMES.get(name):
        return NAMES[name]
    short = re.sub(r"^(?:upgrade|citadel_ability|citadel|ability)_(?=[a-z])", "", name)
    return sentence(short.replace("_", " "))


def clean_part(text):
    """One step of a key path without the file's type prefixes."""
    if _RAW_ID.match(text):
        return text
    text = re.sub(r"^E (?:item slot type |attack type |slot )?(?=[a-z])", "", text)
    text = re.sub(r"^(?:[Mm]|Modifier value) (?=[a-z])", "", text)
    if re.match(r"^MODIFIER[ _]VALUE[ _][A-Z_ ]+$", text):
        text = text[15:].replace("_", " ").lower()
    return sentence(text)


def _words(text):
    return [w for w in re.split(r"[^a-z0-9]+", str(text).lower()) if w]


def label_parts(ch):
    """A change's label as the steps of its path, without what the page already says: the
    hero's or ability's own name in a block's name, and a bracket that repeats it."""
    label = str(ch.get("label", ""))
    m = _BLOCK.match(label)
    if m:
        kind, name, key = m.groups()
        words = name.split()
        own = [w for w in _words(ch.get("section")) if w not in ("ability", "citadel", "upgrade", "hero")]
        hero = _words(short_key(ch.get("entity", "")))
        for lead in (own, hero, _words(ch.get("section_name"))):
            if lead and len(words) > len(lead) and [w.lower() for w in words[:len(lead)]] == lead:
                words = words[len(lead):]
        said = set(_words(name))
        steps = key.split(": ")
        if all(w in said or w in ("m", "modifier", "modifiers", "block") for w in _words(steps[-1])):
            steps = steps[:-1]
        return [kind] + [clean_part(x) for x in steps] + [sentence(" ".join(words))]
    if is_counted(ch):
        return [label]
    return [clean_part(x) if x else x for x in label.split(": ")]


def label_html(parts):
    """The last step is the stat; the steps before it are quieter."""
    parts = list(parts)
    if len(parts) > 1 and parts[-1].lower() == "value":
        parts.pop()
    while len(parts) > 1 and (parts[-1].lower() in _GENERIC or parts[-1].isdigit()):
        parts[-2:] = [f"{parts[-2]}: {parts[-1].lower()}"]
    if len(parts) < 2:
        return breakable(parts[0] if parts else "")
    if len(parts) == 2:
        return f'<span class="pd-path">{breakable(parts[0])}:</span> {breakable(parts[1])}'
    path = ' <span aria-hidden="true">›</span> '.join(breakable(x) for x in parts[:-1])
    return f'<span class="pd-path">{path} <span aria-hidden="true">›</span></span> {breakable(parts[-1])}'


def is_short(ch):
    return len(shown_value(ch, ch.get("old"))) <= SHORT_OLD and len(shown_value(ch, ch.get("new"))) <= SHORT_NEW


def can_cell(ch):
    return row_op(ch) == "changed" and not is_counted(ch) and not ch.get("children") and is_short(ch)


def number_keys(ch, parts):
    """Every way to read a label as "the same stat at number N": [((steps without it), name, N)]."""
    if ch.get("tier"):
        return [(("tier",) + tuple(parts), parts, "T", int(ch["tier"]))]
    m = _TIER_ITEMS.match(parts[-1])
    if m:
        rest = parts[:-1] + [m.group(1)]
        return [(("tier",) + tuple(rest), rest, "T", int(m.group(2)))]
    out = []
    for i, step in enumerate(parts):
        for m in _NUMBER.finditer(step):
            lead = "T" if m.group(1) else "#"
            name = re.sub(r"\s+", " ", step[:m.start()] + step[m.end():]).strip(" ,")
            if not name:
                continue
            rest = parts[:i] + [sentence(name)] + parts[i + 1:]
            key = (lead, i, m.start()) + tuple(parts[:i] + [step[:m.start()] + "\0" + step[m.end():]] + parts[i + 1:])
            out.append((key, rest, lead, int(m.group(2) or m.group(3))))
    return out


def as_lines(rows, ctx=""):
    """Rows of one part as lines: {"ch", "parts"} for one change, {"cells": [(mark, change)],
    "parts"} for a stat at several tiers or numbers."""
    keys, members = [], {}
    for ch in rows:
        parts = label_parts(ch)
        found = [(k + (ch.get("unit") or "",), rest, lead, n) for k, rest, lead, n in number_keys(ch, parts)] if can_cell(ch) else []
        keys.append((ch, parts, found))
        for k, _, _, n in found:
            members.setdefault(k, set()).add(n)
    lines, made = [], {}
    for ch, parts, found in keys:
        best = max(found, key=lambda t: len(members[t[0]]), default=None)
        if best:
            k, rest, lead, n = best
            line = made.get(k)
            if line is None or any(n == have for have, _ in line["at"]):
                line = {"parts": rest, "lead": lead, "at": [], "ctx": ctx, "tier": ch.get("tier")}
                lines.append(line)
                made[k] = line
            line["at"].append((n, ch))
            line.setdefault("own", parts)
        else:
            lines.append({"ch": ch, "parts": parts, "ctx": ctx, "tier": ch.get("tier")})
    return lines


def settle(lines):
    """Lines with one cell go back to plain rows, unless they share a part with a stat that has
    several tiers: then all of its tiers line up in the same columns."""
    tiers = any(len(x["at"]) > 1 and x["lead"] == "T" for x in lines if "at" in x)
    out = []
    for x in lines:
        if "at" in x and len(x["at"]) == 1 and not (tiers and x["lead"] == "T"):
            x = {"ch": x["at"][0][1], "parts": x["own"], "ctx": x["ctx"], "tier": x["tier"]}
        elif "at" in x:
            x["at"].sort(key=lambda t: t[0])
        out.append(x)
    return out


def headed(lines):
    """[(heading, [lines])]: lines on their own first, then the blocks that two or more share,
    under the path they have in common, then the upgrades."""
    plain, blocks, ups = [], OrderedDict(), []
    for x in lines:
        if x["tier"]:
            ups.append(x)
        elif len(x["parts"]) > 1:
            blocks.setdefault(x["parts"][0], []).append(x)
        else:
            plain.append(x)
    out = []
    for first, xs in blocks.items():
        if len(xs) < 2:
            plain += xs
            continue
        n = 1
        while all(len(x["parts"]) > n + 1 and x["parts"][n] == xs[0]["parts"][n] for x in xs):
            n += 1
        out.append((xs[0]["parts"][:n], [dict(x, parts=x["parts"][n:]) for x in xs]))
    order = {id(x): i for i, x in enumerate(lines)}
    plain.sort(key=lambda x: order[id(x)])
    return ([(None, plain)] if plain else []) + out + ([(None, ups)] if ups else [])


def same_key(ch):
    """What must be equal for two parts' only changes to be said once, or None."""
    if ch.get("children") or ch.get("tier"):
        return None
    return json.dumps([ch.get(k) for k in ("label", "kind", "old", "new", "unit", "direction", "count")]
                      + [status(ch) == "not_in_notes"])


def parts_of(rows):
    """sections(), made shorter: [{"name", "lines", "rows"}] and, for parts whose only change is
    the same, {"names": [(name, change)]}. Parts named "Downside: ..." become one, "Downside"."""
    secs = [(name, srows) for name, srows in sections(rows)]
    same = {}
    for name, srows in secs:
        if name and len(srows) == 1 and srows[0]["group"] == "general":
            k = same_key(srows[0])
            if k:
                same.setdefault(k, []).append((name, srows[0]))
    lead = {}
    for name, srows in secs:
        if ": " in name:
            lead.setdefault(name.split(": ")[0], []).append(name)
    out, done, listed = [], {}, set()
    for name, srows in secs:
        k = same_key(srows[0]) if len(srows) == 1 and name else None
        if k and len(same.get(k, [])) >= SAME_LIMIT:
            if k not in listed:
                listed.add(k)
                out.append({"name": "", "names": same[k], "rows": [ch for _, ch in same[k]]})
            continue
        first = name.split(": ")[0]
        if len(lead.get(first, [])) >= SAME_LIMIT:
            if first not in done:
                done[first] = {"name": first, "lines": [], "rows": []}
                out.append(done[first])
            done[first]["lines"] += as_lines(srows, name[len(first) + 2:])
            done[first]["rows"] += srows
        else:
            out.append({"name": name, "lines": as_lines(srows), "rows": srows})
    for x in out:
        if "lines" in x:
            x["lines"] = settle(x["lines"])
    for x in done.values():
        x["lines"].sort(key=lambda line: "at" in line)  # one run of cells, under one header
    # The lists first: they say the most in the least room.
    return sorted(out, key=lambda x: "names" not in x)


# ---- lines as HTML

def value_line(ch):
    """A long old or new value on its own line under the stat; each side wraps under its own start."""
    old, new = shown_value(ch, ch.get("old")), shown_value(ch, ch.get("new"))
    o = breakable(old) or "none"
    n = f"<b>{breakable(new)}</b>" if new else '<span class="pd-none">removed</span>'
    two = " pd-v--2" if len(old) > SHORT_OLD and len(old) + len(new or "removed") > ONE_LINE else ""
    return (f'<span class="pd-v{two}"><span class="pd-v__o">{o}</span>'
            f'<span class="pd-v__a"><span class="vh"> to </span></span><span class="pd-v__n">{n}{dir_mark(ch.get("direction"))}</span></span>')


def is_long(ch, free):
    return (len(shown_value(ch, ch.get("old"))) > SHORT_OLD
            or len(shown_value(ch, ch.get("new"))) > (FREE_NEW if free else SHORT_NEW))


def change_cells(label, ch, span=3, free=True):
    """The stat and its values: old to new in two columns, the new value stronger, or on a line of
    their own (over `span` columns) when they are long. `free`: nothing is beside the values, so
    they may run on. An upgrade's bonus keeps its sign, and a bonus that appears or goes away is
    said in words, so it is never read as the ability's own value."""
    if is_long(ch, free):
        return f'<th scope="row" colspan="{span}"><span class="pd-l">{label}</span>{value_line(ch)}</th>'
    old, new = ch.get("old"), ch.get("new")
    mark = dir_mark(ch.get("direction"))
    o, n = shown_value(ch, old), shown_value(ch, new)
    if is_bonus(ch) and (old is None or new is None):
        if new is None:
            return (f'<th scope="row">{label}</th><td class="pd-word" colspan="2"><span class="pd-none">bonus removed, was</span> '
                    f'{esc(o)}{mark}</td>')
        return (f'<th scope="row">{label}</th><td class="pd-word" colspan="2"><span class="pd-none">new bonus</span> '
                f'<b>{esc(n)}</b>{mark}</td>')
    o = esc(o) or '<span class="pd-none">none</span>'
    long = " pd-long" if len(n) > SHORT_NEW else ""
    n = f"<b>{breakable(n)}</b>" if n else '<b><span class="pd-none">removed</span></b>'
    return f'<th scope="row">{label}</th><td class="pd-old">{o}</td><td class="pd-new{long}">{n}{mark}</td>'


def quote_text(p, ch, ent_name, seen):
    """Valve's line for the change, or "". A line is printed once per hero or item: the rows it
    also covers stay empty."""
    line = note_text(p, ch).strip()
    if status(ch) == "not_in_notes" or not line or ch.get("note_ref") not in (None, "", False) or line in seen:
        return ""
    seen.add(line)
    lead = ent_name.lower() + ":"
    if line.lower().startswith(lead):
        line = sentence(line[len(lead):].strip())
    return esc(line)


def flag_html(marks=()):
    """The exception mark; on a line of cells, with the cells it is about."""
    at = f' {", ".join(marks)}' if marks else ""
    return f'<span class="pd-flag" title="{esc(NOT_IN_NOTES)}">Not in notes{at}</span>'


def line_note(p, x, ent_name, seen):
    """What the notes say about a line: Valve's own words, the exception mark, or ""."""
    if "ch" in x:
        return flag_html() if status(x["ch"]) == "not_in_notes" else quote_text(p, x["ch"], ent_name, seen)
    bits = [q for q in (quote_text(p, ch, ent_name, seen) for _, ch in x["at"]) if q]
    miss = [cell_mark(x, n) for n, ch in x["at"] if status(ch) == "not_in_notes"]
    if miss:
        bits.insert(0, flag_html(miss if len(miss) < len(x["at"]) else ()))
    return "<br>".join(bits)


def tier_html(ch):
    t = ch.get("tier")
    if not t:
        return ""
    return f'<span class="pd-tier" data-t="{esc(t)}" title="Tier {esc(t)} upgrade">T{esc(t)}</span> '


def kids_html(ch, span):
    """The values a row stands for, behind a quiet disclosure: their names are the game's keys."""
    kids = [k for k in ch.get("children") or [] if isinstance(k, dict)]
    if not kids:
        return ""
    rows = []
    for k in kids:
        label = breakable(k.get("label") or k.get("stat") or "")
        if k.get("old") is None and k.get("new") is None:
            body = f'<th scope="row" colspan="3">{label}</th>'
        else:
            body = change_cells(label, dict(k, direction=None))
        rows.append(f'<tr class="pd-k">{body}</tr>')
    return (f'<tr class="pd-kids"><td colspan="{span}"><details class="pd-sub fold">'
            f'<summary><span>{count(len(kids), "value")}</span></summary>'
            f'<table class="pd-t pd-t--k"><colgroup><col class="pd-c-l"><col class="pd-c-old"><col></colgroup>'
            f'<tbody>{"".join(rows)}</tbody></table></details></td></tr>')


def op_mark(op):
    sign = "+" if op == "added" else "−"
    return f'<span class="pd-kind pd-kind--{op}" aria-hidden="true">{sign}</span> '


def row_html(x, note, has_q, inside=False):
    """One change on one line."""
    ch, op = x["ch"], row_op(x["ch"])
    label = f'{tier_html(ch)}<span>{ctx_label(x)}</span>' if ch.get("tier") else ctx_label(x)
    # A label or a long value may use the notes column when there is no note in it.
    wide = is_counted(ch) or op != "changed" or is_long(ch, not has_q)
    q = f'<td class="pd-q">{note}</td>' if has_q and (note or not wide) else ""
    span = 4 if has_q and not q else 3
    if is_counted(ch) or op != "changed":
        body = f'<th scope="row" colspan="{span}">{op_mark(op) if op != "changed" else ""}{label}</th>'
    else:
        body = change_cells(label, ch, span, not has_q)
    cls = "pd-r" + (" pd-r--up" if ch.get("tier") else "") + (" pd-r--in" if inside else "")
    return (f'<tr class="{cls}" id="{esc(ch["id"])}" data-n="{esc(status(ch))}">{body}{q}</tr>'
            + kids_html(ch, 4 if has_q else 3))


def ctx_label(x):
    """A line's label, with the name of the part it was in when its own words do not say it."""
    label = label_html(x["parts"])
    ctx = x.get("ctx")
    if ctx and not set(_words(ctx)) - {"tech"} <= set(_words(" ".join(x["parts"]))):
        label += f' <span class="pd-path">({esc(ctx)})</span>'
    return label


def cell_mark(x, n):
    return f"T{n}" if x["lead"] == "T" else f"#{n}"


def label_unit(x):
    """A unit of more than one character is said with the stat, not in each of its cells."""
    unit = x["at"][0][1].get("unit") or ""
    return unit if len(unit) > 1 else ""


def cell_values(x, ch):
    """(old, new) as a cell shows them: the unit once, "" for a new value that is gone."""
    old, new = shown_value(ch, ch.get("old")), shown_value(ch, ch.get("new"))
    unit = ch.get("unit") or ""
    if unit and old.endswith(unit) and (new.endswith(unit) or label_unit(x)):
        old = old[:-len(unit)]
    if label_unit(x) and new.endswith(unit):
        new = new[:-len(unit)]
    return old or "none", new


def cell_chars(x):
    return max(len(o) + len(n or "removed") for o, n in (cell_values(x, ch) for _, ch in x["at"]))


def cell_html(x, n, ch):
    """One tier (or number) of a stat: its mark, old to new."""
    old, new = cell_values(x, ch)
    gone = "none" if is_bonus(ch) else "removed"
    return (f'<span class="pd-m__c" id="{esc(ch["id"])}" data-n="{esc(status(ch))}">'
            f'<span class="pd-m__t">{cell_mark(x, n)} </span><span class="pd-m__o">{esc(old)}</span>'
            f'<span class="pd-m__a"><span class="vh"> to </span></span>'
            + (f"<b>{esc(new)}</b>" if new else f'<span class="pd-none">{gone}</span>')
            + f'{dir_mark(ch.get("direction"))}</span>')


def cells_html(x, note, cols, span, inside=False):
    """A stat at several tiers on one line. `cols`: the columns of the run it is in (its header
    names them), or None when the cells name themselves."""
    at = dict(x["at"])
    cells = "".join(cell_html(x, n, at[n]) if n in at else '<span class="pd-m__c pd-m__c--no">&nbsp;</span>'
                    for n in (cols or list(at)))
    size = (f" pd-m--{len(cols)}" if cols else "") + (" pd-m-wide" if cell_chars(x) > CELL_WIDE else "")
    unit = f' <span class="pd-path">({esc(label_unit(x))})</span>' if label_unit(x) else ""
    q = f'<span class="pd-m__q">{note}</span>' if note else ""
    return (f'<tr class="pd-r pd-r--m{" pd-r--in" if inside else ""}"><th scope="row">{ctx_label(x)}{unit}</th>'
            f'<td colspan="{span}"><span class="pd-m{size}">{cells}</span>{q}</td></tr>')


def lines_html(lines, notes, has_q, inside=False):
    """Lines in order; consecutive lines of cells share one header row when their columns fit."""
    out, i, span = [], 0, 3 if has_q else 2
    while i < len(lines):
        x = lines[i]
        if "ch" in x:
            out.append(row_html(x, notes[id(x)], has_q, inside))
            i += 1
            continue
        run = [x]
        while i + len(run) < len(lines) and lines[i + len(run)].get("lead") == x["lead"]:
            run.append(lines[i + len(run)])
        cols = sorted({n for r in run for n, _ in r["at"]})
        if len(run) < 2 or len(cols) > HEAD_COLS or len(cols) * max(map(cell_chars, run)) > HEAD_CHARS:
            cols = None
        if cols:
            head = "".join(f"<span>{cell_mark(x, n)}</span>" for n in cols)
            out.append(f'<tr class="pd-mh pd-mh--{len(cols)}" aria-hidden="true"><td></td><td colspan="{span}"><span class="pd-m pd-m--{len(cols)}">{head}</span></td></tr>')
        out += [cells_html(r, notes[id(r)], cols, span, inside) for r in run]
        i += len(run)
    return "".join(out)


def names_html(names, note, has_q):
    """Parts whose only change is the same: the change once, then their names."""
    ch, op = names[0][1], row_op(names[0][1])
    x = {"ch": ch, "parts": label_parts(ch)}
    shown = [part_name(n) for n, _ in names]
    lis = []
    for (raw, c), name in zip(names, shown):
        if shown.count(name) > 1 and _RAW_ID.match(raw):
            name = raw
        title = f' title="{esc(raw)}"' if name != raw else ""
        text = breakable(name)
        if c.get("_anchor"):
            text = f'<span id="{esc(c["_anchor"])}">{text}</span>'
        lis.append(f'<li id="{esc(c["id"])}" data-n="{esc(status(c))}"{title}>{text}</li>')
    label = label_html(x["parts"])
    if op != "changed" or is_counted(ch):
        label = f'<span class="pd-l">{op_mark(op) if op != "changed" else ""}{label} <span class="pd-count">×{len(names)}</span></span>'
    else:
        label = f'<span class="pd-l">{label} <span class="pd-count">×{len(names)}</span></span>{value_line(ch)}'
    q = f'<td class="pd-q">{note}</td>' if has_q and note else ""
    return (f'<tr class="pd-r pd-r--l"><th scope="row" colspan="{3 if q or not has_q else 4}">{label}'
            f'<ul class="pd-names">{"".join(lis)}</ul></th>{q}</tr>')


def table_html(b, p, e, rows, has_notes, caption):
    seen = e.setdefault("_seen", set())
    parts = parts_of(rows)
    notes = {}
    for part in parts:
        part["blocks"] = headed(part["lines"]) if "lines" in part else []
        if has_notes:
            for _, lines in part["blocks"]:
                for x in lines:
                    notes[id(x)] = line_note(p, x, e["name"], seen)
            if "names" in part:
                texts = [line_note(p, {"ch": ch}, e["name"], seen) for _, ch in part["names"]]
                part["note"] = "<br>".join(OrderedDict.fromkeys(t for t in texts if t))
        else:
            notes.update((id(x), "") for _, lines in part["blocks"] for x in lines)
    # The notes column takes its width only when a row has something in it.
    has_q = any(notes.get(id(x)) for part in parts for _, lines in part["blocks"] for x in lines if "ch" in x)
    has_q = has_q or any(part.get("note") for part in parts)
    cells = any("at" in x for part in parts for _, lines in part["blocks"] for x in lines)
    head = ('<th scope="col">Change</th><th scope="col">Before</th><th scope="col">After</th>'
            + ('<th scope="col">Official notes</th>' if has_q else ""))
    span = 4 if has_q else 3
    bodies = []
    for part in parts:
        src, slot = sec_meta(b, p, part["rows"])
        out = [names_html(part["names"], part.get("note", ""), has_q)] if "names" in part else []
        for path, lines in part["blocks"]:
            if path:
                out.append(f'<tr class="pd-gh"><th scope="rowgroup" colspan="{span}">{label_html(path)}</th></tr>')
            out.append(lines_html(lines, notes, has_q, bool(path)))
        sec = ""
        if part["name"]:
            tile = ""
            if src:
                tile = (f'<img class="pd-tile" src="{esc(src)}" width="28" height="28" alt="" loading="lazy" decoding="async">')
            slot_html = f'<span class="pd-slot">Ability {slot}</span>' if slot else ""
            name = part_name(part["name"])
            title = f' title="{esc(part["name"])}"' if name != part["name"] else ""
            own = part["rows"][0].get("_anchor")
            at = f' id="{esc(own)}"' if own else ""
            sec = (f'<tr class="pd-sec"{at}><th scope="colgroup" colspan="{span}"><span class="pd-sec__in">{tile}'
                   f'<span class="pd-sec__n"{title}>{breakable(name)}</span>{slot_html}</span></th></tr>')
        bodies.append(f"<tbody>{sec}{''.join(out)}</tbody>")
    cols = '<col class="pd-c-l"><col class="pd-c-old">' + ('<col class="pd-c-new"><col>' if has_q else "<col>")
    return (f'<table class="pd-t{" pd-t--q" if has_q else ""}{" pd-t--m" if cells else ""}"><caption class="vh">{esc(caption)}</caption>'
            f'<colgroup>{cols}</colgroup><thead class="vh"><tr>{head}</tr></thead>{"".join(bodies)}</table>')


# Entries of the game's own files are named "Thing (kind)". Small ones share one section, named
# after the kind, where each is a part.
KINDS = {"map object": "Map objects", "NPC": "NPCs", "modifier": "Modifiers", "in development": "Heroes in development"}
SMALL_ENTRY = 2


def fold_entries(ents):
    """General's entries, with the small ones of a kind as one entry when there are several. Their
    names and ids stay, on the parts of that entry."""
    def kind(e):
        m = re.match(rf"^(.*) \(({"|".join(KINDS)})\)$", e["name"])
        small = e["count"] <= SMALL_ENTRY and not e["folded"] and not (e["rows"] and e["internal"])
        return m.groups() if m and small else None
    kinds = [kind(e) for e in ents]
    n = [k[1] for k in kinds if k]
    made, out = {}, []
    for e, k in zip(ents, kinds):
        if not k or n.count(k[1]) < SAME_LIMIT:
            out.append(e)
            continue
        name = KINDS[k[1]]
        big = made.get(name)
        if big is None:
            big = made[name] = dict(e, key="pd-" + anchor(name), id="pd-" + anchor(name), name=name,
                                    rows=[], internal=[], buffs=0, nerfs=0, count=0, icon="")
            out.append(big)
        for x in ("count", "buffs", "nerfs"):
            big[x] += e[x]
        for x in ("rows", "internal"):
            big[x] += [dict(ch, section=e["key"], section_name=k[0], _anchor=e["id"]) for ch in e[x]]
    return out


VERDICTS = {"buff": ("buff", "▲", "buff"), "nerf": ("nerf", "▼", "nerf"), "mixed": ("mixed", "◆", "mixed")}


def analysis(p):
    """The automatic analysis block, if the data has one: {headline, summary, game_wide, heroes}."""
    a = p.get("ai")
    return a if isinstance(a, dict) else {}


def verdict_of(p, e):
    """The analysis' verdict for a hero: (kind, text, why), or None."""
    for h in analysis(p).get("heroes") or []:
        if isinstance(h, dict) and h.get("id") == e["key"] and h.get("verdict") in VERDICTS:
            kind, _, word = VERDICTS[h["verdict"]]
            size = h.get("size") if h.get("size") in ("small", "medium", "large") else ""
            text = f"{size} {word}".strip() if kind != "mixed" else "mixed" + (f", {size}" if size else "")
            return kind, text[:1].upper() + text[1:], str(h.get("why") or "").strip()
    return None


def tally_html(e, verdict=None):
    parts = []
    if verdict:
        kind, text, _ = verdict
        glyph = VERDICTS[kind][1]
        parts.append(f'<span class="pd-verdict pd-v-{kind}"><span aria-hidden="true">{glyph}</span> {esc(text)}</span>')
    else:
        if e["buffs"]:
            parts.append(f'<span class="pd-buff"><span aria-hidden="true">▲</span> {e["buffs"]}<span class="vh"> better</span></span>')
        if e["nerfs"]:
            parts.append(f'<span class="pd-nerf"><span aria-hidden="true">▼</span> {e["nerfs"]}<span class="vh"> worse</span></span>')
    parts.append(f'<span class="pd-count">{count(e["count"], "change")}</span>')
    return f'<span class="pd-tally">{"".join(parts)}</span>'


def entity_html(b, p, e, has_notes, is_open):
    cat = esc(e["cat"])
    if e["group"] == "items":
        # The category is a thin edge on the icon, or a dot without one, and always a word too.
        ident = (f'<img class="pd-face pd-face--{cat}" src="{esc(e["icon"])}" width="32" height="32" alt="" '
                 'loading="lazy" decoding="async">' if e["icon"]
                 else f'<span class="pd-sw pd-sw--{cat}" aria-hidden="true"></span>')
        meta = e["cat_name"] + (f", tier {e['tier']}" if e["tier"] else "")
    else:
        ident = (f'<img class="pd-face" src="{esc(e["icon"])}" width="32" height="32" alt="" loading="lazy" decoding="async">'
                 if e["icon"] else "")
        meta = "New hero" if e["new"] and e["group"] == "heroes" else ""
    meta_html = f'<span class="pd-meta-i">{esc(meta)}</span>' if meta else ""
    verdict = verdict_of(p, e) if e["group"] == "heroes" else None
    why = verdict[2] if verdict else ""
    body = f'<p class="pd-why">{esc(why)}</p>' if why else ""
    if e["rows"]:
        body += table_html(b, p, e, e["rows"], has_notes, f'{e["name"]}: {count(len(e["rows"]), "change")}')
    for rows, word in ((e["internal"], "internal value"), (e["folded"], "shared change")):
        if rows:
            inner = table_html(b, p, e, rows, has_notes, f'{e["name"]}: {word}s')
            body += f'<details class="pd-int fold"><summary><span>{count(len(rows), word)}</span></summary>{inner}</details>'
    if e["group"] == "heroes" and HERO_SLUGS.get(e["key"]):
        body += (f'<p class="pd-hlink"><a class="textlink" href="{HERO_PATH}/{HERO_SLUGS[e["key"]]}">'
                 f'Every {esc(e["name"])} change, patch by patch</a></p>')
    key = f' data-e="{esc(short_key(e["key"]))}"' if e["group"] == "heroes" else ""
    # The reason shows under the name while the section is closed, and above the rows once it is
    # open, so the name row that stays in view while scrolling is one line.
    why_closed = f'<span class="pd-why pd-why--closed">{esc(why)}</span>' if why else ""
    return (
        f'<details class="pd-ent fold{" pd-ent--face" if ident and e["group"] != "items" else ""}" id="{e["id"]}" '
        f'data-g="{e["group"]}"{key}{" open" if is_open else ""}>'
        f'<summary class="pd-ent__h">{ident}<h3>{esc(e["name"])}</h3>{meta_html}{tally_html(e, verdict)}'
        f'<span class="qa__mark" aria-hidden="true"></span>{why_closed}</summary>'
        f'<div class="pd-ent__b">{body}</div></details>')


def global_html(v, lead=""):
    if not v["global"]:
        return ""
    lis = []
    for g in v["global"]:
        value = f' <b>{esc(g["value"])}</b>' if g["value"] else ""
        lis.append(f'<li id="{esc(g["id"])}"><span class="pd-glob__l">{esc(g["label"])}{value}{dir_mark(g.get("direction"))}</span>'
                   f'<span class="pd-glob__s">{esc(g["scope"])}</span></li>')
    lead_html = f'<p class="pd-glob__p">{esc(lead)}</p>' if lead else ""
    return (f'<section class="pd-glob" id="pd-glob" aria-labelledby="pd-glob-h">'
            f'<h3 id="pd-glob-h">Changes many heroes share</h3>{lead_html}<ul>{"".join(lis)}</ul></section>')


def sigil_block(dl_choice):
    return f"""<section class="getit pd-sigil" aria-labelledby="pd-sigil-h">
  <div class="getit__main">
    <h2 id="pd-sigil-h" class="heading">Game updates break mods.</h2>
    <p class="getit__line">Sigil checks your installed mods after each Deadlock update and puts back the gameinfo.gi line that loads them.</p>
  </div>
  <div class="getit__act">{dl_choice("patches")}<a class="textlink" href="{AFTER_UPDATE}">Why mods stop working after an update</a></div>
</section>"""


def page_head(b, title, description, path, md_path, jsonld, noindex=False, og_type="website"):
    out = b.head(title, description, path, md_path, jsonld, og_type=og_type,
                 robots="noindex,follow" if noindex else "index")
    extra = (f'<link rel="stylesheet" href="/patches.css">\n'
             f'<link rel="alternate" type="application/atom+xml" title="Deadlock patch diffs" href="{FEED_PATH}">\n'
             f'<script defer src="/patches.js"></script>\n')
    return out.replace('<link rel="stylesheet" href="/styles.css">\n',
                       '<link rel="stylesheet" href="/styles.css">\n' + extra, 1)


def crumbs(items):
    lis = "".join(
        f'<li><span aria-current="page">{esc(t)}</span></li>' if i == len(items) - 1
        else f'<li><a href="{href}">{esc(t)}</a></li>'
        for i, (href, t) in enumerate(items))
    return f'<nav class="crumbs" aria-label="Breadcrumb"><ol>{lis}</ol></nav>'


def filter_bar(heroes, flagged=0, what="changes", search=True):
    """The filter: all or my heroes, the notes exception when there is one, and a text search.
    Shown only with script, since it does nothing without it."""
    names = "|".join(f"{k}:{n}" for k, n in heroes)
    seg = ('<button type="button" class="seg__b" data-f="all" aria-pressed="true">All</button>'
           '<button type="button" class="seg__b" data-f="mine" aria-pressed="false">My heroes</button>')
    if flagged:
        seg += (f'<button type="button" class="seg__b" data-f="not_in_notes" aria-pressed="false">'
                f'Not in notes <span>{flagged}</span></button>')
    field = (f'<div class="field"><label class="vh" for="pd-q">Filter by hero, ability, item or stat</label>'
             f'<input class="field__in" id="pd-q" type="search" placeholder="Filter: hero, ability, item or stat" '
             f'autocomplete="off" spellcheck="false" enterkeyhint="search">'
             f'<button type="button" class="field__x" aria-label="Clear the filter" hidden></button></div>'
             if search else "")
    return (f'<div class="pd-tools" role="search" aria-label="Filter {what}" data-heroes="{esc(names)}">'
            f'<div class="pd-bar"><div class="seg" role="group" aria-label="Show">{seg}</div>'
            f'<button type="button" class="linkbtn" data-pick aria-expanded="false" aria-controls="pd-pick">Choose heroes</button></div>'
            f'<div class="pd-find">{field}<p class="pd-status" aria-live="polite"></p></div>'
            f'<div class="pd-pick" id="pd-pick" hidden></div></div>')


# ---------------------------------------------------------------- one patch

# A files-only update with fewer structural rows than this, and no post from Valve, has too little
# on its page to be worth a search result: it stays linked and crawlable, but is "noindex,follow"
# and left out of the sitemap.
THIN_MECHANIC = 5


def indexable(p):
    """Whether a patch page should be in search results (see THIN_MECHANIC)."""
    if p.get("kind") != "files-only" or official(p):
        return True
    return (p.get("counts") or {}).get("mechanic", 0) >= THIN_MECHANIC


def lead_heroes(p, v):
    """The heroes an update changed, the largest change first when the analysis sized them, else
    in the order new, removed, buffed, nerfed, adjusted. Names only, each once."""
    size = {h.get("id"): {"large": 0, "medium": 1, "small": 2}.get(h.get("size"), 3)
            for h in analysis(p).get("heroes") or [] if isinstance(h, dict)}
    order = {"added": 0, "removed": 1, "buffed": 2, "nerfed": 3, "adjusted": 4}
    seen, out = set(), []
    for k, _, _ in WHO:
        for e in v["who"].get(k) or []:
            if e["name"] not in seen:
                seen.add(e["name"])
                out.append((size.get(e.get("key"), 3), order[k], e["name"]))
    return [n for _, _, n in sorted(out, key=lambda t: (t[0], t[1]))]


def _post_title(p):
    t = str((official(p) or {}).get("title") or "").strip()
    return re.sub(r"\s+", " ", t)


def patch_title(p, v=None):
    """The <title>: the date, then what the update did (from the data only), then the build."""
    v = v or {"who": {}, "groups": {}}
    day = short_date(p["date"])
    names = lead_heroes(p, v)
    items = len((v.get("groups") or {}).get("items") or [])
    post = _post_title(p)
    if p.get("kind") == "notes-only":
        return f"Deadlock update {day}: {post or 'post from Valve'} (build {p['build']})"
    if p.get("kind") == "files-only":
        return f"Deadlock build {p['build']}, {day}: game file changes, no value changes"
    if len(names) > 3:
        lead = f"{names[0]}, {names[1]} and {len(names) - 2} more heroes"
    elif names:
        lead = (names[0] if len(names) == 1 else ", ".join(names[:-1]) + " and " + names[-1]) + " changed"
    elif post:
        lead = post
    elif items:
        lead = f"{count(items, 'item')} changed"
    else:
        lead = "game value changes"
    return f"Deadlock patch notes {day}: {lead} (build {p['build']})"


def patch_description(p, v=None):
    """The meta description: the analysis headline (when stored) or Valve's post title, then the
    counts. Built from the data only, so two builds give the same text."""
    c = p["counts"]
    head = str(analysis(p).get("headline") or "").strip().rstrip(".")
    post = _post_title(p)
    lead = f"{head}. " if head else (f"Valve's post: {post}. " if post else "")
    if p.get("kind") == "notes-only":
        return (f"{lead}Deadlock update of {long_date(p['date'])} (build {p['build']}): Valve's post, "
                f"with no change to the hero, ability or item values in the game files.")
    if p.get("kind") == "files-only":
        return (f"{lead}Deadlock build {p['build']} on {long_date(p['date'])} changed game data files "
                f"but no hero, ability or item values. The changed files and entries, read from the game files.")
    who = []
    if c.get("heroes"):
        who.append(count(c["heroes"], "hero", "heroes"))
    if c.get("items"):
        who.append(count(c["items"], "item"))
    tail = f" to {' and '.join(who)}" if who else ""
    if checked(p):
        check = (f"; {count(c['not_in_notes'], 'change')} not in Valve's notes." if c.get("not_in_notes")
                 else ", checked against Valve's notes.")
    else:
        check = "." if official(p) else ". No patch notes on Steam for this build."
    return (f"{lead}Build {p['build']}, {short_date(p['date'])}: {count(c['changes'], 'change')}{tail}, "
            f"old to new from the game files{check}")


def lead_sentence(p):
    """The page's first line: a plain, quotable statement of what the update did."""
    c = p["counts"]
    day = long_date(p["date"])
    if p.get("kind") == "notes-only":
        post = _post_title(p)
        return (f"On {day} Valve posted {chr(8220)}{post}{chr(8221)} for Deadlock; build {p['build']} "
                "changed no hero, ability or item value in the game files." if post else
                f"On {day} Valve posted about Deadlock; build {p['build']} changed no hero, ability or item value.")
    if p.get("kind") == "files-only" or not p.get("changes"):
        return (f"On {day} Deadlock build {p['build']} changed game data files but no hero, ability or "
                "item value.")
    who = []
    if c.get("heroes"):
        who.append(count(c["heroes"], "hero", "heroes"))
    if c.get("items"):
        who.append(count(c["items"], "item"))
    tail = f" to {' and '.join(who)}" if who else ""
    return f"On {day} Deadlock build {p['build']} made {count(c['changes'], 'change')}{tail}."


def tally_line(p, v):
    c = p["counts"]
    bits = [f'<b>{count(c["changes"], "change")}</b>']
    if c.get("buffs"):
        bits.append(f'<span class="pd-buff"><span aria-hidden="true">▲</span> {c["buffs"]:,} better</span>')
    if c.get("nerfs"):
        bits.append(f'<span class="pd-nerf"><span aria-hidden="true">▼</span> {c["nerfs"]:,} worse</span>')
    if c.get("added"):
        bits.append(f'{c["added"]:,} added')
    if c.get("removed"):
        bits.append(f'{c["removed"]:,} removed')
    if checked(p) and c.get("not_in_notes"):
        bits.append(f'<span class="pd-flag" title="{esc(NOT_IN_NOTES)}">{c["not_in_notes"]:,} not in notes</span>')
    return '<p class="pd-tallyline">' + "".join(f"<span>{x}</span>" for x in bits) + "</p>"


def file_line(f):
    """One changed file as (name, what it is and how it changed)."""
    if not isinstance(f, dict):
        return str(f), ""
    name = str(f.get("file") or f.get("path") or f.get("name") or "")
    about = ", ".join(str(x) for x in (f.get("about"), f.get("status")) if x)
    return name, about


def extras_html(p, matched):
    """What an update has besides value rows: Valve's other lines, and the files that changed."""
    out = []
    lines = [(i, t) for i, t in enumerate(note_lines(p)) if i not in matched and t not in matched]
    on = official(p) or {}
    if lines:
        lis = "".join(f"<li>{esc(t)}</li>" for _, t in lines)
        src = f'<p class="pd-more__src"><a href="{esc(on["url"])}">Valve\'s post on Steam</a></p>' if on.get("url") else ""
        head = "From the official notes" if not p.get("changes") else "Also in the official notes"
        out.append(f'<details class="pd-more fold"{" open" if len(lines) <= 12 else ""}><summary><h2>{head}</h2>'
                   f'<span class="pd-count">{count(len(lines), "line")}</span><span class="qa__mark" aria-hidden="true"></span></summary>'
                   f'<div class="pd-more__b"><ul class="pd-lines">{lis}</ul>{src}</div></details>')
    files = [file_line(f) for f in p.get("files") or [] if file_line(f)[0]]
    if files:
        lis = "".join(f"<li><code>{esc(n)}</code>{': ' + esc(a) if a else ''}</li>" for n, a in files[:200])
        more = f"<p>And {len(files) - 200:,} more.</p>" if len(files) > 200 else ""
        out.append(f'<details class="pd-more fold"><summary><h2>What changed in the files</h2>'
                   f'<span class="pd-count">{count(len(files), "file")}</span><span class="qa__mark" aria-hidden="true"></span></summary>'
                   f'<div class="pd-more__b"><ul class="pd-files">{lis}</ul>{more}</div></details>')
    return "".join(out)


def nearby(patches, i, each=6):
    lo, hi = max(0, i - each), min(len(patches), i + each + 1)
    return patches[lo:hi]


def build_patch(b, p, patches, i, heroes, pages_header, pages_footer):
    newer = patches[i - 1] if i > 0 else None
    older = patches[i + 1] if i + 1 < len(patches) else None
    on = official(p)
    has_notes = checked(p)
    c = p["counts"]
    path = f"/patches/{p['id']}"
    v = view(b, p)
    ai = analysis(p)
    is_open = v["shown"] + v["internal"] <= OPEN_LIMIT
    body, rail = [], []
    matched = set()
    for ch in p.get("changes", []):
        n = ch.get("note")
        if isinstance(n, (int, str)) and not isinstance(n, bool):
            matched.add(n)
    for gkey, ents in v["groups"].items():
        glob = global_html(v, str(ai.get("game_wide") or "").strip()) if gkey == "general" else ""
        if not ents and not glob:
            continue
        gname = GROUP_NAMES.get(gkey, gkey.title())
        n = sum(e["count"] for e in ents)
        shown = fold_entries(ents) if gkey == "general" else ents
        parts = "".join(entity_html(b, p, e, has_notes, is_open) for e in shown)
        if gkey == "general":
            # Unreleased heroes, neutral camps and other game objects are named "Thing (kind)".
            # On a large update there are dozens; they sit behind one closed row so the update's
            # own general changes stay readable.
            tail = [e for e in ents if e["name"].rstrip().endswith(")")]
            if len(tail) > TAIL_LIMIT:
                core = [e for e in ents if e not in tail]
                rest = fold_entries(tail)
                tn = sum(e["count"] for e in tail)
                parts = ("".join(entity_html(b, p, e, has_notes, is_open) for e in core)
                         + f'<details class="pd-tail fold"><summary class="pd-ent__h"><h3>Other game data</h3>'
                         f'<span class="pd-count">{count(len(tail), "entry", "entries")}, {count(tn, "change")}</span>'
                         f'<span class="qa__mark" aria-hidden="true"></span></summary>'
                         f'<div class="pd-tail__b">'
                         + "".join(entity_html(b, p, e, has_notes, False) for e in rest) + "</div></details>")
        noun = {"heroes": ("hero", "heroes"), "items": ("item", "items")}.get(gkey)
        tail = f'<span class="pd-count">{count(len(ents), *noun)}</span>' if noun else ""
        body.append(f'<section class="pd-group" id="pd-g-{gkey}" data-g="{gkey}" aria-labelledby="pd-g-{gkey}-h">'
                    f'<h2 class="pd-group__h" id="pd-g-{gkey}-h">{gname}{tail}</h2>'
                    f'{glob}{parts}</section>')
        rail.append(f'<li class="pd-toc__g"><a href="#pd-g-{gkey}">{gname}</a><span>{n:,}</span></li>')
        if gkey == "heroes":
            rail += [f'<li data-t="{e["id"]}"><a href="#{e["id"]}">{esc(e["name"])}</a><span>{e["count"]}</span></li>'
                     for e in ents]
    extras = extras_html(p, matched)

    if on:
        word = "Official notes" if has_notes else "Valve's post on Steam"
        notes_line = (f'{word}: <a class="textlink" href="{esc(on["url"])}">{esc(on.get("title") or "on Steam")}</a>'
                      if on.get("url") else f'{word}: {esc(on.get("title") or "")}')
    else:
        notes_line = "No notes on Steam."
    none_line = "" if p.get("changes") else '<p class="pd-sub">No hero, ability or item value changed.</p>'
    legend = ""
    if p.get("changes"):
        legend = ('<p class="pd-legend"><span><span class="pd-buff" aria-hidden="true">▲</span> better</span>'
                  '<span><span class="pd-nerf" aria-hidden="true">▼</span> worse</span></p>')
    ai_html = ""
    if ai.get("headline") or ai.get("summary"):
        ai_html = ('<section class="pd-ai" aria-labelledby="pd-ai-h"><p class="pd-ai__tag" id="pd-ai-h">Automatic analysis</p>'
                   + (f'<p class="pd-ai__h">{esc(ai["headline"])}</p>' if ai.get("headline") else "")
                   + (f'<p class="pd-ai__s">{esc(ai["summary"])}</p>' if ai.get("summary") else "")
                   + "</section>")
    made = [("Source", f'Valve\'s game files in <a href="{GAME_REPO}">GameTracking-Deadlock</a>: '
                       f'<a href="{esc(p["source"]["compare"])}">this build\'s file changes</a>, seen {esc(utc_time(p["time"]))}. '
                       f'<a href="{DATA_URL}/{p["id"]}.json">Raw data</a>.')]
    if has_notes:
        made.append(("Official notes", "Grey text beside a change is Valve's own line for it. \"Not in notes\" marks a "
                                       "change no line of the notes mentions (automatic check)."))
    elif not on:
        made.append(("Official notes", f'Valve posted none on Steam for this build. They may be on the '
                                       f'<a href="{FORUM}">official forum</a>.'))
    if p.get("changes"):
        made.append(("Better and worse", "Marked only on stats with a clear direction, such as cooldown or damage."))
        made.append(("Upgrades", "T1 to T3 are an ability's upgrades. Their values are the upgrade's own bonus."))
    if ai:
        model = f' ({esc(ai["model"])})' if ai.get("model") else ""
        made.append(("Automatic analysis", f"A language model{model} writes the headline, the summary and each hero's "
                                           "verdict from the changes on this page and Valve's notes. The numbers come "
                                           "from the game files."))
    if p.get("changes"):
        made.append(("My heroes", "Your pick is kept in this browser and sent nowhere."))
    made.append(("Valve", "Deadlock, its data and names belong to Valve. Sigil is not affiliated with Valve."))
    made_html = ('<details class="pd-more pd-made fold" id="made"><summary><h2>How this is made</h2>'
                 '<span class="qa__mark" aria-hidden="true"></span></summary><div class="pd-more__b"><dl class="pd-dl">'
                 + "".join(f"<div><dt>{t}</dt><dd>{d}</dd></div>" for t, d in made)
                 + '</dl></div></details>')
    near = nearby(patches, i)
    picks = "".join(
        f'<li><a href="/patches/{q["id"]}"{" aria-current=\"page\"" if q is p else ""}>{esc(short_date(q["date"]))}'
        f'<span>build {q["build"]}</span></a></li>' for q in near)
    step = []
    if older:
        step.append(f'<a class="pd-step" href="/patches/{older["id"]}" rel="prev" aria-label="Older update, {esc(short_date(older["date"]))}"><span aria-hidden="true">‹</span></a>')
    step.append(f'<details class="pd-when" data-pop><summary>Other updates</summary>'
                f'<div class="pd-when__p"><ul>{picks}</ul><a class="textlink" href="/patches">All updates</a></div></details>')
    if newer:
        step.append(f'<a class="pd-step" href="/patches/{newer["id"]}" rel="next" aria-label="Newer update, {esc(short_date(newer["date"]))}"><span aria-hidden="true">›</span></a>')
    pager = []
    if older:
        pager.append(f'<a class="pd-pager__a" href="/patches/{older["id"]}" rel="prev"><span>Older</span>{esc(short_date(older["date"]))}, build {older["build"]}</a>')
    if newer:
        pager.append(f'<a class="pd-pager__a pd-pager__a--next" href="/patches/{newer["id"]}" rel="next"><span>Newer</span>{esc(short_date(newer["date"]))}, build {newer["build"]}</a>')

    title = patch_title(p, v)
    desc = patch_description(p, v)
    modified = max(p["time"], (on or {}).get("posted") or p["time"])
    about = [{"@type": "VideoGame", "name": "Deadlock", "publisher": {"@type": "Organization", "name": "Valve"}}]
    jsonld = [
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": 1, "name": "Sigil", "item": b.SITE + "/"},
            {"@type": "ListItem", "position": 2, "name": "Deadlock patch diffs", "item": b.SITE + "/patches"},
            {"@type": "ListItem", "position": 3, "name": long_date(p["date"]), "item": b.SITE + path}]},
        {"@type": "TechArticle", "headline": title[:110],
         "description": desc, "inLanguage": "en", "datePublished": p["time"], "dateModified": modified,
         "author": {"@type": "Organization", "@id": b.SITE + "/#org", "name": "Sigil", "url": b.SITE + "/"},
         "publisher": {"@type": "Organization", "@id": b.SITE + "/#org", "name": "Sigil", "url": b.SITE + "/",
                       "logo": {"@type": "ImageObject", "url": b.SITE + "/apple-touch-icon.png"}},
         "image": b.SITE + "/img/og-v2.jpg",
         "mainEntityOfPage": b.SITE + path,
         "isBasedOn": p["source"]["compare"],
         "isPartOf": {"@id": b.SITE + "/patches#dataset"},
         "about": about},
    ]
    if p.get("changes"):
        jsonld.append({
            "@type": "Dataset", "name": f"Deadlock build {p['build']} value changes ({long_date(p['date'])})",
            "description": f"Every value Deadlock build {p['build']} changed in the game's hero, ability and item "
                           f"data, compared with build {p['previous_build']}: old value, new value, unit, "
                           "direction and whether Valve's notes mention it.",
            "url": b.SITE + path, "isAccessibleForFree": True, "inLanguage": "en",
            "creator": {"@id": b.SITE + "/#org"}, "isPartOf": {"@id": b.SITE + "/patches#dataset"},
            "creditText": "Sigil (sigilmods.app); game data by Valve",
            "temporalCoverage": p["date"], "dateModified": modified, "about": about,
            "distribution": [{"@type": "DataDownload", "encodingFormat": "application/json",
                              "contentUrl": f"{b.SITE}{DATA_URL}/{p['id']}.json"}]})
    who = who_html(v)
    items_n = len(v["groups"].get("items") or [])
    if who and items_n:
        who = who.replace("</dl>", f'<div class="pd-who__g"><dt class="pd-who__l">Items</dt><dd><a class="chip" '
                                   f'href="#pd-g-items">{count(items_n, "item")} changed</a></dd></div></dl>', 1)
    glance = (f'<section class="pd-glance" aria-labelledby="pd-who-h"><h2 class="vh" id="pd-who-h">Who changed</h2>{who}</section>'
              if who else "")
    bar = filter_bar(heroes, c.get("not_in_notes", 0) if has_notes else 0) if p.get("changes") else ""
    toggle = ('<button type="button" class="linkbtn pd-all" data-all hidden>Open all</button>'
              if len(body) and not is_open else "")
    out = [page_head(b, title, desc, path, f"{path}.md", jsonld, noindex=not indexable(p), og_type="article"),
           pages_header]
    out.append(f"""<main id="main">
  <article class="pd wrap split" aria-labelledby="page-title">
    <aside class="rail">{f'<nav class="pd-toc" aria-labelledby="pd-toc-h"><p class="toc__h" id="pd-toc-h">In this update</p><ul>{"".join(rail)}</ul></nav>' if rail else ""}</aside>
    <div class="col">
      <div class="pd-top">{crumbs([("/", "Sigil"), ("/patches", "Patches"), (path, short_date(p["date"]))])}
        <nav class="pd-steps" aria-label="Other updates">{"".join(step)}</nav></div>
      <header class="pd-head">
        <h1 id="page-title" class="display">Deadlock patch, {esc(long_date(p["date"]))}</h1>
        <p class="pd-lead">{esc(lead_sentence(p))}</p>
        <p class="pd-sub">Build {p["build"]}, compared with build {p["previous_build"]}. {notes_line}</p>
        {none_line}{ai_html}
        {tally_line(p, v) if p.get("changes") else ""}
        {glance}
      </header>
      {bar}
      <div class="pd-main">
        {f'<div class="pd-key">{legend}{toggle}</div>' if legend or toggle else ""}
        {"".join(body)}
        {extras}
        <p class="pd-empty" hidden>No change matches the filter.</p>
        {made_html}
        <nav class="pd-pager" aria-label="Older and newer updates">{"".join(pager)}</nav>
      </div>
      {sigil_block(b.dl_choice)}
    </div>
  </article>
</main>
""")
    out.append(pages_footer)
    return "".join(out), patch_md(b, p, v, title, desc)


def patch_md(b, p, v, title, desc):
    on = official(p)
    lines = [f"# Deadlock patch, {long_date(p['date'])} (build {p['build']})", "", f"> {desc}", "",
             lead_sentence(p), ""]
    lines.append(f"Compared with build {p['previous_build']}. Data seen {utc_time(p['time'])}.")
    if on:
        lines.append(f"Official notes: [{on.get('title') or 'on Steam'}]({on.get('url') or FORUM})")
    else:
        lines.append(f"Valve posted no notes on Steam for this build ([official forum]({FORUM})).")
    c = p["counts"]
    lines += ["", f"{c['changes']} changes: {c.get('buffs', 0)} better, {c.get('nerfs', 0)} worse, "
              f"{c.get('added', 0)} added, {c.get('removed', 0)} removed"
              + (f", {c.get('not_in_notes', 0)} not in the official notes (automatic check)." if checked(p) else "."), ""]
    for k, title_, _ in WHO:
        es = v["who"].get(k) or []
        if es:
            lines.append(f"{title_}: {', '.join(e['name'] for e in es)}")
    if any(v["who"].values()):
        lines.append("")
    if v["global"]:
        lines.append("## All heroes\n")
        lines += [f"- {g['label']}{' ' + g['value'] if g['value'] else ''} ({g['scope']})".replace("−", "-")
                  for g in v["global"]]
        lines.append("")
    for gkey, ents in v["groups"].items():
        if not ents:
            continue
        lines.append(f"## {GROUP_NAMES.get(gkey, gkey)}\n")
        for e in ents:
            meta = (e["cat_name"] + (f", tier {e['tier']}" if e["tier"] else "")) if e["group"] == "items" else ""
            lines.append(f"### {e['name']}" + (f" ({meta})" if meta else "") + "\n")
            for part, rows in (("", e["rows"]), ("Internal values", e["internal"]),
                               ("Shared with many heroes", e["folded"])):
                if not rows:
                    continue
                if part:
                    lines.append(f"{part}:\n")
                for sname, srows in sections(rows):
                    if sname:
                        lines.append(f"{sname}:\n")
                    for ch in srows:
                        t = f" (upgrade {ch['tier']})" if ch.get("tier") else ""
                        if is_counted(ch) or row_op(ch) != "changed":
                            val = ""
                        else:
                            val = (f": {fmt(ch.get('old'), ch.get('unit', '')) or 'none'} to "
                                   f"{fmt(ch.get('new'), ch.get('unit', '')) or 'removed'}").replace("−", "-")
                        flag = " (not in the official notes)" if status(ch) == "not_in_notes" else ""
                        lines.append(f"- {ch.get('label', '')}{t}{val}{flag}")
                    lines.append("")
    extra = note_lines(p)
    if extra and not p.get("changes"):
        lines += ["## From the official notes", ""] + [f"- {t}" for t in extra] + [""]
    lines += [f"Data: {b.SITE}{DATA_URL}/{p['id']}.json", f"Game files: {p['source']['compare']}", "",
              "## Game updates break mods", "",
              "Sigil checks your installed mods after each Deadlock update and puts back the gameinfo.gi "
              f"line that loads them. [Why mods stop working after an update]({b.SITE}{AFTER_UPDATE})",
              "", b.dl_markdown(), "", "---", "", NOT_AFFILIATED, ""]
    return "\n".join(lines)


NOT_AFFILIATED = ("Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data "
                  "and names are Valve's; values here are read from the game files as published.")


# ---------------------------------------------------------------- index

def update_lines(p, v):
    """Three to five short lines that say what an update did, from what the data knows."""
    c = p["counts"]
    head = str(analysis(p).get("headline") or "").strip()
    out = ([head] if head else []) + [f"{g['label']}{' ' + g['value'] if g['value'] else ''}" for g in v["global"][:3]]
    if not p.get("changes"):
        out += note_lines(p)[:5 - len(out)]
        files = len(p.get("files") or [])
        if not out and files:
            out.append(f"{count(files, 'file')} changed, no hero or item values")
        return out[:5]
    new = [e["name"] for e in v["who"].get("added") or []]
    if new:
        out.append("New: " + ", ".join(new))
    # Heroes and items with changes of their own: a change every hero shares is said above.
    parts = []
    heroes, items = len(v["groups"].get("heroes") or []), len(v["groups"].get("items") or [])
    if heroes:
        parts.append(count(heroes, "hero", "heroes"))
    if items:
        parts.append(count(items, "item"))
    if v["groups"].get("general") and not parts:
        parts.append("game values")
    out.append(f"{count(c['changes'], 'change')}" + (": " + ", ".join(parts) if parts else ""))
    if checked(p) and c.get("not_in_notes"):
        out.append(f"{count(c['not_in_notes'], 'change')} not in the official notes")
    return out[:5]


def index_row(b, p):
    v = view(b, p)
    on = official(p)
    href = f"/patches/{p['id']}"
    if on:
        title = esc(on.get("title") or "Official notes")
        post = f'<a class="pd-up__src" href="{esc(on["url"])}">Valve\'s post</a>' if on.get("url") else ""
    else:
        title, post = '<span class="pd-none">No notes on Steam</span>', ""
    lines = "".join(f"<li>{esc(t)}</li>" for t in update_lines(p, v))
    heroes = " ".join(sorted({short_key(e["key"]) for es in v["who"].values() for e in es if e.get("key")}))
    who = who_html(v, False, CHIP_LIMIT, "pd-who pd-who--row")
    return (
        f'<tr class="pd-up" data-h="{esc(heroes)}">'
        f'<th scope="row"><a class="pd-up__d" href="{href}">{esc(short_date(p["date"]))}</a>'
        f'<span class="pd-up__b">Build {p["build"]}</span>{when_html(p.get("time"))}</th>'
        f'<td class="pd-up__s"><p class="pd-up__t">{title}{post}</p><ul>{lines}</ul></td>'
        f'<td class="pd-up__w">{who}</td></tr>')


def build_index(b, patches, heroes, pages_header, pages_footer, hero_index=(), later=()):
    by_month = OrderedDict()
    for p in patches:
        by_month.setdefault(p["date"][:7], []).append(p)
    years = OrderedDict()
    blocks = []
    for n, (month, ps) in enumerate(by_month.items()):
        y, m = month.split("-")
        first = y not in years
        years[y] = years.get(y, 0) + len(ps)
        total = sum(p["counts"]["changes"] for p in ps)
        name = f"{MONTHS[int(m) - 1]} {y}"
        rows = "".join(index_row(b, p) for p in ps)
        blocks.append(
            f'<details class="pd-month fold"{f" id=\"y{y}\"" if first else ""}{" open" if n < OPEN_MONTHS else ""}>'
            f'<summary><h2>{name}</h2><span class="pd-count">{count(len(ps), "update")}, {count(total, "change")}</span>'
            f'<span class="qa__mark" aria-hidden="true"></span></summary>'
            f'<table class="pd-ix"><caption class="vh">Deadlock updates in {name}, newest first</caption>'
            f'<colgroup><col class="pd-c-d"><col><col class="pd-c-w"></colgroup>'
            f'<thead class="vh"><tr><th scope="col">Update</th><th scope="col">Summary</th><th scope="col">Hero changes</th></tr></thead>'
            f'<tbody>{rows}</tbody></table></details>')
    latest = patches[0] if patches else None
    title = "Deadlock patch notes for every update, with changes not in Valve's notes"
    desc = ("Every Deadlock update since " + (short_date(patches[-1]["date"]) if patches else "2024")
            + ", read from the game files: each hero, ability and item value old to new, the changes "
            "Valve's notes do not mention, and each hero's history. Free JSON and feed.")
    total = sum(p["counts"]["changes"] for p in patches)
    first = patches[-1]["date"] if patches else ""
    jsonld = [
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": 1, "name": "Sigil", "item": b.SITE + "/"},
            {"@type": "ListItem", "position": 2, "name": "Deadlock patch diffs", "item": b.SITE + "/patches"}]},
        {"@type": "CollectionPage", "name": "Deadlock patch diffs", "url": b.SITE + "/patches",
         "description": desc, "inLanguage": "en",
         "dateModified": latest["time"] if latest else None},
        {"@type": "Dataset", "@id": b.SITE + "/patches#dataset", "name": "Deadlock patch diffs",
         "description": "Changes to Deadlock hero, ability and item values per game build, read from "
                        "the game files, with a check against Valve's patch notes.",
         "url": b.SITE + "/patches", "isAccessibleForFree": True,
         "creditText": "Sigil (sigilmods.app); game data by Valve",
         "creator": {"@type": "Organization", "@id": b.SITE + "/#org", "name": "Sigil", "url": b.SITE + "/"},
         "inLanguage": "en", "dateModified": latest["time"] if latest else None,
         "about": {"@type": "VideoGame", "name": "Deadlock", "publisher": {"@type": "Organization", "name": "Valve"}},
         "temporalCoverage": f"{first}/{latest['date']}" if latest else None,
         "distribution": [{"@type": "DataDownload", "encodingFormat": "application/json",
                           "contentUrl": b.SITE + DATA_URL + "/index.json"},
                          {"@type": "DataDownload", "encodingFormat": "application/atom+xml",
                           "contentUrl": b.SITE + FEED_PATH}]},
    ]
    facts = (f'{count(len(patches), "update")} since {esc(short_date(first))}. Newest: '
             f'<a href="/patches/{latest["id"]}">build {latest["build"]}, {esc(short_date(latest["date"]))}</a>.'
             if patches else "")
    if later:
        seen = "".join(
            f'<li><span class="pd-seen__b">Build {x["build"]}</span>{when_html(x["time"], "pd-seen__t")}'
            f'<span class="pd-seen__r">checked, no page</span></li>' for x in later)
        facts += (f'</p><div class="pd-seen"><p class="pd-seen__h">Newer builds with no value changes</p>'
                  f'<ul>{seen}</ul></div><p class="pd-method pd-method--end">')
    sample = f"{DATA_URL}/{latest['id']}.json" if latest else ""
    has_ai = any(analysis(p) for p in patches)
    ai_tag = '<p class="pd-ai__tag">Headlines and hero verdicts: automatic analysis</p>' if has_ai else ""
    ai_made = ("<div><dt>Automatic analysis</dt><dd>On recent updates a language model writes the headline, the summary and "
               "each hero's verdict from the changes and Valve's notes. The numbers come from the game files.</dd></div>"
               if has_ai else "")
    schema2 = (" Since schema 2 a patch also has <code>kind</code>, <code>summary</code>, <code>global</code>, "
               "<code>notes</code>, <code>files</code> and <code>entities</code>, and a change has <code>layer</code> "
               "(<code>value</code>, <code>mechanic</code> or <code>internal</code>) and <code>folded</code>."
               if any((p.get("schema") or 1) >= 2 for p in patches) else "")
    year_links = "".join(f'<li><a href="#y{y}">{y}</a><span>{n}</span></li>' for y, n in years.items())
    out = [page_head(b, title, desc, "/patches", "/patches.md", jsonld), pages_header]
    out.append(f"""<main id="main">
  <article class="pd wrap split" aria-labelledby="page-title">
    <aside class="rail"><nav class="pd-toc" aria-labelledby="pd-toc-h"><p class="toc__h" id="pd-toc-h">On this page</p>
      <ul>{year_links}<li class="pd-toc__g"><a href="#heroes">Changes by hero</a></li><li class="pd-toc__g"><a href="#method">How this is made</a></li><li><a href="#data">Use this data</a></li><li><a href="{FEED_PATH}">Atom feed</a></li></ul></nav></aside>
    <div class="col">
      {crumbs([("/", "Sigil"), ("/patches", "Patches")])}
      <header class="pd-head">
        <h1 id="page-title" class="display">Deadlock patch diffs</h1>
        <p class="pd-lede">Every Deadlock update: who changed, and each value old to new.</p>
        <p class="pd-method">{facts}</p>
      </header>
      {filter_bar(heroes, what="updates", search=False)}
      <div class="pd-months">
        {ai_tag}{"".join(blocks)}
        <p class="pd-empty" hidden>None of your heroes changed in any update listed here.</p>
      </div>
      {hero_hub_html(b, hero_index)}
      <p class="pd-method pd-undoc"><a class="textlink" href="{UNDOC_PATH}">Undocumented changes</a>: what Valve's notes on Steam do not mention, in one list.</p>
      <details class="pd-more pd-made fold" id="method"><summary><h2>How this is made</h2><span class="qa__mark" aria-hidden="true"></span></summary>
        <div class="pd-more__b"><dl class="pd-dl">
          <div><dt>Source</dt><dd>Valve's game files, published minutes after each update in <a href="{GAME_REPO}">GameTracking-Deadlock</a>. A job checks for a new build every 30 minutes and compares hero stats, weapons, abilities with their upgrades, and items with the build before.</dd></div>
          <div><dt>Names</dt><dd>From the game's own English text. Internal names appear only where the game has no player-facing one.</dd></div>
          <div><dt>Official notes</dt><dd>Valve's post on Steam for the same update, found by its time. Many small builds have none. Grey text beside a change is Valve's own line for it.</dd></div>
          <div><dt>Not in notes</dt><dd>An automatic check. A change is marked only when no line of the notes names its hero, ability or item with that stat or new value, and no game-wide line covers it. It says nothing about why a line is missing.</dd></div>
          <div><dt>Better and worse</dt><dd>Marked only on stats with a clear direction, such as cooldown or damage. Without an analysis, a hero counts as buffed or nerfed when every such change points the same way, and as adjusted otherwise.</dd></div>
          {ai_made}<div><dt>My heroes</dt><dd>Your pick is kept in this browser and sent nowhere.</dd></div>
        </dl></div>
      </details>
      <details class="pd-more pd-made fold" id="data"><summary><h2>Use this data</h2><span class="qa__mark" aria-hidden="true"></span></summary>
        <div class="pd-more__b"><dl class="pd-dl">
          <div><dt>Every patch</dt><dd><a href="{DATA_URL}/index.json"><code>{b.SITE}{DATA_URL}/index.json</code></a></dd></div>
          <div><dt>One patch</dt><dd><code>{b.SITE}{DATA_URL}/&lt;id&gt;.json</code>, for example <a href="{sample}"><code>{esc(latest["id"]) if latest else ""}.json</code></a></dd></div>
          <div><dt>Feed</dt><dd><a href="{FEED_PATH}"><code>{b.SITE}{FEED_PATH}</code></a> (Atom)</dd></div>
          <div><dt>Shape</dt><dd>Each change has <code>entity_name</code>, <code>section_name</code> (ability), <code>label</code>, <code>tier</code> (upgrade), <code>old</code>, <code>new</code>, <code>unit</code>, <code>direction</code> (<code>buff</code>, <code>nerf</code> or absent), <code>notes</code> (<code>in_notes</code>, <code>unmatched</code>, <code>not_in_notes</code> or <code>no_notes</code>) and a stable <code>id</code> that is also the anchor on the page. Ids of patches and changes do not change once published.{schema2}</dd></div>
          <div><dt>Terms</dt><dd>Free, no key, no limits beyond the host's. Please credit "Sigil (sigilmods.app)" and link back. The game data belongs to Valve.</dd></div>
        </dl></div>
      </details>
      {sigil_block(b.dl_choice)}
    </div>
  </article>
</main>
""")
    out.append(pages_footer)
    md = [f"# Deadlock patch diffs", "", f"> {desc}", ""]
    for p in patches:
        on = official(p)
        c = p["counts"]
        md.append(f"- [{long_date(p['date'])}, build {p['build']}]({b.SITE}/patches/{p['id']}.md): "
                  f"{c['changes']} changes" + (f", {c.get('not_in_notes', 0)} not in the official notes ({on.get('title') or 'on Steam'})" if on else ", no notes on Steam"))
    md += ["", "## How this is made", "",
           f"Values are read from Valve's game files as published in GameTracking-Deadlock ({GAME_REPO}) and compared build by build. "
           "Names come from the game's English text. The official notes are Valve's Steam posts. "
           "\"Not in the official notes\" is an automatic, cautious check: a change is marked only when no line of the notes names "
           "its hero, ability or item with that stat or new value, and no game-wide line covers it.", "",
           "## Use this data", "",
           f"- Every patch: {b.SITE}{DATA_URL}/index.json",
           f"- One patch: {b.SITE}{DATA_URL}/<id>.json",
           f"- Atom feed: {b.SITE}{FEED_PATH}",
           "- Free, no key. Credit \"Sigil (sigilmods.app)\". The game data belongs to Valve.", "",
           "## Changes by hero", "",
           *[f"- [{h['name']}]({b.SITE}{HERO_PATH}/{h['slug']}.md): {count(len(h['updates']), 'update')}"
             for h in hero_index], "",
           f"[Undocumented changes]({b.SITE}{UNDOC_PATH}.md): what Valve's notes on Steam do not mention, in one list.", "",
           "## Game updates break mods", "",
           f"Sigil checks your installed mods after each Deadlock update and repairs what it can. [Why mods stop working after an update]({b.SITE}{AFTER_UPDATE})",
           "", b.dl_markdown(), "", "---", "", NOT_AFFILIATED, ""]
    return "".join(out), "\n".join(md)


# ---------------------------------------------------------------- one hero

WHO_WORD = {"buffed": "buffed", "nerfed": "nerfed", "adjusted": "adjusted", "added": "added", "removed": "removed",
            "shared": "changed"}


def hero_index(b, patches):
    """Every playable hero the updates changed, newest name first:
    [{key, name, slug, icon, updates: [(patch, entity, who key)]}], by name. An update where the
    hero only had internal values is left out; one where it only had changes shared with most
    heroes is in, as "shared"."""
    found = OrderedDict()
    for p in patches:  # newest first
        v = view(b, p)
        where = {}
        for k, _, _ in WHO:
            for e in v["who"].get(k) or []:
                where.setdefault(e.get("key"), k)
        for e in (v["groups"].get("heroes") or []) + v.get("shared_only", []):
            if not e["rows"] and not e["folded"]:
                continue
            h = found.get(e["key"])
            if h is None:
                slug = anchor(e["name"])
                icon = e["icon"] or icon_src(b, f"{slug}.webp")
                h = found[e["key"]] = {"key": e["key"], "name": e["name"], "slug": slug, "icon": icon, "updates": []}
            h["updates"].append((p, e, where.get(e["key"], "adjusted" if e["rows"] else "shared")))
    used, out = set(), []
    for h in sorted(found.values(), key=lambda h: (h["name"].lower(), h["key"])):
        if h["slug"] in used:
            h["slug"] = anchor(short_key(h["key"]))
        used.add(h["slug"])
        out.append(h)
    return out


def hero_hub_html(b, heroes):
    if not heroes:
        return ""
    lis = "".join(
        f'<li><a class="chip" href="{HERO_PATH}/{h["slug"]}">'
        + (f'<img src="{esc(h["icon"])}" width="20" height="20" alt="" loading="lazy" decoding="async">' if h["icon"] else "")
        + f'{esc(h["name"])}</a></li>' for h in heroes)
    return (f'<section class="pd-heroes" id="heroes" aria-labelledby="pd-heroes-h">'
            f'<h2 id="pd-heroes-h" class="pd-heroes__h">Changes by hero</h2>'
            f'<p class="pd-method">Every change to one hero across all updates, newest first.</p>'
            f'<ul class="pd-heroes__l">{lis}</ul></section>')


def hero_counts(h):
    n = {k: 0 for k in WHO_WORD}
    for _, _, k in h["updates"]:
        n[k] = n.get(k, 0) + 1
    return n


def hero_title(h):
    return f"{h['name']} changes in every Deadlock patch: buffs and nerfs"


def hero_description(h):
    ups = h["updates"]
    n = hero_counts(h)
    latest, first = ups[0][0], ups[-1][0]
    return (f"Every Deadlock update that changed {h['name']}, newest first: {count(len(ups), 'update')} since "
            f"{short_date(first['date'])}, each value old to new from the game files. Buffed in {n['buffed']}, "
            f"nerfed in {n['nerfed']}. Latest: {short_date(latest['date'])}.")


def hero_lead(h):
    ups = h["updates"]
    p, _, k = ups[0]
    first = ups[-1][0]
    span = (f"between {long_date(first['date'])} and {long_date(p['date'])}" if len(ups) > 1
            else f"on {long_date(p['date'])}")
    return (f"{count(len(ups), 'Deadlock update')} changed {h['name']} {span}, read from the game files. "
            f"The latest, build {p['build']}, {WHO_WORD[k]} {h['name']}.")


def build_hero(b, h, pages_header, pages_footer):
    path = f"{HERO_PATH}/{h['slug']}"
    n = hero_counts(h)
    years = OrderedDict()
    for i, (p, e, k) in enumerate(h["updates"]):
        years.setdefault(p["date"][:4], []).append((i, p, e, k))
    body, rail = [], []
    for y, ups in years.items():
        parts = []
        for i, p, e, k in ups:
            ent = dict(e, count=len(e["rows"]) + len(e["folded"]), _seen=set(), id=f"b{p['build']}")
            rows = [dict(ch, id=f"b{p['build']}-{ch['id']}") for ch in e["rows"]]
            verdict = verdict_of(p, e)
            if not verdict and k in ("buffed", "nerfed", "adjusted"):
                kind = {"buffed": "buff", "nerfed": "nerf", "adjusted": "mixed"}[k]
                verdict = (kind, WHO_WORD[k].capitalize(), "")
            why = verdict[2] if verdict else ""
            inner = f'<p class="pd-why">{esc(why)}</p>' if why else ""
            if rows:
                inner += table_html(b, p, ent, rows, checked(p), f'{h["name"]}, build {p["build"]}: {count(len(rows), "change")}')
            shared = [dict(ch, id=f"b{p['build']}-{ch['id']}") for ch in e["folded"]]
            if shared:
                t = table_html(b, p, ent, shared, checked(p), f'{h["name"]}, build {p["build"]}: shared changes')
                word = count(len(shared), "change") + " shared with most heroes"
                if rows:
                    inner += f'<details class="pd-int fold"><summary><span>{word}</span></summary>{t}</details>'
                else:
                    inner += f'<p class="pd-why">{word[:1].upper() + word[1:]}.</p>{t}'
            more = (f'{count(len(e["internal"]), "internal value")} on the update\'s page. ' if e["internal"] else "")
            target = f'#{esc(e["id"])}' if e["count"] else "#pd-glob"
            inner += (f'<p class="pd-hlink">{esc(more)}<a class="textlink" href="/patches/{p["id"]}{target}">'
                      f'{esc(h["name"])} in the {esc(short_date(p["date"]))} update</a></p>')
            post = _post_title(p)
            meta = f'<span class="pd-meta-i">{esc(post)}</span>' if post else ""
            if k == "added":
                meta = '<span class="pd-meta-i">New hero</span>'
            parts.append(
                f'<details class="pd-ent fold" id="b{p["build"]}"{" open" if i < HERO_OPEN else ""}>'
                f'<summary class="pd-ent__h"><h3>{esc(short_date(p["date"]))}, build {p["build"]}</h3>{meta}'
                f'{tally_html(ent, verdict)}<span class="qa__mark" aria-hidden="true"></span></summary>'
                f'<div class="pd-ent__b">{inner}</div></details>')
        body.append(f'<section class="pd-group" id="y{y}" aria-labelledby="y{y}-h">'
                    f'<h2 class="pd-group__h" id="y{y}-h">{y}<span class="pd-count">{count(len(ups), "update")}</span></h2>'
                    f'{"".join(parts)}</section>')
        rail.append(f'<li><a href="#y{y}">{y}</a><span>{len(ups)}</span></li>')

    title, desc = hero_title(h), hero_description(h)
    latest = h["updates"][0][0]
    jsonld = [
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": 1, "name": "Sigil", "item": b.SITE + "/"},
            {"@type": "ListItem", "position": 2, "name": "Deadlock patch diffs", "item": b.SITE + "/patches"},
            {"@type": "ListItem", "position": 3, "name": h["name"], "item": b.SITE + path}]},
        {"@type": "CollectionPage", "name": title, "url": b.SITE + path, "description": desc, "inLanguage": "en",
         "dateModified": latest["time"], "isPartOf": {"@id": b.SITE + "/#website"},
         "about": [{"@type": "Thing", "name": f"{h['name']} (Deadlock hero)"},
                   {"@type": "VideoGame", "name": "Deadlock", "publisher": {"@type": "Organization", "name": "Valve"}}]},
    ]
    face = (f'<img class="pd-face" src="{esc(h["icon"])}" width="32" height="32" alt="">' if h["icon"] else "")
    toggle = '<button type="button" class="linkbtn pd-all" data-all hidden>Open all</button>'
    legend = ('<p class="pd-legend"><span><span class="pd-buff" aria-hidden="true">▲</span> better</span>'
              '<span><span class="pd-nerf" aria-hidden="true">▼</span> worse</span></p>')
    others = "".join(f'<li><a href="{HERO_PATH}/{o["slug"]}">{esc(o["name"])}</a></li>'
                     for o in HERO_LIST if o["key"] != h["key"])
    out = [page_head(b, title, desc, path, f"{path}.md", jsonld), pages_header]
    out.append(f"""<main id="main">
  <article class="pd wrap split" aria-labelledby="page-title">
    <aside class="rail"><nav class="pd-toc" aria-labelledby="pd-toc-h"><p class="toc__h" id="pd-toc-h">On this page</p><ul>{"".join(rail)}<li class="pd-toc__g"><a href="#made">How this is made</a></li></ul></nav></aside>
    <div class="col">
      {crumbs([("/", "Sigil"), ("/patches", "Patches"), (path, h["name"])])}
      <header class="pd-head">
        <div class="pd-hero">{face}<h1 id="page-title" class="display">{esc(h["name"])} changes, patch by patch</h1></div>
        <p class="pd-lead">{esc(hero_lead(h))}</p>
        <p class="pd-sub">Buffed in {count(n["buffed"], "update")}, nerfed in {n["nerfed"]}, adjusted in {n["adjusted"]}{f', changed with most heroes in {n["shared"]}' if n["shared"] else ""}. <a class="textlink" href="/patches">All updates</a></p>
      </header>
      <div class="pd-main">
        <div class="pd-key">{legend}{toggle}</div>
        {"".join(body)}
        <details class="pd-more pd-made fold" id="made"><summary><h2>How this is made</h2><span class="qa__mark" aria-hidden="true"></span></summary>
          <div class="pd-more__b"><dl class="pd-dl">
            <div><dt>Source</dt><dd>Valve's game files in <a href="{GAME_REPO}">GameTracking-Deadlock</a>, compared build by build. Each update links to its own page with every change and the raw data.</dd></div>
            <div><dt>What is listed</dt><dd>Every change to {esc(h["name"])}: stats, weapon, abilities and their upgrades, and changes made to most heroes at once. Internal values are on each update's page.</dd></div>
            <div><dt>Buffed and nerfed</dt><dd>Per update, from the automatic analysis where there is one, else from the stats with a clear direction. Grey text beside a change is Valve's own line for it.</dd></div>
            <div><dt>Valve</dt><dd>Deadlock, its data and names belong to Valve. Sigil is not affiliated with Valve.</dd></div>
          </dl></div>
        </details>
        <nav class="related" aria-labelledby="pd-others-h"><h2 id="pd-others-h" class="heading">Other heroes</h2><ul class="pd-heroes__l pd-heroes__l--text">{others}</ul></nav>
      </div>
      {sigil_block(b.dl_choice)}
    </div>
  </article>
</main>
""")
    out.append(pages_footer)
    return "".join(out), hero_md(b, h, title, desc)


def hero_md(b, h, title, desc):
    lines = [f"# {h['name']} changes in every Deadlock patch", "", f"> {desc}", "", hero_lead(h), ""]
    for p, e, k in h["updates"]:
        lines.append(f"## {long_date(p['date'])}, build {p['build']} ({WHO_WORD[k]})\n")
        v = verdict_of(p, e)
        if v and v[2]:
            lines += [v[2], ""]
        for sname, srows in sections(e["rows"]) + ([("Shared with most heroes", e["folded"])] if e["folded"] else []):
            if sname:
                lines.append(f"{sname}:\n")
            for ch in srows:
                t = f" (upgrade {ch['tier']})" if ch.get("tier") else ""
                if is_counted(ch) or row_op(ch) != "changed":
                    val = ""
                else:
                    val = (f": {fmt(ch.get('old'), ch.get('unit', '')) or 'none'} to "
                           f"{fmt(ch.get('new'), ch.get('unit', '')) or 'removed'}").replace("−", "-")
                flag = " (not in the official notes)" if status(ch) == "not_in_notes" else ""
                lines.append(f"- {ch.get('label', '')}{t}{val}{flag}")
            lines.append("")
        lines += [f"Update page: {b.SITE}/patches/{p['id']}", ""]
    lines += [f"All updates: {b.SITE}/patches", "", "---", "", NOT_AFFILIATED, ""]
    return "\n".join(lines)


HERO_LIST = []


# ---------------------------------------------------------------- undocumented changes

# /patches/undocumented: what Valve's notes on Steam do not cover, from the data only. "Undocumented"
# is used only in this page's title, h1 and the link to it, and means "not in Valve's published
# notes"; the rows keep the honest wording of the patch pages ("Not in notes").
UNDOC_PATH = "/patches/undocumented"
# Months of updates without notes that start open; the rest are closed groups.
UNDOC_OPEN_MONTHS = 3


def undoc_rows(patches):
    """Changes the automatic check found in no line of an update's notes, newest update first:
    [(patch, [change])]. Only updates whose rows were checked against a post."""
    out = []
    for p in patches:
        if not checked(p):
            continue
        rows = [ch for ch in p.get("changes", []) if status(ch) == "not_in_notes"]
        if rows:
            out.append((p, rows))
    return out


def undoc_updates(patches):
    """Updates with no post from Valve on Steam that changed a hero or item value (the value
    layer, not structural or internal rows), newest first."""
    return [p for p in patches if not official(p) and any(
        ch.get("group") in ("heroes", "items") and row_class(ch) == "value" for ch in p.get("changes", []))]


def undoc_values(p):
    return sum(1 for ch in p.get("changes", []) if ch.get("group") in ("heroes", "items") and row_class(ch) == "value")


def undoc_context(patches, ups):
    """The plain words on why: from the data, how small these updates are and how many builds
    have no post at all."""
    small = sum(1 for p in ups if undoc_values(p) <= 5)
    bare = sum(1 for p in patches if not official(p))
    return (f"Undocumented here means only that Valve's published notes on Steam do not mention it. Players also "
            f"call these hidden, stealth or shadow changes. It says nothing about why: {small} of the {len(ups)} "
            f"updates below changed five values or fewer, {bare} of the {len(patches)} builds tracked here have no "
            "post on Steam at all, and notes may be on the official forum, which this page does not read.")


def undoc_title(rows, ups):
    return f"Deadlock undocumented changes: {count(len(ups), 'update')} with no Steam notes"


def undoc_description(rows, ups):
    n = sum(len(r) for _, r in rows)
    since = short_date(ups[-1]["date"]) if ups else ""
    newest = max([p["date"] for p in ups] + [p["date"] for p, _ in rows] or [""])
    return (f"Deadlock hero and item changes Valve's notes on Steam do not cover, read from the game files: "
            f"{count(len(ups), 'update')} since {since} changed values with no notes on Steam, and "
            f"{count(n, 'change')} {'was' if n == 1 else 'were'} not in an update's notes. "
            f"Newest: {short_date(newest) if newest else 'none'}.")


def undoc_row_html(p, ch):
    """One change missing from an update's notes, linked to its row on the update's page."""
    who = esc(ch.get("entity_name") or "")
    part = str(ch.get("section_name") or "")
    part = "" if part in ("", "Base stats") or ch.get("group") == "items" else f"{esc(part)}: "
    # One span holds the line, so the name, the ability and the tier mark keep their spaces.
    label = (f'<span><a class="pd-u__a" href="/patches/{esc(p["id"])}#{esc(ch["id"])}">'
             f'{who}</a> <span class="pd-none">{part}</span>{tier_html(ch)}{breakable(ch.get("label", ""))}</span>')
    if is_counted(ch) or row_op(ch) != "changed":
        return f'<tr class="pd-r"><th scope="row" colspan="3">{label}</th></tr>'
    return f'<tr class="pd-r">{change_cells(label, ch)}</tr>'


def build_undocumented(b, patches, pages_header, pages_footer):
    rows, ups = undoc_rows(patches), undoc_updates(patches)
    n = sum(len(r) for _, r in rows)
    title, desc = undoc_title(rows, ups), undoc_description(rows, ups)
    newest = max([p["time"] for p in ups] + [p["time"] for p, _ in rows] or [b.TODAY])
    context = undoc_context(patches, ups)

    notes_html = []
    for p, chs in rows:
        on = official(p) or {}
        post = (f'<a class="textlink" href="{esc(on["url"])}">{esc(on.get("title") or "Valve\'s post")}</a>'
                if on.get("url") else esc(on.get("title") or ""))
        notes_html.append(
            f'<section class="pd-ent pd-ent--static" aria-labelledby="u-{esc(p["id"])}">'
            f'<div class="pd-ent__h"><h3 id="u-{esc(p["id"])}"><a class="pd-u__a" href="/patches/{esc(p["id"])}">'
            f'{esc(short_date(p["date"]))}, build {p["build"]}</a></h3>'
            f'<span class="pd-count">{count(len(chs), "change")} not in notes</span></div>'
            f'<div class="pd-ent__b"><p class="pd-why">Official notes: {post}</p>'
            f'<table class="pd-t"><caption class="vh">Build {p["build"]}: changes not in the official notes</caption>'
            f'<colgroup><col class="pd-c-l"><col class="pd-c-old"><col></colgroup>'
            f'<thead class="vh"><tr><th scope="col">Change</th><th scope="col">Before</th><th scope="col">After</th></tr></thead>'
            f'<tbody>{"".join(undoc_row_html(p, ch) for ch in chs)}</tbody></table></div></section>')

    by_month = OrderedDict()
    for p in ups:
        by_month.setdefault(p["date"][:7], []).append(p)
    months = []
    for i, (month, ps) in enumerate(by_month.items()):
        y, m = month.split("-")
        name = f"{MONTHS[int(m) - 1]} {y}"
        months.append(
            f'<details class="pd-month fold"{" open" if i < UNDOC_OPEN_MONTHS else ""}>'
            f'<summary><h3>{name}</h3><span class="pd-count">{count(len(ps), "update")}</span>'
            f'<span class="qa__mark" aria-hidden="true"></span></summary>'
            f'<table class="pd-ix"><caption class="vh">Updates in {name} with no notes on Steam, newest first</caption>'
            f'<colgroup><col class="pd-c-d"><col><col class="pd-c-w"></colgroup>'
            f'<thead class="vh"><tr><th scope="col">Update</th><th scope="col">Summary</th><th scope="col">Hero changes</th></tr></thead>'
            f'<tbody>{"".join(index_row(b, p) for p in ps)}</tbody></table></details>')

    jsonld = [
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": 1, "name": "Sigil", "item": b.SITE + "/"},
            {"@type": "ListItem", "position": 2, "name": "Deadlock patch diffs", "item": b.SITE + "/patches"},
            {"@type": "ListItem", "position": 3, "name": "Undocumented changes", "item": b.SITE + UNDOC_PATH}]},
        {"@type": "CollectionPage", "@id": b.SITE + UNDOC_PATH + "#page", "name": title, "url": b.SITE + UNDOC_PATH,
         "description": desc, "inLanguage": "en", "dateModified": newest,
         "isPartOf": {"@id": b.SITE + "/#website"},
         "about": {"@type": "VideoGame", "name": "Deadlock", "publisher": {"@type": "Organization", "name": "Valve"}},
         "mainEntity": {"@type": "ItemList", "numberOfItems": len(ups) + len(rows),
                        "itemListElement": [
                            {"@type": "ListItem", "position": i + 1, "url": f"{b.SITE}/patches/{p['id']}"}
                            for i, p in enumerate([p for p, _ in rows] + ups)]}},
    ]
    lead = (f"{count(len(ups), 'Deadlock update')} changed hero or item values with no patch notes from Valve "
            f"on Steam, and {count(n, 'change')} {'was' if n == 1 else 'were'} missing from an update's notes. "
            "Both lists come from comparing the game files with Valve's Steam posts.")
    rail = [f'<li class="pd-toc__g"><a href="#not-in-notes">Not in an update\'s notes</a><span>{n}</span></li>',
            f'<li class="pd-toc__g"><a href="#no-notes">No notes on Steam</a><span>{len(ups)}</span></li>',
            '<li class="pd-toc__g"><a href="#made">How this is made</a></li>']
    out = [page_head(b, title, desc, UNDOC_PATH, UNDOC_PATH + ".md", jsonld), pages_header]
    out.append(f"""<main id="main">
  <article class="pd wrap split" aria-labelledby="page-title">
    <aside class="rail"><nav class="pd-toc" aria-labelledby="pd-toc-h"><p class="toc__h" id="pd-toc-h">On this page</p><ul>{"".join(rail)}</ul></nav></aside>
    <div class="col">
      {crumbs([("/", "Sigil"), ("/patches", "Patches"), (UNDOC_PATH, "Undocumented changes")])}
      <header class="pd-head">
        <h1 id="page-title" class="display">Deadlock undocumented changes</h1>
        <p class="pd-lead">{esc(lead)}</p>
        <p class="pd-sub">{esc(context).replace("official forum", f'<a class="textlink" href="{FORUM}">official forum</a>', 1)}</p>
      </header>
      <div class="pd-main">
        <section class="pd-group" id="not-in-notes" aria-labelledby="not-in-notes-h">
          <h2 class="pd-group__h" id="not-in-notes-h">Changes not in an update's notes<span class="pd-count">{count(n, "change")}</span></h2>
          <p class="pd-method">Updates that had notes on Steam, where no line of the notes names the change. The check is strict, so there are few. Each links to its row on the update's page.</p>
          {"".join(notes_html) or '<p class="pd-method">None found.</p>'}
        </section>
        <section class="pd-group" id="no-notes" aria-labelledby="no-notes-h">
          <h2 class="pd-group__h" id="no-notes-h">Updates with no notes on Steam<span class="pd-count">{count(len(ups), "update")}</span></h2>
          <p class="pd-method">Updates that changed a hero or item value and had no post from Valve on Steam, newest first.</p>
          <div class="pd-months">{"".join(months)}</div>
        </section>
        <details class="pd-more pd-made fold" id="made"><summary><h2>How this is made</h2><span class="qa__mark" aria-hidden="true"></span></summary>
          <div class="pd-more__b"><dl class="pd-dl">
            <div><dt>Source</dt><dd>Valve's game files in <a href="{GAME_REPO}">GameTracking-Deadlock</a>, compared build by build, and Valve's posts on Steam, paired with a build by their time. The official forum is not read.</dd></div>
            <div><dt>Mentioned</dt><dd>An automatic check of wording. A change counts as mentioned when a line of the notes names its hero, ability or item with that stat or its new value, or a game-wide line covers the stat. It is listed above only when no line does.</dd></div>
            <div><dt>Limits</dt><dd>Word matching can miss a line that describes a change in other words, and can take a loose line for a mention. Structural and internal values are never listed as not in the notes.</dd></div>
            <div><dt>What it says</dt><dd>Only whether the notes mention a change. Nothing about why a line is missing.</dd></div>
            <div><dt>Valve</dt><dd>Deadlock, its data and names belong to Valve. Sigil is not affiliated with Valve.</dd></div>
          </dl></div>
        </details>
      </div>
      {sigil_block(b.dl_choice)}
    </div>
  </article>
</main>
""")
    out.append(pages_footer)

    md = [f"# Deadlock undocumented changes", "", f"> {desc}", "",
          lead, "", context.replace("official forum", f"official forum ({FORUM})", 1), "",
          "## Changes not in an update's notes", ""]
    for p, chs in rows:
        md.append(f"### {long_date(p['date'])}, build {p['build']}\n")
        for ch in chs:
            val = ("" if is_counted(ch) or row_op(ch) != "changed" else
                   f": {fmt(ch.get('old'), ch.get('unit', '')) or 'none'} to "
                   f"{fmt(ch.get('new'), ch.get('unit', '')) or 'removed'}").replace("−", "-")
            md.append(f"- {ch.get('entity_name', '')}, {ch.get('label', '')}{val} ({b.SITE}/patches/{p['id']}#{ch['id']})")
        md.append("")
    md += ["## Updates with no notes on Steam", ""]
    for p in ups:
        c = p["counts"]
        md.append(f"- [{long_date(p['date'])}, build {p['build']}]({b.SITE}/patches/{p['id']}.md): "
                  f"{count(c['changes'], 'change')}" + (f", {count(c['heroes'], 'hero', 'heroes')}" if c.get("heroes") else "")
                  + (f", {count(c['items'], 'item')}" if c.get("items") else ""))
    md += ["", "## How this is made", "",
           "Values come from Valve's game files (GameTracking-Deadlock), compared build by build. Notes are Valve's "
           "Steam posts, paired with a build by their time; the official forum is not read. A change counts as "
           "mentioned when a line of the notes names its hero, ability or item with that stat or new value, or a "
           "game-wide line covers the stat. Word matching can miss or over-match. The check says nothing about why a "
           "line is missing.", "", "---", "", NOT_AFFILIATED, ""]
    return "".join(out), "\n".join(md), newest[:10]


# ---------------------------------------------------------------- feed

def feed(b, patches):
    def x(s):
        return html.escape(str(s), quote=False)
    updated = patches[0]["time"] if patches else "2026-01-01T00:00:00Z"
    entries = []
    for p in patches[:FEED_SIZE]:
        c = p["counts"]
        on = official(p)
        title = patch_title(p, view(b, p))
        items = "".join(f"<li>{html.escape(ch.get('text') or ch.get('label', ''))}"
                        + (" (not in the official notes)" if status(ch) == "not_in_notes" else "")
                        + "</li>" for ch in p["changes"][:60] if row_class(ch) != "internal")
        more = c["changes"] - min(60, c["changes"])
        content = f"<p>{html.escape(patch_description(p))}</p><ul>{items}</ul>" + (
            f"<p>And {more} more on the page.</p>" if more > 0 else "")
        url = f"{b.SITE}/patches/{p['id']}"
        entries.append(f"""  <entry>
    <title>{x(title)}</title>
    <link href="{url}"/>
    <id>{url}</id>
    <published>{p["time"]}</published>
    <updated>{max(p["time"], (on or {}).get("posted") or p["time"])}</updated>
    <summary>{x(patch_description(p))}</summary>
    <content type="html">{x(content)}</content>
  </entry>""")
    return f"""<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Deadlock patch diffs</title>
  <subtitle>Every Deadlock update, read from the game files.</subtitle>
  <link href="{b.SITE}/patches"/>
  <link rel="self" href="{b.SITE}{FEED_PATH}"/>
  <id>{b.SITE}/patches</id>
  <updated>{updated}</updated>
  <author><name>Sigil</name><uri>{b.SITE}/</uri></author>
{chr(10).join(entries)}
</feed>
"""


# ---------------------------------------------------------------- entry point

def hero_list(patches):
    """Every hero the data has seen, as (short id, newest name), by name: the "My heroes" picker."""
    names = OrderedDict()
    for p in patches:  # newest first, so the first name seen for an id is the current one
        meta = p.get("entities") if isinstance(p.get("entities"), dict) else {}
        for ch in p.get("changes", []):
            if ch.get("group") == "heroes" and ch.get("entity"):
                names.setdefault(short_key(ch["entity"]), ch.get("entity_name") or pretty_id(ch["entity"], meta))
    return sorted(((k, n.replace("|", " ").replace(":", " ")) for k, n in names.items()), key=lambda kn: kn[1].lower())


def llms_section(b, patches, hindex):
    """The patch diffs part of llms.txt: what it is, where the data is, the newest updates and
    the hero pages."""
    latest = patches[0] if patches else None
    out = ["## Deadlock patch diffs", "",
           "Every Deadlock game build since " + (long_date(patches[-1]["date"]) if patches else "2024")
           + " that changed a tracked game data file, read from Valve's game files (GameTracking-Deadlock): "
           "each hero, ability and item value old to new, and an automatic check of which changes Valve's "
           "Steam notes do not mention. A job checks for new builds every 30 minutes.", "",
           f"- [Every Deadlock update]({b.SITE}/patches.md): the list, newest first, with counts per update",
           f"- [Data as JSON]({b.SITE}{DATA_URL}/index.json): every patch (id, build, date, kind, counts, url); "
           f"one file per patch at {b.SITE}{DATA_URL}/<id>.json with every change (entity_name, section_name, "
           "label, tier, old, new, unit, direction, notes status, stable id). Free, no key; credit "
           "\"Sigil (sigilmods.app)\".",
           f"- [Atom feed]({b.SITE}{FEED_PATH}): the latest {FEED_SIZE} updates"]
    if latest:
        out.append(f"- [Latest update: {long_date(latest['date'])}, build {latest['build']}]({b.SITE}/patches/{latest['id']}.md)")
    out += [f"- [{long_date(p['date'])}, build {p['build']}]({b.SITE}/patches/{p['id']}.md)"
            for p in patches[1:8]]
    out.append(f"- [Undocumented changes]({b.SITE}{UNDOC_PATH}.md): changes Valve's Steam notes do not mention, "
               "and updates that changed hero or item values with no notes on Steam (an automatic check of wording)")
    if hindex:
        out += ["", "### Changes by hero", "",
                "One page per hero with every change to that hero across all updates, newest first:", ""]
        out += [f"- [{h['name']}]({b.SITE}{HERO_PATH}/{h['slug']}.md)" for h in hindex]
    return out


def build_all(b, pages):
    """Write the section and add it to the sitemap and llms files build.py wrote."""
    root = b.ROOT
    patches = load(root)
    hdr, ftr = b.header(pages), b.footer(pages)
    folder = root / "patches"
    folder.mkdir(exist_ok=True)
    heroes = hero_list(patches)
    hindex = hero_index(b, patches)
    HERO_SLUGS.clear()
    HERO_SLUGS.update({h["key"]: h["slug"] for h in hindex})
    HERO_LIST[:] = hindex
    NAMES.clear()
    for p in patches:  # newest first: the newest name wins
        for table in ("entities", "abilities"):
            for key, m in (p.get(table) or {}).items():
                name = m.get("name") if isinstance(m, dict) else None
                # A weapon's id is named after its hero; the text calls every one "Weapon".
                if name and name != key and "weapon" not in key and not _RAW_ID.match(name):
                    NAMES.setdefault(key, name)
    keep = set()
    for i, p in enumerate(patches):
        page, md = build_patch(b, p, patches, i, heroes, hdr, ftr)
        (folder / f"{p['id']}.html").write_text(page)
        (folder / f"{p['id']}.md").write_text(md)
        keep |= {f"{p['id']}.html", f"{p['id']}.md"}
    for f in folder.iterdir():
        if f.suffix in (".html", ".md") and f.name not in keep and _ID.match(f.stem):
            f.unlink()
    hfolder = folder / "hero"
    hfolder.mkdir(exist_ok=True)
    hkeep = set()
    for h in hindex:
        page, md = build_hero(b, h, hdr, ftr)
        (hfolder / f"{h['slug']}.html").write_text(page)
        (hfolder / f"{h['slug']}.md").write_text(md)
        hkeep |= {f"{h['slug']}.html", f"{h['slug']}.md"}
    for f in hfolder.iterdir():
        if f.suffix in (".html", ".md") and f.name not in hkeep:
            f.unlink()
    undoc_html, undoc_md, undoc_day = build_undocumented(b, patches, hdr, ftr)
    (folder / "undocumented.html").write_text(undoc_html)
    (folder / "undocumented.md").write_text(undoc_md)
    index_html, index_md = build_index(b, patches, heroes, hdr, ftr, hindex, later_builds(root, patches))
    (root / "patches.html").write_text(index_html)
    (root / "patches.md").write_text(index_md)
    (folder / "feed.xml").write_text(feed(b, patches))

    # Sitemap: the index and every patch, dated by the data, so a rebuild changes nothing.
    sm = (root / "sitemap.xml").read_text()
    if "/patches</loc>" not in sm:
        last = patches[0]["time"][:10] if patches else b.TODAY
        urls = [f"  <url><loc>{b.SITE}/patches</loc><lastmod>{last}</lastmod></url>",
                f"  <url><loc>{b.SITE}{UNDOC_PATH}</loc><lastmod>{undoc_day}</lastmod></url>"]
        urls += [f"  <url><loc>{b.SITE}{HERO_PATH}/{h['slug']}</loc><lastmod>{h['updates'][0][0]['time'][:10]}</lastmod></url>"
                 for h in hindex]
        # Thin files-only updates stay out (they are "noindex,follow"; see indexable()).
        urls += [f"  <url><loc>{b.SITE}/patches/{p['id']}</loc><lastmod>{p['time'][:10]}</lastmod></url>"
                 for p in patches if indexable(p)]
        sm = sm.replace("</urlset>", "\n".join(urls) + "\n</urlset>", 1)
        (root / "sitemap.xml").write_text(sm)
    llms = (root / "llms.txt").read_text()
    if "## Deadlock patch diffs" not in llms:
        section = llms_section(b, patches, hindex)
        marker = "\n## Project\n"
        llms = llms.replace(marker, "\n" + "\n".join(section) + "\n" + marker, 1)
        (root / "llms.txt").write_text(llms)
    # llms-full.txt gets the section's description and the links, not one line per update: the
    # full list is in patches.md and the JSON.
    full = (root / "llms-full.txt").read_text()
    if "# Deadlock patch diffs" not in full:
        (root / "llms-full.txt").write_text(full + "\n# Deadlock patch diffs\n\n" + "\n".join(section[2:]) + "\n")
    print(f"/patches: {len(patches)} patches")
