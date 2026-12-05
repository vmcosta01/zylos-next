### 2026-12-05 — F39 grupo D: memória e medição (39.4, 39.16, 39.45, 39.46, 39.61, 39.62, 39.65, 39.84)

Método: cada item escrito pelo GPTAstra numa conversa nova da GhostCLI, revisado pelo Opus 5.5 (modelo diferente), corrigido e revisado de novo antes de seguir. Detalhes em `docs/memoria-e-medicao.md`.

- ✅ F39.61: classificador de tipo e confiança (`zylos-evolucao/src/tipo_memoria.rs`), 100 frases de teste, >= 12 por tipo, acerto >= 90%; `memoria.rs` grava `- [tipo 0.NN]` e põe preferências e decisões primeiro no prompt (formato antigo continua lido).
- 🟡 F39.62: grafo de fatos bitemporal (`zylos-fatos/src/grafo.rs`), consulta `as_of`, inserção idempotente, expiração por arquivo+commit, teste com 4 conexões concorrentes. Falta ligar no laço do agente.
- 🟡 F39.16: perfil com proveniência (`zylos-fatos/src/perfil.rs`), curador com adicionar/atualizar/descartar em JSON verificado; avaliação com 20 conversas sintéticas: perfil 19, busca crua 0. Falta ligar no curador 32.6 e no rastro real 14.5/14.6.
- ✅ F39.4: ginásio de memória (`zylos-memgym`), `cargo run -p zylos-memgym -- sweep` grava `sweep-summary.json`; padrão nota 0,90, melhor 0,947 (limite_prompt menor); guardrails e empate mantendo o padrão testados.
- 🟡 F39.45: relatório de tokens e custo de sessão completa a partir do `usage` (`zylos-medicao sessao`), recall por fronteira de palavra. Falta a rodada real no noturno.
- ✅ F39.46: portão de desempenho (`zylos-medicao portao julgar`), exige baseline da mesma classe de máquina, rejeita amostra instável por MAD/IQR, regressão > 5% falha, bench sumido ou sem baseline falha.
- ✅ F39.65: cache de modelos do RAG (`zylos-rag/src/cache_modelos.rs`): esqueleto apagado antes do download; passo de CI "Cache de modelos completo".
- ✅ F39.84: ensaio sem rede (`examples/tests/ensaio.rs`, 6 testes) e passo "Ensaio sem rede (F39.84)" no noturno antes do passo pago; recusa rodar com chave real no ambiente.

Revisões recusadas (com motivo):
- Contagem de casos do classificador apontada pelo revisor estava errada: o teste conta 100 frases e >= 12 por tipo.
- Retry manual de SQLITE_BUSY dispensado: busy_timeout de 5 s e transação IMMEDIATE já esperam; o teste concorrente passa.
- Fallback de data sem espaço no arquivo de memória dispensado: o formato é gerado pelo próprio zylos.
- Ginásio: `recuperar` devolve o ranking inteiro de propósito; o corte por `limite_prompt` fica em `montar_prompt` (desenho decidido). A paridade de restart já compara com uma instância nova carregada do JSON.
- Portão: baseline instável reprova o bench (o motivo `Instavel` vale para os dois lados); mantido.
