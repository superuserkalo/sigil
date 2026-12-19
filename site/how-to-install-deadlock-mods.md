# How to install Deadlock mods

> Install Deadlock mods by hand: the addons folder, pakNN_dir.vpk names, the gameinfo.gi line that makes the game load them, and the one-click way with Sigil.

Deadlock loads mods from VPK files in one folder of the game, but only when its `gameinfo.gi` file tells it to look there. This guide shows the manual way, then how Sigil does the same. You do not need Sigil to follow it.

## Before you start

Find Deadlock's install folder: in Steam, right-click Deadlock in your library and choose Manage, then Browse local files. Everything below happens inside the `game/citadel` folder there (`citadel` is the game's internal name).

A mod from GameBanana usually comes as an archive with one or more `.vpk` files inside. Those are what the game reads.

## Install a mod by hand

1. Close Deadlock.
2. Open `game/citadel` and create a folder named `addons` if it is not there yet.
3. Copy the mod's `.vpk` file into `addons` and rename it to `pakNN_dir.vpk`, where NN is a two digit number from 01 to 99, for example `pak01_dir.vpk`. Each mod needs its own number.
4. Open `game/citadel/gameinfo.gi` in a text editor. Find the `SearchPaths` block and add the line `Game citadel/addons` directly above the line `Game citadel`. Save the file.
5. Start Deadlock. The mod's files now replace the game's own.

The `SearchPaths` part should end up like this, with any other lines in it left as they were:

```
SearchPaths
{
    Game citadel/addons
    Game citadel
    Game core
}
```

[Deadlock gameinfo.gi](https://sigilmods.app/deadlock-gameinfo-gi) explains the file, the other lines a modded game needs and the usual mistakes.

## Rules that trip people up

- **Names must be exact.** The game loads `pak01_dir.vpk` through `pak99_dir.vpk`. Other names, such as `pak1_dir.vpk`, `pak00_dir.vpk`, `pak100_dir.vpk` or the mod's own name, are ignored without an error.
- **No subfolders.** A VPK inside a folder within `addons` is ignored.
- **Lower number wins.** When two mods replace the same file, the one with the lower number is used. Put the mod you care about most first.
- **Big mods come in chunks.** A mod split into a `_dir` file and numbered chunks must keep the whole set together under the same number.
- **At most 99.** The game loads at most 99 VPKs from the folder.
- **Only edit SearchPaths.** Changing other parts of `gameinfo.gi` can block matchmaking.
- **Updates undo step 4.** Every game update and every Steam "Verify integrity of game files" puts Valve's `gameinfo.gi` back. Your mods stay on disk but stop loading until you add the line again. See [Deadlock mods not working after an update](https://sigilmods.app/deadlock-mods-not-working-after-update).

## The same thing with Sigil

Sigil does each of these steps for you:

- **First start**: it finds the game and offers to add the `gameinfo.gi` line, backing the file up first.
- **Install** in Browse downloads the mod from GameBanana, shows the files it is about to write and puts it in the first free slot under the right name.
- **On and off** is a switch (Sigil renames the file), **load order** is dragging a card, and extra folders appear when you go past 99 mods.
- **After an update** resets `gameinfo.gi`, a banner offers to fix it again.

Other managers do these steps too. [Deadlock mod managers compared](https://sigilmods.app/deadlock-mod-managers) puts Sigil, Deadlock Mod Manager, Grimoire, Shiv and Frogtech Mod Loader side by side.

![Sigil's Installed list: each mod in its numbered slot, with an on and off switch, enabled mods above disabled ones.](https://sigilmods.app/img/installed-v2.webp)

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Mods not working after an update](https://sigilmods.app/deadlock-mods-not-working-after-update): gameinfo.gi resets and moved game files
- [Browse and search](https://sigilmods.app/browse): Find and install mods from GameBanana
- [Mod managers compared](https://sigilmods.app/deadlock-mod-managers): Sigil, DMM, Grimoire, Shiv and Frogtech side by side

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
