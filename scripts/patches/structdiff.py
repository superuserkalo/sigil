"""A generic structural diff of two parsed KeyValues3 trees.

The semantic readers in gamedata.py know hero stats, ability properties and upgrades, weapons,
item tiers and the economy tables. Everything else in a tracked file is compared here, so no
change in a tracked file is dropped without a trace:

- a scalar leaf that changed gives (path, old, new),
- a key or list entry that appeared or went away gives an added or removed entry; a whole block
  is summarised by its `_my_subclass_name` or `_class`, never listed leaf by leaf,
- a list of plain strings (a set of names) is compared entry by entry.

Paths are tuples of raw parts: dict keys as they are, list entries as `[3]` (by position) or
`[=name]` (matched by an identity key such as `_my_subclass_name`). The caller decides which
paths a semantic reader already covers (`covered`) and how to word them (`label_for`).

`layer()` sorts a change into "mechanic" (it can change how the game plays) or "internal"
(particles, sounds, images, models, colours, UI and text plumbing). The rules are word lists on
the path and the value; see NOISE_WORDS and NOISE_VALUE.
"""

import re

import kv3

# Keys that are bookkeeping in every block, never a change in themselves.
META_KEYS = {"_class", "_my_subclass_name", "_base", "_include", "_editor", "generic_data_type",
             "_not_pickable", "_singleton"}
# List entries are matched by the first of these keys that is unique in both lists.
IDENTITY_KEYS = ("_my_subclass_name", "m_strPropertyName", "m_strName", "m_eModifierValue",
                 "_class", "m_strAbilityName", "m_strValueName")

# A path part (split into words) with one of these words is internal plumbing.
NOISE_WORDS = {
    "particle", "particles", "sound", "sounds", "snd", "vo", "voice", "music", "audio", "sfx",
    "css", "loc", "localization", "localized", "localize", "tooltip", "tooltips", "icon",
    "icons", "image", "images", "portrait", "model", "models", "material", "materials", "anim",
    "animate", "animation", "animations", "anims", "sequence", "color", "colour", "colors",
    "camera", "decal", "decals", "crosshair", "hud", "ui", "display", "glow", "lighting",
    "tint", "debug", "editor", "ping", "shake", "screen", "vfx", "fx", "preview", "hidden",
    "sort", "search", "gender", "card", "render", "outline", "ragdoll", "cosmetic", "skin",
    "footstep", "footsteps", "attachment", "bone", "minimap", "tracer", "impact", "muzzle",
    "rumble", "vibration", "panorama", "layout", "style", "font", "text", "desc",
    "description", "emissive", "logo", "roster", "vmap", "dof", "flash", "glitch", "bot",
    "bots", "lod", "shader", "texture", "overhead", "indicator", "visual", "visuals",
    "spectator", "replay", "killcam", "hint", "tutorial", "label", "labels",
    # shop suggestions and draft pools: statistics and tables, not how a hero plays
    "popular", "popularity", "bucketing", "recommended",
}
_VALUE_NOISE = re.compile(
    r"(\.(?:vpcf|vsnd|vsndevts|vmdl|vmat|vtex|psd|png|svg|jpg|tga|vmap|vanmgrph|vnmgraph|vrman|"
    r"vdata|vfx|xml|css|js)\b|^file://|^#|^panorama:|^resource_name:|^soundevent:|^particles/|"
    r"^models/|^materials/|^sounds?/)", re.I)
_CAMEL = re.compile(r"(?<=[a-z0-9])(?=[A-Z])|(?<=[A-Z])(?=[A-Z][a-z])")
_HUNGARIAN = re.compile(r"^(?:m_)?(?:fl|n|i|b|e|str|vec|map|un|f|s|h|sz|v|bits|ang|clr|q)?(?=[A-Z])")
MAX_TEXT = 160


class Change:
    __slots__ = ("path", "op", "old", "new")

    def __init__(self, path, op, old, new):
        self.path, self.op, self.old, self.new = path, op, old, new

    def __repr__(self):  # pragma: no cover - debugging aid
        return f"Change({self.path!r}, {self.op}, {self.old!r}, {self.new!r})"


def words(part):
    part = re.sub(r"^\[=?|\]$", "", str(part))
    part = _HUNGARIAN.sub("", part)
    return [w.lower() for w in _CAMEL.sub(" ", part.replace("_", " ")).split() if w]


def typed_text(value):
    """A Typed string keeps its kind as a prefix, so its noise is visible to `layer`."""
    if isinstance(value, kv3.Typed):
        return f"{value.kind}:{str(value)}"
    return value


def is_noise_value(value):
    return isinstance(value, str) and bool(_VALUE_NOISE.search(value.strip()))


def block_name(value):
    """The name of a subclass block: `_my_subclass_name`, else `_class`, else None."""
    if isinstance(value, dict):
        for k in ("_my_subclass_name", "_class", "m_strName"):
            v = value.get(k)
            if isinstance(v, str) and v:
                return v
    return None


def _identity(old, new):
    """The identity key that names every entry of both lists, unique within each."""
    items = old + new
    if not items or not all(isinstance(x, dict) for x in items):
        return None
    for key in IDENTITY_KEYS:
        ok = True
        for lst in (old, new):
            vals = [x.get(key) for x in lst]
            if not all(isinstance(v, str) and v for v in vals) or len(set(vals)) != len(vals):
                ok = False
                break
        if ok:
            return key
    return None


