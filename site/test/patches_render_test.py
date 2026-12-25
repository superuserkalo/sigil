"""The patch pages render from every shape of data the generator writes, and say nothing the data
does not. Run with plain Python, no dependencies:  python3 site/test/patches_render_test.py

- a schema 1 patch (no layer, summary, global, entities or notes lines),
- a schema 2 patch with all of them, including a hero whose only rows were folded,
- an update with Valve's post and no rows, and one with only changed files,
- every published patch: each change in its JSON is on its page once, with its values and label.
"""
import html as htmllib
import json
import re
import sys
import unittest
from pathlib import Path

SITE = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(SITE))
sys.dont_write_bytecode = True
import build  # noqa: E402
import patches  # noqa: E402


def row(i, **kw):
    base = {"id": f"row-{i}", "group": "heroes", "entity": "hero_atlas", "entity_name": "Abrams",
            "section": "ability_x", "section_name": "Seismic Impact", "stat": f"s{i}", "label": f"Stat {chr(96 + i)}",
            "kind": "changed", "old": 1, "new": 2, "unit": "", "notes": "no_notes", "text": "t"}
    base.update(kw)
    return base


def patch(**kw):
    base = {"schema": 1, "id": "2026-01-02-6000", "build": 6000, "previous_build": 5999, "date": "2026-01-02",
            "time": "2026-01-02T10:00:00Z", "source": {"compare": "https://example.invalid/compare/a...b"},
            "official_notes": None,
            "counts": {"changes": 0, "buffs": 0, "nerfs": 0, "added": 0, "removed": 0, "in_notes": 0,
                       "not_in_notes": 0, "unmatched": 0, "heroes": 0, "items": 0},
            "changes": []}
    base.update(kw)
    base["counts"] = dict(base["counts"], changes=len(base["changes"]))
    return base


def render(p):
    pages = build.load_pages()
    html, md = patches.build_patch(build, p, [p], 0, patches.hero_list([p]), build.header(pages), build.footer(pages))
    return html, md


