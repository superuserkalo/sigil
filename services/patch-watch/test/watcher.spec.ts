import { describe, expect, it } from "vitest";
import { MINUTE, SECOND } from "../src/config";
import { eventCount, insertBuild, insertMessage, logEvent } from "../src/store";
import {
  builds,
  events,
  FakeNet,
  gaps,
  LIVE_SECRETS,
  runUntil,
  SHA_B,
  SHA_C,
  steamEvent,
  T0,
  withWatcher,
  CHANNEL_BUILDS,
  CHANNEL_PATCHES,
} from "./helpers";

const VERSION = "GetClientVersion";
const MIRROR = "info/refs";
const NOTES = "ajaxgetpartnereventspageable";

/** Baselines: two version reads, one mirror read, one notes read. */
async function boot(watcher: Parameters<typeof runUntil>[0], net: FakeNet): Promise<number> {
  return runUntil(watcher, net, T0, T0 + 30 * SECOND);
}

function newBuildOnMirror(net: FakeNet, sha: string, build: number): void {
  net.mirror = sha;
  net.subjects.set(sha, `${build} | 12 files | M game/citadel/pak01_dir/scripts/heroes.vdata`);
}

describe("baseline", () => {
  it("records the current build, mirror head and posts without treating them as new", async () => {
    const net = new FakeNet();
    net.events = [steamEvent({ gid: "500", title: "Old post", post: T0 - 60 * MINUTE })];
    await withWatcher(net, {}, async (watcher, sql) => {
      await boot(watcher, net);
      expect(builds(sql)).toHaveLength(0);
      const status = watcher.status(T0 + 30 * SECOND);
      expect(status.build).toBe(6909);
      expect(status.mode).toBe("idle");
      expect(status.features).toEqual({ dispatch: false, discord: false, discord_patches: false });
      expect(events(sql).map((e) => e.new)).toEqual(
        expect.arrayContaining(["6909 (baseline)", "aaaaaaaaaaaa (baseline)", "1 posts (baseline)"]),
      );
      expect(net.count((c) => c.url.includes("discord.com") || c.url.includes("api.github.com"))).toBe(0);
    });
  });
});

describe("two-read confirmation", () => {
  it("counts a version change only when two consecutive reads agree", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      let now = await boot(watcher, net);

      net.version = 6910; // one read
      net.clock = now;
      now = await watcher.tick(now);
      expect(builds(sql)).toHaveLength(0);
      expect(watcher.status(now).mode).toBe("burst");

      net.version = 6909; // flaps back
      now = await runUntil(watcher, net, now, now);
      expect(builds(sql)).toHaveLength(0);

      net.version = 6910;
      const firstRead = now;
      now = await runUntil(watcher, net, now, now); // read 1
      expect(builds(sql)).toHaveLength(0);
      await runUntil(watcher, net, now, now); // read 2
      const rows = builds(sql);
      expect(rows).toHaveLength(1);
      expect(rows[0]).toMatchObject({ build: 6910, source: "version", stage: "detected", version_seen_at: firstRead });
      expect(watcher.status(now).build).toBe(6910);
    });
  });

  it("ignores an unreadable answer instead of treating it as a change", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      const now = await boot(watcher, net);
      net.on((url) => url.pathname.includes(VERSION), () => Response.json({ result: { success: true, active_version: "6910" } }));
      await runUntil(watcher, net, now, now + 60 * SECOND);
      expect(builds(sql)).toHaveLength(0);
      expect(watcher.status(now).polls).toMatchObject({ version: { error: "unreadable answer" } });
    });
  });
});

