-- Só o que os arquivos não guardam: quem é cada arquivo e o que ele já disse.
CREATE TABLE paginas (
    id TEXT PRIMARY KEY,
    arquivo TEXT NOT NULL,
    resumo TEXT NOT NULL,
    versao INTEGER NOT NULL,
    quando TEXT NOT NULL
);

CREATE TABLE versoes (
    pagina_id TEXT NOT NULL,
    versao INTEGER NOT NULL,
    quando TEXT NOT NULL,
    autor TEXT NOT NULL,
    texto TEXT NOT NULL,
    PRIMARY KEY (pagina_id, versao)
);
