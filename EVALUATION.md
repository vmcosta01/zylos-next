Atualizado em 2027-01-01 · base aed44e66

# EVALUATION — Zylos-Next

Conceito #22 do [manifesto](./docs/CONCEITOS-DESENVOLVIMENTO-IA.md): todo agente e todo sistema têm métrica medida,
com dataset versionado. "Funciona" não quer dizer "é bom o suficiente".

**Regra deste arquivo:** um número só entra se estiver num arquivo do repositório, e a fonte vem citada ao lado. Meta
sem medição aparece como **meta**. O que não tem medição nenhuma aparece como **não medido**.

**O que mudou desde 2026-11-05.** A versão antiga listava metas por crate (`zylos-bot-system`, `zylos-skills` …) com
frequência "CI + weekly", e diretórios `evals/datasets/v1.0/`, `evals/baselines/`, `evals/reports/` e o script
`evals/run-evals.sh`. **Nenhum desses diretórios nem o script existe**, e não há job de benchmark no CI. O que existe
está abaixo. As métricas de UX do redesenho do cockpit estão em
[docs/cockpit-v2-redesign/EVALUATION.md](./docs/cockpit-v2-redesign/EVALUATION.md) (plano de 2026-11-18). As medições
de verdade do cockpit estão em [PERFORMANCE_WASM.md](./docs/cockpit-v2-redesign/PERFORMANCE_WASM.md) (§3 aqui).

---

## 1. Busca e memória semântica (F22)

- **Dataset:** `evals/rag/corpus/` (25 documentos do zylos) + `evals/rag/perguntas.jsonl` (200 perguntas em português,
  com o trecho certo anotado).
- **Teste:** `crates/zylos-rag/tests/avaliacao.rs`, que **falha abaixo de 85%** no top 5. Roda nos jobs `rag-modelo` e
  `rag-windows`.
- **Resultado** (fonte: [`evals/rag/RESULTADO.md`](./evals/rag/RESULTADO.md); 634 pedaços; acerto quando o trecho
  anotado está nos 5 primeiros):

| Embeddings | acerto@1 | acerto@5 | MRR@10 | ms/consulta (média) | ms/consulta (p95) |
|---|---|---|---|---|---|
| `multilingual-e5-large-q8` + `jina-reranker-v2-base-multilingual-q8` (padrão) | 60,0% | **88,0%** | 0,712 | 2483,9 | 2635,0 |
| `hash-512` (sem modelo) | 27,5% | 53,5% | 0,383 | 0,9 | 1,1 |

- **Meta:** ≥ 85% no top 5. **Cumprida** (88,0%; aceite do F22 no [TRACKRECORD](./docs/TRACKRECORD.md), PR #62,
  commit `64eabe2`). Ressalva da [auditoria isolada](./evals/audits/f22-audit.md) (A3): modelo, reordenador,
  pesos e tamanho do pedaço foram ajustados no mesmo conjunto de 200 perguntas do aceite, e a margem é de 6
  perguntas (176 contra 170); a generalização para outro corpus não foi medida.
- Pedaços de 800 contra 1.600 caracteres: 72% contra 68% (TRACKRECORD 22.4).
- 24 perguntas ficaram fora do top 5; os números estão em `RESULTADO.md`.
- **Regenerar:** `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-rag --test avaliacao`, com o modelo em `ZYLOS_MODELOS_DIR`.

### 1.1 Figuras, tabelas e equações (34.7)

40 perguntas sobre 8 documentos inventados, com a resposta numa tabela, figura ou equação: **35 de 40** no top 5 com os
modelos (meta 32), contra 16 antes da leitura de figuras e sem modelo. Medido no job `rag-modelo` em 2026-12-26. Fonte:
[`evals/rag-figuras/RESULTADO.md`](./evals/rag-figuras/RESULTADO.md).

### 1.2 Segundo cérebro (F89): a resposta, não só a busca

