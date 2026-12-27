-- What was watched as Forgaya 0.5.0 saved it. Never change this file: it proves that people
-- who update keep it.
CREATE TABLE folders (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    main TEXT NOT NULL,
    movies TEXT NOT NULL,
    series TEXT NOT NULL
) STRICT;

CREATE TABLE files (
    kind TEXT NOT NULL CHECK (kind IN ('movies', 'series')),
    path TEXT NOT NULL,
    size INTEGER NOT NULL,
    modified INTEGER NOT NULL,
    PRIMARY KEY (kind, path)
) STRICT, WITHOUT ROWID;
CREATE TABLE matches (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    name TEXT NOT NULL,
    year INTEGER NOT NULL,
    state TEXT NOT NULL,
    catalog_id INTEGER,
    decided_at INTEGER NOT NULL,
    PRIMARY KEY (kind, name, year)
) STRICT, WITHOUT ROWID;

CREATE TABLE catalog_titles (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    id INTEGER NOT NULL,
    title TEXT NOT NULL,
    year INTEGER,
    poster TEXT,
    collection INTEGER,
    read_at INTEGER NOT NULL,
    PRIMARY KEY (kind, id)
) STRICT, WITHOUT ROWID;

CREATE TABLE catalog_collections (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    poster TEXT,
    read_at INTEGER NOT NULL
) STRICT;

CREATE TABLE catalog_parts (
    collection INTEGER NOT NULL,
    position INTEGER NOT NULL,
    id INTEGER NOT NULL,
    title TEXT NOT NULL,
    released TEXT,
    poster TEXT,
    PRIMARY KEY (collection, position)
) STRICT, WITHOUT ROWID;
ALTER TABLE catalog_titles ADD COLUMN overview TEXT;
ALTER TABLE catalog_titles ADD COLUMN backdrop TEXT;
ALTER TABLE catalog_titles ADD COLUMN minutes INTEGER;
ALTER TABLE catalog_titles ADD COLUMN last_year INTEGER;
ALTER TABLE catalog_titles ADD COLUMN is_complete INTEGER NOT NULL DEFAULT 0;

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
INSERT INTO progress VALUES ('movie', 'paperboats', 2011, -1, -1, 0, 1800250, 3600000, 'Paper Boats (2011).mkv', 1790000000);
INSERT INTO progress VALUES ('series', 'tide', 0, 1, 2, 1, NULL, NULL, NULL, 1790000001);
PRAGMA user_version = 4;
