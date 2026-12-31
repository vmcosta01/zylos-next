-- 79.9: índice derivado das conversas (pode ser apagado; a próxima busca refaz).
CREATE TABLE fontes (
    chave TEXT PRIMARY KEY,
    marca TEXT NOT NULL
);
CREATE VIRTUAL TABLE mensagens USING fts5(
    texto,
    fonte UNINDEXED,
    tarefa UNINDEXED,
    msg UNINDEXED,
    papel UNINDEXED,
    em UNINDEXED,
    tokenize='unicode61 remove_diacritics 2'
);
