CREATE TABLE reading_passages (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    section TEXT NOT NULL,
    anchor TEXT NOT NULL,
    start_offset INTEGER NOT NULL,
    end_offset INTEGER NOT NULL,
    text TEXT NOT NULL,
    summary_id TEXT REFERENCES summaries(id),
    created_at TEXT NOT NULL
);
CREATE INDEX idx_reading_passages_book ON reading_passages(book_id, section, start_offset);
