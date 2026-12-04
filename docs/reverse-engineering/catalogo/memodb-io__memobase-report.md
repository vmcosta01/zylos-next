> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# memodb-io/memobase — relatório espectro

## Veredito (uma frase)
Servidor de memória de usuário em Python/FastAPI com perfil estruturado por tópico/sub-tópico e pipeline buffer→flush→merge por LLM, que vale ao zylos como referência de modelo de dados, prompts e método de avaliação, não como código a portar.

## O que o repositório faz de verdade (lido no código)

1. Biblioteca cliente Python publicada como `memobase` (v0.0.27, Apache-2.0), com metadados lidos do `__init__.py` pelo `setup.py` — âncora `setup.py`, símbolo `setuptools.setup`.
2. Cliente expõe `MemoBaseClient`, `ChatBlob`, `u.insert(blob, sync=True)`, `u.flush(sync=True)` e `u.profile()` — âncora `docs/experiments/900-chats/run.py`, símbolo `ChatBlob`.
3. Modelo de uso em dois estágios: inserir blobs de chat, depois `flush` dispara o processamento; o cliente espera o buffer esvaziar consultando `u.buffer("chat", "processing")` em laço com `sleep` — âncora `docs/experiments/900-chats/run.py`, símbolo `u.flush`.
4. Perfil estruturado e imprimível como prompt: cada item tem `m.describe`, `topic` e `sub_topic`; bloco comentado do mesmo arquivo mostra `related_blob_ids` (provência ao blob de origem) — âncora `docs/experiments/900-chats/run.py`, símbolo `m.describe`.
5. Contrato de contexto com teto de tokens: `u.context(max_token_size=...)` injetado como bloco `--# ADDITIONAL INFO #--` no prompt de sistema, com insert do par pergunta/resposta em `threading.Thread` fora do caminho da resposta — âncora `src/client/memobase/patch/openai.py`, símbolo `user_context_insert`.
6. API HTTP FastAPI em `/api/v1` com auth Bearer de projeto declarada no OpenAPI (`BearerAuth`) e `AuthMiddleware` global — âncora `src/server/api/api.py`, símbolo `router`.
7. Superfície de rotas confirmada no código: usuários (CRUD), blobs (insert/get/delete), perfil (get/add/update/delete/import), buffer (`flush`, `capacity`), eventos (get/update/delete, `search`, `event_gist`, `event_tags`), `users/context`, `project/profile_config`, `project/usage`, `project/billing`, `healthcheck` — âncora `src/server/api/api.py`, símbolo `api_layer`.
8. Modelo de dados de quatro tabelas: `User`, `GeneralBlob`, `BufferZone`, `UserProfile` (SQLAlchemy/Postgres, migrações Alembic) — âncora `src/server/api/build_init_sql.py`, símbolo `UserProfile`.
9. Servidor MCP real em `src/mcp` (FastMCP, SSE ou stdio) com três ferramentas: `save_memory`, `get_user_profiles`, `search_memories` — âncora `src/mcp/src/main.py`, símbolo `search_memories`.
10. Prompt de merge de perfil com três ações explícitas: `APPEND` (adicionar direto), `UPDATE` (reescrever o memo) e `ABORT` (descartar), com pensamento antes da ação, teto de 5 frases, preservação de anotações de tempo ("XXX[mentioned on 2025/05/05]") e proibição de inventar conteúdo — âncora `src/server/api/memobase_server/prompts/merge_profile.py`, símbolo `MERGE_FACTS_PROMPT`.
11. Benchmark LoCoMo comparando memobase contra mem0 (com e sem grafo), zep, langmem, OpenAI cru e RAG cru, com CLI de técnica/chunk/top-k — âncora `docs/experiments/locomo-benchmark/run_experiments.py`, símbolo `TECHNIQUES`.
12. Avaliação combinando F1 tokenizado, BLEU (bleu1 registrado por item) e LLM-judge, pulando a categoria 5; agregação por `single_hop`, `temporal`, `multi_hop`, `open_domain` — âncora `docs/experiments/locomo-benchmark/evals.py`, símbolo `calculate_metrics`; agregação em `generate_scores.py`.
13. Medição de latência p50/p90/p95/p99 de busca a partir de fixtures de resultados publicados — âncora `docs/experiments/locomo-benchmark/compute_p95_latency.py`, símbolo `compute_statistics`.
14. Prompts de resposta do benchmark com regras de resolução de tempo relativo ("last year" → data absoluta a partir do timestamp da memória) e prioridade ao registro mais recente em conflito — âncora `docs/experiments/locomo-benchmark/prompts.py`, símbolo `ANSWER_PROMPT`.
15. Documentação "achatada" num único arquivo para alimentar LLMs, concatenando todos os `.mdx` com caminho relativo — âncora `docs/site/flat_docs.py`, símbolo `read_mdx_files_recursively`.

