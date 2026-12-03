> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# headroomlabs-ai/headroom — relatório espectro

## Veredito (uma frase)
O código mostrado confirma uma camada Python madura de compressão com store de recuperação por hash e uma bateria adversarial que define o contrato correto de compressão para agentes; as âncoras do porte Rust citadas no rascunho não aparecem no código exibido e não se sustentam como fatos.

## O que o repositório faz de verdade (lido no código)

1. O pacote `benchmarks` documenta metas de desempenho explícitas: SmartCrusher < 10 ms para 1000 itens, CacheAligner < 1 ms para extração de datas, BM25Scorer < 1 ms para 100 itens, HybridScorer < 50 ms para 100 itens com embeddings — âncora `benchmarks/__init__.py`, símbolo `__version__` (docstring do pacote).
2. `smart_crush_tool_output` comprime JSON de saída de ferramenta e devolve a tupla `(json_comprimido, foi_modificado, motivo)`; o teto de itens pós-crush é configurável via `SmartCrusherConfig(max_items_after_crush=15)` — `benchmarks/adversarial_ccr_tests.py`, `smart_crush_tool_output`.
3. Existe um store de compressão/recuperação singleton (`get_compression_store`/`reset_compression_store`) que grava par original/comprimido por chave de hash e recupera o conteúdo integral: `store.store(original=..., compressed=..., original_item_count=..., compressed_item_count=..., tool_name=...)` devolve uma chave e `store.retrieve(chave)` devolve `original_content` — `benchmarks/adversarial_ccr_tests.py`, `CompressionStore`.
4. Há um módulo de feedback de compressão importado no caminho dos testes (`get_compression_feedback`/`reset_compression_feedback`), indicando ajuste do comportamento de compressão por histórico — `benchmarks/adversarial_ccr_tests.py`, `get_compression_feedback`.
5. A bateria adversarial declara seis categorias de ataque: semântico, condições de contorno, injeção, corrida, pressão de memória e dados enganosos — `benchmarks/adversarial_ccr_tests.py`, `AdversarialResult`.
6. Regra de segurança codificada: falso positivo ao "manter mais" é aceitável; falso negativo (perder erro real ao comprimir) falha o teste — `benchmarks/adversarial_ccr_tests.py`, `test_error_keyword_in_normal_data`.
7. Caso "todos os itens são erro": manter tudo (não comprimir) é considerado comportamento correto; comprimir para 15 e perder 985 erros falha — `benchmarks/adversarial_ccr_tests.py`, `test_all_items_are_errors`.
8. Caso "agulha idêntica ao palheiro": 1000 usuários iguais, alvo no índice 456; o teste exige que a recuperação via store devolva o conteúdo integral e encontre o alvo — `benchmarks/adversarial_ccr_tests.py`, `test_needle_looks_exactly_like_hay`.
9. Caso "anomalia em campo de texto, não numérico": testa se outliers em strings são preservados ou detectados — `benchmarks/adversarial_ccr_tests.py`, `test_anomaly_in_string_not_number`.
10. O harness de testes adversariais captura qualquer exceção como resultado crítico estruturado (`severity: critical`), com nome, categoria, esperado, real e detalhes — `benchmarks/adversarial_ccr_tests.py`, `run_test`.
11. Geradores de cenários prontos para benchmark: conversas agênticas e RAG, respostas de API, linhas de banco, logs e resultados de busca — `benchmarks/__init__.py`, símbolos `generate_api_responses`, `generate_database_rows`, `generate_log_entries`, `generate_search_results` (e, para conversas, `generate_agentic_conversation`/`generate_rag_conversation`).
12. O repositório mantém migração documentada em doze documentos de realinhamento (lockdown até aposentadoria do Python, com lista de bugs e decisões pendentes) — âncoras presentes na árvore: `REALIGNMENT/00-overview.md`, `REALIGNMENT/01-bug-list.md`, `REALIGNMENT/10-phase-H-python-retirement.md`.
13. CI ampla confirmada pela árvore: `rust.yml`, `eval.yml`, `security.yml`, `codeql-triage.yml`, `release-please.yml`, gitleaks (`.gitleaks.toml`) e `cargo audit` (`.cargo/audit.toml`) — `.github/workflows/rust.yml`.
14. Licença Apache-2.0 com arquivos `LICENSE` e `NOTICE` presentes na raiz (confirmados pela árvore do repositório) — âncoras `LICENSE`, `NOTICE`.
15. Devcontainer com perfil "memory-stack" que sobe Qdrant (vetores) e Neo4j (grafos) como sidecars, ambiente via `uv` com checks padronizados (ruff, mypy, pytest) — `.devcontainer/post-create.sh`.

