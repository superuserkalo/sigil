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
_IMG = re.compile(r"\[(img|previewyoutube|video)\b[^\]]*\].*?\[/\1\]|\[(?:img|previewyoutube|video)\b[^\]]*\]", re.I | re.S)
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
    text = _IMG.sub("\n", text)
    text = _BLOCK.sub("\n", text)
    text = _TAG.sub("", text)
    text = _HTML.sub("", text)
    text = html.unescape(text)
    out = []
    for raw in text.splitlines():
        line = raw.strip().lstrip("-*• ").strip()
        line = re.sub(r"\s+", " ", line)
        if line.startswith("{STEAM_CLAN") and " " not in line:
            continue  # an image placeholder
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


FALLBACK_AFTER = 6 * 3600


def pair_with_builds(news, builds, before=2 * 3600, after=36 * 3600, now=None):
    """Map news gid to the build (by id) each Steam post belongs to.

    builds: [{"id", "time", "rank"?}]. Every post from Valve's announcements feed is paired, not
    only patch notes: an event post that ships with a build gets that build's page. A post
    belongs to a build that appeared from `before` seconds before it to `after` seconds after
    it (the tracking repository can lag behind the post). Among those, the lowest `rank` wins
    (0: values changed, 1: tracked files changed, 2: nothing tracked changed), then the
    earliest. Rank 2 is only used once the post is `FALLBACK_AFTER` old (when `now` is given),
    so a page with only a post is not made while the real build may still appear. Patch-note
    posts are paired first, so an event post never takes their build. Each build gets at most
    one post.
    """
    taken = {}
    used = set()
    ordered = sorted(news, key=lambda n: (not is_patch_post(n), n["date"], n["gid"]))
    for item in ordered:
        best = None
        for b in builds:
            delta = b["time"] - item["date"]
            if not -before <= delta <= after or b["id"] in used:
                continue
            rank = b.get("rank", 0)
            if rank >= 2 and now is not None and now - item["date"] < FALLBACK_AFTER:
                continue
            key = (rank, b["time"], b["id"])
            if best is None or key < best[0]:
                best = (key, b)
        if best:
            taken[item["gid"]] = best[1]["id"]
            used.add(best[1]["id"])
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


def word_groups(label):
    """One set per significant word of a label: the word and its synonyms."""
    out = []
    for w in _WORD.findall(label.lower()):
        if len(w) < 3 or w in STOP:
            continue
        out.append({_stem(w)} | SYNONYMS.get(w, set()))
    return out


def _mentions(text_lower, name):
    """True when the line names it. "The Doorman" is also found as "Doorman"."""
    if not name or len(name) < 3:
        return False
    forms = {name.lower()}
    if name.lower().startswith("the ") and len(name) > 7:
        forms.add(name.lower()[4:])
    return any(f in text_lower and
               re.search(r"(?<![a-z0-9])" + re.escape(f) + r"(?![a-z0-9])", text_lower)
               for f in forms)


_PAIR = re.compile(r"(?:\bfrom\s+[+]?(-?\d+(?:\.\d+)?)\s*(?:%|s|m|souls?)?\s+to\s+[+]?|"
                   r"[+]?(-?\d+(?:\.\d+)?)\s*(?:%|s|m)?\s*(?:->|\u2192)\s*[+]?)(-?\d+(?:\.\d+)?)",
                   re.I)


_FIX = re.compile(r"^(?:fixed|fix|fixes)\b|\bbugs?\b|\bsounds?\b|\baudio\b|\bvisuals?\b|"
                  r"\beffects? revisions?\b|\bvfx\b|\banimations?\b")


def line_pairs(line):
    """("from 7.5s to 6.5s", "45 -> 44") in a line: [(7.5, 6.5), (45.0, 44.0)]."""
    out = []
    for a1, a2, b in _PAIR.findall(line):
        try:
            out.append((float(a1 or a2), float(b)))
        except ValueError:
            pass
    return out


def _pair_forms(v):
    if not _num(v):
        return []
    out = [v, abs(v), v * 100, abs(v) * 100]
    if abs(v) >= 60 and v % 60 == 0:
        out.append(v / 60)
    return out


