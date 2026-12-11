import { env } from "cloudflare:workers";
import { describe, expect, it } from "vitest";
import worker from "../src/index";
import { runRetention } from "../src/retention";
import { handleSiteRating, parseRating, ratingMarker, summarize, RATING_DAILY_NEW_CAP } from "../src/site-rating";
import { readJson } from "./helpers";

const ORIGIN = "https://sigilmods.app";
const DAY = 24 * 60 * 60 * 1000;
const PATH = "http://telemetry.test/v1/site/rating";

type Summary = { count: number; average: number | null; histogram: number[]; stars?: number };

let host = 0;
/** A fresh network per call unless one is given: the limiter is real in these tests. */
function freshIp(): string {
  host += 1;
  return `198.51.${Math.floor(host / 250) % 250}.${(host % 250) + 1}`;
}

/** The browser's request from the site: an Origin, a JSON body, none of the app's headers. */
function rating(
  body: unknown,
  { ip = freshIp(), origin = ORIGIN as string | null, type = "application/json", raw }: { ip?: string; origin?: string | null; type?: string; raw?: string } = {},
): Request {
  const headers = new Headers({ "cf-connecting-ip": ip, "content-type": type });
  if (origin !== null) headers.set("origin", origin);
  return new Request(PATH, { method: "POST", headers, body: raw ?? JSON.stringify(body) });
}

function post(body: unknown, options: Parameters<typeof rating>[1] = {}): Promise<Response> {
  return worker.fetch(rating(body, options), env);
}

function get(origin: string | null = ORIGIN): Promise<Response> {
  const headers = new Headers({ "cf-connecting-ip": freshIp() });
  if (origin !== null) headers.set("origin", origin);
  return worker.fetch(new Request(PATH, { method: "GET", headers }), env);
}

async function rows(): Promise<Array<Record<string, unknown>>> {
  const result = await env.DB.prepare("SELECT * FROM site_ratings ORDER BY rowid").all();
  return result.results as Array<Record<string, unknown>>;
}

async function clear(): Promise<void> {
  await env.DB.exec("DELETE FROM site_ratings");
}

describe("site ratings: what is stored", () => {
  it("stores the stars, the day and a keyed network marker, and nothing else", async () => {
    await clear();
    const ip = "203.0.113.77";
    const response = await post({ stars: 4 }, { ip });
    expect(response.status).toBe(200);
    expect(response.headers.get("access-control-allow-origin")).toBe(ORIGIN);
    expect(response.headers.get("cache-control")).toBe("no-store");
    expect(await readJson<Summary>(response)).toEqual({ stars: 4, count: 1, average: 4, histogram: [0, 0, 0, 1, 0] });

    const stored = await rows();
    expect(stored).toHaveLength(1);
    expect(Object.keys(stored[0] ?? {}).sort()).toEqual(["created_day", "day", "network", "stars"]);
    expect(stored[0]?.stars).toBe(4);
    expect(String(stored[0]?.day)).toMatch(/^\d{4}-\d{2}-\d{2}$/);
    const marker = String(stored[0]?.network);
    expect(marker).toMatch(/^[0-9a-f]{32}$/);
    expect(marker).toBe(await ratingMarker(ip, "test-only-bucket-key-0123456789abcdef"));
    // The address appears nowhere, and the marker depends on the secret key.
    expect(JSON.stringify(stored)).not.toContain("203.0.113");
    expect(marker).not.toBe(await ratingMarker(ip, "another-test-key-0123456789abcdefghij"));
  });
});

