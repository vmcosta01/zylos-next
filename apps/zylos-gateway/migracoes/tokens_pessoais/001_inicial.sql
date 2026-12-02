-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS tokens_pessoais (
                    id TEXT PRIMARY KEY,
                    tenant TEXT NOT NULL,
                    dono TEXT NOT NULL,
                    nome TEXT NOT NULL,
                    papeis TEXT NOT NULL,
                    escopos TEXT NOT NULL,
                    hash TEXT NOT NULL,
                    criado_em INTEGER NOT NULL,
                    expira_em INTEGER NOT NULL,
                    ultimo_uso INTEGER,
                    sem_login INTEGER NOT NULL DEFAULT 0
                );
                CREATE INDEX IF NOT EXISTS tokens_pessoais_dono ON tokens_pessoais(tenant, dono);
