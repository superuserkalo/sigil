// Star ratings of Sigil on sigilmods.app (owner request, 2026-12-11).
//
//   GET     /v1/site/rating   `{count, average, histogram}`, public, cacheable 5 minutes
//   POST    /v1/site/rating   `{stars}` (an integer 1 to 5) on the visitor's own click
//   OPTIONS /v1/site/rating   the browser's preflight for the POST
//
// The POST is admitted only from the site's Origin with a JSON body, so a browser asks first
// (preflight) and only the site's own page gets an answer. The Origin header is not
// authentication; what limits a forged request is the network marker: one counted rating per
// network per rolling 30 days, and a repeat inside the window replaces the earlier rating instead
// of adding one. A stored row holds the stars, the UTC day and that marker, nothing else; the
// daily job clears the marker after 30 days (`retention.ts`). See migrations/0011_site_ratings.sql.

import { networkPrefix, utcDay } from "./aggregates";
import { readJsonBody } from "./body";
import { toHex } from "./hash";
import { secretOk } from "./product";

export const SITE_RATING_PATH = "/v1/site/rating";
/** The only page that may send a rating or read the answer in a browser. www redirects here. */
export const RATING_ORIGIN = "https://sigilmods.app";
/** How long a network's marker lives: one counted rating per network in this window. */
export const RATING_WINDOW_MS = 30 * 24 * 60 * 60 * 1000;
/** Seconds a browser may reuse the public summary. */
export const RATING_MAX_AGE = 300;
/** Most NEW ratings counted in one UTC day, from all networks together. A real day on this site
 *  is far below it; it bounds how fast anyone with many networks can move the average. A network
 *  changing its own rating is not held back by it. */
export const RATING_DAILY_NEW_CAP = 20;

const BODY_LIMIT = 64;
const encoder = new TextEncoder();

export type RatingSummary = {
  readonly count: number;
  /** The mean of every counted rating, rounded half up to one decimal; null with no ratings. */
  readonly average: number | null;
  /** Ratings per star, one star first: `[n1, n2, n3, n4, n5]`. */
  readonly histogram: readonly number[];
};

/** The stars in a body, or null unless the body is exactly `{"stars": <integer 1 to 5>}`. */
export function parseRating(value: unknown): number | null {
  if (typeof value !== "object" || value === null || Array.isArray(value)) return null;
  const keys = Object.keys(value);
  if (keys.length !== 1 || keys[0] !== "stars") return null;
  const stars = (value as { stars: unknown }).stars;
  return typeof stars === "number" && Number.isInteger(stars) && stars >= 1 && stars <= 5 ? stars : null;
}

/**
 * HMAC-SHA256 under `PRODUCT_BUCKET_KEY` of the caller's network prefix, 32 hex. No day: the same
 * network gets the same marker for the whole window. The label keeps it from matching a crosshair
 * marker or a product bucket for the same network.
 */
export async function ratingMarker(address: string | null, secret: string): Promise<string | null> {
  const prefix = networkPrefix(address);
  if (prefix === null) return null;
  const key = await crypto.subtle.importKey("raw", encoder.encode(secret), { name: "HMAC", hash: "SHA-256" }, false, ["sign"]);
  const mac = await crypto.subtle.sign("HMAC", key, encoder.encode(`sigil-site-rating\n${prefix}`));
  return toHex(new Uint8Array(mac)).slice(0, 32);
}

/** The first UTC day still inside the window: a marker from an earlier day is cleared. */
export function windowStart(now: number): string {
  return utcDay(now - RATING_WINDOW_MS);
}

/** Count, average and histogram from the stored rows. Only real rows: nothing is added. */
export function summarize(rows: ReadonlyArray<{ stars: number; n: number }>): RatingSummary {
  const histogram = [0, 0, 0, 0, 0];
  for (const row of rows) {
    if (Number.isInteger(row.stars) && row.stars >= 1 && row.stars <= 5) histogram[row.stars - 1] = (histogram[row.stars - 1] ?? 0) + row.n;
  }
  const count = histogram.reduce((sum, n) => sum + n, 0);
  const total = histogram.reduce((sum, n, i) => sum + n * (i + 1), 0);
  const average = count === 0 ? null : Math.round((total * 10) / count) / 10;
  return { count, average, histogram };
}

