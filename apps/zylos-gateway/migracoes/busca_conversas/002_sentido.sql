-- 89.4c: cada pedido da pessoa com a resposta final, e o vetor de cada troca.
CREATE TABLE trocas (
    fonte TEXT NOT NULL,
    msg TEXT NOT NULL,
    -- O rowid, em `mensagens`, do pedido que abre a troca.
    linha INTEGER NOT NULL,
    hash TEXT NOT NULL,
    texto TEXT NOT NULL,
    PRIMARY KEY (fonte, msg)
) WITHOUT ROWID;
CREATE INDEX trocas_hash ON trocas (hash);
CREATE TABLE vetores (
    hash TEXT NOT NULL,
    modelo TEXT NOT NULL,
    vetor BLOB NOT NULL,
    PRIMARY KEY (hash, modelo)
);
-- O índice é derivado: a próxima busca refaz tudo, já com as trocas.
DELETE FROM mensagens;
DELETE FROM fontes;
