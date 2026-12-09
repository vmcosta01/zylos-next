> Rascunho: z-ai/glm-5.3 com revisão provisória MiMo-V2.6-Pro. Revisão: claude-opus-5-5. Auditoria: claude-fable-5.2.

# headroomlabs-ai/headroom — relatório espectro

## Veredito (uma frase)
O código confirma uma camada Python madura de compressão com store de recuperação por hash e uma bateria adversarial que define o contrato correto de compressão para agentes — e, contra a triagem original do rascunho, o código exibido inclui o porte Rust real: `crates/headroom-core` com o store CCR em Rust (`CcrStore`, BLAKE3, TTL deslizante, backends em memória/SQLite/Redis), que passa a ser o fato central do relatório.

## O que o repositório faz de verdade (lido no código)

1. O núcleo Rust existe e proíbe `unsafe`: `#![forbid(unsafe_code)]` no topo do crate, com comentário dizendo que o FFI vive no `headroom-py` — `crates/headroom-core/src/lib.rs`, símbolo `lib.rs` (atributo de crate).
2. O store CCR em Rust é um trait pluggável `CcrStore` com `put(hash, payload)`, `get(hash)` e `len()`, `Send + Sync` para uso atrás de `Arc` no proxy; `put` é idempotente (mesmo hash = mesmo conteúdo) — `crates/headroom-core/src/ccr/mod.rs`, símbolo `CcrStore`.
3. Três backends declarados na documentação do módulo: `InMemoryCcrStore` (DashMap fragmentado, padrão de teste), `SqliteCcrStore` (produção, WAL, statements preparados, purga de TTL preguiçosa na leitura) e `RedisCcrStore` (multi-worker, atrás de `feature = "redis"`); a escolha é feita por `backends::from_config` com `CcrBackendConfig` e `CcrBackendInitError` que supera erros de inicialização sem fallback silencioso — `crates/headroom-core/src/ccr/mod.rs`, símbolo `from_config`; árvore confirma `crates/headroom-core/src/ccr/backends/{in_memory,sqlite,redis}.rs`.
4. A chave CCR canônica é BLAKE3 truncado aos primeiros 24 caracteres hex (96 bits), centralizada em `compute_key` para que todo chamador gere a mesma chave — `crates/headroom-core/src/ccr/mod.rs`, símbolo `compute_key`.
5. O marcador no fio é fixo: `marker_for(hash)` produz `<<ccr:HASH>>`, formato travado por teste para alinhar proxy e testes — `crates/headroom-core/src/ccr/mod.rs`, símbolo `marker_for` (teste `marker_format_is_pinned`).
6. Semântica de TTL refinada: padrão de 30 minutos como **janela ociosa** (cada `get` reinicia o relógio da entrada), com vida máxima absoluta de `8 × ttl` medida desde a inserção (`max_lifetime_for`); a documentação explica que TTL de parede transformaria "lossless com recuperação" em "lossy" silenciosamente — `crates/headroom-core/src/ccr/mod.rs`, símbolos `DEFAULT_TTL`, `DEFAULT_MAX_LIFETIME_MULTIPLIER`, `max_lifetime_for`.
7. O módulo Rust declara explicitamente espelhar a semântica do `CompressionStore` Python (`headroom/cache/compression_store.py`), mas reduzido ao contrato put/get — sem busca BM25, sem feedback de eventos de recuperação, sem metadados por ferramenta, que ficam na camada de runtime — `crates/headroom-core/src/ccr/mod.rs`, docstring do módulo.
8. `smart_crush_tool_output` comprime JSON de saída de ferramenta e devolve a tupla `(json_comprimido, foi_modificado, motivo)`; o teto de itens pós-crush é configurável via `SmartCrusherConfig(max_items_after_crush=15)` — `benchmarks/adversarial_ccr_tests.py`, `smart_crush_tool_output`.
9. Existe um store de compressão/recuperação singleton Python (`get_compression_store`/`reset_compression_store`) que grava par original/comprimido por chave e recupera o conteúdo integral: `store.store(original=..., compressed=..., original_item_count=..., compressed_item_count=..., tool_name=...)` devolve uma chave e `store.retrieve(chave)` devolve entrada com `original_content` — `benchmarks/adversarial_ccr_tests.py`, `CompressionStore`.
10. Há um módulo de feedback de compressão no caminho dos testes (`get_compression_feedback`/`reset_compression_feedback`), indicando ajuste do comportamento por histórico — `benchmarks/adversarial_ccr_tests.py`, `get_compression_feedback`.
11. A bateria adversarial declara seis categorias de ataque: semântico, condições de contorno, injeção, corrida, pressão de memória e dados enganosos — `benchmarks/adversarial_ccr_tests.py`, `AdversarialResult` (docstring do módulo).
12. Regra de segurança codificada: falso positivo ao "manter mais" é aceitável; falso negativo (perder erro real ao comprimir) falha o teste — `benchmarks/adversarial_ccr_tests.py`, `test_error_keyword_in_normal_data`.
13. Caso "todos os itens são erro": manter tudo (não comprimir) é considerado comportamento correto (`passed = True` quando nada é removido); comprimir para 15 e perder 985 erros falha; um meio-termo só passa se mantiver ≥ 100 itens — `benchmarks/adversarial_ccr_tests.py`, `test_all_items_are_errors`.
14. Caso "agulha idêntica ao palheiro": 1000 usuários iguais, alvo no `user_id` 456; o teste exige que a recuperação via store devolva o conteúdo integral e encontre o alvo — `benchmarks/adversarial_ccr_tests.py`, `test_needle_looks_exactly_like_hay`.
15. Caso "anomalia em campo de texto, não numérico": outlier em string (`DEPRECATED-DO-NOT-USE-CRITICAL-MIGRATION-REQUIRED`) entre 999 valores uniformes testa se outliers em strings são preservados ou detectados — `benchmarks/adversarial_ccr_tests.py`, `test_anomaly_in_string_not_number`.
16. O harness captura qualquer exceção como resultado crítico estruturado (`severity: critical`), com nome, categoria, esperado, real e detalhes — `benchmarks/adversarial_ccr_tests.py`, `run_test`.
17. Geradores de cenários prontos para benchmark: conversas agênticas e RAG, respostas de API, linhas de banco, logs e resultados de busca — confirmados pelos imports em `benchmarks/bench_latency.py` (`generate_api_responses`, `generate_database_rows`, `generate_log_entries`, `generate_search_results`, `generate_agentic_conversation`, `generate_rag_conversation`), com código em `benchmarks/scenarios/`.
18. O benchmark de custo de agente corrige a própria métrica mais enganosa: separa economia de compressão "fria" de "morna" (`WARM_CACHE_SHARE`), porque precificar todo token removido como miss de cache superestima a economia de uma sessão longa em até 10x — `benchmarks/agent_cost_benchmark.py`, símbolos `WARM_CACHE_SHARE`, `_warm_savings`, `CostAnalysis.savings_from_compression_warm`.
19. Migração documentada em `REALIGNMENT/` (visão geral, lista de bugs, fases A–I incluindo lockdown, proxy Rust e aposentadoria do Python, decisões pendentes) — âncoras pela árvore: `REALIGNMENT/00-overview.md`, `REALIGNMENT/01-bug-list.md`, `REALIGNMENT/10-phase-H-python-retirement.md`, `REALIGNMENT/12-decisions-needed.md`.
20. CI ampla confirmada pela árvore: `rust.yml`, `eval.yml`, `security.yml`, `codeql-triage.yml`, `release-please.yml`, gitleaks (`.gitleaks.toml`) e `cargo audit` (`.cargo/audit.toml`) — `.github/workflows/rust.yml`.
21. Licença Apache-2.0 com `LICENSE` e `NOTICE` na raiz (confirmados pela árvore) — âncoras `LICENSE`, `NOTICE`.
22. Devcontainer com perfil de memória presente na árvore (`.devcontainer/memory-stack/devcontainer.json`, `docker-compose.memory.yml`, `post-create.sh`); a alegação de Qdrant/Neo4j como sidecars e do ambiente via `uv` com ruff/mypy não é verificável no conteúdo exibido — mantida só como presença de infraestrutura.

