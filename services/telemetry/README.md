# Sigil telemetry Worker

Status: deployed at `https://sigil-telemetry.gantchevkaloyan.workers.dev` with every route below,
migrations 0001 to 0012 applied (2026-12-11). Check `npx wrangler d1 migrations list sigil --remote`
before deploying code that reads a new migration's columns. The
desktop client is `deadlock_core::telemetry` (plus `product_data`, `catalog_index` and
`crosshair_library`); it sends only behind the Settings > Privacy switches or a press, except the
public catalog index and crosshair library reads, which carry nothing about the player. The
decisions are ADR 0014 (telemetry), 0017 (product data), 0018 (catalog index) and 0019 (crosshair
library) in `docs/decisions/`; the player-facing description is `docs/privacy.md`.

One Cloudflare Worker, `sigil-telemetry`, owns every opt-in upload Sigil makes, the public catalog
search index and the community crosshair library. There is no analytics third party: usage events
go to Analytics Engine, everything else to D1.

## Endpoints

The catalog routes (`/v1/catalog/...`) are public read routes over the catalog search index and
are described under [Catalog search index](#catalog-search-index-adr-0018).

| Method | Path | Body limit | What it stores |
| --- | --- | --- | --- |
| POST | `/v1/events` | 32 KiB | One Analytics Engine point per allowlisted event. Unknown names are dropped, never stored. |
| POST | `/v1/crash` | 96 KiB | One D1 row per fingerprint, with a repeat count, the kind and the newest log tail. |
| POST | `/v1/diagnostics` | 1 MiB | One D1 row, returns a support code such as `SGL-7K4M-9QZT`. |
| GET | `/v1/identify?sha256=<hex>&size=<n>` | none | Nothing. Reads the hash index. |
| POST | `/v1/hashes` | 4 KiB | Upserts one `mod_hashes` row and counts reports. |
| POST | `/v1/product` | 32 KiB | Help build Sigil records (ADR 0017), raw rows and open-epoch contributions. |
| POST | `/v1/product/delete` | 1 KiB | Deletes one install's raw rows and open-epoch contributions. |
| GET | `/v1/product/related?mod=<id>` | none | Nothing. Co-installed mods above the floor. |
| GET | `/v1/product/health?mods=<id,id,...>` | none | Nothing. Mod health above the floor, at most 40 mods. |
| GET | `/v1/product/fps?gpu=<model>&cpu=<model>&height=<px>` | none | Nothing. Frame rates per config on that hardware class. |
| GET | `/v1/product/rising` | none | Nothing. Up to 50 mods whose installs grew most from one closed week to the next. |
| GET | `/v1/product/admin/search-gaps` | none | Nothing. Owner only, needs `PRODUCT_ADMIN_KEY`. |
| POST | `/v1/crosshairs` | 2 KiB | Publishes a community crosshair (ADR 0019): name, canonical config, token hash. |
| GET | `/v1/crosshairs?sort=used\|new&cursor=` | none | Nothing. 60 visible crosshairs per page, cacheable 5 minutes. |
| POST | `/v1/crosshairs/<id>/delete`, `/use`, `/report` | 256 B | Delete by token; use dedupe and daily caps (2 days), per-crosshair report markers (90 days). |
| GET, POST | `/v1/crosshairs/admin/...` | 2 KiB | Owner only: flagged list, remove, restore, upsert official. |
| POST | `/v1/site/download` | 256 B | From sigilmods.app only (checked by Origin, no app headers): adds one to a per-day counter by system, button, page and country. No visitor id or address. |
| GET | `/v1/site/rating` | none | Nothing. `{count, average, histogram}` of the site's star ratings; public, `Cache-Control: public, max-age=300`, CORS for `https://sigilmods.app`. |
| POST | `/v1/site/rating` | 64 B | From `https://sigilmods.app` only (Origin, JSON, preflight answered on `OPTIONS`): `{stars}` 1 to 5. One row per network per rolling 30 days, a repeat replaces it. See [Site ratings](#site-ratings). |
| GET | `/v1/catalog/tags[?since=<ms>]` | none | Nothing. The catalog search index, or a delta. |
| GET | `/v1/catalog/mod/<id>` | none | Nothing. One mod's file hint, when that flag ran. |

Every request needs `x-sigil-client: 1` and a semver `x-sigil-version`, otherwise 400, except the
two `/v1/site/...` routes, which a browser on sigilmods.app calls and which are admitted by Origin. The limiter
allows 60 requests per 60 seconds per Cloudflare location, keyed by a salted hash of
`cf-connecting-ip`; the salt lives in memory and is replaced at UTC midnight. No address, user
agent, install id or key is stored, and structured log lines carry only method, path, status and
duration.

### Usage events

```json
{
  "installId": "3f2504e0-4f89-41d3-9a0c-0305e82c3301",
  "version": "0.4.1",
  "os": "macos",
  "events": [{ "name": "page:browse", "page": "browse", "ts": 1795000000000 }]
}
```

At most 50 events. `installId` is a random UUID the app makes, not a machine id; only its SHA-256 is
used, as the Analytics Engine sampling index. `os` is `windows`, `macos`, `linux` or `other`. Names
come from `src/events.ts` (20 `page:<screen>` names and 22 actions). `page` is optional and is
dropped when it is not a known screen.

Each stored event is one data point: blobs `[name, page, version, os]`, doubles `[1]`, index the
install id hash. The dataset is `sigil_events` behind the `SIGIL_EVENTS` binding, for example:

```sql
SELECT blob1 AS event, SUM(_sample_interval * double1) AS uses
FROM sigil_events
WHERE timestamp > NOW() - INTERVAL '7' DAY
GROUP BY event
ORDER BY uses DESC
```

### Crashes

`{installId, version, os, message, backtrace, kind?, context?}`. `kind` is `panic` (default),
`unclean_exit` (the app found its session marker at the next start without a panic) or `native` (the
Windows exception filter). `context` is the session's scrubbed log tail, at most 16 KiB; a repeat of
the same fingerprint keeps the newest non-empty one (migration `0002_crash_context.sql`). Scrubbed again on the server (`src/scrub.ts`): home
paths, user names in paths, Steam ids, emails, provider and GitHub keys, bearer tokens, JWTs and the
install id itself. The fingerprint is the first message line plus the first five frames with
addresses, line numbers and columns removed (`src/fingerprint.ts`), so a repeating crash is one row
with `repeats`. Kept 90 days.

### Diagnostics

`{installId, version, os, summary, log}`, 1 MiB. Scrubbed the same way and stored with a support
code from `crypto.getRandomValues` over an alphabet without `0`, `O`, `1` and `I`. Kept 30 days.
The player sends this only by pressing a button.

### Hash index

`POST /v1/hashes` takes the SHA-256 and size of a VPK the app just installed from GameBanana along
with the mod and file ids, and counts one report per install. `GET /v1/identify` returns
`{matches: [{gamebananaModId, fileId, reports}]}` sorted by reports, best first, at most five. A
lookup stores nothing about the caller. Several submissions can ship the same file, so one hash can
map to several mods and the report count decides the order.

## Layout

```text
src/index.ts        routes, handlers, logging
src/cron.ts         the daily job and the 10-minute catalog trigger
src/events.ts       the event and page allowlist
src/body.ts         capped streaming body reader
src/validate.ts     shape validation for every body and query
src/scrub.ts        server side scrubbing
src/fingerprint.ts  crash fingerprints
src/codes.ts        support codes
src/hash.ts         hashing helpers
src/limiter.ts      daily salt and limiter key
src/product.ts      Help build Sigil records (ADR 0017)
src/aggregates.ts   product epochs, the floor and the read routes
src/retention.ts    the cron cleanup
src/site.ts         the website's download counter
src/site-rating.ts  the website's star ratings
src/catalog/        the catalog search index: upkeep, judgments, publish, routes (ADR 0018)
src/crosshairs/     the community crosshair library (ADR 0019)
migrations/         D1 schema, 0001 to 0012 (see Migrations)
test/               Workers runtime tests
```

## Develop and test

```bash
npm ci
npm test                # vitest in the Workers runtime, real D1, Analytics Engine and limiter bindings
npm run typecheck
npm run types           # regenerate worker-configuration.d.ts after a binding change
npm run migrate:local   # apply migrations to the local D1 database
npm run dev             # wrangler dev on a local port
```

Tests use `@cloudflare/vitest-plugin`, the renamed successor to `@cloudflare/vitest-pool-workers`.
The older package pins a workerd binary that refuses a `2026-11-18` compatibility date, so it cannot
run this Worker's configuration. The test API (`cloudflare:test`, `applyD1Migrations`, the pool
options) is the same.

`nodejs_compat` is not enabled: the Worker uses only Workers APIs (`crypto.subtle`, streams,
`fetch`, D1, Analytics Engine).

## Deploy

The owner deploys. Nothing here writes to a game install.

The D1 database `sigil` exists and its id is in `wrangler.jsonc` (local development and the tests
ignore it). A deploy is:

```bash
cd services/telemetry
npx wrangler login                                # once on the machine that deploys
npx wrangler d1 migrations apply sigil --remote   # pending migrations first, before code that reads them
npx wrangler deploy
```

The address is `ENDPOINT` in `rust/crates/deadlock-core/src/telemetry.rs`, recorded in
`docs/privacy.md` and the network allowlist in `docs/architecture.md`.

The cron trigger runs at 03:17 UTC daily: retention first (diagnostics older than 30 days, crashes
older than 90, product contributions older than 21 days, crosshair use and daily network rows
older than 2 days, crosshair report markers older than 90 days, and the network marker of site
ratings older than 30 days, the rating itself kept), then it unlinks the raw product
records of installs that sent nothing for 24 months, then it closes finished weekly product epochs
(7 days, `EPOCH_DAYS`), then it runs the catalog index upkeep. Raw product records and product
totals are otherwise kept (ADR 0017). Analytics Engine retention is Cloudflare's own; query it with
the SQL API.

## Migrations

| Migration | Adds |
| --- | --- |
| `0001_init.sql` | `crashes`, `diagnostics`, `mod_hashes`, `hash_contributors` |
| `0002_crash_context.sql` | the crash kind and the scrubbed log tail |
| `0003_product_data.sql` | `product_events`, `product_contrib`, `product_totals` (ADR 0017) |
| `0004_product_uses.sql` | the health, frame rate and search gap columns and an index |
| `0005_weekly_epochs.sql` | a guard that drops rows numbered under the old 30-day epochs |
| `0006_catalog_tags.sql` | `catalog_mods`, `mod_tags`, `enrich_state` (ADR 0018) |
| `0007_crosshairs.sql` | `crosshairs`, `crosshair_uses`, `crosshair_reports`, `crosshair_daily` and 21 official seeds (ADR 0019) |
| `0008_catalog_facts.sql` | likes, the content-rating flag, a facts change time and a judging failure count on `catalog_mods` |
| `0009_site_downloads.sql` | `site_downloads`, the website's per-day download counter |
| `0010_diagnostic_attachments.sql` | `diagnostic_attachments`, screenshots sent with feedback (30 days) |
| `0011_site_ratings.sql` | `site_ratings`, the website's star ratings: stars, day, network marker |
| `0012_site_rating_created_day.sql` | `site_ratings.created_day`: the day a rating was first counted, for the daily cap on new ratings |

### Site ratings

The "Rate Sigil" row on sigilmods.app (`site/site.js`, `rating_row` in `site/build.py`). Code in
`src/site-rating.ts`, tests in `test/site-rating.spec.ts`, the visitor-facing description in
`docs/privacy.md`.

- A row is `stars` (1 to 5, checked by the table), `day` (UTC, `YYYY-MM-DD`) and `network`: an HMAC
  under the existing `PRODUCT_BUCKET_KEY` of the caller's /24 or /48, labelled
  `sigil-site-rating`, 32 hex. No address, user agent, page or text. Without the key (or one under
  32 characters) the POST answers 503 and stores nothing.
- While `network` is set, a POST from the same network replaces that row's stars and day. The
  daily job sets `network` to NULL 30 days after `day` (the POST also lets go of an expired marker
  itself), so the rating stays and keeps counting, and that network's next rating adds a row.
- The summary is computed from the rows on each GET: nothing is seeded, estimated or cached in D1.
  The site shows the average and adds `aggregateRating` to the home page's structured data only
  from 5 ratings.

Read them (the owner, from this folder):

```bash
npx wrangler d1 execute sigil --remote --command \
  "SELECT stars, COUNT(*) AS n FROM site_ratings GROUP BY stars ORDER BY stars"
npx wrangler d1 execute sigil --remote --command \
  "SELECT day, COUNT(*) AS n, ROUND(AVG(stars), 2) AS avg FROM site_ratings GROUP BY day ORDER BY day DESC LIMIT 30"
curl -s https://sigil-telemetry.gantchevkaloyan.workers.dev/v1/site/rating
```

Watch the per-day count. A sudden jump (many ratings in a day, often all 1 or all 5) is the sign
of someone rating from many networks. One rating per network per 30 days stops casual stacking,
not a determined attacker with many addresses (a VPN, a botnet, a cloud provider's ranges).

If ratings were abused, delete the rows of the affected days and say so on the site if the shown
numbers change noticeably. There is no admin route for this on purpose:

```bash
# the rows of one day
npx wrangler d1 execute sigil --remote --command "DELETE FROM site_ratings WHERE day = '2026-12-24'"
# a full reset (every rating)
npx wrangler d1 execute sigil --remote --command "DELETE FROM site_ratings"
```

Browsers keep the summary up to 5 minutes, so a change shows within that.

### Help build Sigil (product data, ADR 0017)

Before deploying the product routes, set two secrets once. Never put them in the repo or in
`wrangler.jsonc`:

1. `npx wrangler secret put PRODUCT_SALT`: a random string of at least 32 characters (for example
   `openssl rand -hex 32`). It salts the install id hash. Set it before the first deploy of these
   routes and never change it: a new salt makes Delete my data miss older rows.
2. `npx wrangler secret put PRODUCT_BUCKET_KEY`: another random string of at least 32 characters.
   It keys the network bucket. Changing it only starts the buckets of the current epoch over.

Without both secrets (or with one shorter than 32 characters) `POST /v1/product`,
`POST /v1/product/delete` and `GET /v1/product/related` answer 503 `not_configured` and store
nothing. The app keeps its queue within its usual limits and tries again later.

A mistake in the data is fixed by deleting rows from D1, not by deploying a key.

### What players get back

Every answer below is built only from `product_totals`: closed epochs whose key met the floor (10
eligible installs, 6 network buckets, 3 days). No install hash, bucket or single install's value
leaves the Worker. The routes are rate limited like every other route.

- `GET /v1/product/related?mod=<id>`: `{mods: [{modId, installs}]}`, at most 20, damped cosine.
- `GET /v1/product/health?mods=<id,...>`: per mod, from the last 8 closed weekly epochs only (so a
  fixed mod stops carrying old reports): `install` (`failed` installs whose reason
  points at the mod, `attempts` from the same epochs, `reasons`), `broken` per game build
  (`reports`: the strongest of moved, gone, skeleton, turned off after a crash and crash suspect;
  `users`: installs that had the mod on at that build) and `conflicts` (`reports` of overlap or
  conflict pairs, `together`: installs that had both on). Kinds: `health`, `attempt`, `use`,
  `conflict`. The app decides what is strong enough to show (`deadlock_core::product_data`).
- `GET /v1/product/fps?gpu=<model>&cpu=<model>&height=<px>`: `{configs: [{config, version, fps,
  low, installs}]}`. The hardware class is the reduced GPU model and a CPU tier (`cpuTier`: high,
  mid, low, other); `height` picks the bucket (720p, 1080p, 1440p, 2160p). A benchmark is filed
  under kind `fps` with the install's latest `hardware` and `perf_config` records; closing an
  epoch writes the median average and the median 1% low of the eligible installs (`median`,
  `low`) and deletes the per-install values with the rest of the epoch.

- `GET /v1/product/rising`: `{mods: [{modId, recent}]}`, at most 50. Kind `install_day` (from
  `mod_action` installed), one key per mod. The route reads the newest closed week: a mod must meet
  the floor there (`late`); the week before counts when it met the floor too (`early`), else 0.
  Ranked by `((late + 1) / (early + 1)) * late / (late + 10)`, at least 5 late installs. Empty
  until a closed week has data. The `weeks` column from 0004 is no longer written.

### Search gaps (owner only)

Browse searches that found nothing (`search_zero`) or at most 5 mods (`search_few`), above the
same floor. Set the key once; without it (or with one shorter than 32 characters) the route answers
503 and reads nothing, and a wrong key gets 401:

```bash
npx wrangler secret put PRODUCT_ADMIN_KEY   # openssl rand -hex 32; keep it out of the repo
curl -s https://sigil-telemetry.gantchevkaloyan.workers.dev/v1/product/admin/search-gaps?limit=100 \
  -H 'x-sigil-client: 1' -H 'x-sigil-version: 0.1.0' \
  -H "authorization: Bearer $PRODUCT_ADMIN_KEY"
# {"zero":[{"term":"kelvin hat","installs":14}],"few":[{"term":"yamato sword","installs":11}]}
```

### Weekly epochs (migration 0005)

Epochs are 7 days (`EPOCH_DAYS` in `src/aggregates.ts`, the one setting). Contributions live their
week plus 2 days of grace, 21 days at most. Health and related mods read the last 8 closed weeks.
`0005_weekly_epochs.sql` deletes any contribution or total numbered under the old 30-day epochs
(epoch below 1500); the tables were empty when the change landed, so it is a guard.

### Catalog search index (ADR 0018)

A public search index of GameBanana's Deadlock catalog, which the app downloads and matches
locally. Code in `src/catalog/`; the decision and the matcher algorithm are in
`docs/decisions/0018-typesafe-catalog-tags.md`.

- Upkeep runs every 10 minutes (`*/10 * * * *`, upkeep only) and as the last, separately wrapped
  step of the daily job, while the var `CATALOG_INDEX` is `"1"` (the off switch is any other
  value). Each run makes at most 45 outside calls (`RUN_SUBREQUESTS`): GameBanana's newest updates,
  newest uploads and one backfill page, then the public text of changed mods through `Mod/Multi`
  (50 ids a request). A content hash per mod skips page bumps; withdrawn pages leave the index.
  It logs `enrich_run` with mods read, unchanged, withdrawn, judged and failed. No model is called.
- Optional, off by default: `CATALOG_EXPANSION = "1"` (Workers AI proposes search terms, Jev
  checks them) and `CATALOG_FILE_LABELS = "1"` (Jev's main-file hint). Both need the secret
  `TYPESAFE_API_KEY`; expansion also the `AI` binding. Caps: `ENRICH_RUN_MODS` (default 20) mods a
  run, `ENRICH_DAILY_USD` (default 1) a day; `enrich_spend` logs the running totals.
- Public routes, no secret, rate limited like the rest: `GET /v1/catalog/tags` (ETag,
  `Cache-Control: public, max-age=10800`, `?since=<ms>` for a delta with its own string table) and
  `GET /v1/catalog/mod/<id>` (the file hint, when that flag ran).

- The index is version 3: a string table and per-mod ids, with likes, the content-rating flag
  and the added time per mod (`l`, `n`, `a`, from migration 0008). There is no alias or synonym
  table: the curated alias list was removed on 2026-11-25, and the only aliases are generated
  terms that pass their own Jev check. Generated terms equal to a hero name or under 3 characters
  are dropped at publish. A change to the publish logic bumps `INDEX_BUILD`, which rebuilds the
  stored index once on the next run.
- `CATALOG_EXPANSION` is on in `wrangler.jsonc` since 2026-11-25 as the live check of Jev's
  verification, under the $1 daily cap; `CATALOG_FILE_LABELS` is off. Watch runs with
  `npx wrangler tail --format=json | grep enrich_`. Turning a flag on or off is a `wrangler deploy`
  with the var changed in `wrangler.jsonc`.

## The desktop client's side of the contract

`rust/crates/deadlock-core/src/telemetry.rs` is the client. It must keep to this contract:

- every kind (usage events, crash reports, unknown-mod lookup, product data) stays off until the
  player agrees, and diagnostics stay manual;
- the install id is generated once and stored in the app data directory, never a machine id;
- text is scrubbed before sending with the same rules as `src/scrub.ts`, and bodies stay within the
  limits above;
- every request sends `x-sigil-client: 1` and the app version, and a 429 is answered by waiting;
- the hash contribution is written only after a GameBanana install the player asked for.
