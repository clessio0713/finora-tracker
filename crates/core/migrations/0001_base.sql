CREATE TABLE settings (id INTEGER PRIMARY KEY CHECK (id = 1), json TEXT NOT NULL) STRICT;

CREATE TABLE categories (
  id     TEXT PRIMARY KEY,
  name   TEXT NOT NULL DEFAULT '',          -- vuoto = categoria di serie, tradotta dall'interfaccia
  flow   TEXT NOT NULL CHECK (flow IN ('out', 'in')),
  color  TEXT NOT NULL,
  budget INTEGER CHECK (budget > 0),        -- centesimi al mese
  pos    INTEGER NOT NULL DEFAULT 0
) STRICT;

CREATE TABLE items (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  kind          TEXT NOT NULL CHECK (kind IN ('subscription', 'instalment', 'recurring', 'single')),
  flow          TEXT NOT NULL CHECK (flow IN ('out', 'in')),
  category      TEXT NOT NULL REFERENCES categories (id),
  every         INTEGER NOT NULL CHECK (every > 0),
  unit          TEXT NOT NULL CHECK (unit IN ('d', 'w', 'm')),
  start         TEXT NOT NULL,
  count         INTEGER CHECK (count > 0),
  end_on        TEXT,
  trial_end     TEXT,
  autopay       INTEGER NOT NULL,
  settled_until TEXT,
  url           TEXT NOT NULL,
  cancel_url    TEXT NOT NULL,
  low_use       INTEGER NOT NULL,
  remind        TEXT,
  note          TEXT NOT NULL,
  sample        INTEGER NOT NULL
) STRICT;

CREATE TABLE prices (
  item_id    TEXT NOT NULL REFERENCES items (id) ON DELETE CASCADE,
  valid_from TEXT NOT NULL,
  amount     INTEGER NOT NULL CHECK (amount > 0),
  PRIMARY KEY (item_id, valid_from)
) STRICT, WITHOUT ROWID;

CREATE TABLE plan (
  item_id TEXT NOT NULL REFERENCES items (id) ON DELETE CASCADE,
  due     TEXT NOT NULL,
  amount  INTEGER NOT NULL CHECK (amount > 0),
  PRIMARY KEY (item_id, due)
) STRICT, WITHOUT ROWID;

CREATE TABLE payments (
  item_id TEXT NOT NULL REFERENCES items (id) ON DELETE CASCADE,
  due     TEXT NOT NULL,
  paid_on TEXT NOT NULL,
  amount  INTEGER NOT NULL CHECK (amount > 0),
  PRIMARY KEY (item_id, due)
) STRICT, WITHOUT ROWID;
