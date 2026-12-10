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
---
Start from a community FPS config, change any setting, draw your crosshair, add binds and set your field of view, then take the files. Everything runs in your browser; the files you pick never leave your PC.

## How it works

1. Pick a starting config on Performance. Each one shows its author, licence, version and what it cuts: draw distance, model detail, textures and colour.
2. Change any setting. The stock value sits beside the config's, and Valve's own description is on every setting.
3. Choose your `gameinfo.gi` (and `video.txt` if the config has video settings). The page patches your own copy exactly as Sigil would and gives the original back as a backup.
4. Draw your crosshair with the same geometry the game uses. It goes into `autoexec.cfg`, in the block Sigil's Crosshair page reads.
5. Bind keys to console actions: quick buy, the comms wheel, hiding the HUD, or one setting such as a frame cap. Ability and movement keys stay in the game's own Keybinds menu.
6. Set field of view, mouse, frame cap and audio, and build your Steam launch options. The game's own FOV slider stops at 90; unlocking the camera goes wider, which is not checked against matchmaking rules.
7. Choose HUD, damage number and minimap settings. Moving HUD parts takes a mod; the HUD tab lists the most downloaded HUD mods with Install with Sigil.
8. Hosting a server for friends? The Server tab writes a server.cfg and the way to start a Deadworks server on Windows or with Docker, with remote console off or a strong random password.
9. Copy the share link to send the whole build to a friend.

## Where the files go

- `gameinfo.gi`: `steamapps/common/Deadlock/game/citadel/gameinfo.gi`. A game update or Steam's file check puts Valve's copy back, so apply it again after an update (Sigil does that by itself).
- `video.txt`: `Steam/userdata/<your id>/1422450/local/cfg/video.txt`, or `game/citadel/cfg/video.txt` when that one does not exist. The game rewrites it when you change a graphics setting in game.
- `autoexec.cfg`: `game/citadel/cfg/autoexec.cfg`. The game reads it when it starts.
- Launch options: Steam, Deadlock, Properties, Launch Options.
- `server.cfg`: in the Deadworks server's `game/citadel/cfg/` folder, or `./configs/` beside Docker's compose.yaml.

## Apply it with Sigil instead

Sigil applies the same configs from its Performance page, keeps your edits as overrides, puts the config back after a game update and turns it off with one press. A `gameinfo.gi` patched here carries Sigil's own markers, so Sigil recognises it, offers updates for it and removes it cleanly.

## Questions

### Is this safe for my account?

The configs only change settings the game reads from its own files. Nothing here injects into the game or changes how it plays. Server settings and cheat-protected values are left out.

### Why patch my own gameinfo.gi instead of downloading one?

Your file holds the search paths that make mods load and whatever the last game update changed. The page changes only the lines a config sets and leaves everything else as it was.

### Which configs are here?

Community configs from GitHub (OptimizationLock by Sqooky and others, OptiLock by dacooder, GPL-3.0) with every setting shown, the site's own Deadlock Max FPS (gun fix) config, and configs hosted on GameBanana, which link to their page because their authors have not published a licence for copying them.

## Credits and licences

OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.