Escritório fictício com 42 textos, 6 clientes e 120 perguntas, 20 delas sem resposta nos registros. Medido à mão no PC
com `claude-sonnet-5-5`; não roda no CI. Tabelas completas e ressalvas na fonte:
[`evals/cerebro/RESULTADO.md`](./evals/cerebro/RESULTADO.md).

| Medida | 26/12, buscas antigas | 26/12, busca única | 28/12, com os registros lado a lado |
|---|---|---|---|
| Texto certo | 0,25 | 0,78 | 0,87 |
| Origem certa | 0,26 | 0,83 | 0,92 |
| Origem inventada | 0,05 | 0 | 0 |
| "Não achei" quando não há resposta | 1,00 | 1,00 | 1,00 |
| Conflito entre registros mostrado | 0 | 0 | 0,53 |

Depois, com o segundo modelo que confere a resposta, 14 das 15 perguntas de conflito mostraram os dois valores ou
avisaram do outro, e a que restou respondeu "Não achei" (uma rodada, 28/12).

### 1.3 Busca de conversas (89.1b, 89.4b e 89.4c)

36 perguntas públicas em português sobre 153 conversas: **33 de 36** com a conversa certa entre os 8 primeiros (meta 32),
no CI, com o PR #660. Roda em `regua-conversas.yml`, que mostra a nota e não reprova sozinho. Fonte: a mesma do §1.2.

## 2. Comparação com concorrentes

Fonte: [`docs/benchmarks/README.md`](./docs/benchmarks/README.md), medido em 29/11/2026 numa máquina Linux de nuvem
(contêiner, sem GPU). Os números comparam ferramentas no mesmo trabalho; não valem como absolutos.

### 2.1 Laço do agente: Zylos contra LangGraph

30 contas, provedor falso com atraso zero (`tests/zylos-e2e/examples/modelo_falso.rs`), Zylos pelo gateway inteiro
(`tests/zylos-e2e/examples/bench_agente.rs`, 10 bots, execução durável em SQLite).

| Medida | Zylos | LangGraph |
|---|---|---|
| Tempo por tarefa, mediana | **1,98 ms** | 10,3 ms |
| Tempo por tarefa, p95 | **3,09 ms** | 11,2 ms |
| Tempo até o primeiro texto, mediana | 1,83 ms | não medido |
| 10 execuções ao mesmo tempo, total | **14 ms** | 1.070 ms |
| Memória com os bots parados | **20,3 MB** (10 bots) | 121 MB (1 agente) |
| Memória depois das tarefas | **25,5 MB** | 125 MB |
| Tokens de entrada estimados por tarefa | 350 | **226** |
| Respostas certas | 30/30 | 30/30 |

O LangGraph gasta menos tokens por tarefa: é o ponto em que o Zylos perde.

### 2.2 Extração de texto: Zylos contra crawl4AI 0.9.6

60 páginas geradas (semente 42) com o texto principal conhecido.

| Ferramenta | F1 | Precisão | Revocação | Entorno vazado por página | Páginas/s |
|---|---|---|---|---|---|
| Zylos (`zylos-cli crawl`) | **0,977** | **0,967** | 0,987 | **2,02** | **27** |
| crawl4AI, Markdown bruto | 0,860 | 0,759 | 1,000 | 17,8 | 7,0 |
| crawl4AI, "fit" | 0,935 | 0,880 | 1,000 | 7,35 | 7,0 |

## 3. App desktop e cockpit

### 3.1 Desktop (F19.F5, medido pelo E2E do app instalado)

