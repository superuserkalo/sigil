# Deadlock config builder

> Build a Deadlock FPS config in your browser from CompLock and the community configs, with FOV, crosshair, binds and HUD settings. One zip installs it, mods included.

A free Deadlock config generator in your browser: start from CompLock or a community FPS config, change what it turns down, set your field of view, crosshair and binds, and install it all from one zip.

## How it works

1. Config: CompLock's `gameinfo.gi` or a community config, with its measured or estimated FPS gain.
2. Performance: draw distance, model detail, textures, shadows, effects and CompLock's own rows.
3. Crosshair, Binds, Settings and HUD: your crosshair, keys, field of view, mouse, audio, launch options and HUD settings.
4. Pick the parts: Performance, Crosshair, Binds, Settings and HUD each have a switch. Off keeps what you have in the game.
5. Files: one zip. Extract it and run `Install.bat` (Windows) or `install.sh` (Linux).

## What the zip installs

- `gameinfo.gi` in `steamapps/common/Deadlock/game/citadel/`: Deadlock's current file with your settings in it.
- CompLock's mods in `game/citadel/addons/`: HUD++, Particle Pruning, Sound stack update cap, Low detail map, Brighter lighting, Cloth simulation off and HP Bars, whichever you turned on. They are downloaded from deadlockconfig.com and go into free mod slots.
- `autoexec.cfg` in `game/citadel/cfg/`: your crosshair, binds and settings, added to what you have.
- `video.txt`: the config's video settings, set in your own file.
- Launch options: copied, to paste in Steam, Deadlock, Properties.

`Uninstall.bat` or `./install.sh --uninstall` puts your files back.

## Questions

### Where do the FPS numbers come from?

From CompLock's benchmarks by jcStani and HoppCX. CompLock's own config shows its measured gain. A number marked est. counts the CompLock settings a config shares and its measured rows that are on.

### Is this safe for my account?

The configs only change settings the game reads from its own files. Server settings and cheat-protected values are left out.

### Do I need Sigil?

No. The zip works on its own. Sigil applies CompLock and the community configs with one press and puts them back after a game update.

### What do I do after a Deadlock update?

Open your build's link and download it again. Deadlock's update puts Valve's `gameinfo.gi` back.

### When do I choose my own gameinfo.gi?

When you changed it by hand and want to keep that. The build then goes into your file.

## Credits and licences

CompLock is by jcStani and HoppCX ([deadlockconfig.com](https://deadlockconfig.com), [Ko-fi](https://ko-fi.com/deadlockconfig)); its `gameinfo.gi` and row texts are MIT. OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Configs hosted on GameBanana link to their page. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.

## Configs on the page

- [CompLock](https://github.com/jcStanii/Complock-App/blob/7e02cbc21446ecb44ba08a62a11ca078e2111dd3/assets/pack-data.json) by HoppCX: Balanced, MIT. Lowers draw distance. Keeps model detail, textures and colour. Updated 18 Dec 2026.
- [Piggy's config](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/Piggy's%20config/gameinfo.gi) by Piggy: Light, GPL-3.0. Keeps draw distance, model detail, textures and colour. Updated 5 Oct 2026.
- [Eskay's config](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/Eskay's%20config/gameinfo.gi) by Eskay: Balanced, GPL-3.0. Lowers model detail and textures. Keeps draw distance and colour. Updated 30 Nov 2026.
- [OptiLock FPS](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20FPS%20Config%20(Recommended)/gameinfo.gi) by dacooder: Balanced, GPL-3.0. Lowers draw distance, model detail and textures. Keeps colour. Updated 1 Nov 2026.
- [Sqooky's config](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/Sqooky's%20.gi/gameinfo.gi) by Sqooky: Max FPS, GPL-3.0. Cuts draw distance. Lowers model detail and textures. Keeps colour. Updated 30 Nov 2026.
- [boot's Max FPS](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/boot's%20maxium%20fps%20config/gameinfo.gi) by boot: Potato, GPL-3.0. Cuts draw distance and model detail. Lowers textures. Keeps colour. Updated 4 Sep 2026.
- [Sqooky's Max FPS](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/maximumfps%20or%20minimum%20spec%20config%20and%20resources%20here/gameinfo.gi) by Sqooky: Potato, GPL-3.0. Cuts draw distance and model detail. Lowers textures. Keeps colour. Updated 30 Nov 2026.
- [kaizuchanerus Minimum Spec](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/kaizuchanerus%20minimum%20spec/gameinfo.gi) by kaizuchanerus: Potato, GPL-3.0. Cuts draw distance and model detail. Lowers textures. Keeps colour. Updated 21 Nov 2026.
- [kaizuchanerus Extreme Low](https://github.com/Sqooky/OptimizationLock/blob/895b7d43ff35ce7dd7f1eeb900fd0fb20988a755/kaizuchanerus%20minimum%20spec/gameinfo-EXTREME-LOW.gi) by kaizuchanerus: Potato, GPL-3.0. Cuts draw distance, model detail and colour. Lowers textures. Updated 21 Nov 2026.
- [OptiLock Community](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20Community%20Config/gameinfo.gi) by OptiLock community: Potato, GPL-3.0. Cuts model detail and colour. Lowers draw distance and textures. Updated 1 Nov 2026.
- [OptiLock Potato](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20Potato%20Config/gameinfo.gi) by dacooder: Potato, GPL-3.0. Cuts model detail and colour. Lowers draw distance and textures. Updated 1 Nov 2026.
- [OptiLock Ultra Potato](https://github.com/dacooderr/OptiLock/blob/77489664c3e2367c486a81ffd62b0f3f28d3454d/OptiLock%20Ultra%20Potato%20Config/gameinfo.gi) by dacooder: Potato, GPL-3.0. Cuts model detail and colour. Lowers draw distance and textures. Updated 1 Nov 2026.
- [Deadlock Max FPS (gun fix)](https://github.com/superuserkalo/deadlock-max-fps/blob/369985d2292034e1db2baee8e8a801ea7b18ce9a/gameinfo.gi) by superuserkalo: Potato, No licence stated. Cuts draw distance, model detail and colour. Lowers textures. Updated 1 Dec 2026.

- [Dyson's config](https://gamebanana.com/mods/616141) by Dyson: on GameBanana. A long-running config kept in several languages. The archive holds other files too.
- [OptimizationDL](https://gamebanana.com/mods/671812) by back3p: on GameBanana. A competitive config. Its archive also holds mods, which Sigil leaves alone.
- [OptimisationLock](https://gamebanana.com/mods/650519) by Piggy: on GameBanana. Piggy's config, reposted on GameBanana. A second file has a minimum-spec config.
- [Hanturaya's competitive](https://gamebanana.com/mods/609804) by Hanturaya: on GameBanana. A competitive config that changes ConVars only.
- [boot's Max FPS, small changes](https://gamebanana.com/mods/673077) by boot: on GameBanana. boot's highest frame-rate config with the harsher visual cuts set back.
- [Deadlock Competitive](https://gamebanana.com/mods/658776) by SHR1KN: on GameBanana. A competitive config built for the March 2026 patch. Ships video settings too.
- [Sidelock](https://gamebanana.com/mods/722944) by sidelock: on GameBanana. Made for Vulkan. The author's license keeps it on GameBanana.

## Server hosting

[Host a Deadlock server](https://sigilmods.app/server-hosting): server.cfg and start line for Deadworks.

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
