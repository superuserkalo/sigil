"""The config builder page (/deadlock-config) for build.py.

build.py hands a page with `kind: tool` to `build_page` here. The tool itself runs in the browser
(controls.js, configs.js and its step scripts, configs-patch.js, configs-crosshair.js, configs.css)
and reads site/data/configs/*.json. configs-showcase.js reads the media manifest
(site/data/showcase.json) and holds the dates and field of view maths; configs-zip.js writes the
one-zip download. The HTML written here holds every step's title and one line, the list of configs and where each file goes, so the page reads as a guide without script and for search
and agents. With script the page is a flow: one step on screen, the files last.
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DATA = ROOT / "data" / "configs"

# (id, name in the stepper, title, one line). The ids are the address hashes: the first five are
# the tab names older links use.
STEPS = [
    ("performance", "Config", "Pick a config", "How much of the game's look to trade for frame rate."),
    ("tune", "Tune", "Tune it", "Optional. Change any setting the config writes."),
    ("crosshair", "Crosshair", "Crosshair", "Optional. Lines, dot, outline and colour."),
    ("binds", "Binds", "Binds", "Optional. Keys for console actions and single settings."),
    ("settings", "Settings", "Settings and FOV", "Optional. Field of view, mouse, frame rate, audio and launch options."),
    ("hud", "HUD", "HUD", "Optional. HUD, damage numbers, read-outs and minimap."),
    ("files", "Files", "Get your files", "Nothing is uploaded."),
]

# Server is a mode of its own, not a step of the player flow.
SERVER = ("server", "Server", "Server config", "A server.cfg and start line for a Deadworks server.")

# Steps whose code lives in a script of its own (configs.js holds the flow, Config, Tune,
# Crosshair and Files).
STEP_SCRIPTS = ["configs-binds.js", "configs-settings.js", "configs-server.js"]

# The crosshair step points to the ready crosshairs and their share codes.
CODES_LINK = ' <a class="textlink" href="/deadlock-crosshair-codes">Ready crosshairs and codes</a>'

GROUP_LABELS = {"light": "Light", "balanced": "Balanced", "maxfps": "Max FPS", "potato": "Potato"}


def _perf():
    path = DATA / "perf.json"
    return json.loads(path.read_text()) if path.exists() else None


def _date(iso):
    """"2026-12-01" as "1 Dec 2026", the way the page writes it (configs-showcase.js fmtDate)."""
    m = re.fullmatch(r"(\d{4})-(\d{2})-(\d{2})", iso or "")
    if not m or not 1 <= int(m.group(2)) <= 12:
        return ""
    months = "Jan Feb Mar Apr May Jun Jul Aug Sep Oct Nov Dec".split()
    return f"{int(m.group(3))} {months[int(m.group(2)) - 1]} {m.group(1)}"


def _updated(c):
    """When the author last changed the config, from its upstream commit."""
    d = _date(c.get("date"))
    return f" Updated {d}." if d else ""


def _config_list(esc, perf):
    """The configs as plain HTML: the no-script view and what search engines read."""
    if not perf:
        return ""
    rows = []
    configs = sorted(perf["configs"], key=lambda c: (not c.get("featured"), ["light", "balanced", "maxfps", "potato"].index(c["group"])))
    for c in configs:
        rows.append(
            f'<li><a href="{esc(c["link"])}">{esc(c["name"])}</a> by {esc(c["author"])}, '
            f'{esc(GROUP_LABELS[c["group"]])}, {esc(c["source"]["license"])}. {esc(c["quality"]["line"])}{esc(_updated(c))}</li>'
        )
    for c in perf.get("linkOnly", []):
        rows.append(
            f'<li><a href="{esc(c["link"])}">{esc(c["name"])}</a> by {esc(c["author"])}, on GameBanana. {esc(c["note"])}</li>'
        )
    return '<ul class="cb-static">' + "".join(rows) + "</ul>"


def _section(body, title):
    """The Markdown under `## title`, without the heading."""
    m = re.search(rf"^## {re.escape(title)}\n(.*?)(?=^## |\Z)", body, re.S | re.M)
    return m.group(1).strip() if m else ""


def _faq(body):
    """Questions from the page's `## Questions` section: (question, answer)."""
    text = _section(body, "Questions")
    if not text:
        return []
    items = re.findall(r"^### (.+?)\n\n(.+?)(?=\n\n### |\n*\Z)", text + "\n", re.S | re.M)
    return [(q.strip(), a.strip()) for q, a in items]


