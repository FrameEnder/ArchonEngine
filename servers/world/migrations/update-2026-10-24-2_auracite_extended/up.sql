-- An imported Auracite backup's `kawari_extended` object (the extended plugin's additions), kept whole: what Kawari
-- has a place for is also imported into the other tables, the rest waits here for a later Kawari or an export.
-- It had the companion's version until 2026-12-29, of which Diesel runs one: a database has this table already, or never got it.
CREATE TABLE IF NOT EXISTS `auracite_extended` (
    `content_id` BIGINT NOT NULL PRIMARY KEY,
    `data` TEXT NOT NULL,
    `imported_at` BIGINT NOT NULL DEFAULT 0
);