describe("burst and back-off", () => {
  it("polls all three signals every 5 s for 15 minutes after a change, then idles", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher) => {
      const start = await boot(watcher, net);
      net.version = 6910;
      const end = start + 15 * MINUTE;
      await runUntil(watcher, net, start, end + 10 * MINUTE);

      for (const fragment of [VERSION, MIRROR, NOTES]) {
        const during = gaps(net, fragment, start).filter((_, i, all) => i < all.length);
        expect(Math.min(...during)).toBeGreaterThanOrEqual(5 * SECOND);
      }
      const inBurst = (fragment: string) => net.count((c) => c.url.includes(fragment) && c.t >= start && c.t < end);
      expect(inBurst(VERSION)).toBeGreaterThanOrEqual(175);
      expect(inBurst(VERSION)).toBeLessThanOrEqual(181);
      expect(inBurst(MIRROR)).toBeGreaterThanOrEqual(170);
      expect(inBurst(NOTES)).toBeGreaterThanOrEqual(170);

      const after = (fragment: string) => net.count((c) => c.url.includes(fragment) && c.t >= end + 30 * SECOND);
      expect(after(VERSION)).toBeLessThanOrEqual(58); // 10 s idle over 9.5 minutes
      expect(after(MIRROR)).toBeLessThanOrEqual(10);
      expect(after(NOTES)).toBeLessThanOrEqual(10);
      expect(Math.min(...gaps(net, VERSION, end + 30 * SECOND))).toBe(10 * SECOND);
    });
  });

  it("doubles the interval on 5xx up to 10 minutes and recovers", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      const start = await boot(watcher, net);
      net.on((url) => url.pathname.includes(VERSION), () => new Response("busy", { status: 503 }));
      await runUntil(watcher, net, start, start + 40 * MINUTE);
      const seen = gaps(net, VERSION, start);
      expect(seen.slice(0, 6)).toEqual([20, 40, 80, 160, 320, 600].map((s) => s * SECOND));
      expect(Math.max(...seen)).toBe(10 * MINUTE);
      expect(events(sql).some((e) => e.signal === "version" && e.new === "error: HTTP 503")).toBe(true);

      net.clearOverrides();
      const later = start + 40 * MINUTE;
      await runUntil(watcher, net, later, later + 15 * MINUTE);
      expect(events(sql).some((e) => e.signal === "version" && e.new === "recovered")).toBe(true);
      expect(gaps(net, VERSION, later + 12 * MINUTE).every((g) => g === 10 * SECOND)).toBe(true);
    });
  });

  it("honours Retry-After on a 429", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher) => {
      const start = await boot(watcher, net);
      net.on((url) => url.pathname.includes(NOTES), () => new Response("slow down", { status: 429, headers: { "retry-after": "300" } }));
      await runUntil(watcher, net, start, start + 20 * MINUTE);
      const seen = gaps(net, NOTES, start);
      expect(seen.length).toBeGreaterThan(0);
      expect(Math.min(...seen)).toBeGreaterThanOrEqual(300 * SECOND);
    });
  });
});

describe("duplicate-build lock", () => {
  it("keeps one row when the version and the mirror both report a build", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      let now = await boot(watcher, net);
      net.version = 6910;
      now = await runUntil(watcher, net, now, now + 20 * SECOND);
      newBuildOnMirror(net, SHA_B, 6910);
      now = await runUntil(watcher, net, now, now + 2 * MINUTE);
      const rows = builds(sql);
      expect(rows).toHaveLength(1);
      expect(rows[0]).toMatchObject({ build: 6910, source: "version", mirror_sha: SHA_B });
      expect(rows[0]?.version_seen_at).not.toBeNull();
      expect(rows[0]?.mirror_seen_at).not.toBeNull();
      expect(insertBuild(sql, 6910, "version", now, null)).toBe(false);
      expect(net.count((c) => c.url.includes("master.atom"))).toBe(1);
    });
  });

  it("records a build the version number never showed, from the mirror alone", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      const now = await boot(watcher, net);
      newBuildOnMirror(net, SHA_B, 6911);
      await runUntil(watcher, net, now, now + 2 * MINUTE);
      expect(builds(sql)).toMatchObject([{ build: 6911, source: "mirror", version_seen_at: null }]);
    });
  });

  it("labels a rollback and does not record a build twice", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      let now = await boot(watcher, net);
      net.version = 6910;
      now = await runUntil(watcher, net, now, now + 30 * SECOND);
      net.version = 6909;
      now = await runUntil(watcher, net, now, now + 30 * SECOND);
      net.version = 6910;
      await runUntil(watcher, net, now, now + 30 * SECOND);
      const rows = builds(sql);
      expect(rows.map((r) => r.build)).toEqual([6909, 6910]);
      expect(rows[0]).toMatchObject({ build: 6909, rollback_from: 6910 });
    });
  });
});

