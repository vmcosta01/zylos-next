-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS reactions (
                message_id TEXT NOT NULL,
                emoji TEXT NOT NULL,
                user TEXT NOT NULL,
                created_at INTEGER NOT NULL,
                PRIMARY KEY (message_id, emoji, user)
            );
