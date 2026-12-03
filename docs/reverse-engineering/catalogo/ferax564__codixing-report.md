> Rascunho: z-ai/glm-5.3. Revisão provisória: XiaomiMiMo/MiMo-V2.6-Pro. Revisão Opus e auditoria Fable: pendentes.

# ferax564/codixing — relatório espectro

## Veredito (uma frase)
Motor de recuperação de código cujo ativo mais sólido e verificável é a suíte de portões de qualidade (recuperação, desempenho em repositório grande e benchmark de agente real), que fornece metodologia e critérios de aceite prontos para a F22 e o 25.2 do zylos.

## O que o repositório faz de verdade (lido no código)

- Benchmark de agente real que compara sessões vanilla vs codixing via Claude Agent SDK, medindo chamadas de ferramenta, tokens, custo, tempo e taxa de acerto por critério de aceite — `benchmarks/agent_benchmark.py` (`run_agent_task`, `generate_report`, `check_acceptance`).
- Recall contra ground truth com casamento por fronteira de palavra, para que `do_sys_open` não pontue falsamente dentro de `do_sys_openat2` — `benchmarks/agent_benchmark_large.py` (`score_recall`).
- Hooks PreToolUse que negam Grep e comandos Bash de busca (com lista de exceções cuidadosa: arquivo único, versões, caminhos não indexados, `| wc -l`) e redirecionam o agente ao codixing — `benchmarks/agent_benchmark_large.py` (`deny_grep_hook`, `deny_bash_hook`, `_should_deny_bash`).
- Modo "sticky" que combina hooks + ajuste no prompt de sistema para tirar o agente do Grep no momento da decisão, não só por disponibilidade de ferramenta — `benchmarks/agent_benchmark_large.py` (sistema no modo codixing sticky).
- Portão de desempenho de repositório grande: repositório sintético próprio, perfis pr/10k/100k, medições de init, RSS, disco, busca fria/quente e sincronização incremental; baseline é sempre fornecido pelo chamador na mesma classe de máquina — `benchmarks/large_repo_gate.py` (`STRICT_CLAIM_MAXIMUMS`, `PROFILES`).
- Limites estritos de alegação publicável, como `max_warm_query_p95_ratio: 0.50` e `min_quality_mrr: 0.80` — `benchmarks/large_repo_gate.py` (`STRICT_CLAIM_MAXIMUMS`, `STRICT_CLAIM_MINIMUMS`).
- Rejeição de amostras ruidosas de sincronização por MAD e IQR com pisos absolutos — `benchmarks/large_repo_gate.py` (`sync_latency_summary`).
- Portão de recuperação que mede, por tarefa, o rank do arquivo esperado e "tokens até a resposta" (o que o agente lê de cima até o arquivo certo aparecer), com `rg -n -w` como baseline para tarefas de identificador e limiares gravados no próprio conjunto de tarefas — `benchmarks/retrieval_gate.py` (`score`, `summarise`, `check`).
- Avaliação multilinguagem em repositórios reais (tokio, django, gin, leveldb, react) com clonagem rasa e indexação automatizadas — `benchmarks/multilang_eval.py` (`TASKS`, `clone_repo`).
- Comparação direta com ferramentas concorrentes configuráveis por TOML, com validação das fixtures de consulta (ground truth existe no repositório, regex confere) — `benchmarks/competitor_benchmark.py` (`ToolConfig`, `validate_queries`).
- Ferramentas estruturais de símbolo (`symbols`, `usages`, `callers`, `callees`, `impact`, `graph`) com ranking que prioriza a definição sobre imports — `benchmarks/queue_v2_benchmark.py` (`codixing_symbols`, `DEFINITION_KINDS`) e `benchmarks/agent_benchmark_large.py` (`DENY_MESSAGE`).
- CLI de busca com `--token-budget` e `--limit` nas tarefas simuladas do fluxo do Claude Code — `benchmarks/benchmark_claude_code.sh` (tarefas 2, 4, 6).
- Comparação de modelos de embedding (GGUF via llama.cpp em CPU e Vulkan vs sentence-transformers) com MRR@10 e hit@1/5 — `benchmarks/embed_benchmark.py` (`mrr_at_k`).
- Dependência externa de dylib do ONNX Runtime, com caminho por SO injetado no ambiente dos benchmarks — `benchmarks/agent_benchmark.py` (`ENV_EXTRAS`).
- Binário MCP separado (`codixing-mcp`) acoplado ao agente com `--root` e `--no-daemon-fork` — `benchmarks/agent_benchmark_large.py` (`mcp_config`).
- Escopo de medição declarado como BM25 sem embeddings nos portões de desempenho — `benchmarks/large_repo_gate.py` (`MEASUREMENT_SCOPE`).

