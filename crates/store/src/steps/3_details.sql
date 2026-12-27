-- More about each title. What an older app saved has none of it yet, so it is not
-- complete, and is asked for once more.
ALTER TABLE catalog_titles ADD COLUMN overview TEXT;
ALTER TABLE catalog_titles ADD COLUMN backdrop TEXT;
ALTER TABLE catalog_titles ADD COLUMN minutes INTEGER;
ALTER TABLE catalog_titles ADD COLUMN last_year INTEGER;
ALTER TABLE catalog_titles ADD COLUMN is_complete INTEGER NOT NULL DEFAULT 0;

-- The episodes that the viewer has, by the number of their series in the catalog.
CREATE TABLE catalog_episodes (
    series INTEGER NOT NULL,
    season INTEGER NOT NULL,
    number INTEGER NOT NULL,
    title TEXT,
    overview TEXT,
    still TEXT,
    minutes INTEGER,
    read_at INTEGER NOT NULL,
    PRIMARY KEY (series, season, number)
) STRICT, WITHOUT ROWID;
