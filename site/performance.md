# Deadlock performance configs for more FPS

> Apply community Deadlock performance configs to gameinfo.gi from Sigil, keep your own overrides, and put the stock values back when you turn a config off.

Community configs change engine settings in `gameinfo.gi` to trade looks for frames. Sigil's Performance page applies one for you and takes it off again cleanly.

## Starter configs

Four starter configs from the browser builder ([Try it in your browser](https://sigilmods.app/deadlock-config)):

| Level | Config | Trades | Settings | Licence | Updated |
| --- | --- | --- | ---: | --- | --- |
| Light | [Piggy's config](https://sigilmods.app/deadlock-config#config~eyJrIjp7ImIiOiJwaWdneSJ9fQ) by Piggy | Keeps draw distance, model detail, textures and colour. | 166 | GPL-3.0 | 5 Oct 2026 |
| Balanced | [OptiLock FPS](https://sigilmods.app/deadlock-config#config~eyJrIjp7ImIiOiJvcHRpbG9jay1mcHMifX0) by dacooder | Lowers draw distance, model detail and textures. Keeps colour. | 448 | GPL-3.0 | 1 Nov 2026 |
| Max FPS | [Sqooky's config](https://sigilmods.app/deadlock-config#config~eyJrIjp7ImIiOiJzcW9va3kifX0) by Sqooky | Cuts draw distance. Lowers model detail and textures. Keeps colour. | 382 | GPL-3.0 | 30 Nov 2026 |
| Potato | [Deadlock Max FPS (gun fix)](https://sigilmods.app/deadlock-config#config~eyJrIjp7ImIiOiJkZWFkbG9jay1tYXgtZnBzIn19) by superuserkalo | Cuts draw distance, model detail and colour. Lowers textures. | 398 | No licence stated | 1 Dec 2026 |

![The Performance page with OptiLock FPS on, a scale from Light to Potato, and community configs grouped by how much they change.](https://sigilmods.app/img/performance-v2.webp)

## Choosing a config

Configs from GitHub and GameBanana sit in one list, grouped by what they do to the picture:

- **Light**: a small gain; the game looks almost the same.
- **Balanced** and **Max FPS**: the steps in between.
- **Potato**: for low-end PCs; expect the game to look rough.

The group comes from the config's own values for draw distance, model detail, textures and colour, and each row says which of them it cuts, lowers or keeps.

Apply writes `gameinfo.gi` and the config's video settings, as Deadlock Mod Manager does, and reads the file back. The applied config's page shows the change as a diff of both files, and Compare shows two configs side by side. Update appears only when a newer file of the applied config exists.

## Your changes stay yours

Your own edits and the author's optional switches are kept as separate overrides, so a new version of a config does not wipe them. Turning a config off puts the stock values back in both files. You can also restore from a backup.

A game update or Steam's file check resets `gameinfo.gi`, and the config with it. Sigil puts the config back when the page opens, when its window comes back and before a launch from Sigil.

## More sources

Add presets from a public GitHub repository: Sigil reads it at a fixed commit and keeps a copy, so a preset never changes under you. Choose a gameinfo file, a video settings file or both. GameBanana configs get a file review before anything is written. You can hide the built-in presets.

## The convar editor

The editor searches the game's console variables, edits values and keeps a history per config. Video settings can be adopted from the game, forgotten or restored. A settings file that arrives inside a mod is shown in a review with what it would change, and nothing is copied into the game until you apply it. Import and export move a config as a file or as text.

## Benchmark

Benchmark is an early feature. It runs the same replay section in the game and measures average FPS, 1% and 0.1% lows and frame times, against vanilla or another run. It has been tested on recorded data only, not yet with a real game, so treat its results as a preview.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Config builder](https://sigilmods.app/deadlock-config): FPS configs, crosshair, binds and FOV in your browser
- [Launching](https://sigilmods.app/launch): Modded or vanilla, with checks first
- [Autoexec](https://sigilmods.app/autoexec): autoexec.cfg, commands and launch options

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
