"""Deadlock patch diffs: the /patches section of the site.

Reads the generated data in site/data/patches/ (see scripts/patches/generate.py) and writes:

- patches.html and patches.md: every patch, newest first, and how to use the data,
- patches/<id>.html and patches/<id>.md: one patch,
- patches/feed.xml: an Atom feed of the latest patches,

then adds the pages to sitemap.xml, llms.txt and llms-full.txt, which build.py has already
written. Called from build.py's main(); it reuses build.py's header, footer and head so the pages
match the rest of the site. Its look is in patches.css and its filter in patches.js.
"""

import html
import json
import re
from collections import OrderedDict
from datetime import datetime, timezone

DATA_URL = "/data/patches"
FEED_PATH = "/patches/feed.xml"
FORUM = "https://forums.playdeadlock.com/forums/changelog.10/"
GAME_REPO = "https://github.com/SteamTracking/GameTracking-Deadlock"
AFTER_UPDATE = "/deadlock-mods-not-working-after-update"
FEED_SIZE = 40
MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August",
          "September", "October", "November", "December"]
NOTE_LABEL = {
    "in_notes": "In notes",
    "unmatched": "Unclear",
    "not_in_notes": "Not in notes",
}
NOTE_HELP = {
    "in_notes": "A line in the official notes mentions this change.",
    "unmatched": "The official notes mention this hero, ability or item, but the check could "
                 "not tie a line to this value.",
    "not_in_notes": "Not mentioned in the official notes (automatic check).",
}
GROUP_NAMES = OrderedDict([("heroes", "Heroes"), ("items", "Items"), ("general", "Game")])
# The entry in the Features menu's Tools group (build.py adds it after the tool pages).
MENU_ITEM = ('<li><a href="/patches"><span class="menu__name">Patch diffs</span>'
             '<span class="menu__line">Every Deadlock update, read from the game files</span></a></li>')
_ID = re.compile(r"^\d{4}-\d{2}-\d{2}-\d{3,7}(?:-\d{1,2})?$")


def esc(s):
    return html.escape(str(s), quote=True)


def long_date(day):
    y, m, d = (int(x) for x in day.split("-"))
    return f"{d} {MONTHS[m - 1]} {y}"


def short_date(day):
    y, m, d = (int(x) for x in day.split("-"))
    return f"{d} {MONTHS[m - 1][:3]} {y}"


def utc_time(iso):
    dt = datetime.fromisoformat(iso.replace("Z", "+00:00")).astimezone(timezone.utc)
    return f"{dt.day} {MONTHS[dt.month - 1][:3]} {dt.year}, {dt:%H:%M} UTC"


def fmt(value, unit=""):
    if value is None:
        return ""
    if isinstance(value, bool):
        return "yes" if value else "no"
    if isinstance(value, float):
        text = f"{value:.4f}".rstrip("0").rstrip(".")
        text = "0" if text in ("-0", "") else text
    else:
        text = str(value)
    if unit in ("%", "s", "m", "x", "/s", "m/s") and re.match(r"^-?[\d.]+$", text):
        text += unit
    return text.replace("-", "−") if re.match(r"^-[\d.]", text) else text


def load(root):
    folder = root / "data" / "patches"
    index_path = folder / "index.json"
    if not index_path.exists():
        return []
    index = json.loads(index_path.read_text())
    out = []
    for entry in index.get("patches", []):
        pid = entry.get("id", "")
        if not _ID.match(pid):
            raise ValueError(f"bad patch id {pid!r}")
        out.append(json.loads((folder / f"{pid}.json").read_text()))
    out.sort(key=lambda p: (p["time"], p["build"]), reverse=True)
    return out


# ---------------------------------------------------------------- grouping

def entities(patch):
    """[(group, [(entity_key, name, meta, [(section_name, [changes])])])] in reading order."""
    groups = OrderedDict((g, OrderedDict()) for g in GROUP_NAMES)
    for ch in patch["changes"]:
        g = groups.setdefault(ch["group"], OrderedDict())
        ent = g.setdefault(ch["entity"], {"name": ch["entity_name"], "changes": [],
                                          "meta": item_meta(ch)})
        ent["changes"].append(ch)
    out = []
    for gkey, ents in groups.items():
        if not ents:
            continue
        rows = []
        order = sorted(ents.items(), key=lambda kv: (kv[1]["name"].lower(), kv[0]))
        if gkey == "general":
            order = sorted(ents.items(), key=lambda kv: (kv[0] != "all_heroes", kv[0]))
        for key, ent in order:
            rows.append((key, ent["name"], ent["meta"], sections(ent["changes"])))
        out.append((gkey, rows))
    return out


