# Showcase captures for the config builder

Status: superseded on 2026-12-21. The seven-step builder no longer reads `site/data/showcase.json`; its capture slots and shot list are in `docs/runbooks/config-builder-captures.md`.
Updated: 2026-12-15

The config builder (`/deadlock-config`) can show a picture, and a short silent loop, on a config
card, on a Settings or HUD row, and behind the field of view picture. Each one comes from an entry
in `site/data/showcase.json` that names files in `site/img/showcase/`. Add the files and the
entry, run the checks, commit: no code changes. A card without an entry draws as it does today.

How the page uses them (`site/configs-showcase.js`):

- The poster is a lazy `<img>`. The clip loads nothing until it plays (`preload="none"`).
- On a computer the clip plays while the card or row is hovered or focused; on a phone while it is
  mostly in view. It pauses off screen.
- With reduced motion turned on in the system, only the poster shows.
- Entries are checked as the page loads. A bad one is left out and named in the browser console;
  `node site/test/configs-showcase.test.cjs` fails on it, and on a file the entry names that is not
  in `site/img/showcase/`.

## Rules for every capture

- Your own captures from the game only. No footage from other sites, streams or videos.
- 16:9. Capture at 2560x1440 (or 1920x1080), deliver at 1280x720.
- In game: the same hero, spot and time of match for every capture in a set, so only the setting
  differs. A bot match (Play, Bot Match) is easiest to repeat.
- Clips: 4 to 6 seconds, 30 fps, no audio, a still or slow camera so the loop does not jump.
- Size: a poster up to about 120 KB, a clip up to about 1.5 MB per format.
- No HUD in config captures (`citadel_hud_visible 0`) unless the capture is about the HUD.
- `alt` text says what the picture shows in one plain sentence.

## The capture list

Priority 1 are the four cards on screen when step 1 opens. Capture all four in one session: a row
where one card has a picture and the other has none looks uneven.

### Config cards (id `config:<config id>`, clip and poster)

Scene for all of them: a bot match, your middle lane, standing at your first Guardian looking down
the lane toward the enemy side, with a hero close to the camera, a wall or building near by and the
far end of the lane in view. That shows the four things the cards name: draw distance, model detail,
textures and colour. Apply each config with Sigil's Performance page, restart the game, record the
same 6 seconds.

| Priority | Id | Config | What the picture should make visible |
| --- | --- | --- | --- |
| 1 | `config:piggy` | Piggy's config (Light) | Close to stock: the reference for the others. |
| 1 | `config:optilock-fps` | OptiLock FPS (Balanced) | Lower draw distance and textures, colour kept. |
| 1 | `config:sqooky` | Sqooky's config (Max FPS) | Draw distance cut: the far end of the lane. |
| 1 | `config:deadlock-max-fps` | Deadlock Max FPS (gun fix) | Your own hero and gun at full detail, everything else cut. |
| 2 | `config:eskay` | Eskay's config | Nothing pops in at distance. |
| 2 | `config:boot` | boot's Max FPS | Shadows and effects cut. |
| 2 | `config:sqooky-max` | Sqooky's Max FPS | Model detail cut. |
| 2 | `config:kaizu` | kaizuchanerus Minimum Spec | The low end, colour kept. |
| 2 | `config:kaizu-extreme` | kaizuchanerus Extreme Low | Colour correction off: darker and greyer. |
| 2 | `config:optilock-community` | OptiLock Community | Ultra low, in a match (its notes say the hideout looks rough). |
| 2 | `config:optilock-potato` | OptiLock Potato | Draw distance culling on top of OptiLock FPS. |
| 2 | `config:optilock-ultra-potato` | OptiLock Ultra Potato | No tracers: record while shooting. |

The ids are the `id` values in `site/data/configs/perf.json`. A GameBanana config (`gb-...`) can
take an entry the same way.

File names: `config-<config id>.webp`, `.webm` and `.mp4`, for example `config-sqooky.webp`.

### Field of view (id `fov`, one still, no clip)

The field of view picture shows the wider of stock and the build's view, with the narrower one
framed inside it, both cut from this one screenshot by the tan(fov / 2) maths. It must be taken at
a known field of view, and wider than anything a player picks.

1. Bot match, the same middle lane spot, a hero and the lane in view, HUD off.
2. Console: `citadel_camera_overrides_enabled 1`, `citadel_camera_override_fov 150`. Leave every
   other `citadel_camera_override_*` value at its default.
3. Take one screenshot at 3840x2160 if the screen allows, else 2560x1440 (the page enlarges the
   middle of it up to 3.7 times for a 90 view, so more pixels stay sharper).
4. Deliver at 2560x1440 as `fov-wide.webp`, and put `"shotFov": 150` in the entry.

The frames show the angle only: the stock camera sits where the hero's camera data puts it, the
unlocked one at the override offsets, so the stock frame is close, not exact.

### Settings and HUD rows (id `set:<convar>` or `set:<convar>=<value>`)

A row looks for the entry with its current value first (`set:<convar>=<value>`), then the one
without. Crop these to the part of the screen they are about, then scale to 1280x720.

