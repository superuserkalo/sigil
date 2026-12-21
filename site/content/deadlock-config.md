---
slug: deadlock-config
title: Deadlock config builder: FPS config, crosshair, binds and FOV | Sigil
description: Build a Deadlock FPS config in your browser from CompLock and the community configs, with FOV, crosshair, binds and HUD settings. Patch your own gameinfo.gi; nothing is uploaded.
h1: Deadlock config builder
nav: Config builder
line: FPS configs, crosshair, binds and FOV in your browser
group: Tools
related: performance, crosshair, autoexec
kind: tool
published: 2026-12-10
updated: 2026-12-21
---
A free Deadlock config generator in your browser: start from CompLock or a community FPS config, change what it turns down, set your field of view, crosshair and binds, and patch your own gameinfo.gi. Nothing is uploaded.

## How it works

1. Config: CompLock's `gameinfo.gi` or a community config, with its measured or estimated FPS gain.
2. Performance: draw distance, model detail, textures, shadows, effects and CompLock's own rows.
3. Crosshair, Binds, Settings and HUD: your crosshair, keys, field of view, mouse, audio, launch options and HUD settings.
4. Files: choose your own `gameinfo.gi` to get it back patched, then one zip with every file.

## Where the files go

- `gameinfo.gi`: `steamapps/common/Deadlock/game/citadel/gameinfo.gi`. A game update or Steam's file check puts Valve's copy back, so apply it again after an update.
- `video.txt`: `Steam/userdata/<your id>/1422450/local/cfg/video.txt`, or `game/citadel/cfg/video.txt` when that one does not exist.
- `autoexec.cfg`: `game/citadel/cfg/autoexec.cfg`. The game reads it when it starts.
- Launch options: Steam, Deadlock, Properties, Launch Options.

## Questions

### Where do the FPS numbers come from?

From CompLock's benchmarks by jcStani and HoppCX. CompLock's own config shows its measured gain. A number marked est. counts the CompLock settings a config shares and its measured rows that are on.

### Is this safe for my account?

The configs only change settings the game reads from its own files. Server settings and cheat-protected values are left out.

### Do I need Sigil?

No. The files work on their own. Sigil applies the community configs with one press and puts them back after a game update. It recognises a `gameinfo.gi` patched here and takes the config out again.

### Why choose my own gameinfo.gi?

It holds the search paths that make mods load and whatever the last game update changed. The page changes only the lines the config sets and keeps the rest.

## Credits and licences

CompLock is by jcStani and HoppCX ([deadlockconfig.com](https://deadlockconfig.com), [Ko-fi](https://ko-fi.com/deadlockconfig)); its `gameinfo.gi` and row texts come from jcStani's Complock-App repository under the MIT licence, its numbers from its benchmarks, and its mods stay on its site. OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Configs hosted on GameBanana link to their page. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.