## Mecanismos que valem para o zylos

1. **Portão de recuperação com "tokens até a resposta" e baseline `rg -nw`.** Onde: `benchmarks/retrieval_gate.py` (`score`, `check`). Importa porque traduz qualidade de RAG em uma métrica que o usuário sente (quantos tokens o agente lê até achar a resposta) e dá ao 22.6 um critério de aceite executável no CI, não só um conjunto de perguntas.
2. **Benchmark de agente real vanilla vs ferramenta, com recall por fronteira de palavra.** Onde: `benchmarks/agent_benchmark_large.py` (`score_recall`, `RunResult`). Importa porque o 25.2 (eficiência de tokens) precisa de evidência em sessões reais, não em microbenchmarks; o casamento por fronteira de palavra evita falso positivo em identificadores.
3. **Hooks que negam busca genérica e redirecionam às ferramentas próprias.** Onde: `benchmarks/agent_benchmark_large.py` (`deny_grep_hook`, `_should_deny_bash`), `.claude/hooks/pretool-codixing.sh`. Importa como prova concreta de que o 37.3 (ganchos do laço) e o 37.4 (modos de permissão) podem ser combinados para forçar o caminho barato e medir o ganho.
4. **Portão de desempenho com baseline fornecido pelo chamador e limites de alegação pública.** Onde: `benchmarks/large_repo_gate.py` (`STRICT_CLAIM_MAXIMUMS`, `sync_latency_summary`). Importa porque separa "melhorou de verdade" de ruído de máquina, com rejeição estatística de amostras instáveis; metodologia direta para os benchmarks do 26.7.
5. **Ferramentas estruturais de símbolo com prioridade de definição.** Onde: `benchmarks/queue_v2_benchmark.py` (`codixing_symbols`, `codixing_usages`). Importa porque responder "onde isso é definido/usado" em uma chamada é o caso em que busca semântica perde para estrutura; complementa o 37.18, que hoje foca em LSP.
6. **Validação de fixtures de avaliação antes de rodar.** Onde: `benchmarks/competitor_benchmark.py` (`validate_queries`). Importa porque o conjunto do 22.6 precisa se autovinidar (arquivo esperado existe, query confere), senão o portão falha silenciosamente.

## O que já existe no plano do zylos

- F22 (22.1–22.5): embeddings locais, índice vetorial, busca híbrida, fatiamento por estrutura — já cobertos; não duplicar.
- 22.6: conjunto de avaliação de 200 perguntas em `evals/rag/` — existe; o portão do codixing alimenta o critério de aceite, não é item novo de conteúdo.
- 26.7: refazer benchmarks — existe; a metodologia do portão de repositório grande serve de insumo.
- 27.1–27.6: núcleo MCP, transporte stdio, recursos, identidade — já cobertos.
- 37.16 (cliente MCP) e 37.18 (inteligência de código via LSP) — já cobertos.
- 37.3 (ganchos do laço do agente) e 37.4 (modos de permissão) — já cobertos; os hooks do codixing são evidência, não item novo.
- 25.2 (eficiência de tokens) — já coberto; o benchmark de agente é metodologia.
- 34.20 e 35.8 (memória em camadas, contexto em camadas com poda) — já cobrem a ideia de empacotamento de contexto com teto.
- 30.5 (declarações geradas com revelação progressiva) — já cobre a direção do `--token_budget`.

## O que construir no zylos (como e por quê)

**A) Portão de recuperação no CI com "tokens até a resposta".** Módulo: `evals/rag/portao.py` (ao lado do 22.6), reaproveitando a metodologia de `benchmarks/retrieval_gate.py` (Apache-2.0). Passos: para cada tarefa do conjunto do 22.6, gravar o rank do arquivo esperado, os tokens até a resposta e, para tarefas de identificador, o baseline `rg -n -w`; limiares gravados no próprio JSON; falha vermelha no CI. Por quê: o 22.6 define o conjunto, mas não a métrica de aceite; isso dá regressão verificável à F22. Risco: flutuação do índice entre execuções; fixar corpus e revisão.

