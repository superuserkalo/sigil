# Sigil: a free, open-source Deadlock mod manager

> Sigil is a free, open-source Deadlock mod manager. It browses and installs mods from GameBanana, searches the catalog on your PC, keeps load order and overlapping mods in view, fixes gameinfo.gi after game updates, and launches the game modded or vanilla. It also has a Locker for skins per hero, a crosshair editor with a community library, profiles you can share, an autoexec editor, performance configs and match stats. Nothing about the player leaves the PC without their yes.

Install Deadlock mods and keep them working. Sigil is a free open-source Deadlock mod manager.

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

Source code: https://github.com/superuserkalo/sigil

## Every line a config changes

Apply a community performance config and read the diff. Turn it off and the stock values come back.

[Performance configs](https://sigilmods.app/performance) | [Build your config in the browser](https://sigilmods.app/deadlock-config)

## Load order you can read

Every mod in the order the game loads it, with its slot number. A mark shows when two mods change the same file, and Overlap tells you which one the game uses.

[Load order and overlaps](https://sigilmods.app/installed)

## GameBanana, by creator

Search GameBanana in Sigil, open a creator to see everything they made, and install from the card.

[Browsing and search](https://sigilmods.app/browse)

## Your last match

Both teams, ranks, builds and the soul lead. Nothing is fetched until you turn Stats on.

[Match stats](https://sigilmods.app/stats)

## Your crosshair at true scale

Edit it over a game scene at 1080p, 1440p or 4K, or start from one another player published.

[Crosshair editor](https://sigilmods.app/crosshair)

## Everything Sigil does

### Mods

- [Browse and search](https://sigilmods.app/browse): Find and install mods from GameBanana
- [Installed mods](https://sigilmods.app/installed): On and off, load order and overlaps
- [Profiles and packs](https://sigilmods.app/profiles): Save a setup, switch, share as a code

### Play

- [Launching](https://sigilmods.app/launch): Modded or vanilla, with checks first
- [Performance](https://sigilmods.app/performance): Community configs, on and off

### Customise

- [Locker](https://sigilmods.app/locker): Skins per hero, equip and shuffle
- [Crosshair](https://sigilmods.app/crosshair): Edit at true scale, share and import
- [Autoexec](https://sigilmods.app/autoexec): autoexec.cfg, commands and launch options

### Insight

- [Stats](https://sigilmods.app/stats): Rank, heroes, matches and items
- [Privacy and safety](https://sigilmods.app/privacy): What it sends, and how it checks mods

### Tools

- [Config builder](https://sigilmods.app/deadlock-config): FPS configs, crosshair, binds and FOV in your browser
- [Server hosting](https://sigilmods.app/server-hosting): A Deadworks server: server.cfg and start line
- [Hitsound builder](https://sigilmods.app/deadlock-hitsound): Your own hit, headshot and kill sounds as a mod
- [HP bar builder](https://sigilmods.app/deadlock-hp-bar): Ally and enemy health bar colours and size as a mod
- [Console commands](https://sigilmods.app/deadlock-console-commands): Every cvar and command, searchable
- [Patch diffs](https://sigilmods.app/patches): Every Deadlock update, read from the game files

### Guides

- [How to install Deadlock mods](https://sigilmods.app/how-to-install-deadlock-mods): The addons folder, VPK names and gameinfo.gi
- [Mods not working after an update](https://sigilmods.app/deadlock-mods-not-working-after-update): gameinfo.gi resets and moved game files
- [gameinfo.gi explained](https://sigilmods.app/deadlock-gameinfo-gi): Where it is, the lines mods need, and why updates reset it
- [Crosshair codes](https://sigilmods.app/deadlock-crosshair-codes): Ready crosshairs: console lines and share codes

### Help

- [Questions and answers](https://sigilmods.app/faq): Cost, safety, updates, data and more
- [Contact and support](https://sigilmods.app/contact): Report a bug, ask a question, suggest a change
- [About](https://sigilmods.app/about): Who makes it, the licence, data sources and credits
- [Code signing policy](https://sigilmods.app/code-signing): Who approves releases and how downloads are checked

### Compare

- [Mod managers compared](https://sigilmods.app/deadlock-mod-managers): Sigil, DMM, Grimoire, Shiv and Frogtech side by side
- [Sigil vs DMM](https://sigilmods.app/sigil-vs-deadlock-mod-manager): The largest community and Sigil, side by side
- [Sigil vs Grimoire](https://sigilmods.app/sigil-vs-grimoire): Two free managers: skins and Mac, or light and Linux
- [Sigil vs Shiv](https://sigilmods.app/sigil-vs-shiv): Two native Rust managers, different extras
- [Sigil vs Frogtech](https://sigilmods.app/sigil-vs-frogtech-mod-loader): Hands-off on Windows, or more control on Windows and Linux

## How it keeps your game working

### Checks before it installs

Sigil lists the files in an archive before writing them, and says so when a mod contains programs or scripts.

### Waits for the game

While Deadlock runs, turning off or deleting a mod waits until the game closes.

### Keeps a way back

Deleted mods go to Sigil's trash with Undo, and gameinfo.gi is backed up before every fix.

### Asks before it shares

Nothing about you leaves your PC without your yes. No account, and no third-party analytics in the app.

## Questions

### Is Sigil free?

Yes. Sigil is free and open source under the GPL-3.0 licence, and the code is on GitHub.

### Is it safe? Can mods get me banned?

Sigil puts mod files in the game's addons folder, the same place a manual install does, and edits gameinfo.gi so the game reads that folder, keeping a backup first. It cannot speak for how Valve treats mods. Launch vanilla starts the game with your mods set aside.

### Where do the mods come from?

From GameBanana. Sigil browses and downloads them from there, and every mod belongs to its creator.

### Does it work on Linux, Mac or Steam Deck?

There are downloads for Windows (an installer for Windows 10 and 11, 64-bit) and Linux (an AppImage for x86_64). Windows is where Sigil has been used most; the Linux build is newer, so please report anything that does not work. Deadlock itself runs on Windows, and on Linux through Proton. There is no Mac build, because Deadlock has no macOS version, and no separate Steam Deck build.

### Why does Windows warn me when I run the installer?

The installer is not code signed yet, so Windows may show "Windows protected your PC". Choose More info, then Run anyway. The [code signing policy](https://sigilmods.app/code-signing) says how downloads are checked.

### My mods stopped working after a Deadlock update. What now?

A game update or a Steam file check resets gameinfo.gi, so the game stops loading your mods. Sigil shows a banner with a Fix button. Mods made for an older build may also need an update from their creator; the guide [Deadlock mods not working after an update](https://sigilmods.app/deadlock-mods-not-working-after-update) explains both cases.

### What does Sigil send over the internet?

It talks to GameBanana for mods and, if you allow it, to GitHub for app updates. Usage events, crash reports and product data are each off until you agree, and there is no third-party analytics. The [privacy page](https://sigilmods.app/privacy) lists every host.

[All questions and answers](https://sigilmods.app/faq)

## Get Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
