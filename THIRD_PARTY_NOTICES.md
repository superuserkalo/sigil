# Third party notices

Status: active. Update when a dependency or bundled binary changes.
Updated: 2026-12-26

Sigil is licensed under GPL-3.0 (see [LICENSE](LICENSE)); versions up to 0.2.0 were published under
MIT. The following projects are used, forked or bundled. Their licenses and
attributions are preserved with the code or binary. If a tool is not listed here, it is not cleared
for redistribution.

## Deadlock Mod Manager

- Source: https://github.com/deadlock-mod-manager/deadlock-mod-manager
- License: GPL-3.0 (the same text as [LICENSE](LICENSE))
- Authors of the parts below: Anas Mazouni (Stormix), Skeptic (Skeptic-systems), DISCO (DISCOCX), Noah
  Johansen (Okaza03), Gabe D. (GabrielDieterly), Manuel (raimannma), Sean Manzano (r3xsean), Sirsyorrz,
  Hikazey and the other Deadlock Mod Manager contributors.
- Revision: `41afe0e706726f7c5882fb589f996b84362114fa` (2026-11-15), and the branches
  `feat/hero-build-randomizer` (`fc430f81a307a798c6c4282e96009394a54cfa75`) and
  `feat/vpk-fingerprinting` (`b401c55e762e5e18dfa76797f07616541625539a`).