**B) Benchmark de agente real vanilla vs zylos com recall por fronteira de palavra.** Módulo: `evals/agente/` (novo), usando o harness do 37.1. Passos: tarefas com ground truth de arquivos/identificadores; rodar com e sem as ferramentas do zylos; medir tokens, chamadas, custo e recall; casamento de identificadores por fronteira de palavra. Por quê: o 25.2 precisa de evidência em sessão real; é o número que entra na tabela contra concorrentes. Risco: custo de rodar; rodar no noturno (13.7).

**C) Portão de desempenho com baseline do chamador e checagem de estabilidade.** Módulo: `docs/benchmarks/portao_grande.py` (novo). Passos: repositório sintético, perfis pequeno/médio/grande, medir init, RSS, disco, busca fria/quente e sincronização; exigir baseline capturado na mesma classe de máquina; rejeitar amostras com MAD/IQR acima do limite. Por quê: o 26.7 refaz benchmarks, mas o plano não define como impedir alegações ruidosas; este portão dá aceite estatístico. Risco: tempo de execução no perfil grande; rodar só no noturno.

**D) Ferramentas estruturais de símbolo (`simbolos`, `usos`, `chamadores`, `impacto`) com prioridade de definição.** Módulo: `crates/zylos-rag/src/simbolos.rs` e ferramenta em `crates/zylos-ferramentas/src/codigo.rs`. Passos: extrair definições e referências do fatiamento (22.4); ranking que põe definição exata antes de import e de menção; expor como ferramenta de uma chamada. Por quê: o 37.18 cobre LSP (definição, referências, erros), mas não "raio de impacto" nem busca de símbolo independente de LSP ativo; é o caso de uso de uma chamada que substitui cinco greps. Risco: qualidade da extração sem árvore sintática completa; começar por regex/heurística e evoluir.

## Itens propostos

| Item | Prio | Esforço | O que muda para o usuário | Aceite verificável |
|---|---|---|---|---|
| F39.46 Portão de recuperação no CI (rank, tokens até a resposta, baseline `rg -nw`) sobre o conjunto do 22.6 | P0 | 2 d | Regressão de memória semântica falha no CI antes de chegar ao usuário | CI vermelho quando o MRR cair abaixo do limiar gravado no conjunto; relatório com tokens até a resposta por tarefa |
| F39.47 Benchmark de agente real vanilla vs zylos com recall por fronteira de palavra | P1 | 3 d | Números reais de tokens e custo em sessão completa, não estimativas | Noturno gera relatório com redução de tokens e recall ≥ limiar definido; identificadores não pontuam por substring |
| F39.48 Portão de desempenho com baseline do chamador e checagem de estabilidade (MAD/IQR) | P1 | 3 d | Alegações de desempenho da 2.0 com base estatística, não em uma rodada solta | Portão falha sem baseline da mesma classe de máquina; amostra com MAD/IQR acima do limite é rejeitada |
| F39.49 Ferramentas `simbolos`/`usos`/`chamadores`/`impacto` com prioridade de definição | P2 | 4 d | "Onde isso é definido e o que quebra se eu mudar" em uma chamada, sem depender de LSP ativo | Em 20 consultas de símbolo, a definição exata em rank 1 em ≥ 90%; comparável ao baseline `rg` do portão A |

## Licença e riscos de reaproveitamento
Apache-2.0: uso e modificação livres com atribuição; sem risco para o zylos. Riscos reais: os portões de desempenho exigem baseline capturado na mesma classe de máquina e não trazem baseline embutido; o escopo medido nos portões é BM25 sem embeddings (`MEASUREMENT_SCOPE`), então não servem para validar a parte vetorial sem adaptação; a dependência de dylib externa do ONNX Runtime (caminho por SO via `ENV_EXTRAS`) mostra que a pilha de embedding tem fragilidade de empacotamento; os conjuntos de tarefas e limiares do codixing são específicos dos corpora deles e não se transferem sem recalibração.

## Recomendação (uma linha)
Reaproveitar a metodologia dos portões (recuperação, agente real, desempenho) como critérios de aceite da F22/25.2/26.7 e as ferramentas de símbolo como extensão do 37.18; não copiar o motor, porque a F22 já cobre a base.

## Conferência automática das âncoras

10 caminhos citados; todos encontrados na árvore do repositório. 35 símbolos citados; todos achados nos arquivos lidos.
