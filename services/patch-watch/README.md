# Sigil patch watcher Worker

Status: deployed 2026-12-11 at `https://sigil-patch-watch.gantchevkaloyan.workers.dev`, log-only
(no secrets set). The runbook is [`docs/runbooks/patch-watch.md`](../../docs/runbooks/patch-watch.md).

`sigil-patch-watch` notices a new Deadlock build within seconds: one SQLite-backed Durable Object
polls Steam's live build number (10 s), the SteamTracking mirror head (60 s) and Valve's Steam
posts (60 s), all three every 5 s for 15 minutes after any change. With optional secrets it
starts `patch-diffs.yml` once per new mirror head and posts one Discord message per build. A
cron every minute only keeps the alarm chain alive. `GET /status` is the only route.

It is a separate Worker from `services/telemetry` so that Worker's privacy scope is unchanged.

## Free plan arithmetic (idle day)

- Durable Object requests: 8,640 alarms + 1,440 cron calls = 10,080 of 100,000 (10%); a 15-minute
  burst adds about 90.
- Worker requests: about 1,500 (cron and `/status`) of 100,000, shared with the telemetry Worker.
- Rows written: about 17,500 of 100,000 (one `setAlarm` and one state row per alarm).
- Duration: about 324 GB-s expected of 13,000; 10,800 GB-s even if the object never hibernated.
- Subrequests: at most about 9 per alarm of 50.

The derivation and the sources are in the runbook.

## Commands

```bash
npm ci
npm test              # vitest in the Workers runtime, fake network and clock
npm run typecheck
npx wrangler deploy   # deploys sigil-patch-watch; sets no secrets
npx wrangler secret put GITHUB_DISPATCH_TOKEN      # optional: dispatch
npx wrangler secret put DISCORD_BOT_TOKEN          # optional: Discord
npx wrangler secret put DISCORD_CHANNEL_BUILDS
npx wrangler secret put DISCORD_CHANNEL_PATCHES    # optional
npx wrangler delete   # stop it and remove everything it stored
```

## Files

| Path | What it does |
| --- | --- |
| `src/index.ts` | Worker entry (`/status`, cron) and the `PatchWatcher` Durable Object. |
| `src/watcher.ts` | One tick: poll what is due, dispatch, pair Valve's post, Discord, close builds. |
| `src/schedule.ts` | Idle, burst and back-off intervals. |
| `src/parse.ts` | Version, pkt-line, Atom, Steam events and site index parsers. |
| `src/net.ts` | Fixed hosts, no redirects, timeout, 256 KB body cap. |
| `src/discord.ts` | Templates, escaping, the link and mention check, REST calls. |
| `src/github.ts` | `workflow_dispatch` on `patch-diffs.yml`. |
| `src/store.ts` | SQLite tables: builds, mirror heads, messages, events, state. |
