-- What the account tells of new episodes, as it said it last.
CREATE TABLE switches (
    series INTEGER PRIMARY KEY,
    is_on INTEGER NOT NULL,
    name TEXT
) STRICT;

CREATE TABLE notices (
    id TEXT PRIMARY KEY,
    -- Where it stands in the list.
    place INTEGER NOT NULL,
    series INTEGER,
    title TEXT NOT NULL,
    words TEXT NOT NULL,
    -- -1 when it is not about one episode, as in the other tables.
    season INTEGER NOT NULL,
    episode INTEGER NOT NULL,
    episode_name TEXT,
    is_read INTEGER NOT NULL,
    made_at INTEGER NOT NULL
) STRICT;

-- One row, or none before the account was asked.
CREATE TABLE news (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    can_notify INTEGER NOT NULL,
    unread INTEGER NOT NULL,
    told_until INTEGER
) STRICT;

-- What the viewer chose for this computer. Without a row, everything is as at the start.
CREATE TABLE settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    notices_on_desktop INTEGER NOT NULL
) STRICT;
