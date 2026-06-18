CREATE TABLE IF NOT EXISTS mindmaps (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT NOT NULL UNIQUE,
    content_json TEXT NOT NULL,
    model TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_mindmaps_book_id ON mindmaps(book_id);
