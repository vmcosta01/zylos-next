-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS revoked_jtis (
                 jti TEXT PRIMARY KEY,
                 exp INTEGER NOT NULL
             );
             CREATE INDEX IF NOT EXISTS idx_revoked_exp ON revoked_jtis(exp);