- Its match detection builds on [Deadlock Rich Presence](https://github.com/Jelloge/Deadlock-Rich-Presence)
  by Jelloge (GPL-3.0), so `game_session.rs` does too.
- Use: parts of Sigil are adapted from it. Sigil 0.1.x and 0.2.0 already contained these parts and
  did not say so. Credit added 2026-12-26.

Paths are under `rust/crates/deadlock-core/src` for Sigil and `apps/desktop/src-tauri/src` for
Deadlock Mod Manager unless they say otherwise. The changes were made between 2026-11-17 and
2026-11-21.

| In Sigil | From | What Sigil changed |
| --- | --- | --- |
| `divine_skins.rs` (0.1.x and 0.2.0 only, removed 2026-12-26) | `install_sources.rs` | Also read page addresses and found the current release |
| `servers.rs` (rules replies, content entries, downloads, unpacking, installing content, the bootstrap file) | `commands/deadworks_rules.rs`, `deadworks_fetch.rs`, `deadworks_content.rs`, `deadworks_bootstrap.rs` | Challenge replies, blocking downloads, a size cap while unpacking, its own record of what it installed |
| `stats/roll.rs`, `rust/crates/desktop/src/screens/stats/roll.rs` (Fun run) | `apps/www/src/lib/randomizer/`, `apps/www/src/lib/deadlock-assets.ts` (hero build randomizer branch) | Translated from TypeScript to Rust, rules reworded, share codes added |
| `relays.rs`, `relays/history.rs`, `relays/probe.rs` (relay list checks, where matches were played, ping bands) | `packages/deadlock-server-picker/src/`, `apps/desktop/src/lib/server-picker.ts` | Rust, documentation addresses refused, its own firewall plan |
| `game_session.rs` (console rules, exit codes, test data) | `packages/deadlock-discord-presence/src-rs/`, `game_session/` | Condensed into one reader |
| `fonts.rs` (editing `fonts.conf`) | `mod_manager/font_manager.rs` | A block per slot, family names read from the font, backups |
| `salts.rs` (finding match links, test data) | `ingest_tool/utils.rs`, `ingest_tool/scan_cache.rs` | Stricter parser |
| `remote_install.rs` (pair links, test data) | `deep_link.rs`, `commands/remote_install.rs` | Its own queue reader and error text |
| `live_bridge.js` | `live_bridge/dmm_live_bridge.js` | Its own line format, tags and timing |
| `live_bridge.rs` | `live_bridge/mod.rs` | Builds with vpkmerge, checks and rebuilds an installed bridge |
| `live_match.rs` | `live_match/mod.rs`, `live_bridge/protocol.rs` | Its own line format, soul history; test data kept |
| `stats/party.rs` | `apps/desktop/src/lib/stats/party.ts` | Translated from TypeScript to Rust |
| `addon_checks.rs` (HUD check) | `mod_manager/localization_overlay/hud_compatibility.rs` | Reads layouts with vpkmerge |
| `game_plans.rs` (crosshair in the hero settings, test data) | `mod_manager/crosshair_settings.rs`, `mod_manager/hero_settings.rs` | Plans the change, the app applies it |
| `performance/catalog.rs` (the seven GameBanana configs) | `packages/perf-catalog/curated/community.ts` | Its own descriptions and fields |
| `performance/classify.rs` (a description) | `packages/perf-catalog/curated/gameplay.ts` | One sentence; the list is ported from Grimoire |
| `import/parts.rs` (what a file holds) | `hero_detector.rs` | More kinds of file, cover art, grouping |
| `impact/crash_cause.rs` (resource names, test data) | `game_session/attribution.rs` | More file types, reads crash dumps |
| `diagnostics.rs`, `rust/crates/desktop/src/screens/settings/diag_w4.rs` and its German table | `apps/desktop/src/lib/network-diagnostics.ts`, `apps/desktop/src/locales/en.json` | Rust, fewer services, some reworded help |
| `dmm_stamp.rs` (field descriptions) | `packages/vpkmanager/src/fingerprint.rs` (vpk fingerprinting branch) | Reads the stamp only |
| `forge_bridge.rs` (size limit, answer time) | `forge_bridge.rs` | The rest is ported from Grimoire |
| In `rust/crates/desktop/src`: `prefs.rs`, `screens/stats/live.rs`, `screens/stats/w4.rs`, `screens/settings/misc_w4.rs`, `screens/settings/sources.rs`, `screens/servers_regions/view.rs` and their German tables | `apps/desktop/src/locales/en.json` | Some descriptions and labels, partly reworded |
| `rust/crates/desktop/src/screens/stats/notes.rs` | `apps/desktop/src/components/stats/match/match-scoring-note.tsx`, `en.json` | Rust, partly reworded |
| `rust/crates/desktop/src/screens/settings/logs_w4.rs` (log selection) | `logs/log_manager.rs`, `apps/desktop/src/components/settings/logging-settings.tsx` | Sends nothing by itself |
| Test data in `relays/tests.rs`, `mod_sources.rs` and `rust/crates/desktop/src/deeplink.rs` | `packages/deadlock-server-picker/src/probe.rs`, `examples/mod-source/`, `deep_link.rs` | Sample links and replies |
| `docs/privacy.md` (introduction) | `apps/docs/content/docs/using-mod-manager/privacy.mdx` | The service list is Sigil's own |

## Desktop shell

**Rune**
- Source: https://github.com/anomalyco/rune
- License: MIT, Copyright (c) Anomaly
- Use: native GPU desktop UI framework. Vendored at a pinned pre-release revision by
  `scripts/vendor-rune.sh`; its patched crates are built from `vendor/rune/vendor`. Not exposed as a
  general-purpose public dependency.

**rodio, cpal and Symphonia (sound previews)**
- Sources: https://github.com/RustAudio/rodio, https://github.com/RustAudio/cpal and
  https://github.com/pdeljanov/Symphonia
- License: MIT or Apache-2.0 (rodio and cpal, Copyright (c) the RustAudio contributors); MPL-2.0
  (Symphonia, Copyright (c) Philip Deljanov). Linked as ordinary crates from crates.io, unmodified.
  The Symphonia parts enabled are the MP3, Ogg Vorbis, WAV (PCM) and MP4 (AAC) readers and
  decoders (rodio features `mp3`, `vorbis`, `wav` and `mp4`), the containers GameBanana serves
  sound previews in; Rune also enables Symphonia's Ogg, Vorbis and Matroska parts for its own use.
  Symphonia's WAV reader brings `extended` (https://github.com/depp/extended-rs, MIT, Copyright
  2022 Dietrich Epp), which reads 80-bit floats.
- Use: `rust/crates/desktop/src/screens/browse/audio.rs` plays GameBanana sound samples and keeps
  recent ones in the app's own cache folder (`cache/sounds`, 64 MB at most). No sample is
  redistributed.

**Grimoire**
- Source: https://github.com/Slush97/grimoire
- License: MIT, Copyright (c) 2025 esoc
- Use: domain reference for Steam discovery, addon slots, `gameinfo.gi`, VPK merge and previews. No
  longer the desktop shell. Keep this notice and the upstream license in any packaged build that
  reuses its code or assets.
- Companion: `grimoire-social` is also MIT by the same author. Its wire types are consumed only if a
  Grimoire component is reused.
- Locker art: the hero renders, name plates and portraits in `rust/crates/desktop/assets/locker`
  were taken from Grimoire's `public` folder and recompressed to WebP; Sigil keeps and ships its
  own copy. This follows Grimoire's own distribution of the same files. The characters and their art belong to Valve
  Corporation; Sigil is not affiliated with or endorsed by Valve.