describe("site ratings: one per network", () => {
  it("replaces a repeat from the same network instead of adding", async () => {
    await clear();
    expect((await post({ stars: 1 }, { ip: "203.0.113.10" })).status).toBe(200);
    // Same /24: the same network.
    const again = await post({ stars: 5 }, { ip: "203.0.113.200" });
    expect(await readJson<Summary>(again)).toMatchObject({ stars: 5, count: 1, average: 5, histogram: [0, 0, 0, 0, 1] });
    expect(await rows()).toHaveLength(1);
    // Another network adds.
    const other = await post({ stars: 3 }, { ip: "203.0.114.10" });
    expect(await readJson<Summary>(other)).toMatchObject({ count: 2, average: 4, histogram: [0, 0, 1, 0, 1] });
    // IPv6: one /48 is one network.
    await post({ stars: 2 }, { ip: "2001:db8:1:1::1" });
    await post({ stars: 4 }, { ip: "2001:db8:1:ffff::2" });
    const stored = await rows();
    expect(stored).toHaveLength(3);
    expect(stored.map((row) => row.stars)).toEqual([5, 3, 4]);
  });

  it("clears the marker after 30 days, keeps the rating, and then counts a new one", async () => {
    await clear();
    const ip = "203.0.115.9";
    const start = Date.now();
    expect((await handleSiteRating(rating({ stars: 2 }, { ip }), env, start)).status).toBe(200);

    await runRetention(env.DB, start + 29 * DAY);
    expect((await rows())[0]?.network).not.toBeNull();
    // Inside the window: still a replace.
    await handleSiteRating(rating({ stars: 3 }, { ip }), env, start + 29 * DAY);
    expect(await rows()).toHaveLength(1);
    expect((await rows())[0]?.stars).toBe(3);

    // The replace moved the row's day to day 29, so the window runs from there.
    await runRetention(env.DB, start + 29 * DAY + 31 * DAY);
    const kept = await rows();
    expect(kept).toHaveLength(1);
    expect(kept[0]).toMatchObject({ stars: 3, network: null });

    const later = await handleSiteRating(rating({ stars: 5 }, { ip }), env, start + 61 * DAY);
    expect(await readJson<Summary>(later)).toMatchObject({ count: 2, histogram: [0, 0, 1, 0, 1] });
  });

  it("adds a new rating when the marker is past the window even before the daily job ran", async () => {
    await clear();
    const ip = "203.0.116.9";
    const start = Date.now();
    await handleSiteRating(rating({ stars: 1 }, { ip }), env, start);
    const later = await handleSiteRating(rating({ stars: 5 }, { ip }), env, start + 32 * DAY);
    expect(await readJson<Summary>(later)).toMatchObject({ count: 2, histogram: [1, 0, 0, 0, 1] });
    expect((await rows()).filter((row) => row.network !== null)).toHaveLength(1);
  });
});

describe("site ratings: what is admitted", () => {
  it("refuses any other origin, and no origin", async () => {
    await clear();
    for (const origin of ["https://evil.example", "https://www.sigilmods.app", "http://sigilmods.app", null]) {
      const response = await post({ stars: 5 }, { origin });
      expect(response.status).toBe(403);
      expect(response.headers.get("access-control-allow-origin")).toBeNull();
    }
    expect(await rows()).toHaveLength(0);
  });

  it("takes a JSON body only", async () => {
    await clear();
    for (const type of ["text/plain", "application/x-www-form-urlencoded", "multipart/form-data", ""]) {
      expect((await post({ stars: 5 }, { type })).status).toBe(415);
    }
    expect((await post({ stars: 5 }, { type: "application/json; charset=utf-8" })).status).toBe(200);
    expect(await rows()).toHaveLength(1);
  });

  it("refuses anything but an integer from 1 to 5", async () => {
    await clear();
    for (const bad of [
      { stars: 0 },
      { stars: 6 },
      { stars: -1 },
      { stars: 3.5 },
      { stars: "3" },
      { stars: null },
      { stars: true },
      { stars: [3] },
      { stars: 3, page: "/" },
      { rating: 3 },
      {},
      [3],
      3,
      "3",
      null,
    ]) {
      const response = await post(bad);
      expect(response.status).toBe(400);
      expect(response.headers.get("access-control-allow-origin")).toBe(ORIGIN);
    }
    expect((await post(null, { raw: "{stars: 3}" })).status).toBe(400);
    expect((await post(null, { raw: JSON.stringify({ stars: 3, pad: "x".repeat(80) }) })).status).toBe(413);
    expect(await rows()).toHaveLength(0);
    expect(parseRating({ stars: 5 })).toBe(5);
    expect(parseRating({ stars: 1 })).toBe(1);
  });

  it("answers 503 and stores nothing without the bucket key", async () => {
    await clear();
    const response = await handleSiteRating(rating({ stars: 5 }), { ...env, PRODUCT_BUCKET_KEY: "short" } as Env, Date.now());
    expect(response.status).toBe(503);
    expect(await rows()).toHaveLength(0);
  });

  it("answers the browser's preflight from the site only", async () => {
    const preflight = (origin: string, method = "POST") =>
      worker.fetch(
        new Request(PATH, {
          method: "OPTIONS",
          headers: { origin, "access-control-request-method": method, "access-control-request-headers": "content-type", "cf-connecting-ip": freshIp() },
        }),
        env,
      );
    const ok = await preflight(ORIGIN);
    expect(ok.status).toBe(204);
    expect(ok.headers.get("access-control-allow-origin")).toBe(ORIGIN);
    expect(ok.headers.get("access-control-allow-headers")).toBe("content-type");
    expect(ok.headers.get("access-control-allow-methods")).toBe("GET, POST");
    expect((await preflight("https://evil.example")).status).toBe(403);
    expect((await preflight(ORIGIN, "DELETE")).status).toBe(403);
  });

  it("takes no other method", async () => {
    const response = await worker.fetch(new Request(PATH, { method: "PUT", headers: { origin: ORIGIN, "cf-connecting-ip": freshIp() } }), env);
    expect(response.status).toBe(405);
  });
});

