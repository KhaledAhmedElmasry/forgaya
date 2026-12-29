-- What the catalog has of the story worlds that the viewer has a series of.
CREATE TABLE catalog_universes (
    name TEXT PRIMARY KEY,
    asked INTEGER NOT NULL,
    read_at INTEGER NOT NULL
) STRICT;

CREATE TABLE catalog_universe_series (
    universe TEXT NOT NULL,
    position INTEGER NOT NULL,
    id INTEGER NOT NULL,
    title TEXT NOT NULL,
    released TEXT,
    poster TEXT,
    PRIMARY KEY (universe, position)
) STRICT, WITHOUT ROWID;
