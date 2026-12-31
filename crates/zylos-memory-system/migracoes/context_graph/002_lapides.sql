CREATE TABLE IF NOT EXISTS lapides (
id TEXT PRIMARY KEY,
scope TEXT NOT NULL,
owner_id TEXT NOT NULL,
content_hash TEXT NOT NULL,
no_json TEXT NOT NULL,
arestas_json TEXT NOT NULL,
motivo TEXT NOT NULL,
apagada_em TEXT NOT NULL,
expira_em TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_lapides_owner ON lapides(owner_id);
CREATE INDEX IF NOT EXISTS idx_lapides_expira ON lapides(expira_em);