- Locker: the hero roster, codenames and face positions in `rust/crates/deadlock-core/src/locker.rs`
  are ported from `electron/main/services/heroCodenames.ts` and `src/lib/lockerUtils.ts`; the
  categories store from `src/lib/lockerCategories.ts`; the screen layout and copy from
  `src/pages/Locker.tsx` and `LockerHero.tsx`. Packaged builds also ship
  `public/locker/global-bg.webp` (recompressed) as the General backdrop.
- Autoexec premade commands: `rust/crates/deadlock-core/data/autoexec-presets.json` is ported from
  Grimoire's `src/components/autoexec/commandPresets.ts` and its English strings (every command,
  name, description and category; names recased to sentence case).
- Crosshair scenes: the two preview captures `public/crosshair/bg1.jpg` and `bg2.jpg`, recompressed
  to WebP (with small thumbnails) in `rust/crates/desktop/assets/crosshair/` and embedded in the
  desktop binary. The share code and console line follow Grimoire's crosshair page.
- Crosshair presets: the "Default" and "Game default" presets in
  `rust/crates/deadlock-core/src/crosshair.rs` carry Grimoire's `CROSSHAIR_DEFAULTS` and
  `CROSSHAIR_GAME_DEFAULTS` values from `src/lib/crosshair.ts`; the saved presets file
  (`crosshair-presets.json`: `id`, `name`, camelCase `settings`, `createdAt`), the share code shape
  check and the decode through deadlock-api follow `electron/main/ipc/crosshairPresets.ts` and
  `src/lib/crosshair.ts`. Grimoire ships no other named presets; the rest are Sigil's own.
- Performance configs: `rust/crates/deadlock-core/src/performance/generate.rs` ports the gameinfo.gi
  diff and classification from `electron/main/services/performancePresetGen.ts`, and
  `performance/classify.rs` ports the exclusion, opt-in and video tables from
  `scripts/performance-presets.json` (reasons reworded). The in-place patcher and its `was`/`added`
  markers follow `performanceConfig.ts`.
- Benchmark (2026-11-21), approach only, no code or assets: Sigil's benchmark
  (`rust/crates/deadlock-core/src/benchmark/`, `docs/design/benchmark.md`) takes from the unmerged
  `feat/deadlock-benchmarks-wip` branch (`resources/benchmark/benchmark_metrics.py`, `docs/benchmark.md`)
  the low as the average of the slowest 1%, nearest-rank percentiles, the binned frame graph with
  the worst frame per bin, pinning a run to a client build, a hash check of the workload, a fixed
  window size per run, an overall time limit, a per-run log folder and appended run notes.
- Browse mod details: the details view in `rust/crates/desktop/src/screens/browse.rs` (header,
  gallery stack and lightbox, files, artist, about, changelog, comments, docked sidebar) is ported
  from `src/components/ModDetailsModal.tsx`, and the NSFW veil on browse cards follows its Browse
  cards. No Grimoire assets are copied.
- Settings parity (2026-11-17), ported code and protocol, no assets: the GameBanana file server
  directory, range probe and test (`rust/crates/deadlock-core/src/file_servers.rs`, from
  `electron/main/services/gamebananaFileServers.ts`); the DeadlockForge bridge protocol, ports,
  origin and host checks and limits (`rust/crates/desktop/src/screens/settings/forge.rs`, from
  `forgeBridge.ts`); the imprint entries `addoninfo.txt` and `modinfo.json`
  (`mod_data::imprint_vpk`, from `modinfoFormat.ts`); the editor picker list
  (`settings/editor.rs`, from `externalEditor.ts`); the welcome steps (`settings/onboarding.rs`,
  from `WelcomeModal.tsx`); the Preferences and Support behaviours.
