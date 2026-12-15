"""Read Valve's DumpSource2 console lists (convars.txt and commands.txt).

Both files list one entry per block, blocks separated by a blank line:

    name default (min: 0, max: 2, flag flag ...)      convars.txt
    name (flag flag ...)                               commands.txt
    <TAB>help text, or <no description>
    <TAB>a further help line, rarely

The default may be quoted ("" for an empty string). The part in parentheses is always the last
one on the line: it may start with `min:`, `max:` and `enum:` fields, then the flags. Everything
read here is untrusted data: it is only split into strings, never run.
"""

import re

NO_HELP = "<no description>"
UNKNOWN = "UNKNOWN VALUE TYPE"
_NAME = re.compile(r"^[+\-]?[A-Za-z0-9_][\w.\-]*$")
_FIELD = re.compile(r"^(min|max|enum):\s*(.*)$")


class DumpError(ValueError):
    pass


def _head(line, kind):
    """One entry's first line as (name, default, min, max, flags)."""
    if kind == "var" and line.endswith(" " + UNKNOWN):
        # Older dumps could not read some values: the facts are unknown, not empty.
        name = line[: -len(UNKNOWN) - 1]
        if not _NAME.match(name):
            raise DumpError(f"bad name: {name[:80]!r}")
        return name, None, None, None, []
    cut = line.rfind(" (")
    if cut <= 0 or not line.endswith(")"):
        raise DumpError(f"no flags on line: {line[:80]!r}")
    left, inner = line[:cut], line[cut + 2:-1]
    if kind == "command":
        name, default = left, None
    else:
        name, sep, default = left.partition(" ")
        if not sep:
            raise DumpError(f"no default on line: {line[:80]!r}")
        if len(default) >= 2 and default[0] == '"' and default[-1] == '"':
            default = default[1:-1]
    if not _NAME.match(name):
        raise DumpError(f"bad name: {name[:80]!r}")
    lo = hi = None
    flags = []
    for part in (p.strip() for p in inner.split(",")):
        m = _FIELD.match(part)
        if not m:
            flags = part.split()  # the flags are the one part that is not a field
        elif m.group(1) == "min":
            lo = m.group(2)
        elif m.group(1) == "max":
            hi = m.group(2)
    for f in flags:
        if not re.match(r"^[a-z0-9_]+$", f):
            raise DumpError(f"bad flag {f[:40]!r} on {name}")
    return name, default, lo, hi, sorted(set(flags))


def parse(text, kind):
    """Every entry of one dump file: [{name, kind, default, min, max, flags, help}], by name.
    kind is "var" (convars.txt) or "command" (commands.txt)."""
    if kind not in ("var", "command"):
        raise ValueError(kind)
    out = {}
    entry = None
    for raw in text.replace("\r\n", "\n").split("\n"):
        if not raw.strip():
            entry = None
            continue
        if raw.startswith("\t"):
            if entry is None:
                raise DumpError(f"help line without an entry: {raw[:80]!r}")
            line = raw.strip()
            if line and line != NO_HELP:
                entry["help"] = (entry["help"] + "\n" + line) if entry["help"] else line
            continue
        name, default, lo, hi, flags = _head(raw.rstrip(), kind)
        entry = {"name": name, "kind": kind, "default": default, "min": lo, "max": hi,
                 "flags": flags, "help": ""}
        # A name listed twice keeps its first entry (the dump never does this today).
        out.setdefault(name, entry)
    return [out[n] for n in sorted(out)]
