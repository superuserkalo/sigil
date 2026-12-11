---
slug: deadlock-crosshair-codes
title: Deadlock crosshair codes and console commands, with previews
description: Ready Deadlock crosshairs with a preview of each, the console line to paste and the DL share code, plus every crosshair setting and how to apply one.
h1: Deadlock crosshair codes
nav: Crosshair codes
line: Ready crosshairs: console lines and share codes
group: Guides
kind: codes
related: crosshair, deadlock-config, autoexec
published: 2026-12-11
updated: 2026-12-11
---
Deadlock's crosshair is a set of twenty console settings. Paste a crosshair's console line into your autoexec or the game's console, or paste its share code into Sigil.

## How crosshairs work in Deadlock

- Each setting starts with `citadel_crosshair_`. The game reads them at launch and after a change in its own crosshair editor.
- Set the whole set at once. A partial set leaves the rest of your old crosshair in place.
- A share code starts with `DL.` and carries the same values as one line of text. Sigil makes and reads codes through deadlock-api.

The settings, each with the `citadel_crosshair_` prefix:

- `pip_gap` (0 to 64) and `pip_gap_static` (true or false): the distance of the four lines from the centre, and whether it stays fixed while you move.
- `pip_height` and `pip_width` (0 to 64): the length and thickness of the lines.
- `pip_opacity` (0 to 1): how solid the lines are.
- `pip_outline_border`, `pip_outline_gap` (0 to 16) and `pip_outline_opacity` (0 to 1): the outline around the lines.
- `dot_size` (0 to 64), `dot_opacity` (0 to 1), and `dot_outline_border`, `dot_outline_gap`, `dot_outline_opacity`: the centre dot and its outline.
- `color_r`, `color_g`, `color_b` and `outline_color_r`, `outline_color_g`, `outline_color_b` (0 to 255): the colour, and the outline colour.
- `disable_hero_specific_crosshairs` (true or false): one crosshair for every hero.

## Ready crosshairs

These are the crosshairs Sigil ships in its community library. Sigil Default and Game Default carry the default values from Grimoire's crosshair code (MIT); Game Default is what a fresh install of the game uses. Each preview is drawn from the same numbers as the config builder, at 1080p scale and twice the size. None is ranked, and none is a pro player's.

{{crosshair-gallery}}

## Apply a crosshair by hand

1. Close Deadlock: the game may overwrite `autoexec.cfg` when it exits.
2. Open `game/citadel/cfg/autoexec.cfg` in a text editor, or create it.
3. Paste the console line on a line of its own and save.
4. Start the game. It reads the autoexec when it starts.

To try one first, paste the line into the game's console. The console runs only the first line of a paste, which is why each crosshair is one line.

## Apply a code with Sigil

On Sigil's [Crosshair page](/crosshair), press Import and paste a share code or a console line. Apply writes it into a marked block of `autoexec.cfg` and backs the file up first; Apply to hero settings writes it into the settings the game keeps itself.

## Make your own

The [config builder's crosshair step](/deadlock-config#crosshair) draws your crosshair at true scale in the browser, at 1080p, 1440p or 4K, and gives you its console line. Sigil's editor does the same over a game scene and also makes a share code.

## Questions

### Which Deadlock crosshair is best?

None is ranked here. Paste a few console lines into the console, look at each in a match, and keep the one you can see on every map.

### Does a share code include the hero-specific setting?

No. A code carries the lines, gap, dot, outlines and colours. `disable_hero_specific_crosshairs` is not part of it, so only the console line has the full set.

### Why does my crosshair change back?

The game also keeps a crosshair in its own hero settings, and values saved there by the in-game editor can win over your autoexec. Set the same crosshair there too, or use Apply to hero settings in Sigil.