def _scalar(v):
    return v is None or isinstance(v, (bool, int, float, str))


def diff(old, new, path=(), covered=None, out=None, depth=0):
    """Append Change entries for everything that differs between two trees."""
    if out is None:
        out = []
    if old == new or depth > 40:
        return out
    if covered and covered(path, old, new):
        return out
    if isinstance(old, dict) and isinstance(new, dict):
        for k in sorted(set(old) | set(new), key=str):
            if k in META_KEYS:
                continue
            p = path + (k,)
            if k not in old:
                if not (covered and covered(p, None, new[k])):
                    out.append(Change(p, "added", None, new[k]))
            elif k not in new:
                if not (covered and covered(p, old[k], None)):
                    out.append(Change(p, "removed", old[k], None))
            else:
                diff(old[k], new[k], p, covered, out, depth + 1)
        if block_name(old) != block_name(new) and (old.get("_class") != new.get("_class")):
            out.append(Change(path + ("_class",), "changed", old.get("_class"), new.get("_class")))
        return out
    if isinstance(old, list) and isinstance(new, list):
        _diff_list(old, new, path, covered, out, depth)
        return out
    out.append(Change(path, "changed", old, new))
    return out


def _diff_list(old, new, path, covered, out, depth):
    if all(isinstance(x, str) for x in old + new) and (
            len(set(old)) == len(old) and len(set(new)) == len(new)):
        # A set of names, such as properties a modifier reads.
        for v in sorted(set(new) - set(old)):
            out.append(Change(path + (f"[={v}]",), "added", None, v))
        for v in sorted(set(old) - set(new)):
            out.append(Change(path + (f"[={v}]",), "removed", v, None))
        return
    key = _identity(old, new)
    if key:
        o = {x[key]: x for x in old}
        n = {x[key]: x for x in new}
        for name in sorted(set(o) | set(n)):
            p = path + (f"[={name}]",)
            if name not in o:
                out.append(Change(p, "added", None, n[name]))
            elif name not in n:
                out.append(Change(p, "removed", o[name], None))
            else:
                diff(o[name], n[name], p, covered, out, depth + 1)
        return
    for i in range(max(len(old), len(new))):
        p = path + (f"[{i}]",)
        if i >= len(old):
            if not (covered and covered(p, None, new[i])):
                out.append(Change(p, "added", None, new[i]))
        elif i >= len(new):
            if not (covered and covered(p, old[i], None)):
                out.append(Change(p, "removed", old[i], None))
        else:
            diff(old[i], new[i], p, covered, out, depth + 1)


def layer(change):
    """"internal" for plumbing (see the module doc), else "mechanic"."""
    for part in change.path:
        if set(words(part)) & NOISE_WORDS:
            return "internal"
    for v in (change.old, change.new):
        v = typed_text(v)
        if isinstance(v, str) and is_noise_value(v):
            return "internal"
        if isinstance(v, dict):
            name = block_name(v) or ""
            if set(words(name)) & NOISE_WORDS:
                return "internal"
    return "mechanic"


def summarise(value):
    """A short plain value for a page: scalars as they are, blocks and lists as text."""
    value = typed_text(value)
    if value is None or isinstance(value, (bool, int, float)):
        return value
    if isinstance(value, str):
        return value if len(value) <= MAX_TEXT else value[:MAX_TEXT - 3] + "..."
    if isinstance(value, dict):
        name = block_name(value)
        if name:
            return humanize_name(name)
        keys = [k for k in sorted(value, key=str) if k not in META_KEYS]
        if keys and all(_scalar(typed_text(value[k])) for k in keys):
            text = ", ".join(f"{humanize_part(k).lower()} {typed_text(value[k])}" for k in keys)
            if len(text) <= MAX_TEXT:
                return text
        return f"block of {len(keys)} value{'s' if len(keys) != 1 else ''}"
    if isinstance(value, list):
        if all(_scalar(typed_text(x)) and not isinstance(x, dict) for x in value):
            text = ", ".join(str(typed_text(x)) for x in value)
            if len(text) <= MAX_TEXT:
                return text
        return f"list of {len(value)}"
    return str(value)[:MAX_TEXT]


def humanize_name(name):
    """`modifier_sticky_bomb_bonus_damage` reads "sticky bomb bonus damage"."""
    name = re.sub(r"^(?:modifier_|citadel_|ability_|upgrade_)+", "", str(name))
    w = _CAMEL.sub(" ", name.replace("_", " ")).split()
    return " ".join(x.lower() if not (x.isupper() and len(x) > 1) else x for x in w) or str(name)


def humanize_part(part):
    part = str(part)
    m = re.match(r"^\[=(.*)\]$", part)
    if m:
        return humanize_name(m.group(1))
    m = re.match(r"^\[(\d+)\]$", part)
    if m:
        return str(int(m.group(1)) + 1)
    w = words(part)
    if not w:
        return part
    text = " ".join(w)
    return text[:1].upper() + text[1:]


def path_label(path):
    """Words for a path: "Revive cooldown buff modifier: attributes"."""
    parts = [humanize_part(p) for p in path]
    out = []
    for p in parts:
        if out and re.match(r"^\d+$", p):
            out[-1] = f"{out[-1]} {p}"
        else:
            out.append(p)
    text = ": ".join(out)
    return text[:1].upper() + text[1:] if text else "Value"
