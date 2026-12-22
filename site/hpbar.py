"""The HP bar builder page (/deadlock-hp-bar) for build.py.

build.py hands a page with `kind: hpbar` to `build_page` here. The builder runs in the browser:
hitsound-core.js (the VPK, KV3 and resource writers), hpbar-core.js (the stylesheet, the layout
and the mod) and hpbar.js (the page), with the config builder's controls (configs-ui.js,
config-builder.css) and hpbar.css. The HTML written here holds the frame and the mount points;
without script the page reads as its install steps and questions.
"""

import configs

DEFAULT_SLOT = 40


def build_page(page, pages, b):
    """Write /deadlock-hp-bar (HTML and Markdown twin). `b` is build.py's namespace."""
    esc, SITE = b["esc"], b["SITE"]
    slug = page["slug"]
    body_md = page["body"].strip()
    faq = configs._faq(body_md)
    lede = body_md.split("\n\n", 1)[0]
    install = b["md_to_html"](configs._section(body_md, "Install it"))
    faq_html = "".join(
        f'<details class="qa"><summary><h3>{esc(q)}</h3><span class="qa__mark" aria-hidden="true"></span></summary>'
        f'<p>{b["inline"](a)}</p></details>' for q, a in faq
    )
    by_slug = {p["slug"]: p for p in pages}
    related = [by_slug[s] for s in page["related"] if s in by_slug]
    links = "".join(
        f'<a class="qa-link" href="/{p["slug"]}"><span>{esc(p["nav"])}</span>{configs.ARROW}</a>' for p in related
    )

    head = configs._head(page, b, configs._jsonld(page, b, faq, page["h1"]),
                         ["configs-ui.js", "hitsound-core.js", "hpbar-core.js", "hpbar.js"])
    head = head.replace('<link rel="stylesheet" href="/config-builder.css">',
                        '<link rel="stylesheet" href="/config-builder.css">\n<link rel="stylesheet" href="/hpbar.css">')
    out = [head, b["header"](pages)]
    out.append(f"""<main id="main" class="cb hp" data-hp>
  <div class="wrap">
    {configs._crumbs(esc, page["nav"])}
    <h1 id="page-title" class="display">{esc(page["h1"])}</h1>
    <p class="cb-lede">{b["inline"](lede)}</p>
    <div class="hp-top">
      <div class="hp-view" data-mount="preview"></div>
      <div class="hp-get" data-mount="get"><div class="cb-static">{install}</div></div>
    </div>
    <div class="hp-ctl" data-mount="controls"><p class="cb-note">The builder needs JavaScript.</p></div>
    <section class="cb-faq" id="questions" aria-label="Questions">{faq_html}{links}</section>
  </div>
</main>
""")
    out.append(b["footer"](pages))
    (b["ROOT"] / f"{slug}.html").write_text("".join(out))

    lines = [f"# {page['h1']}\n", f"> {page['description']}\n", b["absolute_md"](body_md) + "\n",
             "## On the page\n",
             "- Presets: Stock, High contrast, Colour-blind, Slim.\n"
             "- Colours for enemy and ally bars: health, damage, missing health, frame, tick lines.\n"
             "- Bar: width, height, slanted or square, shaded or flat fill, tick lines, low health flash.\n"
             "- Health number: game setting, always or off; right, centre, left or above; size.\n"
             f"- Download: one `pakNN_dir.vpk` (pak{DEFAULT_SLOT:02d} unless you pick another number).\n",
             f"## Download Sigil\n\n{b['dl_markdown']()}\n\n{b['PLATFORM_LINE']}\n",
             "## Related pages\n\n" + "\n".join(f"- [{p['nav']}]({SITE}/{p['slug']}): {p['line']}" for p in related) + "\n",
             f"---\n\n{b['DISCLAIMER']}\n"]
    text = "\n".join(lines)
    (b["ROOT"] / f"{slug}.md").write_text(text)
    return text, b["word_count"](body_md)
