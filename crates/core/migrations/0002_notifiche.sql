-- Avvisi già mostrati sul computer, per non ripeterli a ogni avvio.
CREATE TABLE notified (key TEXT PRIMARY KEY, shown_on TEXT NOT NULL) STRICT, WITHOUT ROWID;
