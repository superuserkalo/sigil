// Download clicks on the website. The page posts one small JSON body when a visitor presses a
// Download button; this counts it per day, system, button position, page and country. Nothing
// that identifies a visitor is read or stored: see migrations/0009_site_downloads.sql.

import { readJsonBody } from "./body";

/** The only pages that may count a click. A request from anywhere else is refused. */
export const SITE_ORIGINS: readonly string[] = ["https://sigilmods.app", "https://www.sigilmods.app"];

const BODY_LIMIT = 256;
const SYSTEMS: ReadonlySet<string> = new Set(["windows", "linux"]);

/**
 * The site's pages by slug. Both the page and the button position are checked against fixed
 * sets, never a pattern: the Origin header is not authentication (any script can send it), so the
 * only thing a forged request can do is add to a count for a row the site could produce itself.
 * With two systems and about 250 country codes that bounds the table to a known size per day.
 * Add a slug here when a page is added to site/content.
 */
const SLUGS: readonly string[] = [
  "autoexec",
  "browse",
  "code-signing",
  "contact",
  "crosshair",
  "deadlock-config",
  "deadlock-mods-not-working-after-update",
  "faq",
  "how-to-install-deadlock-mods",
  "installed",
  "launch",
  "locker",
  "patches",
  "performance",
  "privacy",
  "profiles",
  "stats",
];
/**
 * Where a Download button can sit: the header, the hero, the bottom panel, the config builder
 * handoff, or a page's own panel. `config-pack` is a config zip from the builder, not Sigil.
 */
const POSITIONS: ReadonlySet<string> = new Set(["nav", "hero", "footer", "config-handoff", "config-pack", ...SLUGS]);
const PAGES: ReadonlySet<string> = new Set(["/", ...SLUGS.map((slug) => `/${slug}`)]);
const COUNTRY = /^[A-Z]{2}$/;

export type SiteClick = { readonly os: string; readonly position: string; readonly page: string };

/** The click a body describes, or null when any part is not one the site sends. */
export function parseClick(value: unknown): SiteClick | null {
  if (typeof value !== "object" || value === null) return null;
  const { os, position, page } = value as Record<string, unknown>;
  if (typeof os !== "string" || !SYSTEMS.has(os)) return null;
  if (typeof position !== "string" || !POSITIONS.has(position)) return null;
  if (typeof page !== "string" || !PAGES.has(page)) return null;
  return { os, position, page };
}

function countryOf(request: Request): string {
  const country = (request as Request & { cf?: { country?: unknown } }).cf?.country;
  return typeof country === "string" && COUNTRY.test(country) ? country : "XX";
}

function answer(status: number, origin: string | null): Response {
  const headers = new Headers({ "cache-control": "no-store" });
  if (origin !== null) {
    headers.set("access-control-allow-origin", origin);
    headers.set("vary", "origin");
  }
  return new Response(null, { status, headers });
}

/** `POST /v1/site/download`: count one click. Always answers without a body. */
export async function handleSiteDownload(request: Request, db: D1Database, now: number): Promise<Response> {
  const origin = request.headers.get("origin");
  if (origin === null || !SITE_ORIGINS.includes(origin)) return answer(403, null);

  const body = await readJsonBody(request, BODY_LIMIT);
  if (!body.ok) return answer(400, origin);
  const click = parseClick(body.value);
  if (click === null) return answer(400, origin);

  const day = new Date(now).toISOString().slice(0, 10);
  await db
    .prepare(
      `INSERT INTO site_downloads (day, os, position, page, country, count) VALUES (?1, ?2, ?3, ?4, ?5, 1)
       ON CONFLICT(day, os, position, page, country) DO UPDATE SET count = count + 1`,
    )
    .bind(day, click.os, click.position, click.page, countryOf(request))
    .run();
  return answer(204, origin);
}
