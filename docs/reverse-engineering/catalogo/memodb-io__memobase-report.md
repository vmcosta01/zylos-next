> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# memodb-io/memobase — relatório espectro

## Veredito (uma frase)
Servidor de memória de usuário em Python/FastAPI com perfil estruturado por tópico/sub-tópico e pipeline de buffer→flush→merge por LLM, que vale ao zylos como referência de modelo de dados, prompts e método de avaliação, não como código a portar.

## O que o repositório faz de verdade (lido no código)
Nota de honestidade: o código mostrado cobre `setup.py`, `docs/experiments/`, `docs/site/` e a árvore de arquivos. Nada de `src/server/` ou `src/mcp` aparece no trecho; afirmações sobre essas partes foram removidas ou marcadas como não confirmadas.

1. Biblioteca cliente Python publicada como `memobase`, com nome/versão/autor/licença lidos do `__init__.py` do cliente e dependências de `requirements.txt` — âncora `setup.py`, símbolo `setuptools.setup`.
2. Cliente expõe `MemoBaseClient`, `ChatBlob`, `u.insert(blob, sync=True)`, `u.flush(sync=True)` e `u.profile()` — âncora `docs/experiments/900-chats/run.py`, símbolo `ChatBlob`.
3. Modelo de uso em dois estágios: inserir blobs de chat, depois `flush` dispara o processamento; o cliente espera o buffer esvaziar consultando `u.buffer("chat", "processing")` em laço com `sleep` — âncora `docs/experiments/900-chats/run.py`, símbolo `u.flush`.
4. Perfil estruturado e imprimível como prompt: cada item tem `m.describe`, `topic` e `sub_topic` (bloco comentado do mesmo arquivo também mostra `related_blob_ids`, provência ao blob de origem) — âncora `docs/experiments/900-chats/run.py`, símbolo `m.describe`.
5. Busca de memória via `u.context(max_token_size=..., chats=[...], event_similarity_threshold=0.2, fill_window_with_events=True)`, com retentativas em `ServerError` — âncora `docs/experiments/locomo-benchmark/src/memobase_client/memobase_search.py`, símbolo `search_memory`.
6. API HTTP em `/api/v1/...` com auth por Bearer token de projeto via `httpx.Client` — âncora `docs/experiments/chat_sessions/extract.py`, símbolo `hclient`.
7. Superfície de rotas documentada: eventos (`search_events`, `search_events_by_tags`, `search_event_gists`, CRUD), blobs, buffer (`flush`, `size`), perfis (add/update/delete), config de perfil e uso por projeto, `get_context` — âncora `docs/site/api-reference/events/search_events.mdx` (conjunto confirmado na árvore).
8. Endpoints experimentais `import_memory` e `proactive_topic` documentados — âncora `docs/site/api-reference/experimental/proactive_topic.mdx`.
9. Benchmark LoCoMo comparando memobase contra mem0 (com e sem grafo), zep, langmem e RAG cru, com BLEU/F1/exact match e LLM-judge CORRECT/WRONG em JSON estruturado — âncora `docs/experiments/locomo-benchmark/metrics/llm_judge.py`, símbolo `evaluate_llm_judge`.
10. Métricas calculadas com F1 tokenizado, BLEU1–4 e agregação por categoria (`single_hop`, `temporal`, `multi_hop`, `open_domain`), pulando a categoria 5 — âncora `docs/experiments/locomo-benchmark/metrics/utils.py`, símbolo `calculate_metrics`; agregação em `generate_scores.py`.
11. Medição de latência p50/p90/p95/p99 de busca a partir de fixtures de resultados publicados — âncora `docs/experiments/locomo-benchmark/compute_p95_latency.py`, símbolo `compute_statistics`.
12. Experimento de 900 chats medindo tempo total de inserção+flush contra o mem0 direto — âncora `docs/experiments/900-chats/run_mem0.py`, símbolo `Memory`.
13. Documentação "achatada" num único arquivo para alimentar LLMs, concatenando todos os `.mdx` com caminho relativo — âncora `docs/site/flat_docs.py`, símbolo `read_mdx_files_recursively`.
14. Cliente Go publicado na árvore (`src/client/memobase-go/`) e template de integração MCP documentado no site — âncora `src/client/memobase-go/README.md`; o servidor MCP em `src/mcp` NÃO aparece no código mostrado (só `docs/site/templates/mcp.mdx`).
15. Prompts de resposta do benchmark com regras de resolução de tempo relativo ("last year" → data absoluta) e prioridade ao registro mais recente em conflito — âncora `docs/experiments/locomo-benchmark/prompts.py`, símbolo `ANSWER_PROMPT`.
16. Tutoriais de integração (OpenAI, Ollama, LiveKit) presentes na árvore — âncora `assets/tutorials/ollama+memobase/ollama_memory.py` (caminho confirmado; conteúdo não mostrado).

## Mecanismos que valem para o zylos

1. **Perfil estruturado com tópico/sub-tópico e proveniência.** Onde: `m.describe`/`topic`/`sub_topic` e `related_blob_ids` em `docs/experiments/900-chats/run.py`; a extração/merge por LLM é evidenciada pelo pipeline de `flush` (o arquivo de prompts do servidor não está no código mostrado — citar com cuidado). Por que importa: é um modelo de memória de longo prazo diferente de RAG — fatos curtos, organizados, rastreáveis ao turno de origem — exatamente a camada "wiki" do item 34.20 do zylos.

