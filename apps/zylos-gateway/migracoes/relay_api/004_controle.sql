-- Controle do celular (ADR-F29-12): o dono liga/desliga o controle no PC e o
-- aparelho trava as aprovações depois de PINs errados.
ALTER TABLE relay_devices ADD COLUMN controle_permitido INTEGER NOT NULL DEFAULT 0;
ALTER TABLE relay_devices ADD COLUMN aprovacao_travada INTEGER NOT NULL DEFAULT 0;
