CREATE TABLE IF NOT EXISTS library_ai_messages (
    id TEXT PRIMARY KEY NOT NULL,
    role TEXT NOT NULL,
    content TEXT NOT NULL,
    citations_json TEXT,
    created_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_library_ai_messages_created ON library_ai_messages(created_at);
