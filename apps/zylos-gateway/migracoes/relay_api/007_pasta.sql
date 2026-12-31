-- 95.4: a pasta do PC que os celulares deste tenant podem ler. Sem linha, nada é listado.
CREATE TABLE IF NOT EXISTS relay_pasta (tenant TEXT PRIMARY KEY, pasta TEXT NOT NULL);