Nota de triagem: o rascunho errou ao dizer que "nenhum arquivo de `crates/` foi mostrado". O código exibido inclui `crates/headroom-core/src/lib.rs` e `crates/headroom-core/src/ccr/mod.rs` inteiros, então as afirmações sobre `headroom-core` (CCR com BLAKE3, TTL, `from_config`) **se sustentam** e foram restauradas como fatos 1–7. Já `headroom-parity`, `headroom-proxy` (axum, ONNX), `headroom-py` (PyO3) e `headroom-simulators` seguem sem conteúdo exibido (só aparecem como crates mencionados em comentário/árvore parcial) e continuam fora dos fatos. As metas de latência "<10 ms para 1000 itens" etc. atribuídas ao docstring de `benchmarks/__init__.py` não são verificáveis (o arquivo não foi exibido) e foram removidas.

## Mecanismos que valem para o zylos

**1. Store CCR com recuperação por hash — já portado para Rust no próprio headroom.** O que é: comprimir a saída grande de ferramenta, guardar o original por hash BLAKE3 e devolver um marcador `<<ccr:hash>>` que permite recuperar o conteúdo integral sob demanda — "lossy no fio, lossless de ponta a ponta". Onde: `crates/headroom-core/src/ccr/mod.rs`, `CcrStore`/`compute_key`/`marker_for` (e a versão Python em `benchmarks/adversarial_ccr_tests.py`, `CompressionStore`). Por que importa: é exatamente o desenho que o zylos precisa para complementar o 37.6 sem destruir informação; o contrato Rust (`put`/`get`, TTL ocioso com vida máxima, backends trocáveis por `from_config` com erro explícito) serve de referência direta.

