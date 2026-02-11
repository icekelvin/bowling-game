-- Bowling game database schema

-- Games table
CREATE TABLE IF NOT EXISTS games (
    id TEXT PRIMARY KEY,
    started_at TEXT NOT NULL,
    completed_at TEXT,
    final_score INTEGER,
    is_complete BOOLEAN NOT NULL DEFAULT 0
);

-- Rolls table
CREATE TABLE IF NOT EXISTS rolls (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    game_id TEXT NOT NULL,
    frame_number INTEGER NOT NULL,
    roll_number INTEGER NOT NULL,
    pins_knocked INTEGER NOT NULL CHECK(pins_knocked >= 0 AND pins_knocked <= 10),
    created_at TEXT NOT NULL,
    FOREIGN KEY (game_id) REFERENCES games(id) ON DELETE CASCADE
);

-- Indexes for performance
CREATE INDEX IF NOT EXISTS idx_games_completed ON games(completed_at);
CREATE INDEX IF NOT EXISTS idx_rolls_game ON rolls(game_id);
CREATE INDEX IF NOT EXISTS idx_rolls_frame ON rolls(game_id, frame_number);
