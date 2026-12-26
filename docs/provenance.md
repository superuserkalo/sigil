# Provenance

Status: active. What is original here, what is a dependency, and what is a
reference.
Updated: 2026-11-25

This is not a Grimoire fork. The desktop, the domain core, the CLI and the agent
host in `rust/` are a native Rust implementation written for this project. No
Electron renderer, React component or Grimoire TypeScript module is compiled into
the app.

That is not the same as "no prior art". The project stands on MIT and Apache-2.0
work, and some of it is read or studied rather than copied.

## Original in this repository

- `rust/crates/deadlock-core`: discovery, VPK read/write, game index, catalog,
  addons, profiles, autoexec, launch stash, deploy, migration, release, publish
  state, install pipeline, stats, demo import and merge, review linter, Locker,
  recolor briefs, crosshair, toolchain, character stage graph, subscription auth.
- `rust/crates/dah-rs`: the `dah` CLI over that core.
- `rust/crates/agent-host`: the TinyAgent v2 JSONL host, tools and approvals.
- `rust/crates/desktop`: the native Rune workbench, every screen and the shell.
- `rust/crates/sigil-viewer`: the 3D viewer.
- `services/telemetry`: Sigil's Cloudflare Worker.
- `site/`: the sigilmods.app website.
- The docs, acceptance script, packaging, installer and release scripts.

## Dependencies

| Project | License | Use |
| --- | --- | --- |
| Rune | MIT | Native GPU UI framework, vendored at a pinned revision |
| TinyAgent | MIT | Agent runtime, vendored at a pinned revision |
| vpkmerge-core | MIT | Linked for compatibility repairs at a pinned revision (ADR 0013) |
| Deadlock Mod Manager | GPL-3.0 | Parts adapted into Sigil, listed file by file in `THIRD_PARTY_NOTICES.md` (ADR 0021) |
| Rust crates | permissive | see `Cargo.lock` and `THIRD_PARTY_NOTICES.md` |

## Reference only, no code compiled

| Project | License | What was used |
| --- | --- | --- |
| Grimoire | MIT | Desktop and mod-manager behavior, Steam discovery, addon slot rules, `gameinfo.gi`, VPK merge ideas, sidebar order, crosshair convar surface, hero asset layout, server browser design |
| fx | Apache-2.0 | Codex and Grok OAuth clients, endpoints, scopes, headers and current model hints |
| DeadlockTools | MIT | AnimGraph 2 references for compiled hero models |
| DeadPacker | MIT | Compile, pack, copy and launch loop ideas |
| ValveResourceFormat / VPKEdit | MIT | Optional external tools, resolved from settings, never downloaded |
| CSDK 12 | none stated | Local Windows compiler, never bundled or redistributed |

Rewritten in Rust from the reference: the Grimoire crosshair convar names and
geometry rules, the hero art naming rules, and the fx OAuth protocol values.
Those are data and protocol facts, not copied source files.

Correction, 2026-12-26: until this date this page said no Deadlock Mod Manager code was copied into
Sigil. That was wrong. Agents that built features between 2026-11-17 and 2026-11-21 had its source
open and adapted parts of it, and the review did not catch it. Its developer pointed it out in
[issue 18](https://github.com/superuserkalo/sigil/issues/18).

## Assets and data

- The Locker's hero renders, name art and portraits are stored in
  `rust/crates/desktop/assets/locker` (WebP) and built into the app. They were taken from
  Grimoire's `public/locker`, as Grimoire distributes the same files; the characters and their art
  belong to Valve. Stored in the repository since 2026-11-25 by the owner's decision, so the build
  no longer needs a Grimoire checkout.
- The patch pages on sigilmods.app use copies of the Locker's 64 x 64 hero chip icons
  (`hero_portraits/chip-icons`) in `site/img/heroes/` (44 WebP files, about 68 KB), copied by
  `scripts/patches/hero_icons.py`; same source and owner as above.
- Ability and item icons on those pages (`site/img/abilities/`, `site/img/items/`, 64 x 64 WebP,
  about 835 KB) were fetched once, by hand, with `scripts/patches/game_icons.py` from
  deadlock-api's public asset list (`api.deadlock-api.com/v1/assets/items`, pictures on
  `assets-bucket.deadlock-api.com`), which redistributes them from the game files. They are
  Valve's game art, used on the same basis as the hero portraits; the site hosts its own copies
  and never loads them from deadlock-api.
- Game paths come from the user's own Deadlock install.
- API data comes from `api.deadlock-api.com`, Steam news, and GameBanana under
  their terms.
- No CSDK, game VPK, credential or game file from the user's install is in a package.

## History

ADR 0001 planned a Grimoire fork for the desktop shell. ADR 0006 superseded that
for the shell: the app is native Rust with Rune. The fork was never checked in,
and `vendor/grimoire` remains an upstream reference checkout.

## Rule

If a future change copies source or assets from another project, update
`THIRD_PARTY_NOTICES.md` and this file in the same commit. If it is a new
boundary, record a decision.