def item_meta(ch):
    if ch["group"] != "items":
        return ""
    tier = ch.get("item_tier")
    return f"{ch['section_name']}, tier {tier}" if tier else ch["section_name"]


def sections(changes):
    def rank(ch):
        if ch["group"] == "items" or ch["section"] in ("base", "hero", "game"):
            return 0
        return {"Weapon": 1, "Melee": 2}.get(ch["section_name"], 3)

    secs = OrderedDict()
    for ch in sorted(changes, key=lambda c: (rank(c), c["section_name"].lower(),
                                             bool(c.get("technical")), c.get("tier") or 0,
                                             c["label"].lower())):
        name = ch["section_name"]
        if ch["group"] == "items" or ch["section"] in ("base", "game", "hero"):
            name = "Base stats" if ch["group"] == "heroes" and ch["section"] == "base" else ""
        if ch.get("technical"):
            name = (name + ": behaviour flags") if name else "Behaviour flags"
        secs.setdefault(name, []).append(ch)
    return list(secs.items())


def anchor(name):
    return re.sub(r"[^a-z0-9]+", "-", name.lower()).strip("-") or "x"


# ---------------------------------------------------------------- HTML pieces

def row_html(ch, has_notes):
    label = esc(ch["label"])
    tier = f' <span class="pd-tier" title="Upgrade {ch["tier"]}">T{ch["tier"]}</span>' if ch.get("tier") else ""
    kind = ch["kind"]
    if kind in ("added", "removed"):
        old = ""
        new = f'<span class="pd-kind pd-kind--{kind}">{"Added" if kind == "added" else "Removed"}</span>'
    else:
        old = esc(fmt(ch.get("old"), ch.get("unit", ""))) or '<span class="pd-none">none</span>'
        new = esc(fmt(ch.get("new"), ch.get("unit", ""))) or '<span class="pd-none">removed</span>'
    d = ch.get("direction")
    cls = f" pd-{d}" if d else ""
    mark = ""
    if d:
        glyph = "▲" if d == "buff" else "▼"
        word = "better" if d == "buff" else "worse"
        mark = f'<span class="pd-dir" aria-hidden="true">{glyph}</span>'
        new = f'{mark}{new}<span class="vh"> ({word})</span>'
    status = ch.get("notes", "no_notes")
    note = ""
    if has_notes and status in NOTE_LABEL:
        tip = NOTE_HELP[status]
        if status == "in_notes" and ch.get("note"):
            tip = "Official notes: " + ch["note"][:300]
        note = f'<span class="pd-note pd-note--{status}" title="{esc(tip)}">{NOTE_LABEL[status]}</span>'
    search = " ".join([ch["entity_name"], ch.get("section_name", ""), ch["label"],
                       f"t{ch['tier']}" if ch.get("tier") else ""]).lower()
    tech = " pd-r--tech" if ch.get("technical") else ""
    return (
        f'<tr class="pd-r{tech}" id="{esc(ch["id"])}" data-n="{status}" data-s="{esc(search)}">'
        f'<th scope="row"><a class="pd-a" href="#{esc(ch["id"])}">{label}</a>{tier}</th>'
        f'<td class="pd-v pd-old">{old}</td>'
        f'<td class="pd-v pd-new{cls}">{new}</td>'
        + (f'<td class="pd-n">{note}</td>' if has_notes else "")
        + "</tr>"
    )


def entity_html(gkey, key, name, meta, secs, has_notes, used):
    eid = anchor(name if gkey != "general" else key.replace("_", "-"))
    if eid in used:
        eid = f"{eid}-{gkey}"
    used.add(eid)
    count = sum(len(c) for _, c in secs)
    head_cols = ('<th scope="col">Change</th><th scope="col">Before</th><th scope="col">After</th>'
                 + ('<th scope="col">Official notes</th>' if has_notes else ""))
    bodies = []
    for sname, rows in secs:
        sec = ""
        if sname:
            span = 4 if has_notes else 3
            sec = f'<tr class="pd-sec"><th scope="colgroup" colspan="{span}">{esc(sname)}</th></tr>'
        bodies.append(f"<tbody>{sec}{''.join(row_html(c, has_notes) for c in rows)}</tbody>")
    meta_html = f'<span class="pd-meta-i">{esc(meta)}</span>' if meta else ""
    word = "change" if count == 1 else "changes"
    return (
        f'<section class="pd-ent" id="{eid}" data-g="{gkey}" aria-labelledby="{eid}-h">'
        f'<h3 class="pd-ent__h" id="{eid}-h"><a href="#{eid}">{esc(name)}</a>{meta_html}'
        f'<span class="pd-count">{count} {word}</span></h3>'
        f'<table class="pd-t"><caption class="vh">{esc(name)}: {count} {word}</caption>'
        f'<colgroup><col><col class="pd-c-old"><col class="pd-c-new">'
        + ('<col class="pd-c-n">' if has_notes else "") + '</colgroup>'
        f'<thead class="vh"><tr>{head_cols}</tr></thead>{"".join(bodies)}</table></section>'
    ), eid, count


