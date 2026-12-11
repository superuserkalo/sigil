/**
 * sigil-patch-watch: sees a new Deadlock build within seconds (docs/runbooks/patch-watch.md).
 *
 * - `PatchWatcher`, one SQLite-backed Durable Object, polls on its own alarm (`watcher.ts`).
 * - The once-a-minute cron only makes sure that alarm chain is alive.
 * - HTTP: `GET /` and `GET /status` return a small JSON status. No other route, no write
 *   endpoint, no CORS. The status names which optional features are on, never a secret.
 *
 * Optional secrets (none are needed to run): GITHUB_DISPATCH_TOKEN, DISCORD_BOT_TOKEN,
 * DISCORD_CHANNEL_BUILDS, DISCORD_CHANNEL_PATCHES.
 */

import { DurableObject } from "cloudflare:workers";
import { SECOND } from "./config";
import { Watcher, type Secrets } from "./watcher";

export type WatchEnv = Env & {
  readonly GITHUB_DISPATCH_TOKEN?: string;
  readonly DISCORD_BOT_TOKEN?: string;
  readonly DISCORD_CHANNEL_BUILDS?: string;
  readonly DISCORD_CHANNEL_PATCHES?: string;
};

const WATCHER_NAME = "main";
/** If a tick throws, try again after this long. */
const RETRY_AFTER_ERROR = 30 * SECOND;

function secretsFrom(env: WatchEnv): Secrets {
  const trim = (value: string | undefined): string | undefined => {
    const t = value?.trim();
    return t ? t : undefined;
  };
  return {
    githubToken: trim(env.GITHUB_DISPATCH_TOKEN),
    discordToken: trim(env.DISCORD_BOT_TOKEN),
    channelBuilds: trim(env.DISCORD_CHANNEL_BUILDS),
    channelPatches: trim(env.DISCORD_CHANNEL_PATCHES),
  };
}

function log(line: Record<string, unknown>): void {
  console.log(JSON.stringify({ at: new Date().toISOString(), ...line }));
}

export class PatchWatcher extends DurableObject<WatchEnv> {
  private readonly watcher: Watcher;
  private running = false;

  constructor(ctx: DurableObjectState, env: WatchEnv) {
    super(ctx, env);
    this.watcher = new Watcher({
      sql: ctx.storage.sql,
      fetch: (request) => fetch(request),
      secrets: secretsFrom(env),
      log,
    });
  }

  override async alarm(): Promise<void> {
    this.running = true;
    let next = Date.now() + RETRY_AFTER_ERROR;
    try {
      next = await this.watcher.tick(Date.now());
    } catch (error) {
      log({ signal: "tick", error: error instanceof Error ? error.message.slice(0, 200) : "unknown" });
    } finally {
      this.running = false;
      // Always schedule the next alarm, so a failing tick never ends the chain.
      await this.ctx.storage.setAlarm(next);
    }
  }

  /** Called by the cron: starts the alarm chain if there is none. */
  async ensureAlarm(): Promise<boolean> {
    if (this.running) return false;
    if ((await this.ctx.storage.getAlarm()) !== null) return false;
    await this.ctx.storage.setAlarm(Date.now() + SECOND);
    log({ signal: "alarm", new: "started by cron" });
    return true;
  }

  async status(): Promise<Record<string, unknown>> {
    return this.watcher.status(Date.now());
  }
}

function stub(env: WatchEnv): DurableObjectStub<PatchWatcher> {
  return env.WATCHER.get(env.WATCHER.idFromName(WATCHER_NAME)) as DurableObjectStub<PatchWatcher>;
}

function json(body: unknown, status: number, extra: Record<string, string> = {}): Response {
  return new Response(JSON.stringify(body, null, 1), {
    status,
    headers: {
      "content-type": "application/json; charset=utf-8",
      "cache-control": "no-store",
      "x-content-type-options": "nosniff",
      ...extra,
    },
  });
}

export default {
  async fetch(request, env): Promise<Response> {
    const { pathname } = new URL(request.url);
    if (pathname !== "/" && pathname !== "/status") return json({ error: "not found" }, 404);
    if (request.method !== "GET") return json({ error: "method not allowed" }, 405, { allow: "GET" });
    return json(await stub(env).status(), 200);
  },

  async scheduled(_controller, env): Promise<void> {
    await stub(env).ensureAlarm();
  },
} satisfies ExportedHandler<WatchEnv>;
