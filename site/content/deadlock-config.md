---
slug: deadlock-config
title: Deadlock config builder: FPS config, crosshair, binds and FOV | Sigil
description: Build a Deadlock FPS config, crosshair, binds, FOV and HUD settings in your browser. Start from a community config, patch your own gameinfo.gi and video.txt; nothing is uploaded.
h1: Deadlock config builder
nav: Config builder
line: FPS configs, crosshair, binds and FOV in your browser
group: Tools
related: performance, crosshair, autoexec
kind: tool
published: 2026-12-10
updated: 2026-12-15
---
A free Deadlock config generator in your browser: start from a community FPS config, add a crosshair, binds and FOV, and patch your own gameinfo.gi. Nothing is uploaded.

## How it works

1. Pick a community FPS config by how much of the game's look it trades, and change any setting it writes.
2. Add a crosshair, binds, field of view and HUD settings. Each step is optional.
3. Choose your own `gameinfo.gi`. The page patches it in your browser and gives the original back as a backup, with every file of the build in one zip.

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

Community configs from GitHub (OptimizationLock by Sqooky and others, OptiLock by dacooder, GPL-3.0) with every setting shown, the site's own Deadlock Max FPS (gun fix) config, and configs hosted on GameBanana, which link to their page because their authors have not published a licence for copying them.

### Do I need Sigil for this?

No. The files work on their own. Sigil applies the same configs from its Performance page with one press, keeps your edits, puts the config back after a game update and turns it off again. A `gameinfo.gi` patched here carries Sigil's markers, so Sigil recognises it, offers updates for it and removes it cleanly.

### Is the unlocked field of view allowed?

The game's own slider stops at 90. Going wider uses Valve's camera override settings, which the game reads from `autoexec.cfg`. That is not checked against matchmaking rules.

### Can it set up a server?

Server mode writes a `server.cfg` and the start line for a Deadworks server on Windows or with Docker, with remote console off or a strong random password. Sigil's Host tab sets up and runs the server for you.

## Credits and licences

OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.
