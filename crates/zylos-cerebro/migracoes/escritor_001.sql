-- O que as páginas que se escrevem (F89.7) já leram, gastaram e mudaram.
CREATE TABLE fila (
    n INTEGER PRIMARY KEY,
    fonte TEXT NOT NULL UNIQUE,
    resumo TEXT NOT NULL,
    dados TEXT NOT NULL,
    estado TEXT NOT NULL DEFAULT 'espera',
    tentativas INTEGER NOT NULL DEFAULT 0,
    erro TEXT NOT NULL DEFAULT '',
    -- A proposta do modelo, guardada antes de mexer nas páginas: uma queda não paga duas vezes.
    rascunho TEXT
) STRICT;
CREATE TABLE gastos (dia TEXT PRIMARY KEY, usd REAL NOT NULL) STRICT;
CREATE TABLE provas (
    pagina TEXT NOT NULL,
    origem TEXT NOT NULL,
    fato TEXT NOT NULL,
    trecho TEXT NOT NULL,
    PRIMARY KEY (pagina, origem, fato)
) STRICT;
CREATE TABLE escritas (
    n INTEGER PRIMARY KEY,
    quando TEXT NOT NULL,
    pagina TEXT NOT NULL,
    titulo TEXT NOT NULL,
    fonte TEXT NOT NULL,
    -- 0: a página nasceu aqui.
    antes INTEGER NOT NULL,
    depois INTEGER NOT NULL,
    desfeita INTEGER NOT NULL DEFAULT 0
) STRICT;
