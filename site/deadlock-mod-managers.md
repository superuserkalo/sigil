# Deadlock mod managers compared

> Which Deadlock mod manager should you use? Sigil, Deadlock Mod Manager, Grimoire, Shiv and Frogtech Mod Loader side by side: platforms, licence, features and when each is the better pick.

Five free, open-source mod managers for Deadlock, side by side. All of them install GameBanana mods and keep a load order; they differ in platforms, extras and how big their community is.

This page is written by Sigil's developer. Every fact about the other four comes from their own website, docs or GitHub, linked under [Sources](#sources), and was checked on 2026-12-19. Where we could not confirm a feature, the table says "Not confirmed". If something is wrong, [open an issue](https://github.com/superuserkalo/sigil/issues) and we will fix it.

## At a glance

| | Sigil | Deadlock Mod Manager | Grimoire | Shiv | Frogtech Mod Loader |
| --- | --- | --- | --- | --- | --- |
| Platforms | Windows, Linux | Windows, Linux (macOS in nightly builds only) | Windows, Linux; macOS on Apple Silicon, experimental | Linux, Windows; macOS experimental | Windows 10 and 11 |
| Price and licence | Free, MIT | Free, GPL-3.0 | Free, MIT | GPL-3.0, free download on GitHub | Free, MIT |
| Open source | Yes | Yes | Yes | Yes | Yes |
| Built with | Rust | Tauri with Chromium | Electron | Rust | Go with WebView2 |
| Browse GameBanana in the app | Yes | Yes | Yes | Yes | Yes |
| 1-Click button on GameBanana | Not yet | Yes, plus install from your phone | Yes | Not confirmed | Not confirmed (own `frogmod://` links) |
| Load order | Yes | Yes | Yes | Yes | Yes |
| Profiles | Yes, share as a code | Yes, share by ID | Yes, share as a code | Yes, share as a code | Not confirmed |
| Skins per hero (locker) | Yes | Yes | Yes, with 3D preview | No | Not confirmed |
| Overlap or conflict view | Yes | Yes | Yes | Yes | Not confirmed |
| gameinfo.gi after a game update | Detects the reset, fixes it in one press | Sets it at each modded or vanilla launch | Offers Fix when it finds a problem | Not confirmed | Fixes it by itself |
| Mod updates | Checks, you press Update all | Checks, batch update | Marks outdated mods | Checks in place | Installs them by itself |
| Crosshair editor | Yes, with a community library | Yes | Yes, experimental | Yes | Not confirmed |
| Autoexec editor | Yes | Yes | Yes | Yes | Not confirmed |
| Config or performance presets | Yes | Yes, experimental | Yes | Yes | Installs config mods |
| Match stats | Yes | Yes | Yes, experimental | No | Not confirmed |
| Memory (our test) | About 30 MB idle, 50 MB browsing | Not measured by us | Not measured by us | About 70 MB | Not measured by us |
| Latest release | 0.1.57, 2026-12-18 | 2.3.0, 2026-11-01 | 1.36.0, 2026-12-14 | 0.32.2, 2026-12-15 | 0.11.0, 2026-11-19 |
| GitHub stars | 0 | 688 | 126 | 12 | 0 |

- Memory: Sigil about 30 MB idle and about 50 MB while browsing, Shiv about 70 MB; measured by us on one Windows 11 PC, Sigil 0.1.57, December 2026; your numbers will differ.
- Shiv's own test, on Linux in December 2026 ([its comparison page](https://github.com/baxter-society/shiv/blob/main/docs/comparison.md)): after 60 seconds in the background, Shiv 0.28.0 used about 156 MB, Deadlock Mod Manager 2.4.0 about 752 MB and Grimoire 1.35.1 about 594 MB (PSS). A different system and method from ours, so compare within one test, not across both.
- Deadlock Mod Manager's nightly 2.4.0 builds came out on 2026-12-18.
- Deadlock itself runs on Windows, and on Linux through Proton. It has no macOS version, so a macOS build of a manager needs a way to run the game, such as CrossOver.

## When each is the better pick

### Deadlock Mod Manager

Pick it if you want the largest community. It has the most GitHub stars of the five, its site reports over 2.7 million downloads, and it has a docs site, a Discord and 18 languages. GameBanana shows its 1-Click button on mod pages, and you can send installs from your phone. It also has a skin editor (Mod Foundry), plugins and a server browser.

### Grimoire

Pick it for cosmetics or a Mac. Its Locker previews skins in 3D, it can recolor ability effects, and it ships an experimental Apple Silicon build. It has the most releases of the five (77), signed Windows builds, a docs site and a GameBanana tool page.

