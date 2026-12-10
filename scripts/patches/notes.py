"""Official notes: turn Steam announcement BBCode into lines, pair announcements with builds,
and check each data change against the lines.

The check is deliberately conservative. A change is only called "not mentioned" when no line
names the hero, ability or item it belongs to, and no line without a name (a game-wide line
such as "Base health increased by 25") mentions the stat or the values. Anything in between is
"could not be matched". It is an automatic check of wording, not a claim about intent.
"""

import html
import re

IN_NOTES = "in_notes"
NOT_IN_NOTES = "not_in_notes"
UNMATCHED = "unmatched"
NO_NOTES = "no_notes"

_BLOCK = re.compile(r"\[(?:/?p|\*|/?list|/?olist|br|hr|/?h\d|/?table|/?tr|/?td|/?th)[^\]]*\]",
                    re.I)
_TAG = re.compile(r"\[/?[a-z0-9]+(?:=[^\]]*)?\]", re.I)
_HTML = re.compile(r"<[^>]+>")
_NUM = re.compile(r"(?<![A-Za-z])[-+]?(?:\d+(?:\.\d+)?|\.\d+)")
_WORD = re.compile(r"[a-z0-9]+")

STOP = {
    "the", "and", "for", "per", "with", "from", "bonus", "base", "max", "upgrade", "ability",
    "percent", "pct", "time", "amount", "value", "total", "when", "while", "flag", "state",
    "scale", "of", "on", "to", "in", "a", "at", "by", "is", "on", "off",
}

# Words the notes use for the same stat. Only used to find a stat in a line.
SYNONYMS = {
    "health": {"hp", "health"},
    "damage": {"damage", "dps", "dmg"},
    "dps": {"dps", "damage"},
    "ammo": {"ammo", "clip", "magazine"},
    "radius": {"radius", "range", "aoe", "area"},
    "range": {"range", "radius", "distance"},
    "shots": {"fire", "rate", "firerate"},
    "between": {"fire", "rate"},
    "reload": {"reload"},
    "scaling": {"scaling", "spirit", "scales"},
    "spirit": {"spirit"},
    "resist": {"resist", "resistance", "resists"},
    "cooldown": {"cooldown", "cd"},
    "regen": {"regen", "regeneration", "cooldown"},
    "stamina": {"stamina"},
    "speed": {"speed"},
    "cost": {"cost", "price", "souls"},
    "tier": {"tier", "t1", "t2", "t3", "t4", "t5"},
    "bullet": {"bullet", "gun", "weapon"},
    "lifesteal": {"lifesteal"},
    "headshot": {"headshot", "crit"},
    "melee": {"melee"},
}


def _stem(w):
    return w[:-1] if len(w) > 4 and w.endswith("s") and not w.endswith("ss") else w


def lines_from_bbcode(text):
    """Plain text lines from Steam BBCode, without bullets or empty lines."""
    if not text:
        return []
    text = _BLOCK.sub("\n", text)
    text = _TAG.sub("", text)
    text = _HTML.sub("", text)
    text = html.unescape(text)
    out = []
    for raw in text.splitlines():
        line = raw.strip().lstrip("-*• ").strip()
        line = re.sub(r"\s+", " ", line)
        if line:
            out.append(line[:2000])
    return out


def is_patch_post(item):
    """A Steam post that carries the notes themselves, not a summary that links elsewhere."""
    tags = item.get("tags") or []
    title = item.get("title") or ""
    text = item.get("contents") or ""
    if re.search(r"full patch notes", text, re.I):
        return False
    lines = lines_from_bbcode(text)
    if "patchnotes" in tags:
        return bool(lines)
    return bool(re.search(r"\bupdate\b", title, re.I)) and sum(":" in ln for ln in lines) >= 3


def pair_with_builds(news, builds, before=2 * 3600, after=36 * 3600):
    """Map news gid to the build (by id) each announcement belongs to.

    builds: [{"id", "time"}] sorted by time. An announcement belongs to the first build that
    has changes and appeared from `before` seconds before the post up to `after` seconds after
    it (the tracking repository can lag behind the post). Each build gets at most one post.
    """
    taken = {}
    for item in sorted(news, key=lambda n: n["date"]):
        if not is_patch_post(item):
            continue
        best = None
        for b in builds:
            delta = b["time"] - item["date"]
            if -before <= delta <= after and b["id"] not in taken.values():
                best = b
                break
        if best:
            taken[item["gid"]] = best["id"]
    return taken


def _numbers(line):
    out = []
    for m in _NUM.finditer(line):
        try:
            out.append(float(m.group()))
        except ValueError:
            pass
    return out


def _close(a, b, loose=False):
    if loose:  # a percentage Valve rounded: 3.9% written as 4%
        return abs(a - b) <= max(0.5, abs(b) * 0.1)
    return abs(a - b) <= max(0.006, abs(b) * 0.006)


