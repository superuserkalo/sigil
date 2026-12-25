# Deadlock patch diffs (sigilmods.app/patches)

Status: active. Built 2026-12-10. Coverage rebuilt 2026-12-11 after build 6905 (the holiday
update) was recorded as checked with no page: the generator only knew a few shapes of data and
only made a page for builds with value rows. The schedule and the push to `main` are
unverified until the first run on GitHub.

For every Deadlock build that changed a tracked game file, or that a Steam post from Valve pairs
with, the site shows what changed, old value to new, and marks value changes Valve's Steam notes
do not mention. It exists to bring Deadlock players to the site; it does not touch the app.

## Pieces

| Path | What it does |
| --- | --- |
| `scripts/patches/kv3.py` | KeyValues3 text reader (standard library, tested). |
| `scripts/patches/kv1.py` | Localisation file reader (`"lang" { "Tokens" { ... } }`). |
| `scripts/patches/gamedata.py` | One build's tracked files and English text into a snapshot: semantic values plus the parsed trees. |
| `scripts/patches/diff.py` | Two snapshots into change rows with labels, units, a better or worse direction and a `layer`. |
| `scripts/patches/structdiff.py` | The generic structural diff of two parsed trees, and the internal-noise rules. |
| `scripts/patches/enrich.py` | Patch-level data: `global`, `summary`, `entities`, `counts`, `kind`. |
| `scripts/patches/notes.py` | Steam BBCode into lines, posts paired with builds, the notes check. |
| `scripts/patches/source.py` | GitHub (raw files and the commits API), a local bare clone, and Steam News. Fixed hosts, size caps. |
| `scripts/patches/generate.py` | The job: every build since `index.json`'s `checked`, writes `site/data/patches/`. |
| `scripts/patches/ai.py` | Optional AI analysis of an update (only with `AI_GATEWAY_API_KEY`). |
| `scripts/patches/hero_icons.py` | By hand only: copies hero portraits to `site/img/heroes/` and writes `hero_icons.json`. |
| `scripts/patches/notify.py` | Optional Discord post, only with the `DISCORD_WEBHOOK_URL` secret. |
| `scripts/patches/indexnow.py` | After a publish: sends the changed pages to IndexNow (no secret; see "Search engines"). |
| `site/patches.py`, `patches.css`, `patches.js` | The pages (updates and heroes), feed, sitemap and llms entries; called from `site/build.py`. |
| `.github/workflows/patch-diffs.yml` | Every 30 minutes, and when the patch watcher starts it: generate (read-only), publish (push to `main`), notify. |
| `services/patch-watch/` | The patch watcher Worker: sees a new build within seconds and (with its token) starts this workflow with `wait_for_build`, which waits up to 10 minutes for that build's mirror commit. See [`patch-watch.md`](patch-watch.md). |

Tests: `cd scripts/patches && python3 -m unittest`. `tests/fixtures/build_6905` is cut from the
real 6899 and 6905 files and the holiday post.

## Data

- Tracked game files (`gamedata.DATA_FILES`), in `SteamTracking/GameTracking-Deadlock`,
  `game/citadel/pak01_dir/scripts/`: `heroes.vdata`, `abilities.vdata` (both required),
  `generic_data.vdata`, `npc_units.vdata`, `misc.vdata` and `modifiers.vdata`. A required file
  that does not parse stops the run. An optional file that does not parse is listed on the page
  as "changed, not parsed" and nothing from it is compared.
- English text: `game/citadel/resource/localization/citadel_{gc_hero_names,gc_mod_names,heroes,attributes,mods,main}`
  and older name files. Text gives names and labels; a build that changed only text gets no page
  (`builds.json` says "English text only").
- Builds are the tracking commits; the commit subject starts with the build number (the
  `ClientVersion` in `steam.inf`). History starts on 2024-08-10 (build 5044).
- Hero roster: `m_eHeroDevelopmentState == EHeroDevState_Release` and not disabled; builds before
  2026-09-29 use `m_bPlayerSelectable` instead.
