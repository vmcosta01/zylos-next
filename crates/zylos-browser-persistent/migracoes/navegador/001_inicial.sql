-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS browser_sessions (
    session_id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    profile_dir TEXT NOT NULL,
    created_at TEXT NOT NULL,
    last_used_at TEXT NOT NULL,
    user_agent TEXT,
    viewport_width INTEGER NOT NULL DEFAULT 1280,
    viewport_height INTEGER NOT NULL DEFAULT 720,
    extra_headers TEXT NOT NULL DEFAULT '{}',
    tags TEXT NOT NULL DEFAULT '[]'
);
CREATE INDEX IF NOT EXISTS idx_browser_sessions_agent ON browser_sessions(agent_id);

CREATE TABLE IF NOT EXISTS browser_cookies (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL REFERENCES browser_sessions(session_id) ON DELETE CASCADE,
    name TEXT NOT NULL,
    value TEXT NOT NULL,
    domain TEXT NOT NULL,
    path TEXT NOT NULL DEFAULT '/',
    expires TEXT,
    secure INTEGER NOT NULL DEFAULT 0,
    http_only INTEGER NOT NULL DEFAULT 0,
    same_site TEXT NOT NULL DEFAULT 'lax',
    UNIQUE(session_id, name, domain, path)
);
CREATE INDEX IF NOT EXISTS idx_browser_cookies_session ON browser_cookies(session_id);

CREATE TABLE IF NOT EXISTS browser_storage (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL REFERENCES browser_sessions(session_id) ON DELETE CASCADE,
    origin TEXT NOT NULL,
    key TEXT NOT NULL,
    value TEXT NOT NULL,
    storage_type TEXT NOT NULL DEFAULT 'local',
    UNIQUE(session_id, origin, key, storage_type)
);
CREATE INDEX IF NOT EXISTS idx_browser_storage_session ON browser_storage(session_id);
