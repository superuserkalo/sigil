-- Sigil telemetry, schema 0011: star ratings of Sigil given on sigilmods.app (owner request,
-- 2026-12-11).
--
-- One row per counted rating: the stars (1 to 5), the UTC day it was given or last changed, and a
-- network marker. The marker is an HMAC under the `PRODUCT_BUCKET_KEY` secret of the caller's
-- network prefix (IPv4 /24 or IPv6 /48), the same keyed approach as the crosshair report markers
-- (ADR 0019), with its own label so it matches no other table. While the marker is set, a second
-- rating from that network replaces the row instead of adding one. The daily job clears the
-- marker 30 days after the row's day; the stars and the day stay and keep counting.
--
-- No address, user agent, page, text, cookie or visitor id is stored. The rowid is SQLite's own.

CREATE TABLE IF NOT EXISTS site_ratings (
  stars INTEGER NOT NULL CHECK (stars BETWEEN 1 AND 5),
  day TEXT NOT NULL,
  network TEXT UNIQUE
);

CREATE INDEX IF NOT EXISTS site_ratings_day ON site_ratings (day);
