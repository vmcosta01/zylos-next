-- 95.1: o que cada celular pode fazer com a tela do PC (nenhuma, ver ou mexer).
ALTER TABLE relay_devices ADD COLUMN tela_pc TEXT NOT NULL DEFAULT 'nenhuma';
