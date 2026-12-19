# Sigil vs Grimoire

> Sigil and Grimoire compared: two free MIT Deadlock mod managers. What both do, where they differ, and who should pick which, from platforms to skins and gameinfo.gi.

Grimoire is a mature Deadlock mod manager with strong skin tools and a Mac build. Sigil is a newer, lighter app for Windows and Linux. Both are free and MIT licensed.

Written by Sigil's developer. Sigil studied Grimoire and credits its MIT code where it ports from it (see [About](https://sigilmods.app/about)). Facts about Grimoire come from its own site, docs and GitHub, linked under [Sources](#sources), checked on 2026-12-19. All five managers are on [Deadlock mod managers compared](https://sigilmods.app/deadlock-mod-managers).

## What both do

- Browse GameBanana and install mods from the app.
- Change the load order and show mods that change the same files.
- Save profiles and share them as a code.
- Pick a skin per hero in a locker, and launch modded or vanilla.
- Offer a fix when gameinfo.gi stops loading mods.
- Edit your crosshair and autoexec, apply performance presets and show match stats.

## Where they differ

| | Sigil | Grimoire |
| --- | --- | --- |
| Platforms | Windows, Linux | Windows, Linux; macOS on Apple Silicon, experimental |
| Built with | Rust | Electron |
| 1-Click button on GameBanana | Not yet | Yes |
| Skin tools | Locker per hero | Locker per hero, 3D preview, ability effect recolor |
| Crosshair | Editor and a community library | Editor, experimental |
| Windows installer | Not code signed yet | Signed |
| Docs | Player guide on GitHub | Docs site |
| Memory (our test) | About 30 MB idle, 50 MB browsing | Not measured by us |
| Latest release | 0.1.57, 2026-12-18 | 1.36.0, 2026-12-14 |
| Community | New, 0 GitHub stars | 126 GitHub stars, 340k+ downloads (its site) |

Memory: Sigil about 30 MB idle and about 50 MB while browsing; measured by us on one Windows 11 PC, Sigil 0.1.57, December 2026; your numbers will differ. Shiv's own Linux test in December 2026 put Grimoire 1.35.1 at about 594 MB after 60 seconds in the background (PSS, [Shiv's comparison page](https://github.com/baxter-society/shiv/blob/main/docs/comparison.md)).

## Pick Grimoire if

- You play on a Mac through CrossOver and want an Apple Silicon build.
- Skins matter most: 3D previews and recolored ability effects.
- You want signed Windows builds, a docs site and a longer track record (77 releases).
- You install from GameBanana's 1-Click button.

## Pick Sigil if

- You want a light native app with no browser engine inside.
- You want the load order to show each slot and which mod wins an overlap.
- You want performance configs shown as a diff of every changed line, with the stock values back when you turn one off.
- You want a crosshair library other players published, and match stats in the same app.

Sigil is new: its first release was on 2026-11-17, it has no Mac build, and GameBanana does not show a Sigil button yet.

## Moving between them

Close one before you start the other. Sigil lists every mod already in the addons folder, including ones Grimoire installed.

## Sources

Checked on 2026-12-19: Grimoire's [website](https://grimoiremods.com), [GitHub README](https://github.com/Slush97/grimoire), [releases](https://github.com/Slush97/grimoire/releases), [docs](https://grimoiremods.com/docs), [troubleshooting](https://grimoiremods.com/docs/troubleshooting) and [GameBanana page](https://gamebanana.com/tools/22583). Sigil: [player guide](https://github.com/superuserkalo/sigil/blob/main/docs/user-guide.md) and [releases](https://github.com/superuserkalo/sigil/releases).

## Questions

### Is Sigil based on Grimoire?

No, it is a separate app in Rust. Sigil studied how Grimoire works and ports some of its MIT code, which it credits on the About page.

### Does Grimoire fix gameinfo.gi after updates?

It shows a Fix now banner when it finds a problem, and has a Fix Configuration action. Sigil also detects the reset and fixes it in one press.

### Can I keep the mods I installed with Grimoire?

Yes. Sigil reads the addons folder as it is, so those mods show up in Installed. Close Grimoire first.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Mod managers compared](https://sigilmods.app/deadlock-mod-managers): Sigil, DMM, Grimoire, Shiv and Frogtech side by side
- [Sigil vs DMM](https://sigilmods.app/sigil-vs-deadlock-mod-manager): The largest community and Sigil, side by side
- [Locker](https://sigilmods.app/locker): Skins per hero, equip and shuffle

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
