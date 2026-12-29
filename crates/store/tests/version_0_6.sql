-- What Forgaya 0.6.0 remembered of an account. Never change this file: it proves that people
-- who update keep it.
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
INSERT INTO "account" VALUES(1,'viewer@example.com',NULL,1,0,1,1798300000,0,1);
CREATE TABLE account_titles (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    id INTEGER NOT NULL,
    standing TEXT NOT NULL CHECK (standing IN ('sent', 'there', 'removed')),
    removed_after INTEGER,
    added_at INTEGER,
    PRIMARY KEY (kind, id)
) STRICT, WITHOUT ROWID;
INSERT INTO "account_titles" VALUES('movie',5,'there',NULL,1798000000);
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
INSERT INTO "account_videos" VALUES('movie',5,-1,-1,0,61000,2700000,1798299990,1798299000,1,1798299999);
INSERT INTO "account_videos" VALUES('movie',5,0,0,0,NULL,NULL,NULL,0,NULL,NULL);
CREATE TABLE catalog_collections (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    poster TEXT,
    read_at INTEGER NOT NULL
) STRICT;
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
CREATE TABLE catalog_parts (
    collection INTEGER NOT NULL,
    position INTEGER NOT NULL,
    id INTEGER NOT NULL,
    title TEXT NOT NULL,
    released TEXT,
    poster TEXT,
    PRIMARY KEY (collection, position)
) STRICT, WITHOUT ROWID;
CREATE TABLE catalog_titles (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    id INTEGER NOT NULL,
    title TEXT NOT NULL,
    year INTEGER,
    poster TEXT,
    collection INTEGER,
    read_at INTEGER NOT NULL, overview TEXT, backdrop TEXT, minutes INTEGER, last_year INTEGER, is_complete INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (kind, id)
) STRICT, WITHOUT ROWID;
CREATE TABLE files (
    kind TEXT NOT NULL CHECK (kind IN ('movies', 'series')),
    path TEXT NOT NULL,
    size INTEGER NOT NULL,
    modified INTEGER NOT NULL,
    PRIMARY KEY (kind, path)
) STRICT, WITHOUT ROWID;
CREATE TABLE folders (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    main TEXT NOT NULL,
    movies TEXT NOT NULL,
    series TEXT NOT NULL
) STRICT;
CREATE TABLE matches (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    name TEXT NOT NULL,
    year INTEGER NOT NULL,
    state TEXT NOT NULL,
    catalog_id INTEGER,
    decided_at INTEGER NOT NULL,
    PRIMARY KEY (kind, name, year)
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
    changed_at INTEGER NOT NULL, unmarked_at INTEGER,
    PRIMARY KEY (kind, name, year, season, episode)
) STRICT, WITHOUT ROWID;
PRAGMA user_version = 5;
