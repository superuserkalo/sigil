# About Sigil

> Who makes Sigil, its licence and privacy stance, where the site's patch and config data come from, the projects it builds on, and how to reach it.

Sigil is a free, open-source mod manager for Deadlock, made by one independent developer who publishes as superuserkalo on GitHub. It is a fan project and is not affiliated with Valve.

## What Sigil is

- A desktop app that browses and installs mods from GameBanana, keeps load order and overlapping mods in view, fixes `gameinfo.gi` after game updates and launches the game modded or vanilla. The [home page](https://sigilmods.app/) lists everything it does.
- Built for Windows 10 and 11, 64-bit. Each release also has a Linux AppImage, built automatically and not yet checked against a real game install. There is no macOS download, because Deadlock has no macOS version.
- Work started on 16 November 2026 and the first release, 0.1.1, came out on 17 November 2026. Every release and its notes are on [GitHub Releases](https://github.com/superuserkalo/sigil/releases).

## Free, with nothing attached

- Free to download and use, with the source on [GitHub](https://github.com/superuserkalo/sigil) under the [MIT licence](https://github.com/superuserkalo/sigil/blob/main/LICENSE).
- No ads and no account.
- No third-party analytics in the app. Usage events, crash reports, match data sharing and product data are each off until you agree. [Privacy](https://sigilmods.app/privacy) lists what can be sent and where.
- This website sets no cookies and counts page views with Vercel Web Analytics, which keeps no visitor id.

## Who makes it

One independent developer, who publishes as [superuserkalo](https://github.com/superuserkalo) on GitHub. There is no company and no support desk behind Sigil; the code, the issues and the release notes are all public.

## Where the site's data comes from

- **Patch diffs.** [Every update](https://sigilmods.app/patches) is read from Valve's game files as published in GameTracking-Deadlock, compared with the build before, and checked against Valve's patch notes on Steam by an automatic word match.
- **Config builder.** The [FPS configs](https://sigilmods.app/deadlock-config) are community configs, each named with its author, its licence and a link to its source: the OptimizationLock and OptiLock collections by Sqooky, dacooder and other contributors (GPL-3.0), and Deadlock Max FPS by Sigil's developer. GameBanana configs are linked, not copied. Setting descriptions are Valve's own, from the game's data.
- **Crosshair codes.** The [ready crosshairs](https://sigilmods.app/deadlock-crosshair-codes) are Sigil's own; their share codes are made through deadlock-api.
- **Mods.** Sigil hosts none. Every mod comes from GameBanana and belongs to its creator.

## What it builds on

- **Rune**, the native Rust interface framework the app is drawn with (MIT).
- **GameBanana**, the mod catalog Browse reads.
- **deadlock-api**, for player stats and crosshair share codes, when you turn them on.
- **GameTracking-Deadlock**, the public history of the game's files.
- **vpkmerge**, linked for repairs after game updates (MIT).
- **Grimoire** and **Deadlock Mod Manager**, two other Deadlock mod managers whose behaviour Sigil studied. Grimoire's MIT code is credited where Sigil ports from it; no Deadlock Mod Manager code is used. [Deadlock mod managers compared](https://sigilmods.app/deadlock-mod-managers) sets them side by side.

The full list, with every licence, is in [THIRD_PARTY_NOTICES.md](https://github.com/superuserkalo/sigil/blob/main/THIRD_PARTY_NOTICES.md).

## Get in touch

Bugs, questions and ideas go to [GitHub issues](https://github.com/superuserkalo/sigil/issues). [Contact and support](https://sigilmods.app/contact) says what to include, and how to report a security problem privately.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Contact and support](https://sigilmods.app/contact): Report a bug, ask a question, suggest a change
- [Privacy and safety](https://sigilmods.app/privacy): What it sends, and how it checks mods
- [Questions and answers](https://sigilmods.app/faq): Cost, safety, updates, data and more

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