**2. Contrato adversarial de compressão: conservador na perda, agressivo no ganho.** O que é: bateria que ataca as heurísticas com dados enganosos (tudo-erro, "erro" benigno, agulha idêntica ao palheiro, outlier em string) com a regra explícita "falso negativo falha, falso positivo é aceitável". Onde: `benchmarks/adversarial_ccr_tests.py`, `test_error_keyword_in_normal_data`. Por que importa: critério de aceite pronto para qualquer compressão de contexto no zylos, evitando que a compressão "coma" erros reais.

**3. TTL como janela ociosa com vida máxima absoluta.** O que é: a expiração reinicia a cada leitura bem-sucedida (entradas em uso ativo sobrevivem a rajadas longas), com teto absoluto de `8 × ttl` desde a inserção para evitar pinamento eterno. Onde: `crates/headroom-core/src/ccr/mod.rs`, `DEFAULT_TTL`/`max_lifetime_for`. Por que importa: evita o modo de falha silencioso em que uma sessão agêntica longa perde a recuperação no meio do trabalho — detalhe raro e valioso para o zylos-ccr.

**4. Resultados de teste estruturados com severidade.** O que é: cada teste adversarial devolve um registro tipado (esperado, real, severidade, detalhes), e exceção vira resultado crítico em vez de erro de framework. Onde: `benchmarks/adversarial_ccr_tests.py`, `AdversarialResult` e `run_test`. Por que importa: formato útil para os evals do zylos (`evals/`) e para o noturno (13.7).

**5. Honestidade de métricas de economia sob cache morno.** O que é: o benchmark separa economia calculada com cache frio (primeira request) de economia com cache morno (steady-state de sessão), evitando inflar o número em até 10x. Onde: `benchmarks/agent_cost_benchmark.py`, `WARM_CACHE_SHARE`/`_warm_savings`. Por que importa: os benchmarks do zylos (26.7, 30.10) devem reportar as duas figuras, senão os números de 25.2 ficam inflados.

