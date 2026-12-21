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

# (id, name in the stepper, title). The ids are the address hashes; older hashes still open the
# right step (configs.js ALIAS).
STEPS = [
    ("config", "Config", "Pick a config"),
    ("performance", "Performance", "Performance"),
    ("crosshair", "Crosshair", "Crosshair"),
    ("binds", "Binds", "Binds"),
    ("settings", "Settings", "Settings"),
    ("hud", "HUD", "HUD"),
    ("files", "Files", "Your files"),
]

# The builder's scripts, in load order. configs-ui.js is the controls (slider, switch, the sliding
# block, the "i" popover); the steps after configs.js register with it.
SCRIPTS = ["controls.js", "configs-patch.js", "configs-pack.js", "configs-guard.js", "configs-crosshair.js",
           "configs-showcase.js", "configs-zip.js", "configs-ui.js", "configs.js",
           "configs-step-crosshair.js", "configs-binds.js", "configs-settings.js"]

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
    """Link to /deadlock-config with this config picked: the pack part of a share link (configs.js shareState)."""
    payload = json.dumps({"k": {"b": c["id"]}}, separators=(",", ":")).encode("utf-8")
    code = base64.urlsafe_b64encode(payload).decode("ascii").rstrip("=")
    return f"/deadlock-config#config~{code}"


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


def _jsonld(page, b, faq, app_name):
    SITE = b["SITE"]
    out = [
        b["breadcrumb_ld"](page),
        {
            "@type": "WebApplication",
            "@id": SITE + "/" + page["slug"] + "#tool",
            "name": app_name,
            "description": page["description"],
            "url": SITE + "/" + page["slug"],
            "applicationCategory": "UtilitiesApplication",
            "operatingSystem": "Any (runs in the browser)",
            "browserRequirements": "Requires JavaScript",
            "isAccessibleForFree": True,
            "offers": {"@type": "Offer", "price": "0", "priceCurrency": "USD"},
            "inLanguage": "en",
        },
    ]
    if faq:
        out.append({
            "@type": "FAQPage",
            "@id": SITE + "/" + page["slug"] + "#questions",
            "mainEntity": [
                {"@type": "Question", "name": q, "acceptedAnswer": {"@type": "Answer", "text": b["plain"](a)}}
                for q, a in faq
            ],
        })
    return out


def _head(page, b, jsonld, scripts):
    slug = page["slug"]
    head = b["head"](page["title"], page["description"], "/" + slug, f"/{slug}.md", jsonld)
    return head.replace(
        '<link rel="stylesheet" href="/styles.css">',
        '<link rel="stylesheet" href="/styles.css">\n<link rel="stylesheet" href="/config-builder.css">',
    ).replace("</head>", "".join(f'<script defer src="/{name}"></script>\n' for name in scripts) + "</head>")


def _crumbs(esc, name):
    return (f'<nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Sigil</a></li>'
            f'<li><span aria-current="page">{esc(name)}</span></li></ol></nav>')


ARROW = '<svg class="arrow" viewBox="0 0 10 10" aria-hidden="true"><path d="M1 5h8M5.5 1.5 9 5 5.5 8.5"/></svg>'


def build_page(page, pages, b):
    """Write /deadlock-config (HTML and Markdown twin). `b` is build.py's namespace."""
    esc, SITE = b["esc"], b["SITE"]
    slug = page["slug"]
    perf = _perf()
    body_md = page["body"].strip()
    faq = _faq(body_md)

    steps = "".join(
        f'<a class="sg__b steps__b" href="#p-{sid}" role="tab" aria-selected="{"true" if i == 0 else "false"}" '
        f'aria-controls="p-{sid}" data-v="{sid}"><span class="steps__n">{i + 1}</span>'
        f'<span class="steps__l">{esc(name)}</span><span class="steps__c" data-step-count="{sid}"></span></a>'
        for i, (sid, name, _) in enumerate(STEPS)
    )
    where = b["md_to_html"](_section(body_md, "Where the files go"))
    static = {"config": _config_list(esc, perf), "performance": _pack_static(esc),
              "files": f'<div class="cb-static">{where}</div>'}
    panes = "".join(
        f'<section class="pane" id="p-{sid}" data-pane="{sid}" role="tabpanel" aria-labelledby="h-{sid}" tabindex="-1">'
        f'<header class="pane__head"><h2 class="pane__t" id="h-{sid}">{esc(title)}</h2>'
        f'<span class="pane__acts" data-acts="{sid}"></span></header>'
        f'<div class="pane__body" data-mount="{sid}">{static.get(sid, "")}</div></section>'
        for sid, _, title in STEPS
    )
    credits = _section(body_md, "Credits and licences")
    faq_html = "".join(
        f'<details class="qa"><summary><h3>{esc(q)}</h3><span class="qa__mark" aria-hidden="true"></span></summary>'
        f'<p>{b["inline"](a)}</p></details>' for q, a in faq
    ) + (f'<details class="qa" id="credits"><summary><h3>Credits and licences</h3><span class="qa__mark" aria-hidden="true"></span>'
         f'</summary><p>{b["inline"](credits)}</p></details>')

    out = [_head(page, b, _jsonld(page, b, faq, page["h1"]), SCRIPTS), b["header"](pages)]
    shots = " ".join(sorted(f.name for f in (ROOT / "img" / "config").glob("*") if f.suffix in (".png", ".webp", ".jpg"))) \
        if (ROOT / "img" / "config").is_dir() else ""
    out.append(f"""<main id="main" class="cb" data-captures="{esc(shots)}">
  <div class="wrap">
    {_crumbs(esc, page["nav"])}
    <h1 id="page-title" class="display">{esc(page["h1"])}</h1>
    <div class="steps-bar" data-sticky-bar><nav class="sg steps" role="tablist" aria-label="Steps" data-steps><span class="sg__knob" aria-hidden="true"></span>{steps}</nav></div>
    <div class="cb-grid">
      <div class="cb-main">
        <div data-mount="notice"></div>
        <div class="panes">{panes}</div>
        <div class="stepnav" data-stepnav hidden>
          <button class="blk blk--nav" type="button" data-back><svg class="arrow arrow--left" viewBox="0 0 10 10" aria-hidden="true"><path d="M9 5H1M4.5 1.5 1 5l3.5 3.5"/></svg><span>Back</span></button>
          <span class="stepnav__gap"></span>
          <button class="blk blk--nav blk--next" type="button" data-next><span data-next-t>Next</span>{ARROW.replace('class="arrow"', 'class="arrow arrow--right"')}</button>
        </div>
        <section class="cb-faq" id="questions" aria-label="Questions">
          {faq_html}
          <a class="qa-link" href="/server-hosting"><span>Server hosting</span>{ARROW}</a>
        </section>
      </div>
      <aside class="res" aria-label="Your pack" data-res hidden></aside>
    </div>
  </div>
</main>
<div class="scrim" data-scrim hidden></div>
<div class="pop" role="dialog" aria-label="Details" tabindex="-1" data-pop data-sticky-bar></div>
""")
    out.append(b["footer"](pages))
    (ROOT / f"{slug}.html").write_text("".join(out))

    by_slug = {p["slug"]: p for p in pages}
    related = [by_slug[s] for s in page["related"] if s in by_slug]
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
        f"## Server hosting\n\n[Host a Deadlock server]({SITE}/server-hosting): server.cfg and start line for Deadworks.\n",
        f"## Download Sigil\n\n{b['dl_markdown']()}\n\n{b['PLATFORM_LINE']}\n",
        "## Related pages\n\n" + "\n".join(f"- [{p['nav']}]({SITE}/{p['slug']}): {p['line']}" for p in related) + "\n",
        f"---\n\n{b['DISCLAIMER']}\n",
    ]
    text = "\n".join(lines)
    (ROOT / f"{slug}.md").write_text(text)
    return text, b["word_count"](body_md)


