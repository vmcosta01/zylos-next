-- Chave do túnel QUIC de cada aparelho (fora de casa). Nula = sem chave.
ALTER TABLE relay_devices ADD COLUMN chave_fora TEXT;
-- Uma chave só pertence a um aparelho; índice parcial: só onde há chave.
CREATE UNIQUE INDEX relay_devices_chave_fora ON relay_devices(chave_fora) WHERE chave_fora IS NOT NULL;
