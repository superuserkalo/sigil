# 0020 CompLock from deadlockconfig.com

Status: accepted
Date: 2026-12-19

## Context

CompLock (jcStani and HoppCX, <https://deadlockconfig.com>) is a popular Deadlock performance and
competitive pack: its own `gameinfo.gi` engine settings with a field of view option, plus optional
mods (HUD++, Particle Pruning, Sound cap, Cloth off, Low detail map, Brighter lighting, HP Bars),
each with variants and updated often. Shiv ships it as a built-in preset. The owner asked
(2026-12-19) for CompLock built into Sigil next to the community configs, without removing any.

CompLock publishes no licence for its mod files, its `gameinfo.gi` or its list. Its own installer
(Complock-App, MIT, <https://github.com/jcStanii/Complock-App>) reads one list,
`https://deadlockconfig.com/docs/pack/pack-data.json`, signed with Ed25519 (`pack-data.json.sig`),
and downloads raw-DEFLATE files from `https://deadlockconfig.com/dl/pack/`. Shiv now fetches from
a third-party mirror instead.

deadlockconfig.com was not on Sigil's network allowlist.

## Decision

- The owner approved `deadlockconfig.com` (2026-12-19) for this feature only. The app contacts it
  only when the player opens CompLock's page in Performance, presses Check again there, or presses
  Apply or Update. Plain GETs with Sigil's user agent; nothing about the player is sent.
- Sigil reads CompLock's own signed list from deadlockconfig.com, checks the signature against
  CompLock's published public key (the one its MIT installer ships), refuses a list older than the
  last one it saw, and keeps the last good list in app data for offline viewing.
- Mod files are downloaded from deadlockconfig.com only at Apply or Update, through the install
  download path with a one-origin policy (`https://deadlockconfig.com`, no redirects off it), then
  inflated and checked against the list (size, compressed size, CRC-32, SHA-256, the SHA-256
  prefix in the address, the VPK header and directory) before anything reaches the game.
- Sigil never bundles, rehosts or repackages CompLock's files, not in the app, the repository or
  Sigil's servers. Verified files wait in the workspace download cache only while the player's
  selection uses them.
- Each mod installs through the ordinary install pipeline into a free slot (CompLock's own number
  first), so load order, overlaps, profiles and the trash apply. CompLock's `gameinfo.gi` lines go
  through the Performance writer as the catalog config `complock`: diffed against the stock file,
  tagged, removed exactly, and re-applied after a game update resets the file.
- The page credits jcStani and HoppCX, links deadlockconfig.com, its changelog and benchmarks, and
  its Ko-fi, and shows only the FPS numbers CompLock publishes, marked "measured by CompLock".

- The website's config builder puts the chosen mods into its zip (owner's decision, 2026-12-26: a zip
  without them did not hold what the page offers). sigilmods.app passes them through from
  deadlockconfig.com when Download is pressed and stores no copy; the page checks them against
  CompLock's list by SHA-256 and credits jcStani and HoppCX. If CompLock
  objects, remove the two `/complock` routes from `site/vercel.json`: the zip's scripts then download
  the mods from deadlockconfig.com themselves, as they did from 2026-12-25. The
  scripts do not check the list's Ed25519 signature (Windows PowerShell 5.1 has no Ed25519); they
  rely on HTTPS.

## Consequences

- One more host in AGENTS.md and `docs/privacy.md`. Any other CompLock source (a mirror, GitHub
  releases) still needs the owner.
- If CompLock changes its list format or rotates its key, the page says so and Apply stops until
  Sigil is updated. `app_min` above 4 is read as a format change.
- No agent tool calls `deadlock_core::complock`; the game writes are the player's presses.

## Alternatives considered

- Bundling or mirroring the pack: rejected. No licence, and the owner's rule is to fetch from
  CompLock's own source.
- Replacing `gameinfo.gi` with CompLock's whole file, as its installer does: rejected. It would drop
  Sigil's extra addon folders and any line Valve added after CompLock's build.
- Linking to CompLock's own installer only: kept as the fallback if CompLock asks Sigil to stop.
