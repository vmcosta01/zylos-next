-- A fonte que tem um número da página de um cliente, mas que pode ser de outra pessoa (F89.15).
-- A escrita só a lê depois que a pessoa diz de quem é.
CREATE TABLE donos (
    fonte TEXT PRIMARY KEY,
    titulo TEXT NOT NULL,
    -- Em JSON.
    candidatos TEXT NOT NULL,
    respondida INTEGER NOT NULL DEFAULT 0,
    -- Nulo depois da resposta: de cliente nenhum.
    cliente TEXT
) STRICT;
