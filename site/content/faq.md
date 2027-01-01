---
slug: faq
title: Sigil FAQ: questions about the Deadlock mod manager
description: Answers about Sigil, the free Deadlock mod manager: cost, safety, where mods come from, updates, platforms, Windows warnings, data it sends, files, uninstalling and bugs.
h1: Sigil questions and answers
nav: Questions and answers
line: Cost, safety, updates, data and more
group: Help
kind: faq
related: privacy, deadlock-mods-not-working-after-update, how-to-install-deadlock-mods
updated: 2026-12-26
---
# About Sigil

## Is Sigil free? {front}

Yes. Sigil is free and open source under the GPL-3.0 licence, and the code is on GitHub.

## Is it safe? Can mods get me banned? {front}

Sigil puts mod files in the game's addons folder, the same place a manual install does, and edits gameinfo.gi so the game reads that folder, keeping a backup first. It cannot speak for how Valve treats mods. Launch vanilla starts the game with your mods set aside.

## Where do the mods come from? {front}

From GameBanana. Sigil browses and downloads them from there, and every mod belongs to its creator.

## Does it work on Linux, Mac or Steam Deck? {front}

There are downloads for Windows (an installer for Windows 10 and 11, 64-bit) and Linux (an AppImage for x86_64). Windows is where Sigil has been used most; the Linux build is newer, so please report anything that does not work. Deadlock itself runs on Windows, and on Linux through Proton. There is no Mac build, because Deadlock has no macOS version, and no separate Steam Deck build.

## Do I need an account?

No. Sigil has no account and no sign-in. Your favourites, profiles and settings are kept on your PC.

# Installing and updating

## Why does Windows warn me when I run the installer? {front}

The installer is not code signed yet, so Windows may show "Windows protected your PC". Choose More info, then Run anyway. The [code signing policy](/code-signing) says how downloads are checked.

## My mods stopped working after a Deadlock update. What now? {front}

A game update or a Steam file check resets gameinfo.gi, so the game stops loading your mods. Sigil shows a banner with a Fix button. Mods made for an older build may also need an update from their creator; the guide [Deadlock mods not working after an update](/deadlock-mods-not-working-after-update) explains both cases.

## Can I use it with mods I installed by hand or with another manager?

Yes. Installed lists every mod in the game's addons folder, however it got there, and the gameinfo.gi fix keeps search paths another tool added. Installed, More, Analyze the addons folder shows leftovers, doubled slots and files it cannot match to a mod. Run one manager at a time; [Deadlock mod managers compared](/deadlock-mod-managers) shows how the others differ.

## Where are my mods, settings and backups?

Mods live in the game's own folder, game/citadel/addons, plus sigil-addons2 to sigil-addons10 next to it once you have more than 99. Sigil's settings, backups, trash and the mods Launch vanilla set aside are in %APPDATA%\Sigil.

## How does Sigil update itself?

If you allow update checks, Sigil looks at its GitHub releases and shows a banner when a new version is out. Install downloads it and Restart to update puts it in place. If the new version fails to start, Sigil goes back to the one that worked.

## How do I uninstall it?

Open Windows Settings, then Apps, then Installed apps, and uninstall Sigil. Your mods stay in the game's addons folder and Sigil's settings folder is left in place. If you used Launch vanilla, start Sigil once with the game closed first: it puts the mods it set aside back where the game expects them.

# Privacy and support

## What does Sigil send over the internet? {front}

It talks to GameBanana for mods and, if you allow it, to GitHub for app updates. Usage events, crash reports and product data are each off until you agree, and there is no third-party analytics. The [privacy page](/privacy) lists every host.

## Where do I report a bug?

Every error message in Sigil has Send feedback, which shows the scrubbed details and can send them with a reference code or open a GitHub issue. You can also open an issue on [GitHub](https://github.com/superuserkalo/sigil/issues) directly.
