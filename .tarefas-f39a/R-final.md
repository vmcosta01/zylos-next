# Revisão — F39.25 (segunda tentativa literal) e break-even da compactação — modelo claude-opus-5-5 (se estourar o tempo: claude-fable-5.2), conversa NOVA, max_tokens 2500

Você é revisor. Revise o diff em `.tarefas-f39a/diff.diff` (anexo).
Especificação:
- F39.25: se a compactação perder demais (a fidelidade do resumo está abaixo dos limites da F39.24), o zylos deve voltar a um conteúdo mais completo sozinho. Implementação: uma segunda tentativa de resumo mais literal; se ela também falhar, o texto inteiro continua arquivado e recuperável.
- Break-even: a compactação preventiva só roda quando reescrever o cache de prompt compensa (`cache_prefixo::vale_reescrever`). Ela nunca pode impedir a compactação obrigatória.
Responda em português, curto: conformidade, bugs reais (por exemplo, um caminho que deixa o contexto estourar, gasto não contado, teste fraco) e qualidade. Formato: `[alta|media|baixa] arquivo:linha — problema — correção (BUSCAR/TROCAR)`. Se não houver achados, responda "sem achados".