class Render(unittest.TestCase):
    def test_schema_1(self):
        p = patch(changes=[
            row(1, direction="buff"),
            row(2, technical=True, label="m_flag"),
            row(3, kind="added", label="New ability", old=None, new=None),
            row(4, group="items", entity="upgrade_x", entity_name="Close Quarters", section="weapon",
                section_name="Weapon", item_tier=1, direction="nerf"),
        ])
        html, md = render(p)
        self.assertIn("No notes on Steam.", html)
        self.assertIn('id="abrams"', html)
        self.assertIn("1 internal value", html)          # technical rows are tucked away
        self.assertIn("pd-sw--weapon", html)             # items carry their category
        self.assertIn("Weapon, tier 1", html)
        self.assertNotIn("Official notes</th>", html)    # no notes, no notes column
        self.assertIn("Buffed", html)                    # worked out from the rows
        self.assertLess(html.index('id="pd-g-items"'), html.index('id="pd-g-heroes"'))  # Valve's order
        self.assertIn("### Abrams", md)

    def test_schema_2(self):
        p = patch(
            schema=2, kind="data",
            official_notes={"title": "Gameplay Update", "url": "https://example.invalid/post"},
            notes={"title": "Gameplay Update", "url": "https://example.invalid/post", "checked": True,
                   "lines": ["Abrams: Seismic Impact damage increased", "Fixed a crash", "Map: new bridge"]},
            summary={"buffed": ["hero_atlas"], "nerfed": ["hero_haze"], "adjusted": [], "added": [], "removed": []},
            entities={"hero_atlas": {"name": "Abrams", "slug": "abrams", "group": "heroes", "icon": "/img/heroes/none.webp"},
                      "hero_haze": {"name": "Haze", "slug": "haze", "group": "heroes"},
                      "hero_kelvin": {"name": "Kelvin", "slug": "kelvin", "group": "heroes"}},
            **{"global": [
                {"id": "global-base-health", "label": "Max health", "section_name": "Base stats", "unit": "",
                 "count": 44, "heroes": ["hero_atlas", "hero_haze"], "except": [], "delta": 25, "direction": "buff"},
                {"id": "global-weapon-dmg", "label": "Bullet damage", "section_name": "Weapon", "unit": "",
                 "count": 42, "heroes": ["hero_atlas"], "except": ["hero_haze", "hero_kelvin"], "delta_pct": 4},
                {"id": "global-range", "label": "Stamina", "section_name": "Base stats", "unit": "",
                 "count": 44, "heroes": [], "except": [], "delta_pct_range": [-8, -9]},
            ]},
            files=[{"file": "heroes.vdata", "about": "Hero stats", "status": "changed"}],
            changes=[
                row(1, layer="value", direction="buff", notes="in_notes", note="Abrams: Seismic Impact damage increased", note_index=0),
                row(2, layer="value", notes="not_in_notes"),
                row(3, layer="mechanic", old=None, new=None, label="Draft pool: 31 values changed", count=31, notes=None),
                row(4, layer="internal", label="m_sound", notes=None),
                row(5, layer="value", folded=True, section="base", section_name="Base stats", label="Max health", old=700, new=725),
                row(6, layer="value", entity="hero_kelvin", entity_name="Kelvin", folded=True, section="base",
                    section_name="Base stats", label="Max health", old=700, new=725),
                row(7, layer="value", entity="hero_haze", entity_name="Haze", direction="nerf", notes="unmatched"),
            ])
        p["counts"]["not_in_notes"] = 1
        html, md = render(p)
        self.assertIn("Official notes:", html)
        self.assertIn("Changes many heroes share", html)
        self.assertIn("+25", html)
        self.assertIn("+4%", html)
        self.assertIn("All heroes except Haze, Kelvin", html)
        self.assertIn("−8% to −9%", html)
        self.assertIn("Seismic Impact damage increased", html)   # Valve's line beside the change
        self.assertNotIn("Abrams: Seismic Impact damage increased</td>", html)  # without the hero's name twice
        self.assertIn(">Not in notes</span>", html)
        self.assertIn("Draft pool: 31 values changed", html)
        self.assertIn("1 internal value", html)
        self.assertIn("1 shared change", html)
        self.assertNotIn('id="kelvin"', html)            # only folded rows: no section of its own
        self.assertNotIn("none.webp", html)              # an icon that is not on disk is left out
        self.assertIn("Fixed a crash", html)             # Valve's lines no row matched
        self.assertIn("heroes.vdata", html)
        self.assertIn('data-f="not_in_notes"', html)
        self.assertIn("## All heroes", md)

    def test_upgrades_clusters_and_verdicts(self):
        p = patch(
            schema=2, notes={"title": "Update", "url": "https://example.invalid/p", "checked": True,
                             "lines": ["Last Stand: T2 reworked"]},
            ai={"model": "m", "headline": "Warden loses lifesteal", "summary": "One nerf.", "game_wide": "",
                "heroes": [{"id": "hero_atlas", "hero": "Abrams", "verdict": "nerf", "size": "large",
                            "rules": "mixed", "why": "Loses 20% lifesteal."}]},
            changes=[
                row(1, layer="value", label="DPS", old=70, new=65, direction="nerf", notes="in_notes", note="Last Stand: T2 reworked"),
                row(2, layer="value", label="DPS", tier=2, is_bonus=True, old=50, new=40, notes="in_notes",
                    note="Last Stand: T2 reworked", note_ref=1),
                row(3, layer="value", label="Charge Delay", tier=3, is_bonus=True, old=14, new=None, unit="s"),
                row(4, layer="value", label="Lifesteal", tier=1, is_bonus=True, old=None, new=20, unit="%"),
                row(5, layer="mechanic", label="Drop stingers", old=None, new=None, section_icon="/img/abilities/none.webp",
                    slot=3, children=[{"label": "m_flDrop1", "old": 5, "new": 6, "unit": "s"},
                                      {"label": "m_flDrop2", "old": 6, "new": 7, "unit": "s"}]),
            ])
        html, _ = render(p)
        self.assertIn(">▼</span> worse</span></p>", html)          # the legend says better and worse, no more
        self.assertNotIn("leaves no doubt", html)
        self.assertIn('data-t="2"', html)
        self.assertIn("+50</td>", html)                            # an upgrade's value is a bonus, with its sign
        self.assertIn("<b>+40</b>", html)
        self.assertIn("bonus removed, was</span> +14s", html)      # never "14s removed"
        self.assertIn("new bonus</span> <b>+20%</b>", html)
        self.assertLess(html.index('id="row-1"'), html.index('id="row-4"'))   # base values, then T1, T2, T3
        self.assertLess(html.index('id="row-4"'), html.index('id="row-2"'))
        self.assertLess(html.index('id="row-2"'), html.index('id="row-3"'))
        self.assertEqual(html.count("Last Stand: T2 reworked</td>"), 1)        # Valve's line once
        self.assertIn("2 values", html)                             # a cluster is one row and a disclosure
        self.assertIn("m_flDrop2", html)
        self.assertIn("Ability 3", html)
        self.assertNotIn("none.webp", html)
        self.assertIn("Large nerf", html)                           # the analysis' verdict on the hero
        self.assertIn("Loses 20% lifesteal.", html)
        self.assertEqual(html.count(">Automatic analysis</p>"), 1)  # named once
        self.assertIn("How this is made", html)

    def test_unchecked_post_claims_no_check(self):
        p = patch(notes={"title": "Update", "url": "https://example.invalid/post", "checked": False, "lines": ["One"]},
                  official_notes={"title": "Update", "url": "https://example.invalid/post"},
                  changes=[row(1, notes="no_notes")])
        html, _ = render(p)
        self.assertIn("Valve's post on Steam:", html)
        self.assertNotIn("checked against Valve", html)
        self.assertNotIn("Official notes</th>", html)

    def test_no_rows(self):
        notes_only = patch(kind="notes-only", notes={"title": "Winter Update", "url": "https://example.invalid/p",
                                                    "lines": ["New mode", "Snow on the map"]})
        html, md = render(notes_only)
        self.assertIn("From the official notes", html)
        self.assertIn("Snow on the map", html)
        self.assertNotIn("pd-tools", html)               # nothing to filter
        self.assertIn("Snow on the map", md)
        files_only = patch(kind="files-only", files=[{"file": "a.vdata", "about": "Abilities", "status": "changed"}])
        html, _ = render(files_only)
        self.assertIn("What changed in the files", html)
        self.assertIn("a.vdata", html)
        self.assertEqual(patches.update_lines(files_only, patches.view(build, files_only)),
                         ["1 file changed, no hero or item values"])

    def test_search_text_comes_from_the_data(self):
        p = patch(changes=[row(1, direction="buff"),
                           row(2, entity="hero_kelvin", entity_name="Kelvin", direction="nerf")],
                  counts={"changes": 2, "heroes": 2, "items": 0},
                  ai={"headline": "Kelvin takes a nerf", "heroes": []})
        v = patches.view(build, p)
        title, desc = patches.patch_title(p, v), patches.patch_description(p, v)
        self.assertEqual(title, "Deadlock patch notes 2 Jan 2026: Abrams and Kelvin changed (build 6000)")
        self.assertTrue(desc.startswith("Kelvin takes a nerf. Build 6000, 2 Jan 2026: 2 changes to 2 heroes"))
        html, _ = render(p)
        self.assertIn(f"<title>{title}</title>", html)
        self.assertIn('"@type": "TechArticle"', html)
        self.assertIn('"@type": "Dataset"', html)
        self.assertIn("On 2 January 2026 Deadlock build 6000 made 2 changes to 2 heroes.", html)

    def test_thin_files_only_update_is_noindex(self):
        thin = patch(kind="files-only", counts={"changes": 1, "mechanic": 1},
                     files=[{"file": "a.vdata", "about": "Abilities", "status": "changed"}])
        self.assertFalse(patches.indexable(thin))
        html, _ = render(thin)
        self.assertIn('<meta name="robots" content="noindex,follow">', html)
        self.assertTrue(patches.indexable(dict(thin, counts={"changes": 9, "mechanic": 9})))
        self.assertTrue(patches.indexable(dict(thin, notes={"title": "Update", "url": "https://example.invalid/p"})))
        self.assertTrue(patches.indexable(patch(changes=[row(1)])))

    def test_hero_page_lists_every_update_newest_first(self):
        old = patch(id="2026-01-02-6000", changes=[row(1, direction="buff")])
        new = patch(id="2026-02-03-6100", build=6100, date="2026-02-03", time="2026-02-03T10:00:00Z",
                    changes=[row(2, direction="nerf")])
        heroes = patches.hero_index(build, [new, old])
        self.assertEqual([(h["name"], h["slug"], len(h["updates"])) for h in heroes], [("Abrams", "abrams", 2)])
        pages = build.load_pages()
        html, md = patches.build_hero(build, heroes[0], build.header(pages), build.footer(pages))
        self.assertLess(html.index('id="b6100"'), html.index('id="b6000"'))
        self.assertIn("2 Deadlock updates changed Abrams", html)
        self.assertIn("/patches/2026-02-03-6100#abrams", html)
        self.assertIn("Stat b: 1 to 2", md)

    def test_undocumented_page_says_only_what_the_data_says(self):
        notes = {"title": "Gameplay Update", "url": "https://example.invalid/post", "checked": True,
                 "lines": ["Abrams: Stat 1 increased"]}
        checked_post = patch(id="2026-03-01-6200", build=6200, date="2026-03-01", time="2026-03-01T10:00:00Z",
                             notes=notes, official_notes=notes,
                             changes=[row(1, notes="in_notes", note="Abrams: Stat 1 increased"),
                                      row(2, notes="not_in_notes", label="Hidden <b>stat</b>", old=10, new=8)])
        no_post = patch(id="2026-02-03-6100", build=6100, date="2026-02-03", time="2026-02-03T10:00:00Z",
                        changes=[row(3, direction="buff")], counts={"changes": 1, "heroes": 1, "items": 0})
        internal_only = patch(id="2026-02-01-6050", build=6050, date="2026-02-01", time="2026-02-01T10:00:00Z",
                              changes=[row(4, layer="internal")])
        unchecked = patch(id="2026-01-02-6000", notes=dict(notes, checked=False), official_notes=notes,
                          changes=[row(5, notes="not_in_notes")])
        ps = [checked_post, no_post, internal_only, unchecked]
        self.assertEqual([(p["id"], [c["id"] for c in rows]) for p, rows in patches.undoc_rows(ps)],
                         [("2026-03-01-6200", ["row-2"])])           # an unchecked post claims nothing
        self.assertEqual([p["id"] for p in patches.undoc_updates(ps)], ["2026-02-03-6100"])  # values only
        pages = build.load_pages()
        html, md, day = patches.build_undocumented(build, ps, build.header(pages), build.footer(pages))
        title = patches.undoc_title(patches.undoc_rows(ps), patches.undoc_updates(ps))
        self.assertEqual(title, "Deadlock undocumented changes: 1 update with no Steam notes")
        self.assertIn(f"<title>{title}</title>", html)
        self.assertEqual(day, "2026-03-01")
        self.assertIn('href="/patches/2026-03-01-6200#row-2"', html)  # each row links to its patch row
        self.assertIn('href="/patches/2026-02-03-6100"', html)
        self.assertIn("Hidden &lt;b&gt;stat&lt;/b&gt;", html)            # data is escaped
        self.assertNotIn("<b>stat</b>", html)
        self.assertIn('"@type": "CollectionPage"', html)
        # The word is the page's label; players' words appear once, in running text; no claim of intent.
        self.assertEqual(html.lower().count("shadow"), 1)
        self.assertEqual(html.lower().count("stealth"), 1)
        for word in ("secret", "hid ", "hiding", "sneak", "intentional", "on purpose", "the best"):
            self.assertNotIn(word, html.lower())
        self.assertIn("It says nothing about why", html)
        self.assertIn("1 of the 1 updates below changed five values or fewer", html)
        self.assertIn("## Updates with no notes on Steam", md)
        index_html, _ = patches.build_index(build, ps, [], build.header(pages), build.footer(pages))
        self.assertEqual(index_html.count(f'href="{patches.UNDOC_PATH}"'), 1)   # one link from the index