- Personalize: packaged builds ship `public/locker/launch-modded-bg.webp` and
  `public/locker/launch-vanilla-bg.jpg` (Sigil's copies are in `rust/crates/desktop/assets/locker`) as the default art
  behind the sidebar launch buttons, and `public/sidebar/preview-volume-bg.jpg` as the default art
  behind the status bar volume control. The two-corner ambient glow and its seven presets (`GLOWS` in
  `rust/crates/desktop/src/ui/personalize.rs`) follow `src/lib/backgroundGradient.ts`; the art
  surfaces, sources and framing follow `src/components/settings/AppearanceArtSection.tsx`. The ten
  preset themes are Sigil's own.
- 3D viewer assets (2026-11-20), ported code, no assets: `rust/crates/deadlock-core/src/viewer/`
  ports the hero cache keys, reviewed model entries and skin motion recovery from
  `electron/main/services/heroPoseModels.ts`, the clip recipes and selection from
  `src/lib/heroAnimationCatalog.ts`, and the Hideout scene build from `hideoutScene.ts`,
  `hideoutAtmosphere.ts`, `source2Entity.ts` and `src/lib/hideoutTransform.ts`.
- 3D viewer renderer (2026-11-20), ported code, no assets: `rust/crates/sigil-viewer` ports the
  Citadel NPR hero lighting (stepped wrapped diffuse, exposure-normalized ambient bands, the
  silhouette rim and its hero depth test, NPR reflections, self-illumination, the lit
  inverted-hull outline and its eligibility) from `src/lib/citadelNprLighting.ts`,
  `citadelRimDepth.ts`, `citadelNprOutline.ts` and the citadel branch of
  `source2NprMaterial.ts`; the material rules (tint plan, color correction, reflectivity pivot,
  hemi-octahedral normals, self-illum gating) from `deadlockMaterial.ts` and
  `source2ColorCorrection.ts`; the studio light rig and its calibration from
  `viewerAmbientLight.ts` and `HeroPoseViewer.tsx`; the hero and base post curves from
  `src/lib/particles/render/post/sourcePostProcess.ts`. The playback strip (pause, seek, speed,
  camera reset, full screen, capture) follows `src/components/locker/HeroPoseViewer.tsx`.
- 3D viewer parity (2026-11-20), ported code, no assets:
  - Cloth: `rust/crates/sigil-viewer/src/cloth.rs` ports the FeModel parser, solver kernels,
    driver and recovery guards of `src/lib/feModel.ts`, `clothConstraints.ts`, `clothMath.ts`
    and `useClothSim.ts`.
  - Particles: `rust/crates/sigil-viewer/src/particles/` ports a subset of the Source 2 particle
    simulation and spritecard renderer in `src/lib/particles/` (itself a port of
    ValveResourceFormat's); `rust/crates/deadlock-core/src/viewer/particles.rs` ports
    `heroAmbientDiscovery.ts` (with `discoverAnimationEvents`), `heroParticleBundle.ts`,
    `hideoutParticles.ts` and the sheet reader.
  - Alt albedo reveal (2026-11-21): `rust/crates/sigil-viewer/src/material/alt_reveal.rs` and
    the reveal in `shaders/scene.wgsl` port `src/lib/source2AltReveal.ts` and the tier 1
    evaluator of `src/lib/dynamicScalar.ts`.
  - Particle leftovers (2026-11-21): animation-event effects from `host/heroParticleHost.ts`
    and `host/effectHost.ts`; ropes (`render/ropes.rs`) from `render/renderRopes.ts`;
    snapshots from `snapshotResource.ts` (`deadlock-core/src/viewer/snapshot.rs`, the SNAP
    block decode), `utils/snapshotBinding.ts`, `utils/skinnedSnapshot.ts`,
    `initializers/initSkinnedPositionFromCPSnapshot.ts` and
    `operators/snapshotRigidSkinToBones.ts` (`sigil-viewer/src/particles/snapshot.rs`).
  - Hideout: the SH2 lightmap, probe volumes, light units and cookies, the volumetric fog, the
    map post (tone curve, bloom, colour correction) from `source2Lightmap.ts`,
    `source2ProbeVolume.ts`, `source2DynamicLights.ts`, `source2LightCookies.ts`,
    `source2Atmosphere.ts`, `sourcePostProcess.ts` and `hideoutScene.ts` / `hideoutAtmosphere.ts`;
    the fog lights' shadow atlas lookup and the half resolution fog march and depth-aware
    composite from `source2Atmosphere.ts` (2026-11-21); the distant-instance culling
    (`rust/crates/sigil-viewer/src/clearance.rs`) from `hideoutClearance.ts` and `HideoutScene.tsx`.
  - Animation: the UI AnimGraph2 showcase reader, metadata rules, clip labels and groups from
    `heroRiggedClips.ts`, `heroAnimationMetadata.ts`, `heroAnimationCatalog.ts` and
    `heroViewerPlayback.ts`; the staged-pose test and per-clip floor offsets in
    `rust/crates/deadlock-core/src/viewer/staged.rs` from `electron/main/services/heroStagedPose.ts`
    and `writeHeroAnimationPolicy` in `heroAnimationExport.ts`.
  - Viewer UI: the GIF capture (median cut, Bayer dither, review and trim) from `viewerGif.ts`,
    `ViewerGifReview.tsx` and `ViewerGifTimeline.tsx`; the soul backdrop gradients from
    `soulBackdrops.ts`; the lighting scenes, turntable speed, keys and Controls panel from
    `HeroPoseViewer.tsx` and `HeroViewerToolbar.tsx`. The viewer's film, video and rotate icons
    are Lucide (ISC).
- Settings: the light theme neutrals and the eight accent presets in
  `rust/crates/desktop/src/ui.rs` and `prefs.rs` follow Grimoire's `src/index.css` and
  `src/lib/accentColor.ts`; the Steam launch options edit in
  `rust/crates/deadlock-core/src/steam_launch.rs` follows the approach of
  `electron/main/services/launchOptions.ts` (reimplemented in Rust).

**Lucide**
- Source: https://lucide.dev
- License: ISC, Copyright (c) 2026 Lucide Icons and Contributors
- Use: interface icons in `rust/crates/desktop/src/icons.rs`, generated by `scripts/gen-icons.mjs`,
  and the 3D viewer's strip icons in `rust/crates/desktop/src/viewer/icons.rs`.

## Agent runtime and model access

**TinyAgent**
- Source: https://github.com/superuserkalo/tinyagent
- License: MIT, Copyright (c) 2026 superuserkalo
- Use: agent host. Durable sessions, pause and resume, hooks and provider access. Ported to Rust
  in `rust/crates/tinyagent` and run as `Sigil agent-host`; the TypeScript implementation is
  vendored at a pinned revision by `scripts/vendor-tinyagent.sh` as the reference the port follows.

## Deadlock tooling

**vpkmerge (vpkmerge-core, morphic, its patched valve_pak)**
- Source: https://github.com/Slush97/vpkmerge, pinned at df4158673f4e700b9dda4db76ed9f193440b24ba
- License: MIT. Copyright (c) 2026 esoc.
- Use: linked into Sigil.exe for compatibility repairs after game updates (KV3 resource
  decoding and re-encoding, skeleton, sound, text and camera heals; ADR 0013), and for the 3D
  viewer's model, clip, texture and cube map export (`deadlock_core::viewer`). The standalone
  binary stays an optional external tool for merging and splitting VPKs.

**ValveResourceFormat / Source 2 Viewer**
- Source: https://github.com/ValveResourceFormat/ValveResourceFormat
- License: MIT
- Use: inspect, export, decompile and create VPKs. Optional external binary or bundled CLI when a
  pinned release is cleared. The 3D viewer's NPR lighting, color correction and tone curve follow
  its reverse-engineered `pbr.vfx`, `citadel.slang` and post-process code by way of Grimoire's
  port (no VRF code is linked).

**VPKEdit / vpkeditcli**
- Source: https://github.com/craftablescience/VPKEdit
- License: MIT
- Use: create, inspect and extract VPKs. Optional external binary.

**DeadPacker**
- Source: https://github.com/Artemon121/DeadPacker
- License: MIT
- Use: reference for a compile, pack, copy and launch loop. Not bundled.

**DeadlockTools**
- Source: https://github.com/dotryen/DeadlockTools
- License: MIT
- Use: AnimGraph 2 references for compiled hero models. Optional external binary.

**Community CSDK 12 (Reduced CSDK 12)**
- Source: community distribution page linked from the Deadlock Modding Notes site
- License: none stated
- Use: local Windows toolchain for `resourcecompiler.exe`. Never redistributed, never downloaded by
  this app. The user installs it themselves.

**UnRAR (through the `unrar` crate)**
- Source: https://www.rarlab.com/rar_add.htm, bound by https://github.com/muja/unrar.rs
- License: the `unrar` crate is MIT OR Apache-2.0. The UnRAR source it builds is freeware under
  RARLAB's licence, whose required paragraph follows.
- Use: opens `.rar` mods in process, so no WinRAR or unrar is needed. Built into Sigil.

> UnRAR source code may be used in any software to handle RAR archives without limitations free of
> charge, but cannot be used to develop RAR (WinRAR) compatible archiver and to re-create RAR
> compression algorithm, which is proprietary. Distribution of modified UnRAR source code in
> separate form or as a part of other software is permitted, provided that full text of this
> paragraph, starting from "UnRAR source code" words, is included in license, or in documentation
> if license is not available, and in source code comments of resulting package.

Additional permission under GNU GPL version 3 section 7: if you modify Sigil, or any covered work,
by linking or combining it with UnRAR (or a modified version of it), the copyright holders of
Sigil's own code grant you additional permission to convey the resulting work. This covers Sigil's
own code only.

**sevenz-rust2**
- Source: https://github.com/hasenbanck/sevenz-rust2
- License: Apache-2.0
- Use: opens `.7z` mods in process, so no 7-Zip is needed. Built into Sigil.

## Data and services

**GameTracking-Deadlock**
- Source: https://github.com/SteamTracking/GameTracking-Deadlock
- License: not stated
- Use: reference for per-build file history and path migrations. No files are bundled. The
  Performance page downloads `DumpSource2/convars.txt` at runtime to mark settings the game no
  longer reads from `gameinfo.gi`; it is cached locally, not redistributed by the app.
- Website: the config builder at sigilmods.app/deadlock-config publishes, in
  `site/data/configs/convars.json`, each retail convar's name, default, range, flags and Valve's
  one-line description, as facts read from that public dump of the game's data and credited to
  Valve on the page. The dump file itself is not published.
  The console command index at sigilmods.app/deadlock-console-commands publishes, in
  `site/data/cvars.json`, every convar's and console command's name, default, range, flags and
  Valve's help text from `DumpSource2/convars.txt` and `commands.txt`, with the build each first
  appeared in, read from the mirror's commit history. The dump files are not published.

**OptimizationLock and OptiLock (performance configs)**
- Source: https://github.com/Sqooky/OptimizationLock and https://github.com/dacooderr/OptiLock
- License: GPL-3.0, by Sqooky, dacooder and their contributors (credited per config in the app and
  in the `gameinfo.gi` marker Sigil writes).
- Use: fetched at runtime from GitHub on the user's machine and cached under the app data
  directory. The app does not bundle the config files or their values. Sigil writes a diff of the
  author's file into the user's own `gameinfo.gi` on the user's Apply.
- Website: the config builder at sigilmods.app/deadlock-config publishes each GPL-3.0 config's
  settings (the values Sigil's generator derives from the author's file, in
  `site/data/configs/perf.json`) under GPL-3.0, with the author, a link to the source at the exact
  commit and the licence named on the page; the `gameinfo.gi` it patches in the visitor's browser
  names the licence and source in its marker lines, as the app's does.

**CompLock (deadlockconfig.com)**
- Source: https://github.com/jcStanii/Complock-App (`assets/pack-data.json`), by jcStani and
  HoppCX. Site: https://deadlockconfig.com.
- License: MIT, Copyright (c) 2026 jcStani. The licence text ships in
  `site/data/configs/complock.json` and in every zip the config builder makes with CompLock's
  lines (`LICENSE-CompLock.txt`).
- Use: the website's config builder (Pack mode) takes CompLock's `gameinfo.gi` values, its row
  names, lines and published benchmark numbers from that file at a pinned commit
  (`scripts/site-complock.py`), credits jcStani and HoppCX on every CompLock row and names CompLock
  and MIT in the `gameinfo.gi` marker. CompLock's mods (.vpk), pictures and clips are not copied:
  the page links to deadlockconfig.com for them. The app does not use CompLock.

**Deadlock Max FPS (gun fix)**
- Source: https://github.com/superuserkalo/deadlock-max-fps, by Sigil's owner; builds on
  OptiLock (dacooderr), OptimizationLock (Sqooky), boot and kaizuchanerus.
- License: none stated yet.
- Use: fetched at runtime like the configs above; its settings are shown on sigilmods.app by its
  author.

**GameBanana performance configs**
- Use: Sigil downloads them from GameBanana on the user's machine. They state no licence that
  allows copying, so the website lists them with a link to their GameBanana page and publishes
  none of their values.

**cfg.tf (mkrl/cfgtf, MIT)**
- Use: the website's config builder is modelled on its feature set. No code is copied.

**GameBanana**
- Use: mod catalog and publishing, with the user's own account and explicit approval. Subject to
  GameBanana's terms.

## Test and build dependencies

Development dependencies (the Worker's TypeScript, Wrangler and Vitest in `services/telemetry`)
keep their own licenses as declared in its `node_modules`. They are not shipped in the app runtime.
