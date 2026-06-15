ALTER TABLE books ADD COLUMN current_anchor TEXT;

CREATE TABLE IF NOT EXISTS chapters (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT NOT NULL,
    title TEXT NOT NULL,
    chapter_index INTEGER NOT NULL,
    anchor_start TEXT,
    text_cache_path TEXT NOT NULL,
    html_cache_path TEXT,
    word_count INTEGER,
    FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE
);

CREATE INDEX IF NOT EXISTS idx_chapters_book_id ON chapters(book_id, chapter_index);

CREATE TABLE IF NOT EXISTS annotations (
    id TEXT PRIMARY KEY NOT NULL,
    book_id TEXT NOT NULL,
    chapter_id TEXT,
    anchor_type TEXT NOT NULL,
    anchor_value TEXT NOT NULL,
    color TEXT NOT NULL DEFAULT 'yellow',
    selected_text TEXT NOT NULL,
    note_text TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE CASCADE,
    FOREIGN KEY (chapter_id) REFERENCES chapters(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_annotations_book_id ON annotations(book_id);
