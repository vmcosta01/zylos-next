-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS acesso_audit (
                id TEXT PRIMARY KEY,
                tenant TEXT NOT NULL,
                ator TEXT NOT NULL,
                acao TEXT NOT NULL,
                alvo TEXT NOT NULL,
                status INTEGER NOT NULL,
                sucesso INTEGER NOT NULL,
                criado_em TEXT NOT NULL
            );

CREATE INDEX IF NOT EXISTS idx_acesso_tenant ON acesso_audit(tenant, criado_em DESC);