def value_candidates(ch):
    """Numbers that would show the change in a note line: new, old, difference, percent."""
    old, new = ch.get("old"), ch.get("new")
    vals = []
    for v in (new, old):
        vals.extend(_forms(v))
    pct = []
    if all(_num(v) for v in (old, new)):
        vals.append(abs(new - old))
        if old:
            pct.append(abs(new - old) / abs(old) * 100)
    return [v for v in vals if v != 0], pct


def _num(v):
    return isinstance(v, (int, float)) and not isinstance(v, bool)


def _forms(v):
    """A value as the notes may write it: as is, as a percentage, in minutes."""
    if not _num(v) or v == 0:
        return []
    out = [abs(v)]
    if abs(v) < 1:
        out.append(abs(v) * 100)
    if abs(v) >= 60 and abs(v) % 60 == 0:
        out.append(abs(v) / 60)
    return out


def has_value(line_numbers, ch, strict=False):
    if strict:  # the new value only
        cands, pct = _forms(ch.get("new")), []
    else:
        cands, pct = value_candidates(ch)
    return (any(_close(n, c) for n in line_numbers for c in cands)
            or any(_close(n, c, loose=True) for n in line_numbers for c in pct))


def stat_words(label):
    words = set()
    for w in _WORD.findall(label.lower()):
        if len(w) < 3 or w in STOP:
            continue
        words.add(_stem(w))
        words |= SYNONYMS.get(w, set())
    return words


def _mentions(text_lower, name):
    """True when the line names it. "The Doorman" is also found as "Doorman"."""
    if not name or len(name) < 3:
        return False
    forms = {name.lower()}
    if name.lower().startswith("the ") and len(name) > 7:
        forms.add(name.lower()[4:])
    return any(re.search(r"(?<![a-z0-9])" + re.escape(f) + r"(?![a-z0-9])", text_lower)
               for f in forms)


class Matcher:
    """Checks changes against the lines of one announcement."""

    def __init__(self, lines, all_names):
        self.lines = []
        for line in lines:
            low = line.lower()
            self.lines.append({
                "text": line,
                "lower": low,
                "words": {_stem(w) for w in _WORD.findall(low)},
                "percent": "%" in line,
                "numbers": _numbers(line),
                "named": 0 < sum(1 for n in all_names if _mentions(low, n)) < 3,
            })

    def check(self, ch):
        """Return (status, matching line or None)."""
        entity = ch.get("entity_name")
        section = ch.get("section_name") if ch.get("group") == "heroes" and \
            ch.get("section") not in ("base", "hero") else None
        if ch.get("group") == "general":
            entity = None if ch.get("entity") in ("game", "all_heroes") else entity
            section = ch.get("section_name") if ch.get("entity") == "all_heroes" else None
        words = stat_words(ch.get("label", ""))
        if ch.get("tier"):
            words.add(f"t{ch['tier']}")
        if ch.get("section_name") in ("Weapon",):
            words |= {"gun", "weapon", "bullet"}
        strong, weak, plain = [], [], []
        for ln in self.lines:
            if section and section not in ("Weapon", "Melee") and _mentions(ln["lower"], section):
                strong.append(ln)
            elif entity and _mentions(ln["lower"], entity):
                (weak if section and section not in ("Weapon", "Melee") else strong).append(ln)
            elif not ln["named"]:
                plain.append(ln)
        kind = ch.get("kind")
        # A line that names the entity: the stat or the new value is enough.
        for ln in strong:
            if kind in ("added", "removed") or words & ln["words"] or \
                    has_value(ln["numbers"], ch, strict=True):
                return IN_NOTES, ln["text"]
        # A line that names only the hero, or no one (a game-wide line): stat and value.
        for ln in weak + plain:
            if words & ln["words"] and has_value(ln["numbers"], ch):
                return IN_NOTES, ln["text"]
        if strong:
            return UNMATCHED, None
        for ln in weak:
            if words & ln["words"] or has_value(ln["numbers"], ch, strict=True):
                return UNMATCHED, None
        for ln in plain:
            # A game-wide line about this stat that gives no value, or only a percentage
            # ("all ultimate cooldowns up by 15%, rounded"): too close to call.
            if words & ln["words"] and (has_value(ln["numbers"], ch, strict=True)
                                        or not ln["numbers"] or ln["percent"]):
                return UNMATCHED, None
        if ch.get("group") == "general":
            # Game-wide data has internal names the notes never use; do not claim more.
            return UNMATCHED, None
        return NOT_IN_NOTES, None


def names_for(changes):
    names = set()
    for ch in changes:
        names.add(ch.get("entity_name") or "")
        if ch.get("group") == "heroes" and ch.get("section") not in ("base", "hero"):
            names.add(ch.get("section_name") or "")
    names -= {"", "Weapon", "Melee", "Game", "All heroes", "Base stats"}
    return names


def annotate(changes, lines, known_names=()):
    """Set `notes` (status) and `note` (matching line) on every change."""
    if not lines:
        for ch in changes:
            ch["notes"] = NO_NOTES
            ch["note"] = None
        return
    m = Matcher(lines, names_for(changes) | set(known_names))
    for ch in changes:
        ch["notes"], ch["note"] = m.check(ch)
