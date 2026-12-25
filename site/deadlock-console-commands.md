# Deadlock console commands

> Every Deadlock console command and cvar from the game's own files, with defaults, flags and Valve's help text. Search, filter cheat or saved settings, and copy names.

Every console variable and command in Deadlock, read from the game's own files after each update. Search by name or help text, filter by flag, and copy a name with one click.

6,369 entries (4,927 variables, 1,442 commands) in build 6965, read 2026-12-25. The whole list as JSON: https://sigilmods.app/data/cvars.json

## Deadlock gameplay and HUD

- `citadel_ability_preview_path_debug_draw_dt` (default `0.075`): DT for debug drawing ability preview path.
- `citadel_activate_window_on_unpause` (default `false`): If set, brings Citadel to the foreground when unpaused
- `citadel_auto_queue_build` (default `false`): Automatically queue the selected build at game start
- `citadel_brawl_hero_roster`: A comma separated list of hero IDs that hold the currently selected brawl roster heroes
- `citadel_brawl_hero_roster_banned`: A comma separated list of hero IDs that hold the currently banned brawl roster heroes
- `citadel_brawl_hero_roster_high_priority`: A comma separated list of hero IDs that hold the currently high priority brawl roster heroes
- `citadel_brawl_hero_roster_preferred`: A comma separated list of hero IDs that hold the currently preferred brawl roster heroes
- `citadel_brawl_hero_roster_random` (default `false`): Is the brawl hero roster set to random
- `citadel_camera_fade_other_far_dist` (default `100`): While spectating or watching a replay, at this distance non-viewed character's opacity will be at 1
- `citadel_camera_fade_other_near_dist` (default `20`): While spectating or watching a replay, at this distance non-viewed character's opacity will be at citadel_camera_fade_other_near_opacity

## Mouse, keys and controller

- `cam_collision` (default `1`): When in thirdperson and cam_collision is set to 1, an attempt is made to keep the camera from passing though walls.
- `cam_idealdelta` (default `4`): Controls the speed when matching offset to ideal angles in thirdperson view
- `cam_ideallag` (default `4`): Amount of lag used when matching offset to ideal angles in thirdperson view
- `joy_axisbutton_threshold` (default `0.3`): Analog axis range before a button press is registered.
- `joy_movement_stick` (default `false`): Which stick controls movement (0 is left stick)
- `joystick` (default `false`): True if the joystick is enabled, false otherwise.
- `m_pitch` (default `0.022`): Mouse pitch factor.
- `m_yaw` (default `0.022`): Mouse yaw factor.
- `sensitivity` (default `1.25`): Mouse sensitivity.
- `sensitivity_y_scale` (default `1`): Multiplies the mouse Y axis for finer pitch vs yaw aim

## Graphics and frame rate

- `fov_desired` (default `75`): Sets the base field-of-view.
- `fps_max` (default `120`): Frame rate limiter.  0=no limit.  Does not apply to dedicated server.
- `fps_max_tools` (default `120`): Additional frame rate limit while in tools mode and a window other than the game window has focus. Note that fps_max still applies, this only allows the maximum frame rate for tools mode to be lower. 0=no tools specific limit.
- `fps_max_ui` (default `0`): Frame rate limiter while the game UI is displayed.  0=no limit.  Does not apply to dedicated server.
- `r_drawtracers_firstperson` (default `true`): Toggle visibility of first person weapon tracers
- `r_fullscreen_gamma` (default `2.2`): Screen Gamma (only in fullscreen modes)
- `engine_low_latency_sleep_after_client_tick` (default `false`): When r_low_latency is enabled, this moves the low latency sleep on tick frames to happen after client simulation.
- `lb_barnlight_shadowmap_scale` (default `1`): Scale for computed barnlight shadowmap size
- `r_allow_low_gpu_memory_mode` (default `true`): Allow Low GPU Memory mode (i.e. when building maps).
- `r_citadel_disable_particle_lights` (default `false`): Disable particle lights except when explicitly overriden in particle renderer ops.

## Sound and voice

- `cc_delay_time` (default `0.25`): Close caption delay before showing caption.
- `cc_lang`: Current close caption language (emtpy = use game UI language)
- `cc_linger_time` (default `1`): Close caption linger time.
- `cc_subtitles` (default `false`): If set, don't show sound effect captions, just voice overs (i.e., won't help hearing impaired players).
- `cc_vr_caption_speed` (default `1`): 0 = slow, 1 = medium (default), 2 = fast
- `cc_vr_font_size` (default `1`): 0 = small, 1 = med (default), 2 = large
- `cc_vr_width` (default `1`): 0 = narrow, 1 = med (default), 2 = wide
- `snd_gamevoicevolume` (default `1`): Game v.o. volume
- `snd_gamevolume` (default `1`): Game volume
- `snd_musicvolume` (default `1`): Music volume

## Network, demos and spectating

- `demo_flush` (default `false`): Flush writing the demo file every network update
- `rate` (default `80000`): Min bytes/sec the host can receive data
- `spec_centerchasecam` (default `false`): Looks at the target player's center, instead of his eye position, in chase came mode
- `spec_replay_autostart` (default `true`): Auto-start Killer Replay when available
- `tv_nochat` (default `false`): Don't receive chat messages from other SourceTV spectators
- `connect`: Connect to a remote server.
- `connect_hltv`: Connect to a remote HLTV server.
- `demo_goto`: Skips to location in demo.
- `demo_gotomark`: Skips the current demo playback to the marked tick
- `demo_gototick`: Skips to a tick in demo.

