ALTER TABLE books ADD COLUMN source_import_path TEXT;

CREATE UNIQUE INDEX IF NOT EXISTS idx_books_source_import_path
    ON books(source_import_path)
    WHERE source_import_path IS NOT NULL;
