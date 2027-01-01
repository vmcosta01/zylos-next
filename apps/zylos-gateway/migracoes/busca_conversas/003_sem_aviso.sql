-- O aviso da conversa importada saiu da busca: a próxima refaz o índice sem ele. Os vetores
-- ficam, para não calcular de novo o que não mudou.
DELETE FROM mensagens;
DELETE FROM trocas;
DELETE FROM fontes;
