-- Sigil telemetry, schema 0009: download clicks on sigilmods.app (owner request, 2026-12-07).
--
-- A plain counter, so the owner can see how many visitors press Download without paying for a
-- third-party events product. One row per UTC day, system, button position, page and country,
-- with a count. No visitor id, no cookie, no address, no user agent and no time finer than the
-- day. The country is the two-letter code Cloudflare attaches to the request; the address it was
-- derived from is never read or stored here.

CREATE TABLE IF NOT EXISTS site_downloads (
  day TEXT NOT NULL,
  os TEXT NOT NULL,
  position TEXT NOT NULL,
  page TEXT NOT NULL,
  country TEXT NOT NULL,
  count INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (day, os, position, page, country)
);
