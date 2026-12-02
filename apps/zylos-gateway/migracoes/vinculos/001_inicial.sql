-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS vinculos_canais (
                    canal TEXT NOT NULL,
                    usuario TEXT NOT NULL,
                    tenant TEXT NOT NULL,
                    dono TEXT NOT NULL,
                    papeis TEXT NOT NULL,
                    criado_em INTEGER NOT NULL,
                    PRIMARY KEY (canal, usuario)
                );
                CREATE INDEX IF NOT EXISTS vinculos_canais_dono ON vinculos_canais(tenant, dono);
                CREATE TABLE IF NOT EXISTS codigos_vinculo (
                    hash TEXT PRIMARY KEY,
                    tenant TEXT NOT NULL,
                    dono TEXT NOT NULL,
                    papeis TEXT NOT NULL,
                    expira_em INTEGER NOT NULL
                );
