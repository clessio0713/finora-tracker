-- Icona scelta dall'utente nella raccolta dei servizi; vuota = riconosciuta dal nome.
ALTER TABLE items ADD COLUMN icon TEXT NOT NULL DEFAULT '';