2. **Pipeline buffer → flush → extração fora do caminho crítico.** Onde: `u.insert`/`u.flush`/`u.buffer("chat","processing")` em `docs/experiments/900-chats/run.py`. Por que importa: processar memória em lote mantém a latência do turno baixa; liga com 32.6 (curador em segundo plano).

3. **Contrato de contexto com teto de tokens e similaridade.** Onde: `u.context(max_token_size=..., event_similarity_threshold=0.2, fill_window_with_events=True)` em `docs/experiments/locomo-benchmark/src/memobase_client/memobase_search.py`. Por que importa: é o contrato entre memória e agente que decide quanto de perfil+evento entra no prompt com orçamento previsível (22.5, 35.8).

4. **Método de avaliação de memória reaproveitável.** Onde: `docs/experiments/locomo-benchmark/metrics/llm_judge.py` (`evaluate_llm_judge`), `metrics/utils.py` (`calculate_metrics`), `generate_scores.py`. Por que importa: formato LoCoMo + LLM-judge por categoria é um baseline barato, adaptável a português (22.6) para medir se a F22/34.20 melhora algo.

5. **Prompts de resposta com normalização de tempo.** Onde: `docs/experiments/locomo-benchmark/prompts.py` (`ANSWER_PROMPT`). Por que importa: as regras "converter tempo relativo em data absoluta" e "em conflito, priorizar o mais recente" são decisões de design que o zylos vai precisar tomar de novo no prompt de memória.

## O que já existe no plano do zylos
- Motor de memória/RAG local (embeddings ONNX, sqlite-vec, híbrido): F22 (22.1–22.8) — não reimplementar o motor deles.
- Memória em três camadas (rastro bruto, wiki, skills) com baseline de RAG cru: 34.20 — cobre a camada "wiki" E o baseline comparativo; não propor eval novo.
- Curador de memória em segundo plano: 32.6 — cobre o pipeline buffer→flush.
- Contexto em camadas com poda e orçamento: 35.8 — cobre a ideia do `context()` com teto de tokens.
- Memória do agente no mesmo motor: 22.5 — cobre a leitura de perfil pelo agente.
- Recursos e prompts no MCP do zylos: 27.5 e 37.16 — cobrem a integração MCP deles.
- Barreira de vazamento de memória entre projetos e canais: 35.6 — cobre o isolamento por usuário.
- Conjunto de avaliação em português (200 perguntas): 22.6 — cobre a parte "eval" deles.
- Skills e provência de execução no rastro: 14.5/14.6 — a proveniência de spans já tem estrutura no zylos.

## O que construir no zylos (como e por quê)
Só falta ao plano o **contrato do fato de perfil com proveniência**: 34.20 define as três camadas, mas não especifica o formato do fato (tópico/sub_tópico/descrição/confiança) nem a ligação obrigatória de cada fato aos spans do rastro (14.5/14.6), nem a operação de merge incremental (adicionar|atualizar|fundir|descartar) que o curador do 32.6 aplicaria por fato.

Módulo provável: `crates/zylos-memoria/src/perfil.rs` (ou dentro do que a F22 criar), com tabela SQLite `perfil_fato(id, tenant, topico, sub_topico, descricao, origem_execucao, origem_passo, atualizado_em)`. Passos: (1) definir o esquema e o prompt de merge com as regras de tempo/conflito adaptadas de `prompts.py`; (2) escrever no fim do turno, ler via a API de contexto do 22.5/35.8 com teto de tokens; (3) validar com o eval do 22.6 comparando RAG cru vs. RAG+perfil (baseline já exigido pelo 34.20). Riscos: custo do merge por LLM (mitigar com merge em lote e teto de chamadas); o perfil precisa respeitar a barreira do 35.6 por projeto/canal.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.18 | P1 | 3 d | O bot lembra fatos estáveis do usuário ("prefere Python", "fuso de Brasília") sem depender de o RAG achar a frase exata | Tabela `perfil_fato` com proveniência ao span (`origem_execucao`/`origem_passo` válidos via 14.5/14.6); curador do 32.6 aplica as 4 operações de merge; teste com 20 conversas do eval do 22.6 mostrando ganho sobre RAG cru |

Os demais candidatos já estão no plano: contrato de contexto com teto de tokens é o 35.8; baseline comparativo é o 34.20/22.6; pipeline em segundo plano é o 32.6.

## Licença e riscos de reaproveitamento
Apache-2.0: ideias, formatos de prompt e método de avaliação podem ser copiados com atribuição e aviso de mudanças; não copiar código Python/Go literal (portar para Rust é trabalho, não cópia). Riscos: os prompts do benchmark assumem modelo forte e respostas curtas em inglês — traduzir/adaptar; `sync=True` no cliente mostra que o caminho deles bloqueia, o zylos deve manter tudo assíncrono; afirmações sobre `src/server/` e `src/mcp` não aparecem no código mostrado — confirmar os arquivos antes de citar em PR.

## Recomendação (uma linha)
Usar o memobase como referência de design (fato de perfil com proveniência + contexto com teto de tokens) apenas no item F39.18, sem portar o servidor.

## Conferência automática das âncoras

18 caminhos citados; todos encontrados na árvore do repositório. 36 símbolos citados; não achados nos arquivos lidos: `search_events`, `search_events_by_tags`, `search_event_gists`, `get_context`, `import_memory`, `proactive_topic`.
