-- 84.8: 👍, 👎 e correções das respostas do chat, e a conversa que não serve para ensinar.
ALTER TABLE chat_threads ADD COLUMN nao_aprender INTEGER NOT NULL DEFAULT 0;
CREATE TABLE chat_avaliacoes (
    id TEXT PRIMARY KEY,
    thread_id TEXT NOT NULL REFERENCES chat_threads(id) ON DELETE CASCADE,
    posicao INTEGER NOT NULL,
    mensagens TEXT NOT NULL,
    resposta TEXT NOT NULL,
    gostou INTEGER,
    corrigida TEXT,
    criada_em TEXT NOT NULL,
    UNIQUE (thread_id, posicao, resposta)
);
