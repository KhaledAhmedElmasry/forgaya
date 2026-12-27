-- The data as Forgaya 0.3.0 made it. Never change this file: it proves that people
-- who update keep their library, its names and its posters.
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
INSERT INTO folders VALUES (1, '/media', 'Films', 'Shows');
INSERT INTO files VALUES ('movies', 'Paper Boats (2011).mkv', 900, 5);
INSERT INTO files VALUES ('series', 'Harbor Patrol/S01E01.mkv', 900, 5);
INSERT INTO matches VALUES ('movie', 'paperboats', 2011, 'sure', 1, 1790000000);
INSERT INTO matches VALUES ('series', 'harborpatrol', 0, 'picked', 5, 1790000000);
INSERT INTO matches VALUES ('movie', 'birthday', 0, 'kept', NULL, 1790000000);
INSERT INTO catalog_titles VALUES ('movie', 1, 'Paper Boats', 2011, '/1.jpg', 70, 1790000000);
INSERT INTO catalog_titles VALUES ('series', 5, 'Harbor Patrol', 2008, NULL, NULL, 1790000000);
INSERT INTO catalog_collections VALUES (70, 'Paper Collection', '/70.jpg', 1790000000);
INSERT INTO catalog_parts VALUES (70, 0, 1, 'Paper Boats', '2011-07-12', '/1.jpg');
PRAGMA user_version = 2;
