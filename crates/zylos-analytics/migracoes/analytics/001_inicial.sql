-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS events (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    ts          INTEGER NOT NULL,
    agent       TEXT NOT NULL,
    skill       TEXT NOT NULL,
    success     INTEGER NOT NULL,
    latency_ms  INTEGER NOT NULL,
    cost_usd    REAL NOT NULL DEFAULT 0,
    tokens      INTEGER NOT NULL DEFAULT 0,
    dims        TEXT NOT NULL DEFAULT '{}'
);
CREATE INDEX IF NOT EXISTS idx_events_ts ON events(ts);
CREATE INDEX IF NOT EXISTS idx_events_skill_ts ON events(skill, ts);
CREATE INDEX IF NOT EXISTS idx_events_agent_ts ON events(agent, ts);
-- filtros por latência (min/max_latency_ms): COUNT coberto pelo índice
CREATE INDEX IF NOT EXISTS idx_events_latency_ts ON events(latency_ms, ts);

CREATE TABLE IF NOT EXISTS events_archive (
    id          INTEGER PRIMARY KEY,
    ts          INTEGER NOT NULL,
    agent       TEXT NOT NULL,
    skill       TEXT NOT NULL,
    success     INTEGER NOT NULL,
    latency_ms  INTEGER NOT NULL,
    cost_usd    REAL NOT NULL DEFAULT 0,
    tokens      INTEGER NOT NULL DEFAULT 0,
    dims        TEXT NOT NULL DEFAULT '{}'
);
CREATE INDEX IF NOT EXISTS idx_archive_ts ON events_archive(ts);
CREATE INDEX IF NOT EXISTS idx_archive_latency_ts ON events_archive(latency_ms, ts);

CREATE VIEW IF NOT EXISTS all_events AS
    SELECT id, ts, agent, skill, success, latency_ms, cost_usd, tokens, dims FROM events
    UNION ALL
    SELECT id, ts, agent, skill, success, latency_ms, cost_usd, tokens, dims FROM events_archive;

CREATE TABLE IF NOT EXISTS rollup_hourly (
    hour        INTEGER NOT NULL,
    agent       TEXT NOT NULL,
    skill       TEXT NOT NULL,
    n           INTEGER NOT NULL,
    ok          INTEGER NOT NULL,
    lat_sum     INTEGER NOT NULL,
    lat_max     INTEGER NOT NULL,
    cost        REAL NOT NULL,
    tokens      INTEGER NOT NULL,
    PRIMARY KEY (hour, agent, skill)
) WITHOUT ROWID;
CREATE INDEX IF NOT EXISTS idx_rollup_skill ON rollup_hourly(skill, hour);
CREATE INDEX IF NOT EXISTS idx_rollup_agent ON rollup_hourly(agent, hour);

CREATE TABLE IF NOT EXISTS rollup_dim_hourly (
    dkey        TEXT NOT NULL,
    dval        TEXT NOT NULL,
    hour        INTEGER NOT NULL,
    agent       TEXT NOT NULL,
    skill       TEXT NOT NULL,
    n           INTEGER NOT NULL,
    ok          INTEGER NOT NULL,
    lat_sum     INTEGER NOT NULL,
    lat_max     INTEGER NOT NULL,
    cost        REAL NOT NULL,
    tokens      INTEGER NOT NULL,
    PRIMARY KEY (dkey, dval, hour, agent, skill)
) WITHOUT ROWID;

CREATE TABLE IF NOT EXISTS meta (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
