"""The config builder page (/deadlock-config) for build.py.

build.py hands a page with `kind: tool` to `build_page` here. The tool itself runs in the browser
(configs.js, configs-patch.js, configs-crosshair.js, configs.css) and reads site/data/configs/*.json.
The HTML written here holds every tab's heading, its one-line purpose and the list of configs, so
the page reads as a guide without script and for search and agents.
"""

import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent
DATA = ROOT / "data" / "configs"

TABS = [
    ("performance", "Performance", "Start from a community FPS config and change any setting. Patches your own gameinfo.gi and video.txt."),
    ("crosshair", "Crosshair", "Draw your crosshair with the same geometry the game uses. Goes into autoexec.cfg."),
    ("binds", "Binds", "Keys for console commands: toggles, frame caps, HUD, quick buy. Goes into autoexec.cfg."),
    ("settings", "Settings and FOV", "Field of view, camera, mouse, frame rate, audio and launch options."),
    ("hud", "HUD", "HUD and minimap settings the game reads, and HUD mods for layout changes."),
    ("server", "Server", "A server.cfg and launch line for a Deadworks server, with a strong rcon password or none."),
]

# Tabs that are live. Each tab ships on its own; one not listed here is left off the page.
BUILT = {"performance", "crosshair", "binds", "settings", "hud", "server"}

# Tabs whose code lives in a script of its own (configs.js holds Performance and Crosshair).
TAB_SCRIPTS = {"binds": "configs-binds.js", "settings": "configs-settings.js", "hud": "configs-settings.js",
               "server": "configs-server.js"}


def _tab_scripts():
    out = []
    for tid, _, _ in TABS:
        name = TAB_SCRIPTS.get(tid)
        if tid in BUILT and name and name not in out:
            out.append(name)
    return out


GROUP_LABELS = {"light": "Light", "balanced": "Balanced", "maxfps": "Max FPS", "potato": "Potato"}


def _perf():
    path = DATA / "perf.json"
    return json.loads(path.read_text()) if path.exists() else None


def _config_list(esc, perf):
    """The configs as plain HTML: the no-script view and what search engines read."""
    if not perf:
        return ""
    rows = []
    configs = sorted(perf["configs"], key=lambda c: (not c.get("featured"), ["light", "balanced", "maxfps", "potato"].index(c["group"])))
    for c in configs:
        rows.append(
            f'<li><a href="{esc(c["link"])}">{esc(c["name"])}</a> by {esc(c["author"])}, '
            f'{esc(GROUP_LABELS[c["group"]])}, {esc(c["source"]["license"])}. {esc(c["quality"]["line"])}</li>'
        )
    for c in perf.get("linkOnly", []):
        rows.append(
            f'<li><a href="{esc(c["link"])}">{esc(c["name"])}</a> by {esc(c["author"])}, on GameBanana. {esc(c["note"])}</li>'
        )
    return '<ul class="cb-static">' + "".join(rows) + "</ul>"


def _faq(body):
    """Questions from the page's `## Questions` section: (question, answer)."""
    m = re.search(r"^## Questions\n(.*?)(?=^## |\Z)", body, re.S | re.M)
    if not m:
        return []
    items = re.findall(r"^### (.+?)\n\n(.+?)(?=\n\n### |\n*\Z)", m.group(1).strip() + "\n", re.S | re.M)
    return [(q.strip(), a.strip()) for q, a in items]


def build_page(page, pages, b):
    """Write /deadlock-config (HTML and Markdown twin). `b` is build.py's namespace."""
    esc, SITE = b["esc"], b["SITE"]
    slug = page["slug"]
    perf = _perf()
    faq = _faq(page["body"])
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

    live = [t for t in TABS if t[0] in BUILT]
    tabs = "".join(
        f'<a class="cb-tab" role="tab" id="t-{tid}" href="#{tid}" aria-controls="p-{tid}">{esc(name)}</a>'
        for tid, name, _ in live
    )
    panels = []
    for tid, name, purpose in live:
        extra = _config_list(esc, perf) if tid == "performance" else ""
        panels.append(
            f'<section class="cb-panel" id="p-{tid}" role="tabpanel" aria-labelledby="t-{tid}" tabindex="-1">'
            f'<h2 class="cb-panel__title">{esc(name)}</h2><p class="cb-panel__line">{esc(purpose)}</p>'
            f'<div class="cb-mount" data-mount="{tid}">{extra}</div></section>'
        )

    body_md = page["body"]
    by_slug = {p["slug"]: p for p in pages}
    related = [by_slug[s] for s in page["related"] if s in by_slug]
    rel_html = "".join(
        f'<li><a href="/{p["slug"]}">{esc(p["nav"])}</a><span>{esc(p["line"])}</span></li>' for p in related
    )
    lede = body_md.strip().split("\n\n", 1)[0]
    rest_html = b["md_to_html"](body_md.strip().split("\n\n", 1)[1])

    head = b["head"](page["title"], page["description"], "/" + slug, f"/{slug}.md", jsonld)
    head = head.replace(
        '<link rel="stylesheet" href="/styles.css">',
        '<link rel="stylesheet" href="/styles.css">\n<link rel="stylesheet" href="/configs.css">',
    ).replace(
        "</head>",
        '<script defer src="/configs-patch.js"></script>\n<script defer src="/configs-guard.js"></script>\n'
        + ('<script defer src="/configs-crosshair.js"></script>\n' if "crosshair" in BUILT else "")
        + '<script defer src="/configs.js"></script>\n'
        + "".join(f'<script defer src="/{name}"></script>\n' for name in _tab_scripts())
        + "</head>",
    )
    out = [head, b["header"](pages)]
    out.append(f"""<main id="main" class="cb">
  <div class="wrap">
    <nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Sigil</a></li><li><a href="/{slug}" aria-current="page">{esc(page["nav"])}</a></li></ol></nav>
    <div class="cb-head">
      <h1 id="page-title" class="display">{esc(page["h1"])}</h1>
      <p class="cb-lede">{b["inline"](lede)}</p>
    </div>
    <div class="cb-tabs" role="tablist" aria-label="Builder sections">{tabs}</div>
    <p class="cb-jump"><a class="textlink" href="#build">Your build and the files</a></p>
    <div class="cb-grid">
      <div class="cb-panels">{"".join(panels)}</div>
      <aside class="cb-build" id="build" aria-labelledby="build-title">
        <h2 id="build-title" class="cb-build__title">Your build</h2>
        <div class="cb-mount" data-mount="build"><p class="note">The builder needs JavaScript. Without it, the configs above link to their authors' files.</p></div>
      </aside>
    </div>
  </div>
  <article class="doc wrap cb-doc" aria-label="About the config builder">
    <div class="doc__body">
{rest_html}
    </div>
    {b["cta_block"]("deadlock-config", heading="Apply it with Sigil", hid="get-sigil")}
    <nav class="related" aria-labelledby="related-title">
      <h2 id="related-title" class="heading">Related pages</h2>
      <ul>{rel_html}</ul>
    </nav>
  </article>
</main>
""")
    out.append(b["footer"](pages))
    (ROOT / f"{slug}.html").write_text("".join(out))

    lines = [f"# {page['h1']}\n", f"> {page['description']}\n", b["absolute_md"](body_md.strip()) + "\n"]
    if perf:
        lines.append("## Configs on the page\n")
        lines.append("\n".join(
            f"- [{c['name']}]({c['link']}) by {c['author']}: {GROUP_LABELS[c['group']]}, {c['source']['license']}. {c['quality']['line']}"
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
