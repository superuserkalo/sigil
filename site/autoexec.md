# Deadlock autoexec editor and console commands

> Edit Deadlock's autoexec.cfg with a searchable command library, keep Sigil's lines apart from yours, and save Steam launch options that apply at launch.

Deadlock runs the console commands in `game/citadel/cfg/autoexec.cfg` when it starts. Sigil's Autoexec page edits that file, with a command library so you do not need to remember exact names.

![The Autoexec page: an fps_max line under Your commands, Steam launch options with what Steam has now, and premade performance commands on the right.](https://sigilmods.app/img/autoexec-v2.webp)

## Your commands and Sigil's

Your lines are a list you can add to, change and remove. Sigil's own blocks, such as the crosshair it applies, are marked in the file and kept apart from yours, so editing one never overwrites the other.

Save backs the file up first, and creates it if it does not exist yet. You can also open the file in your own editor from the page.

## The command library

The library lists premade commands by category, such as matchmaking, and searches every console variable the game knows (the same list is on the site as [Deadlock console commands](https://sigilmods.app/deadlock-console-commands)). Each entry says what it does, and one press adds it to your file. A premade command that replaces another says so: the matchmaking region settings, for example, all set the same variable.

## Launch options

Steam launch options are saved on the same page. Sigil writes them into Steam right before a modded launch, so you never open Steam's game properties.

## Profiles and sharing

A profile can carry autoexec lines, so switching to it can also switch a frame cap or the frame rate display. When you import a shared profile, Sigil shows the autoexec lines it would add and lets you leave them out.

## Good to know

The game reads `autoexec.cfg` at start, so changes apply from the next launch. A crosshair applied from the Crosshair page lives in its own marked block in the same file, and Remove from autoexec there clears only that block.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Config builder](https://sigilmods.app/deadlock-config): FPS configs, crosshair, binds and FOV in your browser
- [Crosshair](https://sigilmods.app/crosshair): Edit at true scale, share and import
- [Performance](https://sigilmods.app/performance): Community configs, on and off

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
