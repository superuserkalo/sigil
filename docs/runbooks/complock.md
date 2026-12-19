# CompLock in Sigil

Status: active. Core and app page built and tested on macOS with a fake game folder; not yet checked
against a real Windows install (see the CompLock rows in `docs/runbooks/windows.md`).
Updated: 2026-12-19

Handoff note for whoever picks this up next. Decision record: `docs/decisions/0020-complock-from-deadlockconfig.md`.

## How CompLock is distributed

- One signed list: `https://deadlockconfig.com/docs/pack/pack-data.json` with a base64 Ed25519
  signature at `pack-data.json.sig`. Public key (from CompLock's MIT installer,
  `jcStanii/Complock-App`, `assets/manifest-public-key.txt`):
  `H39tHmpMMh5GnB4Kg0EgEs2BAKlSdC2yOrdskMBzTsU=`. Served static behind Cloudflare,
  `max-age=300`, no bot wall seen.
- Keys: `revision` (integer, only goes up), `game` (build), `gameinfo` (CompLock's whole
  `gameinfo.gi`), `base[]` (HUD++, the engine settings with `fov`), `option[]`, `group[]`, `files{}`,
  optional `app_min`. Parts carry `title`, `text`, `by`, `avg`/`low` (CompLock's measured FPS),
  `warn`, `updated.date`, `choice[]` (variants: `pak`, or `flag` into the part's `variants`),
  `gameinfo`, `gameinfo_off`, `gameinfo_else`.
- Files: `files[key].parts[]` with `name` (`pakNN_dir.vpk`), `size`, `crc`, `sha256`, `csize`, and
  `url` (a string or a list): `/dl/pack/<name>.<sha256[..10]>.z`, raw DEFLATE, split over several
  URLs for the big Cloth off file. Old hashed URLs go 404 after an update: always read the list
  first.
- No version string: the update signal is `revision` plus each file's SHA-256 and the gameinfo
  template. Sigil shows the newest `updated.date` as the version. The changelog is HTML only
  (`/docs/changelog/`).
- Shiv (GPL) now fetches from its own mirror (`baxter-society/complock`); Sigil does not use it.

## Code

- `rust/crates/deadlock-core/src/complock.rs`: the list model and checks (`Manifest::parse`),
  the player's pick (`Selection`), pick to files and lines (`plan`), CompLock's line rule
  (`gameinfo_text`: set in place, uncomment, else add under `// CompLock Pack Builder`; `off` lines
  commented out), `apply`, `turn_off`, `changes`, `update_available`, `placed`.
- `complock/fetch.rs`: `Remote` trait, `Http` (deadlockconfig.com only), signature check,
  revision guard, list cache in `<data>/complock/`, `ensure_pak` (download, inflate, verify into
  `<workspace>/downloads/complock/<sha>/`).
- The `gameinfo.gi` side is the Performance writer: catalog config `complock` (source `complock`,
  never fetched by the GitHub refresh), cached with `fetch::store_hosted`, every author switch on.
  Two health bar convars were added to `performance/classify.rs` so they are written rather than
  held back.
- Mods are recorded in the library with `source: "complock"`; `locate` finds a mod after a load
  order move through the library. State: `<data>/complock/state.json`.
- App: `rust/crates/desktop/src/screens/performance/complock.rs` (card on the list, the page, the
  confirm, the demo list). The Performance "current" panel sends CompLock to its page instead of
  its own Turn off.

## Tests

- `cargo test -p deadlock-core complock`: list parsing and refusals (off-site URLs, traversal,
  injected lines, bad names, newer `app_min`), signature and older-list guard, default pick,
  variants and FOV, the line rule, apply, re-apply without downloads, a taken slot, variant swap,
  update, corrupt download, offline, game update reset and a moved slot. All on a fake game folder
  and an in-memory server signed with a test key.
- By hand, not in CI: `DAH_COMPLOCK_SAMPLE=<dir> cargo test -p deadlock-core --lib the_real_list -- --ignored`
  (a saved live list, its `.sig` and a stock `gameinfo.gi`: the real signature verifies, 90 lines
  written with every part on, only SearchPaths held), and
  `DAH_COMPLOCK_LIVE=1 cargo test -p deadlock-core --lib the_live_list -- --ignored` (the live list
  and the smallest file through `Http`). Both passed on 2026-12-19, revision 322000001.
- Desktop: `screens::performance::complock::tests`; scenes `performance-complock`,
  `performance-complock-on`, `performance-complock-apply`, `performance-complock-card`.

## Open items

- Real Windows checks (windows.md).
- CompLock's guide says it is "not compatible with QOL Lock or other types of mods". Sigil shows
  overlaps through its usual Overlap page; it does not block.
- CompLock's own installer edits `video.txt` optionally; Sigil does not.
- If CompLock's maintainers object, fall back to a link to their installer (ADR 0020).
