---
slug: deadlock-config
title: Deadlock config builder: FPS config, crosshair, binds and FOV | Sigil
description: Build a Deadlock FPS config pack in your browser from CompLock and the community configs, with FOV, crosshair, binds and HUD settings. Patch your own gameinfo.gi; nothing is uploaded.
h1: Deadlock config builder
nav: Config builder
line: FPS configs, crosshair, binds and FOV in your browser
group: Tools
related: performance, crosshair, autoexec
kind: tool
published: 2026-12-10
updated: 2026-12-19
---
A free Deadlock config generator in your browser: build a pack from CompLock and the community FPS configs, set your field of view, and patch your own gameinfo.gi. Nothing is uploaded.

## How it works

1. Pack: start from CompLock's `gameinfo.gi` or a community config, then switch rows on and off: shadows, draw distance, model detail, effects, field of view, and CompLock's own mods.
2. Advanced: change any single setting, and add a crosshair, binds, mouse, audio, HUD settings and launch options. A pack opens there to fine-tune.
3. Choose your own `gameinfo.gi`. The page patches it in your browser and gives the original back as a backup, with every file in one zip.

## Where the files go

- `gameinfo.gi`: `steamapps/common/Deadlock/game/citadel/gameinfo.gi`. A game update or Steam's file check puts Valve's copy back, so apply it again after an update.
- `video.txt`: `Steam/userdata/<your id>/1422450/local/cfg/video.txt`, or `game/citadel/cfg/video.txt` when that one does not exist. The game rewrites it when you change a graphics setting in game.
- `autoexec.cfg`: `game/citadel/cfg/autoexec.cfg`. The game reads it when it starts.
- Launch options: Steam, Deadlock, Properties, Launch Options.
- `server.cfg`: the Deadworks server's `game/citadel/cfg/` folder, or `./configs/` beside Docker's compose.yaml.

## Questions

### Is this safe for my account?

The configs only change settings the game reads from its own files. Nothing here injects into the game or changes how it plays. Server settings and cheat-protected values are left out.

### Why patch my own gameinfo.gi instead of downloading one?

Your file holds the search paths that make mods load and whatever the last game update changed. The page changes only the lines a config sets and leaves everything else as it was.

### Which configs are here?

CompLock by jcStani and HoppCX (its `gameinfo.gi` under MIT, its mods linked on deadlockconfig.com), community configs from GitHub (OptimizationLock by Sqooky and others, OptiLock by dacooder, GPL-3.0) with every setting shown, the site's own Deadlock Max FPS (gun fix) config, and configs hosted on GameBanana, which link to their page because their authors have not published a licence for copying them.

### Where do the FPS numbers come from?

From CompLock's own benchmarks: jcStani and HoppCX measured each of their rows on one PC against the game without it, and the pack's estimate multiplies the rows that are on the way CompLock's Pack Builder does. Rows from the community configs have no measurement, so they show no number. Your PC will differ.

### Do I need Sigil for this?

No. The files work on their own. Sigil applies the community configs from its Performance page with one press, keeps your edits, puts the config back after a game update and turns it off again. A `gameinfo.gi` patched here carries Sigil's markers, so Sigil recognises it and removes it cleanly.

### Is the unlocked field of view allowed?

The game's own slider stops at 90. The pack writes a wider value to `gameinfo.gi`, as OptiLock's configs do with 100; Advanced can also use Valve's camera override settings in `autoexec.cfg`. Neither is checked against matchmaking rules.

### Can it set up a server?

Server mode writes a `server.cfg` and the start line for a Deadworks server on Windows or with Docker, with remote console off or a strong random password. Sigil's Host tab sets up and runs the server for you.

## Credits and licences

CompLock is by jcStani and HoppCX ([deadlockconfig.com](https://deadlockconfig.com), [Ko-fi](https://ko-fi.com/deadlockconfig)); its `gameinfo.gi` and row texts come from jcStani's Complock-App repository under the MIT licence, its numbers from its benchmarks, and its mods stay on its site. OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.
