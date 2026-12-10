# Deadlock patch diffs (sigilmods.app/patches)

Status: active. Built 2026-12-10. The schedule and the push to `main` are unverified until the
first run on GitHub.

For every Deadlock build that changed hero, ability or item data, the site shows what changed,
old value to new, and marks changes Valve's Steam notes do not mention. It exists to bring
Deadlock players to the site; it does not touch the app.

## Pieces

| Path | What it does |
| --- | --- |
| `scripts/patches/kv3.py` | KeyValues3 text reader (standard library, tested). |
| `scripts/patches/kv1.py` | Localisation file reader (`"lang" { "Tokens" { ... } }`). |
| `scripts/patches/gamedata.py` | One build's `heroes.vdata`, `abilities.vdata`, `generic_data.vdata` and English text into a flat snapshot. |
| `scripts/patches/diff.py` | Two snapshots into changes with labels, units and a better or worse direction. |
| `scripts/patches/notes.py` | Steam BBCode into lines, posts paired with builds by time, the notes check. |
| `scripts/patches/source.py` | GitHub (raw files and the commits API), a local bare clone, and Steam News. Fixed hosts, size caps. |
| `scripts/patches/generate.py` | The job: new builds since `index.json`'s `checked`, writes `site/data/patches/`. |
| `scripts/patches/notify.py` | Optional Discord post, only with the `DISCORD_WEBHOOK_URL` secret. |
| `site/patches.py`, `patches.css`, `patches.js` | The pages, feed, sitemap and llms entries; called from `site/build.py`. |
| `.github/workflows/patch-diffs.yml` | Every 30 minutes: generate (read-only), publish (push to `main`), notify. |

Tests: `cd scripts/patches && python3 -m unittest`.

## Data

- Game files: `SteamTracking/GameTracking-Deadlock`, `game/citadel/pak01_dir/scripts/*.vdata`
  and `game/citadel/resource/localization/citadel_{gc_hero_names,gc_mod_names,heroes,attributes,mods,main}`.
  Builds are the tracking commits; the commit subject starts with the build number (the
  `ClientVersion` in `steam.inf`). History starts on 2024-08-10 (build 5044).
- Hero roster: `m_eHeroDevelopmentState == EHeroDevState_Release` and not disabled; builds before
  2026-09-29 use `m_bPlayerSelectable` instead.
- Items are abilities with `m_eAbilityType = EAbilityType_Item`; cost comes from the tier
  (`generic_data.vdata` `m_nItemPricePerTier`).
- Official notes: `api.steampowered.com` `ISteamNews/GetNewsForApp` for app 1422450. A post is
  paired with the first build with changes from 2 hours before it to 36 hours after it. Many
  builds have no Steam post; the forum changelog blocks automated reads and is only linked.
- Patch id: Valve's calendar day (America/Los_Angeles, as in their post titles) plus the build,
  for example `2026-11-29-6889`. Ids of patches and changes are stable once published.

## The notes check

Conservative on purpose. `not_in_notes` only when no line names the hero, ability or item with
that stat or new value, and no game-wide line covers the stat with a matching value; a game-wide
line about the stat with only a percentage, or a line that names the entity without this stat,
gives `unmatched`. Game-wide data (`general`) is never `not_in_notes`. The page wording is "Not
mentioned in the official notes (automatic check)"; it never claims intent.

## Publishing

The publish job has `contents: write`, applies the generate job's patch file, refuses any path
outside `site/data/patches/`, `site/patches/`, `site/patches.{html,md}`, `site/sitemap.xml` and
`site/llms*.txt`, commits as `github-actions[bot]` and pushes to `main`. Pushes with the default
token start no workflow, so it cannot loop. If a rule on `main` blocks the bot, the job fails with
a clear error and nothing is published.

## Backfill

```bash
git clone --bare --filter=blob:none https://github.com/SteamTracking/GameTracking-Deadlock.git .scratch/patches/src/repo.git
# fetch the needed blobs in batches (git fetch origin <blob ids>), then:
python3 scripts/patches/generate.py --git-dir .scratch/patches/src/repo.git --since 2024-08-01 --max-new 2000
python3 site/build.py
```

## Known limits

- Values are what the data files say. Behaviour coded in the game binary, NPC and map changes
  (`npc_units.vdata`, maps) and visual or sound changes are not covered.
- Labels come from the game's text where it has one; some internal properties have only a
  humanised internal name.
- The better or worse direction is shown only for stats in a fixed list where it is clear.
