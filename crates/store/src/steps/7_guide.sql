-- All episodes of each series, whether the viewer has them or not. What no file has is
-- missing.
CREATE TABLE catalog_guides (
    series INTEGER PRIMARY KEY,
    read_at INTEGER NOT NULL
) STRICT;

CREATE TABLE catalog_guide_episodes (
    series INTEGER NOT NULL,
    season INTEGER NOT NULL,
    number INTEGER NOT NULL,
    title TEXT,
    released TEXT,
    PRIMARY KEY (series, season, number)
) STRICT, WITHOUT ROWID;