describe("stage machine without secrets (log only)", () => {
  it("logs what it would do and never calls Discord or GitHub", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      const t1 = await boot(watcher, net);
      net.version = 6910;
      net.events = [
        steamEvent({ gid: "700", title: "Minor Update - 12-11-2026", post: t1 - 30 * SECOND }),
        steamEvent({ gid: "699", title: "Too early", post: t1 - 30 * MINUTE }),
        steamEvent({ gid: "698", title: "A livestream", type: 28, post: t1 }),
      ];
      let now = await runUntil(watcher, net, t1, t1 + 100 * SECOND);
      newBuildOnMirror(net, SHA_B, 6910);
      now = await runUntil(watcher, net, now, t1 + 4 * MINUTE);
      net.site = [{ id: "2026-12-11-6910", build: 6910, changes: 24, heroes: 5, items: 7, values: 20, not_in_notes: 3 }];
      net.siteVersion = 2;
      now = await runUntil(watcher, net, now, t1 + 10 * MINUTE);

      const row = builds(sql)[0];
      expect(row).toMatchObject({ build: 6910, stage: "data", notes_gid: "700", site_id: "2026-12-11-6910", dispatched_at: null });
      expect(row?.notes_seen_at).not.toBeNull();
      expect(row?.site_seen_at).not.toBeNull();

      const log = events(sql).map((e) => `${e.signal}|${e.new ?? ""}`);
      expect(log).toContain("dispatch|dispatch skipped, no token");
      expect(log.some((l) => l.startsWith("discord|would post builds: Deadlock build 6910 is live"))).toBe(true);
      expect(log.some((l) => l.startsWith("discord|would edit builds:") && l.includes("[embed: Minor Update"))).toBe(true);
      expect(log.some((l) => l.startsWith("discord|would post patches:"))).toBe(true);
      expect(log.some((l) => l.startsWith("site|6910: 2026-12-11-6910"))).toBe(true);
      expect(net.count((c) => c.url.includes("discord.com") || c.url.includes("api.github.com"))).toBe(0);

      // The site index is asked with the ETag and answered 304 until it changes.
      expect(net.calls.some((c) => c.url.includes("sigilmods.app") && c.headers["if-none-match"] === '"site-1"')).toBe(true);

      await runUntil(watcher, net, now, t1 + 2 * 60 * MINUTE + MINUTE);
      expect(builds(sql)[0]).toMatchObject({ stage: "closed" });
      const siteCallsBefore = net.count((c) => c.url.includes("sigilmods.app"));
      await runUntil(watcher, net, t1 + 2 * 60 * MINUTE + 2 * MINUTE, t1 + 2 * 60 * MINUTE + 10 * MINUTE);
      expect(net.count((c) => c.url.includes("sigilmods.app"))).toBe(siteCallsBefore);
    });
  });

  it("does not pair a post outside the window or of another type", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      const t1 = await boot(watcher, net);
      net.version = 6910;
      net.events = [
        steamEvent({ gid: "699", title: "Too early", post: t1 - 30 * MINUTE }),
        steamEvent({ gid: "698", title: "A livestream", type: 28, post: t1 }),
      ];
      await runUntil(watcher, net, t1, t1 + 20 * MINUTE);
      net.events = [...net.events, steamEvent({ gid: "697", title: "Too late", post: t1 + 15 * MINUTE })];
      await runUntil(watcher, net, t1 + 20 * MINUTE + SECOND, t1 + 25 * MINUTE);
      expect(builds(sql)[0]).toMatchObject({ notes_gid: null, stage: "detected" });
    });
  });
});

describe("GitHub dispatch", () => {
  it("starts patch-diffs.yml once per mirror head, spaced, and retries after a 429", async () => {
    const net = new FakeNet();
    await withWatcher(net, { githubToken: "gh-token" }, async (watcher, sql) => {
      let now = await boot(watcher, net);
      let first = true;
      net.on(
        (url) => url.hostname === "api.github.com",
        () => {
          if (!first) return null;
          first = false;
          return new Response("", { status: 429, headers: { "retry-after": "90" } });
        },
      );
      newBuildOnMirror(net, SHA_B, 6910);
      now = await runUntil(watcher, net, now, now + 10 * MINUTE);
      const dispatches = net.calls.filter((c) => c.url.includes("api.github.com"));
      expect(dispatches).toHaveLength(2);
      expect((dispatches[1]?.t ?? 0) - (dispatches[0]?.t ?? 0)).toBeGreaterThanOrEqual(2 * MINUTE);
      expect(JSON.parse(dispatches[1]?.body ?? "")).toEqual({ ref: "main", inputs: { wait_for_build: "6910" } });
      expect(builds(sql)[0]?.dispatched_at).toBe(dispatches[1]?.t);

      // A second head in quick succession waits for the 2-minute gap.
      newBuildOnMirror(net, SHA_C, 6911);
      await runUntil(watcher, net, now, now + 10 * MINUTE);
      expect(net.count((c) => c.url.includes("api.github.com"))).toBe(3);

      // The same head again (a force push back) is not dispatched twice.
      net.mirror = SHA_B;
      await runUntil(watcher, net, now + 10 * MINUTE + SECOND, now + 20 * MINUTE);
      expect(net.count((c) => c.url.includes("api.github.com"))).toBe(3);
      expect(JSON.stringify(events(sql))).not.toContain("gh-token");
    });
  });

  it("does not dispatch for a mirror commit that is not a build", async () => {
    const net = new FakeNet();
    await withWatcher(net, { githubToken: "gh-token" }, async (watcher) => {
      const now = await boot(watcher, net);
      net.mirror = SHA_B;
      net.subjects.set(SHA_B, "Update protobufs");
      await runUntil(watcher, net, now, now + 5 * MINUTE);
      expect(net.count((c) => c.url.includes("api.github.com"))).toBe(0);
    });
  });
});

