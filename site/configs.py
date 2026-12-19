"""The config builder page (/deadlock-config) for build.py.

build.py hands a page with `kind: tool` to `build_page` here. The tool itself runs in the browser
(controls.js, configs.js and its step scripts, configs-pack.js and configs-pack-view.js for Pack
mode, configs-patch.js, configs-crosshair.js, configs.css) and reads site/data/configs/*.json. configs-showcase.js reads the media manifest
(site/data/showcase.json) and holds the dates and field of view maths; configs-zip.js writes the
one-zip download. The HTML written here holds every step's title and one line, the list of configs and where each file goes, so the page reads as a guide without script and for search
and agents. With script the page is a flow: one step on screen, the files last.
"""

import base64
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

# Pack is the default mode: one page of rows (site/data/configs/pack.json, complock.json).
PACK = ("pack", "Pack", "Build your pack", "Switch what you want. Your own gameinfo.gi is patched in your browser, one zip at the end.")

# Server is a mode of its own, not a step of the player flow.
SERVER = ("server", "Server", "Server config", "A server.cfg and start line for a Deadworks server.")

# Steps whose code lives in a script of its own (configs.js holds the flow, Config, Tune,
# Crosshair and Files).
STEP_SCRIPTS = ["configs-binds.js", "configs-settings.js", "configs-server.js"]

# The crosshair step points to the ready crosshairs and their share codes.
CODES_LINK = ' <a class="textlink" href="/deadlock-crosshair-codes">Ready crosshairs and codes</a>'

GROUP_LABELS = {"light": "Light", "balanced": "Balanced", "maxfps": "Max FPS", "potato": "Potato"}
GROUP_ORDER = ("light", "balanced", "maxfps", "potato")
# Matches STARTERS in configs.js; potato uses perf.json's defaultId.
STARTERS = {"light": "piggy", "balanced": "optilock-fps", "maxfps": "sqooky"}


def _perf():
    path = DATA / "perf.json"
    return json.loads(path.read_text()) if path.exists() else None


def _complock():
    """CompLock's gameinfo.gi as a config (complock.json), or None."""
    path = DATA / "complock.json"
    return json.loads(path.read_text())["config"] if path.exists() else None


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


def _default_count(c):
    """Setting count matching configs.js defaultCount(c): unique convars, default-on opt-ins and section edits."""
    seen = set()
    for k, _ in c.get("convars", []):
        seen.add(k)
    for o in c.get("optIns", []):
        if o.get("on"):
            seen.add(o["key"])
    return len(seen) + len(c.get("sectionOps", []))


def _builder_href(c, default_id):
    """Link to /deadlock-config with this config preselected, matching configs.js shareLink()."""
    if c["id"] == default_id:
        return "/deadlock-config#performance"
    payload = json.dumps({"p": {"i": c["id"]}}, separators=(",", ":")).encode("utf-8")
    code = base64.urlsafe_b64encode(payload).decode("ascii").rstrip("=")
    return f"/deadlock-config#performance~{code}"


def _starter_configs(perf):
    """The four starter configs used by configs.js starters(), in Light to Potato order."""
    if not perf:
        return []
    by_id = {c["id"]: c for c in perf.get("configs", [])}
    default_id = perf.get("defaultId")
    out = []
    for gid in GROUP_ORDER:
        target = default_id if gid == "potato" else STARTERS.get(gid)
        c = by_id.get(target)
        if not c or c.get("group") != gid:
            c = next((x for x in perf.get("configs", []) if x.get("group") == gid), None)
        if c:
            out.append(c)
    return out


def starter_configs_html(esc):
    """Compact side-by-side comparison of the four starter configs for /performance."""
    perf = _perf()
    items = _starter_configs(perf)
    if not items:
        return ""
    default_id = perf.get("defaultId")
    cards = []
    for c in items:
        level = GROUP_LABELS[c["group"]]
        href = _builder_href(c, default_id)
        count = _default_count(c)
        updated = _date(c.get("date")) or "Unknown"
        lic = c["source"]["license"]
        cards.append(
            f'<li class="perf-card">'
            f'<div class="perf-card__top">'
            f'<h3 class="perf-card__level">{esc(level)}</h3>'
            f'<p class="perf-card__name">{esc(c["name"])} <span class="perf-card__by">by {esc(c["author"])}</span></p>'
            f'<p class="perf-card__trade">{esc(c["quality"]["line"])}</p>'
            f'</div>'
            f'<dl class="perf-card__meta">'
            f'<div><dt>Settings</dt><dd>{count}</dd></div>'
            f'<div><dt>Licence</dt><dd>{esc(lic)}</dd></div>'
            f'<div><dt>Updated</dt><dd>{esc(updated)}</dd></div>'
            f'</dl>'
            f'<a class="perf-card__link textlink" href="{esc(href)}" '
            f'aria-label="Open {esc(c["name"])} ({esc(level)}) in the config builder">Open in builder</a>'
            f'</li>'
        )
    return (
        '<div class="perf-cmp">'
        '<div class="perf-cmp__head">'
        '<p class="perf-cmp__line">Four starter configs from the browser builder, Light to Potato.</p>'
        '<a class="textlink perf-cmp__try" href="/deadlock-config">Try it in your browser</a>'
        '</div>'
        f'<ul class="perf-grid">{"".join(cards)}</ul>'
        '</div>'
    )


