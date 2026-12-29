-- O livro de honorários como a F85.9 o criava (versão 1), com dados inventados.
CREATE TABLE IF NOT EXISTS contratos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    titulo TEXT NOT NULL,
    cliente TEXT NOT NULL,
    processo TEXT,
    fixo_centavos INTEGER,
    fixo_periodicidade TEXT NOT NULL,
    hora_centavos INTEGER,
    exito_centesimos INTEGER,
    inicio TEXT NOT NULL,
    encerrado_em TEXT
);

CREATE TABLE IF NOT EXISTS horas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    dia TEXT NOT NULL,
    minutos INTEGER NOT NULL,
    descricao TEXT NOT NULL,
    centavos_hora INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS exitos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    dia TEXT NOT NULL,
    base_centavos INTEGER NOT NULL,
    descricao TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS faturas (
    numero INTEGER PRIMARY KEY AUTOINCREMENT,
    contrato INTEGER NOT NULL REFERENCES contratos(id),
    titulo TEXT NOT NULL,
    cliente TEXT NOT NULL,
    de TEXT NOT NULL,
    ate TEXT NOT NULL,
    vencimento TEXT NOT NULL,
    total_centavos INTEGER NOT NULL,
    nota_fiscal TEXT,
    motivo_cancelamento TEXT
);

CREATE TABLE IF NOT EXISTS fatura_itens (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fatura INTEGER NOT NULL REFERENCES faturas(numero),
    chave TEXT NOT NULL,
    tipo TEXT NOT NULL,
    descricao TEXT NOT NULL,
    centavos INTEGER NOT NULL,
    viva INTEGER NOT NULL DEFAULT 1
);

CREATE UNIQUE INDEX IF NOT EXISTS fatura_itens_viva_unica
    ON fatura_itens(chave) WHERE viva = 1;

CREATE TABLE IF NOT EXISTS pagamentos (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    fatura INTEGER NOT NULL REFERENCES faturas(numero),
    dia TEXT NOT NULL,
    centavos INTEGER NOT NULL,
    estornado INTEGER NOT NULL DEFAULT 0,
    motivo_estorno TEXT
);

CREATE TABLE IF NOT EXISTS registro (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    quando TEXT NOT NULL,
    quem TEXT NOT NULL,
    acao TEXT NOT NULL,
    alvo TEXT NOT NULL,
    detalhe TEXT NOT NULL
);

CREATE TRIGGER IF NOT EXISTS registro_sem_update
BEFORE UPDATE ON registro
BEGIN
    SELECT RAISE(ABORT, 'o registro não pode ser alterado');
END;

CREATE TRIGGER IF NOT EXISTS registro_sem_delete
BEFORE DELETE ON registro
BEGIN
    SELECT RAISE(ABORT, 'o registro não pode ser apagado');
END;

CREATE TRIGGER IF NOT EXISTS faturas_sem_delete
BEFORE DELETE ON faturas
BEGIN
    SELECT RAISE(ABORT, 'fatura não pode ser apagada');
END;

CREATE TRIGGER IF NOT EXISTS fatura_itens_sem_delete
BEFORE DELETE ON fatura_itens
BEGIN
    SELECT RAISE(ABORT, 'item de fatura não pode ser apagado');
END;

CREATE TRIGGER IF NOT EXISTS fatura_itens_so_viva
BEFORE UPDATE ON fatura_itens
WHEN NOT (NEW.viva = 0 AND OLD.viva = 1 AND NEW.fatura = OLD.fatura
    AND NEW.chave = OLD.chave AND NEW.tipo = OLD.tipo
    AND NEW.descricao = OLD.descricao AND NEW.centavos = OLD.centavos)
BEGIN
    SELECT RAISE(ABORT, 'item de fatura só pode perder a marca de viva');
END;

CREATE TRIGGER IF NOT EXISTS faturas_sem_mudar
BEFORE UPDATE ON faturas
WHEN NEW.numero <> OLD.numero OR NEW.contrato <> OLD.contrato
    OR NEW.titulo <> OLD.titulo OR NEW.cliente <> OLD.cliente
    OR NEW.vencimento <> OLD.vencimento OR NEW.de <> OLD.de OR NEW.ate <> OLD.ate OR NEW.total_centavos <> OLD.total_centavos
    OR OLD.motivo_cancelamento IS NOT NULL
BEGIN
    SELECT RAISE(ABORT, 'fatura fechada não muda');
END;

CREATE TRIGGER IF NOT EXISTS horas_sem_mudar
BEFORE UPDATE ON horas
BEGIN
    SELECT RAISE(ABORT, 'hora anotada não muda; apague e anote de novo');
END;

CREATE TRIGGER IF NOT EXISTS horas_em_fatura_viva
BEFORE DELETE ON horas
WHEN EXISTS (
    SELECT 1 FROM fatura_itens
    WHERE tipo = 'hora' AND chave = 'hora:' || OLD.id AND viva = 1
)
BEGIN
    SELECT RAISE(ABORT, 'hora em fatura viva não pode ser apagada');
END;

CREATE TRIGGER IF NOT EXISTS exitos_sem_mudar
BEFORE UPDATE ON exitos
BEGIN
    SELECT RAISE(ABORT, 'êxito anotado não muda; apague e anote de novo');
END;

CREATE TRIGGER IF NOT EXISTS exitos_em_fatura_viva
BEFORE DELETE ON exitos
WHEN EXISTS (
    SELECT 1 FROM fatura_itens
    WHERE tipo = 'exito' AND chave = 'exito:' || OLD.id AND viva = 1
)
BEGIN
    SELECT RAISE(ABORT, 'êxito em fatura viva não pode ser apagado');
END;

CREATE TRIGGER IF NOT EXISTS pagamentos_so_estorno
BEFORE UPDATE ON pagamentos
WHEN NOT (OLD.estornado = 0 AND NEW.estornado = 1 AND NEW.id = OLD.id
    AND NEW.fatura = OLD.fatura AND NEW.dia = OLD.dia AND NEW.centavos = OLD.centavos)
BEGIN
    SELECT RAISE(ABORT, 'pagamento só pode ser estornado');
END;

CREATE TRIGGER IF NOT EXISTS pagamentos_sem_delete
BEFORE DELETE ON pagamentos
BEGIN
    SELECT RAISE(ABORT, 'pagamento não pode ser apagado; estorne-o');
END;

PRAGMA user_version = 1;

INSERT INTO contratos VALUES (1, 'Cobrança', 'Loja Fictícia Ltda', NULL, 50000, 'unico', 30000, NULL, '2026-10-01', NULL);
INSERT INTO horas VALUES (1, 1, '2026-10-05', 80, 'Reunião', 30000), (2, 1, '2026-11-05', 50, 'Petição', 30000);
INSERT INTO faturas VALUES (1, 1, 'Cobrança', 'Loja Fictícia Ltda', '2026-10-01', '2026-10-31', '2026-11-10', 90000, NULL, NULL);
INSERT INTO fatura_itens VALUES
    (1, 1, 'hora:1', 'hora', '05/10/2026, 1h20, Reunião', 40000, 1),
    (2, 1, 'fixo:1', 'fixo', 'Honorário fixo', 50000, 1);
