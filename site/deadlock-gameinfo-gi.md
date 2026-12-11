# Deadlock gameinfo.gi

> Where Deadlock's gameinfo.gi is, the exact SearchPaths lines that make mods load, why game updates reset it, and how to check and fix it by hand.

gameinfo.gi is the text file that tells Deadlock which folders to load its files from. Mods load only when it lists the addons folder above the game's own folder, and every game update puts Valve's copy back.

## Where it is

- In your Steam library: `steamapps/common/Deadlock/game/citadel/gameinfo.gi`.
- To get there, right-click Deadlock in Steam and choose Manage, then Browse local files, then open `game/citadel`.
- On Linux the path inside the Steam library is the same.

## The lines mods need

The part that matters for mods is the `SearchPaths` block inside `FileSystem`. The game reads folders from the top of the list down, and the first folder that has a file wins. Mods live in `game/citadel/addons`, so the line `Game citadel/addons` has to sit directly above `Game citadel`.

This is Valve's block as of December 2026 after Sigil's fix, with the comments left out:

```
SearchPaths
{
    Game_UILanguage    citadel_*LANGUAGE*
    Game_LowViolence   citadel_lv
    Game               citadel/addons
    Game               citadel
    Game               core
    Mod                citadel
    Write              citadel
    Mod                core
    Write              core
}
```

- `Game citadel/addons` is the line that loads mods. Valve's file does not have it.
- The `Mod` and `Write` lines are missing from Valve's file too. With a mods folder listed first and no `Mod citadel`, the game can stop at launch with "Unable to read default keybinding configuration". Sigil, Grimoire and Deadlock Mod Manager all add them.
- Leave the language and low-violence lines where Valve put them, above `Game citadel`.

## Why updates reset it

gameinfo.gi is one of the game's own files. A Deadlock update replaces it with Valve's copy, and Steam's "Verify integrity of game files" treats your edited copy as a changed file and downloads Valve's again. Your mods stay on disk, but the game stops reading the addons folder and shows no error. [Deadlock patch diffs](https://sigilmods.app/patches) lists every build, so you can see whether one came out.

## Check and fix it by hand

Open the file and look for `Game citadel/addons` directly above `Game citadel`. If it is there, the file is fine. If not:

1. Close Deadlock. The game reads the file when it starts.
2. Make a copy of `game/citadel/gameinfo.gi` somewhere safe.
3. Open it in a plain text editor such as Notepad and find `SearchPaths`.
4. Add `Game citadel/addons` on its own line directly above `Game citadel`.
5. If the game stopped at launch with the keybinding error before, also add `Mod citadel`, `Write citadel`, `Mod core` and `Write core` above the closing brace of the block.
6. Save the file under the same name, gameinfo.gi, as plain text.
7. Start Deadlock.

## What performance configs add

The same file has a `ConVars` block of engine settings; Valve's file already sets some there, such as `fps_max`. Community FPS configs change values in that block, such as draw distance, model detail and textures, so a game update resets them along with the mod line.

- The [config builder](https://sigilmods.app/deadlock-config) patches your own gameinfo.gi in your browser and changes only the lines a config sets.
- Sigil's [Performance page](https://sigilmods.app/performance) applies a config, keeps your own changes apart, and puts the config back after an update.

## Common mistakes

- **Wrong folder.** Mods go straight into `game/citadel/addons` as `pak01_dir.vpk` to `pak99_dir.vpk`, not into a subfolder. See [how to install Deadlock mods](https://sigilmods.app/how-to-install-deadlock-mods).
- **Wrong order.** Below `Game citadel` the line is read, but the game's own files win, so mods look like they do nothing.
- **A typo.** The line must read exactly `Game citadel/addons`. One wrong letter points the game at a folder that does not exist, and it says nothing.
- **Editing while the game runs.** The change does nothing until the next start. Close the game first.
- **A renamed file.** Some editors add .txt when saving. The name must stay gameinfo.gi.
- **A downloaded gameinfo.gi.** A whole file from someone else drops what the last update changed. Edit your own copy instead, and only `SearchPaths` and the settings a config you trust sets: editing other parts of the file can block matchmaking.

## How Sigil does it for you

When Sigil sees that an update has reset gameinfo.gi, a banner on every page offers Fix: Sigil copies the file aside as `gameinfo.gi.dah-backup-` with the time, adds only the missing lines, and keeps search paths another tool added. Launch modded checks the file again before it starts the game. See [Launch modded and vanilla](https://sigilmods.app/launch).

![The Fix gameinfo.gi dialog: Sigil adds back the line that tells Deadlock to load mods, and copies the current file aside first.](https://sigilmods.app/img/gameinfo-fix-v2.webp)

## Questions

### Do I have to fix gameinfo.gi after every update?

After every update that replaces the file, and after every Steam file check. The fix is the same each time: add the addons line back above `Game citadel`.

### Does a stock gameinfo.gi load mods?

No. Valve's copy has no `Game citadel/addons` line, so the game ignores the addons folder until you add it.

### Can I undo the change?

Yes. Put your copy back, or run Steam's "Verify integrity of game files", which restores Valve's file. Sigil keeps its own backup beside the file.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [How to install Deadlock mods](https://sigilmods.app/how-to-install-deadlock-mods): The addons folder, VPK names and gameinfo.gi
- [Mods not working after an update](https://sigilmods.app/deadlock-mods-not-working-after-update): gameinfo.gi resets and moved game files
- [Launching](https://sigilmods.app/launch): Modded or vanilla, with checks first

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
