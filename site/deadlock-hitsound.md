# Deadlock hitsound builder

> Make a custom hit sound for Deadlock in your browser. Drop your own sounds for hits, headshots and kills and download a ready mod VPK. Nothing is uploaded.

Swap Deadlock's hit, headshot and kill sounds for your own. Drop a sound, hear it, download a mod. Your files never leave your browser.

## How it works

1. Drop a WAV, MP3, OGG or FLAC on each sound you want to replace. Leave the others empty and the game keeps its own.
2. Press play to hear the result. Silence at the ends is trimmed and the level is evened out; turn either off under Options.
3. Pick a load order number and download the `pakNN_dir.vpk`.

## Install it

1. Close Deadlock.
2. Put the file in `steamapps/common/Deadlock/game/citadel/addons`. Make the `addons` folder if it is missing.
3. The game loads that folder only when `gameinfo.gi` lists it. A game update resets that file, so check it after every patch: [the gameinfo.gi fix](https://sigilmods.app/deadlock-gameinfo-gi).
4. Start a bot match and hit a trooper.

## Questions

### Which sounds can I change?

Hit (every shot that lands, and damage over time), Headshot, Kill (the hit that kills, and your last hits on troopers) and Immune hit (a hit on a target that takes no damage). The game uses the headshot file when you get headshot too, so that one changes as well.

### Why does the load order number matter?

When two mods replace the same file, the one with the lower number wins. Use a number no other mod in your addons folder has. To beat another hitsound mod, give this one a lower number.

### Is it safe for my account?

The mod only replaces sound files, as every sound mod on GameBanana does. It changes nothing about how the game plays.

### What sound works best?

Short and dry: under half a second for hits and headshots. The game stops the previous hit sound when a new one starts, so a long tail gets cut off on fast weapons.

### What format does the mod use?

Uncompressed 16-bit audio at 44.1 kHz, mono unless you keep stereo. Sounds are converted in your browser, so nothing needs installing.

### Has it been tested in game?

The files are read back by Sigil's own VPK and sound decoders in our tests. A check in a live match on Windows is still on our list; if a sound stays silent, tell us on GitHub.

### Do I need Sigil?

No. Sigil installs the file for you, keeps the load order in view, turns it off and on, and fixes `gameinfo.gi` after updates.

## Sounds on the page

- Hit: Every hit you land. Also damage over time ticks. Replaces `sounds/hit_indicators/damage_send_default_01 to 06`.
- Headshot: A headshot you land. Also plays when you take one. Replaces `sounds/hit_indicators/damage_send_crit_01 to 06`.
- Kill: The hit that kills. Also your last hits on troopers. Replaces `sounds/hit_indicators/damage_send_lethal_01 to 06`.
- Immune hit: A hit on a target that takes no damage. Replaces `sounds/hit_indicators/shield/default`.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [How to install Deadlock mods](https://sigilmods.app/how-to-install-deadlock-mods): The addons folder, VPK names and gameinfo.gi
- [Config builder](https://sigilmods.app/deadlock-config): FPS configs, crosshair, binds and FOV in your browser
- [Installed mods](https://sigilmods.app/installed): On and off, load order and overlaps

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
