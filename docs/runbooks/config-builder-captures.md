# Captures for the config builder

Status: active. Shot list for the owner; none captured yet. Until a file exists its slot on the page is hatched and says "Capture slot".
Updated: 2026-12-21

## Rules for every shot

- 1920 x 1080 (16:9), PNG, in-game HUD on, no menus open.
- Sandbox or a private lobby, so nothing moves between shots.
- For a pair, do not move the mouse or the hero between "off" and "on": change the setting in the console, wait for it to apply, shoot again.
- Name files as listed. Put them in `site/img/config/`.

## 1. The view (1 shot)

Fills the Field of view and View stretch preview and the crosshair backdrop. The page crops and scales this one picture with the exact maths, so no other FOV shots are needed.

| File | Where | Console |
| --- | --- | --- |
| `view-wide.png` | A straight street with buildings on both sides, an enemy trooper or dummy dead centre at mid range. | `citadel_camera_hero_fov 120`, `r_aspectratio 2.5` |

## 2. Before and after (3 spots, 22 shots)

One stock shot per spot is the "off" side of every pair taken there.

### Spot A: long street, looking down it (9 shots)

Far buildings, grass, a lamp, shadows and a rope or cable in frame.

| File | Console, on top of stock |
| --- | --- |
| `a-stock.png` | none |
| `a-drawdist.png` | `r_farz 4500` |
| `a-textures.png` | `r_texture_stream_max_resolution 1` |
| `a-lowdetailmap.png` | CompLock's Low detail map mod on |
| `a-world.png` | the "Grass, wind and ropes" row on |
| `a-shadows.png` | the "Shadows off" row on |
| `a-lighting.png` | the "Lighting detail" row on |
| `a-brighterlighting.png` | CompLock's Brighter lighting mod on |
| `a-colour-post.png` | `mat_colorcorrection false`, then the "Bloom, fog and blur off" row on (one shot serves both rows) |

### Spot B: close to an enemy hero and a trooper, your own hero in frame (8 shots)

Use a hero with a coat (cloth). Enemy at about 10 metres with its health bar showing.

| File | Console or mod, on top of stock |
| --- | --- |
| `b-stock.png` | none |
| `b-models.png` | the "Model detail" row at Lowest |
| `b-hero.png` | `citadel_player_model_force_highest_lod false` |
| `b-cloth.png` | CompLock's Cloth simulation off |
| `b-glow.png` | the "Glow and outlines" row on |
| `b-hpbars.png` | jcStani's HP Bars on |
| `b-ticklines.png` | `citadel_unit_status_breakpoint_line_small_amt 1000000` |
| `b-hud.png` | HUD++ on |

### Spot C: an ability going off (5 shots)

Stand still and shoot the same frame of the same ability each time (a channelled or looping one is easiest). Fire your gun for the tracer shot.

| File | Console or mod, on top of stock |
| --- | --- |
| `c-stock.png` | none |
| `c-particles-pruning.png` | CompLock's Particle Pruning on |
| `c-particles-detail.png` | the "Particle detail" row on |
| `c-tracers.png` | `r_drawtracers_firstperson 0`, while firing |
| `c-gore.png` | the "Blood, gibs and debris" row on, right after a trooper dies |

## Not needed

Sound stack update cap, No frame rate cap, Camera shake off, Ragdolls off and Animation detail show nothing in a still picture. Their rows have no capture slot.

## Server hosting (1 shot)

| File | Where |
| --- | --- |
| `host-tab.png` | Sigil's Host tab with a server running, its console showing. Any size at 16:10. |

After adding files, run `python3 site/build.py`: it lists what is in `site/img/config/` on the page.
