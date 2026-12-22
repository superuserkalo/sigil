# Deadlock HP bar builder

> Design Deadlock's overhead hero health bars in your browser. Colours, size, tick lines and the health number, with a live preview and a ready mod VPK.

Colour and size the health bars over heroes' heads, ally and enemy, and download the mod.

## Install it

1. Close Deadlock.
2. Put the file in `steamapps/common/Deadlock/game/citadel/addons`. Make the `addons` folder if it is missing.
3. The game loads that folder only when `gameinfo.gi` lists it. A game update resets that file: [the gameinfo.gi fix](https://sigilmods.app/deadlock-gameinfo-gi).

## Questions

### Which bars change?

The bars over heroes: enemies and allies. Troopers, guardians and bosses keep the game's own bars.

### Can I change my own health bar?

No. Your own health is the HUD at the bottom of the screen, a different file.

### Why does the load order number matter?

Two HP bar mods replace the same file. The one with the lower number wins.

### Does it still work after a game update?

The mod replaces the bar's layout file. When an update changes that layout, download the mod again from this page.

### What does the mod replace?

`panorama/layout/unit_status_overlay_v2.vxml_c`, the overhead bar's layout, and adds `panorama/styles/sigil_hpbar.vcss_c`, a stylesheet with your choices.

### Do I need Sigil?

No. Sigil installs the file, keeps the load order in view, turns it off and on, and fixes `gameinfo.gi` after updates.

## On the page

- Presets: Stock, High contrast, Colour-blind, Slim.
- Colours for enemy and ally bars: health, damage, missing health, frame, tick lines.
- Bar: width, height, slanted or square, shaded or flat fill, tick lines, low health flash.
- Health number: game setting, always or off; right, centre, left or above; size.
- Download: one `pakNN_dir.vpk` (pak40 unless you pick another number).

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Hitsound builder](https://sigilmods.app/deadlock-hitsound): Your own hit, headshot and kill sounds as a mod
- [Config builder](https://sigilmods.app/deadlock-config): FPS configs, crosshair, binds and FOV in your browser
- [How to install Deadlock mods](https://sigilmods.app/how-to-install-deadlock-mods): The addons folder, VPK names and gameinfo.gi

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
