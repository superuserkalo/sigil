"""The patch pages render from every shape of data the generator writes, and say nothing the data
does not. Run with plain Python, no dependencies:  python3 site/test/patches_render_test.py

- a schema 1 patch (no layer, summary, global, entities or notes lines),
- a schema 2 patch with all of them, including a hero whose only rows were folded,
- an update with Valve's post and no rows, and one with only changed files.
"""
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
            "section": "ability_x", "section_name": "Seismic Impact", "stat": f"s{i}", "label": f"Stat {i}",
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
        self.assertIn("Stat 2: 1 to 2", md)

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


if __name__ == "__main__":
    unittest.main()
