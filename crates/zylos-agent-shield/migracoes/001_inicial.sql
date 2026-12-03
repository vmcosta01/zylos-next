-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS shield_audit (id TEXT PRIMARY KEY, timestamp TEXT NOT NULL, event_type TEXT NOT NULL, actor TEXT NOT NULL, target TEXT NOT NULL, details TEXT NOT NULL, severity TEXT NOT NULL, fingerprint TEXT NOT NULL);

CREATE INDEX IF NOT EXISTS idx_shield_audit_ts ON shield_audit(timestamp);

CREATE INDEX IF NOT EXISTS idx_shield_audit_severity ON shield_audit(severity);

CREATE INDEX IF NOT EXISTS idx_shield_audit_event ON shield_audit(event_type);
