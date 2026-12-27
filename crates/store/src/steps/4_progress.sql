-- How far the viewer is with each video. This can not be made again from the folders or
-- the catalog, so it stays when a file is gone. Year 0 is none. A movie has -1 for its
-- season and its episode. Times in a video are in milliseconds.
CREATE TABLE progress (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    name TEXT NOT NULL,
    year INTEGER NOT NULL,
    season INTEGER NOT NULL,
    episode INTEGER NOT NULL,
    watched INTEGER NOT NULL CHECK (watched IN (0, 1)),
    elapsed INTEGER,
    length INTEGER,
    version TEXT,
    changed_at INTEGER NOT NULL,
    PRIMARY KEY (kind, name, year, season, episode)
) STRICT, WITHOUT ROWID;