def build_server_page(page, pages, b):
    """Write /server-hosting: Sigil's Host tab, or the server.cfg and start line (configs-server.js)."""
    esc, SITE = b["esc"], b["SITE"]
    slug = page["slug"]
    body_md = page["body"].strip()
    faq = _faq(body_md)
    lede = body_md.split("\n\n", 1)[0]
    faq_html = "".join(
        f'<details class="qa"><summary><h3>{esc(q)}</h3><span class="qa__mark" aria-hidden="true"></span></summary>'
        f'<p>{b["inline"](a)}</p></details>' for q, a in faq
    )
    dl = b["dl_link"]("server-hosting", "Get Sigil", "dlk dlk--link")
    pics = sorted((ROOT / "img" / "config").glob("host-tab.*")) if (ROOT / "img" / "config").is_dir() else []
    host_pic = (f'<img class="host__pic" src="/img/config/{pics[0].name}" alt="Sigil\'s Host tab" loading="lazy">' if pics
                else '<div class="host__pic hatch"><span>Capture slot: Sigil\'s Host tab</span></div>')
    out = [_head(page, b, _jsonld(page, b, faq, "Deadlock server config builder"),
                 ["controls.js", "configs-guard.js", "configs-ui.js", "configs-server.js"]), b["header"](pages)]
    out.append(f"""<main id="main" class="cb cb--host">
  <div class="wrap">
    {_crumbs(esc, page["nav"])}
    <h1 id="page-title" class="display">{esc(page["h1"])}</h1>
    <p class="cb-lede">{b["inline"](lede)}</p>
    <div class="host">
      <section class="host__path" aria-labelledby="host-sigil">
        <h2 class="host__t" id="host-sigil">Sigil runs it for you</h2>
        {host_pic}
        <ul class="host__list"><li>Sets up Deadworks</li><li>Starts and stops the server</li><li>Shows its console</li></ul>
        <div class="well">{dl}</div>
      </section>
      <section class="host__path host__path--files" aria-labelledby="host-files">
        <h2 class="host__t" id="host-files">Set it up yourself</h2>
        <div data-mount="server"><p class="cb-note">The generator needs JavaScript.</p></div>
      </section>
    </div>
    <section class="cb-faq" id="questions" aria-label="Questions">{faq_html}
      <a class="qa-link" href="/deadlock-config"><span>Config builder</span>{ARROW}</a>
    </section>
  </div>
</main>
""")
    out.append(b["footer"](pages))
    (ROOT / f"{slug}.html").write_text("".join(out))
    by_slug = {p["slug"]: p for p in pages}
    related = [by_slug[s] for s in page["related"] if s in by_slug]
    lines = [f"# {page['h1']}\n", f"> {page['description']}\n", b["absolute_md"](body_md) + "\n",
             f"## Download Sigil\n\n{b['dl_markdown']()}\n\n{b['PLATFORM_LINE']}\n",
             "## Related pages\n\n" + "\n".join(f"- [{p['nav']}]({SITE}/{p['slug']}): {p['line']}" for p in related) + "\n",
             f"---\n\n{b['DISCLAIMER']}\n"]
    text = "\n".join(lines)
    (ROOT / f"{slug}.md").write_text(text)
    return text, b["word_count"](body_md)