Nota de triagem: a árvore exibida contém `Cargo.toml` e workflows Rust, mas nenhum arquivo de `crates/` foi mostrado. As afirmações do rascunho sobre `headroom-core` (CCR com BLAKE3, TTL, `from_config`), `headroom-parity` (fixtures Python), `headroom-proxy` (axum, bind policy, ONNX), `headroom-py` (PyO3) e `headroom-simulators` não têm âncora verificável no código exibido e foram removidas dos fatos.

## Mecanismos que valem para o zylos

**1. Store de compressão com recuperação por hash (padrão CCR).** O que é: comprimir a saída grande de ferramenta, guardar o par original/comprimido em um store singleton e devolver uma chave que permite recuperar o conteúdo integral sob demanda — provado no código Python (`store.store`/`store.retrieve` com `original_content`). Onde: `benchmarks/adversarial_ccr_tests.py`, `CompressionStore`. Por que importa: o zylos perde tokens com saídas volumosas (logs, diffs, buscas); esse padrão dá ganho de tokens com recuperação lossless, sem a destrutividade da compactação do 37.6.

**2. Contrato adversarial de compressão: conservador na perda, agressivo no ganho.** O que é: bateria que ataca as heurísticas com dados enganosos (tudo-erro, "erro" benigno, agulha idêntica ao palheiro, outlier em string) com a regra explícita "falso negativo falha, falso positivo é aceitável". Onde: `benchmarks/adversarial_ccr_tests.py`, `test_error_keyword_in_normal_data`. Por que importa: é um critério de aceite pronto para qualquer compressão de contexto no zylos, evitando que compressão "come" erros reais.

**3. Resultados de teste estruturados com severidade.** O que é: cada teste adversarial devolve um registro tipado (esperado, real, severidade, detalhes), e exceção vira resultado crítico em vez de erro de framework. Onde: `benchmarks/adversarial_ccr_tests.py`, `AdversarialResult` e `run_test`. Por que importa: formato útil para os evals do zylos (`evals/`) e para o noturno (13.7).

**4. Metas numéricas de desempenho no docstring do pacote.** O que é: orçamentos de latência explícitos por transform, executáveis com pytest-benchmark. Onde: `benchmarks/__init__.py` (docstring). Por que importa: reforça a prática já exigida pelo 26.7 e dá formato para os benchmarks do code mode (30.10).

**5. Geradores de dados agênticos determinísticos.** O que é: fábricas de conversas agênticas/RAG e saídas de ferramenta típicas para benchmark e teste sem chamar LLM real. Onde: `benchmarks/__init__.py`, `generate_agentic_conversation`. Por que importa: insumo direto para evals locais e CI do zylos sem custo de API.

## O que já existe no plano do zylos

