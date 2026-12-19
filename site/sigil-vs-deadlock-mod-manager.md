# Sigil vs Deadlock Mod Manager

> Sigil and Deadlock Mod Manager (DMM) compared: what both do, where they differ, and who should pick which. Platforms, licence, 1-Click install, gameinfo.gi and more.

Deadlock Mod Manager (DMM) has the largest community of the Deadlock mod managers, and many extras. Sigil is a smaller, newer app that runs light and keeps load order and updates in view.

Written by Sigil's developer. Facts about DMM come from its own site, docs and GitHub, linked under [Sources](#sources), checked on 2026-12-19. All five managers are on [Deadlock mod managers compared](https://sigilmods.app/deadlock-mod-managers).

## What both do

- Browse GameBanana and install mods from the app.
- Change the load order, and show when two mods change the same file.
- Save profiles and share them with friends.
- Pick a skin per hero, launch modded or vanilla, and handle gameinfo.gi.
- Edit your crosshair and autoexec, apply performance configs and show match stats.
- Both are free and open source.

## Where they differ

| | Sigil | Deadlock Mod Manager |
| --- | --- | --- |
| Platforms | Windows, Linux | Windows, Linux; macOS in nightly builds only |
| Licence | MIT | GPL-3.0 |
| Built with | Rust | Tauri with Chromium |
| 1-Click button on GameBanana | Not yet | Yes, plus install from your phone |
| gameinfo.gi after an update | Detects the reset, fixes it in one press | Sets it at each modded or vanilla launch |
| Sharing profiles | A code you paste | A profile ID |
| Languages | English | 18 |
| Extras | Crosshair community library, config diffs | Skin editor, plugins and themes |
| Memory (our test) | About 30 MB idle, 50 MB browsing | Not measured by us |
| Latest release | 0.1.57, 2026-12-18 | 2.3.0, 2026-11-01 (nightly 2026-12-18) |
| Community | New, 0 GitHub stars | 688 GitHub stars, 2.7M+ downloads (its site) |

Memory: Sigil about 30 MB idle and about 50 MB while browsing; measured by us on one Windows 11 PC, Sigil 0.1.57, December 2026; your numbers will differ. Shiv's own Linux test in December 2026 put Deadlock Mod Manager 2.4.0 at about 752 MB after 60 seconds in the background (PSS, [Shiv's comparison page](https://github.com/baxter-society/shiv/blob/main/docs/comparison.md)).

## Pick Deadlock Mod Manager if

- You want the manager with the most users, guides and help in its Discord.
- You install from GameBanana's 1-Click button, or want to queue installs from your phone.
- You want the app in a language other than English.
- You want its skin editor (Mod Foundry) or plugins.

## Pick Sigil if

- You want a light native app: Sigil is one Rust program with no browser engine inside.
- You want to see each mod's slot and which mod wins when two change the same file.
- You want every line a performance config changes shown as a diff, and the stock values back when you turn it off.
- You want nothing about you to leave your PC without your yes, and no account.

Sigil is new: its first release was on 2026-11-17, its Windows installer is not code signed yet, and GameBanana does not show a Sigil button yet.

## Moving between them

Close one before you start the other. Sigil lists every mod already in the addons folder, including ones DMM installed, and its gameinfo.gi fix keeps search paths another tool added.

## Sources

Checked on 2026-12-19: Deadlock Mod Manager's [website](https://deadlockmods.app), [downloads](https://deadlockmods.app/download), [GitHub README](https://github.com/deadlock-mod-manager/deadlock-mod-manager), [releases](https://github.com/deadlock-mod-manager/deadlock-mod-manager/releases), [features](https://docs.deadlockmods.app/using-mod-manager/features), [1-Click and remote install](https://docs.deadlockmods.app/using-mod-manager/remote-install) and [getting started](https://docs.deadlockmods.app/using-mod-manager/getting-started). Sigil: [player guide](https://github.com/superuserkalo/sigil/blob/main/docs/user-guide.md) and [releases](https://github.com/superuserkalo/sigil/releases).

## Questions

### Is Sigil a fork of Deadlock Mod Manager?

No. Sigil is a separate app written in Rust. It uses no Deadlock Mod Manager code.

### Does Deadlock Mod Manager work on a Mac?

Its download page offers Windows and Linux only. An Apple Silicon build exists in its nightly releases. Sigil has no Mac build.

### Can I keep the mods I installed with DMM?

Yes. Sigil reads the addons folder as it is, so mods DMM installed show up in Installed. Close DMM first.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Mod managers compared](https://sigilmods.app/deadlock-mod-managers): Sigil, DMM, Grimoire, Shiv and Frogtech side by side
- [Sigil vs Grimoire](https://sigilmods.app/sigil-vs-grimoire): Two MIT managers: skins and Mac, or light and Linux
- [Installed mods](https://sigilmods.app/installed): On and off, load order and overlaps

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
