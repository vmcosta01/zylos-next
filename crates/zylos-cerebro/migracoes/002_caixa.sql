-- F89.12: a caixa de entrada. O recado entra aqui antes de qualquer outra coisa. Depois que ele
-- vai para uma página, ou é descartado, fica só a chave, para o mesmo recado não entrar de novo.
CREATE TABLE caixa (
    chave TEXT PRIMARY KEY,
    quando TEXT NOT NULL,
    canal TEXT NOT NULL,
    texto TEXT NOT NULL,
    -- O pedaço que diz o lugar, quando ele não faz parte do recado ("anota isso na página X").
    onde TEXT,
    -- 'novo', 'duvida' ou 'resolvido'
    estado TEXT NOT NULL DEFAULT 'novo',
    pagina TEXT
);
CREATE INDEX caixa_estado ON caixa (estado);