def build_page(page, pages, b):
    """Write /deadlock-config (HTML and Markdown twin). `b` is build.py's namespace."""
    esc, SITE = b["esc"], b["SITE"]
    slug = page["slug"]
    perf = _perf()
    body_md = page["body"].strip()
    faq = _faq(body_md)
    jsonld = [
        b["breadcrumb_ld"](page),
        {
            "@type": "WebApplication",
            "@id": SITE + "/" + slug + "#tool",
            "name": page["h1"],
            "description": page["description"],
            "url": SITE + "/" + slug,
            "applicationCategory": "UtilitiesApplication",
            "operatingSystem": "Any (runs in the browser)",
            "browserRequirements": "Requires JavaScript",
            "isAccessibleForFree": True,
            "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
            "inLanguage": "en",
        },
    ]
    if faq:
        jsonld.append({
            "@type": "FAQPage",
            "@id": SITE + "/" + slug + "#questions",
            "mainEntity": [
                {"@type": "Question", "name": q, "acceptedAnswer": {"@type": "Answer", "text": b["plain"](a)}}
                for q, a in faq
            ],
        })

    steps = "".join(
        f'<li><a class="cb-step" href="#p-{sid}" data-step="{sid}"><span class="cb-step__n">{i + 1}</span>'
        f'<span class="cb-step__name">{esc(name)}</span></a></li>'
        for i, (sid, name, _, _) in enumerate(STEPS)
    )

    where = b["md_to_html"](_section(body_md, "Where the files go"))
    static = {"performance": _config_list(esc, perf), "files": f'<div class="cb-static cb-static--where">{where}</div>'}
    panels = []
    for i, (sid, _, title, line) in enumerate(STEPS + [SERVER]):
        kicker = "" if sid == "server" else f'<p class="cb-panel__kicker">Step {i + 1} of {len(STEPS)}</p>'
        panels.append(
            f'<section class="cb-panel" id="p-{sid}" data-panel="{sid}" aria-labelledby="h-{sid}" tabindex="-1">'
            f'<header class="cb-panel__head">{kicker}'
            f'<h2 class="cb-panel__title" id="h-{sid}">{esc(title)}</h2>'
            f'<p class="cb-panel__line">{esc(line)}{CODES_LINK if sid == "crosshair" else ""}</p></header>'
            f'<div class="cb-mount" data-mount="{sid}">{static.get(sid, "")}</div></section>'
        )

    by_slug = {p["slug"]: p for p in pages}
    related = [by_slug[s] for s in page["related"] if s in by_slug]
    rel_html = "".join(
        f'<li><a href="/{p["slug"]}">{esc(p["nav"])}</a><span>{esc(p["line"])}</span></li>' for p in related
    )
    lede = body_md.split("\n\n", 1)[0]
    credits = _section(body_md, "Credits and licences")
    faq_html = b["faq_html"]([(q, a, False) for q, a in faq])
    credits_html = (
        '<details class="qa" id="credits"><summary><h3>Credits and licences</h3>'
        f'<span class="qa__mark" aria-hidden="true"></span></summary><p>{b["inline"](credits)}</p></details>'
    )

    head = b["head"](page["title"], page["description"], "/" + slug, f"/{slug}.md", jsonld)
    head = head.replace(
        '<link rel="stylesheet" href="/styles.css">',
        '<link rel="stylesheet" href="/styles.css">\n<link rel="stylesheet" href="/configs.css">',
    ).replace(
        "</head>",
        '<script defer src="/controls.js"></script>\n<script defer src="/configs-patch.js"></script>\n'
        '<script defer src="/configs-guard.js"></script>\n<script defer src="/configs-crosshair.js"></script>\n'
        '<script defer src="/configs-showcase.js"></script>\n<script defer src="/configs-zip.js"></script>\n'
        '<script defer src="/configs.js"></script>\n'
        + "".join(f'<script defer src="/{name}"></script>\n' for name in STEP_SCRIPTS)
        + "</head>",
    )
    dl = b["dl_choice"]("deadlock-config")
    out = [head, b["header"](pages)]
    out.append(f"""<main id="main" class="cb">
  <div class="wrap">
    <nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Sigil</a></li><li><span aria-current="page">{esc(page["nav"])}</span></li></ol></nav>
    <header class="cb-head">
      <div class="cb-head__text">
        <h1 id="page-title" class="display">{esc(page["h1"])}</h1>
        <p class="cb-lede">{b["inline"](lede)}</p>
      </div>
      <div class="cb-mode" data-mount="mode"></div>
    </header>
    <nav class="cb-steps" aria-label="Steps"><ol>{steps}</ol><div class="cb-steps__pick" data-mount="steps"></div></nav>
    <div class="cb-notice-slot" data-mount="notice"></div>
    <div class="cb-grid">
      <div class="cb-main">
        {"".join(panels)}
        <div class="cb-nav" data-mount="nav"></div>
      </div>
      <aside class="cb-rail" id="build" aria-labelledby="build-title">
        <div class="cb-rail__box" data-rail="build">
          <h2 id="build-title" class="cb-rail__title">Your build</h2>
          <div data-mount="build"><p class="cb-note">The builder needs JavaScript. Without it, the configs link to their authors' files.</p></div>
        </div>
        <div class="cb-rail__box cb-rail__box--sigil" data-rail="files" hidden>
          <h2 class="cb-rail__title">Or let Sigil do it</h2>
          <p class="cb-note">Sigil applies this config with one press and puts it back after game updates.</p>
          {dl}
        </div>
        <div class="cb-rail__box cb-rail__box--sigil" data-rail="server" hidden>
          <h2 class="cb-rail__title">Host it with Sigil</h2>
          <p class="cb-note">Sigil's Host tab sets up a Deadworks server on your Windows PC, starts and stops it, and shows its console.</p>
          {dl}
        </div>
      </aside>
    </div>
    <div class="cb-bar" data-mount="bar"></div>
  </div>
  <div class="wrap cb-more">
    <section class="faq cb-faq" id="questions" aria-labelledby="questions-title">
      <div class="faq__in">
        <h2 id="questions-title" class="heading">Questions</h2>
        <div class="faq__list">{faq_html}{credits_html}</div>
      </div>
    </section>
    {b["cta_block"]("deadlock-config", heading="Apply it with Sigil", hid="get-sigil")}
    <nav class="related" aria-labelledby="related-title">
      <h2 id="related-title" class="heading">Related pages</h2>
      <ul>{rel_html}</ul>
    </nav>
  </div>
</main>
""")
    out.append(b["footer"](pages))
    (ROOT / f"{slug}.html").write_text("".join(out))

    lines = [f"# {page['h1']}\n", f"> {page['description']}\n", b["absolute_md"](body_md) + "\n"]
    if perf:
        lines.append("## Configs on the page\n")
        lines.append("\n".join(
            f"- [{c['name']}]({c['link']}) by {c['author']}: {GROUP_LABELS[c['group']]}, {c['source']['license']}. {c['quality']['line']}{_updated(c)}"
            for c in perf["configs"]
        ) + "\n")
        lines.append("\n".join(
            f"- [{c['name']}]({c['link']}) by {c['author']}: on GameBanana. {c['note']}" for c in perf.get("linkOnly", [])
        ) + "\n")
    lines += [
        f"## Download Sigil\n\n{b['dl_markdown']()}\n\n{b['PLATFORM_LINE']}\n",
        "## Related pages\n\n" + "\n".join(f"- [{p['nav']}]({SITE}/{p['slug']}): {p['line']}" for p in related) + "\n",
        f"---\n\n{b['DISCLAIMER']}\n",
    ]
    text = "\n".join(lines)
    (ROOT / f"{slug}.md").write_text(text)
    return text, b["word_count"](body_md)