def summary_html(c, has_notes):
    cells = [("Changes", c["changes"], ""), ("Better", c["buffs"], "pd-buff"),
             ("Worse", c["nerfs"], "pd-nerf"), ("Added", c["added"], ""),
             ("Removed", c["removed"], "")]
    if has_notes:
        cells.append(("Not in notes", c["not_in_notes"], "pd-flag"))
    return '<dl class="pd-sum">' + "".join(
        f'<div class="pd-sum__c"><dt>{t}</dt><dd class="{cls if n else ""}">{n}</dd></div>' for t, n, cls in cells
    ) + "</dl>"


def sigil_block(dl_choice):
    return f"""<section class="getit pd-sigil" aria-labelledby="pd-sigil-h">
  <div class="getit__main">
    <h2 id="pd-sigil-h" class="heading">Game updates break mods.</h2>
    <p class="getit__line">Sigil checks your installed mods after each Deadlock update, puts back the gameinfo.gi line that loads them, and repairs moved files where it can. Free and open source.</p>
  </div>
  <div class="getit__act">{dl_choice("patches")}<a class="textlink" href="{AFTER_UPDATE}">Why mods stop working after an update</a></div>
</section>"""


def page_head(b, title, description, path, md_path, jsonld, noindex=False):
    out = b.head(title, description, path, md_path, jsonld)
    extra = (f'<link rel="stylesheet" href="/patches.css">\n'
             f'<link rel="alternate" type="application/atom+xml" title="Deadlock patch diffs" href="{FEED_PATH}">\n'
             f'<script defer src="/patches.js"></script>\n')
    if noindex:
        extra += '<meta name="robots" content="noindex">\n'
    return out.replace('<link rel="stylesheet" href="/styles.css">\n',
                       '<link rel="stylesheet" href="/styles.css">\n' + extra, 1)


def crumbs(items):
    lis = "".join(
        f'<li><a href="{href}"{" aria-current=\"page\"" if i == len(items) - 1 else ""}>{esc(t)}</a></li>'
        for i, (href, t) in enumerate(items))
    return f'<nav class="crumbs" aria-label="Breadcrumb"><ol>{lis}</ol></nav>'


def notes_word(p):
    return "notes" if p.get("official_notes") else "no notes"


# ---------------------------------------------------------------- one patch

def patch_title(p):
    return f"Deadlock patch notes {long_date(p['date'])}: every change in build {p['build']}"


def patch_description(p):
    c = p["counts"]
    parts = [f"{c['changes']} change{'s' if c['changes'] != 1 else ''}"]
    who = []
    if c["heroes"]:
        who.append(f"{c['heroes']} hero{'es' if c['heroes'] != 1 else ''}")
    if c["items"]:
        who.append(f"{c['items']} item{'s' if c['items'] != 1 else ''}")
    tail = f" to {' and '.join(who)}" if who else ""
    check = (" Checked against Valve's notes." if p.get("official_notes")
             else " Valve posted no notes on Steam for this build.")
    return (f"What changed in Deadlock build {p['build']} on {long_date(p['date'])}, read from the "
            f"game files: {parts[0]}{tail}, old value to new.{check}")


