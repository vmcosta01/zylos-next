-- F38 38.3: papel por aparelho. Celular só lê por padrão; o dono sobe o papel no PC.
-- Aparelhos de antes também começam como leitor.
ALTER TABLE relay_devices ADD COLUMN papel TEXT NOT NULL DEFAULT 'leitor';
