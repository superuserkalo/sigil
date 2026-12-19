# Sigil vs Shiv

> Sigil and Shiv compared: two native Rust Deadlock mod managers. What both do, where they differ (locker, stats, CLI, macOS), and who should pick which.

Shiv and Sigil are both native Rust apps that started in November 2026, and both stay light. Shiv leans toward Linux and the command line; Sigil adds a hero locker, match stats and server regions.

Written by Sigil's developer. Facts about Shiv come from its own site, docs and GitHub, linked under [Sources](#sources), checked on 2026-12-19. All five managers are on [Deadlock mod managers compared](https://sigilmods.app/deadlock-mod-managers).

## What both do

- Browse GameBanana and install mods from the app.
- Change the load order and show mods that change the same files.
- Save profiles and share them as a code.
- Launch the game without mods.
- Edit your crosshair, autoexec and launch options, and apply performance presets.
- Run on Windows and Linux, free and open source.

## Where they differ

| | Sigil | Shiv |
| --- | --- | --- |
| Platforms | Windows, Linux | Linux, Windows; macOS experimental |
| Licence | MIT | GPL-3.0 |
| Linux packages | AppImage | AppImage, Flatpak, Nix flake |
| Command line | Yes (`Sigil cli`) | Yes, a full CLI |
| Skins per hero (locker) | Yes | No |
| Match stats, server regions | Yes | No |
| gameinfo.gi after an update | Detects the reset, fixes it in one press | Not confirmed |
| Languages | English | 8 |
| Memory (our test) | About 30 MB idle, 50 MB browsing | About 70 MB |
| Latest release | 0.1.57, 2026-12-18 | 0.32.2, 2026-12-15 |
| Community | 0 GitHub stars | 12 GitHub stars |

Memory: Sigil about 30 MB idle and about 50 MB while browsing, Shiv about 70 MB; measured by us on one Windows 11 PC, Sigil 0.1.57, December 2026; your numbers will differ. Shiv's own Linux test in December 2026 put Shiv 0.28.0 at about 156 MB after 60 seconds in the background (PSS, [its comparison page](https://github.com/baxter-society/shiv/blob/main/docs/comparison.md)).

## Pick Shiv if

- You play on Linux and want a Flatpak or Nix package. Shiv says it is best tested on Linux.
- You want to manage mods from the command line or scripts.
- You want an experimental Mac build, or the app in another language.
- You use CompLock: Shiv has it built in.

## Pick Sigil if

- You want a locker to pick and shuffle skins per hero.
- You want your rank, matches and builds in the same app, and a way to pick server regions.
- You want Sigil's banner and one-press fix when a game update resets gameinfo.gi.
- You want performance configs shown as a diff of every changed line.

## Moving between them

Close one before you start the other. Sigil lists every mod already in the addons folder, however it got there.

## Sources

Checked on 2026-12-19: Shiv's [website](https://baxter-society.github.io/shiv/), [GitHub README](https://github.com/baxter-society/shiv), [releases](https://github.com/baxter-society/shiv/releases), [features](https://github.com/baxter-society/shiv/blob/main/docs/features.md) and [comparison](https://github.com/baxter-society/shiv/blob/main/docs/comparison.md). Sigil: [player guide](https://github.com/superuserkalo/sigil/blob/main/docs/user-guide.md) and [releases](https://github.com/superuserkalo/sigil/releases).

## Questions

### Are Sigil and Shiv the same app?

No. They are separate projects by different people. Both are written in Rust and draw their window with the same UI library, Rune.

### Is Shiv free?

Shiv is open source under GPL-3.0 and its downloads on GitHub cost nothing. Sigil is free under MIT.

### Which uses less memory?

In our test on one Windows 11 PC with Sigil 0.1.57, Sigil used about 30 MB idle and about 50 MB while browsing, and Shiv about 70 MB. Your numbers will differ with your PC and your mods.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Mod managers compared](https://sigilmods.app/deadlock-mod-managers): Sigil, DMM, Grimoire, Shiv and Frogtech side by side
- [Sigil vs Frogtech](https://sigilmods.app/sigil-vs-frogtech-mod-loader): Hands-off on Windows, or more control on Windows and Linux
- [Stats](https://sigilmods.app/stats): Rank, heroes, matches and items

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
