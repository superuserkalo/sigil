-- The day a rating was first counted. Changing a rating moves `day` but not this, so the daily cap
-- on new ratings counts each network once and a visitor changing their mind never uses it up.
ALTER TABLE site_ratings ADD COLUMN created_day TEXT;
UPDATE site_ratings SET created_day = day WHERE created_day IS NULL;
CREATE INDEX IF NOT EXISTS site_ratings_created_day ON site_ratings (created_day);