- **Eficiência de tokens e compactação**: 25.2 (eficiência de tokens), 35.8 (contexto em 3 camadas com poda antes de compactar) e 37.6 (`/contexto` e `/compactar`) cobrem a motivação, mas não o mecanismo de store por hash.
- **Cache de prompt e normalização**: 37.7 cobre cache de prompt nos provedores. A "cache stabilization" do headroom citada no rascunho não é verificável no código mostrado — nada a assimilar como fato.
- **Portão diferencial por fixtures**: 34.4 já cobre a paridade com fixtures gravadas; a "parity harness" Rust do rascunho não é verificável e, mesmo que exista, seria duplicação do 34.4.
- **Benchmarks com metas numéricas**: 26.7 (refazer benchmarks) e 30.10 (benchmark do code mode) já cobrem a prática.
- **Evals noturnos e sem rede**: 13.7 (testes noturnos) e 13.5 (detector de simulação) cobrem o espírito dos geradores determinísticos.
- **Marcador no fio, conteúdo sob demanda**: 34.21 (índice só por nome, esquema sob demanda) é o parente do padrão.

## O que construir no zylos (como e por quê)

O que falta no plano é o mecanismo concreto de store de recuperação (os itens existem como objetivos, não como desenho):

**Store de compressão de saídas de ferramenta** (`crates/zylos-ccr`, novo). Passos: (1) trait de store `gravar`/`recuperar` por hash do conteúdo, com backend SQLite WAL padrão e memória para testes; (2) gancho no caminho de resposta de ferramenta (F14.3/37.3): se a saída passar do teto, comprimir com heurísticas (log/diff/JSON, incluindo a regra "todos-erro = não comprimir") e substituir por um marcador `<<ccr:hash>>`; (3) ferramenta `contexto.recuperar(hash, filtro)` para o agente buscar fatias do original; (4) eviction por TTL/limite de memória. Por quê: perda quase zero de informação com grande ganho de tokens — complemento não destrutivo do 37.6. Riscos: o conteúdo integral no store precisa passar pelas mesmas travas de egress/tenant do F14/F16; marcadores podem confundir modelos fracos sem instrução no prompt de sistema (30.6); o símbolo Python `CompressionStore` é referência de semântica, não de código a portar.

**Bateria adversarial de compressão** (`evals/ccr/`). Passos: portar as seis categorias documentadas e a regra "falso negativo falha, falso positivo é aceitável", com resultados estruturados (esperado/real/severidade) ligados ao noturno (13.7). Por quê: critério de aceite pronto para o mecanismo acima. Risco: baixo.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.23 | P0 | 5 d | Saídas grandes de ferramentas consomem poucos tokens sem perder informação; o agente recupera fatias sob demanda | Em 50 execuções com saídas > 10k tokens: ≥ 60% de redução no fio; `contexto.recuperar` devolve o trecho original byte a byte |
| F39.24 | P1 | 2 d | Compressão não come erros reais nem perde a "agulha" em listas grandes | `evals/ccr/` com as 6 categorias adversariais no noturno: 100% dos erros reais preservados, agulha recuperável pelo store, resultado estruturado com severidade |

(Paridade por fixtures já está no 34.4; cache de prompt já está no 37.7 — sem item novo para esses.)

## Licença e riscos de reaproveitamento
Apache-2.0 com `LICENSE` e `NOTICE` na raiz (confirmados pela árvore) — compatível com o zylos; manter o aviso se portar código. Riscos: (1) o store guarda o conteúdo integral de saídas — precisa das travas de egress (14.3) e filtro por tenant (16.3); (2) marcadores no fio exigem instrução no prompt de sistema (30.6); (3) as âncoras Rust citadas no rascunho não puderam ser confirmadas no código mostrado — qualquer citação em PR exige leitura prévia de `crates/`; (4) infraestrutura do repo (devcontainer, workflows de release, plugin marketplace) é específica do headroom e não vale portar.

## Recomendação (uma linha)
Assimilar o padrão de store de compressão com recuperação por hash como `zylos-ccr` (F39.23) e adotar a bateria adversarial como portão de aceite (F39.24), mapeando a paridade por fixtures no 34.4 e o cache de prompt no 37.7 já existentes.

## Conferência automática das âncoras

15 caminhos citados; todos encontrados na árvore do repositório. 26 símbolos citados; não achados nos arquivos lidos: `LICENSE`, `NOTICE`, `from_config`. Houve um passe de correção das âncoras.
