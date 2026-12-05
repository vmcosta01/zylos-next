-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS takeover_sessions (
    id TEXT PRIMARY KEY,
    agent_id TEXT NOT NULL,
    browser_target_url TEXT NOT NULL,
    cdp_ws_url TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending_approval',
    initiated_by TEXT NOT NULL,
    approved_by TEXT,
    reason TEXT NOT NULL,
    started_at TEXT NOT NULL,
    ended_at TEXT,
    message_count INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS takeover_messages (
    id TEXT PRIMARY KEY,
    session_id TEXT NOT NULL REFERENCES takeover_sessions(id) ON DELETE CASCADE,
    direction TEXT NOT NULL,
    method TEXT,
    payload_size INTEGER NOT NULL,
    timestamp TEXT NOT NULL,
    payload TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_takeover_sessions_agent ON takeover_sessions(agent_id);
CREATE INDEX IF NOT EXISTS idx_takeover_sessions_status ON takeover_sessions(status);
CREATE INDEX IF NOT EXISTS idx_takeover_messages_session ON takeover_messages(session_id);
CREATE INDEX IF NOT EXISTS idx_takeover_messages_ts ON takeover_messages(timestamp);
