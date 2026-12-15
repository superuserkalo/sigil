"""The hitsound builder page (/deadlock-hitsound) for build.py.

build.py hands a page with `kind: hitsound` to `build_page` here. The builder runs in the browser:
hitsound-core.js (audio, the .vsnd_c and the VPK) and hitsound.js (the page), with the shared
controls (controls.js, the `ctl-*` and `cb-*` styles in configs.css) and hitsound.css. The HTML
written here names every sound and the game files it replaces, so the page reads as a guide
without script and for search engines and agents.
"""

import re

# Kept in step with SLOTS in hitsound-core.js: (id, name, line, files as shown).
SLOTS = [
    ("hit", "Hit", "Every hit you land. Also damage over time ticks.",
     "sounds/hit_indicators/damage_send_default_01 to 06"),
    ("headshot", "Headshot", "A headshot you land. Also plays when you take one.",
     "sounds/hit_indicators/damage_send_crit_01 to 06"),
    ("kill", "Kill", "The hit that kills. Also your last hits on troopers.",
     "sounds/hit_indicators/damage_send_lethal_01 to 06"),
    ("immune", "Immune hit", "A hit on a target that takes no damage.",
     "sounds/hit_indicators/shield/default"),
]

ACCEPT = "audio/*,.wav,.mp3,.ogg,.oga,.flac,.m4a,.aac,.webm"
DEFAULT_SLOT = 90


def _section(body, title):
    m = re.search(rf"^## {re.escape(title)}\n(.*?)(?=^## |\Z)", body, re.S | re.M)
    return m.group(1).strip() if m else ""


def _faq(body):
    text = _section(body, "Questions")
    items = re.findall(r"^### (.+?)\n\n(.+?)(?=\n\n### |\n*\Z)", text + "\n", re.S | re.M)
    return [(q.strip(), a.strip()) for q, a in items]


def _slot_html(esc, sid, name, line, files):
    return (
        f'<li class="hs-slot" data-slot="{sid}">'
        f'<div class="hs-slot__text"><h3 class="hs-slot__name" id="hs-{sid}">{esc(name)}</h3>'
        f'<p class="hs-slot__line">{esc(line)}</p>'
        f'<p class="hs-slot__files"><code>{esc(files.replace("sounds/hit_indicators/", ""))}</code></p></div>'
        f'<div class="hs-slot__act" data-mount="{sid}">'
        f'<label class="ctl-file hs-drop"><input class="ctl-file__input" type="file" accept="{ACCEPT}" '
        f'aria-describedby="hs-{sid}" data-file="{sid}">'
        f'<span class="ctl-file__label"><span class="ctl-file__hint">Drop a sound</span>'
        f'<span class="ctl-file__act">Choose file</span></span></label></div></li>'
    )


def _options_html():
    slots = "".join(
        f'<option value="{n}"{" selected" if n == DEFAULT_SLOT else ""}>pak{n:02d}</option>' for n in range(1, 100)
    )
    return f"""<div class="cb-rail__box hs-box">
          <h2 class="cb-rail__title" id="hs-options">Options</h2>
          <label class="ctl-check"><input type="checkbox" data-opt="trim" checked><span class="ctl-check__box" aria-hidden="true"></span><span class="ctl-check__text">Trim silence</span></label>
          <label class="ctl-check"><input type="checkbox" data-opt="normalize" checked><span class="ctl-check__box" aria-hidden="true"></span><span class="ctl-check__text">Even out the level</span></label>
          <label class="ctl-check"><input type="checkbox" data-opt="stereo"><span class="ctl-check__box" aria-hidden="true"></span><span class="ctl-check__text">Keep stereo</span></label>
          <div class="hs-field">
            <label class="cb-label" for="hs-gain">Volume</label>
            <div class="hs-range"><input class="ctl-range" id="hs-gain" type="range" min="-12" max="6" step="1" value="0" data-opt="gain"><output class="hs-range__val" for="hs-gain" data-out="gain">0 dB</output></div>
          </div>
          <div class="hs-field">
            <label class="cb-label" for="hs-cut">Longest sound</label>
            <select class="ctl-select" id="hs-cut" data-opt="cut">
              <option value="0" selected>Full length</option>
              <option value="250">0.25 s</option>
              <option value="500">0.5 s</option>
              <option value="1000">1 s</option>
              <option value="2000">2 s</option>
            </select>
          </div>
        </div>
        <div class="cb-rail__box hs-box">
          <h2 class="cb-rail__title" id="hs-mod">Your mod</h2>
          <div class="hs-field">
            <label class="cb-label" for="hs-slot">Load order</label>
            <select class="ctl-select" id="hs-slot" data-opt="slot" data-search>{slots}</select>
            <p class="cb-note">Lower numbers win when two mods change the same file. Pick one no other mod uses.</p>
          </div>
          <p class="hs-sum" data-mount="sum" aria-live="polite">The builder needs JavaScript.</p>
          <button class="btn hs-get" type="button" data-get disabled>Download pak{DEFAULT_SLOT}_dir.vpk</button>
          <p class="cb-note">Made in your browser. Nothing is uploaded.</p>
        </div>"""


