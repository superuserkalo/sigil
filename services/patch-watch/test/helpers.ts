import { env } from "cloudflare:workers";
import { runInDurableObject } from "cloudflare:test";
import { Watcher, type Secrets } from "../src/watcher";

export const T0 = Date.UTC(2026, 11, 11, 12, 0, 0);
export const SHA_A = "a".repeat(40);
export const SHA_B = "b".repeat(40);
export const SHA_C = "c".repeat(40);
export const CHANNEL_BUILDS = "111111111111111111";
export const CHANNEL_PATCHES = "222222222222222222";
export const LIVE_SECRETS: Secrets = {
  githubToken: "test-github-token",
  discordToken: "test-discord-token",
  channelBuilds: CHANNEL_BUILDS,
  channelPatches: CHANNEL_PATCHES,
};

export function pkt(line: string): string {
  return (line.length + 4).toString(16).padStart(4, "0") + line;
}

export function advertisement(sha: string): string {
  return (
    pkt("# service=git-upload-pack\n") +
    "0000" +
    pkt(`${sha} HEAD\0multi_ack thin-pack symref=HEAD:refs/heads/master agent=git/test\n`) +
    pkt(`${sha} refs/heads/master\n`) +
    "0000"
  );
}

export type SteamEvent = {
  gid: string;
  title: string;
  type?: number;
  post: number;
  update?: number;
  body?: string;
};

export function steamEvent(e: SteamEvent): Record<string, unknown> {
  return {
    gid: e.gid,
    event_name: e.title,
    event_type: e.type ?? 12,
    announcement_body: {
      gid: `${e.gid}1`,
      headline: e.title,
      posttime: String(Math.floor(e.post / 1000)),
      updatetime: String(Math.floor((e.update ?? e.post) / 1000)),
      body: e.body ?? "[list][*]Abrams: Siphon Life damage reduced from 40 to 35[/list]",
    },
  };
}

export type SiteFixture = { id: string; build: number; changes: number; heroes: number; items: number; values: number; not_in_notes: number };

export type Recorded = { t: number; method: string; url: string; headers: Record<string, string>; body: string };

type Handler = (request: Request, body: string) => Response | Promise<Response> | null;

/** A fake internet: the four public signals, the site index, Discord and GitHub. */
export class FakeNet {
  version = 6909;
  mirror = SHA_A;
  subjects = new Map<string, string>([[SHA_A, "6909 | 16 files | M DumpSource2/x"]]);
  events: Record<string, unknown>[] = [];
  site: SiteFixture[] = [];
  siteVersion = 1;
  calls: Recorded[] = [];
  /** The fake time of the current tick; recorded with each call. */
  clock = 0;
  private overrides: { match: (url: URL, method: string) => boolean; handler: Handler }[] = [];
  private nextMessage = 900000000000000000n;

  on(match: (url: URL, method: string) => boolean, handler: Handler): void {
    this.overrides.unshift({ match, handler });
  }

  clearOverrides(): void {
    this.overrides = [];
  }

  count(predicate: (call: Recorded) => boolean): number {
    return this.calls.filter(predicate).length;
  }

  readonly fetch = async (request: Request): Promise<Response> => {
    const url = new URL(request.url);
    const body = request.method === "GET" ? "" : await request.text();
    const headers: Record<string, string> = {};
    request.headers.forEach((value, name) => {
      headers[name] = value;
    });
    this.calls.push({ t: this.clock, method: request.method, url: request.url, headers, body });
    for (const override of this.overrides) {
      if (override.match(url, request.method)) {
        const response = await override.handler(request, body);
        if (response !== null) return response;
      }
    }
    return this.default(url, request, body);
  };

  private default(url: URL, request: Request, _body: string): Response {
    const json = (value: unknown, status = 200, extra: Record<string, string> = {}): Response =>
      new Response(JSON.stringify(value), { status, headers: { "content-type": "application/json", ...extra } });
    if (url.hostname === "api.steampowered.com") {
      return json({ result: { success: true, min_allowed_version: this.version, active_version: this.version } });
    }
    if (url.hostname === "github.com" && url.pathname.endsWith("/info/refs")) {
      return new Response(advertisement(this.mirror), { headers: { "content-type": "application/x-git-upload-pack-advertisement" } });
    }
    if (url.hostname === "github.com" && url.pathname.endsWith("master.atom")) {
      const entries = [...this.subjects.entries()]
        .reverse()
        .map(
          ([sha, subject]) =>
            `<entry>\n<id>tag:github.com,2008:Grit::Commit/${sha}</id>\n<title>\n        ${subject}\n    </title>\n</entry>`,
        )
        .join("\n");
      return new Response(`<?xml version="1.0"?><feed>${entries}</feed>`);
    }
    if (url.hostname === "store.steampowered.com") {
      return json({ success: 1, events: this.events });
    }
    if (url.hostname === "sigilmods.app") {
      const etag = `"site-${this.siteVersion}"`;
      if (request.headers.get("if-none-match") === etag) return new Response(null, { status: 304, headers: { etag } });
      const patches = this.site.map((s) => ({
        id: s.id,
        build: s.build,
        counts: { changes: s.changes, heroes: s.heroes, items: s.items, values: s.values, not_in_notes: s.not_in_notes },
      }));
      return json({ schema: 2, patches }, 200, { etag });
    }
    if (url.hostname === "discord.com") {
      this.nextMessage += 1n;
      return json({ id: String(this.nextMessage) });
    }
    if (url.hostname === "api.github.com") {
      return new Response(null, { status: 204 });
    }
    return new Response("not found", { status: 404 });
  }
}

let counter = 0;

/** Runs `body` with a watcher on a fresh Durable Object (its own SQLite database). */
export async function withWatcher<R>(
  net: FakeNet,
  secrets: Secrets,
  body: (watcher: Watcher, sql: SqlStorage) => Promise<R>,
): Promise<R> {
  counter += 1;
  const stub = env.WATCHER.get(env.WATCHER.idFromName(`test-${counter}-${Math.random()}`));
  return runInDurableObject(stub, async (_instance, state) => {
    const watcher = new Watcher({ sql: state.storage.sql, fetch: net.fetch, secrets });
    return body(watcher, state.storage.sql);
  });
}

/**
 * Follows the alarm chain from `from` until `until`, the way the Durable Object would. Returns the
 * time of the alarm after the last tick.
 */
export async function runUntil(watcher: Watcher, net: FakeNet, from: number, until: number): Promise<number> {
  let now = from;
  let guard = 0;
  while (now <= until) {
    guard += 1;
    if (guard > 20000) throw new Error("alarm chain did not advance");
    net.clock = now;
    now = await watcher.tick(now);
  }
  return now;
}

/** Gaps between calls whose URL contains `fragment`, from `since` on. */
export function gaps(net: FakeNet, fragment: string, since = 0): number[] {
  const times = net.calls.filter((c) => c.url.includes(fragment) && c.t >= since).map((c) => c.t);
  return times.slice(1).map((t, i) => t - (times[i] ?? 0));
}

export function events(sql: SqlStorage): { signal: string; old: string | null; new: string | null }[] {
  return sql.exec<{ signal: string; old: string | null; new: string | null }>("SELECT signal, old, new FROM events ORDER BY id").toArray();
}

export function builds(sql: SqlStorage): Record<string, unknown>[] {
  return sql.exec("SELECT * FROM builds ORDER BY build").toArray() as Record<string, unknown>[];
}