def build_patch(b, p, newer, older, pages_header, pages_footer):
    has_notes = p.get("official_notes") is not None
    c = p["counts"]
    path = f"/patches/{p['id']}"
    groups = entities(p)
    used = set()
    toc_groups, body = [], []
    gcounts = {}
    for gkey, ents in groups:
        parts, toc = [], []
        for key, name, meta, secs in ents:
            h, eid, n = entity_html(gkey, key, name, meta, secs, has_notes, used)
            parts.append(h)
            toc.append(f'<li data-t="{eid}"><a href="#{eid}">{esc(name)}</a><span>{n}</span></li>')
        gcounts[gkey] = sum(1 for ch in p["changes"] if ch["group"] == gkey)
        gname = GROUP_NAMES.get(gkey, gkey.title())
        body.append(f'<section class="pd-group" data-g="{gkey}" aria-labelledby="pd-g-{gkey}">'
                    f'<h2 class="pd-group__h" id="pd-g-{gkey}">{gname}</h2>{"".join(parts)}</section>')
        toc_groups.append(f'<p class="pd-toc__h">{gname}</p><ul>{"".join(toc)}</ul>')

    on = p.get("official_notes") or {}
    if has_notes:
        notes_line = (f'<a class="textlink" href="{esc(on["url"])}">Official notes: {esc(on["title"])}</a>'
                      if on.get("url") else f"Official notes: {esc(on['title'])}")
    else:
        notes_line = (f'Valve posted no notes on Steam for this build. It may be a hotfix, or the '
                      f'notes may be on the <a class="textlink" href="{FORUM}">official forum</a>.')
    tabs = [("all", "All", c["changes"])]
    for gkey in GROUP_NAMES:
        if gcounts.get(gkey):
            tabs.append((gkey, GROUP_NAMES[gkey], gcounts[gkey]))
    if has_notes and c["not_in_notes"]:
        tabs.append(("not_in_notes", "Not in notes", c["not_in_notes"]))
    tab_html = "".join(
        f'<button type="button" class="pd-tab" data-f="{k}" aria-pressed="{"true" if k == "all" else "false"}">'
        f'{esc(t)} <span>{n}</span></button>' for k, t, n in tabs)
    pager = []
    if older:
        pager.append(f'<a class="pd-pager__a" href="/patches/{older["id"]}" rel="prev"><span>Older</span>{esc(short_date(older["date"]))}, build {older["build"]}</a>')
    if newer:
        pager.append(f'<a class="pd-pager__a pd-pager__a--next" href="/patches/{newer["id"]}" rel="next"><span>Newer</span>{esc(short_date(newer["date"]))}, build {newer["build"]}</a>')
    legend = ('<p class="pd-legend"><span class="pd-buff" aria-hidden="true">▲</span> better for the hero or item, '
              '<span class="pd-nerf" aria-hidden="true">▼</span> worse, shown only where the stat leaves no doubt. '
              'T1 to T3 are ability upgrades and show the upgrade\'s own bonus.'
              + (' <span class="pd-note pd-note--not_in_notes">Not in notes</span> means an automatic check found no line '
                 'in the official notes for the change; <a href="/patches#method">how the check works</a>.' if has_notes else "")
              + '</p>')

    title = patch_title(p)
    desc = patch_description(p)
    modified = max(p["time"], on.get("posted") or p["time"])
    jsonld = [
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": 1, "name": "Sigil", "item": b.SITE + "/"},
            {"@type": "ListItem", "position": 2, "name": "Deadlock patch diffs", "item": b.SITE + "/patches"},
            {"@type": "ListItem", "position": 3, "name": long_date(p["date"]), "item": b.SITE + path}]},
        {"@type": "Article", "headline": f"Deadlock patch, {long_date(p['date'])} (build {p['build']})",
         "description": desc, "inLanguage": "en", "datePublished": p["time"], "dateModified": modified,
         "author": {"@type": "Organization", "name": "Sigil", "url": b.SITE + "/"},
         "publisher": {"@type": "Organization", "name": "Sigil", "url": b.SITE + "/",
                       "logo": {"@type": "ImageObject", "url": b.SITE + "/img/mark.png"}},
         "image": b.SITE + "/img/og-v2.jpg",
         "mainEntityOfPage": b.SITE + path,
         "isBasedOn": p["source"]["compare"],
         "about": {"@type": "VideoGame", "name": "Deadlock", "publisher": "Valve"}},
    ]
    out = [page_head(b, title, desc, path, f"{path}.md", jsonld), pages_header]
    out.append(f"""<main id="main">
  <article class="pd wrap" aria-labelledby="page-title">
    {crumbs([("/", "Sigil"), ("/patches", "Patches"), (path, short_date(p["date"]))])}
    <header class="pd-head">
      <p class="pd-kicker">Build {p["build"]}, compared with build {p["previous_build"]}</p>
      <h1 id="page-title" class="display">Deadlock patch, {esc(long_date(p["date"]))}</h1>
      <p class="pd-sub">{notes_line}</p>
      {summary_html(c, has_notes)}
    </header>
    <div class="pd-bar" role="search" aria-label="Filter changes">
      <div class="pd-tabs" role="group" aria-label="Show">{tab_html}</div>
      <label class="vh" for="pd-q">Filter by hero, ability, item or stat</label>
      <input class="pd-q" id="pd-q" type="search" placeholder="Filter: hero, ability, item or stat" autocomplete="off" spellcheck="false">
      <p class="pd-status" aria-live="polite"></p>
    </div>
    <div class="pd-layout">
      <nav class="pd-toc" aria-label="In this patch">{"".join(toc_groups)}</nav>
      <div class="pd-main">
        {legend}
        {"".join(body)}
        <p class="pd-empty" hidden>No change matches the filter.</p>
        <p class="pd-foot">Values are read from Valve's game files as published in <a href="{GAME_REPO}">GameTracking-Deadlock</a>
          (<a href="{esc(p["source"]["compare"])}">this build's file changes</a>, data seen {esc(utc_time(p["time"]))}).
          Names come from the game's English text. Deadlock, its data and names belong to Valve; Sigil is not affiliated with Valve. Raw data: <a href="{DATA_URL}/{p["id"]}.json">{DATA_URL}/{p["id"]}.json</a>.</p>
        <nav class="pd-pager" aria-label="Other patches">{"".join(pager)}</nav>
      </div>
    </div>
    {sigil_block(b.dl_choice)}
  </article>
</main>
""")
    out.append(pages_footer)
    return "".join(out), patch_md(b, p, groups, title, desc)


