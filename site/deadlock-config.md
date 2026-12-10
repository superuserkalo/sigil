# Deadlock config builder

> Build a Deadlock FPS config, crosshair, binds, FOV and HUD settings in your browser. Start from a community config, patch your own gameinfo.gi and video.txt; nothing is uploaded.

Start from a community FPS config, change any setting, draw your crosshair, add binds and set your field of view, then take the files. Everything runs in your browser; the files you pick never leave your PC.

## How it works

1. Pick a starting config on Performance. Each one shows its author, licence, version and what it cuts: draw distance, model detail, textures and colour.
2. Change any setting. The stock value sits beside the config's, and Valve's own description is on every setting.
3. Choose your `gameinfo.gi` (and `video.txt` if the config has video settings). The page patches your own copy exactly as Sigil would and gives the original back as a backup.
4. Draw your crosshair with the same geometry the game uses. It goes into `autoexec.cfg`, in the block Sigil's Crosshair page reads.
5. Bind keys to console actions: quick buy, the comms wheel, hiding the HUD, or one setting such as a frame cap. Ability and movement keys stay in the game's own Keybinds menu.
6. Set field of view, mouse, frame cap and audio, and build your Steam launch options. The game's own FOV slider stops at 90; unlocking the camera goes wider, which is not checked against matchmaking rules.
7. Choose HUD, damage number and minimap settings. Moving HUD parts takes a mod; the HUD tab lists the most downloaded HUD mods with Install with Sigil.
8. Hosting a server for friends? The Server tab writes a server.cfg and the way to start a Deadworks server on Windows or with Docker, with remote console off or a strong random password.
9. Copy the share link to send the whole build to a friend.

## Where the files go

- `gameinfo.gi`: `steamapps/common/Deadlock/game/citadel/gameinfo.gi`. A game update or Steam's file check puts Valve's copy back, so apply it again after an update (Sigil does that by itself).
- `video.txt`: `Steam/userdata/<your id>/1422450/local/cfg/video.txt`, or `game/citadel/cfg/video.txt` when that one does not exist. The game rewrites it when you change a graphics setting in game.
- `autoexec.cfg`: `game/citadel/cfg/autoexec.cfg`. The game reads it when it starts.
- Launch options: Steam, Deadlock, Properties, Launch Options.
- `server.cfg`: in the Deadworks server's `game/citadel/cfg/` folder, or `./configs/` beside Docker's compose.yaml.

## Apply it with Sigil instead

Sigil applies the same configs from its Performance page, keeps your edits as overrides, puts the config back after a game update and turns it off with one press. A `gameinfo.gi` patched here carries Sigil's own markers, so Sigil recognises it, offers updates for it and removes it cleanly.

## Questions

### Is this safe for my account?

The configs only change settings the game reads from its own files. Nothing here injects into the game or changes how it plays. Server settings and cheat-protected values are left out.

### Why patch my own gameinfo.gi instead of downloading one?

Your file holds the search paths that make mods load and whatever the last game update changed. The page changes only the lines a config sets and leaves everything else as it was.

### Which configs are here?

Community configs from GitHub (OptimizationLock by Sqooky and others, OptiLock by dacooder, GPL-3.0) with every setting shown, the site's own Deadlock Max FPS (gun fix) config, and configs hosted on GameBanana, which link to their page because their authors have not published a licence for copying them.

## Credits and licences

OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.

## Configs on the page

- [Piggy's config](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/Piggy's%20config/gameinfo.gi) by Piggy: Light, GPL-3.0. Keeps draw distance, model detail, textures and colour.
- [Eskay's config](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/Eskay's%20config/gameinfo.gi) by Eskay: Balanced, GPL-3.0. Lowers model detail and textures. Keeps draw distance and colour.
- [OptiLock FPS](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20FPS%20Config%20(Recommended)/gameinfo.gi) by dacooder: Balanced, GPL-3.0. Lowers draw distance, model detail and textures. Keeps colour.
- [Sqooky's config](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/Sqooky's%20.gi/gameinfo.gi) by Sqooky: Max FPS, GPL-3.0. Cuts draw distance. Lowers model detail and textures. Keeps colour.
- [boot's Max FPS](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/boot's%20maxium%20fps%20config/gameinfo.gi) by boot: Potato, GPL-3.0. Cuts draw distance and model detail. Lowers textures. Keeps colour.
- [Sqooky's Max FPS](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/maximumfps%20or%20minimum%20spec%20config%20and%20resources%20here/gameinfo.gi) by Sqooky: Potato, GPL-3.0. Cuts draw distance and model detail. Lowers textures. Keeps colour.
- [kaizuchanerus Minimum Spec](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/kaizuchanerus%20minimum%20spec/gameinfo.gi) by kaizuchanerus: Potato, GPL-3.0. Cuts draw distance and model detail. Lowers textures. Keeps colour.
- [kaizuchanerus Extreme Low](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/kaizuchanerus%20minimum%20spec/gameinfo-EXTREME-LOW.gi) by kaizuchanerus: Potato, GPL-3.0. Cuts draw distance, model detail and colour. Lowers textures.
- [OptiLock Community](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20Community%20Config/gameinfo.gi) by OptiLock community: Potato, GPL-3.0. Cuts model detail and colour. Lowers draw distance and textures.
- [OptiLock Potato](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20Potato%20Config/gameinfo.gi) by dacooder: Potato, GPL-3.0. Cuts model detail and colour. Lowers draw distance and textures.
- [OptiLock Ultra Potato](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20Ultra%20Potato%20Config/gameinfo.gi) by dacooder: Potato, GPL-3.0. Cuts model detail and colour. Lowers draw distance and textures.
- [Deadlock Max FPS (gun fix)](https://github.com/superuserkalo/deadlock-max-fps/blob/369985d2292034e1db2baee8e8a801ea7b18ce9a/gameinfo.gi) by superuserkalo: Potato, No licence stated. Cuts draw distance, model detail and colour. Lowers textures.

- [Dyson's config](https://gamebanana.com/mods/616141) by Dyson: on GameBanana. A long-running config kept in several languages. The archive holds other files too.
- [OptimizationDL](https://gamebanana.com/mods/671812) by back3p: on GameBanana. A competitive config. Its archive also holds mods, which Sigil leaves alone.
- [OptimisationLock](https://gamebanana.com/mods/650519) by Piggy: on GameBanana. Piggy's config, reposted on GameBanana. A second file has a minimum-spec config.
- [Hanturaya's competitive](https://gamebanana.com/mods/609804) by Hanturaya: on GameBanana. A competitive config that changes ConVars only.
- [boot's Max FPS, small changes](https://gamebanana.com/mods/673077) by boot: on GameBanana. boot's highest frame-rate config with the harsher visual cuts set back.
- [Deadlock Competitive](https://gamebanana.com/mods/658776) by SHR1KN: on GameBanana. A competitive config built for the March 2026 patch. Ships video settings too.
- [Sidelock](https://gamebanana.com/mods/722944) by sidelock: on GameBanana. Made for Vulkan. The author's license keeps it on GameBanana.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Performance](https://sigilmods.app/performance): Community configs, on and off
- [Crosshair](https://sigilmods.app/crosshair): Edit at true scale, share and import
- [Autoexec](https://sigilmods.app/autoexec): autoexec.cfg, commands and launch options

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
