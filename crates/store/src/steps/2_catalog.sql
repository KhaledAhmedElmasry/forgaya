-- Which title of the catalog each title of the viewer is. Year 0 is none.
CREATE TABLE matches (
    kind TEXT NOT NULL CHECK (kind IN ('movie', 'series')),
    name TEXT NOT NULL,
    year INTEGER NOT NULL,
    state TEXT NOT NULL,
    catalog_id INTEGER,
    decided_at INTEGER NOT NULL,
    PRIMARY KEY (kind, name, year)
) STRICT, WITHOUT ROWID;

-- What the catalog said. It has to be read again within 6 months.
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
