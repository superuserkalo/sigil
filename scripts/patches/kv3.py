"""A small reader for Valve KeyValues3 text, as dumped in GameTracking-Deadlock.

Only the text encoding is supported. The reader never evaluates anything: it turns text into
dicts, lists, strings, numbers, booleans and None. Typed values such as
`resource_name:"x.vpcf"` or `subclass: { ... }` keep only their value; the type prefix is
recorded in `Typed` for strings so callers can skip resource references.

Input is untrusted. Limits: total size (checked by the caller), nesting depth (`MAX_DEPTH`).
A malformed file raises `KV3Error`; it never returns a partial result.
"""

import re

MAX_DEPTH = 64


class KV3Error(ValueError):
    pass


class Typed(str):
    """A string value that carried a type prefix, for example resource_name or soundevent."""

    __slots__ = ("kind",)

    def __new__(cls, value, kind):
        obj = str.__new__(cls, value)
        obj.kind = kind
        return obj


_TOKEN = re.compile(
    r"""
    (?P<ws>[ \t\r\n,]+)
  | (?P<lcomment>//[^\n]*)
  | (?P<bcomment>/\*.*?\*/)
  | (?P<header><!--.*?-->)
  | (?P<mstr>\"\"\"\r?\n?(?P<mbody>.*?)\r?\n?\"\"\")
  | (?P<str>"(?P<sbody>(?:[^"\\]|\\.)*)")
  | (?P<punct>[{}\[\]=])
  | (?P<binary>\#\[[0-9A-Fa-f \t\r\n]*\])
  | (?P<typed>[A-Za-z_][A-Za-z0-9_]*:(?=[\s"{\[]|$))
  | (?P<num>[-+]?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?(?![A-Za-z0-9_.]))
  | (?P<ident>[A-Za-z_][A-Za-z0-9_.:\-]*)
    """,
    re.VERBOSE | re.DOTALL,
)

_ESCAPES = {"n": "\n", "t": "\t", "r": "\r", '"': '"', "\\": "\\", "'": "'"}
_ESC_RE = re.compile(r"\\(.)")


def _unescape(body):
    if "\\" not in body:
        return body
    return _ESC_RE.sub(lambda m: _ESCAPES.get(m.group(1), m.group(1)), body)


def _tokens(text):
    pos = 0
    n = len(text)
    match = _TOKEN.match
    while pos < n:
        m = match(text, pos)
        if m is None:
            line = text.count("\n", 0, pos) + 1
            raise KV3Error(f"unexpected character {text[pos]!r} at line {line}")
        kind = m.lastgroup
        pos = m.end()
        if kind in ("ws", "lcomment", "bcomment", "header"):
            continue
        if kind == "mstr":
            yield ("str", m.group("mbody"), m.start())
        elif kind == "str":
            yield ("str", _unescape(m.group("sbody")), m.start())
        elif kind == "punct":
            yield (m.group(), None, m.start())
        elif kind == "num":
            raw = m.group()
            if any(c in raw for c in ".eE"):
                value = float(raw)
            else:
                value = int(raw)
            yield ("num", value, m.start())
        elif kind == "typed":
            yield ("typed", m.group()[:-1], m.start())
        elif kind == "binary":
            yield ("binary", m.group(), m.start())
        else:  # ident
            yield ("ident", m.group(), m.start())
    yield ("eof", None, n)


class _Parser:
    def __init__(self, text):
        self.text = text
        self.toks = _tokens(text)
        self.cur = next(self.toks)

    def fail(self, msg):
        line = self.text.count("\n", 0, self.cur[2]) + 1
        raise KV3Error(f"{msg} at line {line}")

    def advance(self):
        tok = self.cur
        if tok[0] == "eof":
            self.fail("unexpected end of input")
        self.cur = next(self.toks)
        return tok

    def value(self, depth):
        if depth > MAX_DEPTH:
            self.fail("nesting too deep")
        kind, val, _ = self.advance()
        if kind == "{":
            return self.obj(depth + 1)
        if kind == "[":
            return self.arr(depth + 1)
        if kind in ("str", "num"):
            return val
        if kind == "ident":
            if val == "true":
                return True
            if val == "false":
                return False
            if val == "null":
                return None
            return val  # bare enum-like word
        if kind == "typed":
            inner = self.value(depth)
            if isinstance(inner, str):
                return Typed(inner, val)
            return inner
        if kind == "binary":
            return Typed(val, "binary")
        self.cur = (kind, val, _)
        self.fail(f"expected a value, got {kind}")

    def obj(self, depth):
        out = {}
        while True:
            kind, val, _ = self.cur
            if kind == "}":
                self.advance()
                return out
            if kind not in ("ident", "str", "num"):
                self.fail(f"expected a key, got {kind}")
            self.advance()
            key = str(val)
            if self.cur[0] != "=":
                self.fail("expected '='")
            self.advance()
            out[key] = self.value(depth)

    def arr(self, depth):
        out = []
        while True:
            if self.cur[0] == "]":
                self.advance()
                return out
            if self.cur[0] == "eof":
                self.fail("unterminated array")
            out.append(self.value(depth))


def loads(text):
    """Parse KV3 text and return the root object (a dict)."""
    if not isinstance(text, str):
        raise KV3Error("input must be text")
    p = _Parser(text)
    if p.cur[0] != "{":
        p.fail("expected '{' at the root")
    p.advance()
    root = p.obj(1)
    if p.cur[0] != "eof":
        p.fail("trailing content after the root object")
    return root
