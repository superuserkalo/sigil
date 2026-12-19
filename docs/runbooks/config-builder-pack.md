# Config builder: Pack mode

Status: active. Pack is the default mode of sigilmods.app/deadlock-config since 2026-12-19; the
7-step builder is Advanced. Not deployed yet (worktree branch).
Updated: 2026-12-19

The handoff for whoever picks this up next: what Pack mode is, why it is built this way, how to
change it, and what is left.

## What it is

One page of rows, as on CompLock's Pack Builder, instead of a 7-step wizard:

- **Always in the pack: gameinfo.gi.** The base the rows start from: CompLock (default), Light
  (Piggy), Balanced (OptiLock FPS), Max FPS (Sqooky), Potato (Deadlock Max FPS) or any other
  config from a dropdown. The visitor's own file is patched in the browser.
- **Groups of rows**: Engine and frame rate, Effects and map, Physics and animation, Visibility,
  HUD and camera. Each row is the app's switch, a name, one line, its catch, versions as chips and
  where the values come from; "N lines" opens the exact lines.
- **CompLock rows** (tag "CompLock"): HUD++, Sound stack update cap, Particle Pruning, Low detail
  map, Brighter lighting, Cloth simulation off, Ragdolls off, Health tick lines off, jcStani's HP
  Bars, with CompLock's published numbers. Their mods are linked on deadlockconfig.com
  (`#build`), never copied. Their `gameinfo.gi` lines (cloth, ragdolls, tick lines, damage
  batching) are written into the visitor's file.
- **Your pack** (rail, or the bottom sheet under 1000 px): the estimated FPS gain, the files,
  "Choose your gameinfo.gi", Download pack (.zip), Get the CompLock mods, the Sigil handoff
  (`data-download="config-handoff"`), Copy share link, Fine-tune.
- **Advanced** opens the pack as a config ("Your pack", id `sigil-pack`) to change any line, and
  holds crosshair, binds, settings, HUD and launch options as before. **Server** is unchanged.

## Files

| File | Role |
| --- | --- |
| `site/data/configs/pack.json` | The rows, groups and base chips. Hand-written. |
| `site/data/configs/complock.json` | CompLock's config, rows, numbers and MIT licence. Generated. |
| `scripts/site-complock.py` | Writes complock.json from jcStani/Complock-App at a pinned commit (PIN). |
| `rust/crates/deadlock-core/tests/site_export.rs` `export_complock` | The same diff and classification as every community config, for CompLock's file. |
| `site/configs-pack.js` | The model (pure, Node-tested): rows to lines, states, estimate, link, summary. |
| `site/configs-pack-view.js` | The rows and Your pack. |
| `site/configs.js` | State, link, files and zip; `syncPack`, `setPackRow`, `setPackBase`. |
| `site/configs.css` | Section 3 (Pack mode) and the switch. |
| `site/test/configs-pack.test.cjs` | Mapping, variants, estimate, summary, share links. |

## Decisions

- **Rows own convars.** A community row owns every convar its `keys` pattern matches (CompLock's
  exact keys first, then one-key rows, then patterns in page order). A version is "what config X
  writes for these convars", so every value on the page traces to a config and its licence. Off
  means none of them is written: the game keeps its own value.
- **Rows start as the base has them.** Where the base writes a row's convars, the row is on with
  an "As <base>" chip; a pack nobody touched writes exactly the base (the marker then names the
  base's own id, so Sigil knows it by name). Any change makes a config of its own, `sigil-pack`,
  whose credit names every source and licence (for example "MIT and GPL-3.0").
- **CompLock is a source, not a copy.** Its `gameinfo.gi` and row texts are MIT (Complock-App
  repository); its mods, pictures and clips are on its site with no licence, so they are linked,
  never rehosted. Credit on the page, in the marker, in README.txt, and `LICENSE-CompLock.txt` in
  every zip that holds its lines. Their per-row download is built in the browser from raw deflate
  parts (`/dl/pack/*.z`), so there is no file URL to link to: the link goes to their builder.
- **Numbers only from measurements.** Rows show CompLock's published numbers as it prints them on
  its rows. The estimate is CompLock's own method (pack.js `estimate()` on their site): gameinfo.gi
  and HUD++ over stock, times every option on, raised towards `est_scale` as more are on, using a
  row's `est_*` where CompLock has one (as on its benchmarks page). It is shown only on CompLock's
  base with HUD++ on, because CompLock measured its rows there; community rows that change the
  file are listed as "Not counted". The default pack gives +48.2% / +44.1%, CompLock's own figure
  (a test checks it).
- **Field of view lives in gameinfo.gi** in Pack mode (`citadel_camera_hero_fov` 100 to 120, as
  OptiLock writes 100), because the guard rejects past-90 values in autoexec.cfg. The chips show
  the 16:9 width from the same maths as Advanced.
- **The share link carries choices, never lines**: `#pack~` + `{k: {b: base, r: {row: state}}}`.
  `SigilPack.decode` takes only bases and states the page offers, so a pack link needs no review
  banner; Advanced edits still go through `SigilGuard` as before. Old links (`#performance~...`)
  open Advanced as they did.
- **The switch is the app's** (`toggle_mark` in `rust/crates/desktop/src/ui.rs`): 24 by 16 track,
  12 px knob, green on, grey off, 90 ms. It replaced `.ctl-switch` everywhere on the page.

## Changing it

- New community row: add it to `pack.json` (`keys` pattern, `variants` with `from`), run
  `node site/test/configs-pack.test.cjs` (it checks every variant's lines against its config and
  ownership), `python3 site/build.py`, look at it at 1440, 1024 and 390.
- New CompLock data: bump `PIN` in `scripts/site-complock.py`, run it (needs cargo), review the
  diff of `complock.json`, rebuild. Check their row ids still match `pack.json`'s `complock` rows.
- Benchmarks of our own: add `bench: { avg, low }` to a row in `pack.json` and teach
  `rowsOf`/`numsHtml` to show it with its source. Keep "measured by" visible and never estimate a
  row nobody measured.
- Media: `pack:<row>` and `pack:<row>:<version>` entries in `site/data/showcase.json`
  (`docs/runbooks/showcase-captures.md`).

## What is left

- No media yet: rows show none until captures exist (our own, or CompLock's with written
  permission).
- Sigil the app does not know `complock` or `sigil-pack` by name: it shows the id and turns the pack
  off cleanly, but cannot re-apply it after a game update. The handoff line says so.
- A pack's video.txt is the base's; rows do not change video.txt.
- No row of our own has a measurement: the owner's benchmarks would go in `bench`.
- Not verified in game: the community rows only regroup values the configs already ship.