def text_of(html):
    return re.sub(r"\s+", " ", htmllib.unescape(re.sub(r"<[^>]+>", " ", html.replace("<wbr>", ""))))


def words(s):
    return {w.lstrip("0") or "0" for w in re.findall(r"[a-z]+|[0-9]+", str(s).lower())}


class Lines(unittest.TestCase):
    """Many changes on one line: tiers side by side, shared headings, lists of names."""

    def corrupted(self, i, tier, old, new, stat="Max health", part="health", **kw):
        return row(i, group="general", entity="corrupted_items", entity_name="Corrupted items",
                   section=f"corrupt-{part}", section_name=f"Downside: {part}", label=f"{stat}, tier {tier} items",
                   old=old, new=new, **kw)

    def test_item_tiers_are_one_line(self):
        changes = [self.corrupted(1, 1, -55, -60, direction="nerf"), self.corrupted(2, 2, -115, -90, direction="buff"),
                   self.corrupted(3, 4, -360, -150, direction="buff"),
                   self.corrupted(4, 3, -16, -8, "Fire rate", "fire rate", unit="%"),
                   self.corrupted(5, 1, 0, -6, "Stamina regen", "stamina", unit="%")]
        html, md = render(patch(changes=changes))
        self.assertEqual(html.count('<tr class="pd-r pd-r--m">'), 3)          # one line per stat
        self.assertEqual(html.count('class="pd-mh '), 1)                      # one header for the run
        self.assertIn("<span>T1</span><span>T2</span><span>T3</span><span>T4</span>", html)
        self.assertEqual(html.count(">Downside</span>"), 1)
        line = html[html.index(">Max health<"):]
        line = line[:line.index("</tr>")]
        cells = re.findall(r'<span class="pd-m__c( pd-m__c--no)?"(?: id="([^"]+)")?', line)
        self.assertEqual(cells, [("", "row-1"), ("", "row-2"), (" pd-m__c--no", ""), ("", "row-3")])   # T3 stays empty
        self.assertIn("pd-nerf", line[line.index("row-1"):line.index("row-2")])
        self.assertIn("pd-buff", line[line.index("row-2"):line.index("row-3")])
        self.assertIn("- Max health, tier 2 items: -115 to -90", md)          # the Markdown keeps a line per value

    def test_upgrade_tiers_are_one_line(self):
        html, _ = render(patch(changes=[
            row(1, label="Damage", old=100, new=110),
            row(2, label="Damage", tier=1, is_bonus=True, old=10, new=15),
            row(3, label="Damage", tier=3, is_bonus=True, old=None, new=40),
            row(4, label="Cooldown", tier=2, is_bonus=True, old=-3, new=-5, unit="s")]))
        self.assertEqual(html.count('<tr class="pd-r pd-r--m">'), 2)          # the ability's tiers line up
        self.assertIn('<tr class="pd-r" id="row-1"', html)                    # the base value is its own row
        self.assertIn("<span>T1</span><span>T2</span><span>T3</span>", html)
        self.assertIn("<b>+40</b>", html)
        self.assertIn(">none</span>", html)

    def test_levels_are_one_line(self):
        html, _ = render(patch(changes=[
            row(i, label=f"Purchase bonuses: E item slot type armor {i}: Value", old=i, new=i + 1) for i in range(1, 8)]))
        self.assertEqual(html.count("pd-r--m"), 1)
        self.assertIn("#7 ", html)
        self.assertNotIn("E item slot type", html)

    def test_shared_prefix_is_a_heading(self):
        html, _ = render(patch(changes=[
            row(1, section="ability_atlas_slam", label="New modifier: atlas slam weapon buff (weapon buff modifier)", kind="added", old=None, new=None),
            row(2, section="ability_atlas_slam", label="New modifier: atlas slam slow (aura modifier: debuff)", kind="added", old=None, new=None)]))
        self.assertEqual(html.count("New modifier"), 1)
        self.assertIn("</span> Weapon buff</th>", html)                       # not the ability's name, not twice
        self.assertIn("Debuff", html)                                         # a bracket that says more stays

    def test_long_values_have_their_own_line(self):
        value = "MaxStacks_BabaBubblingBrewWeaponDamage"
        html, _ = render(patch(changes=[row(1, old="#ability_baba_bubbling_brew_desc", new=value)]))
        self.assertIn('class="pd-v pd-v--2"', html)
        self.assertIn("Max<wbr>Stacks_<wbr>Baba<wbr>Bubbling", html)
        self.assertEqual(patches.breakable("Cooldown 1.25"), "Cooldown 1.25")

    def test_same_single_change_is_a_list_of_names(self):
        items = [row(i, group="general", entity="items_not_in_shop", entity_name="Items not in the shop",
                     section=s, section_name=s, label="New item (not in the shop)", kind="added", old=None, new=None)
                 for i, s in enumerate(["upgrade_candy_cane_hook", "upgrade_yule_log", "upgrade_popgun"], 1)]
        props = [row(i, group="general", entity=f"misc-{s}", entity_name=f"{s.capitalize()} (map object)", section="base",
                     section_name="", label="New entry", kind="added", old=None, new=None)
                 for i, s in enumerate(["bell", "sled", "tree", "star"], 11)]
        html, _ = render(patch(changes=items + props))
        self.assertEqual(html.count("New item (not in the shop)"), 1)
        self.assertIn('<li id="row-1" data-n="no_notes" title="upgrade_candy_cane_hook">Candy cane hook</li>', html)
        self.assertEqual(html.count("New entry"), 1)
        self.assertIn(">Map objects</h3>", html)
        for s in ("bell", "sled", "tree", "star"):
            self.assertEqual(html.count(f'id="misc-{s}"'), 1)                 # an entry's old link still lands