| Priority | Id | Capture | Kind |
| --- | --- | --- | --- |
| 1 | `set:citadel_damage_text_cumulative_mode=0` | Shooting a bot for 4 seconds: a number per hit. | clip |
| 1 | `set:citadel_damage_text_cumulative_mode=1` | The same: a running total while dealing damage. | clip |
| 1 | `set:citadel_damage_text_cumulative_mode=2` | The same: the total once damage stops. | clip |
| 2 | `set:citadel_unit_status_show_health_value=true` | An enemy health bar with the number on it. | poster |
| 2 | `set:citadel_unit_status_show_ally_health_value=true` | An ally health bar with the number on it. | poster |
| 2 | `set:citadel_hud_unit_indicators_v2_show_distance=true` | An off-screen indicator with its distance. | poster |
| 3 | `set:cl_hud_telemetry_frametime_show=2` | The frame rate read-out, always shown. | poster |
| 3 | `set:cl_hud_telemetry_ping_show=2` | The ping read-out, always shown. | poster |

The value is written the way the row stores it: `true` or `false` for a switch, the number for a
choice. File names: `set-<convar>-<value>.webp` (and `.webm`, `.mp4` for a clip).

### Pack rows (id `pack:<row>` or `pack:<row>:<version>`)

A Pack mode row that is on looks for the entry of its current version first
(`pack:drawdist:4500`), then the row's (`pack:shadows`). Row ids are those in
`site/data/configs/pack.json` (`shadows`, `drawdist`, `models`, ...) and `cl-<id>` for CompLock's
rows (`cl-particles:reduced`). Our own captures only: CompLock's pictures and clips stay on
deadlockconfig.com unless jcStani and HoppCX give written permission, which goes in the entry's
commit message. File names: `pack-<row>[-<version>].webp`.

| Priority | Id | Capture | Kind |
| --- | --- | --- | --- |
| 1 | `pack:drawdist:4500` | The middle lane from base: the far end fades out early. | poster |
| 1 | `pack:shadows` | A hero in the sun, with and without shadows (two frames side by side). | poster |
| 2 | `pack:models:lowest` | A hero at mid distance, in its simpler model. | poster |
| 2 | `pack:colour` | The same street, darker and greyer. | poster |

## Encoding

`raw.mp4` is your recording, `NAME` the file name without its extension. Start (`-ss`) and length
(`-t`) pick the stretch. `ffmpeg` builds without `libwebp` are common: the poster goes through JPEG
and `cwebp` (`brew install webp`). A `.jpg` poster is accepted too.

```bash
START=00:00:03; LEN=5; NAME=config-sqooky

# Clip, WebM (VP9), 1280x720, 30 fps, no audio
ffmpeg -ss $START -t $LEN -i raw.mp4 -vf "scale=1280:720:flags=lanczos,fps=30" -an \
  -c:v libvpx-vp9 -b:v 0 -crf 36 -row-mt 1 -deadline good "$NAME.webm"

# Clip, MP4 (H.264) for Safari, starts playing before it has all loaded
ffmpeg -ss $START -t $LEN -i raw.mp4 -vf "scale=1280:720:flags=lanczos,fps=30" -an \
  -c:v libx264 -profile:v high -pix_fmt yuv420p -crf 26 -preset slow -movflags +faststart "$NAME.mp4"

# Poster: the clip's first frame, so nothing jumps when the clip starts
ffmpeg -ss $START -i raw.mp4 -frames:v 1 -vf "scale=1280:720:flags=lanczos" -q:v 2 "$NAME.jpg"
cwebp -q 80 "$NAME.jpg" -o "$NAME.webp" && rm "$NAME.jpg"
```

A row capture, cropped to a 1280x720 area around the middle of a 2560x1440 recording first:

```bash
ffmpeg -ss $START -t $LEN -i raw.mp4 -vf "crop=1280:720:(iw-1280)/2:(ih-720)/2,fps=30" -an \
  -c:v libvpx-vp9 -b:v 0 -crf 36 -row-mt 1 -deadline good set-citadel_damage_text_cumulative_mode-1.webm
```

The field of view still:

```bash
ffmpeg -i fov-150.png -vf "scale=2560:1440:flags=lanczos" -q:v 2 fov-wide.jpg
cwebp -q 82 fov-wide.jpg -o fov-wide.webp && rm fov-wide.jpg
```

## The manifest entry

Put the files in `site/img/showcase/` and add one entry per id to `items` in
`site/data/showcase.json`. File names are plain names (lower case letters, digits, `.`, `_`, `-`),
never a path or an address. `w` and `h` are the poster's size in pixels.

```json
{
  "version": 1,
  "items": {
    "config:sqooky": {
      "poster": "config-sqooky.webp",
      "webm": "config-sqooky.webm",
      "mp4": "config-sqooky.mp4",
      "alt": "The middle lane with Sqooky's config: the far end of the lane fades out early.",
      "w": 1280,
      "h": 720
    },
    "set:citadel_unit_status_show_health_value=true": {
      "poster": "set-citadel_unit_status_show_health_value-true.webp",
      "alt": "An enemy health bar with its health number on it.",
      "w": 1280,
      "h": 720
    },
    "fov": {
      "poster": "fov-wide.webp",
      "alt": "The middle lane at a 150 field of view.",
      "w": 2560,
      "h": 1440,
      "shotFov": 150
    }
  }
}
```

`webm` and `mp4` are optional (a poster alone is a still); give both or neither. `shotFov` is
required for `fov` and ignored elsewhere.

## Check and ship

```bash
node site/test/configs-showcase.test.cjs                       # every entry valid, every file there
python3 site/build.py
WIDTHS=1440,1024,390 SHOTS=.scratch/showcase-shots node site/test/configs-layout.run.cjs
```

Look at the pictures in `.scratch/showcase-shots` at all three widths, then commit the files and
`site/data/showcase.json` together.