Fonte: TRACKRECORD 19.F5 (run do PR #70). O relatório do job sai de `apps/zylos-desktop/e2e/src/main.rs::relatorio`.

| Métrica | Medido (Windows) | Meta | Situação |
|---|---|---|---|
| Instalador NSIS | 25,2 MB | < 40 MB | cumprida |
| Partida até o chat utilizável | 0,9 a 2,4 s | < 3 s | cumprida |
| Memória privada parada (app + WebView2 + gateway) | 162 a 164 MB | < 250 MB | cumprida |
| Working set somado (só informativo) | 428 a 435 MB | — | — |
| Primeira partida até o assistente | 8 a 12 s | — | sem meta |
| Linux local: assistente / chat / memória residente | 1,5 s / 1,5 a 2,7 s / cerca de 210 MB | — | — |
| Gateway novo depois de matar o antigo (19.F4) | 1,3 s | — | — |

### 3.2 Cockpit WASM

Fonte: [PERFORMANCE_WASM.md](./docs/cockpit-v2-redesign/PERFORMANCE_WASM.md) (medido em 2026-11-20 e 2026-11-21,
Lighthouse 13.6, build release servido com brotli e o gateway de verdade atrás).

| Métrica | Medido | Meta | Situação |
|---|---|---|---|
| Lighthouse Performance, computador | 99 | — | — |
| LCP, computador | 0,80 a 0,85 s | < 2 s | cumprida |
| Lighthouse Performance, celular simulado (4G lento + CPU 4x) | 82 a 87 | — | — |
| LCP, celular simulado | 3,89 a 3,95 s | ≤ 4 s | cumprida **por 0,05 s** |
| LCP, celular simulado (meta original) | 3,89 a 3,95 s | < 2 s | **não alcançável** neste framework, segundo o próprio documento |
| Lighthouse Accessibility | 100 no celular e no computador | — | medido à mão |
| Módulo WASM principal | 1,02 MB bruto, cerca de 333 KB com brotli | < 1 MB gzip (CI) | conferido em todo PR pelo `wasm-size-check` |

As metas de [docs/BENCHMARKS.md](./docs/BENCHMARKS.md) (bundle < 200 KB gzip, TTI 4G < 1,5 s, Lighthouse > 95)
**não batem** com essas medições. Aquele arquivo foi atualizado pela última vez em 2026-11-04.

## 4. Benchmarks Criterion (micro)

Os benches estão em `crates/zylos-live-comm/benches/event_bus.rs`, `crates/zylos-memory-system/benches/memory_system.rs`,
`crates/zylos-sandbox/benches/sandbox.rs` e `crates/zylos-verification/benches/verification.rs`. As metas estão em
[docs/BENCHMARKS.md](./docs/BENCHMARKS.md) (por exemplo: publicação no EventBus > 500k ops/s; busca vetorial em 10k
documentos < 2 ms p99).

- **Não medido no repositório:** nenhum resultado Criterion está guardado em arquivo e nenhum job de CI roda
  `cargo bench`.
- Os benches de `zylos-sandbox` e `zylos-verification` são **placeholders** (BENCHMARKS.md).
- A "Matriz de Comparação" de BENCHMARKS.md (Hindsight, Rig, AutoAgents, Mem0, Hermes, com "~80 MB", "~120 ms" …) não
  cita execução nem arquivo de dados. **[VERIFICAR]** antes de usar esses números; não os repita como medições.

## 5. Agente com modelo real (saúde noturna, F13.7 ✅)

`.github/workflows/noturno.yml`: madrugada (BRT; no PC só começa entre 23h e 7h), runner próprio `zylos-noturno`, roda os exemplos de `examples/` contra
modelos reais com teto de custo `ZYLOS_TETO_CUSTO_USD` (preço pessimista de 15/75 USD por Mtok). Os modelos se
revezam: uma noite Sonnet, Opus e Sonnet por texto, a outra Astra e Fable. O resultado vai como
artefato e comentário no issue "Saúde noturna". Fonte: TRACKRECORD 13.7:

- Run 46554690461 (2026-12-01): 3 de 8 jobs verdes. Os 8 modelos fizeram 10/10 no exemplo 09. As falhas foram o teto de
  US$ 0,10 nos exemplos 06 e 07 e a recompilação em paralelo. Corrigido depois: teto de 0,30 e binário já compilado.
- Run 46579959273 (#79): glm-5.3 passou a fechar os 9 exemplos.
- Run 46595741008 (master, depois do #79): os 10 modelos da GhostCLI verdes, inclusive o glm-5.3-flash por texto; com
  isso a 13.7 passou a ✅ no TRACKRECORD.
- **Não há taxa de sucesso agregada guardada em arquivo** nem série histórica: **não medido** como métrica de
  promoção.

## 6. Robustez (caos)

`apps/zylos-gateway/tests/caos.rs`: 5 cenários de `kill -9` × 10 repetições, duas rodadas seguidas verdes, em 24,6 s
(TRACKRECORD 13.8). Achou e corrigiu 3 bugs. O livro de evidências sobrevive a `kill -9` (aceite do F14).

## 7. Métricas que o conceito #22 pede e que ainda faltam

| Métrica | Situação |
|---|---|
| Taxa de sucesso por agente/bot em tarefas reais | **não medido** (só o noturno, sem agregado) |
| Fidelidade e alucinação das respostas com fontes | Medido à mão no PC com a prova de 120 perguntas, 20 delas sem resposta nos registros: origem certa, origem inventada e "não achei" (§1.2, [evals/cerebro/RESULTADO.md](./evals/cerebro/RESULTADO.md)). Não roda no CI nem bloqueia promoção |
| Custo por tarefa | O cockpit mostra o custo por execução e por bot em 7 dias (`linha_do_tempo.rs`, `GET /api/v1/custos?dias=7`), mas não há baseline guardado |
| Latência p95 do agente com provedor real | **não medido** (§2.1 usa provedor falso) |
| Regressão > 5% bloqueia promoção | Não há essa regra geral. Bloqueiam: os limites de `evals/rag/limiares.json`, o job `portao` (repete as falhas reais gravadas, F34.2), os bytes por rota e o tamanho do WASM |
| Superioridade sobre concorrentes (F25) | 11 das 16 tarefas ✅ e 5 🟡 no [TRACKRECORD](./docs/TRACKRECORD.md); os números medidos estão no §2 e em `docs/benchmarks/` |
| Datasets e experimentos pela CLI | existe (`zylos-cli eval`); não há série histórica guardada |

## 8. Como promover uma mudança hoje

1. CI verde (todos os jobs de [TESTING.md](./TESTING.md) §2), com os gates que bloqueiam de verdade: `avaliacao.rs`
   ≥ 85%, `wasm-size-check`, `clippy -D warnings`, `cargo deny`.
2. Execução real registrada no [TRACKRECORD](./docs/TRACKRECORD.md) (regra 2).
3. Juiz ≠ gerador: auditoria independente. As auditorias de fases antigas estão em `evals/audits/` (fase0 a fase7c).
   As das fases novas
   também moram lá (`fNN-audit.md`), citadas na coluna "Auditoria" do TRACKRECORD.
4. Mudou um número das tabelas acima? Atualize o arquivo-fonte citado e esta página no mesmo PR.

`evals/benchmarks/TEMPLATE.md` e `evals/judges/TEMPLATE.md` são só modelos e ainda não têm nenhum uso.

## Referências

- [TESTING.md](./TESTING.md) · [APP_FLOW.md](./APP_FLOW.md) · [docs/BENCHMARKS.md](./docs/BENCHMARKS.md) · [docs/benchmarks/README.md](./docs/benchmarks/README.md)
- [evals/rag/RESULTADO.md](./evals/rag/RESULTADO.md) · [docs/cockpit-v2-redesign/PERFORMANCE_WASM.md](./docs/cockpit-v2-redesign/PERFORMANCE_WASM.md) · [docs/cockpit-v2-redesign/EVALUATION.md](./docs/cockpit-v2-redesign/EVALUATION.md)
- [docs/TRACKRECORD.md](./docs/TRACKRECORD.md) · [docs/PLANO-100.md](./docs/PLANO-100.md)