- Items are abilities with `m_eAbilityType = EAbilityType_Item`; cost comes from the tier
  (`generic_data.vdata` `m_nItemPricePerTier`, index = item tier, index 1 is 800 souls).
- Patch id: Valve's calendar day (America/Los_Angeles, as in their post titles) plus the build,
  for example `2026-11-29-6889`. Ids of patches and changes are stable once published.

### Which builds get a page

Every build commit is read (not only the ones that touched a tracked file). A build gets a page
when any of these holds:

1. it changed a tracked data file (even if every row is internal, or the values read the same:
   the page then says so in `files`);
2. a Steam post from Valve pairs with it (see below); a build with no tracked change then gets a
   `notes-only` page with the post.

Every other build is recorded in `site/data/patches/builds.json` with its reason ("no tracked
data file changed", optionally "(English text only)"). No build is marked checked without a page
or a recorded reason.

### Rows

Each change row keeps the published fields and adds `layer`:

- `value`: the semantic rows: hero stats, scaling and boons, ability properties, spirit scaling
  and upgrade tiers, weapons, item stats, tiers and prices, economy tables, and the corrupted
  item downsides (`m_vecCorruptedPenaltyDefs`: when a player corrupts an item, one downside is
  rolled by `m_flRollWeight`; each effect's `m_strBonusPerTier` index is the item tier, and the
  page reads "Corrupted items, Downside: tech cooldown: Ability cooldown reduction, tier 4 items
  -17% to -11%"; a smaller downside is better).
- `mechanic`: the structural diff of everything else in the tracked files that can change how
  the game plays: scalar leaves (path, old, new), keys added or removed, blocks added or removed
  summarised by `_my_subclass_name` or `_class` ("Sticky Bomb: New modifier: sticky bomb bonus
  damage"), names added to name lists. Behaviour flags (`technical`) are also `mechanic`.
- `internal`: plumbing. A path part with one of the words in `structdiff.NOISE_WORDS` (particle,
  sound, vo, music, css, loc, localization, tooltip, icon, image, model, material, anim, colour,
  camera, decal, crosshair, hud, ui, display, glow, hidden, sort, search, render, label, text,
  popular and bucketing for shop suggestion and draft tables, and more), or a value that is a
  resource path or a loc token (`.vpcf`, `.vsnd`, `.vmdl`, `.psd`, `file://`, `#token`,
  `soundevent:` and so on).

Where rows live: playable heroes and their abilities in `heroes`; shop items in `items`;
abilities several heroes bind (parry, dash, mantle) under `general` / `all_heroes`; abilities of
heroes in development under `in_development`; other abilities under `other_abilities`; items not
in the shop under `items_not_in_shop`; `generic_data.vdata` under `game` and `corrupted_items`;
each entry of `npc_units`, `misc` and `modifiers` as its own `general` entity named
"<name> (NPC)", "(map object)" or "(modifier)".

Limits that keep pages readable: a top-level key with more than 25 structural rows in one entity
(5 if all are internal) becomes one row with `count` ("Popular items: 2679 values changed");
after that, more than 60 rows of one layer in one entity end in one "N more ... changes" row.
Both say how much was folded; nothing is dropped without a row. Properties in
`diff.SKIP_PROPS` (internal ability properties) stay left out on purpose.

### Reading rows as a player does (`present.py`)

- Direction: a better or worse `direction` is given only where "for the player of this hero or
  item" means something: hero rows, item rows, shared hero abilities (`all_heroes`), heroes in
  development, other abilities, items not in the shop, and corrupted item downsides. Rows of the
  game, NPCs, objectives and map objects get none (a shorter Rejuvenator drop is not better or
  worse for one player); they carry a neutral `trend` (`up` or `down`). The word rules
  (`diff._LOWER_BETTER`, `_HIGHER_BETTER`, `_AMBIGUOUS`) then only fire on those rows, and
  `diff.LABEL_DIRECTIONS` holds the hand-checked exceptions.
- Labels: game-wide values have hand-written labels (`present.GAME_LABELS`, block names in
  `present.BLOCK_NAMES`: Rejuvenator, objectives, Soul Urn, Unstable Rift, crates, soul share).
  A row whose label is still the file's key path carries `raw_label: true`.
- Clusters: three or more values of one game-wide block added or removed together become one row
  ("Rejuvenator: 8 values removed", `stat` `cluster:<block>:<op>`, `count`) with the raw rows in
  `children` (`id`, `stat`, `label`, `old`, `new`, `unit`). A cluster matches a note line without
  numbers that shares two of its words.
- Units: values are converted to what the game and Valve show. Stamina regen per second is the
  stamina cooldown in seconds (its reciprocal: 0.2222/s is 4.5s); soul share fractions and the
  weapon fractions (move speed while shooting or zoomed, damage at falloff start and end) are
  percent. Time between shots stays as it is (it is what the weapon file sets; fire rate in the
  notes is a percentage of it).
- Upgrades: a T1 to T3 row is the upgrade's own bonus (`m_vecPropertyUpgrades`, `m_strBonus`),
  added to the base for `EAddToBase` (the default) and `EAddToScale`, a multiplier for
  `EMultiplyBase` and `EMultiplyScale`. Such rows carry `is_bonus: true`, `tier`,
  `upgrade_type`, and `old_display` / `new_display` as the game shows them ("+50", "-8s",
  "x1.2"); `text` reads "Warden, Last Stand T2 upgrade: +50 DPS to +40 DPS", "... T3 upgrade no
  longer changes Charge Delay (was +14s)" or "... T1 upgrade now changes Cooldown by -8s". For
  any other upgrade type it says "T2 upgrade value" and claims no more.

### Rows on the page (`site/patches.py`)

The JSON keeps one row per value; the page groups them (`parts_of`, `as_lines`, `headed`). The
Markdown twins keep one line per value with the label as stored.

- Values of one stat that differ only by a tier or a number in the label ("tier 2 items", an
  upgrade's `tier`, "armor 3") are one line with a cell each. A run of such lines gets one header
  row (T1 to T4) when the columns fit; otherwise, and on phones, each cell names itself. A unit of
  more than one character is said with the stat.
- Parts named "Downside: x" (three or more with the same lead) are one part, "Downside".
- Rows that share the first steps of their key path sit under it as a small heading. Labels lose
  the file's type prefixes, the hero's or ability's own name in a block's name, and a bracket that
  repeats it (`label_parts`).
- In General, three or more parts whose only change is the same are that change once and a list of
  names. Entries of a kind (map objects, NPCs, modifiers, heroes in development) with one or two
  changes share one section (`fold_entries`). Internal ids show the English name when some update
  has one, else their words; the id stays in `title`.
- Long values (`SHORT_OLD`, `SHORT_NEW`) go on their own line and break only where `breakable`
  marks it.
- Every change keeps its `id` and `data-n` on its row, cell or name, and every folded entry keeps
  its own id, so old links land; `patches.js` counts and filters by `data-n`.
  `patches_render_test.py` checks that every change of every published patch is on its page.

### Patch JSON (schema 2)

Existing fields stay. Added:

```json
{
 "kind": "data | files-only | notes-only",
 "notes": {"title", "url", "posted", "gid", "lines": ["Valve's own lines"], "checked": true},
 "summary": {"buffed": ["hero_id"], "nerfed": [], "adjusted": [], "added": [], "removed": []},
 "global": [{"id", "label", "section_name", "stat", "unit", "count", "heroes": [], "except": [],
             "old"/"new" or "delta" or "delta_pct", "direction"?, "tier"?}],
 "files": [{"file": "npc_units.vdata", "about": "one line", "status": "changed | changed, not parsed | changed, same values after reading (formatting or order only)"}],
 "entities": {"hero_atlas": {"name": "Abrams", "group": "heroes", "slug": "abrams", "icon": "/img/heroes/abrams.webp"},
              "upgrade_clip_size": {"name": "Extended Magazine", "group": "items", "slug": "extended-magazine", "category": "weapon", "tier": 1, "icon": "/img/items/upgrade_clip_size.webp"}},
 "abilities": {"citadel_ability_sticky_bomb": {"name": "Sticky Bomb", "hero": "hero_bebop", "slot": 1, "icon": "/img/abilities/citadel_ability_sticky_bomb.webp"}},
 "counts": {"...": "as before", "values", "mechanic", "internal", "folded"}
}
```

- `kind`: `data` when any `value` row exists; `files-only` when tracked files changed but only
  mechanic or internal rows (or none) came out; `notes-only` when only a Steam post pairs.
- `notes.checked`: true when the post is patch notes and rows were checked against its lines;
  false for event posts and posts that only link to the forum (shown with their link and lines,
  rows stay `no_notes`). `official_notes` is kept as before (title, url, posted, gid).
- On a row: `layer`, `folded: true` when a `global` line covers it, `note_index` (the index of
  the matching line in `notes.lines`) next to the existing `note` text, `note_ref` (the id of
  the row that shows the same note line), `count` on a folded table row or cluster,
  `children` on a cluster, `trend`, `raw_label`, `ai_label` (optional AI step), and the upgrade
  fields above.
- `summary`: a hero is buffed when its own rows (not folded, not internal) have at least one
  better change, none worse, and rows with a direction are at least half of them; nerfed the
  other way round; any other hero with rows is adjusted. Added and removed come from the hero
  rows "New hero" and "Hero removed".
- `global`: rows of the same base stat or weapon stat on at least 10 heroes and half the roster
  with the same old and new value, else the same difference, else the same percentage.
- `entities.slug`: the name in that build, lowercased with dashes. `icon` only for heroes the
  Locker has art for (`hero_icons.json`).
- `site/data/patches/builds.json`: `{"builds": [{"build", "time", "commit", "patch", "reason"}]}`,
  oldest first.

The key `kind` on a row keeps its old meaning (`changed`, `added`, `removed`); the row category is
`layer`. The note text stays `note`; the line index is `note_index`.

## Official notes and pairing

- `api.steampowered.com` `ISteamNews/GetNewsForApp` for app 1422450, feed
  `steam_community_announcements` only (Valve's own announcements; third-party press feeds are
  dropped by `feedname`).
- Every post pairs, not only patch notes. A post belongs to a build that appeared from 2 hours
  before it to 36 hours after it. Among those it prefers a build with value rows, then a build
  with tracked changes, then (only once the post is 6 hours old, so the real build can still
  appear) a build with no tracked change, which then gets a `notes-only` page. Patch-note posts
  pair first, so an event post never takes their build. One post per build. If a later run moves
  a post from a notes-only page to a better build, that page is removed again (it had nothing
  else).
- A post is patch notes (`notes.is_patch_post`) when tagged `patchnotes`, or titled "update" with
  at least three "x: y" lines, and does not point to "full patch notes" elsewhere.
- Re-checked for 21 days after a build; older pages keep what was decided.

## The notes check

Conservative on purpose. A line about a bug fix, a sound, a visual effect or an animation only
matches a row whose new value it states; a line that is only a name (a heading) matches nothing;
words of the hero, ability or item name do not count as words of the stat; a game-wide line
needs two words of the stat. A line that states "from A to B" (or "A -> B") only matches a row whose
old and new values are A and B (as is, as percent from a fraction, or in minutes); a row that only
shares the stat name stays `unmatched`. One line is shown once: the row whose values it states
(else the first) keeps `note`; other rows it matched get `note_ref` to that row. `not_in_notes` only when no line names the hero, ability or item with
that stat or new value, and no game-wide line covers the stat with a matching value; a game-wide
line about the stat with only a percentage, or a line that names the entity without this stat,
gives `unmatched`. Game-wide data (`general`) is never `not_in_notes`. `mechanic` rows are never
`not_in_notes` either (their labels are the file's words, so a missing line says too little);
`internal` rows are not checked. The page wording is "Not mentioned in the official notes
(automatic check)"; it never claims intent.

## Icons

Ability and item icons: `scripts/patches/game_icons.py` (by hand only) reads the abilities and
items in the patch data, looks them up in deadlock-api's public asset list
(`https://api.deadlock-api.com/v1/assets/items`, pictures on `assets-bucket.deadlock-api.com`),
downloads only those, re-encodes them as 64 x 64 WebP under `site/img/abilities/` and
`site/img/items/`, and writes `scripts/patches/game_icons.json`. 2026-12-11: 496 ability and 189
item icons, about 835 KB; 285 of the 970 abilities and items in the data (mostly internal
or long-removed abilities) have no picture there.
`assets.deadlock-api.com` does not resolve; the `api.` host serves the list. Each section in
`abilities` and each item in `entities` gets `icon` when one exists, abilities their signature
`slot` (1 to 4) and items their `category` and `tier`. The site never loads them from
deadlock-api.

Hero portraits: the Locker's 64 x 64 chip icons (`rust/crates/desktop/assets/locker/hero_portraits/chip-icons`,
Valve's art as Grimoire distributes it; see `docs/provenance.md`), copied to
`site/img/heroes/<slug>.webp` (44 files, about 68 KB) by `scripts/patches/hero_icons.py`, which
also writes `scripts/patches/hero_icons.json` (hero id to path). Run it by hand when a hero is
added; the scheduled job never writes images.

## Search engines and hero pages

- Titles and descriptions come from the data only, so two builds give the same text: the date, the
  heroes the update changed (largest change first when the analysis sized them), the build;
  the description leads with the stored `ai.headline` when there is one, else Valve's post title,
  then the counts. The first line of a page is one plain sentence ("On 29 November 2026 Deadlock
  build 6889 made 189 changes to 44 heroes.").
- A `files-only` update with no Steam post and fewer than 5 `mechanic` rows
  (`patches.THIN_MECHANIC`) is `noindex,follow` and left out of the sitemap: about 150 pages that
  say only "a build changed these files". They stay linked from the index, the feed and the
  neighbouring updates.
- Hero pages, `/patches/hero/<slug>` (and `.md`): every update that changed one hero, newest first,
  grouped by year, with the hero's own rows and the changes it shared with most heroes. The slug is
  the hero's newest name; the index lists every hero under "Changes by hero", and each hero
  section of an update links to its hero page. Internal values stay on the update's page.
- Undocumented changes, `/patches/undocumented` (and `.md`, built 2026-12-11 at the owner's
  request): every row marked `not_in_notes` in an update whose post was checked, each linking to
  its row on the update's page, and every update with no Steam post that changed a hero or item
  value (`value` layer), newest first by month, the newest 3 months open (`UNDOC_OPEN_MONTHS`).
  Wording rule (owner's decision): "undocumented" appears only in the page's title, h1 and the
  one link from `/patches`, and means "not in Valve's published notes"; the page names "hidden,
  stealth or shadow changes" once in running text as players' words and never implies intent.
  Its context line is counted from the data (how many of these updates changed five values or
  fewer, how many builds have no Steam post). The forum is not read, and the page says so. Rows on
  the patch pages keep "Not in notes".
- JSON-LD: `TechArticle` and a `Dataset` (the patch JSON as its distribution) per update,
  `CollectionPage` and `Dataset` (index JSON and feed) on `/patches`, `CollectionPage` per hero
  and on `/patches/undocumented`.
- IndexNow: `site/<key>.txt` holds a public key (that is how the protocol proves the site asked).
  The notify job, only after a publish, runs `indexnow.py`: it turns the published paths into
  URLs (update pages, hero pages, `/patches`, `/patches/undocumented`), drops pages marked noindex, waits up to 8 minutes
  for the newest page to be live, and posts them to `api.indexnow.org` (Bing and the other
  engines that take part; Google does not). A failure prints one line and never fails the job.

## Publishing

The publish job has `contents: write`, applies the generate job's patch file, refuses any path
outside `site/data/patches/` (this covers `builds.json`), `site/patches/` (and `site/patches/hero/`), `site/patches.{html,md}`,
`site/sitemap.xml`, `site/llms*.txt`, and the console command index (`site/data/cvars.json`,
`site/deadlock-console-commands.{html,md}`), commits as `github-actions[bot]` and pushes to `main`.
`site/img/heroes/` is not on the list on purpose. Pushes with the default token start no
workflow, so it cannot loop. If a rule on `main` blocks the bot, the job fails with a clear
error and nothing is published.

## Console command index (sigilmods.app/deadlock-console-commands)

The same generate job runs `scripts/cvars/generate.py` (tests: `cd scripts/cvars && python3 -m
unittest`). It reads `DumpSource2/convars.txt` and `DumpSource2/commands.txt` at every mirror
commit that touched them since the last run (`history` in `site/data/cvars.json`) and keeps each
entry's name, default, range, flags and Valve's help text, plus `added` (first build whose dump
lists it) and `changed` (last build that changed its default, range, flags or help; `was` holds
the old default). The dumps start at build 6395 (March 2026); entries already there have no
`added`. The step has `continue-on-error`: a list that does not parse keeps the old index and the
patch diffs still publish. `python3 scripts/cvars/generate.py --rebuild` reads the whole history
again (about 80 files, under a minute). The page is `site/console_index.py`, `console.js` and
`console.css`.

## Backfill

```bash
git clone --bare --filter=blob:none https://github.com/SteamTracking/GameTracking-Deadlock.git .scratch/patches/src/repo.git
# fetch the blobs of the tracked files in one go (no lazy fetch during the run):
git --git-dir=.scratch/patches/src/repo.git -c fetch.negotiationAlgorithm=noop fetch origin \
  --no-tags --no-write-fetch-head --filter=blob:none --stdin < missing-blob-ids.txt
python3 scripts/patches/generate.py --git-dir .scratch/patches/src/repo.git --since 2024-08-01 --max-new 2000
python3 site/build.py
```

Only tracked files are re-read for a build that touched them; the rest reuse the parsed tree of
the build before. A full rebuild of all 931 builds takes about 10 minutes.

## Optional AI analysis (`scripts/patches/ai.py`)

Off unless `AI_GATEWAY_API_KEY` is set (the repository secret of the same name, passed only to
the generate step; the publish job never sees it). Without a key the generator does exactly
what it did before and keeps every `ai` block already stored.

- One model, `PATCH_AI_MODEL`, default `anthropic/claude-haiku-5.5`, through
  `https://ai-gateway.vercel.sh/v1/chat/completions` with the standard library (`urllib`).
  `max_tokens` 12000 (cheap models reason first; a small budget cuts the reply off), timeout
  150 s. Anthropic models get no `response_format`; the JSON object is taken from the reply
  text. Other models get JSON mode.
- The prompt is the owner's (`ai.SYSTEM`): the model is the balance analyst, the + / - / ?
  markers are rough automatic tags it judges for itself, it commits to buff or nerf when one
  side clearly outweighs, and its game knowledge is for judging changes, not adding new ones.
- Code computes, the model words. The input (`ai.compact_input`) is `VALVE NOTES:` (Valve's own
  lines, always when they exist) and `DATA:`: the `global` lines as `GAME-WIDE` facts
  (identical changes, percentage ranges, the boon break-even), then every row not folded into
  them, one line each ("who | ability | stat: old -> new (percentage) | + / - / ?"), the same
  change on several heroes as one line, three or more values added to one ability as one count
  line. Internal rows stay out.
- Output, stored as `ai` in the patch JSON:

  ```json
  "ai": {"model": "anthropic/claude-haiku-5.5", "prompt_version": 1, "input_hash": "sha256 hex",
         "generated": "2026-12-11T12:00:00Z",
         "headline": "at most 90 characters", "summary": "2 or 3 sentences",
         "game_wide": "one sentence, may be empty",
         "heroes": [{"id": "hero_baba", "hero": "Baba", "verdict": "buff | nerf | mixed",
                     "size": "small | medium | large", "rules": "buff | nerf | mixed | unknown",
                     "why": "at most 130 characters, may be absent"}],
         "tokens": {"input": 7300, "output": 7100}}
  ```

  The model's verdict is the verdict: with a block, `summary` (the hero chips) is built from
  `ai.heroes` (heroes it did not judge keep the rules' list; added and removed heroes always
  come from the rules), and `summary_rules` keeps the rules-only lists. `rules` on each hero is
  what the automatic tags say, so disagreements are visible; the run log counts them. Pages
  label the block "Summary written automatically from the data" with `ai.model`.
- Factual guards only, in code (`ai.validate`): exact shape and length caps; an entry for a
  name that is not a hero of the update is dropped (the model once listed "Haunt"); every number written appears in the input (data or
  Valve's lines), else the whole block is dropped; an explicit "A to B" pair in a reason must be
  a pair in the input in that order, else that one reason is dropped (also a reason over 130
  characters); no links, HTML or markdown (whole block). Control characters are stripped and
  em dashes become commas.
- Cache: `input_hash` is sha256 of the model, `PROMPT_VERSION` and the input. A block with the
  same hash is never asked again, so a rebuild bills nothing and changes nothing. Bump
  `PROMPT_VERSION` to regenerate.
- Limits: `--max-ai N` calls per run (default 5, summaries of the newest data patches first, then
  plain labels; `--ai-workers N` runs up to 16 at a time, the result does not depend on it; a
  backfill passes a larger
  number). One retry, only for a network failure. Any error, timeout or non-JSON reply logs one
  line and the run goes on without a block.
- Privacy: the request carries only public game data and Valve's public notes, no `user` field
  and no name of this project, the site or the repository. The key is never printed or written.
  For a run by hand: `AI_GATEWAY_API_KEY="$(cat ~/.config/sigil/ai-gateway.key)" python3 ...`.
- Plain labels: rows with `raw_label` (and clusters) can get an `ai_label` from the same model in
  a second, smaller call per patch (`ai.plain_labels`, prompt `ai.LABEL_SYSTEM`): the raw key
  paths, the mechanical label, old and new values and Valve's lines go in, one plain label per
  row comes out (at most 80 characters, numbers only from the input, no markup; one bad label
  drops the set). Stored beside `label`, never instead of it; hand-written labels win and the
  mechanical label is the fallback. Cached by its own `ai_labels.input_hash`; counts toward
  `--max-ai`.
- Directions: labels whose direction is clear but which the word rules cannot tell are listed
  by hand in `diff.LABEL_DIRECTIONS` ("Headshot damage taken", "Health Cost", "Arming
  Duration", "Time To Max Debuff": lower is better); `generate.refresh_directions` applies new
  entries to stored rows. The decision model `typesafe-ai/jev` was tested live on 2026-12-11 on
  ten such labels: it leaned the right way on most but never reached 0.9 ("Arming Duration"
  0.20, "Health Cost" 0.20, "Time To Max Debuff" 0.16, "Headshot damage taken" 0.18 for "higher
  is better"; "Card Summon Rate" 0.49), so it is not used.
- Cost: see "AI cost" below.

## Known limits

- Values are what the data files say. Behaviour coded in the game binary, maps, and files outside
  the tracked set (`music_data.vdata`, `light_styles.vdata`, `snow_carvers.vdata` and others)
  are not covered.
- Labels come from the game's text where it has one; structural rows use humanised internal
  names ("Hold extension time").
- The better or worse direction is shown only for stats in a fixed list where it is clear, and
  for corrupted item downsides (a smaller downside is better).
- The noise word list is a judgement; a gameplay key with a noise word in its name ("display",
  "text") lands under internal. Rows are kept either way.