**6. Geradores de dados agênticos determinísticos.** O que é: fábricas de conversas agênticas/RAG e saídas de ferramenta típicas para benchmark e teste sem chamar LLM real. Onde: `benchmarks/bench_latency.py` (imports de `benchmarks/scenarios/`), `generate_agentic_conversation`. Por que importa: insumo para evals locais e CI do zylos sem custo de API.

## O que já existe no plano do zylos

- **Eficiência de tokens e compactação**: 25.2 (eficiência de tokens), 35.8 (contexto em 3 camadas com poda antes de compactar) e 37.6 (`/contexto` e `/compactar`) cobrem a motivação, mas não o mecanismo de store por hash.
- **Cache de prompt e normalização**: 37.7 cobre cache de prompt nos provedores. A "cache stabilization" citada no rascunho não é verificável nos arquivos exibidos — nada a assimilar como fato (o título `REALIGNMENT/07-phase-E-cache-stabilization.md` existe na árvore, mas o conteúdo não foi mostrado).
- **Portão diferencial por fixtures**: 34.4 já cobre a paridade com fixtures gravadas.
- **Benchmarks com metas numéricas**: 26.7 (refazer benchmarks) e 30.10 (benchmark do code mode) já cobrem a prática.
- **Evals noturnos e sem rede**: 13.7 (testes noturnos) e 13.5 (detector de simulação) cobrem o espírito dos geradores determinísticos.
- **Marcador no fio, conteúdo sob demanda**: 34.21 (índice só por nome, esquema sob demanda) é o parente do padrão.

## O que construir no zylos (como e por quê)

O que falta no plano é o mecanismo concreto de store de recuperação (os itens existem como objetivos, não como desenho):

**Store CCR de saídas de ferramenta** (`crates/zylos-ccr`, novo). O headroom já provou o desenho em Rust — o zylos não parte do zero. Passos: (1) trait `CcrStore` análogo (`put`/`get` por hash BLAKE3 truncado, idempotente) com backend SQLite WAL padrão e memória para testes, seleção por config com erro explícito (sem fallback silencioso, como `from_config` exige); (2) TTL como janela ociosa com vida máxima absoluta (referência: `max_lifetime_for`); (3) gancho no caminho de resposta de ferramenta (F14.3/37.3): se a saída passar do teto, comprimir com heurísticas (log/diff/JSON, incluindo a regra "todos-erro = não comprimir") e substituir por marcador `<<ccr:hash>>` de formato fixo e testado; (4) ferramenta `contexto.recuperar(hash, filtro)` para o agente buscar fatias do original. Por quê: perda quase zero de informação com grande ganho de tokens — complemento não destrutivo do 37.6. Riscos: o conteúdo integral no store precisa passar pelas mesmas travas de egress/tenant do F14/F16; marcadores podem confundir modelos fracos sem instrução no prompt de sistema (30.6); eviction e tamanho máximo do store precisam de cota por tenant (16.7).

**Bateria adversarial de compressão** (`evals/ccr/`). Passos: portar as seis categorias e a regra "falso negativo falha, falso positivo é aceitável", com resultados estruturados (esperado/real/severidade) ligados ao noturno (13.7). Por quê: critério de aceite pronto para o mecanismo acima. Risco: baixo.

**Métrica de economia fria vs. morna nos benchmarks** (emenda ao 26.7). Passos: toda cifra de economia de tokens dos benchmarks do zylos reporta as duas variantes (cache frio e morno), com a fração de turns "mornos" explícita. Por quê: evita inflar o caso de negócio do 25.2. Risco: baixo.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.21 | P0 | 5 d | Saídas grandes de ferramentas consomem poucos tokens sem perder informação; o agente recupera fatias sob demanda | Em 50 execuções com saídas > 10k tokens: ≥ 60% de redução no fio; `contexto.recuperar` devolve o trecho original byte a byte; entrada em uso contínuo sobrevive ao TTL ocioso dentro da vida máxima |
| F39.22 | P1 | 2 d | Compressão não come erros reais nem perde a "agulha" em listas grandes | `evals/ccr/` com as 6 categorias adversariais no noturno: 100% dos erros reais preservados, agulha recuperável pelo store, resultado estruturado com severidade |
| F39.23 | P2 | 1 d | Números de economia de tokens honestos (frio vs. morno) na documentação e nos benchmarks | 26.7 atualizado: todo relatório de economia mostra as duas figuras com a fração de turns mornos declarada |