describe("Discord (live, mocked)", () => {
  type Sent = { t: number; method: string; url: string; body: Record<string, unknown> | null };
  const sent = (net: FakeNet): Sent[] =>
    net.calls
      .filter((c) => c.url.includes("discord.com"))
      .map((c) => ({ t: c.t, method: c.method, url: c.url, body: c.body ? (JSON.parse(c.body) as Record<string, unknown>) : null }));

  it("posts, publishes once, edits at most twice 60 s apart, saving the last edit for the page", async () => {
    const net = new FakeNet();
    await withWatcher(net, LIVE_SECRETS, async (watcher, sql) => {
      const t1 = await boot(watcher, net);
      net.version = 6910;
      let now = await runUntil(watcher, net, t1, t1 + 15 * SECOND);
      net.events = [steamEvent({ gid: "700", title: "Minor Update", post: t1 + 12 * SECOND })];
      now = await runUntil(watcher, net, now, t1 + 3 * MINUTE);
      newBuildOnMirror(net, SHA_B, 6910);
      now = await runUntil(watcher, net, now, t1 + 5 * MINUTE);
      net.site = [{ id: "2026-12-11-6910", build: 6910, changes: 24, heroes: 5, items: 7, values: 20, not_in_notes: 3 }];
      net.siteVersion = 2;
      now = await runUntil(watcher, net, now, t1 + 15 * MINUTE);
      // Valve edits the post: builds is at its cap; patches still has one edit.
      net.events = [steamEvent({ gid: "700", title: "Minor Update (fixed)", post: t1 + 12 * SECOND, update: t1 + 16 * MINUTE })];
      await runUntil(watcher, net, now, t1 + 25 * MINUTE);

      const calls = sent(net);
      const posts = calls.filter((c) => c.method === "POST" && c.url.endsWith("/messages"));
      expect(posts.map((c) => c.url)).toEqual([
        `https://discord.com/api/v10/channels/${CHANNEL_BUILDS}/messages`,
        `https://discord.com/api/v10/channels/${CHANNEL_PATCHES}/messages`,
      ]);
      expect(calls.filter((c) => c.url.endsWith("/crosspost"))).toHaveLength(2);
      for (const call of calls) {
        if (call.body !== null) expect(call.body.allowed_mentions).toEqual({ parse: [] });
      }

      const edits = (channel: string) => calls.filter((c) => c.method === "PATCH" && c.url.includes(`/channels/${channel}/`));
      const buildEdits = edits(CHANNEL_BUILDS);
      expect(buildEdits).toHaveLength(2);
      expect((buildEdits[0]?.t ?? 0) - (posts[0]?.t ?? 0)).toBeGreaterThanOrEqual(60 * SECOND);
      expect((buildEdits[1]?.t ?? 0) - (buildEdits[0]?.t ?? 0)).toBeGreaterThanOrEqual(60 * SECOND);
      expect(String(buildEdits[1]?.body?.content)).toContain("<https://sigilmods.app/patches/2026-12-11-6910>");
      // The second (last) edit waited for the page.
      expect(buildEdits[1]?.t ?? 0).toBeGreaterThanOrEqual(t1 + 5 * MINUTE);

      const patchEdits = edits(CHANNEL_PATCHES);
      expect(patchEdits).toHaveLength(2);
      expect((patchEdits[1]?.body?.embeds as { title: string }[])[0]?.title).toBe("Minor Update \\(fixed\\)");

      expect(events(sql).some((e) => e.new === "builds: edit cap reached, later changes not sent")).toBe(true);
      expect(JSON.stringify(events(sql))).not.toContain("test-discord-token");
    });
  });

  it("waits out a 429 before calling Discord again", async () => {
    const net = new FakeNet();
    let limited = true;
    net.on(
      (url) => url.hostname === "discord.com",
      () => {
        if (!limited) return null;
        limited = false;
        return Response.json({ retry_after: 30, global: false }, { status: 429 });
      },
    );
    await withWatcher(net, LIVE_SECRETS, async (watcher) => {
      const t1 = await boot(watcher, net);
      net.version = 6910;
      await runUntil(watcher, net, t1, t1 + 2 * MINUTE);
      const calls = sent(net);
      expect(calls.length).toBeGreaterThanOrEqual(2);
      expect((calls[1]?.t ?? 0) - (calls[0]?.t ?? 0)).toBeGreaterThanOrEqual(30 * SECOND);
    });
  });

  it("over 8 publishes in an hour, edits the previous message instead of posting", async () => {
    const net = new FakeNet();
    await withWatcher(net, LIVE_SECRETS, async (watcher, sql) => {
      const t1 = await boot(watcher, net);
      for (let i = 0; i < 8; i += 1) {
        insertMessage(sql, {
          id: `30000000000000000${i}`,
          channel: "builds",
          build: 6000 + i,
          created_at: t1 - 40 * MINUTE + i * MINUTE,
          publish: "done",
          changed_at: t1 - 40 * MINUTE + i * MINUTE,
          rendered: "{}",
        });
      }
      net.version = 6910;
      await runUntil(watcher, net, t1, t1 + MINUTE);
      const calls = sent(net);
      expect(calls.filter((c) => c.method === "POST" && c.url.endsWith("/messages"))).toHaveLength(0);
      expect(calls.filter((c) => c.method === "PATCH").map((c) => c.url)).toEqual([
        `https://discord.com/api/v10/channels/${CHANNEL_BUILDS}/messages/300000000000000007`,
      ]);
      expect(builds(sql)[0]).toMatchObject({ builds_msg: "300000000000000007" });
    });
  });

  it("sends a hostile Valve title only in escaped, link-free form", async () => {
    const net = new FakeNet();
    await withWatcher(net, LIVE_SECRETS, async (watcher) => {
      const t1 = await boot(watcher, net);
      net.version = 6910;
      net.events = [
        steamEvent({
          gid: "700",
          title: "@everyone **FREE** [skins](https://evil.example) <@&123456789012345678>",
          body: "@here https://evil.example/x discord.gg/raid\n# big",
          post: t1,
        }),
      ];
      await runUntil(watcher, net, t1, t1 + 2 * MINUTE);
      const bodies = sent(net)
        .filter((c) => c.body !== null)
        .map((c) => JSON.stringify(c.body));
      expect(bodies.length).toBeGreaterThan(0);
      for (const body of bodies) {
        expect(body).not.toMatch(/evil\.example|discord\.gg|@everyone|@here/);
        expect(body).toContain('"allowed_mentions":{"parse":[]}');
      }
    });
  });
});

