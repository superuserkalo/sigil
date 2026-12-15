"""The console command index (/deadlock-console-commands) for build.py.

build.py hands the page with `kind: cvars` to `build_page` here. The data is site/data/cvars.json
(scripts/cvars/generate.py writes it from the game's own console lists). The search runs in the
browser (console.js, console.css) and loads that file after the page; the HTML written here holds
the first rows of the list and, by topic, the settings players use most, so the page has real
content without script and for search engines.
"""

import json
import re
from pathlib import Path
from urllib.parse import quote

ROOT = Path(__file__).resolve().parent
DATA = ROOT / "data" / "cvars.json"
JSON_URL = "/data/cvars.json"

# Topics by the first word of a name (before the first underscore, +/- dropped). A name whose
# whole text is listed matches too (bind, sensitivity). Order is the order on the page; the
# first topic that matches wins.
TOPICS = [
    ("gameplay", "Deadlock gameplay and HUD", ["citadel", "citdael", "deadlock", "hud", "ping", "cast",
                                               "modifier", "gameinstructor", "chatwheel", "crosshair"]),
    ("input", "Mouse, keys and controller", ["sensitivity", "m", "mouse", "joy", "joystick", "bind", "unbind",
                                             "binddefaults", "bindtoggle", "unbindall", "key", "in", "zoom",
                                             "cam", "alias"]),
    ("graphics", "Graphics and frame rate", ["r", "mat", "csm", "sc", "fog", "particle", "gfx", "vulkan", "fps",
                                             "engine", "shatterglass", "videocfg", "lb", "viewmodel", "fov"]),
    ("sound", "Sound and voice", ["snd", "audio", "voice", "volume", "cc", "adsp", "dsp", "sound", "music"]),
    ("network", "Network, demos and spectating", ["net", "tv", "demo", "spec", "rate", "connect", "disconnect",
                                                  "retry", "record", "stop", "playdemo", "status"]),
    ("client", "Client", ["cl", "c"]),
    ("server", "Server and match", ["sv", "mp", "bot", "host", "map", "changelevel", "kick", "say"]),
    ("developer", "Developer and debug", ["nav", "navspace", "ai", "npc", "ent", "script", "debugoverlay", "phys",
                                          "ragdoll", "animgraph", "ag2", "dev", "developer", "vprof", "mem"]),
]
OTHER = ("other", "Everything else")
HIDE_BY_DEFAULT = ("developmentonly", "hidden")
# Flags offered as filters, in this order. The rest are still shown on each entry.
FILTER_FLAGS = ["cheat", "archive", "release", "replicated", "userinfo", "per_user", "notify",
                "client_can_execute", "protected"]
FIRST_ROWS = 40     # rows written into the list before the script takes over
TOPIC_ROWS = 10     # rows per topic in the static "By topic" lists


def load():
    if not DATA.exists():
        return None
    data = json.loads(DATA.read_text())
    flags = data["flags"]
    items = []
    for row in data["items"]:
        e = dict(zip(data["fields"], row))
        e["flags"] = [flags[i] for i in range(len(flags)) if e["flags"] >> i & 1]
        items.append(e)
    data["items"] = items
    return data


def topic_of(name):
    bare = name.lstrip("+-").lower()
    first = bare.split("_", 1)[0]
    for tid, _, words in TOPICS:
        if bare in words or first in words:
            return tid
    if name[:1] in "+-":
        return "input"
    return OTHER[0]


def retail(e):
    return not any(f in e["flags"] for f in HIDE_BY_DEFAULT)


def useful(e):
    """A setting a player might reach for: in the retail game, not cheat-protected, described by
    Valve, and saved or marked for the public game."""
    f = e["flags"]
    return (retail(e) and "cheat" not in f and e["help"]
            and any(x in f for x in ("archive", "release", "per_user", "userinfo")))


def tier(e):
    """The order of the list with no search: what players use first (console.js tier() agrees)."""
    if useful(e):
        return 0 if "archive" in e["flags"] else 1
    return 2 if (e["help"] and "cheat" not in e["flags"]) else 3


def query_link(name):
    return "/deadlock-console-commands?q=" + quote("^" + name + "$", safe="")