def starter_configs_md(site):
    """Markdown twin for the starter configs comparison on /performance."""
    perf = _perf()
    items = _starter_configs(perf)
    if not items:
        return ""
    default_id = perf.get("defaultId")
    lines = [
        f"Four starter configs from the browser builder ([Try it in your browser]({site}/deadlock-config)):\n",
        "| Level | Config | Trades | Settings | Licence | Updated |",
        "| --- | --- | --- | ---: | --- | --- |",
    ]
    for c in items:
        level = GROUP_LABELS[c["group"]]
        href = site + _builder_href(c, default_id)
        count = _default_count(c)
        updated = _date(c.get("date")) or "Unknown"
        lic = c["source"]["license"]
        lines.append(
            f"| {level} | [{c['name']}]({href}) by {c['author']} | {c['quality']['line']} | {count} | {lic} | {updated} |"
        )
    return "\n".join(lines)


def _config_list(esc, perf):
    """The configs as plain HTML: the no-script view and what search engines read."""
    if not perf:
        return ""
    rows = []
    configs = sorted(perf["configs"], key=lambda c: (not c.get("featured"), ["light", "balanced", "maxfps", "potato"].index(c["group"])))
    cl = _complock()
    for c in ([cl] if cl else []) + configs:
        rows.append(
            f'<li><a href="{esc(c["link"])}">{esc(c["name"])}</a> by {esc(c["author"])}, '
            f'{esc(GROUP_LABELS[c["group"]])}, {esc(c["source"]["license"])}. {esc(c["quality"]["line"])}{esc(_updated(c))}</li>'
        )
    for c in perf.get("linkOnly", []):
        rows.append(
            f'<li><a href="{esc(c["link"])}">{esc(c["name"])}</a> by {esc(c["author"])}, on GameBanana. {esc(c["note"])}</li>'
        )
    return '<ul class="cb-static">' + "".join(rows) + "</ul>"


def _pack_static(esc):
    """Pack mode's rows as plain HTML: the no-script view and what search engines read."""
    pack_path, cl_path = DATA / "pack.json", DATA / "complock.json"
    if not pack_path.exists():
        return ""
    pack = json.loads(pack_path.read_text())
    cl = json.loads(cl_path.read_text()) if cl_path.exists() else {"rows": []}
    cl_rows = {r["id"]: r for r in cl.get("rows", [])}
    out = []
    for g in [{"id": "always", "title": "Always in the pack"}] + pack["groups"]:
        items = []
        if g["id"] == "always":
            items.append(("gameinfo.gi", "Your own file, patched with CompLock's settings or a community config's. Every line is marked."))
        for r in pack["rows"]:
            if "complock" in r:
                c = cl_rows.get(r["complock"])
                if c and ("camera" if c["group"] == "hud" else c["group"]) == g["id"]:
                    items.append((c["title"] + " (CompLock)", c["text"]))
            elif r.get("group") == g["id"]:
                items.append((r["title"], r["text"]))
        if not items:
            continue
        lis = "".join(f"<li><strong>{esc(t)}</strong>: {esc(x)}</li>" for t, x in items)
        out.append(f'<h3 class="pk-static__h">{esc(g["title"])}</h3><ul class="cb-static">{lis}</ul>')
    return '<div class="pk-static">' + "".join(out) + "</div>"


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
    static = {"performance": _config_list(esc, perf), "files": f'<div class="cb-static cb-static--where">{where}</div>',
              "pack": _pack_static(esc)}
    panels = []
    for i, (sid, _, title, line) in enumerate([PACK] + STEPS + [SERVER]):
        kicker = "" if sid in ("server", "pack") else f'<p class="cb-panel__kicker">Step {i} of {len(STEPS)}</p>'
        panels.append(
            f'<section class="cb-panel{" cb-panel--pack" if sid == "pack" else ""}" id="p-{sid}" data-panel="{sid}" aria-labelledby="h-{sid}" tabindex="-1">'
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
        '<script defer src="/controls.js"></script>\n<script defer src="/configs-patch.js"></script>\n<script defer src="/configs-pack.js"></script>\n'
        '<script defer src="/configs-guard.js"></script>\n<script defer src="/configs-crosshair.js"></script>\n'
        '<script defer src="/configs-showcase.js"></script>\n<script defer src="/configs-zip.js"></script>\n'
        '<script defer src="/configs.js"></script>\n'
        + "".join(f'<script defer src="/{name}"></script>\n' for name in STEP_SCRIPTS + ["configs-pack-view.js"])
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
            for c in ([_complock()] if _complock() else []) + perf["configs"]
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
