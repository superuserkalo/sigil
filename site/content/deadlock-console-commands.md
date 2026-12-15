---
slug: deadlock-console-commands
title: Deadlock console commands and cvars: full searchable list | Sigil
description: Every Deadlock console command and cvar from the game's own files, with defaults, flags and Valve's help text. Search, filter cheat or saved settings, and copy names.
h1: Deadlock console commands
nav: Console commands
line: Every cvar and command, searchable
group: Tools
related: autoexec, deadlock-config, performance
kind: cvars
published: 2026-12-15
updated: 2026-12-15
---
Every console variable and command in Deadlock, read from the game's own files after each update. Search by name or help text, filter by flag, and copy a name with one click.

## Questions

### How do I open the console in Deadlock?

Press F7 in game. If nothing opens, add `-console` to Deadlock's launch options in Steam (Deadlock, Properties, Launch Options) and start the game again.

### Which ones work in a normal match?

Most entries without the `cheat` flag. A `cheat` entry needs `sv_cheats 1`, which only a server that allows it accepts, such as your own private lobby. Entries marked `developmentonly` or `hidden` are left out of the list by default: Valve keeps them for its own builds and tools.

### What do the flags mean?

They are the game's own labels. `archive` is saved to your config and kept between launches. `cheat` needs `sv_cheats 1`. `replicated` is set by the server and copied to every player. `userinfo` is sent to the server as part of your player info. `per_user` is kept per Steam account. `release` is meant for the public game.

### How do I run commands every time the game starts?

Put them in `game/citadel/cfg/autoexec.cfg`, one per line. The [config builder](/deadlock-config) writes that file for you, and Sigil's [Autoexec page](/autoexec) edits it with this same list built in.

### Where does this list come from?

From the console lists Valve's game files contain, as the public SteamTracking/GameTracking-Deadlock mirror dumps them for each build. Names, defaults, ranges, flags and descriptions are Valve's, unedited. "Added" is the first build whose dump lists an entry; those dumps start at build 6395 (March 2026), so anything older has no date.

### Why does a command I know not show up?

Check the spelling, then press Everything to include developer-only and hidden entries. Commands that only a server plugin or a mod adds are not in the game's files, so they are not here either.