(Paridade por fixtures já está no 34.4; cache de prompt já está no 37.7 — sem item novo para esses.)

## Licença e riscos de reaproveitamento
Apache-2.0 com `LICENSE` e `NOTICE` na raiz (confirmados pela árvore) — compatível com o zylos; manter o aviso se portar código. Riscos: (1) o store guarda o conteúdo integral de saídas — precisa das travas de egress (14.3) e filtro por tenant (16.3); (2) marcadores no fio exigem instrução no prompt de sistema (30.6); (3) os crates `headroom-py`, `headroom-proxy`, `headroom-parity` e `headroom-simulators` não tiveram conteúdo exibido — qualquer citação a eles exige leitura prévia; (4) infraestrutura do repo (devcontainer, workflows de release, plugin marketplace) é específica do headroom e não vale portar.

## Recomendação (uma linha)
Portar o contrato já provado em Rust de `crates/headroom-core/src/ccr` como `zylos-ccr` (F39.21), adotar a bateria adversarial como portão de aceite (F39.22) e corrigir as métricas de economia fria/morna (F39.23), mapeando a paridade por fixtures no 34.4 e o cache de prompt no 37.7 já existentes.

## Auditoria independente

Veredito da auditoria: APROVADO COM RESSALVAS
- Âncoras verificadas no código: `lib.rs` (`#![forbid(unsafe_code)]`), `ccr/mod.rs` (`CcrStore`, `compute_key` 24 hex BLAKE3, `marker_for`, `DEFAULT_TTL` 1800s como janela ociosa, multiplicador 8, `from_config`, teste `marker_format_is_pinned`) — fatos 1–7 confirmados.
- Fatos 8–16, 18 confirmados em `benchmarks/adversarial_ccr_tests.py` e `agent_cost_benchmark.py` (`WARM_CACHE_SHARE`, `_warm_savings`, `savings_from_compression_warm`); imports de `bench_latency.py` confirmam o fato 17.
- Âncoras pela árvore (REALIGNMENT/, workflows, gitleaks, LICENSE/NOTICE, devcontainer memory-stack) conferem; o relatório marca corretamente como "não verificável" o que só aparece na árvore.
- Ressalva 1: o fato 11 atribui a declaração das seis categorias à docstring de `AdversarialResult`; na verdade ela está na docstring do módulo do arquivo — âncora imprecisa, afirmação em si correta.
- Ressalva 2: o aceite do F39.21 ("≥ 60% de redução em 50 execuções") não decorre de nenhum número do código; é meta nova, deve ser marcada como tal no plano.
- Ressalva 3: prioridade P0 do F39.21 é exagerada para um mecanismo novo e sem dependência bloqueante; P1 seria defensável — não invalida o relatório.
- Não há duplicação com o plano: o relatório mapeia 34.4, 37.7, 26.7/30.10, 13.7, 34.21 corretamente no índice e não propõe itens para esses.
- O relatório corrige honestamente o erro do rascunho ("nenhum arquivo de crates/ foi mostrado"), com evidência direta; os crates não exibidos ficam fora dos fatos, como deve ser.

## Conferência automática das âncoras

24 caminhos citados; não encontrados na árvore: `crates/headroom-core/src/ccr/backends/{in_memory,sqlite,redis}.rs`. 44 símbolos citados; não achados nos arquivos lidos: `LICENSE`, `NOTICE`.
