-- F29 lote B: pareamento em dois passos, identidade de quem gerou o código e limite de
-- tentativas. Aparelho de antes fica `legado` (sem acesso) até parear de novo.
ALTER TABLE relay_devices ADD COLUMN tenant TEXT NOT NULL DEFAULT 'local';
ALTER TABLE relay_devices ADD COLUMN dono TEXT NOT NULL DEFAULT 'local:dono';
ALTER TABLE relay_devices ADD COLUMN papeis TEXT NOT NULL DEFAULT '';
ALTER TABLE relay_devices ADD COLUMN estado TEXT NOT NULL DEFAULT 'legado';
ALTER TABLE relay_devices ADD COLUMN conferencia TEXT;
ALTER TABLE relay_devices ADD COLUMN pendente_ate INTEGER NOT NULL DEFAULT 0;
ALTER TABLE relay_pair_codes ADD COLUMN tenant TEXT NOT NULL DEFAULT 'local';
ALTER TABLE relay_pair_codes ADD COLUMN dono TEXT NOT NULL DEFAULT 'local:dono';
ALTER TABLE relay_pair_codes ADD COLUMN papeis TEXT NOT NULL DEFAULT '';
CREATE TABLE IF NOT EXISTS relay_tentativas (
    chave INTEGER PRIMARY KEY CHECK (chave = 1),
    erros INTEGER NOT NULL,
    fechado_ate INTEGER NOT NULL
);
INSERT OR IGNORE INTO relay_tentativas (chave, erros, fechado_ate) VALUES (1, 0, 0);
