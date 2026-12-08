# Deadlock performance configs for more FPS

> Apply community Deadlock performance configs to gameinfo.gi from Sigil, keep your own overrides, and put the stock values back when you turn a config off.

Many players run community configs that change engine settings in `gameinfo.gi` to trade looks for frames. Sigil's Performance page applies them for you and takes them off again cleanly.

![The Performance page with OptiLock FPS on, a scale from Light to Potato, and community configs grouped by how much they change.](https://sigilmods.app/img/performance-v2.webp)

## Choosing a config

Configs from GitHub and GameBanana sit in one list, grouped by what they do to the picture, from Light (a small gain, the game looks almost the same) through Balanced and Max FPS to Potato (for low-end PCs, expect the game to look rough). The group comes from the config's own values for draw distance, model detail, textures and colour, and each row says which of them it cuts, lowers or keeps. Apply writes `gameinfo.gi` and the config's video settings, as Deadlock Mod Manager does, and reads the file back. The applied config's page shows what changed as a diff of both files, and Compare shows two configs side by side the same way. Update appears only when a newer file of the applied config is available.

## Your changes stay yours

Your own edits and the author's optional switches are kept as separate overrides, so a new version of a config does not wipe what you changed. Turning a config off puts the stock values back in both files, and you can restore from a backup as well.

## More sources

You can add presets from a public GitHub repository. Sigil reads the repository at a fixed commit and keeps a copy, so a preset never changes under you, and lets you choose a gameinfo file, a video settings file or both. GameBanana configs are available too, with a file review before anything is written. Hide the built-in presets if you only want your own.

## The convar editor

The editor searches the game's console variables, edits values and keeps a history per config. Video settings can be adopted from the game, forgotten or restored. Settings files that arrive inside a mod are shown in a review with what each would change, and nothing is copied into the game until you apply it. Import and export move a config as a file or as text.

## Benchmark

Performance, Benchmark is an early feature that runs the same replay section in the game and measures how it draws: average FPS, 1% and 0.1% lows and frame times, compared against vanilla or another run. It has been tested on recorded data so far, not yet with a real game, so treat its results as a preview.

A game update or Steam's file check resets `gameinfo.gi`, which also removes a config's changes. Sigil puts the config back by itself when the page opens, when its window comes back and before a launch from Sigil.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Launching](https://sigilmods.app/launch): Modded or vanilla, with checks first
- [Autoexec](https://sigilmods.app/autoexec): autoexec.cfg, commands and launch options
- [Stats](https://sigilmods.app/stats): Rank, heroes, matches and items

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
