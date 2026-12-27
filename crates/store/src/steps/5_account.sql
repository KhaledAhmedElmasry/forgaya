-- When the viewer took a mark away. An older app did not save that.
ALTER TABLE progress ADD COLUMN unmarked_at INTEGER;

-- One row at most: the account that this computer syncs with, or did last.
CREATE TABLE account (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    email TEXT NOT NULL,
    joining TEXT,
    is_signed_in INTEGER NOT NULL CHECK (is_signed_in IN (0, 1)),
    has_ended INTEGER NOT NULL CHECK (has_ended IN (0, 1)),
    is_verified INTEGER NOT NULL CHECK (is_verified IN (0, 1)),
    synced_at INTEGER,
    starts_at INTEGER NOT NULL,
    visit INTEGER NOT NULL
) STRICT;

-- The titles that the account has, by their numbers in the catalog. `removed_after` is
-- there when the viewer removed one from it. `added_at` is when the account got it, as
-- far as the account says so.
CREATE TABLE account_titles (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    id INTEGER NOT NULL,
    standing TEXT NOT NULL CHECK (standing IN ('sent', 'there', 'removed')),
    removed_after INTEGER,
    added_at INTEGER,
    PRIMARY KEY (kind, id)
) STRICT, WITHOUT ROWID;

-- What the account said last about each video, and what was sent to it. A movie has -1 for
-- its season and its episode. Times in a video are in milliseconds.
CREATE TABLE account_videos (
    kind TEXT NOT NULL,
    id INTEGER NOT NULL,
    season INTEGER NOT NULL,
    episode INTEGER NOT NULL,
    watched INTEGER NOT NULL CHECK (watched IN (0, 1)),
    elapsed INTEGER,
    length INTEGER,
    placed_at INTEGER,
    seen_at INTEGER NOT NULL,
    sent_watched INTEGER CHECK (sent_watched IN (0, 1)),
    sent_at INTEGER,
    PRIMARY KEY (kind, id, season, episode)
) STRICT, WITHOUT ROWID;
