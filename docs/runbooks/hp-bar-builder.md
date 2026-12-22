# HP bar builder

Status: active. The site's HP bar builder at sigilmods.app/deadlock-hp-bar. The files are read back
by Sigil's Rust readers in tests; not yet loaded in a live match.
Updated: 2026-12-22

The page lets a player colour and size the health bars over heroes (enemy and ally) and downloads
one `pakNN_dir.vpk`. Everything runs in the browser; nothing is uploaded.

## Which files

The overhead bar is Panorama: the layout `panorama/layout/unit_status_overlay_v2.xml` and its
stylesheet `panorama/styles/unit_status_v2.css` (both in GameTracking-Deadlock under
`game/citadel/pak01_dir/panorama/`). The GameBanana health bar mods in the install corpus (637275)
replace the same two compiled files with a whole edited copy of Valve's stylesheet.

The builder ships no game text. The mod holds two files:

| Path | What |
| --- | --- |
| `panorama/layout/unit_status_overlay_v2.vxml_c` | The game's layout, rewritten: the same panel tree, plus a second `<include>` for the stylesheet below. |
| `panorama/styles/sigil_hpbar.vcss_c` | A new stylesheet with only the player's changes. The layout loads it after `unit_status_v2.vcss`, so it wins. |

The layout's panel tree (`SNIPPETS` and `WINDOW` in `site/hpbar-core.js`) is the structure the
game's code fills by panel id. It is copied from GameTracking build 6871 (2026-11-26,
`LAYOUT_BUILD`). Valve's stylesheet is not in the mod; the game's own copy still loads.

Every rule starts with `.player` (heroes only; troopers, guardians and bosses keep the game's
bars) and names two panel ids, so it outranks the game's rule for the same part (one id). A value
left at stock writes no rule. The page's Markdown twin lists the controls.

The health number (`#UnitHealthbarValue`, 18 px, 4 px padding, `margin-top: 1px`, right aligned
10 px from the panel's right edge) overlaps the right end of the bar in the stock game: the panel
is 100 px wide and the bar 79 px, centred with a 13 px left margin. `numberAt()` in
`site/hpbar-core.js` works out each position from those numbers and the preview draws the text
there, over the fill and tick lines with the game's dark outline. Centre and Above carry the 13 px
margin so the number centres on the bar.

## How the files are written

`site/hpbar-core.js` writes both files with the VPK, KV3 and resource writers of
`site/hitsound-core.js`. The shapes follow files compiled by Valve's Panorama compiler (the
corpus mods 615669 and 637275, read with `panorama_probe`) and ValveResourceFormat's readers:

- Resource header version 12, resource version 3, blocks 16 byte aligned, the size field the
  file's length.
- `.vcss_c`: `RED2` (edit info: the source `.css` and its CRC32, "Panorama Style Compiler
  Version" 9), `DATA` (CRC32, a u16 image count of 0, then the stylesheet text with whitespace
  dropped, as Valve's compiler stores it), `SrMa` (`DBITSLC`: [text index, source line, source
  column] at every selector, property, value and semicolon).
- `.vxml_c`: `RED2` ("Panorama Layout Compiler Version" 14), `DATA` (the CRC32 of the layout
  source and a u16 0, no text), `LaCo` (`m_AST.m_pRoot`: `ROOT`, `STYLES` with `INCLUDE` and
  `REFERENCE_COMPILED`, `SNIPPETS`, `PANEL`, `PANEL_ATTRIBUTE`, `PANEL_ATTRIBUTE_VALUE`; one
  sub-node is `child`, more are `vecChildren`; `sourceLineColumn` is the line and the column of
  the tag name).
- KV3 blocks are binary v4, uncompressed, format GUID "generic". Valve writes v5 with LZ4; the
  engine reads both (the hitsound builder's sounds use the same writer).
- The `DATA` CRC32 of a stylesheet is the CRC32 of its text, as ValveResourceFormat writes it.
  Valve's own value differs and nothing checks it.

## Tests

```bash
node site/test/hpbar.test.mjs                  # JavaScript checks, then the Rust read-back
HPBAR_NO_RUST=1 node site/test/hpbar.test.mjs  # JavaScript only
node site/test/layout-run.mjs --pages /deadlock-hp-bar --widths 1440,1024,390
```

The read-back writes three mods (stock, a preset, a custom one), runs `dah vpk inspect --verify`
on each and parses every file with `cargo run -p deadlock-core --example panorama_probe`: the
blocks, the stylesheet text and source map, and the layout tree, which must equal the page's.

## After a game patch

1. Check GameTracking-Deadlock history for `panorama/layout/unit_status_overlay_v2.xml` and
   `panorama/styles/unit_status_v2.css`.
2. If the layout changed, update `SNIPPETS` and `WINDOW` in `site/hpbar-core.js` to match it
   and set `LAYOUT_BUILD`. A stale layout drops any panel Valve added. Players download the mod
   again.
3. If the stylesheet renamed a panel id or class the rules use (`#UnitHealthbar`,
   `#UnitHealthbarInner`, `#unit_healthbar_lagging`, `#unit_healthbar_delta`,
   `#UnitHealthbarLines`, `#UnitHealthbarValue`, `.player`, `.enemy`, `.friend`,
   `.health_critical`), update `rules()`. The test checks every id a rule names is in the layout.
4. Update `STOCK` if Valve changed the stock colours or sizes, so stock still writes nothing.

## Not verified

- That the game loads the mod and draws the bars as the preview does. The owner tests in game.
- `opacity-mask: none` (the Square shape): no Valve stylesheet uses it.
- The enemy Damage colour: the game also has the `citadel_enemy_damage_delta_color` setting; if
  the game sets it from code, that wins over the stylesheet.
- The tick spacing in the preview (a long line every 1000 health, a short one between) is drawn,
  not read from the game's code.