def patch_md(b, p, groups, title, desc):
    on = p.get("official_notes")
    lines = [f"# Deadlock patch, {long_date(p['date'])} (build {p['build']})", "", f"> {desc}", ""]
    lines.append(f"Compared with build {p['previous_build']}. Data seen {utc_time(p['time'])}.")
    if on:
        lines.append(f"Official notes: [{on['title']}]({on.get('url') or FORUM})")
    else:
        lines.append(f"Valve posted no notes on Steam for this build ([official forum]({FORUM})).")
    c = p["counts"]
    lines += ["", f"{c['changes']} changes: {c['buffs']} better, {c['nerfs']} worse, "
              f"{c['added']} added, {c['removed']} removed"
              + (f", {c['not_in_notes']} not in the official notes (automatic check)." if on else "."), ""]
    for gkey, ents in groups:
        lines.append(f"## {GROUP_NAMES.get(gkey, gkey)}\n")
        for key, name, meta, secs in ents:
            lines.append(f"### {name}" + (f" ({meta})" if meta else "") + "\n")
            for sname, rows in secs:
                if sname:
                    lines.append(f"{sname}:\n")
                for ch in rows:
                    t = f" (upgrade {ch['tier']})" if ch.get("tier") else ""
                    if ch["kind"] in ("added", "removed"):
                        val = ""
                    else:
                        val = (f": {fmt(ch.get('old'), ch.get('unit', '')) or 'none'} to "
                               f"{fmt(ch.get('new'), ch.get('unit', '')) or 'removed'}").replace("−", "-")
                    flag = " (not in the official notes)" if ch.get("notes") == "not_in_notes" else ""
                    lines.append(f"- {ch['label']}{t}{val}{flag}")
                lines.append("")
    lines += [f"Data: {b.SITE}{DATA_URL}/{p['id']}.json", f"Game files: {p['source']['compare']}", "",
              "## Game updates break mods", "",
              "Sigil checks your installed mods after each Deadlock update, puts back the gameinfo.gi "
              f"line that loads them, and repairs moved files where it can. [Why mods stop working after an update]({b.SITE}{AFTER_UPDATE})",
              "", b.dl_markdown(), "", "---", "", NOT_AFFILIATED, ""]
    return "\n".join(lines)


NOT_AFFILIATED = ("Sigil is a fan project and is not affiliated with Valve. Deadlock, its game data "
                  "and names are Valve's; values here are read from the game files as published.")


# ---------------------------------------------------------------- index