def pair_fits(pairs, ch):
    """True when one stated pair is this change's old and new value (units converted)."""
    old, new = ch.get("old"), ch.get("new")
    return any(any(_close(a, f) for f in _pair_forms(old)) and
               any(_close(b, f) for f in _pair_forms(new)) for a, b in pairs)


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
                "pairs": line_pairs(line),
                "fix": bool(_FIX.search(low)),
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
        # A word that is also in the hero, ability or item name says nothing about the stat
        # ("Hyper Beam: effect revisions" is not about "Beam lifesteal").
        name_words = set()
        for n in (entity, section, ch.get("entity_name"), ch.get("section_name")):
            name_words |= {_stem(w) for w in _WORD.findall((n or "").lower())}
        words = (words - name_words) or words  # "Spirit Lifesteal: Spirit Lifesteal 22% to 16%"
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
        if ch.get("children"):
            # A cluster of values added or removed together: a line without numbers that
            # shares two of its words ("Rejuvenator crystal drop time no longer depends ...").
            cwords = set(words)
            for c in ch["children"]:
                cwords |= stat_words(c.get("label") or "")
            for ln in plain + strong:
                if not ln["pairs"] and len(cwords & ln["words"]) >= 2:
                    return IN_NOTES, ln["text"]
            return UNMATCHED, None
        # A line that states "from A to B" only matches a change from A to B.
        def fits(ln):
            return not ln["pairs"] or pair_fits(ln["pairs"], ch)
        # A line that names the entity: the stat or the new value is enough. A heading (only
        # the name) is not a note; a bug fix or a sound or visual line needs the new value.
        for ln in strong:
            if not fits(ln) or len(ln["words"] - name_words) < 2:
                continue
            if ln["fix"]:
                if has_value(ln["numbers"], ch, strict=True):
                    return IN_NOTES, ln["text"]
                continue
            if kind in ("added", "removed") or words & ln["words"] or \
                    has_value(ln["numbers"], ch, strict=True):
                return IN_NOTES, ln["text"]
        # A line that names only the hero: stat and value. A line that names no one (a
        # game-wide line, often a table of numbers): two words of the stat and a value.
        for ln in weak:
            if fits(ln) and not ln["fix"] and words & ln["words"] and \
                    has_value(ln["numbers"], ch):
                return IN_NOTES, ln["text"]
        groups = word_groups(ch.get("label", ""))
        need = min(2, len(groups))
        for ln in plain:
            hits = sum(1 for g in groups if g & ln["words"])
            if fits(ln) and not ln["fix"] and hits >= need and words & ln["words"] and \
                    has_value(ln["numbers"], ch):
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
        if ch.get("group") not in ("heroes", "items"):
            continue  # NPCs, map objects and game-wide blocks are not named in the notes
        names.add(ch.get("entity_name") or "")
        if ch.get("group") == "heroes" and ch.get("section") not in ("base", "hero"):
            names.add(ch.get("section_name") or "")
    names -= {"", "Weapon", "Melee", "Game", "All heroes", "Base stats"}
    return names


def annotate(changes, lines, known_names=()):
    """Set `notes` (status), `note` (matching line) and `note_index` (its index in `lines`).

    Internal rows (particles, sounds, UI) are not checked. Rows from the generic structural diff
    (`layer` "mechanic") are never called "not in notes": their wording is the file's, not the
    game's, so a missing line says too little; they stay "unmatched" unless a line matches."""
    if not lines:
        for ch in changes:
            ch["notes"] = None if ch.get("layer") == "internal" else NO_NOTES
            ch["note"] = None
            ch["note_index"] = None
        return
    m = Matcher(lines, names_for(changes) | set(known_names))
    index = {}
    for i, line in enumerate(lines):
        index.setdefault(line, i)
    for ch in changes:
        if ch.get("layer") == "internal":
            ch["notes"], ch["note"], ch["note_index"], ch["note_ref"] = None, None, None, None
            continue
        status, line = m.check(ch)
        if status == NOT_IN_NOTES and ch.get("layer") == "mechanic":
            status = UNMATCHED
        ch["notes"], ch["note"] = status, line
        ch["note_index"] = index.get(line) if line else None
        ch["note_ref"] = None
    # One note line is shown once: the row whose old and new values the line states (else the
    # first row) keeps it; the others point to that row with `note_ref`.
    by_line = {}
    for ch in changes:
        if ch.get("note"):
            by_line.setdefault(ch["note"], []).append(ch)
    for line, rows in by_line.items():
        if len(rows) < 2:
            continue
        pairs = line_pairs(line)
        best = max(rows, key=lambda r: (bool(pairs) and pair_fits(pairs, r),
                                        -rows.index(r)))
        for r in rows:
            if r is not best and best.get("id"):
                r["note"], r["note_index"], r["note_ref"] = None, None, best["id"]
