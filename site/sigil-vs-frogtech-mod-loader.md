# Sigil vs Frogtech Mod Loader

> Sigil and Frogtech Mod Loader compared: what both do, where they differ (automatic updates, platforms, profiles, locker), and who should pick which.

Frogtech Mod Loader is a small Windows app that keeps mods working without you: it turns them back on after a game update and updates them by itself. Sigil gives you more to see and control, and runs on Linux too. Both are free and open source.

Written by Sigil's developer. Facts about Frogtech Mod Loader come from its own site and GitHub, linked under [Sources](#sources), checked on 2026-12-19. All five managers are on [Deadlock mod managers compared](https://sigilmods.app/deadlock-mod-managers).

## What both do

- Browse GameBanana mods and sounds and install them from the app.
- Change the load order to decide which mod wins.
- Notice when a game update resets gameinfo.gi and turn mods back on.
- Update themselves.
- Both are free and open source: Sigil under GPL-3.0, Frogtech Mod Loader under MIT.

## Where they differ

| | Sigil | Frogtech Mod Loader |
| --- | --- | --- |
| Platforms | Windows, Linux | Windows 10 and 11 |
| Built with | Rust | Go with WebView2 |
| gameinfo.gi after an update | Banner, fixed in one press | Fixed by itself |
| Mod updates | Checks, you press Update all | Installed by itself while the game is closed |
| Profiles | Yes, share as a code | Not confirmed |
| Skins per hero (locker) | Yes | Not confirmed |
| Overlap view | Yes | Not confirmed |
| Crosshair, autoexec, stats | Yes | Not confirmed |
| Mod sources | GameBanana, plus sources you add | GameBanana, Frogtech's mods, modder repositories |
| Memory (our test) | About 30 MB idle, 50 MB browsing | Not measured by us |
| Latest release | 0.1.57, 2026-12-18 | 0.11.0, 2026-11-19 |

Memory: Sigil about 30 MB idle and about 50 MB while browsing; measured by us on one Windows 11 PC, Sigil 0.1.57, December 2026; your numbers will differ.

## Pick Frogtech Mod Loader if

- You want mods to keep working with no clicks after each game update.
- You want mod updates installed for you.
- You want an alert on your PC or phone when a match is found.
- You get mods from a modder's own repository, including paid mods that use a key.

## Pick Sigil if

- You play on Linux.
- You want to see and choose: which mod wins an overlap, which update to install, what a config changes.
- You want profiles, a skin locker, a crosshair editor, an autoexec editor and match stats in the same app.

## Moving between them

Close one before you start the other. Frogtech's own page says it does not work with another manager running on the same game at the same time. Sigil lists every mod already in the addons folder, however it got there.

## Sources

Checked on 2026-12-19: Frogtech Mod Loader's [website](https://mods.frogtech.dev/mod-loader), [GitHub README](https://github.com/fr0gtech/frogtech-mod-loader) and [releases](https://github.com/fr0gtech/frogtech-mod-loader/releases). Sigil: [player guide](https://github.com/superuserkalo/sigil/blob/main/docs/user-guide.md) and [releases](https://github.com/superuserkalo/sigil/releases).

## Questions

### Does Frogtech Mod Loader run on Linux?

Its page lists Windows 10 and 11 only. Sigil has a Linux AppImage.

### Why does the table say "Not confirmed"?

We could not find those features on Frogtech Mod Loader's own pages. They may exist; we only list what its site and GitHub say.

### Can I keep the mods I installed with Frogtech?

Yes. Sigil reads the addons folder as it is, so those mods show up in Installed. Close the loader first.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Mod managers compared](https://sigilmods.app/deadlock-mod-managers): Sigil, DMM, Grimoire, Shiv and Frogtech side by side
- [Sigil vs Shiv](https://sigilmods.app/sigil-vs-shiv): Two native Rust managers, different extras
- [Launching](https://sigilmods.app/launch): Modded or vanilla, with checks first

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