def build_index(b, patches, pages_header, pages_footer):
    rows_by_month = OrderedDict()
    for p in patches:
        rows_by_month.setdefault(p["date"][:7], []).append(p)
    bodies = []
    for month, ps in rows_by_month.items():
        y, m = month.split("-")
        rows = []
        for p in ps:
            c = p["counts"]
            on = p.get("official_notes")
            notes = (f'<a href="{esc(on["url"])}">{esc(on["title"])}</a>' if on and on.get("url")
                     else esc(on["title"]) if on else '<span class="pd-none">None on Steam</span>')
            nin = (str(c["not_in_notes"]) if on else '<span class="pd-none">n/a</span>')
            rows.append(
                f'<tr><th scope="row"><a class="pd-a" href="/patches/{p["id"]}">{esc(short_date(p["date"]))}</a></th>'
                f'<td class="pd-num">{p["build"]}</td><td class="pd-num">{c["changes"]}</td>'
                f'<td class="pd-num">{c["heroes"]}</td><td class="pd-num">{c["items"]}</td>'
                f'<td class="pd-ix-notes">{notes}</td><td class="pd-num">{nin}</td></tr>')
        bodies.append(f'<tbody><tr class="pd-sec"><th scope="colgroup" colspan="7">{MONTHS[int(m) - 1]} {y}</th></tr>{"".join(rows)}</tbody>')
    latest = patches[0] if patches else None
    title = "Deadlock patch notes, read from the game files: every change per update"
    desc = ("Every Deadlock update, read from the game files: each hero, ability and item value "
            "that changed, old to new, and which changes Valve's notes do not mention. Free JSON and feed.")
    total = sum(p["counts"]["changes"] for p in patches)
    with_notes = sum(1 for p in patches if p.get("official_notes"))
    first = patches[-1]["date"] if patches else ""
    jsonld = [
        {"@type": "BreadcrumbList", "itemListElement": [
            {"@type": "ListItem", "position": 1, "name": "Sigil", "item": b.SITE + "/"},
            {"@type": "ListItem", "position": 2, "name": "Deadlock patch diffs", "item": b.SITE + "/patches"}]},
        {"@type": "CollectionPage", "name": "Deadlock patch diffs", "url": b.SITE + "/patches",
         "description": desc, "inLanguage": "en",
         "dateModified": latest["time"] if latest else None},
        {"@type": "Dataset", "name": "Deadlock patch diffs",
         "description": "Changes to Deadlock hero, ability and item values per game build, read from "
                        "the game files, with a check against Valve's patch notes.",
         "url": b.SITE + "/patches", "isAccessibleForFree": True,
         "creditText": "Sigil (sigilmods.app); game data by Valve",
         "creator": {"@type": "Organization", "name": "Sigil", "url": b.SITE + "/"},
         "temporalCoverage": f"{first}/{latest['date']}" if latest else None,
         "distribution": [{"@type": "DataDownload", "encodingFormat": "application/json",
                           "contentUrl": b.SITE + DATA_URL + "/index.json"}]},
    ]
    latest_html = ""
    if latest:
        c = latest["counts"]
        latest_html = (f'<p class="pd-latest">Latest: <a class="textlink" href="/patches/{latest["id"]}">'
                       f'{esc(long_date(latest["date"]))}, build {latest["build"]}</a>, {c["changes"]} changes'
                       + (f', {c["not_in_notes"]} not in the notes' if latest.get("official_notes") else ", no notes on Steam")
                       + "</p>")
    sample = f"{b.SITE}{DATA_URL}/{latest['id']}.json" if latest else ""
    out = [page_head(b, title, desc, "/patches", "/patches.md", jsonld), pages_header]
    out.append(f"""<main id="main">
  <article class="pd wrap" aria-labelledby="page-title">
    {crumbs([("/", "Sigil"), ("/patches", "Patches")])}
    <header class="pd-head">
      <h1 id="page-title" class="display">Deadlock patch diffs</h1>
      <p class="pd-lede">Every Deadlock update, read from the game files: each value that changed, old to new, checked against Valve's notes.</p>
      {latest_html}
      <p class="pd-jump"><a href="#method">How this works</a><a href="#data">Use this data (JSON)</a><a href="{FEED_PATH}">Atom feed</a></p>
      <dl class="pd-sum pd-sum--ix">
        <div class="pd-sum__c"><dt>Updates</dt><dd>{len(patches)}</dd></div>
        <div class="pd-sum__c"><dt>Changes</dt><dd>{total}</dd></div>
        <div class="pd-sum__c"><dt>With Steam notes</dt><dd>{with_notes}</dd></div>
        <div class="pd-sum__c"><dt>Since</dt><dd>{esc(short_date(first)) if first else "n/a"}</dd></div>
      </dl>
    </header>
    <div class="pd-ix-wrap">
      <table class="pd-t pd-ix">
        <caption class="vh">Deadlock updates, newest first</caption>
        <thead><tr><th scope="col">Date</th><th scope="col" class="pd-num">Build</th><th scope="col" class="pd-num">Changes</th><th scope="col" class="pd-num">Heroes</th><th scope="col" class="pd-num">Items</th><th scope="col">Official notes</th><th scope="col" class="pd-num">Not in notes</th></tr></thead>
        {"".join(bodies)}
      </table>
    </div>
    <div class="pd-cols">
      <section class="pd-about" id="method" aria-labelledby="method-h">
        <h2 id="method-h" class="heading">How this works</h2>
        <dl class="pd-dl">
          <dt>Source</dt><dd>Valve's game files, as published minutes after each update in <a href="{GAME_REPO}">GameTracking-Deadlock</a>. A job checks for a new build every 30 minutes and compares hero stats, weapons, abilities with their upgrades, and items with the build before.</dd>
          <dt>Names</dt><dd>From the game's own English text. Internal names are shown only where the game has no player-facing one.</dd>
          <dt>Official notes</dt><dd>Valve's post on Steam for the same update, found by its time. Many small builds have no post on Steam; those pages say so.</dd>
          <dt>Not in notes</dt><dd>An automatic, cautious check. A change is marked only when no line of the notes names its hero, ability or item with that stat or new value, and no game-wide line covers it. Anything in between is marked Unclear. It says nothing about why a line is missing.</dd>
          <dt>Better or worse</dt><dd>Shown only for stats where the direction is clear, such as cooldown or damage. Everything else is left neutral.</dd>
        </dl>
      </section>
      <section class="pd-about" id="data" aria-labelledby="data-h">
        <h2 id="data-h" class="heading">Use this data</h2>
        <dl class="pd-dl">
          <dt>Every patch</dt><dd><a href="{DATA_URL}/index.json"><code>{b.SITE}{DATA_URL}/index.json</code></a></dd>
          <dt>One patch</dt><dd><code>{b.SITE}{DATA_URL}/&lt;id&gt;.json</code>, for example <a href="{sample.replace(b.SITE, "")}"><code>{esc(latest["id"]) if latest else ""}.json</code></a></dd>
          <dt>Feed</dt><dd><a href="{FEED_PATH}"><code>{b.SITE}{FEED_PATH}</code></a> (Atom)</dd>
          <dt>Shape</dt><dd>Each change has <code>entity_name</code>, <code>section_name</code> (ability), <code>label</code>, <code>tier</code> (upgrade), <code>old</code>, <code>new</code>, <code>unit</code>, <code>direction</code> (<code>buff</code>, <code>nerf</code> or absent), <code>notes</code> (<code>in_notes</code>, <code>unmatched</code>, <code>not_in_notes</code> or <code>no_notes</code>) and a stable <code>id</code> that is also the anchor on the page. Ids of patches and changes do not change once published.</dd>
          <dt>Terms</dt><dd>Free, no key, no limits beyond the host's. Please credit "Sigil (sigilmods.app)" and link back. The game data belongs to Valve.</dd>
        </dl>
      </section>
    </div>
    {sigil_block(b.dl_choice)}
  </article>
</main>
""")
    out.append(pages_footer)
    md = [f"# Deadlock patch diffs", "", f"> {desc}", ""]
    for p in patches:
        on = p.get("official_notes")
        c = p["counts"]
        md.append(f"- [{long_date(p['date'])}, build {p['build']}]({b.SITE}/patches/{p['id']}.md): "
                  f"{c['changes']} changes" + (f", {c['not_in_notes']} not in the official notes ({on['title']})" if on else ", no notes on Steam"))
    md += ["", "## How this works", "",
           f"Values are read from Valve's game files as published in GameTracking-Deadlock ({GAME_REPO}) and compared build by build. "
           "Names come from the game's English text. The official notes are Valve's Steam posts. "
           "\"Not in the official notes\" is an automatic, cautious check: a change is marked only when no line of the notes names "
           "its hero, ability or item with that stat or new value, and no game-wide line covers it.", "",
           "## Use this data", "",
           f"- Every patch: {b.SITE}{DATA_URL}/index.json",
           f"- One patch: {b.SITE}{DATA_URL}/<id>.json",
           f"- Atom feed: {b.SITE}{FEED_PATH}",
           "- Free, no key. Credit \"Sigil (sigilmods.app)\". The game data belongs to Valve.", "",
           "## Game updates break mods", "",
           f"Sigil checks your installed mods after each Deadlock update and repairs what it can. [Why mods stop working after an update]({b.SITE}{AFTER_UPDATE})",
           "", b.dl_markdown(), "", "---", "", NOT_AFFILIATED, ""]
    return "".join(out), "\n".join(md)