## Client

- `cl_auto_cursor_scale` (default `true`): Automatic cursor size scaling.
- `cl_citadel_auto_fire` (default `false`): Shoot continuously, and press Fire to stop or resume shooting
- `cl_citadel_auto_mantle_backward` (default `false`): Mantle automatically when moving backward into a ledge while on the ground
- `cl_citadel_auto_mantle_forward` (default `false`): Mantle automatically when moving forward into a ledge while on the ground
- `cl_citadel_auto_mantle_in_air` (default `false`): Mantle automatically when moving forward or backward into a ledge while airborne
- `cl_citadel_auto_move` (default `false`): Double-tap Move Forward to keep moving forward until Move Forward or Move Back is pressed
- `cl_citadel_auto_move_double_tap_time` (default `0.3`): Max time between Move Forward presses to toggle auto-move
- `cl_citadel_player_voting_poster_current_hero_id` (default `0`): Hero ID to spray
- `cl_cursor_scale` (default `1`): Cursor size scaling factor.
- `cl_hud_telemetry_frametime_poor` (default `100`): Frame time greater than this is considered 'poor'.

## Server and match

- `sv_log_onefile` (default `false`): Log server information to only one file.
- `sv_logbans` (default `false`): Log server bans in the server logs.
- `sv_logecho` (default `true`): Echo log information to the console.
- `sv_logfile` (default `false`): Log server information in the log file.
- `sv_logflush` (default `false`): Flush the log file to disk on each write (slow).
- `sv_logsdir` (default `logs`): Folder in the game directory where server logs will be stored.
- `sv_noclipfriction` (default `4`): Friction during noclip move.
- `sv_pause_on_console_open` (default `false`): 1 = Pause the game when pressing ~ to open the console. CTRL+~ opens the console without pause.
- `sv_skyname` (default `sky_urb01`): Current name of the skybox texture
- `sv_unlockedchapters` (default `1`): Highest unlocked game chapter.

## Developer and debug

- `ai_debug_decisionmaking` (default `false`): Draw sparks on NPCs in their thinks. Sparks at their feet mean they skipped decision making, sparks high above them means they didn't.
- `ai_select_box_alpha` (default `20`): The select box alpha.
- `npc_go_no_arrow` (default `false`): Don't draw the go arrow of selected NPCs
- `developer` (default `0`): Set developer message level.

## Everything else

- `closecaption` (default `false`): Enable close captioning.
- `commentary` (default `false`): Desired commentary mode state.
- `con_enable` (default `false`): Allows the console to be activated.
- `hide_party_code` (default `false`): When set, this will hide the party code in the client
- `input_button_code_is_scan_code_scd` (default `true`): Bind keys based on keyboard position instead of key name
- `mm_prefer_solo_only` (default `false`): Prefer being matched with other solo players when not in a party
- `option_duck_method` (default `false`): Input toggle control
- `panorama_focus_world_panels` (default `false`): when set request key focus when a world panel is enabled
- `panorama_joystick_enabled` (default `true`): Enable panorama joystick input
- `password`: Current server access password

## Questions

### How do I open the console in Deadlock?

Press F7 in game. If nothing opens, add `-console` to Deadlock's launch options in Steam (Deadlock, Properties, Launch Options) and start the game again.

### Which ones work in a normal match?

Most entries without the `cheat` flag. A `cheat` entry needs `sv_cheats 1`, which only a server that allows it accepts, such as your own private lobby. Entries marked `developmentonly` or `hidden` are left out of the list by default: Valve keeps them for its own builds and tools.

### What do the flags mean?

They are the game's own labels. `archive` is saved to your config and kept between launches. `cheat` needs `sv_cheats 1`. `replicated` is set by the server and copied to every player. `userinfo` is sent to the server as part of your player info. `per_user` is kept per Steam account. `release` is meant for the public game.

### How do I run commands every time the game starts?

Put them in `game/citadel/cfg/autoexec.cfg`, one per line. The [config builder](https://sigilmods.app/deadlock-config) writes that file for you, and Sigil's [Autoexec page](https://sigilmods.app/autoexec) edits it with this same list built in.

### Where does this list come from?

From the console lists Valve's game files contain, as the public SteamTracking/GameTracking-Deadlock mirror dumps them for each build. Names, defaults, ranges, flags and descriptions are Valve's, unedited. "Added" is the first build whose dump lists an entry; those dumps start at build 6395 (March 2026), so anything older has no date.

### Why does a command I know not show up?

Check the spelling, then press Everything to include developer-only and hidden entries. Commands that only a server plugin or a mod adds are not in the game's files, so they are not here either.

## Download Sigil

- [Download Sigil for Windows (installer, .exe)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-Setup.exe)
- [Download Sigil for Linux (AppImage, x86_64)](https://github.com/superuserkalo/sigil/releases/latest/download/Sigil-linux-x86_64.AppImage)

A free, open-source mod manager for Deadlock.

## Related pages

- [Autoexec](https://sigilmods.app/autoexec): autoexec.cfg, commands and launch options
- [Config builder](https://sigilmods.app/deadlock-config): FPS configs, crosshair, binds and FOV in your browser
- [Performance](https://sigilmods.app/performance): Community configs, on and off

---

Sigil is a fan project and is not affiliated with Valve. Deadlock is a trademark of Valve Corporation. Mods come from GameBanana and belong to their creators.