describe("hostile and broken inputs", () => {
  it("asks for one post when five are over the body cap", async () => {
    const net = new FakeNet();
    net.on(
      (url) => url.pathname.includes(NOTES) && url.searchParams.get("count") === "5",
      () => new Response(JSON.stringify({ events: [], pad: "x".repeat(300 * 1024) })),
    );
    await withWatcher(net, {}, async (watcher) => {
      await boot(watcher, net);
      const counts = net.calls.filter((c) => c.url.includes(NOTES)).map((c) => new URL(c.url).searchParams.get("count"));
      expect(counts.slice(0, 2)).toEqual(["5", "1"]);
      expect(watcher.status(T0).polls).toMatchObject({ notes: { error: null } });
    });
  });

  it("treats an oversized or garbled mirror answer as an error, not a new head", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (watcher, sql) => {
      const now = await boot(watcher, net);
      net.on((url) => url.pathname.endsWith("/info/refs"), () => new Response("ffff".repeat(100000)));
      await runUntil(watcher, net, now, now + 3 * MINUTE);
      expect(builds(sql)).toHaveLength(0);
      expect(watcher.status(now).mirror_head).toBe("a".repeat(40));
      expect(events(sql).some((e) => e.signal === "mirror" && e.new === "error: body over cap")).toBe(true);
    });
  });

  it("caps the event log at 2,000 rows", async () => {
    const net = new FakeNet();
    await withWatcher(net, {}, async (_watcher, sql) => {
      for (let i = 0; i < 2100; i += 1) logEvent(sql, T0 + i, "test", null, i);
      expect(eventCount(sql)).toBe(2000);
    });
  });

  it("status shows features as booleans and never a secret", async () => {
    const net = new FakeNet();
    await withWatcher(net, LIVE_SECRETS, async (watcher) => {
      await boot(watcher, net);
      const status = watcher.status(T0 + MINUTE);
      expect(status.features).toEqual({ dispatch: true, discord: true, discord_patches: true });
      const text = JSON.stringify(status);
      for (const secret of Object.values(LIVE_SECRETS)) expect(text).not.toContain(String(secret));
      expect((status.events as unknown[]).length).toBeLessThanOrEqual(20);
    });
  });
});
