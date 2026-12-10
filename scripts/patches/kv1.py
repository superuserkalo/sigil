"""A small reader for Valve KeyValues (KV1) localisation files: `"lang" { "Tokens" { "k" "v" } }`.

Only what the game's `resource/localization/*_english.txt` files use: quoted keys and values,
`//` comments, braces and platform conditionals such as `[$WIN32]` (skipped). Values may span
lines. Input is untrusted; a malformed file raises `KV1Error`.
"""

import re


class KV1Error(ValueError):
    pass


_TOKEN = re.compile(
    r"""
    (?P<ws>[\s﻿]+)
  | (?P<comment>//[^\n]*)
  | (?P<str>"(?P<body>(?:[^"\\]|\\.)*)")
  | (?P<open>\{)
  | (?P<close>\})
  | (?P<cond>\[[^\]\n]*\])
  | (?P<bare>[^\s"{}\[\]]+)
    """,
    re.VERBOSE | re.DOTALL,
)

_ESC = re.compile(r"\\(.)", re.DOTALL)
_ESCAPES = {"n": "\n", "t": "\t", '"': '"', "\\": "\\"}


def _unescape(s):
    return _ESC.sub(lambda m: _ESCAPES.get(m.group(1), "\\" + m.group(1)), s)


def tokens(text):
    """Return the `Tokens` table of a localisation file as a dict (later keys win)."""
    out = {}
    stack = []
    pending = None
    pos = 0
    n = len(text)
    while pos < n:
        m = _TOKEN.match(text, pos)
        if m is None:
            raise KV1Error(f"unexpected character at offset {pos}")
        pos = m.end()
        kind = m.lastgroup
        if kind in ("ws", "comment", "cond"):
            continue
        if kind == "open":
            if pending is None:
                raise KV1Error("block without a name")
            stack.append(pending.lower())
            pending = None
            if len(stack) > 16:
                raise KV1Error("nesting too deep")
            continue
        if kind == "close":
            if not stack:
                raise KV1Error("unbalanced '}'")
            stack.pop()
            pending = None
            continue
        value = _unescape(m.group("body")) if kind == "str" else m.group()
        if pending is None:
            pending = value
        else:
            if stack and stack[-1] == "tokens":
                out[pending] = value
            pending = None
    if stack:
        raise KV1Error("unterminated block")
    return out
