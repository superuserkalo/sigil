---
slug: deadlock-hp-bar
title: Deadlock HP bar builder: custom ally and enemy health bars | Sigil
description: Design Deadlock's overhead hero health bars in your browser. Colours, size, tick lines and the health number, with a live preview and a ready mod VPK.
h1: Deadlock HP bar builder
nav: HP bar builder
line: Ally and enemy health bar colours and size as a mod
group: Tools
related: deadlock-hitsound, deadlock-config, how-to-install-deadlock-mods
kind: hpbar
published: 2026-12-22
updated: 2026-12-22
---
Colour and size the health bars over heroes' heads, ally and enemy, and download the mod.

## Install it

1. Close Deadlock.
2. Put the file in `steamapps/common/Deadlock/game/citadel/addons`. Make the `addons` folder if it is missing.
3. The game loads that folder only when `gameinfo.gi` lists it. A game update resets that file: [the gameinfo.gi fix](/deadlock-gameinfo-gi).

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
