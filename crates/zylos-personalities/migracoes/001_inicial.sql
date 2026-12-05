-- F18.3: o esquema de antes do padrão de migrações (bancos antigos só ganham a versão 1).
CREATE TABLE IF NOT EXISTS personality_profiles (id TEXT PRIMARY KEY, slug TEXT NOT NULL UNIQUE, display_name TEXT NOT NULL, division TEXT NOT NULL, description TEXT NOT NULL DEFAULT '', system_prompt_fragment TEXT NOT NULL DEFAULT '', communication_style TEXT NOT NULL DEFAULT '{}', behavioral_traits TEXT NOT NULL DEFAULT '[]', expertise_domains TEXT NOT NULL DEFAULT '[]', collaboration TEXT NOT NULL DEFAULT '{}', tags TEXT NOT NULL DEFAULT '[]', active INTEGER NOT NULL DEFAULT 1, version INTEGER NOT NULL DEFAULT 1, created_at TEXT NOT NULL, updated_at TEXT NOT NULL);

CREATE INDEX IF NOT EXISTS idx_personality_division ON personality_profiles(division);

CREATE INDEX IF NOT EXISTS idx_personality_slug ON personality_profiles(slug);

CREATE INDEX IF NOT EXISTS idx_personality_active ON personality_profiles(active);
