-- A revisão de saúde (F89.9): o que ela achou, o que consertou e quando passou.
ALTER TABLE escritas ADD COLUMN consertos TEXT NOT NULL DEFAULT '[]';
CREATE TABLE saude (
    n INTEGER PRIMARY KEY,
    chave TEXT NOT NULL UNIQUE,
    especie TEXT NOT NULL,
    pagina TEXT NOT NULL,
    dados TEXT NOT NULL,
    -- 'aberto', ou 'certo' quando a pessoa disse que não é defeito.
    estado TEXT NOT NULL DEFAULT 'aberto'
) STRICT;
CREATE TABLE revisoes (
    n INTEGER PRIMARY KEY,
    quando TEXT NOT NULL,
    paginas INTEGER NOT NULL,
    consertos INTEGER NOT NULL
) STRICT;
-- As páginas cujos fatos o modelo já comparou, e quais eram os fatos.
CREATE TABLE julgadas (
    pagina TEXT PRIMARY KEY,
    quando TEXT NOT NULL,
    resumo TEXT NOT NULL
) STRICT;
