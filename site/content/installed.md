---
slug: installed
title: Manage Deadlock mods: load order, conflicts, updates | Sigil
description: See every Deadlock mod in your addons folder, switch them on and off, set the load order, find mods that replace the same files and check mods after a game update.
h1: Manage installed Deadlock mods, load order and conflicts
nav: Installed mods
line: On and off, load order and overlaps
group: Mods
related: launch, profiles, deadlock-mods-not-working-after-update
updated: 2026-12-11
---
Sigil's Installed page lists every mod in your Deadlock addons folder, including mods you put there by hand or with another tool.

![The Installed list: six enabled and four disabled mods, each with its category, size, slot number and on and off switch, and a note that five mods overlap.](/img/installed-v2.webp)

## On, off and load order

Switch a mod on or off from its card, or select several to switch, tag or delete them together. Search by name, author or slot; filter by state, source, hero, category or tag; view as cards, small cards or a list.

Deadlock loads mods from numbered files, and the lower number wins when two mods replace the same file. Drag a card to reorder it, or use Load first, earlier and later from its menu. If a rename fails, Sigil puts everything back.

The game reads at most 99 mods per folder. Sigil adds folders for slots 100 to 990 and mounts them for you.

## Overlaps

Overlap lists every pair of mods that touch the same files and says which one wins. Swap the two slots, turn one off, or ignore a pair you are happy with. Cards that share files carry a mark, and the sidebar shows the count.

## While the game is running

Deadlock holds its mod files open while it runs. Turn a mod off or delete it then, and Sigil asks whether to do it when the game closes. Waiting changes show a clock mark and run in order once Deadlock exits. Turning a mod on never waits: it loads on the next start.

![A dialog asking to delete a mod when Deadlock closes, because the game has the files open.](/img/pending-v2.webp)

## After a game update

Updates move and change game files, and a mod made for an older build can stop working without an error. The compatibility review lists mods that ship paths the game moved or removed, stale hero models or outdated game data. It offers Repair per mod, Fix all and Revert, and can turn off every mod with outdated data in one step.

## Updates, backups and the trash

- **Updates**: Installed checks for newer files when you open it and marks each mod that has one. Update all can take every mod, only enabled ones or only disabled ones.
- **Backups**: the copy an update replaces is kept under Backups.
- **Trash**: deleted mods go to Sigil's trash, with Undo.
