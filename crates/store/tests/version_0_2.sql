-- The data as Forgaya 0.2.0 made it. Never change this file: it proves that people
-- who update keep their library.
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
INSERT INTO folders VALUES (1, '/media', 'Films', 'Shows');
INSERT INTO files VALUES ('movies', 'Paper Boats (2011).mkv', 900, 5);
PRAGMA user_version = 1;
