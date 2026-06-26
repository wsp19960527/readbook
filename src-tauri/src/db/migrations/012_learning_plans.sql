CREATE TABLE IF NOT EXISTS learning_goals (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    description TEXT,
    target_date TEXT,
    cadence TEXT NOT NULL DEFAULT 'daily',
    daily_minutes INTEGER NOT NULL DEFAULT 30,
    status TEXT NOT NULL DEFAULT 'active',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS plan_items (
    id TEXT PRIMARY KEY NOT NULL,
    goal_id TEXT NOT NULL,
    book_id TEXT,
    external_book_title TEXT,
    title TEXT NOT NULL,
    description TEXT,
    target_minutes INTEGER NOT NULL DEFAULT 0,
    due_date TEXT,
    sort_order INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    FOREIGN KEY (goal_id) REFERENCES learning_goals(id) ON DELETE CASCADE,
    FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_plan_items_goal ON plan_items(goal_id);
CREATE INDEX IF NOT EXISTS idx_plan_items_due ON plan_items(due_date);
CREATE INDEX IF NOT EXISTS idx_learning_goals_status ON learning_goals(status);

CREATE TABLE IF NOT EXISTS user_memories (
    id TEXT PRIMARY KEY NOT NULL,
    memory_type TEXT NOT NULL,
    book_id TEXT,
    content TEXT NOT NULL,
    created_at TEXT NOT NULL,
    FOREIGN KEY (book_id) REFERENCES books(id) ON DELETE SET NULL
);

CREATE INDEX IF NOT EXISTS idx_user_memories_created ON user_memories(created_at DESC);
