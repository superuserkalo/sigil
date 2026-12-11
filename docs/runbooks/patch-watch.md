# Patch watcher (sigil-patch-watch)

Status: active. Deployed 2026-12-11 at `https://sigil-patch-watch.gantchevkaloyan.workers.dev`,
log-only: no secrets are set, so it starts no workflow and posts nothing to Discord. The Discord
and dispatch paths are tested against a mocked network only, never against the real services.

A small Cloudflare Worker that notices a new Deadlock build within seconds, records when each
public signal showed it, and (once switched on) starts the patch page build at once and posts to
Discord. It is separate from the telemetry Worker on purpose, so that Worker's privacy scope stays
as it is. Code: `services/patch-watch/`. The page build it starts is described in
[`patch-diffs.md`](patch-diffs.md).

## What it does

One SQLite-backed Durable Object (`PatchWatcher`) polls on its own alarm and reschedules itself.
A cron trigger every minute only checks that the alarm chain is alive and restarts it if not.

Signals (all public and anonymous, `User-Agent: patch-watch`, no credentials):

| Signal | URL | Idle | Burst |
| --- | --- | --- | --- |
| Live build number | `api.steampowered.com/IGCVersion_1422450/GetClientVersion/v1/` (`active_version`) | 10 s | 5 s |
| Game file mirror head | `github.com/SteamTracking/GameTracking-Deadlock.git/info/refs?service=git-upload-pack` (`refs/heads/master`) | 60 s | 5 s |
| Valve's posts | `store.steampowered.com/events/ajaxgetpartnereventspageable/?clan_accountid=0&appid=1422450&offset=0&count=5&l=english` | 60 s | 5 s |
| The site's patch index | `sigilmods.app/data/patches/index.json`, with `If-None-Match` | 20 s, only while a build waits for its page | same |

Read once per new mirror head: `github.com/SteamTracking/GameTracking-Deadlock/commits/master.atom`,
for the commit subject, which starts with the build number. `ISteamNews/GetNewsForApp` is not
used: it answers with `Expires` one hour ahead.

- Burst mode: when any of the three public signals changes, all three are polled every 5 s for
  15 minutes, then back to idle.
- A version change counts only when two consecutive reads agree. The first differing read starts
  burst mode so the second read comes 5 s later.
- The mirror head is an independent trigger, so a build that keeps the same version number is
  still seen.
- Politeness: on a 429, a 5xx, a network error or an unreadable answer the interval for that
  signal doubles per failure, capped at 10 minutes; `Retry-After` is honoured (capped at one
  hour). Nothing is polled faster than the intervals above.
- Untrusted input: every body is read with a 256 KB cap, types and sizes are checked, nothing is
  evaluated, redirects are never followed, and requests go only to a fixed host list. When five
  posts are over the cap, it asks for the newest one only. The site index is read object by
  object, so a body cut at the cap still yields the newest entries.

### On a new build

Each step is idempotent and resumes on the next alarm if it stopped.

1. Record first-seen times per signal (`version_seen_at`, `mirror_seen_at`, `notes_seen_at`,
   `site_seen_at`). This log is itself a result: it shows how the version endpoint leads or lags
   the mirror and Valve's post.
2. Dispatch: when the mirror head moves to a commit whose subject starts with a build number,
   call `workflow_dispatch` on `patch-diffs.yml` of `superuserkalo/sigil` (ref `main`,
   input `wait_for_build`) once per mirror SHA, at most one call every 2 minutes, at most 5
   attempts, honouring `Retry-After` and GitHub's rate-limit headers. Without
   `GITHUB_DISPATCH_TOKEN` it logs "dispatch skipped, no token".
3. Discord (only with the secrets below; otherwise it logs "would post" and "would edit" with the
   first line of the message): one message per build in the builds channel, edited as it fills
   in:
   - stage 1: "Deadlock build N is live" with a relative timestamp;
   - stage 2: Valve's post title linked to its Steam page and the first lines of the post, only
     for a post of type 12 or 13 whose `posttime` is from 2 minutes before to 10 minutes after
     first detection;
   - stage 3: once `index.json` lists the build, the change counts from that entry and one link to
     `https://sigilmods.app/patches/<id>` (in angle brackets, so Discord adds no preview).
   The patches channel gets its message only when there are notes or value changes.
