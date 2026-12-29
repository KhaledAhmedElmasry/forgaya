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

-- What of the account is from this computer, and when the place was made that was sent to it
-- last. An older app did not save that.
ALTER TABLE account_titles ADD COLUMN added_here INTEGER NOT NULL DEFAULT 0
    CHECK (added_here IN (0, 1));
ALTER TABLE account_videos ADD COLUMN sent_place_at INTEGER;
ALTER TABLE account_videos ADD COLUMN marked_here INTEGER NOT NULL DEFAULT 0
    CHECK (marked_here IN (0, 1));
ALTER TABLE account_videos ADD COLUMN placed_here INTEGER NOT NULL DEFAULT 0
    CHECK (placed_here IN (0, 1));

-- The titles in the account that a name here is not, as the viewer said, until the account
-- knows it too. The name is the one of the files.
CREATE TABLE corrected (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    id INTEGER NOT NULL,
    name TEXT NOT NULL,
    PRIMARY KEY (kind, id)
) STRICT, WITHOUT ROWID;