# ---------------------------------------------------------------- feed

def feed(b, patches):
    def x(s):
        return html.escape(str(s), quote=False)
    updated = patches[0]["time"] if patches else "2026-01-01T00:00:00Z"
    entries = []
    for p in patches[:FEED_SIZE]:
        c = p["counts"]
        on = p.get("official_notes")
        title = (f"Deadlock patch {long_date(p['date'])} (build {p['build']}): {c['changes']} changes"
                 + (f", {c['not_in_notes']} not in the notes" if on else ", no notes on Steam"))
        items = "".join(f"<li>{html.escape(ch['text'])}"
                        + (" (not in the official notes)" if ch.get("notes") == "not_in_notes" else "")
                        + "</li>" for ch in p["changes"][:60] if not ch.get("technical"))
        more = c["changes"] - min(60, c["changes"])
        content = f"<p>{html.escape(patch_description(p))}</p><ul>{items}</ul>" + (
            f"<p>And {more} more on the page.</p>" if more > 0 else "")
        url = f"{b.SITE}/patches/{p['id']}"
        entries.append(f"""  <entry>
    <title>{x(title)}</title>
    <link href="{url}"/>
    <id>{url}</id>
    <published>{p["time"]}</published>
    <updated>{max(p["time"], (on or {}).get("posted") or p["time"])}</updated>
    <summary>{x(patch_description(p))}</summary>
    <content type="html">{x(content)}</content>
  </entry>""")
    return f"""<?xml version="1.0" encoding="utf-8"?>
<feed xmlns="http://www.w3.org/2005/Atom">
  <title>Deadlock patch diffs</title>
  <subtitle>Every Deadlock update, read from the game files.</subtitle>
  <link href="{b.SITE}/patches"/>
  <link rel="self" href="{b.SITE}{FEED_PATH}"/>
  <id>{b.SITE}/patches</id>
  <updated>{updated}</updated>
  <author><name>Sigil</name><uri>{b.SITE}/</uri></author>
{chr(10).join(entries)}
</feed>
"""