def first_line(text):
    return (text or "").split("\n", 1)[0]


def row_html(esc, e):
    """One row as the script writes it too (console.js row()), closed."""
    is_var = e["kind"] == "v"
    value = (f'<span class="cx-def">{esc(e["default"]) if e["default"] else "<i>empty</i>"}</span>' if is_var
             else '<span class="cx-def cx-def--cmd">command</span>')
    marks = "".join(f'<span class="cx-mark">{m}</span>' for f, m in (("cheat", "cheat"),) if f in e["flags"])
    help_ = esc(first_line(e["help"])) if e["help"] else '<span class="cx-none">No description</span>'
    return (f'<li class="cx-row"><div class="cx-row__line"><div class="cx-row__main">'
            f'<span class="cx-name">{esc(e["name"])}</span>{value}'
            f'<span class="cx-help">{marks}{help_}</span></div></div></li>')


def build_page(page, pages, b):
    """Write /deadlock-console-commands (HTML and Markdown twin). `b` is build.py's namespace."""
    esc, SITE, inline = b["esc"], b["SITE"], b["inline"]
    slug = page["slug"]
    data = load()
    items = data["items"] if data else []
    total = len(items)
    shown = [e for e in items if retail(e)]
    build = data.get("build") if data else None
    updated = data.get("updated") if data else None

    body_md = page["body"].strip()
    lede = body_md.split("\n\n", 1)[0]
    faq = []
    if "## Questions" in body_md:
        text = body_md.split("## Questions", 1)[1]
        faq = [(q.strip(), a.strip()) for q, a in
               re.findall(r"^### (.+?)\n\n(.+?)(?=\n\n### |\n*\Z)", text.strip() + "\n", re.S | re.M)]

    by_topic = {tid: [] for tid, _, _ in TOPICS + [OTHER + ([],)]}
    counts = {tid: 0 for tid in by_topic}
    for e in shown:
        t = topic_of(e["name"])
        counts[t] += 1
        if useful(e):
            by_topic[t].append(e)
    for rows in by_topic.values():
        rows.sort(key=lambda e: "archive" not in e["flags"])  # saved settings first, by name within
    topics = [(tid, name) for tid, name, _ in TOPICS] + [OTHER]

    jsonld = [
        b["breadcrumb_ld"](page),
        {
            "@type": "WebApplication",
            "@id": SITE + "/" + slug + "#tool",
            "name": page["h1"],
            "description": page["description"],
            "url": SITE + "/" + slug,
            "applicationCategory": "ReferenceApplication",
            "operatingSystem": "Any (runs in the browser)",
            "browserRequirements": "Search requires JavaScript",
            "isAccessibleForFree": True,
            "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
            "inLanguage": "en",
            "dateModified": updated or page["updated"],
            "about": {"@type": "VideoGame", "name": "Deadlock",
                      "publisher": {"@type": "Organization", "name": "Valve"}},
        },
    ]
    if faq:
        jsonld.append({
            "@type": "FAQPage",
            "@id": SITE + "/" + slug + "#questions",
            "mainEntity": [{"@type": "Question", "name": q,
                            "acceptedAnswer": {"@type": "Answer", "text": b["plain"](a)}} for q, a in faq],
        })

    # The list as served: the first rows A to Z of what the default view shows.
    first_rows = "".join(row_html(esc, e) for e in sorted(shown, key=tier)[:FIRST_ROWS])
    chips = "".join(
        f'<button type="button" class="chip cx-flag" data-flag="{f}" aria-pressed="false">'
        f'<span class="cx-flag__not">not </span>{f}</button>' for f in FILTER_FLAGS)
    topic_nav = "".join(f'<li><a href="#{tid}">{esc(name)}</a><span>{counts[tid]:,}</span></li>'
                        for tid, name in topics if counts[tid])
    topic_html = []
    for tid, name in topics:
        rows = by_topic[tid][:TOPIC_ROWS]
        if not counts[tid]:
            continue
        lis = "".join(
            f'<li><a class="cx-tname" href="{esc(query_link(e["name"]))}">{esc(e["name"])}</a>'
            + (f'<span class="cx-tdef">{esc(e["default"])}</span>' if e["kind"] == "v" and e["default"]
               else '<span class="cx-tdef cx-tdef--cmd">empty</span>' if e["kind"] == "v"
               else '<span class="cx-tdef cx-tdef--cmd">command</span>')
            + f'<span class="cx-thelp">{esc(first_line(e["help"]))}</span></li>' for e in rows)
        topic_html.append(
            f'<section class="cx-topic" id="{tid}" aria-labelledby="{tid}-h">'
            f'<div class="cx-topic__head"><h3 id="{tid}-h">{esc(name)}</h3>'
            f'<a class="cx-topic__all" href="/{slug}?topic={tid}" data-topic="{tid}">All {counts[tid]:,}</a></div>'
            + (f'<ul class="cx-tlist">{lis}</ul>' if lis else "") + "</section>")

    by_slug = {p["slug"]: p for p in pages}
    related = [by_slug[s] for s in page["related"] if s in by_slug]
    rel_html = "".join(f'<li><a href="/{p["slug"]}">{esc(p["nav"])}</a><span>{esc(p["line"])}</span></li>'
                       for p in related)
    faq_html = b["faq_html"]([(q, a, False) for q, a in faq])
    topic_json = json.dumps({tid: words for tid, _, words in TOPICS}, separators=(",", ":"))
    meta = (f"Build {build}, read {updated}" if build else "")

    head = b["head"](page["title"], page["description"], "/" + slug, f"/{slug}.md", jsonld)
    head = head.replace(
        '<link rel="stylesheet" href="/styles.css">',
        '<link rel="stylesheet" href="/styles.css">\n<link rel="stylesheet" href="/console.css">',
    ).replace("</head>", '<script defer src="/console.js"></script>\n</head>')
    tips = [
        ("fov sens", "every word, in the name or the help"),
        ("-debug", "leave out what matches"),
        ('"field of view"', "an exact phrase"),
        ("^citadel_", "names that start with it"),
        ("_fov$", "names that end with it"),
        ("citadel_*_fov", "a wildcard in the name"),
        ("/^r_.*shadow/", "a regular expression"),
    ]
    tips_html = "".join(f"<li><code>{esc(t)}</code><span>{esc(d)}</span></li>" for t, d in tips)
    out = [head, b["header"](pages)]
    out.append(f"""<main id="main" class="cx" data-total="{total}" data-json="{JSON_URL}" data-topics='{esc(topic_json)}'>
  <div class="wrap">
    <nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Sigil</a></li><li><span aria-current="page">{esc(page["nav"])}</span></li></ol></nav>
    <header class="cx-head">
      <h1 id="page-title" class="display">{esc(page["h1"])}</h1>
      <p class="cx-lede">{inline(lede)}</p>
      <p class="cx-meta"><span>{total:,} entries</span><span>{meta}</span><a class="textlink" href="{JSON_URL}">JSON</a></p>
    </header>
    <section class="cx-tool" id="search" aria-label="Search the list">
      <div class="cx-search">
        <div class="field cx-field">
          <label class="vh" for="cx-q">Search commands and cvars</label>
          <input class="field__in" id="cx-q" type="search" placeholder="Search commands and cvars" autocomplete="off" spellcheck="false" autocapitalize="off" enterkeyhint="search" aria-describedby="cx-tips-body" aria-controls="cx-list">
          <kbd class="cx-kbd" aria-hidden="true">/</kbd>
          <button type="button" class="field__x" data-clear aria-label="Clear the search" hidden></button>
        </div>
        <button type="button" class="cx-filters-btn" aria-expanded="false" aria-controls="cx-filters" data-filters>Filters<span data-nfilters></span></button>
      </div>
      <div class="cx-filters" id="cx-filters">
      <div class="cx-controls">
        <div class="seg" role="group" aria-label="Kind" data-seg="kind"><button type="button" class="seg__b" data-v="" aria-pressed="true">All</button><button type="button" class="seg__b" data-v="v" aria-pressed="false">Variables</button><button type="button" class="seg__b" data-v="c" aria-pressed="false">Commands</button></div>
        <div class="seg" role="group" aria-label="Scope" data-seg="scope"><button type="button" class="seg__b" data-v="" aria-pressed="true">Retail</button><button type="button" class="seg__b" data-v="all" aria-pressed="false">Everything</button></div>
        <div class="seg cx-sort" role="group" aria-label="Sort" data-seg="sort"><button type="button" class="seg__b" data-v="" aria-pressed="true">Best match</button><button type="button" class="seg__b" data-v="name" aria-pressed="false">Name</button><button type="button" class="seg__b" data-v="new" aria-pressed="false">Newest</button></div>
      </div>
      <div class="cx-flags" role="group" aria-label="Flags: press once to require, twice to leave out">{chips}</div>
      </div>
      <div class="cx-status">
        <p class="cx-count" id="cx-count" aria-live="polite">{len(shown):,} of {total:,} in the retail game</p>
        <details class="fold cx-tips"><summary><span>Search tips</span><span class="qa__mark" aria-hidden="true"></span></summary>
          <div id="cx-tips-body"><ul class="cx-tips__list">{tips_html}</ul><p class="cx-tips__keys"><kbd>/</kbd> search, <kbd>↑</kbd> <kbd>↓</kbd> move, <kbd>Enter</kbd> open, <kbd>C</kbd> copy the name</p></div>
        </details>
      </div>
      <div class="cx-box" data-box>
        <div class="cx-cols" aria-hidden="true"><span>Name</span><span>Default</span><span>Description</span></div>
        <ul class="cx-list" id="cx-list" aria-label="Results" data-probe-ok="clipped">{first_rows}</ul>
        <p class="cx-nojs" data-nojs>Search needs JavaScript. The settings players use most are listed by topic below.</p>
      </div>
    </section>
    <section class="cx-topics" aria-labelledby="topics-title">
      <div class="cx-topics__head">
        <h2 id="topics-title" class="cx-h2">By topic</h2>
        <p class="cx-sub">Saved and public settings with a description. Each topic opens in full in the search.</p>
      </div>
      <nav class="cx-topicnav" aria-label="Topics"><ul>{topic_nav}</ul></nav>
      {"".join(topic_html)}
    </section>
  </div>
  <div class="wrap cx-after">
    <section class="faq cx-faq" id="questions" aria-labelledby="questions-title">
      <div class="faq__in">
        <h2 id="questions-title" class="heading">Questions</h2>
        <div class="faq__list">{faq_html}</div>
      </div>
    </section>
    {b["cta_block"](slug, heading="Edit your autoexec with Sigil", hid="get-sigil")}
    <nav class="related" aria-labelledby="related-title">
      <h2 id="related-title" class="heading">Related pages</h2>
      <ul>{rel_html}</ul>
    </nav>
  </div>
  <p class="vh" id="cx-live" aria-live="polite"></p>
</main>
""")
    out.append(b["footer"](pages))
    (ROOT / f"{slug}.html").write_text("".join(out))

    lines = [f"# {page['h1']}\n", f"> {page['description']}\n", b["absolute_md"](lede) + "\n"]
    if data:
        lines.append(f"{total:,} entries ({sum(1 for e in items if e['kind'] == 'v'):,} variables, "
                     f"{sum(1 for e in items if e['kind'] == 'c'):,} commands) in build {build}, read {updated}. "
                     f"The whole list as JSON: {SITE}{JSON_URL}\n")
        for tid, name in topics:
            rows = by_topic[tid][:TOPIC_ROWS]
            if not rows:
                continue
            lines.append(f"## {name}\n")
            lines.append("\n".join(
                f"- `{e['name']}`" + (f" (default `{e['default']}`)" if e["kind"] == "v" and e["default"] else "")
                + f": {first_line(e['help'])}" for e in rows) + "\n")
    lines.append("## Questions\n")
    lines.extend(f"### {q}\n\n{b['absolute_md'](a)}\n" for q, a in faq)
    lines += [
        f"## Download Sigil\n\n{b['dl_markdown']()}\n\n{b['PLATFORM_LINE']}\n",
        "## Related pages\n\n" + "\n".join(f"- [{p['nav']}]({SITE}/{p['slug']}): {p['line']}" for p in related) + "\n",
        f"---\n\n{b['DISCLAIMER']}\n",
    ]
    text = "\n".join(lines)
    (ROOT / f"{slug}.md").write_text(text)
    return text, b["word_count"](body_md)
