# Deadlock mods not working after an update

> Why Deadlock mods stop loading after a game update or a Steam file check, how to fix gameinfo.gi by hand, and what to do when a mod's files moved.

Your mods worked yesterday and the game looks stock today: a Deadlock update is the usual cause. There are two different problems, and each has its own fix. [Deadlock patch diffs](https://sigilmods.app/patches) lists every game build with its date, so you can check whether one came out.

## Problem 1: the game no longer loads the addons folder

This is the common one, and it turns off every mod at once.

Deadlock only reads mods when `game/citadel/gameinfo.gi` lists `citadel/addons` in its `SearchPaths`, above `Game citadel`. Valve's own copy of the file does not have that line, and every game update and every Steam "Verify integrity of game files" puts Valve's copy back. Your mods are still on disk, but the game skips all of them, with no error.

### Fix it by hand

1. Close Deadlock.
2. Open `game/citadel/gameinfo.gi` in a text editor.
3. In the `SearchPaths` block, add `Game citadel/addons` directly above `Game citadel`.
4. Save, and start the game.

Only change the `SearchPaths` block: editing other parts of the file can block matchmaking. You will need to do this again after the next update. [Deadlock gameinfo.gi](https://sigilmods.app/deadlock-gameinfo-gi) shows the whole block and what to do if the game then stops at launch.

### Fix it with Sigil

When Sigil sees the reset, it shows a banner on every page with a Fix button. The fix adds the line back, copies the old file aside first so it can be undone, and keeps search paths another tool added. Launch modded also checks the file before it starts the game.

![The Fix gameinfo.gi dialog: Sigil adds back the line that tells Deadlock to load mods, and copies the current file aside first.](https://sigilmods.app/img/gameinfo-fix-v2.webp)

## Problem 2: some mods broke because game files changed

If only some mods stopped working, the update probably changed the files they replace.

A mod replaces game files by exact path. When the game moves a file, the mod's copy no longer matches and the game quietly uses its own. Abrams' model, for example, moved from `models/heroes_staging/atlas_detective_v2/` to `models/heroes_wip/abrams/`, and skins made for the old path stopped working.

Updates can also change animations, skeletons and cameras, which breaks older skins, and interface layouts, which can make an outdated HUD mod crash the game at launch.

### What to do

- Check the mod's GameBanana page for a version made for the new build, and install it.
- If the game crashes at launch, turn off HUD and interface mods first.
- Turn mods off in halves to find the one that breaks the game.
- To fix an old mod yourself, move its files to the new paths, then recompile and repack it. The GameTracking-Deadlock file history shows what moved.

### With Sigil

- Installed marks each mod that has a newer file.
- The compatibility review lists mods that use paths the game moved or removed, stale hero models or outdated game data, with Repair, Fix all and Revert. It can turn off every mod with outdated data in one step.
- Find a broken mod halves your enabled mods across launches until it finds the culprit.
- Launch vanilla starts a clean game to compare.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [How to install Deadlock mods](https://sigilmods.app/how-to-install-deadlock-mods): The addons folder, VPK names and gameinfo.gi
- [Launching](https://sigilmods.app/launch): Modded or vanilla, with checks first
- [Installed mods](https://sigilmods.app/installed): On and off, load order and overlaps

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