describe("site ratings: the public summary", () => {
  it("is empty with no ratings, public and cacheable for 5 minutes, CORS for the site only", async () => {
    await clear();
    const response = await get();
    expect(response.status).toBe(200);
    expect(response.headers.get("cache-control")).toBe("public, max-age=300");
    expect(response.headers.get("access-control-allow-origin")).toBe(ORIGIN);
    expect(await readJson<Summary>(response)).toEqual({ count: 0, average: null, histogram: [0, 0, 0, 0, 0] });
    // Read from anywhere else the answer is the same, but a browser on another site may not read it.
    const elsewhere = await get("https://evil.example");
    expect(elsewhere.headers.get("access-control-allow-origin")).toBe(ORIGIN);
    expect((await get(null)).status).toBe(200);
  });

  it("counts, averages to one decimal and builds the histogram from the stored rows only", async () => {
    await clear();
    const day = new Date().toISOString().slice(0, 10);
    // 23 ratings: 1x1, 1x2, 1x3, 4x4, 16x5 = 1 + 2 + 3 + 16 + 80 = 102, 102 / 23 = 4.434...
    const stars = [1, 2, 3, 4, 4, 4, 4, ...Array<number>(16).fill(5)];
    await env.DB.batch(stars.map((s) => env.DB.prepare("INSERT INTO site_ratings (stars, day, network) VALUES (?1, ?2, NULL)").bind(s, day)));
    expect(await readJson<Summary>(await get())).toEqual({ count: 23, average: 4.4, histogram: [1, 1, 1, 4, 16] });
    // A GET writes nothing.
    expect(await rows()).toHaveLength(23);
  });

  it("rounds half up and never invents a value", () => {
    expect(summarize([])).toEqual({ count: 0, average: null, histogram: [0, 0, 0, 0, 0] });
    // 4.65 rounds to 4.7, 4.25 to 4.3, 4.249 to 4.2.
    expect(summarize([{ stars: 5, n: 13 }, { stars: 4, n: 7 }]).average).toBe(4.7);
    expect(summarize([{ stars: 5, n: 1 }, { stars: 4, n: 3 }]).average).toBe(4.3);
    expect(summarize([{ stars: 5, n: 1 }, { stars: 1, n: 1 }]).average).toBe(3);
    expect(summarize([{ stars: 3, n: 1 }])).toEqual({ count: 1, average: 3, histogram: [0, 0, 1, 0, 0] });
    // A value outside 1 to 5 (it cannot be stored: the column has a CHECK) is ignored, not counted.
    expect(summarize([{ stars: 9, n: 4 }, { stars: 2, n: 1 }])).toEqual({ count: 1, average: 2, histogram: [0, 1, 0, 0, 0] });
  });

  it("the table refuses stars outside 1 to 5", async () => {
    await expect(env.DB.prepare("INSERT INTO site_ratings (stars, day) VALUES (6, '2026-12-11')").run()).rejects.toThrow();
  });
});

describe("site ratings: the daily cap on new ratings", () => {
  it("counts each network once: changing a rating never uses the cap, new networks past it are refused", async () => {
    await clear();
    const net = (n: number): string => `203.0.${n}.7`;
    for (let i = 0; i < RATING_DAILY_NEW_CAP - 1; i++) {
      expect((await post({ stars: 5 }, { ip: net(i) })).status).toBe(200);
    }
    // The same networks change their minds, several times: still only cap - 1 counted today.
    for (let i = 0; i < 5; i++) expect((await post({ stars: 2 }, { ip: net(i) })).status).toBe(200);
    expect((await post({ stars: 4 }, { ip: net(200) })).status).toBe(200);
    expect((await rows()).length).toBe(RATING_DAILY_NEW_CAP);
    const refused = await post({ stars: 5 }, { ip: net(240) });
    expect(refused.status).toBe(429);
    expect((await rows()).length).toBe(RATING_DAILY_NEW_CAP);
    // A counted network can still change its rating after the cap is reached.
    expect((await post({ stars: 1 }, { ip: net(0) })).status).toBe(200);
    expect((await rows()).length).toBe(RATING_DAILY_NEW_CAP);
  });

  it("holds under parallel requests from many networks", async () => {
    await clear();
    const answers = await Promise.all(
      Array.from({ length: RATING_DAILY_NEW_CAP + 15 }, (_, i) => post({ stars: 5 }, { ip: `192.0.${i}.9` })),
    );
    expect(answers.filter((r) => r.status === 200).length).toBe(RATING_DAILY_NEW_CAP);
    expect(answers.filter((r) => r.status === 429).length).toBe(15);
    expect((await rows()).length).toBe(RATING_DAILY_NEW_CAP);
  });
});