class NothingLost(unittest.TestCase):
    # Words of the files' own prefixes, left out of labels.
    PLUMBING = {"m", "e", "item", "items", "slot", "attack", "type", "tier", "modifier", "modifiers", "value", "block"}

    def test_every_change_is_on_its_page(self):
        ps = patches.load(SITE)
        self.assertGreater(len(ps), 400)
        heroes = {h["key"]: patches.build_hero(build, h, "", "")[0] for h in patches.hero_index(build, ps)}
        for p in ps:
            html, md = patches.build_patch(build, p, [p], 0, [], "", "")
            ids = re.findall(r' id="([^"]+)"', html)
            self.assertEqual(len(ids), len(set(ids)), p["id"])
            at = {m.group(1): m.start() for m in re.finditer(r'id="([^"]+)" data-n="', html)}
            for ch in p.get("changes", []):
                where = f'{p["id"]} {ch["id"]}'
                if ch.get("folded") and ch["id"] not in at:
                    # Only changes most heroes share: the update says them once, the hero's page lists them.
                    self.assertIn("pd-glob", html, where)
                    self.assertIn(f'id="b{p["build"]}-{ch["id"]}"', heroes[ch["entity"]], where)
                    continue
                self.assertIn(htmllib.escape(ch["id"]), at, where)
                i = at[htmllib.escape(ch["id"])]
                start = html.rindex("<tr", 0, i)
                line = html[start:html.index("</tr>", i)]
                label_area = text_of(html[html.rindex("<tbody", 0, i):i] + line)
                cell = html.rfind("<", 0, i)
                own = line
                if html.startswith('<span class="pd-m__c"', cell):
                    own = re.split(r'<span class="pd-m__[cq]', html[cell + 5:html.index("</td>", i)])[0]
                spaced = text_of(own) + " "
                own = spaced.replace(" ", "")
                unit = ch.get("unit") or ""
                if patches.row_op(ch) == "changed":
                    old, new = (re.sub(r"\s", "", patches.shown_value(ch, ch.get(k))) for k in ("old", "new"))
                    if "pd-m__c" in line and unit:             # a line of cells says its unit once
                        self.assertIn(unit, text_of(line), where)
                        old, new = (v[:-len(unit)] if v.endswith(unit) else v for v in (old, new))
                    self.assertIn(old, own, where)
                    self.assertIn(new, own, where)
                missing = words(ch["label"]) - words(label_area) - self.PLUMBING
                known = words(ch.get("section")) | words(ch.get("entity"))
                self.assertLessEqual({w for w in missing if not (w.isdigit() and re.search(rf"[T#]{int(w)}\b", spaced))},
                                     known, f'{where}: {ch["label"]}')
                for k in ch.get("children") or []:
                    kids = text_of(html[i:html.index("</details>", i)])
                    self.assertLessEqual(words(k.get("label") or k.get("stat")), words(kids), where)
                self.assertIn(str(ch["label"]), md, where)


if __name__ == "__main__":
    unittest.main()