4. A build stays open for two hours: Valve's edits to the post (`updatetime`) are applied, then
   the build is closed.

### Discord rules

- Fixed templates, plain text and at most one embed. No text written by a model.
- `allowed_mentions: {parse: []}` on every message.
- Text from Steam is escaped: control and invisible characters removed, every link and invite
  removed, every markdown character escaped, `@` broken with a zero-width space, lengths capped.
- Links only to `store.steampowered.com`, `steamcommunity.com` and `sigilmods.app`; a final check
  refuses to send any message that breaks a rule (it is logged as blocked).
- At most 2 edits per message, at least 60 s apart (Discord throttles edits on published
  announcement messages). The second edit waits for the final state: the page is out, or 90
  minutes have passed. A later change is logged as "edit cap reached".
- Publish (crosspost) once after the first post. At most 8 publishes per hour per channel; past
  that, the new build takes over the previous message and edits it instead.
- Rate limits: `Retry-After`, `retry_after` and `X-RateLimit-Remaining` / `Reset-After` are
  honoured; after a 4xx that a retry will not fix, a build gives up on Discord after 3 failures.

## Free plan arithmetic

Checked against Cloudflare's docs on 2026-12-11: Workers Free has 100,000 Worker requests a day
per account (shared with `sigil-telemetry`), 50 subrequests and 10 ms CPU per Worker invocation,
and 5 cron triggers per account. Durable Objects on Free are SQLite only: 100,000 requests a day
(each alarm counts as one), 13,000 GB-s of duration a day, 5 million rows read and 100,000 rows
written a day (each `setAlarm` is one row written), 5 GB stored. Duration is billed while the
object runs or sits in memory without being able to hibernate; an object with no pending timer,
I/O or connection can hibernate, and the fetch timeout is cleared after every call for that
reason. A Durable Object alarm may run 15 minutes and has 30 s of CPU.

One day in idle mode:

| Item | Count per day | Allowance | Share |
| --- | --- | --- | --- |
| Alarms (one every 10 s) | 8,640 | | |
| Cron runs (each one Worker request and one Durable Object call) | 1,440 | 5 cron triggers (this is the third in the account) | |
| Durable Object requests (alarms plus cron calls) | 10,080 | 100,000 | 10% |
| Worker requests (cron plus `/status`) | about 1,500 | 100,000, shared with telemetry | 1.5% |
| Rows written (one `setAlarm` and one state row per alarm, plus a few events) | about 17,500 | 100,000 | 18% |
| Rows read (state, open builds, pending heads per alarm) | about 50,000 | 5,000,000 | 1% |
| Duration, expected (about 0.3 s of wall time per alarm at 128 MB) | about 8,640 x 0.3 s x 0.125 GB = 324 GB-s | 13,000 | 2.5% |
| Duration, worst case (in memory all day) | 86,400 s x 0.125 GB = 10,800 GB-s | 13,000 | 83% |
| Subrequests per alarm | at most about 9 (3 polls, Atom, site, dispatch, 3 Discord calls) | 50 | |

Each burst adds about 90 alarms (15 minutes at 5 s instead of 10 s), so even 10 bursts a day
stay under 11,000 Durable Object requests. Requests to others per idle day: 8,640 to Steam's Web
API (its terms allow 100,000), 1,440 to the Steam store, 1,440 to GitHub's git endpoint.

## Switching on the dispatch

1. Merge the `patch-diffs.yml` change first: GitHub refuses a dispatch with an input the
   workflow on `main` does not declare (`wait_for_build`).
