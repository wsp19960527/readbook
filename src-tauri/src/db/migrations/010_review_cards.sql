CREATE TABLE IF NOT EXISTS review_cards (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT NOT NULL,
    source_type TEXT NOT NULL,
    source_id TEXT,
    source_anchor TEXT,
    front TEXT NOT NULL,
    back TEXT NOT NULL,
    ease_factor REAL NOT NULL DEFAULT 2.5,
    interval_days INTEGER NOT NULL DEFAULT 0,
    repetitions INTEGER NOT NULL DEFAULT 0,
    next_review TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_review_cards_source
    ON review_cards(book_id, source_type, source_id)
    WHERE source_id IS NOT NULL;

CREATE INDEX IF NOT EXISTS idx_review_cards_next_review ON review_cards(next_review);
