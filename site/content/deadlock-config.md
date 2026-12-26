---
slug: deadlock-config
title: Deadlock config builder: FPS config, crosshair, binds and FOV | Sigil
description: Build a Deadlock FPS config in your browser from CompLock and the community configs, with FOV, crosshair, binds and HUD settings. One zip installs it, mods included.
h1: Deadlock config builder
nav: Config builder
line: FPS configs, crosshair, binds and FOV in your browser
group: Tools
related: performance, crosshair, autoexec
kind: tool
published: 2026-12-10
updated: 2026-12-25
---
A free Deadlock config generator in your browser: start from CompLock or a community FPS config, change what it turns down, set your field of view, crosshair and binds, and install it all from one zip.

## How it works

1. Config: CompLock's `gameinfo.gi` or a community config, with its measured or estimated FPS gain.
2. Performance: draw distance, model detail, textures, shadows, effects and CompLock's own rows.
3. Crosshair, Binds, Settings and HUD: your crosshair, keys, field of view, mouse, audio, launch options and HUD settings.
4. Pick the parts: Performance, Crosshair, Binds, Settings and HUD each have a switch. Off keeps what you have in the game.
5. Files: one zip. Extract it and run `Install.bat` (Windows) or `install.sh` (Linux).

## What the zip installs

- `gameinfo.gi` in `steamapps/common/Deadlock/game/citadel/`: Deadlock's current file with your settings in it.
- CompLock's mods in `game/citadel/addons/`: HUD++, Particle Pruning, Sound stack update cap, Low detail map, Brighter lighting, Cloth simulation off and HP Bars, whichever you turned on. They are downloaded from deadlockconfig.com and go into free mod slots.
- `autoexec.cfg` in `game/citadel/cfg/`: your crosshair, binds and settings, added to what you have.
- `video.txt`: the config's video settings, set in your own file.
- Launch options: copied, to paste in Steam, Deadlock, Properties.

`Uninstall.bat` or `./install.sh --uninstall` puts your files back.

## Questions

### Where do the FPS numbers come from?

From CompLock's benchmarks by jcStani and HoppCX. CompLock's own config shows its measured gain. A number marked est. counts the CompLock settings a config shares and its measured rows that are on.

### Is this safe for my account?

The configs only change settings the game reads from its own files. Server settings and cheat-protected values are left out.

### Do I need Sigil?

No. The zip works on its own. Sigil applies CompLock and the community configs with one press and puts them back after a game update.

### What do I do after a Deadlock update?

Open your build's link and download it again. Deadlock's update puts Valve's `gameinfo.gi` back.

### When do I choose my own gameinfo.gi?

When you changed it by hand and want to keep that. The build then goes into your file.

## Credits and licences

CompLock is by jcStani and HoppCX ([deadlockconfig.com](https://deadlockconfig.com), [Ko-fi](https://ko-fi.com/deadlockconfig)); its `gameinfo.gi` and row texts are MIT. OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Configs hosted on GameBanana link to their page. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.