(O rascunho anterior negava a existência de `src/server/` e `src/mcp` no código mostrado; ambos aparecem e os fatos correspondentes foram incluídos. O parâmetro `event_similarity_threshold` do `u.context` não aparece nos arquivos mostrados e foi removido.)

## Mecanismos que valem para o zylos

1. **Fato de perfil estruturado com tópico/sub-tópico e proveniência.** Onde: `m.describe`/`topic`/`sub_topic`/`related_blob_ids` em `docs/experiments/900-chats/run.py`; tabela `UserProfile` em `src/server/api/build_init_sql.py`. Por que importa: é uma camada de memória de longo prazo diferente de RAG — fatos curtos, organizados, rastreáveis ao turno de origem — exatamente a camada "wiki" do item 34.20 do zylos.
2. **Merge incremental do fato por LLM com ações fechadas.** Onde: `MERGE_FACTS_PROMPT` em `src/server/api/memobase_server/prompts/merge_profile.py`. Por que importa: define as únicas três operações possíveis (APPEND/UPDATE/ABORT), formato de saída verificável, teto de tamanho e preservação de anotações de tempo — é o contrato que falta ao curador do 32.6.
3. **Pipeline buffer → flush → extração fora do caminho crítico.** Onde: `u.insert`/`u.flush`/`u.buffer("chat","processing")` em `docs/experiments/900-chats/run.py`; no próprio patch OpenAI deles, o insert pós-resposta vai em `threading.Thread` (`src/client/memobase/patch/openai.py`). Por que importa: processar memória em lote mantém a latência do turno baixa; liga com 32.6 (curador em segundo plano).
4. **Contrato de contexto com teto de tokens.** Onde: `u.context(max_token_size=...)` e o bloco `--# ADDITIONAL INFO #--` em `src/client/memobase/patch/openai.py`. Por que importa: é o contrato entre memória e agente que decide quanto de perfil+evento entra no prompt com orçamento previsível (22.5, 35.8).
5. **Método de avaliação de memória reaproveitável.** Onde: `docs/experiments/locomo-benchmark/evals.py` (F1 + BLEU + LLM-judge, por categoria), `generate_scores.py`, `compute_p95_latency.py`. Por que importa: formato LoCoMo + LLM-judge por categoria é um baseline barato, adaptável a português (22.6), para medir se a F22/34.20 melhora algo — inclui medir latência de busca separadamente da qualidade.
6. **Prompts de resposta com normalização de tempo.** Onde: `docs/experiments/locomo-benchmark/prompts.py` (`ANSWER_PROMPT`). Por que importa: as regras "converter tempo relativo em data absoluta" e "em conflito, priorizar o mais recente" são decisões de design que o zylos vai precisar tomar de novo no prompt de memória.

## O que já existe no plano do zylos

- Motor de memória/RAG local (embeddings ONNX, sqlite-vec, híbrido): F22 (22.1–22.8) — não reimplementar o motor deles.
- Memória em três camadas (rastro bruto, wiki, skills) com baseline de RAG cru: 34.20 — cobre a camada "wiki" e o baseline comparativo; não propor eval novo.
- Curador de memória em segundo plano: 32.6 — cobre o pipeline buffer→flush.
- Contexto em camadas com poda e orçamento: 35.8 — cobre a ideia do `context()` com teto de tokens.
- Memória do agente no mesmo motor: 22.5 — cobre a leitura de perfil pelo agente.
- Recursos e prompts no MCP do zylos: 27.5 e 37.16 — cobrem a integração MCP deles (o `src/mcp` deles é só um wrapper de cliente; nada a trazer).
- Barreira de vazamento de memória entre projetos e canais: 35.6 — cobre o isolamento por usuário/projeto (a configuração de perfil por projeto deles, `project/profile_config`, é o análogo do multi-tenant do F16).
- Conjunto de avaliação em português (200 perguntas): 22.6 — cobre a parte "eval" deles.
- Skills e provência de execução no rastro: 14.5/14.6 — a proveniência de spans já tem estrutura no zylos.
- Resposta com esquema garantido: 37.10 — cobre o formato estrito de saída do prompt de merge.

## O que construir no zylos (como e por quê)

Só falta ao plano o **contrato do fato de perfil com proveniência**: 34.20 define as três camadas, mas não especifica o formato do fato (tópico/sub_tópico/descrição/confiança), nem a ligação obrigatória de cada fato aos spans do rastro (14.5/14.6), nem a operação de merge fechada (APPEND|UPDATE|ABORT) que o curador do 32.6 aplicaria por fato.

