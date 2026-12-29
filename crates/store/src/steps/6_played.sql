-- When a video was played last. An older app did not tell that from a mark by hand, but
-- only what was played has a place or a copy.
ALTER TABLE progress ADD COLUMN played_at INTEGER;
UPDATE progress SET played_at = changed_at
    WHERE version IS NOT NULL OR elapsed IS NOT NULL;

-- When the viewer took a title out of Continue watching. Year 0 is none.
CREATE TABLE put_away (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    name TEXT NOT NULL,
    year INTEGER NOT NULL,
    put_away_at INTEGER NOT NULL,
    PRIMARY KEY (kind, name, year)
) STRICT, WITHOUT ROWID;
