# Deadlock config builder

> Build a Deadlock FPS config pack in your browser from CompLock and the community configs, with FOV, crosshair, binds and HUD settings. Patch your own gameinfo.gi; nothing is uploaded.

A free Deadlock config generator in your browser: build a pack from CompLock and the community FPS configs, set your field of view, and patch your own gameinfo.gi. Nothing is uploaded.

## How it works

1. Pack: start from CompLock's `gameinfo.gi` or a community config, then switch rows on and off: shadows, draw distance, model detail, effects, field of view, and CompLock's own mods.
2. Advanced: change any single setting, and add a crosshair, binds, mouse, audio, HUD settings and launch options. A pack opens there to fine-tune.
3. Choose your own `gameinfo.gi`. The page patches it in your browser and gives the original back as a backup, with every file in one zip.

## Where the files go

- `gameinfo.gi`: `steamapps/common/Deadlock/game/citadel/gameinfo.gi`. A game update or Steam's file check puts Valve's copy back, so apply it again after an update.
- `video.txt`: `Steam/userdata/<your id>/1422450/local/cfg/video.txt`, or `game/citadel/cfg/video.txt` when that one does not exist. The game rewrites it when you change a graphics setting in game.
- `autoexec.cfg`: `game/citadel/cfg/autoexec.cfg`. The game reads it when it starts.
- Launch options: Steam, Deadlock, Properties, Launch Options.
- `server.cfg`: the Deadworks server's `game/citadel/cfg/` folder, or `./configs/` beside Docker's compose.yaml.

## Questions

### Is this safe for my account?

The configs only change settings the game reads from its own files. Nothing here injects into the game or changes how it plays. Server settings and cheat-protected values are left out.

### Why patch my own gameinfo.gi instead of downloading one?

Your file holds the search paths that make mods load and whatever the last game update changed. The page changes only the lines a config sets and leaves everything else as it was.

### Which configs are here?

CompLock by jcStani and HoppCX (its `gameinfo.gi` under MIT, its mods linked on deadlockconfig.com), community configs from GitHub (OptimizationLock by Sqooky and others, OptiLock by dacooder, GPL-3.0) with every setting shown, the site's own Deadlock Max FPS (gun fix) config, and configs hosted on GameBanana, which link to their page because their authors have not published a licence for copying them.

### Where do the FPS numbers come from?

From CompLock's own benchmarks: jcStani and HoppCX measured each of their rows on one PC against the game without it, and the pack's estimate multiplies the rows that are on the way CompLock's Pack Builder does. Rows from the community configs have no measurement, so they show no number. Your PC will differ.

### Do I need Sigil for this?

No. The files work on their own. Sigil applies the community configs from its Performance page with one press, keeps your edits, puts the config back after a game update and turns it off again. A `gameinfo.gi` patched here carries Sigil's markers, so Sigil recognises it and removes it cleanly.

### Is the unlocked field of view allowed?

The game's own slider stops at 90. The pack writes a wider value to `gameinfo.gi`, as OptiLock's configs do with 100; Advanced can also use Valve's camera override settings in `autoexec.cfg`. Neither is checked against matchmaking rules.

### Can it set up a server?

Server mode writes a `server.cfg` and the start line for a Deadworks server on Windows or with Docker, with remote console off or a strong random password. Sigil's Host tab sets up and runs the server for you.

## Credits and licences

CompLock is by jcStani and HoppCX ([deadlockconfig.com](https://deadlockconfig.com), [Ko-fi](https://ko-fi.com/deadlockconfig)); its `gameinfo.gi` and row texts come from jcStani's Complock-App repository under the MIT licence, its numbers from its benchmarks, and its mods stay on its site. OptimizationLock (Sqooky, Eskay, Piggy, boot, kaizuchanerus) and OptiLock (dacooder and the OptiLock community) are GPL-3.0; each config links to its source at the exact commit, and the patched file names the licence. Deadlock Max FPS (gun fix) builds on OptiLock, OptimizationLock, boot and kaizuchanerus. Setting names, defaults, ranges and descriptions are Valve's, as the game's own data lists them (DumpSource2 through SteamTracking/GameTracking-Deadlock). The page is modelled on cfg.tf, the Team Fortress 2 config generator.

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