Módulo provável: `crates/zylos-memoria/src/perfil.rs` (ou dentro do que a F22 criar), com tabela SQLite `perfil_fato(id, tenant, topico, sub_topico, descricao, origem_execucao, origem_passo, atualizado_em)`. Passos: (1) definir o esquema e o prompt de merge com as três ações fechadas e as regras de tempo/conflito adaptadas de `merge_profile.py` e `prompts.py` (teto de frases, anotação `[mencionado em AAAA-MM-DD]`, não inventar conteúdo); (2) escrever no fim do turno, ler via a API de contexto do 22.5/35.8 com teto de tokens; (3) validar com o eval do 22.6 comparando RAG cru vs. RAG+perfil (baseline já exigido pelo 34.20). Riscos: custo do merge por LLM (mitigar com merge em lote e teto de chamadas); o perfil precisa respeitar a barreira do 35.6 por projeto/canal; parse do formato THOUGHT/ACTION do prompt deles deve ser trocado por saída JSON tipada (37.10) para não depender de regex frágil.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.16 | P1 | 3 d | O bot lembra fatos estáveis do usuário ("prefere Python", "fuso de Brasília") sem depender de o RAG achar a frase exata, e cada fato aponta para o turno que o gerou | Tabela `perfil_fato` com proveniência ao span (`origem_execucao`/`origem_passo` válidos via 14.5/14.6); curador do 32.6 aplica exatamente as 3 operações (adicionar/atualizar/descartar) em saída JSON verificada; teste com 20 conversas do eval do 22.6 mostrando ganho sobre RAG cru |

Os demais candidatos já estão no plano: contrato de contexto com teto de tokens é o 35.8; baseline comparativo e eval é o 34.20/22.6; pipeline em segundo plano é o 32.6; formato de saída estrito é o 37.10.

## Licença e riscos de reaproveitamento

Apache-2.0: ideias, formatos de prompt e método de avaliação podem ser copiados com atribuição e aviso de mudanças; não copiar código Python/Go/TS literal (portar para Rust é trabalho, não cópia). Riscos: os prompts do benchmark assumem modelo forte e respostas curtas em inglês — traduzir/adaptar; o patch OpenAI deles é só síncrono (o assíncrono levanta `ValueError`) e o servidor depende de Postgres/Redis, enquanto o zylos deve ficar só com SQLite assíncrono; o MCP deles usa um `DEFAULT_USER_ID` fixo, o que não serve ao zylos multi-tenant (usar a identidade do 27.6).

## Recomendação (uma linha)
Usar o memobase como referência de design (fato de perfil com proveniência + merge fechado em três ações + contexto com teto de tokens) apenas no item F39.16, sem portar o servidor.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Todas as âncoras de arquivo existem na árvore e os símbolos citados aparecem nos códigos mostrados (setup.py, run.py, api.py, build_init_sql.py, merge_profile.py, openai.py, mcp/main.py, evals.py, prompts.py, flat_docs.py, compute_p95_latency.py).
- Fatos verificados: v0.0.27/Apache-2.0 no `__init__.py`; APPEND/UPDATE/ABORT, teto de 5 frases, anotações de tempo e proibição de inventar no MERGE_FACTS_PROMPT; tabela `UserProfile` em build_init_sql.py; `threading.Thread` no insert pós-resposta e `ValueError` para AsyncOpenAI; `DEFAULT_USER_ID` fixo no MCP; pulo da categoria 5 e bleu1 em evals.py; categorias em generate_scores.py; p50–p99 a partir de fixtures.
- Ressalva 1: o símbolo `TECHNIQUES` do item 11 é importado de `src/utils.py`, não definido em `run_experiments.py` — âncora imprecisa, mas o dispatcher de técnicas/chunk/top-k existe no arquivo.
- Ressalva 2: o relatório se contradiz levemente — o item 9 chama o `src/mcp` de "servidor MCP real com três ferramentas" (correto), enquanto "O que já existe no plano" o chama de "só um wrapper de cliente"; a segunda caracterização é injusta, embora a conclusão (nada a trazer, dado 27.5/37.16) se mantenha.
- Ressalva 3: api.py não mostra explicitamente a classe `AuthMiddleware` (está em `api_layer/middleware.py`, não mostrado), mas o registro `app.add_middleware(api_layer.middleware.AuthMiddleware)` e o `BearerAuth` no OpenAPI confirmam a afirmação.
- Nenhum item proposto duplica o plano: a seção "O que já existe" mapeia corretamente F22, 34.20, 32.6, 35.8, 22.5/22.6, 27.5/37.16, 35.6, 14.5/14.6 e 37.10, todos presentes no índice.
- A prioridade P1 do F39.16 é proporcional: a lacuna alegada (formato do fato + merge fechado + proveniência ao span) não é cobrada explicitamente por 34.20 ou 32.6 no índice.
- Esforço de 3 dias para esquema + prompt + eval parcial é plausível, porém o aceite exige ganho do perfil sobre RAG cru em 20 conversas do 22.6 — resultado não garantido dentro da estimativa.

## Conferência automática das âncoras

15 caminhos citados; todos encontrados na árvore do repositório. 47 símbolos citados; não achados nos arquivos lidos: `event_similarity_threshold`.