2. On GitHub: Settings, Developer settings, Personal access tokens, Fine-grained tokens, Generate
   new token. Resource owner `superuserkalo`; Repository access: Only select repositories,
   `superuserkalo/sigil`; Repository permissions: Actions, Read and write (GitHub adds Metadata,
   read-only, to every fine-grained token). Nothing else. Pick an expiry and note it.
3. `cd services/patch-watch && npx wrangler secret put GITHUB_DISPATCH_TOKEN` and paste it.
4. `/status` then shows `"dispatch": true`. The next mirror head starts `patch-diffs.yml` (a
   `workflow_dispatch` run in the Actions tab), and the event log says "patch-diffs.yml started
   for build N".

The generate job stays read-only and publish stays the only job with `contents: write`. The
wait step reads the mirror's newest commit subjects with the job's own token and checks the input
is a build number before using it.

## Switching on Discord

1. A Discord server of our own with Community enabled (Announcement channels need it), and two
   Announcement channels, for example `#deadlock-builds` and `#deadlock-patches`.
2. Discord Developer Portal: New Application, then Bot: Reset Token and copy it. Turn off Public
   Bot so only the owner can add it. No privileged intents.
3. OAuth2 URL Generator: scope `bot`; permissions View Channel, Send Messages and Embed Links
   (permissions integer 19456). Open the URL and add the bot to our own server only. Manage
   Messages is not needed: Discord's Crosspost Message endpoint needs only Send Messages for the
   bot's own messages. Discord's permission page describes Embed Links only for links that are
   auto-embedded; it is granted so the one embed shows for certain.
4. Discord settings, Advanced, Developer Mode on; right-click each channel, Copy Channel ID.
5. In `services/patch-watch`:
   `npx wrangler secret put DISCORD_BOT_TOKEN`, `npx wrangler secret put DISCORD_CHANNEL_BUILDS`,
   and optionally `npx wrangler secret put DISCORD_CHANNEL_PATCHES`.
6. `/status` then shows `"discord": true` (and `"discord_patches": true`). The next build posts.

Removing a secret (`npx wrangler secret delete <NAME>`) switches that feature off again.

## Reading /status

`GET /` or `GET /status` returns JSON: the current build (`build`), the mirror head, `mode`
(`idle` or `burst`), per signal the last poll, last success, next poll, HTTP status, error and
failure count (`polls`), the five newest builds with first-seen times per signal, Valve's post
time, the page id and the dispatch time (`builds`), the last 20 events, and `features` (booleans
for dispatch, Discord, the patches channel). No secret and no channel id is ever in it. There is
no other route and no write endpoint.

To compare signals for a build, read `builds[].first_seen`: `version` is the first read of the
new number, `mirror` when the mirror head moved, `notes` when the post was first seen, `site` when
the page was listed. Older builds stay in the Durable Object's `builds` table.

## Deploying

`cd services/patch-watch && npm ci && npx wrangler deploy`. On the first deploy (2026-12-11) the
cron took about 10 minutes to fire for the first time; until then `/status` shows no polls. After
that the alarm chain runs on its own, and a redeploy keeps the stored state.

## Stopping it

`cd services/patch-watch && npx wrangler delete`. That removes the Worker, its cron and its
Durable Object with everything it stored. Deleting only the secrets keeps it watching but
log-only.

## What it stores

In the Durable Object's SQLite database only: one row per build (build number, first-seen times,
mirror SHA, Valve's post id, title, short excerpt and times, the page id and counts, dispatch
time, our own Discord message ids), one row per mirror head (SHA, subject, dispatch state), our
own Discord messages (id, which of our two channels, edit and publish bookkeeping, the last text
sent), the poll state, and an event log capped at 2,000 rows. All of it is public game data or
our own bookkeeping: no personal data, no IP address, no Discord server or user id. Channel ids
live only in secrets. Workers Logs get one JSON line per event with the same fields as the event
log.

## Tests

`cd services/patch-watch && npm test` (vitest in the Workers runtime, run by CI next to the
telemetry Worker). The watcher takes its fetch function as a parameter; the tests use a fake
network and a fake clock and never reach the internet.