export async function ratingSummary(db: D1Database): Promise<RatingSummary> {
  const { results } = await db.prepare("SELECT stars, COUNT(*) AS n FROM site_ratings GROUP BY stars").all<{ stars: number; n: number }>();
  return summarize(results);
}

function bucketKey(env: Env): string | undefined {
  return (env as Env & { readonly PRODUCT_BUCKET_KEY?: string }).PRODUCT_BUCKET_KEY;
}

function answer(status: number, body: unknown, cors: boolean, extra: Record<string, string> = {}): Response {
  const headers = new Headers({
    "content-type": "application/json; charset=utf-8",
    "cache-control": "no-store",
    "x-content-type-options": "nosniff",
    "referrer-policy": "no-referrer",
    ...extra,
  });
  if (cors) headers.set("access-control-allow-origin", RATING_ORIGIN);
  return new Response(body === null ? null : JSON.stringify(body), { status, headers });
}

function isJson(request: Request): boolean {
  const type = (request.headers.get("content-type") ?? "").split(";")[0]?.trim().toLowerCase();
  return type === "application/json";
}

/** `/v1/site/rating`, every method. The caller has already applied the rate limit. */
export async function handleSiteRating(request: Request, env: Env, now: number): Promise<Response> {
  const fromSite = request.headers.get("origin") === RATING_ORIGIN;

  if (request.method === "GET") {
    const summary = await ratingSummary(env.DB);
    return answer(200, summary, true, { "cache-control": `public, max-age=${RATING_MAX_AGE}` });
  }

  if (request.method === "OPTIONS") {
    const asked = request.headers.get("access-control-request-method");
    if (!fromSite || asked !== "POST") return answer(403, null, false);
    return answer(204, null, true, {
      "access-control-allow-methods": "GET, POST",
      "access-control-allow-headers": "content-type",
      "access-control-max-age": "86400",
    });
  }

  if (request.method !== "POST") {
    await request.body?.cancel();
    return answer(405, { error: "method_not_allowed" }, fromSite, { allow: "GET, POST, OPTIONS" });
  }

  if (!fromSite) {
    await request.body?.cancel();
    return answer(403, { error: "forbidden" }, false);
  }
  if (!isJson(request)) {
    await request.body?.cancel();
    return answer(415, { error: "json_only" }, true);
  }
  const secret = bucketKey(env);
  if (!secretOk(secret)) {
    await request.body?.cancel();
    return answer(503, { error: "not_configured" }, true);
  }
  const marker = await ratingMarker(request.headers.get("cf-connecting-ip"), secret);
  if (marker === null) {
    await request.body?.cancel();
    return answer(400, { error: "no_network" }, true);
  }

  const body = await readJsonBody(request, BODY_LIMIT);
  if (!body.ok) return answer(body.reason === "too_large" ? 413 : 400, { error: body.reason }, true);
  const stars = parseRating(body.value);
  if (stars === null) return answer(400, { error: "bad_rating" }, true);

  // One batch (D1 runs it as a transaction), so the cap cannot be raced:
  // 1. A marker older than the window is let go (the daily job may not have run yet), so a rating
  //    after the window adds a row.
  // 2. The upsert writes only when this network already has a rating inside the window (it then
  //    replaces it and keeps the day it was first counted), or when fewer than the cap of NEW
  //    ratings were first counted today. Changing a rating never uses up the cap.
  const day = utcDay(now);
  const results = await env.DB.batch([
    env.DB.prepare("UPDATE site_ratings SET network = NULL WHERE network = ?1 AND day < ?2").bind(marker, windowStart(now)),
    env.DB.prepare(
      `INSERT INTO site_ratings (stars, day, network, created_day)
       SELECT ?1, ?2, ?3, ?2
       WHERE EXISTS (SELECT 1 FROM site_ratings WHERE network = ?3)
          OR (SELECT COUNT(*) FROM site_ratings WHERE created_day = ?2) < ?4
       ON CONFLICT(network) DO UPDATE SET stars = excluded.stars, day = excluded.day`,
    ).bind(stars, day, marker, RATING_DAILY_NEW_CAP),
  ]);
  if ((results[1]?.meta.changes ?? 0) === 0) return answer(429, { error: "try_later" }, true);
  return answer(200, { stars, ...(await ratingSummary(env.DB)) }, true);
}
