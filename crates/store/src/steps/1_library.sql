-- One row at most: the folders the viewer chose.
CREATE TABLE folders (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    main TEXT NOT NULL,
    movies TEXT NOT NULL,
    series TEXT NOT NULL
) STRICT;

-- What the last check found. It can always be read again from the folders.
CREATE TABLE files (
    kind TEXT NOT NULL CHECK (kind IN ('movies', 'series')),
    path TEXT NOT NULL,
    size INTEGER NOT NULL,
    modified INTEGER NOT NULL,
    PRIMARY KEY (kind, path)
) STRICT, WITHOUT ROWID;