# ---------------------------------------------------------------- entry point

def build_all(b, pages):
    """Write the section and add it to the sitemap and llms files build.py wrote."""
    root = b.ROOT
    patches = load(root)
    hdr, ftr = b.header(pages), b.footer(pages)
    folder = root / "patches"
    folder.mkdir(exist_ok=True)
    keep = set()
    mds = []
    for i, p in enumerate(patches):
        newer = patches[i - 1] if i > 0 else None
        older = patches[i + 1] if i + 1 < len(patches) else None
        page, md = build_patch(b, p, newer, older, hdr, ftr)
        (folder / f"{p['id']}.html").write_text(page)
        (folder / f"{p['id']}.md").write_text(md)
        keep |= {f"{p['id']}.html", f"{p['id']}.md"}
        mds.append(md)
    for f in folder.iterdir():
        if f.suffix in (".html", ".md") and f.name not in keep and _ID.match(f.stem):
            f.unlink()
    index_html, index_md = build_index(b, patches, hdr, ftr)
    (root / "patches.html").write_text(index_html)
    (root / "patches.md").write_text(index_md)
    (folder / "feed.xml").write_text(feed(b, patches))

    # Sitemap: the index and every patch, dated by the data, so a rebuild changes nothing.
    sm = (root / "sitemap.xml").read_text()
    if "/patches</loc>" not in sm:
        last = patches[0]["time"][:10] if patches else b.TODAY
        urls = [f"  <url><loc>{b.SITE}/patches</loc><lastmod>{last}</lastmod></url>"]
        urls += [f"  <url><loc>{b.SITE}/patches/{p['id']}</loc><lastmod>{p['time'][:10]}</lastmod></url>"
                 for p in patches]
        sm = sm.replace("</urlset>", "\n".join(urls) + "\n</urlset>", 1)
        (root / "sitemap.xml").write_text(sm)
    llms = (root / "llms.txt").read_text()
    if "## Deadlock patch diffs" not in llms:
        section = ["## Deadlock patch diffs", "",
                   f"- [Every Deadlock update]({b.SITE}/patches.md): each value that changed per game build, "
                   "read from the game files, with a check against Valve's notes",
                   f"- [Data as JSON]({b.SITE}{DATA_URL}/index.json): every patch; one file per patch at {DATA_URL}/<id>.json",
                   f"- [Atom feed]({b.SITE}{FEED_PATH}): the latest patches"]
        section += [f"- [{long_date(p['date'])}, build {p['build']}]({b.SITE}/patches/{p['id']}.md)"
                    for p in patches[:10]]
        marker = "\n## Project\n"
        llms = llms.replace(marker, "\n" + "\n".join(section) + "\n" + marker, 1)
        (root / "llms.txt").write_text(llms)
    full = (root / "llms-full.txt").read_text()
    if "# Deadlock patch diffs" not in full:
        (root / "llms-full.txt").write_text(full + "\n" + index_md.strip() + "\n")
    print(f"/patches: {len(patches)} patches")
