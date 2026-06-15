CREATE TABLE IF NOT EXISTS dict_entries (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    word TEXT NOT NULL,
    lang TEXT NOT NULL DEFAULT 'en',
    phonetic TEXT,
    definition TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE(word, lang)
);

CREATE INDEX IF NOT EXISTS idx_dict_entries_word_lang ON dict_entries(word, lang);