### Shiv

Pick it for Linux or the command line. It is a native Rust app, best tested on Linux, with Flatpak, AppImage and a Nix flake, and a full CLI. It has profiles, conflicts, a crosshair editor and presets, but no hero locker and no match stats.

### Frogtech Mod Loader

Pick it if you want a small Windows app that runs by itself. It turns mods back on after a game update and installs mod updates on its own while the game is closed. It also alerts you when a match is found, and modders can publish their own mod repositories for it.

### Sigil

Pick it for a light Windows or Linux app that shows what your mods do. Load order shows each mod's slot and which one wins when two change the same file. It also has a Locker, a crosshair editor with a community library, performance configs with a diff of every changed line, match stats and server regions. Nothing about you leaves your PC without your yes, and there is no account.

Where Sigil is weaker: it is new (first release 2026-11-17) with a small community, it has no macOS build, GameBanana does not show a Sigil 1-Click button yet, the Windows installer is not code signed yet, and it is English only.

## Only run one manager at a time

Each manager renumbers files in `citadel/addons` and edits `gameinfo.gi`. Two running at once can undo each other's changes. Pick one, close the others, and let it read the folder. Sigil lists every mod already in the addons folder, however it got there.

## Sources

Checked on 2026-12-19.

- Deadlock Mod Manager: [website](https://deadlockmods.app), [downloads](https://deadlockmods.app/download), [GitHub README](https://github.com/deadlock-mod-manager/deadlock-mod-manager), [releases](https://github.com/deadlock-mod-manager/deadlock-mod-manager/releases), [features](https://docs.deadlockmods.app/using-mod-manager/features), [1-Click and remote install](https://docs.deadlockmods.app/using-mod-manager/remote-install), [getting started (gameinfo.gi)](https://docs.deadlockmods.app/using-mod-manager/getting-started).
- Grimoire: [website](https://grimoiremods.com), [GitHub README](https://github.com/Slush97/grimoire), [releases](https://github.com/Slush97/grimoire/releases), [docs](https://grimoiremods.com/docs), [troubleshooting (gameinfo.gi)](https://grimoiremods.com/docs/troubleshooting), [GameBanana](https://gamebanana.com/tools/22583).
- Shiv: [website](https://baxter-society.github.io/shiv/), [GitHub README](https://github.com/baxter-society/shiv), [releases](https://github.com/baxter-society/shiv/releases), [features](https://github.com/baxter-society/shiv/blob/main/docs/features.md), [comparison](https://github.com/baxter-society/shiv/blob/main/docs/comparison.md).
- Frogtech Mod Loader: [website](https://mods.frogtech.dev/mod-loader), [GitHub README](https://github.com/fr0gtech/frogtech-mod-loader), [releases](https://github.com/fr0gtech/frogtech-mod-loader/releases).
- Sigil: [player guide](https://github.com/superuserkalo/sigil/blob/main/docs/user-guide.md), [releases](https://github.com/superuserkalo/sigil/releases).
- Star counts are from GitHub on 2026-12-19.

## Questions

### What is the best Deadlock mod manager?

It depends on what you need. Deadlock Mod Manager has the largest community and many extras, Grimoire adds 3D skin previews and a Mac build, Shiv suits Linux and the command line, Frogtech Mod Loader runs by itself on Windows, and Sigil is a light Windows and Linux app focused on load order, overlaps and keeping mods working after updates.

### Which Deadlock mod managers work on a Mac?

Grimoire and Shiv offer experimental Apple Silicon builds, and Deadlock Mod Manager has one in its nightly builds only. Sigil and Frogtech Mod Loader have none. Deadlock has no macOS version, so you also need a way to run the game, such as CrossOver.

### Are they all free?

Yes. All five are open source: Sigil, Grimoire and Frogtech Mod Loader under MIT, Deadlock Mod Manager and Shiv under GPL-3.0.

### Can I switch from another manager to Sigil?

Yes. Close the other manager first. Sigil's Installed page lists every mod in the addons folder, and the gameinfo.gi fix keeps search paths another tool added.

### Can I use two mod managers at once?

Do not run them at the same time. Each one renumbers mod files and edits gameinfo.gi, so two at once can undo each other's work.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Sigil vs DMM](https://sigilmods.app/sigil-vs-deadlock-mod-manager): The largest community and Sigil, side by side
- [Sigil vs Grimoire](https://sigilmods.app/sigil-vs-grimoire): Two MIT managers: skins and Mac, or light and Linux
- [How to install Deadlock mods](https://sigilmods.app/how-to-install-deadlock-mods): The addons folder, VPK names and gameinfo.gi

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