def build_page(page, pages, b):
    """Write /deadlock-hitsound (HTML and Markdown twin). `b` is build.py's namespace."""
    esc, SITE = b["esc"], b["SITE"]
    slug = page["slug"]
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

    by_slug = {p["slug"]: p for p in pages}
    related = [by_slug[s] for s in page["related"] if s in by_slug]
    rel_html = "".join(
        f'<li><a href="/{p["slug"]}">{esc(p["nav"])}</a><span>{esc(p["line"])}</span></li>' for p in related
    )
    lede = body_md.split("\n\n", 1)[0]
    slots = "".join(_slot_html(esc, *s) for s in SLOTS)
    steps = [("how", "How it works", _section(body_md, "How it works")),
             ("install", "Install it", _section(body_md, "Install it"))]
    guide = "".join(
        f'<section class="hs-guide__part" aria-labelledby="{hid}"><h2 class="hs-guide__title" id="{hid}">{esc(t)}</h2>'
        f'{b["md_to_html"](text)}</section>'
        for hid, t, text in steps
    )
    faq_html = b["faq_html"]([(q, a, False) for q, a in faq])

    head = b["head"](page["title"], page["description"], "/" + slug, f"/{slug}.md", jsonld)
    head = head.replace(
        '<link rel="stylesheet" href="/styles.css">',
        '<link rel="stylesheet" href="/styles.css">\n<link rel="stylesheet" href="/configs.css">\n'
        '<link rel="stylesheet" href="/hitsound.css">',
    ).replace(
        "</head>",
        '<script defer src="/controls.js"></script>\n<script defer src="/hitsound-core.js"></script>\n'
        '<script defer src="/hitsound.js"></script>\n</head>',
    )
    out = [head, b["header"](pages)]
    out.append(f"""<main id="main" class="cb hs" data-hs>
  <div class="wrap">
    <nav class="crumbs" aria-label="Breadcrumb"><ol><li><a href="/">Sigil</a></li><li><span aria-current="page">{esc(page["nav"])}</span></li></ol></nav>
    <header class="cb-head">
      <div class="cb-head__text">
        <h1 id="page-title" class="display">{esc(page["h1"])}</h1>
        <p class="cb-lede">{b["inline"](lede)}</p>
      </div>
    </header>
    <div class="cb-grid hs-grid">
      <section class="hs-sounds" aria-labelledby="hs-sounds-title">
        <h2 class="vh" id="hs-sounds-title">Sounds</h2>
        <ol class="hs-list">{slots}</ol>
        <p class="hs-err" data-mount="error" role="alert" hidden></p>
      </section>
      <aside class="cb-rail hs-rail" aria-label="Options and download">
        {_options_html()}
      </aside>
    </div>
  </div>
  <div class="wrap cb-more">
    <div class="hs-guide">{guide}</div>
    <section class="faq cb-faq" id="questions" aria-labelledby="questions-title">
      <div class="faq__in">
        <h2 id="questions-title" class="heading">Questions</h2>
        <div class="faq__list">{faq_html}</div>
      </div>
    </section>
    {b["cta_block"](slug, heading="Sigil installs it for you", hid="get-sigil")}
    <nav class="related" aria-labelledby="related-title">
      <h2 id="related-title" class="heading">Related pages</h2>
      <ul>{rel_html}</ul>
    </nav>
  </div>
</main>
""")
    out.append(b["footer"](pages))
    (b["ROOT"] / f"{slug}.html").write_text("".join(out))

    lines = [f"# {page['h1']}\n", f"> {page['description']}\n", b["absolute_md"](body_md) + "\n",
             "## Sounds on the page\n",
             "\n".join(f"- {name}: {line} Replaces `{files}`." for _, name, line, files in SLOTS) + "\n",
             f"## Download Sigil\n\n{b['dl_markdown']()}\n\n{b['PLATFORM_LINE']}\n",
             "## Related pages\n\n" + "\n".join(f"- [{p['nav']}]({SITE}/{p['slug']}): {p['line']}" for p in related) + "\n",
             f"---\n\n{b['DISCLAIMER']}\n"]
    text = "\n".join(lines)
    (b["ROOT"] / f"{slug}.md").write_text(text)
    return text, b["word_count"](body_md)
