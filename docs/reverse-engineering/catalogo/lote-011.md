# Catálogo — lote 011

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 11 · descartar 38 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [199-biotechnologies/search-cli](https://github.com/199-biotechnologies/search-cli) | garimpar | CLI de busca multi-provedor em Rust real e madura, com fusão de resultados, roteamento determinístico de modo, guarda SSRF em fetch e extração de página a markdown — mecanismos reaproveitáveis como ferramenta de busca/pesquisa do agente e como referência de egress, mas é CLI autônoma, não biblioteca de orquestração. |
| 2 | [21st-dev/1code](https://github.com/21st-dev/1code) | garimpar | App Electron/React completo de orquestração de agentes (Claude Code e Codex via CLI) com ideias de produto úteis, mas é TypeScript/Electron, não reaproveitável diretamente em Rust |
| 3 | [2389-research/journal-mcp](https://github.com/2389-research/journal-mcp) | garimpar | Servidor MCP de diário privado em TypeScript com escrita segura de entradas e busca semântica local (embeddings ONNX via transformers.js), útil como referência para memória do agente (F22) e servidor MCP (27A/27.5) |
| 4 | [4kmetrics/sindri](https://github.com/4kmetrics/sindri) | garimpar | Plugin Python para Claude Code com laço de auto-otimização por benchmark bem testado; mecanismos concretos (estatística de ruído, terminação, lock, ordenação de candidatos) úteis ao F34.22/F37.8/F25.2, mas não cobre nada do núcleo zylos. |
| 5 | [a-evo-lab/a-evolve](https://github.com/a-evo-lab/a-evolve) | garimpar | Framework de pesquisa em Python (não Rust) de evolução de agentes com código real e denso, mas focado em benchmarks acadêmicos (ARC-AGI-3, SWE, MCP-Atlas) e preso a AWS Bedrock/strands/Docker; só mecanismos pontuais de memória/skills/orquestração valem como referência de design, não como base. |
| 6 | [aadityaparab/sentinel-stack](https://github.com/aadityaparab/sentinel-stack) | garimpar | Código real e pequeno (motor DLP em TypeScript puro, com testes) que serve de referência ao filtro de dados sensíveis do item 35.7; o resto é documentação de skills e assistente de setup, sem motor de agentes. |
| 7 | [efficientcontext/contextpilot](https://github.com/efficientcontext/contextpilot) | garimpar | Código real e testado (Python/TS) de otimização de contexto: dedup, reordenação para KV cache, replay de prefixo e medição exata de tokens — mecanismos concretos ligados à eficiência de tokens (25.2/35.8) do zylos. |
| 8 | [sopaco/deepwiki-rs](https://github.com/sopaco/deepwiki-rs) | garimpar | Código Rust real e funcional de geração de documentação de repositórios por multiagentes LLM; mecanismos concretos (ReAct executor, cache por hash de prompt, orquestrador de pesquisa) podem virar skill/ferramenta de código do zylos, embora a categoria DESIGN_E_UI esteja errada. |
| 9 | [truefoundry/trueforge](https://github.com/truefoundry/trueforge) | garimpar | Servidor de agentes TS/Hono real e completo (sessões, turnos, MCP, sandbox, aprovação de ferramentas), mas em TypeScript — nada portável como código para o zylos em Rust; só vale como referência de desenho, e o plano já cobre quase tudo. |
| 10 | [tt-a1i/archify](https://github.com/tt-a1i/archify) | garimpar | Não é projeto de agentes: é um gerador de diagramas/arquitetura (mjs) a partir de JSON e análise de código, mas o módulo code-analysis tem extração real de funções/chamadas em Rust/TS/Python/Go/Java que pode ser reaproveitada. |
| 11 | [zachsaw/graphify-csharp](https://github.com/zachsaw/graphify-csharp) | garimpar | Código C# real e bem testado de extração de grafo de código com Roslyn (nós/arestas, cache incremental, sessões quentes via IPC), mas é C#, não Rust, e a rodada F38 já lista graphify — vale colher ideias, não integrar. |
| 12 | [0xfreysa/agent](https://github.com/0xfreysa/agent) | descartar | Site de jogo em Next.js (Freysa, agente adversário que decide transferência de ETH) sem biblioteca de agentes reutilizável, sem licença e sem Rust. |
| 13 | [0xfurai/claude-code-subagents](https://github.com/0xfurai/claude-code-subagents) | descartar | Sem nenhum código real: 142 arquivos são apenas prompts Markdown de subagentes para o Claude Code, sem funções, structs ou mecanismos executáveis. |
| 14 | [0xnyk/awesome-hermes-agent](https://github.com/0xnyk/awesome-hermes-agent) | descartar | É apenas uma lista curada (awesome list) sem nenhum código real, 0 bytes de código em 24 arquivos, todos Markdown/config/imagem. |
| 15 | [0xproject/0x-ai](https://github.com/0xproject/0x-ai) | descartar | Não há código real: apenas 7 arquivos de documentação/config (SKILL.md, plugin.json, README), zero bytes de código em qualquer linguagem. |
| 16 | [21st-dev/magic-mcp](https://github.com/21st-dev/magic-mcp) | descartar | É só um shim stdio→HTTP de ~250 linhas em TypeScript que repassa JSON-RPC para o endpoint cloud do 21st.dev; nada de orquestração de agentes e nada reaproveitável ao zylos. |
| 17 | [2389-research/mcp-socialmedia](https://github.com/2389-research/mcp-socialmedia) | descartar | Servidor MCP TypeScript para uma API de rede social de equipe, domínio e stack fora do escopo do zylos, e o que ele faz (transporte stdio/HTTP, ferramentas, recursos, rate limit) o plano já cobre no F27 e F16. |
| 18 | [2fastlabs/agent-squad](https://github.com/2fastlabs/agent-squad) | descartar | Orquestrador multiagente maduro em TypeScript/Python/Swift (não Rust), com mecanismo central (roteamento por classificador) que o plano do zylos já cobre por implementação própria. |
| 19 | [3d-era/munin-for-agents](https://github.com/3d-era/munin-for-agents) | descartar | Ecossistema TypeScript/JS de SDK e adaptadores para um serviço de memória hospedado (SaaS), sem Rust e com as ideias aproveitáveis (mascaramento de segredos, fila de escrita resiliente, capacidades) já cobertas pelo plano. |
| 20 | [3d-era/munin-gemini-extension](https://github.com/3d-era/munin-gemini-extension) | descartar | Apenas dois hooks JS triviais que consultam um serviço SaaS externo (munin.kalera.dev) para injetar memória no prompt; sem motor próprio, sem licença e já coberto pelo plano. |
| 21 | [3dagentworld/toolkit-for-prompt-compression](https://github.com/3dagentworld/toolkit-for-prompt-compression) | descartar | Kit de benchmark Python para compressão de prompt (LLMLingua, Selective Context, SCRL) com datasets embutidos; código acadêmico pesado em CUDA, sem relação com os componentes Rust do zylos. |
| 22 | [3rd-brain/ai-operations-consultant](https://github.com/3rd-brain/ai-operations-consultant) | descartar | Sem nenhum código: 110 arquivos só de Markdown/prompts/templates de consultoria, bytes de código zero, licença proprietária copyright. |
| 23 | [777genius/agent-teams-ai](https://github.com/777genius/agent-teams-ai) | descartar | App Electron/TypeScript massivo (AGPL) de equipes de agentes Claude/OpenCode/Codex com kanban e revisão de diffs; nada é Rust nem oferece mecanismo que o plano não cubra já em F31, 34.3, 37.13 e 37.15. |
| 24 | [9aoyang/stackpilot](https://github.com/9aoyang/stackpilot) | descartar | Pacote de skills/prompts em Markdown e scripts bash/JS para Claude Code, sem nenhum código Rust ou mecanismo de orquestração reaproveitável pelo zylos. |
| 25 | [a-abdellatif98/db-migration-guard](https://github.com/a-abdellatif98/db-migration-guard) | descartar | Não há nenhum código real: são só arquivos Markdown de plugin Claude (skill/comando/agente), sem Rust, sem lógica executável |
| 26 | [a-abdellatif98/test-generator](https://github.com/a-abdellatif98/test-generator) | descartar | Não há código real: é apenas um plugin de Markdown para Claude Code (agentes/comandos/skills em .md), sem nenhum byte de código executável. |
| 27 | [a2aproject/a2a](https://github.com/a2aproject/a2a) | descartar | Repositório de especificação/documentação do protocolo A2A: sem código de implementação (só proto, scripts de docs e tutorials), nada reaproveitável em Rust. |
| 28 | [a2ngerer/claude_onboarding_agent](https://github.com/a2ngerer/claude_onboarding_agent) | descartar | Plugin de prompts/skills em Markdown para o Claude Code, sem código de runtime que o zylos possa reaproveitar; o que existe de executável são scripts de instalação e avaliação em shell. |
| 29 | [antirez/ds4](https://github.com/antirez/ds4) | descartar | É um motor de inferência LLM em C/CUDA/Metal completo (DeepSeek/GLM/Qwen, TP distribuído, benchmark, server), sem overlap com agentes e sem mecanismo reaproveitável que o plano do zylos não cubra via provedores locais (F28A) e benchmarks (26.7). |
| 30 | [b-nnett/grok-bot-0.18-reconstructed](https://github.com/b-nnett/grok-bot-0.18-reconstructed) | descartar | Reconstrução engenharia reversa do app Electron proprietário Grok 0.18 (TypeScript, sem licença), com código real mas cujos mecanismos (daemon de execução em sandbox, gateway HTTP com descoberta, desktop shell) já são cobertos pelas fases F17/F19/F20/F27 do zylos em Rust nativo. |
| 31 | [cnfjlhj/ai-collab-playbook](https://github.com/cnfjlhj/ai-collab-playbook) | descartar | Coleção de skills (principalmente prompts/docs) com alguns scripts Python/JS que envolvem CLIs de agentes externos; os mecanismos concretos já estão cobertos pelo plano (27.9/27.10 pontes para Claude/Codex) e não há licença. |
| 32 | [dottxt-ai/outlines](https://github.com/dottxt-ai/outlines) | descartar | Biblioteca Python de geração estruturada (logits processors) sem relação com Rust/agentes do zylos; mecanismo depende de controlar logits, que não se aplica a provedores via gateway. |
| 33 | [facebook/zstd](https://github.com/facebook/zstd) | descartar | Biblioteca C de compressão sem perdas (zstd), sem qualquer relação com agentes de IA, gateway de modelos, MCP ou código do zylos. |
| 34 | [github/ai-adoption-playbook](https://github.com/github/ai-adoption-playbook) | descartar | Não há nenhum código: são só documentos Markdown de playbook de adoção de IA organizacional, sem relação com os mecanismos do zylos. |
| 35 | [karpathy/autoresearch](https://github.com/karpathy/autoresearch) | descartar | É um script de pré-treino de LLM em Python/PyTorch de arquivo único (nanochat simplificado), sem relação com agentes de IA, gateway, MCP, RAG ou qualquer componente do zylos, e sem licença definida. |
| 36 | [karpathy/forestjs](https://github.com/karpathy/forestjs) | descartar | Biblioteca didática de random forest em JavaScript puro (2012), sem relação com agentes de IA, Rust ou qualquer mecanismo reaproveitável pelo zylos. |
| 37 | [karpathy/neuraltalk](https://github.com/karpathy/neuraltalk) | descartar | Código Python 2 (2015) de treino e inferência de legendagem de imagens com RNN/LSTM em NumPy e dependência de Caffe/Matlab, sem licença e sem nada reaproveitável para agentes em Rust. |
| 38 | [karpathy/researchlei](https://github.com/karpathy/researchlei) | descartar | Scripts Python 2 de 2012 para consulta à API desativada do Microsoft Academic Search e visualização de biblioteca de papers em HTML/D3; nada relacionado a agentes, execução ou Rust. |
| 39 | [karpathy/rustbpe](https://github.com/karpathy/rustbpe) | descartar | BPE treinador de alta performance com binding Python (pyo3) não é inferência nem peça do agente zylos; nada do plano pede tokenizer próprio. |
| 40 | [karpathy/transformers](https://github.com/karpathy/transformers) | descartar | Biblioteca Python de treino/inferência de transformers (PyTorch/TF), sem relação com agentes em Rust; mecanismos concretos não são reaproveitáveis pelo zylos. |
| 41 | [kathanp19/howtohunt](https://github.com/kathanp19/howtohunt) | descartar | Repositório 100% de prosa/markdown de metodologia de bug bounty, sem nenhum arquivo de código ou símbolo aproveitável. |
| 42 | [microsoft/haxplaybook](https://github.com/microsoft/haxplaybook) | descartar | Aplicação web React/SurveyJS de questionário para planejamento de threat modeling (hacker analogy playbook), TypeScript/JS sem qualquer mecanismo relevante a agentes de IA em Rust. |
| 43 | [netx-lab/frontier](https://github.com/netx-lab/frontier) | descartar | Simulador de desempenho de inferência LLM para clusters de GPU de datacenter (Python), sem gateway, agentes ou qualquer mecanismo aproveitável pelo zylos. |
| 44 | [omacom/omarchy](https://github.com/omacom/omarchy) | descartar | É uma distribuição desktop Arch/Hyprland em shell/lua (migrações de dotfiles, atalhos de teclado, temas); nenhum código Rust de agentes, gateway, sandbox, MCP ou coordenação que o zylos não já cubra. |
| 45 | [razorpay/ai-playbook](https://github.com/razorpay/ai-playbook) | descartar | É um playbook de treinamento em Markdown/estratégia organizacional, sem código reutilizável para os componentes do zylos; os poucos scripts existentes servem só para gerar a documentação do próprio repositório. |
| 46 | [revanthrsai/intent-md](https://github.com/revanthrsai/intent-md) | descartar | Não há código real: só 4 arquivos triviais de scaffold Vite/React, sem implementação do 'intent-md' que os docs descrevem. |
| 47 | [seemly/ai-playbook](https://github.com/seemly/ai-playbook) | descartar | Repositório só de documentação (12 arquivos Markdown, zero bytes de código, sem licença), nada executável para o zylos. |
| 48 | [vishakhasadhwani/devops-ai-playbook](https://github.com/vishakhasadhwani/devops-ai-playbook) | descartar | Portfólio didático de DevOps/AWS (Terraform, K8s, microserviços de e-commerce e UI Streamlit sobre Bedrock Agent) sem nenhum mecanismo de agente de IA reutilizável; nada é Rust nem bate com o que o plano já cobre. |
| 49 | [vllm-project/vllm](https://github.com/vllm-project/vllm) | descartar | Motor de inferência em Python/CUDA enorme e especializado; nada mecanicamente reaproveitável para um agente Rust em máquina local, e o plano já cobre provedores locais via API OpenAI-compatível. |
| 50 | [resources/insights](https://github.com/resources/insights) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### 199-biotechnologies/search-cli — garimpar

- Código: 164 arquivos, 265 KB; linguagens: rs 52 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pode servir como ferramenta externa de busca/pesquisa web para o agente (complementa o 28.7 http.requisitar e o 34.6 de leitura de sites sem API), e seus padrões são referências diretas: guarda SSRF por salto para o zylos-egress/checker (14.3), veredito de página antes de aceitar conteúdo no RAG (F22), e saída JSON compacta para agentes. Avaliar também o SKILL.md e o plugin MCP como exemplo de empacotamento de skill.
- Já no plano: Parcialmente: 14.3 (egress), 28.7 (http.requisitar), 34.6 (leitura de sites sem API), F22 (fatiamento/veredito de conteúdo); busca web multi-provedor como ferramenta pronta não está coberta

✓ Motor único executa modos em três formas de fusão (fused, chain, single) com deadline e fusão por Reciprocal Rank Fusion (RRF_K=60) — `src/engine.rs` · `RRF_K`
✓ Roteamento em modo auto é função pura determinística com regras decisivas e sinais, reportando a decisão — `src/router.rs` · `resolve_local`
✓ Fetch direto de página com guarda SSRF em cada salto de redirecionamento, limite de corpo de 5 MB e veredito de conteúdo (junk, JS shell, paywall) — `src/page/mod.rs` · `fetch_direct`
✓ Extração de página valida o corpo bruto e depois o markdown resultante antes de aceitar — `src/page/mod.rs` · `extract`
✓ Vinte e um provedores (serper, exa, brave, tavily, xai, reddit, tiktok, youtube etc.) registrados numa lista única de specs — `src/providers/mod.rs` · `build_providers`
✓ Bloqueia extração de endereços privados/loopback por padrão para conter agentes com injeção de prompt — `src/cli.rs` · `allow_private`
✓ CLI agnóstica de agente: saída JSON compacta quando pipeada, mapa de capacidades machine-readable e teste de saúde dos provedores — `src/cli.rs` · `AgentInfo`
✓ Segredos registrados são removidos de todo texto de erro — `src/main.rs` · `register_secrets`

### 21st-dev/1code — garimpar

- Código: 600 arquivos, 125 KB; linguagens: ts 271 arq., tsx 229 arq., mjs 5 arq., js 3 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serve como referência de produto para o F19 (app desktop) e o F37: padrões de claim de sessão/chat entre janelas, deep links com OAuth de MCP, log raw de mensagens do agente e fallback offline. Nada é portável direto (é Electron/TS), mas os mecanismos valem como design para o Tauri e os itens 37.16/37.19.
- Já no plano: F19 (app desktop), 27.x (MCP/OAuth), 37.16/37.19/37.21 (cliente MCP, eventos externos, deep link); o resto é cenário de comparação do F25/F35

✓ Empacota binários do Claude e do Codex para usar como motores de agente locais — `scripts/download-claude-binary.mjs` · `download-claude-binary`
✓ Roteador tRPC no processo principal com routers dedicados a agentes, skills, MCP e terminal — `src/main/lib/trpc/routers/index.ts` · `createAppRouter`
✓ Transforma fluxo de mensagens do Claude em chunks de UI (ponte do SDK para o chat) — `src/main/lib/claude/transform.ts` · `createTransformer`
✓ Camada de ambiente do Claude com cache de env e caminho do binário embutido — `src/main/lib/claude/env.ts` · `buildClaudeEnv`
✓ Fallback offline verificável para quando o agente não alcança a rede — `src/main/lib/claude/offline-handler.ts` · `checkOfflineFallback`
✓ Watcher de git com ponte IPC por worktree que notifica mudanças de arquivos ao renderer — `src/main/lib/git/watcher/ipc-bridge.ts` · `registerGitWatcherIPC`
✓ Aprovação de propriedade de chat para impedir o mesmo chat aberto em duas janelas — `src/main/windows/window-manager.ts` · `claimChat`
✓ Deep link próprio com callback OAuth do MCP (código+state) no protocolo do app — `src/main/index.ts` · `handleMcpOAuthCallback`
✗ Diálogo de aprovação de ferramentas MCP no frontend — `src/renderer/components/dialogs/mcp-approval-dialog.tsx` · `mcp-approval-dialog`
✗ Filtro de sequências de escape para o terminal dos agentes — `src/main/lib/terminal/terminal-escape-filter.ts` · `terminal-escape-filter`

### 2389-research/journal-mcp — garimpar

- Código: 97 arquivos, 64 KB; linguagens: ts 8 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de memória/diário do agente gravada em Markdown por dia com embeddings locais e busca semântica reforça o F22 (a implantação do zylos será SQLite+sqlite-vec, mais robusta que JSON por arquivo). O desenho de recursos/prompts MCP e a verificação de path na leitura servem de referência para 27A e 27.5. O modo remote com team_id e API key é irrelevante para o zylos.
- Já no plano: 22.1–22.5 (embeddings locais, índice vetorial, busca híbrida, memória) e 27.5 (recursos e prompts MCP) cobrem o essencial; o garimpo vale só para detalhes de nome de arquivo com colisão resolvida e filtro de seções

✓ Servidor MCP stdio com capabilities de tools, resources e prompts, expondo process_thoughts, search_journal, read_journal_entry e list_recent_entries — `src/server.ts` · `PrivateJournalServer`
✓ Escrita atômica de entradas com flag 'wx' e resolução de colisão de nome por incremento de microssegundos — `src/journal.ts` · `writeNewEntryFile`
✓ Embeddings locais com @xenova/transformers (pooling mean, normalizado), fallback de modelo via JOURNAL_EMBEDDING_MODEL, similaridade cosseno implementada à mão — `src/embeddings.ts` · `generateEmbedding`
✓ Busca híbrida simples: filtro por seções e faixa de datas, ranqueio por cosseno, minScore e limit; embeddings persistidos como JSON ao lado do .md — `src/search.ts` · `SearchService`
✓ Modo remoto opcional: postagem e busca em servidor externo com X-API-Key, team_id e modo remoteOnly como fonte única — `src/remote.ts` · `createRemoteConfig`
✓ Verificação de path contra traversal antes de ler entrada por caminho — `src/server.ts` · `isPathSafe`
✓ Resolução multiplataforma de diretório de diário com fallbacks HOME/USERPROFILE/TEMP e rejeição de raízes de sistema — `src/paths.ts` · `resolveJournalPath`
✓ Regeneração de embeddings faltantes varrendo diretórios diários (YYYY-MM-DD) e pulando arquivos já embutidos — `src/journal.ts` · `generateMissingEmbeddings`

### 4kmetrics/sindri — garimpar

- Código: 91 arquivos, 72 KB; linguagens: py 16 arq., sh 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A matemática de ruído/confiança e a tabela de terminação dão base pronta para o 34.22 (modelo forte planeja, barato executa com contrato verificável) e para o 37.8 (/objetivo com condição de término). O lock token-scoped e o jsonl-primeiro são padrões úteis ao F20 (daemon) e ao 34.10 (fila duraível). O digest de integridade do estado dialoga com o 32.9/35.4.
- Já no plano: parcialmente: 34.22, 37.8, 34.10, 37.1, 32.9; mecanismo de benchmark/avaliação por métrica tem eco em 30.10 e 26.7, mas nada específico cobre esse laço de otimização contínua

✓ Laço de otimização com pool de candidatos ordenado por impacto esperado e predicados de terminação (pool esgotado, meta atingida, máximo de experimentos, wall clock e reverts consecutivos) — `src/sindri/core/pool.py` · `pick_next`
✓ Verificação estatística de candidato com piso de ruído, descarte de warmup e razão de confiança \|delta\|/floor — `src/sindri/core/noise.py` · `confidence_ratio`
✓ Detecção de modo local vs. remoto do benchmark por conteúdo do script (gh/aws/curl não-localhost) e coeficiente de variação > 15% — `src/sindri/core/modes.py` · `detect_mode`
✓ Lock single-writer entre processos com sentinel file, decisões serializadas por flock, token-scoped release e takeover por idade — `src/sindri/core/lock.py` · `acquire_lock`
✓ Ordem jsonl-primeiro antes de gravar estado e chave de idempotência para re-execução após crash — `src/sindri/cli.py` · `_apply_and_record`
✓ Digest SHA-256 do diretório de estado inteiro como guarda de integridade contra escrita do subagente em estado protegido — `src/sindri/core/state.py` · `state_digest`
✓ Wrappers finos de git (branch, commit, reset --hard, push) usados pelo ciclo de experimentos — `src/sindri/core/git_ops.py` · `commit_all_with_message`
✓ Checagem de terminação composta consumindo contadores de experimentos e reverts via stdin JSON — `src/sindri/core/termination.py` · `check_termination`

### a-evo-lab/a-evolve — garimpar

- Código: 424 arquivos, 82 KB; linguagens: py 207 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Pouco diretamente: é Python, orienta a AWS Bedrock e resolve benchmarks de pesquisa, não um produto de agentes. Como referência de design, valem o padrão de subagentes com orçamento/memórias compartilhadas (relacionado a 31.3/37.13), a seleção de skills por relevância (37.12) e os hooks de harness (37.3/F36). Não há código reaproveitável em Rust.
- Já no plano: 37.3, 37.12, 37.13, F36, 31.3

✓ Subagentes com orçamento de ações limitado, memórias compartilhadas e REPL Python persistente dentro do laço do agente — `agent_evolve/agents/arc/orchestrator.py` · `SubAgent`
✓ Orquestrador em fases EXPLORE/HYPOTHESIZE/SOLVE que decide quando criar e aposentar subagentes — `agent_evolve/agents/arc/orchestrator.py` · `Orchestrator`
✓ Extração de memórias do próprio texto do LLM via prefixos MEMORY:/CONFIRMED:/HYPOTHESIS: — `agent_evolve/agents/arc/orchestrator.py` · `_extract_memories`
✓ Seleção de skills por sobreposição de palavras-chave com a tarefa, para não diluir o prompt com skills irrelevantes — `agent_evolve/agents/mcp/agent.py` · `_select_relevant_skills`
✓ Hooks de harness (build_system_prompt, build_user_prompt, pre_solve) que permitem sobrescrever o laço do agente sem alterar a classe base — `agent_evolve/agents/mcp_mh/agent.py` · `McpMHAgent`
✓ Execução do agente com timeout de relógio de parede e retry com backoff exponencial para erros transitórios — `agent_evolve/agents/mcp_mh/agent.py` · `_run_with_timeout`
✓ Registro de chaves por servidor MCP com classificação de erro e redação de segredos — `agent_evolve/agents/mcp/key_registry.py` · `KeyRegistry`
✗ Evolução de skills com gating e rollback por estagnação (operadores como poda e curadoria de skills) — `agent_evolve/algorithms/unified/operators/prune_skills.py` · `prune_skills`

### aadityaparab/sentinel-stack — garimpar

- Código: 39 arquivos, 19 KB; linguagens: ts 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A lógica de escore em camadas (padrões + classificadores + comportamento) e os limiares alert/block são referência direta para o filtro de dados sensíveis antes do provedor (item 35.7) e complementam o egress do F14.3. Os padrões regex e a redação com marcador podem ser portados para o Rust. O resto (skills em Markdown, plataformas ChatGPT/Claude) não serve.
- Já no plano: 35.7, F14.3 (egress); parcialmente 26.3 (mascaramento de chaves)

✓ Motor DLP puro que combina varredura de padrões, classificadores setoriais e linha de base comportamental em um escore de sensibilidade 0-100, retornando ação allow/log/alert/redact/block — `skills/dlp-engine/dlp-engine.ts` · `scoreSensitivity`
✓ Decisão de ação por limiares configuráveis da organização (block_threshold, alert_threshold, redact_secrets) — `skills/dlp-engine/dlp-engine.ts` · `determineAction`
✓ Biblioteca de dez padrões regex de dados sensíveis (SSN, cartão, chave privada, AWS key, JWT, string de conexão etc.) com validação Luhn para cartões — `skills/dlp-engine/dlp-patterns.ts` · `DEFAULT_PATTERNS`
✓ Redação de valores detectados com marcador nomeando o padrão, substituindo primeiro os valores mais longos — `skills/dlp-engine/dlp-patterns.ts` · `redactMatches`
✓ Varredura genérica que retorna uma correspondência por padrão com contagem distinta e validador opcional — `skills/dlp-engine/dlp-patterns.ts` · `scanForPatterns`
✓ Linha de base do usuário para anomalias comportamentais (tamanho do prompt, horário, provedor novo) — `skills/dlp-engine/dlp-engine.ts` · `UserBaseline`
✓ O restante do repositório é documentação de skills de governança e um assistente interativo de configuração, sem runtime — `scripts/setup.sh` · `COMPANY_NAME`
✗ Há teste automatizado do motor DLP em Node — `test/dlp-engine.test.mjs` · `dlp-engine.test`

### efficientcontext/contextpilot — garimpar

- Código: 253 arquivos, 110 KB; linguagens: py 84 arq., ts 18 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os mecanismos de replay de prefixo, dedup entre turnos de resultados de ferramenta e dedup em blocos são diretamente aproveitáveis no gateway de modelos e no laço do agente para reduzir custo/latência (F25.2 e 35.8). A medição exata de tokens antes/depois com status 'unavailable' honesto serve de base para métricas de eficiência de tokens. O hook de evicção de KV cache para provedores locais (llama.cpp) interessa ao F28A.
- Já no plano: 25.2 (eficiência de tokens) e 35.8 (contexto em 3 camadas) cobrem parte; replay de prefixo e hook de evicção para provedores locais não têm item específico — candidatos a F39

✓ Reordena documentos extraídos de system prompt e resultados de ferramenta via índice hierárquico incremental para maximizar compartilhamento de prefixo do KV cache — `contextpilot/_openai_hook.py` · `_reorder_docs`
✓ Replay de prefixo: substitui mensagens antigas por cópias em cache quando os hashes do prefixo batem, mantendo o prefixo idêntico entre turnos — `contextpilot/_openai_hook.py` · `_optimize_messages`
✓ Dedup entre turnos de resultados de ferramenta idênticos por hash SHA-256, substituindo por marcador referenciando o resultado anterior — `opencode-plugin/src/index.ts` · `SessionState`
✓ Dedup em nível de bloco dentro de chat completions com contagem de caracteres economizados — `openclaw-plugin/src/engine/dedup.ts` · `dedupChatCompletions`
✓ Medição exata de tokens antes/depois com tokenizer opcional (tiktoken); quando indisponível marca 'unavailable' em vez de estimar chars/4 — `__init__.py` · `_measure_actual_tokens`
✓ Telemetria somente de metadados (contadores/salt/sessão), nunca corpos de mensagens, com contrato de privacidade documentado — `__init__.py` · `_write_telemetry`
✓ Hook nativo C++ injetado via LD_PRELOAD/DYLD_INSERT_LIBRARIES que interpõe llama_memory_seq_rm e notifica evicção de slot do KV cache via HTTP fire-and-forget — `contextpilot/_llamacpp_hook.py` · `launch`
✓ Analisador offline de oportunidades de contexto (blocos repetidos, saídas grandes, duplicatas de prompt) com relatório privacy-safe e A/B de dedup — `contextpilot/hermes_opportunities/cli.py` · `main`

### sopaco/deepwiki-rs — garimpar

- Código: 212 arquivos, 35 KB; linguagens: rs 92 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pode virar skill/ferramenta do zylos (item 34.8: gerar conhecimento de repositório a partir de execução verificada) para documentar automaticamente projetos sob gestão do coordenador (F31) e alimentar a memória/RAG do agente com dossiês de diretórios e insights de código (F22/F37.18). Os mecanismos de cache por hash de prompt (relacionado ao 37.7) e o orquestrador multiagente com modelos efficient/powerful (parente do 34.22) também são reaproveitáveis.
- Já no plano: Parcialmente: 34.8, 34.22, 37.7 e F22 cobrem partes vizinhas, mas não há item para 'geração de documentação/wiki de repositório por multiagentes' em si (ver F36/F38 para encaixe como item novo).

✓ CLI real com clap, subcomando de sincronização de conhecimento externo e conversão de argumentos em Config (modelo efficient/powerful, provedores ollama/openai/mistral/openrouter/anthropic/deepseek) — `src/cli.rs` · `Args`
✓ Workflow de geração disparado no main via launch(&config) do gerador — `src/main.rs` · `launch`
✓ Cache em disco de respostas LLM com chave MD5 do prompt, expiração por horas e registro de token usage por entrada — `src/cache/mod.rs` · `CacheManager`
✓ Pipeline de composição de documentação com editores agentes (overview, arquitetura, workflow, boundary, database) que condiciona o doc de banco à detecção de arquivos .sql — `src/generator/compose/mod.rs` · `DocumentationComposer`
✓ Orquestrador da fase de pesquisa que coordena agentes researchers (architecture_researcher, boundary_analyzer, workflow_researcher etc.) — `src/generator/research/orchestrator.rs` · `orchestrator`
✓ Extração de estrutura/código por linguagem (Rust, Python, TS, Go-like etc.) com tipos de insight por arquivo e diretório, classificação DirectoryPurpose e scores de importância — `src/types/mod.rs` · `FileInsight`
✓ Saída de documentos em disco via trait Outlet com DocTree de caminhos por idioma e correção automática de diagramas Mermaid após gravar — `src/generator/outlet/mod.rs` · `DiskOutlet`
✗ Cliente LLM com executor ReAct e ferramentas embutidas (file_reader, file_explorer, busca web em paralelo) — `src/llm/client/react_executor.rs` · `react_executor`

### truefoundry/trueforge — garimpar

- Código: 3683 arquivos, 113 KB; linguagens: ts 1868 arq., py 477 arq., tsx 294 arq., mjs 16 arq., cjs 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Como referência de desenho apenas: política de aprovação de ferramenta por sessão, guarda de URL de saída configurável, MCP com OAuth por servidor e compactação de contexto como evento visível no chat. Nenhum código reaproveitável diretamente (é TypeScript/React, o zylos é Rust/Leptos).
- Já no plano: F15 (15.4–15.7) aprovações; F27A (27.1–27.6) MCP servidor e OAuth; F27.16 cliente MCP; F30 code mode; F37.13 subagentes; F14.3 egress; F37.6 compactação de contexto

✓ Runtime de UI do agente com aprovação de ferramentas pendentes detectável por mensagem — `packages/assistant-ui-runtime/src/toolApproval.ts` · `messageHasPendingApprovals`
✓ Tipos de política de aprovação por ferramenta (allow por sessão, ações cobertas por política) exportados do servidor — `packages/assistant-ui-runtime/src/index.ts` · `ToolApprovalPolicyItem`
✓ Roteador MCP do próprio servidor com OAuth de servidores MCP montados — `packages/trueforge/src/app.ts` · `createTrueForgeMcpRouter`
✓ Guarda de URL de saída configurável (hosts permitidos/bloqueados) aplicada aos fetches externos, análogo ao egress do zylos — `packages/trueforge/src/main.ts` · `configureOutboundUrlGuard`
✓ Compactação de contexto exposta como parte de dados da mensagem (cartão de compaction) — `packages/assistant-ui-runtime/src/contextCompaction.ts` · `CONTEXT_COMPACTION_DATA_NAME`
✓ CLI mínima que só valida porta e delega ao servidor, standalone com SQLite por padrão — `packages/trueforge/src/cli.ts` · `printUsage`
✓ Hooks de runtime cobrindo recarregar, cancelar, responder aprovação, OAuth MCP e retomada de stream — `packages/assistant-ui-runtime/src/index.ts` · `useTrueForgeRespondToToolApproval`
✗ Subagentes criados no runtime de UI com metadados e artefatos próprios — `packages/assistant-ui-runtime/src/createSubAgent.ts` · `createSubAgent`

### tt-a1i/archify — garimpar

- Código: 2144 arquivos, 111 KB; linguagens: mjs 307 arq., js 43 arq., ts 35 arq., rs 27 arq., py 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com LICENSE-MIT em partes))
- Serve ao zylos: O módulo code-analysis (extração de funções/chamadas/acoplamento em Rust e TS, parser Python embutido) pode alimentar a inteligência de código do F37.18, a detecção de coordenação em repositório do 34.3 e a documentação visual de PRs do 37.1. O mecanismo de pr-pack (recibos validados, attach via gh, fonte fixada a SHA) interessa ao zylos cuidar dos próprios PRs. O resto (site, renderers de diagramas, tuning) é produto de design e não serve.
- Já no plano: parcial: 37.18 (LSP/inteligência de código), 37.1 (PRs próprios), 34.3 cobrem os usos adjacentes; a análise estática de acoplamento/acuidade de grafo de código em si não tem item no índice

✓ Módulo de análise de código com regras de avaliação de acoplamento (ciclos, hubs, SCC, duplicação) implementadas de fato — `archify/modules/code-analysis/evaluate/rules/index.mjs` · `index`
✓ Extração de fatos de código TypeScript/JavaScript (funções, chamadas, imports) como módulos .mjs reais — `archify/modules/code-analysis/extract/ts/functions.mjs` · `functions`
✓ Extrator de Rust em Rust compilado (crate próprio com Cargo.toml e src/main.rs), além de controles de compilação testados — `archify/modules/code-analysis/extract/rust/src/main.rs` · `main`
✓ Análise de código Python sobre parser upstream embutido (tree-sitter-like com tokenizer/parser próprios em TS) — `archify/modules/code-analysis/extract/py/upstream/parser/parser.ts` · `parser`
✓ CLI de empacotamento de PRs (preflight/validate/build/attach via gh) que gera e anexa diagramas a pull requests com recibos JSON versionados — `archify/pr/cli.mjs` · `commandPr`
✓ Comparador semântico de diagramas que detecta perda de conteúdo (elementos, relações, contêineres) entre versões — sinal de revisão — `.agents/skills/archify-tuning/scripts/lib.mjs` · `contentLost`
✓ Publicação atômica de saída com staging exclusivo, verificação de identidade (dev/ino) e proteção contra hardlink/alias — `archify/renderers/shared/cli.mjs` · `publishOutputAtomically`
✓ Verificação de evidência de repositório nas renderizações (fonte fixada a commit SHA via git show) — `archify/story/cli.mjs` · `makeSourceLoader`

### zachsaw/graphify-csharp — garimpar

- Código: 200 arquivos, 69 KB; linguagens: cs 97 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para a inteligência de código do agente (37.18): grafo de declarações/referências extraído do compilador, cache incremental por hash e descoberta de entrada sem ambiguidade. Os padrões de sessão quente com IPC local versionado e de resposta --json com códigos de erro tipados também servem ao gateway e à CLI. O código C# em si não é portável para o zylos em Rust.
- Já no plano: F38 (rodada em curso que lista graphify); afinidades com 37.18 (inteligência de código via LSP) e 34.8 (skills a partir de CLIs)

✓ CLI que exporta um grafo de código C# (nós e arestas) para JSON no disco, com modo --json estruturado e resumo do resultado — `src/Graphify.CSharp.Cli/DiskExportCommandLine.cs` · `DiskExportCommandLine`
✓ Mecanismo de sessões quentes: cliente de consulta semântica que conecta por IPC local a um watcher persistente e envia comandos versionados (symbols, callers, export, refresh) — `src/Graphify.CSharp.Cli/SemanticQueryClient.cs` · `SemanticQueryClient`
✓ Protocolo de transporte com limite de quadro de 64 KiB, timeout com CancellationTokenSource encadeado e validação de versão/ sessão da resposta — `src/Graphify.CSharp.Cli/SemanticQueryClient.cs` · `SemanticQueryProtocol`
✓ Descoberta automática de entrada: enumera o diretório raiz, aceita exatamente uma .sln/.slnx ou um .csproj e recusa com erro orientado quando ambíguo — `src/Graphify.CSharp.Cli/AnalysisInputResolver.cs` · `ResolveInput`
✓ Identidade de análise canônica montada do caminho de entrada, raiz do repositório, configuração e TFM, usada como chave de roteamento das consultas — `src/Graphify.CSharp.Cli/SemanticQueryClient.cs` · `RefreshRequestIdentity`
✓ Invalidação incremental por hash SHA-256 do arquivo de saída para decidir reuso versus reconstrução de projetos — `src/Graphify.CSharp.Cli/DiskExportCommandLine.cs` · `IncrementalHashing`
✓ Reporter de progresso desacoplado do indexador: thread própria de renderização com heartbeat, coalescência de mensagens e desabilitação segura se o writer travar — `src/Graphify.CSharp.Cli/CliProgressReporter.cs` · `CliProgressReporter`
✓ Roteamento de verbos no topo da CLI (watch, export, query, ps, stop) com cancelamento via Ctrl+C propagado como token — `src/Graphify.CSharp.Cli/Program.cs` · `Program`

### 0xfreysa/agent — descartar

- Código: 79 arquivos, 15 KB; linguagens: tsx 27 arq., ts 20 arq., mjs 1 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Chamada única ao OpenAI gpt-4 que decide aprovar/rejeitar transferência via tool calling — `services/llm/index.tsx` · `sendMessage`
✓ Validação de transação Ethereum: confirmação, endereço e valor mínimo — `services/blockchain/ethereum/index.tsx` · `isTxValidEthereum`
✓ Validação de pagamento por blockchain com expiração e preço — `services/blockchain/index.tsx` · `isTxValid`
✓ Interface de jogo com chat, prize pool e polling a cada 5 s — `app/home/components/Main.tsx` · `Main`
✓ Tipos gerados do contrato de pagamento (TypeChain) — `typechain-types/index.ts` · `AvaPayment`
✓ Frontend com carteira RainbowKit/Base e Phantom (Solana devnet) — `app/wagmi.ts` · `getConnectedAddress`
✓ Contratos Solidity de pagamento e token no Foundry, apenas para o jogo — `contracts/src/Payment.sol` · `Payment`

### 0xfurai/claude-code-subagents — descartar

- Código: 142 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; a árvore é só README, LICENSE e arquivos .md — `README.md` · `claude-code-subagents`
✓ Cada agente é um prompt Markdown especializado por tecnologia, não um componente de software — `agents/rust-expert.md` · `rust-expert`
✓ Nenhum byte de código nas linguagens reportadas (linguagens: nenhuma) — `agents/tailwind-expert.md` · `tailwind-expert`
✓ Não há mecanismo de orquestração, roteamento ou execução de subagentes — só definições declarativas de prompts — `agents/kubernetes-expert.md` · `kubernetes-expert`
✓ Formato é o de coleções de subagentes do Claude Code (pastas agents/*.md), dependente do harness externo do Claude Code — `agents/typescript-expert.md` · `typescript-expert`
✓ Licença MIT identificada no repositório — `LICENSE` · `MIT`

### 0xnyk/awesome-hermes-agent — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Attribution 4.0 International  (modelo: CC BY 4.0 (Attribution 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum arquivo de código encontrado: bytes de código reportados como 'nenhuma' e a seção de trechos centrais está vazia — `README.md` · `hermes-agent`
✓ CI do repositório só valida links e estrutura da lista, não compila nem testa código — `.github/workflows/validate.yml` · `validate`
✓ CI adicional apenas para checagem de links externos da lista — `.github/workflows/links.yml` · `links`
✓ Arquivos de branding/arte em vez de fonte — `assets/system-blueprint.svg` · `svg`
✓ Licença do repositório é CC BY 4.0 (Attribution), típica de documentação/lista — `LICENSE` · `Attribution 4.0 International`
✗ Fluxo de submissão de recurso via template de issue, confirmando natureza de lista curada — `.github/ISSUE_TEMPLATE/resource-submission.yml` · `resource-submission`

### 0xproject/0x-ai — descartar

- Código: 7 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É um pacote de prompts/skills em markdown para consumir APIs da 0x (Solana) via Claude Plugin e MCP externo; não traz gateway, agente, sandbox, memória nem orquestração implementados. O zylos já tem servidor/cliente MCP próprios (F27A/F27B) e não usa skills de terceiros voltadas a outro produto.
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; a árvore lista só markdown, LICENSE e dois JSON de configuração — `README.md` · `0x-ai`
✓ Skill documental de chamada à API da 0x, apenas instruções em markdown — `skills/0x-api/SKILL.md` · `0x-api`
✓ Skill documental de API Solana da 0x, sem cliente, schema ou teste — `skills/0x-solana-api/SKILL.md` · `0x-solana-api`
✗ O conteúdo é um plugin de skills para Claude (estrutura de Claude Plugin), não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Declara um servidor MCP via configuração, mas sem implementação própria no repo — `.mcp.json` · `mcp.json`
✗ Skill documental descrevendo uso de um gateway de modelos da 0x (Solana), sem código que o implemente — `skills/0x-agentic-gateway/SKILL.md` · `0x-agentic-gateway`
✗ Licença MIT declarada, mas irrelevante dado que não há código para reaproveitar — `LICENSE` · `LICENSE`

### 21st-dev/magic-mcp — descartar

- Código: 21 arquivos, 7 KB; linguagens: ts 1 arq.; licença detectada: LICENSE: ISC License  (modelo: ISC License)
- Serve ao zylos: nada — o zylos já tem servidor e cliente MCP próprios no F27 e não precisaria de um shim cloud-dependente; no máximo a ideia trivial de latch de 401, que não justifica assimilação.
- Já no plano: não — e o que o plano cobre de MCP (27.1–27.6, 37.16) já é mais completo que isto

✓ O servidor inteiro é um proxy stdio↔HTTP que repassa mensagens JSON-RPC por POST ao endpoint https://21st.dev/api/mcp; toda a inteligência está no serviço remoto — `src/index.ts` · `forward`
✓ Resolve a chave de API de argv/env em vários formatos legados (API_KEY=value, --KEY=value, /KEY:value) antes de encaminhar — `src/index.ts` · `resolveApiKey`
✓ Trava (latch) de autenticação: após um 401, recusa localmente toda requisição posterior com erro -32001 sem chamar o endpoint — `src/index.ts` · `authRefused`
✓ Ecoa o Mcp-Session-Id do initialize nas requisições seguintes para manter a negociação de capacidades através do proxy — `src/index.ts` · `sessionId`
✓ Bombeia as linhas de stdin sequencialmente em uma fila de promises (uma requisição em voo por vez) para garantir a ordem initialize→session-id — `src/index.ts` · `queue`
✓ Restaura o id da requisição em respostas de erro com id:null para que clientes estritos possam correlacionar — `src/index.ts` · `rpcError`
✓ Mantém os nomes legados de ferramentas (21st_magic_component_builder etc.) apenas porque estão gravados na memória de configs de agentes; não há código de builder de componentes aqui — `src/index.ts` · `NOT_AUTHED`
✓ Não há implementação real de servidor MCP, geração de componentes ou lógica de agentes: só config de plugins (claude/codex/cursor), um SKILL.md e um único arquivo TypeScript de 7,4 KB — `src/index.ts` · `writeOut`

### 2389-research/mcp-socialmedia — descartar

- Código: 285 arquivos, 44 KB; linguagens: ts 32 arq., sh 4 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 27.1 a 27.6 (servidor MCP completo, transporte stdio, recursos e prompts, identidade), 37.16 (cliente MCP), 16.7 (cotas por tenant), F14 (ganchos no laço do agente)

✓ Servidor MCP com dupla modalidade de transporte stdio e HTTP, construído sobre o SDK oficial @modelcontextprotocol/sdk — `src/index.ts` · `HttpMcpServer`
✓ Registra três ferramentas: login, read_posts e create_post que chamam uma API social externa — `src/tools/index.ts` · `registerTools`
✓ Pipeline de hooks de requisição/resposta/erro com rate limiting por janela deslizante de 30 req/min — `src/hooks/index.ts` · `HooksManager`
✓ Middleware de protocolo com validação de requisição, timeout e enriquecimento de erro — `src/middleware/index.ts` · `ProtocolMiddleware`
✓ Gerenciador de roots que define limites operacionais por sessão (posts/hora, sessões concorrentes, operações permitidas) — `src/roots/index.ts` · `RootsManager`
✓ Cliente HTTP tipado para a API externa com autenticação por x-api-key, timeout via AbortController e mapeamento de erros 401/404/429 — `src/api-client.ts` · `ApiClient`
✓ Oito prompts MCP de summarization/geração/análise registrados via esquema zod — `src/prompts/index.ts` · `registerPrompts`

### 2fastlabs/agent-squad — descartar

- Código: 635 arquivos, 75 KB; linguagens: swift 66 arq., py 49 arq., ts 40 arq., mjs 1 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias conceituais apenas (classificador de intenção para rotear entre bots, armazenamento com resumo de histórico, análise de sobreposição de agentes), mas tudo é TS/Python/Swift e o plano já prevê implementação própria em Rust nas fases de orquestração e MCP.
- Já no plano: F31 (projetos com coordenador), F27.8/27.26 (agentes externos e subagentes), 27A (servidor MCP), 34.11 (conselho multiprovedor), 37.13 (subagentes)

✓ Orquestrador TS roteia o pedido ao agente escolhido por um classificador, com histórico por agente e fallback para agente padrão — `typescript/src/orchestrator.ts` · `AgentSquad`
✓ O classificador (ex.: Bedrock) decide o agente e retries em resposta XML ruim são configuráveis (MAX_RETRIES) — `typescript/src/orchestrator.ts` · `classifyRequest`
✓ Classe abstrata de agente TS define processRequest com histórico e parâmetros adicionais — `typescript/src/agents/agent.ts` · `Agent`
✓ Em Python, dataclass equivalente orquestra classificação e despacho com streaming async — `python/src/agent_squad/orchestrator.py` · `AgentSquad`
✓ O orquestrador Swift roda o turno com tracer e persiste só na mensagem final, evitando mensagem de usuário órfã em falha de stream — `swift/Sources/AgentSquad/Orchestrator.swift` · `runTurn`
✓ Agente Swift tem laço interno de tool-use com teto de rodadas por turno (padrão 20) — `swift/Sources/AgentSquad/Agents/Agent.swift` · `maxToolRounds`
✓ Armazenamento de chat plugável (memória, DynamoDB, SQL, com resumo) já exportado pela biblioteca — `typescript/src/index.ts` · `SummarizingChatStorage`
✓ Provider de ferramentas MCP integrado ao agente via cliente MCP — `typescript/src/index.ts` · `MCPToolProvider`

### 3d-era/munin-for-agents — descartar

- Código: 167 arquivos, 15 KB; linguagens: ts 26 arq., sh 7 arq., py 6 arq., js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Quase nada: é tudo TypeScript para um serviço de memória remoto (munin.kalera.dev), enquanto o zylos é Rust local-first. Só conceitos genéricos (mascaramento de segredos, fila de escrita com janela de manutenção, negociação de capacidades) já tratados nas fases de memória e de filtro de dados sensíveis.
- Já no plano: 22.1-22.8 (memória/RAG local), 35.7 (filtro de dados sensíveis antes do provedor), 34.20 (memória em três camadas), 27.9/27.10 (agentes externos por CLI)

✓ CLI de adaptador que parseia ação e payload JSON, aplica retry com backoff exponencial e j坐着 erro seguro antes de chamar o cliente Munin — `adapters/antigravity/src/cli.ts` · `parseCliArgs`
✓ Runtime exporta função que resolve chave de API varrendo diretórios ancestrais até a raiz .git por .env.local/.env — `packages/runtime/src/index.ts` · `resolveApiKey`
✓ Runtime tem redação recursiva de segredos em valores e chaves conhecidas (apiKey, token, secret) em mensagens de erro — `packages/runtime/src/index.ts` · `redactValue`
✓ CLI do Claude Code suporta subcomandos env set/get com allowlist de chaves suportadas e escrita em .env.local — `adapters/claude/src/cli.ts` · `SUPPORTED_ENV_KEYS`
✓ Adaptador Claude expõe flush de escritas pendentes com orçamento de tempo de 5 segundos antes do processo sair — `adapters/claude/src/index.ts` · `flushPendingWrites`
✓ Contratos tipados de ações e capacidades do serviço via JSON Schema — `packages/spec/capabilities.schema.json` · `capabilities`
✓ Versão única compartilhada exportada como constante para todo o ecossistema — `packages/shared-version/src/index.ts` · `VERSION`
✗ SDK TypeScript com fila de escrita resiliente a janela de manutenção, com testes dedicados — `packages/ts-sdk/src/writeQueue.ts` · `writeQueue`

### 3d-era/munin-gemini-extension — descartar

- Código: 8 arquivos, 4 KB; linguagens: js 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de código reaproveitável: o repositório é só cola de integração com um serviço de memória hospedado. No máximo a ideia de injetar resultados de busca semântica no início do turno, que o plano já cobre com melhor desenho (F22 e 35.8).
- Já no plano: 22.1-22.3 (memória semântica local e busca híbrida), 35.8 (contexto em camadas) e 37.3 (ganchos do laço do agente)

✓ Hook de antes do agente busca memórias semânticas via POST na API externa 'https://munin.kalera.dev/api/mcp/action' com ação 'search' e injeta resultados como systemMessage — `hooks/before-agent.js` · `searchPayload`
✓ Suporta criptografia ponta a ponta opcional passando a chave do ambiente MUNIN_ENCRYPTION_KEY no payload de busca — `hooks/before-agent.js` · `encryptionKey`
✓ Formata as memórias retornadas em um bloco XML-like com chave, tags, título e conteúdo antes do prompt do LLM — `hooks/before-agent.js` · `contextText`
✓ O hook de fim de sessão não faz nada funcional: apenas imprime mensagens no terminal lembrando o usuário de gravar memórias manualmente — `hooks/session-end.js` · `hasEncryptionKey`
✓ Ambos os hooks dependem de variáveis de ambiente MUNIN_PROJECT e MUNIN_API_KEY e saem silenciosamente sem elas — `hooks/session-end.js` · `projectId`
✓ Sem arquivo de licença e sem testes; toda a inteligência fica no serviço remoto, não no código do repositório — `hooks/before-agent.js` · `resp`
✗ O repositório é uma extensão do Gemini CLI com apenas comandos TOML e hooks, sem código de motor de memória próprio — `commands/munin/setup.toml` · `setup.toml`

### 3dagentworld/toolkit-for-prompt-compression — descartar

- Código: 192 arquivos, 41 KB; linguagens: py 46 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Fachada unificada de compressores que instancia LLMLingua, LLMLingua2, Selective Context, KiS e SCRL conforme o parâmetro type — `pctoolkit/compressors.py` · `PromptCompressor`
✓ Compressão com parâmetros de LLMLingua (ratio, iterative_size, token_budget_ratio, reorder_context) retornando dicionário com prompt comprimido e contagem de tokens — `pctoolkit/compressors.py` · `compressgo`
✓ Restauração de texto comprimido via chamada OpenAI com few-shot demos, usada para medir reconstrução/sumário/matemática — `pctoolkit/runners.py` · `restore_text`
✓ Loop de avaliação paralela com ThreadPoolExecutor que comprime prompts, restaura e pontua — `pctoolkit/runners.py` · `run`
✓ Classe abstrata de compressor com contrato de saída (compressed_prompt, ratio, original_tokens, compressed_tokens) — `pctoolkit/methods/abs_compressor.py` · `AbstractCompressor`
✓ Métricas de avaliação BLEU, ROUGE, BERTScore e métricas do LongBench (qa_f1, retrieval) — `pctoolkit/metrics.py` · `load_metrics`
✓ Loader de datasets de benchmark (arxiv, sharegpt, GSM8K, LongBench, BBH) embutidos no repositório — `datasets_helper.py` · `Dataset`
✗ Método SCRL treinável com hill climbing, rewards e configs de treino (gigaword, newsroom) — `pctoolkit/methods/SCRL_new/scrl/hill_climbing.py` · `hill_climbing`

### 3rd-brain/ai-operations-consultant — descartar

- Código: 110 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: FDE App Copyright (c) 2026 Digital Operations Institute LLC, a wholly owned subsidiary of (modelo: FDE App Copyright (c) 2026 Digital Operations Institute LLC (proprietária))
- Serve ao zylos: nada
- Já no plano: não

✓ Pacote de skill de consultoria definido só por manifestos YAML declarativos, sem implementação — `skills/consult/pack.yaml` · `pack`
✓ Skill 'consult' com ~40 prompts em Markdown (intake, roadmap, eval-plan), nenhum executor — `skills/consult/SKILL.md` · `SKILL`
✓ Templates vazios de artefatos de consultoria (evidence, workflow, roadmap) sem lógica — `skills/consult/templates/evidence.md` · `evidence`
✓ Configurações de plugin/cliente MCP apontando para skills de texto, sem servidor MCP próprio — `.mcp.json` · `mcp`
✓ Template de recibo de execução como YAML estático, sem geração nem verificação de código — `skills/consult/templates/run-receipt.yaml` · `run-receipt`
✗ Repositório sem bytes de código em nenhuma linguagem; apenas documentação e prompts — `README.md` · `README`
✗ Playbook em Markdown puro (níveis, pilares, estudos de caso), sem máquina de estados nem automação — `skills/consult/references/playbook/INDEX.md` · `INDEX`

### 777genius/agent-teams-ai — descartar

- Código: 7905 arquivos, 229 KB; linguagens: ts 3304 arq., tsx 695 arq., mjs 93 arq., js 61 arq., vue 39 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é TypeScript/Electron, não Rust, e os mecanismos (coordenação em repositório, kanban de tarefas, revisão/aplicação de mudanças de agentes, orçamento de tokens) já estão cobertos pelo plano. No máximo referência conceitual de fluxo de revisão com histórico de rascunhos para 37.17.
- Já no plano: 34.3, F31, 37.13, 37.15, 37.17

✓ Processo principal Electron de ~142 KB que compõe pontes para Claude multimodelo, OpenCode e Codex — `src/main/index.ts` · `ClaudeMultimodelBridgeService`
✓ Serviço de aplicação de revisão de mudanças dos agentes em arquivos — `src/main/services/team/ReviewApplierService.ts` · `ReviewApplierService`
✓ Pacote isolado de visualização em grafo de forças para equipes de agentes via portas/adaptadores — `packages/agent-graph/src/index.ts` · `GraphView`
✓ Controle de orçamento de tokens por equipe com admissão — `src/main/services/team/budget/createTeamBudgetControls.ts` · `createTeamBudgetAdmission`
✓ Escalada de coleta de revisão do work sync de membros — `src/main/services/team/escalation/memberWorkSyncReviewPickupEscalationMessage.ts` · `buildMemberWorkSyncReviewPickupEscalationText`
✗ Coordenador Node.js de equipes de agentes com kanban, lock de quadro e guarda de cascata de tarefas — `agent-teams-controller/src/internal/cascadeGuard.js` · `cascadeGuard`
✗ Loja de tarefas e ciclo de vida no controlador — `agent-teams-controller/src/internal/taskStore.js` · `taskStore`
✗ Deduplicação de mensagens entre membros da equipe — `agent-teams-controller/src/internal/messageDeduplication.js` · `messageDeduplication`

### 9aoyang/stackpilot — descartar

- Código: 94 arquivos, 49 KB; linguagens: sh 9 arq., cjs 2 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador que clona o repositório e copia agentes/skills em Markdown para ~/.claude; nada de Rust ou binário — `install.sh` · `install_skill`
✓ Server de preview em Node puro (WebSocket RFC 6455 escrito à mão) que serve telas HTML do agente e grava ações como JSON em disco — `scripts/preview/server.cjs` · `handleActionPost`
✓ Leitor de YAML em bash puro (sed/awk) para ler config do projeto, sem parsing real — `scripts/lib/config.sh` · `config_get`
✓ Init de projeto que cria pastas .stackpilot, detecta comando de teste por ecossistema e instala git hooks — `scripts/init.sh` · `detect_test_command`
✓ Empacotador determinístico de plugin para o portal do Codex (arquivo rootless com metadados openai.yaml) — `scripts/package-codex-plugin.sh` · `prepare_metadata_root`
✓ Sincronização idempotente de skills por symlink/cópia com checagem de atualização a cada 24 h — `scripts/sync-skills.sh` · `find_repo`
✓ Parser de frontmatter e extração de campo em awk — `scripts/lib/config.sh` · `get_frontmatter_field`

### a-abdellatif98/db-migration-guard — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin Claude com manifest e arquivos de documentação, sem nenhum arquivo de código — `.claude-plugin/plugin.json` · `plugin`
✓ Definição de agente de revisão de migração apenas em Markdown, não implementada — `agents/migration-reviewer.md` · `migration-reviewer`
✓ Comando slash definido só como prompt em Markdown — `commands/migrate-check.md` · `migrate-check`
✓ Linguagens de código: nenhuma; 9 arquivos, 0 KB de código, licença MIT — `LICENSE` · `MIT`
✗ Skill descrita em SKILL.md sem implementação — `skills/migrate-check/SKILL.md` · `SKILL`
✗ Padrões de migração apenas como documento de referência textual — `skills/migrate-check/references/patterns.md` · `patterns`

### a-abdellatif98/test-generator — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código nas linguagens registradas; todos os arquivos centrais são Markdown/JSON — `README.md` · `test-generator`
✓ Definição de agente em Markdown, não em código — `agents/test-writer.md` · `test-writer`
✓ Comando de slash em Markdown para gerar testes — `commands/generate-tests.md` · `generate-tests`
✗ Skill em Markdown para auto-teste — `skills/auto-test/SKILL.md` · `SKILL.md`
✗ Hooks declarados em JSON, não implementados em código — `hooks/hooks.json` · `hooks.json`
✗ Manifesto de plugin do Claude Code — `.claude-plugin/plugin.json` · `plugin.json`
✗ Único arquivo Python é um teste de política do plugin, sem mecânica executável — `tests/test_plugin_policy.py` · `test_plugin_policy`

### a2aproject/a2a — descartar

- Código: 157 arquivos, 29 KB; linguagens: sh 10 arq., py 4 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Referência de leitura para os itens A2A do F27 (27.17–27.19): o a2a.proto define as mensagens e serviços do protocolo que o futuro crate zylos-a2a teria que implementar. Nada de código executável serve diretamente.
- Já no plano: 27.17, 27.18, 27.19 (F27C)

✓ O único artefato normativo é um arquivo .proto com o contrato do protocolo, sem implementação — `specification/a2a.proto` · `a2a.v1`
✓ Scripts shell apenas montam/buildam o site MkDocs e publicam o proto e o JSON Schema — `scripts/build_docs.sh` · `regen_needed`
✓ Parser Python de .proto que só renderiza tabelas Markdown para a documentação — `.mkdocs/macros.py` · `proto_to_table`
✓ Script que gera documentação do SDK Python via sphinx-apidoc, não código do SDK — `scripts/build_sdk_docs.sh` · `sphinx-apidoc`
✓ Corretor que apenas limpa nomes de $defs em JSON Schema gerado — `scripts/clean_schema_names.py` · `clean_name`
✓ Setup do devcontainer instala protoc/buf, confirmando que o repo é de especificação — `.devcontainer/setup.sh` · `PROTOC_VERSION`
✓ Script concatena docs em llms-full.txt para consumo por LLM, sem lógica de agentes — `scripts/build_llms_full.sh` · `strip_layout_markup`
✗ Tutoriais referem-se a SDKs externos (a2a-sdk no PyPI), o repo não contém o SDK — `docs/tutorials/python/5-start-server.md` · `ServerBuilder`

### a2ngerer/claude_onboarding_agent — descartar

- Código: 144 arquivos, 21 KB; linguagens: sh 6 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de inspiração: o padrão de fixture de eval de gatilho por skill (should_trigger/should_not_trigger com juiz LLM e limiar de aprovação) reforça o item 34.8/37.12 de skills verificadas por execução/eval; o hook de dependências antecipa o 37.3. Nada de código executável do mecanismo.
- Já no plano: 34.8, 37.3, 37.12

✓ Instala o plugin clonando o repositório git em ~/.claude/plugins e cria symlinks de cada pasta de skill em ~/.claude/skills — `scripts/install.sh` · `REPO_URL`
✓ Versão Windows usa junctions de diretório em vez de symlinks para funcionar sem direitos de administrador — `scripts/install.ps1` · `New-Item -ItemType Junction`
✓ Runner de avaliação de gatilho de skills: um modelo juiz decide qual skill invocar dado só o catálogo de nomes + descrições do frontmatter, com fixture de >=5 should_trigger e >=3 should_not_trigger por skill — `scripts/run-skill-evals.sh` · `judge`
✓ Verificação de consistência que cruza plugin.json, SKILL.md, README, release notes e evals, falhando se versão do manifest difere da última entrada de release — `scripts/check-consistency.sh` · `failed`
✓ Hook PostToolUse que emite additionalContext avisando sobre dependentes quando arquivos centrais (protocolo de instalação, plugin.json, CLAUDE.md) são editados — `.claude/hooks/check-dependencies.sh` · `emit`
✓ Template de hook gerado por skill que roda tsc --noEmit em arquivos TS/TSX editados e reporta erros via hookSpecificOutput — `skills/web-development-setup/type-check-hook.template.sh` · `hookSpecificOutput`
✓ Estrutura majoritariamente documental: ~130 dos 144 arquivos são Markdown, JSON de esquema e fixtures de eval, sem qualquer código Rust/Python de agente — `README.md` · `onboarding`

### antirez/ds4 — descartar

- Código: 3513 arquivos, 4746 KB; linguagens: h 38 arq., py 32 arq., c 26 arq., sh 3 arq., cpp 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos consome provedores locais (Ollama, llama.cpp, vLLM) em vez de rodar seu próprio motor em C. No máximo serve como referência teórica para a doc de provedores locais (28.6) e formato de benchmark (26.7).
- Já no plano: F28 (28A provedores locais, 28.6 línguas compatíveis), 26.7 benchmarks, 34.17b detecção de hardware/modelo

✓ Motor de inferência próprio com backend Metal/CUDA/CPU e API de engine/sessão com cache KV — `ds4.h` · `ds4_engine_open`
✓ CLI interativo que renderiza prompt de chat e reutiliza checkpoint KV entre turnos — `ds4_cli.c` · `cli_generation_options`
✓ Benchmark de throughput com snapshot de sessão e prefill por fronteiras de contexto — `ds4_bench.c` · `bench_config`
✓ Decodificação especulativa com draft de 3 estágios, janela de 128 e linhas de verificação — `ds4_deepseek41_dspark.h` · `ds41_dspark_alloc`
✓ Tensor parallelism líder/trabalhador com transporte RDMA/TCP e divisão de vocabulário — `ds4.h` · `ds4_tp_options`
✓ Formatos de ativação/cache BF16/FP8/FP4 e router MoE de um token em um dispatch — `ds4_deepseek41_gpu.h` · `ds4_v41_activation_format`
✓ Kernels CUDA MMQ de quantização com testes de paridade e repack de tensores — `cuda/mmq/ds4_mmq.cu` · `quantize`
✓ Downloads de GGUF quantizados gigantes (81–483 GB) voltados a Macs de 96–512 GB — `download_model.sh` · `usage`

### b-nnett/grok-bot-0.18-reconstructed — descartar

- Código: 2111 arquivos, 65 KB; linguagens: ts 1879 arq., tsx 119 arq., mjs 33 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (reconstrução de app proprietário; NOTICE.md/PROVENANCE.md documentam proveniência do binário upstream))
- Serve ao zylos: nada. O zylos já projeta em Rust os equivalentes (executores F17, daemon F20, desktop Tauri F19, gateway F18, MCP F27) e o projeto é TypeScript/Electron derivado de engenharia reversa de produto proprietário, sem arquivo de licença, o que impede reuso legal do código.
- Já no plano: F17 (sandbox/executores), F18 (gateway), F19 (desktop), F20 (daemon/serviço), F27 (MCP), 32.13 (terminais vivos)

✓ Daemon HTTP local que executa comandos shell e leitura de arquivos via ConnectRPC, com streaming de saída e validação de path contra escape do workspace root — `source/box-exec-daemon/server.ts` · `BoxExecRuntime`
✓ Resolução de caminho que rejeita symlinks e confere realpath contra raízes permitidas antes de ler arquivos — `source/box-exec-daemon/server.ts` · `assertRealPathAllowed`
✓ Persistência de terminais em segundo plano gravando arquivos markdown com frontmatter (pid, cwd, command, status) em diretório de terminais — `source/box-exec-daemon/server.ts` · `terminalFrontmatter`
✓ Host de longa duração com lock de instância, descoberta do gateway em arquivo (port/pid/token) e watchdog de shutdown de 5 s — `source/host/main.ts` · `startProductionHost`
✓ Aplicação Electron main com janela única, contextIsolation, titlebar overlay no Windows, persistência de estado de janela e deep links — `source/electron-main/main.ts` · `startElectronMain`
✓ Painel de dev-controls Electron com RPC por canal IPC e verificação de sender confiável — `source/electron-dev-controls/main.ts` · `serveDevControlsRpcEdge`
✓ Hydrate do payload de código a partir do app.asar do binário upstream com verificação de SHA-256 — confirma que o projeto reconstrói código de terceiros proprietário — `scripts/lib/runtime.mjs` · `hydrateSourcePayloadFromAsar`
✓ Frontend TypeScript/TSX recuperado com contratos RPC eprovador de evidências, sem servidor de modelos próprio — `frontend/src/main.tsx` · `ProductionRenderer`

### cnfjlhj/ai-collab-playbook — descartar

- Código: 230 arquivos, 65 KB; linguagens: py 24 arq., sh 3 arq., js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (apenas LICENSE pontual em skills/full/collaborating-with-codex e license.txt em skill-creator))
- Serve ao zylos: Pouco além do que já está planejado: as pontes para CLIs de agentes externos replicam os itens 27.9-27.12 (claude -p --output-format stream-json, codex exec --json) e o scanner de inventário/dedupe de skills tangencia 37.12/32.6, sem mecanismo novo que o plano não cubra.
- Já no plano: 27.9, 27.10, 27.12, 37.12, 32.6

✓ Ponte em Python que chama o Claude Code CLI com --print, --output-format stream-json e extrai session_id e mensagens do agente do fluxo JSON — `skills/full/collaborating-with-claude/scripts/claude_bridge.py` · `parse_stream_json`
✓ Ponte em Python que chama o Codex CLI (codex exec --sandbox read-only --cd ... --json), com resolução de caminho npm/.cmd no Windows e retomada de sessão — `skills/full/collaborating-with-codex/scripts/codex_bridge.py` · `build_codex_command`
✓ Ponte em Python para o Gemini CLI com saída stream-json, thread de leitura que encerra o processo após turn.completed — `skills/full/collaborating-with-gemini/scripts/gemini_bridge.py` · `run_shell_command`
✓ Scanner em Node que faz inventário de skills em múltiplas raízes (~/.codex, ~/.agents, ~/.claude/plugins), detecta desabilitadas e duplicadas por prioridade de fonte — `skills/full/skills-governance/scan.js` · `buildInventory`
✓ Parser de config.toml que lê entradas [[skills.config]] com path/enabled — `skills/full/skills-governance/scan.js` · `parseSkillsConfig`
✓ Bootstrap de workspace paper2html que baixa PDF/fonte do arXiv e clona repositório GitHub, com proteção contra path traversal ao extrair tar — `skills/full/paper2html/scripts/bootstrap_paper2html.py` · `safe_extract_tar`
✗ Script bash que monta prompt para um runner sidecar (OpenCode/Gemini) editar um rascunho de HTML sem tocar no arquivo fonte, com opção --dry-run — `skills/full/paper2html/scripts/gemini_frontend_pass.sh` · `gemini_frontend_pass (fluxo principal do script com --draft/--dry-run)`

### dottxt-ai/outlines — descartar

- Código: 298 arquivos, 53 KB; linguagens: py 47 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o conceito de saída estruturada já está coberto pelo item 37.10 (formato garantido por esquema JSON), e a técnica de logits processors não é reaproveitável num gateway que fala com provedores remotos via API.
- Já no plano: 37.10 (resposta em formato garantido por esquema JSON); conversão de tipos para regex/esquema não aparece além disso

✓ Define geradores que compilam tipo de saída em logits processor para geração restrita (JSON schema, regex, CFG) — `src/outlines/generator.py` · `SteerableGenerator`
✓ Escolhe backend de logits processor entre llguidance, outlines_core e xgrammar — `src/outlines/backends/__init__.py` · `get_json_schema_logits_processor`
✓ Encapsula template de prompt + tipo de saída em objeto reutilizável — `src/outlines/applications.py` · `Application`
✓ Hierarquia de erros de provedor com normalização por SDK (openai, anthropic, mistral, gemini, ollama) — `src/outlines/exceptions.py` · `normalize_provider_exception`
✓ Cache em disco de chamadas com invalidação por versão — `src/outlines/caching.py` · `get_cache`
✓ Renderiza schemas Pydantic em exemplos para prompts — `src/outlines/templates.py` · `get_schema_pydantic`
✓ Tradução de tipos Python para regex para geração restrita — `src/outlines/types/dsl.py` · `to_regex`
✓ Suporte multimodal e chat como entradas do modelo — `src/outlines/inputs.py` · `Chat`

### facebook/zstd — descartar

- Código: 708 arquivos, 251 KB; linguagens: h 88 arq., c 68 arq., cpp 5 arq., sh 4 arq., lua 2 arq.; licença detectada: LGPL (modelo: Dupla: BSD-3-style ou GPLv2 (por opção); resumo indica LGPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de compressão/decompressão com API pública documentada no cabeçalho principal, incluindo compressão simples, streaming e com dicionário — `lib/zstd.h` · `ZSTD_compressStream2`
✓ Treinamento de dicionários para melhorar compressão de pequenos arquivos, com variantes otimizadas cover/fastCover — `lib/zdict.h` · `ZDICT_trainFromBuffer`
✓ Formato seekable que permite compressão/decompressão com acesso por índice de frames — `contrib/seekable_format/zstdseek_compress.c` · `ZSTD_seekable_compress`
✓ Produtor de sequências externo plugável no compressor via registro de callback — `contrib/externalSequenceProducer/main.c` · `ZSTD_registerSequenceProducer`
✓ Compressão paralela (pzstd) com pool de threads e fila de trabalho — `contrib/pzstd/utils/ThreadPool.h` · `ThreadPool`
✓ Verificação de corrupção por inversão de bits para diagnóstico de dados — `contrib/diagnose_corruption/check_flipped_bits.c` · `check_flipped_bits`
✓ Alocação de memória customizável (alocador injetável via ZSTD_customMem) — `lib/common/allocations.h` · `ZSTD_customMalloc`
✗ Porta para módulo do kernel Linux com dependências próprias de compressão/decompressão — `contrib/linux-kernel/zstd_decompress_module.c` · `zstd_decompress_module`

### github/ai-adoption-playbook — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Attribution 4.0 International License  (modelo: Creative Commons Attribution 4.0 International (CC-BY-4.0))
- Serve ao zylos: nada
- Já no plano: não

✓ Documento de treinamento, sem implementação — `pillar_docs/training.md` · `training`
✗ Repositório só contém arquivos Markdown de documentação e metadados do GitHub, com nenhum byte de código — `README.md` · `README`
✗ Documento principal do playbook em Markdown, não código executável — `github_ai_playbook.md` · `github_ai_playbook`
✗ Pilares do playbook são políticas e guardrails organizacionais em texto, não mecanismos implementados — `pillar_docs/policies_and_guardrails.md` · `policies_and_guardrails`
✗ Documento sobre escolha de ferramentas adequadas, só orientação em prosa — `pillar_docs/right_fit_tooling.md` · `right_fit_tooling`
✗ Sem manifesto de build, testes ou fontes (nada de Cargo.toml, .rs, .py etc.) em toda a árvore — `.github/CONTRIBUTING.md` · `CONTRIBUTING`

### karpathy/autoresearch — descartar

- Código: 10 arquivos, 40 KB; linguagens: py 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (ausente))
- Serve ao zylos: nada
- Já no plano: não

✓ Prepara dados baixando shards parquet do Hugging Face e treina tokenizer BPE com rustbpe/tiktoken, salvando pickle em cache — `prepare.py` · `train_tokenizer`
✓ Dataloader com packing best-fit alinhado por BOS, sem padding, pré-alocando buffers em CPU pinada e GPU — `prepare.py` · `make_dataloader`
✓ Implementa modelo GPT de arquivo único com atenção causal, RoPE, value embeddings com gate por cabeça e janelas em padrão SSSL — `train.py` · `CausalSelfAttention`
✓ Otimizador híbrido com grupos AdamW (unembedding, embeddings, escalares) e Muon para matrizes, com LR escalado por 1/sqrt(dmodel/768) — `train.py` · `setup_optimizer`
✓ Usa Flash Attention 3 carregada do Hugging Face kernels, escolhendo repo pela capacidade da GPU (Hopper ou não) — `train.py` · `get_kernel`
✓ Calcula FLOPs estimados por token excluindo embeddings, lm_head e escalares, somando atenção por camada com janela efetiva — `train.py` · `estimate_flops`
✓ Orçamento fixo de treino de 300 segundos e contexto de 2048, experimento de pesquisa, não produto reutilizável — `prepare.py` · `TIME_BUDGET`

### karpathy/forestjs — descartar

- Código: 23 arquivos, 16 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença dedicado (cabeçalho menciona MIT no randomforest.js e BSD na demo; sem LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa random forest treinando várias árvores de decisão independentes e fazendo média das previsões — `lib/randomforest.js` · `RandomForest`
✓ Árvore de decisão binária treinada por nível com stumps aleatórios e ganho de informação por entropia — `lib/randomforest.js` · `DecisionTree`
✓ Treino de stump unidimensional escolhendo limiar aleatório entre dois exemplos sorteados — `lib/randomforest.js` · `decisionStumpTrain`
✓ Previsão desce a árvore pelos modelos internos e aplica suavização bayesiana nas folhas — `lib/randomforest.js` · `predictOne`
✓ Stump alternativo que projeta dados em duas dimensões sobre linha aleatória — `lib/randomforest.js` · `decision2DStumpTrain`
✓ Motor de canvas 2D de jogo para a demo interativa, sem vínculo com o classificador — `demo/npg_include/npgmain.js` · `NPGinit`
✓ Vetor 2D utilitário para a demo (soma, produto interno, normalização) — `demo/npg_include/vector2D.js` · `Vector2D`

### karpathy/neuraltalk — descartar

- Código: 62 arquivos, 57 KB; linguagens: py 13 arq., js 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Treina um gerador de legendas com vocabulário construído por contagem de palavras e checkpoint em pickle — `driver.py` · `preProBuildWordVocab`
✓ Cost function do RNN com softmax, L2 e perplexidade calculadas em NumPy puro — `driver.py` · `RNNGenCost`
✓ Implementação de LSTM com forward/backward manuais, portas IFOG, dropout e tanh opcional — `imagernn/lstm_generator.py` · `LSTMGenerator`
✓ Inferência com beam search implementado à mão, truncado em 20 passos — `imagernn/lstm_generator.py` · `LSTMtick`
✓ Fábrica de geradores que só despacha 'lstm' e 'rnn' — `imagernn/generic_batch_generator.py` · `decodeGenerator`
✓ Provedor de dados que carrega dataset.json e features VGG de .mat — `imagernn/data_provider.py` · `BasicDataProvider`
✓ Extração de features VGG depende do framework Caffe e do wrapper Python do caffe — `py_caffe_feat_extract.py` · `caffe_extract_feats`
✓ Avaliação BLEU delegada a script Perl via os.system — `eval_sentence_predictions.py` · `main`

### karpathy/researchlei — descartar

- Código: 16 arquivos, 11 KB; linguagens: py 4 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Consulta a API do Microsoft Academic Search com App ID em arquivo e pagina resultados de publicações — `addpaper.py` · `appid`
✓ Salva metadados de papers em pickle e baixa citações/referências para db/$ID — `addpaper.py` · `globaldb`
✓ Gera JSON do cliente a partir dos pickles de papers, referências, citações e top words — `genjson.py` · `papers`
✓ Copia miniaturas e PDFs de db/ para a pasta de recursos do cliente — `copyresources.py` · `imdir`
✓ Extrai palavras-chave do PDF via pdftotext, filtrando stopwords — `topwords.py` · `stopwords`
✓ Projeto sem arquivo de licença e dependente de API morta — `Readme.md` · `appid.txt`
✗ Cliente é visualização estática em HTML/JS com jQuery e D3 — `client/index.html` · `index.html`

### karpathy/rustbpe — descartar

- Código: 11 arquivos, 35 KB; linguagens: rs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Treina tokenizer BPE incremental com heap de merges e contagem de pares paralela (rayon) — `src/lib.rs` · `train_core_incremental`
✓ Função de merge por palavra retorna deltas de contagem de pares sem HashMap no laço quente — `src/lib.rs` · `merge_pair`
✓ Contagem paralela de pares com map/reduce do rayon — `src/lib.rs` · `count_pairs_parallel`
✓ Estrutura de trabalho de merge com heap de dário e desempate determinístico por par — `src/lib.rs` · `MergeJob`
✓ Padrão regex estilo GPT-4 para fatiar texto antes do BPE — `src/lib.rs` · `GPT4_PATTERN`
✓ Tokenizer exposto ao Python como classe pyo3, treinando a partir de iterador com liberação do GIL — `src/lib.rs` · `train_from_iterator`
✗ Teste de integração em Python valida o tokenizer — `tests/python/test_tokenizer.py` · `test_tokenizer.py`

### karpathy/transformers — descartar

- Código: 2321 arquivos, 288 KB; linguagens: py 913 arq., sh 12 arq., h 5 arq., cpp 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que roda um pipeline de inferência lendo arquivo de entrada e salvando saída — `src/transformers/commands/run.py` · `RunCommand`
✓ Exportador de modelos para ONNX com validação de tolerância — `src/transformers/onnx/__main__.py` · `validate_model_outputs`
✓ Mapa global de funções de ativação (GELU, QuickGELU, SiLU, Mish) usado pelos modelos — `src/transformers/activations.py` · `ACT2FN`
✓ Classe base de configuração de modelos com serialização e download de config — `src/transformers/configuration_utils.py` · `PretrainedConfig`
✓ Conversão de pipelines PyTorch/TF para ONNX com inferência de shapes dinâmicos — `src/transformers/convert_graph_to_onnx.py` · `infer_shapes`
✓ Conversão de checkpoints PyTorch para TensorFlow 2 — `src/transformers/convert_pytorch_checkpoint_to_tf2.py` · `load_pytorch_checkpoint_in_tf2_model`
✓ Lazy import por submódulo para não carregar backends no import raiz — `src/transformers/__init__.py` · `_LazyModule`

### kathanp19/howtohunt — descartar

- Código: 105 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença GPL do repositório de documentos — `LICENSE` · `LICENSE`
✗ Nenhum arquivo de código no repositório: 105 arquivos, todos .md, .pdf, .png, .txt ou de configuração; bytes de código por linguagem = nenhuma — `SUMMARY.md` · `SUMMARY.md`
✗ Conteúdo é tutorial em prosa de bypass de 2FA/OTP, sem funções, structs ou snippets executáveis — `Authentication_Bypass/2FA_Bypasses.md` · `2FA_Bypasses.md`
✗ Nota em prosa sobre SSRF, sem mecanismo implementado — `SSRF/SSRF.md` · `SSRF.md`
✗ Checklist de pentest em texto livre, sem automação — `CheckList/Web-Application-Pentesting-checklist.md` · `Web-Application-Pentesting-checklist.md`
✗ Arquivo de dados (lista de senhas), não código — `Application_Level_DoS/Password.txt` · `Password.txt`
✗ Configuração de financiamento do GitHub, sem relação com agentes de IA — `.github/FUNDING.yml` · `FUNDING.yml`

### microsoft/haxplaybook — descartar

- Código: 42 arquivos, 34 KB; linguagens: tsx 15 arq., ts 4 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Aplicação React que renderiza um questionário SurveyJS e gerencia estado via stack de undo com serialização para URL — `src/App.tsx` · `deserializeState`
✓ Registro de componente de pergunta customizado na factory do SurveyJS no bootstrap da aplicação — `src/index.tsx` · `ReactQuestionFactory`
✓ Exportação do resultado do questionário criando issues no GitHub via Octokit com token pessoal informado pelo usuário — `src/components/GithubExportForm.tsx` · `handleGithubExport`
✓ Diálogo de exportação para CSV, GitHub, PDF e link compartilhável — `src/components/ExportDialog.tsx` · `ExportDialog`
✓ Componente de seção colapsável que lista cartões de tarefas por categoria do questionário — `src/components/CollapsibleSection.tsx` · `CollapsibleSection`
✓ Subclasse de componente SurveyJS que injeta definições e exemplos de ajuda nas opções de rádio — `src/components/CustomRadioGroup.tsx` · `CustomRadiogroup`
✓ Conteúdo do playbook é dado estático em JSON (perguntas/categorias), não lógica de execução ou auditoria — `src/data/content.json` · `questions`
✓ Teste unitário básico da aplicação React — `src/tests/App.test.tsx` · `App`

### netx-lab/frontier — descartar

- Código: 1150 arquivos, 133 KB; linguagens: py 419 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de simulação que constrói um SimulationConfig e roda um Simulator para modelar execução de LLMs, com erros de release para backends desabilitados — `frontier/main.py` · `SimulationConfig`
✓ Modelagem determinística de decodificação especulativa (ngram, medusa, eagle, MTP) calculando rascunhos planejados, aceitos e commitados por iteração a partir de traces — `frontier/spec_decode/runtime.py` · `compute_iteration_outcome`
✓ Cálculo de layout de KV-cache por família de atenção e por worker, em bytes por página de bloco — `frontier/attention/memory.py` · `AttentionRuntimeKVLayout`
✓ Contabilidade de estado fixo por requisição para camadas GatedDeltaNet (conv e recorrente, em bytes) — `frontier/attention/gdn/memory.py` · `GatedDeltaNetStateLayout`
✓ CLI de treinamento de preditores de tempo de execução (random forest/regressão linear) para operações MoE, atenção e lineares a partir de CSVs de profiling — `frontier/training/cli.py` · `MoETrainer`
✓ Profiling de atenção multi-GPU via Ray ou torch.multiprocessing, com binding de worker a GPU e wrapper AttentionWrapper — `frontier/profiling/attention/main.py` · `AttentionWrapper`
✓ Profiling de coletivas NCCL/RCCL (all_reduce, send_recv) com processo group local ou pool de runners Ray — `frontier/profiling/collectives/main.py` · `CollectiveWrapper`
✗ Camada de backends de simulador de cluster plugável (analítico, Astra-sim, Vidur, AIConfigurator) via factory — `frontier/cc_backend/cc_backend_factory.py` · `cc_backend_factory`

### omacom/omarchy — descartar

- Código: 5988 arquivos, 15 KB; linguagens: sh 581 arq., lua 99 arq., js 53 arq., py 11 arq., ts 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Migração em shell que injeta atalhos CSI-u (Shift+Enter) em quatro terminais (alacritty, ghostty, kitty, foot) via grep/sed/awk idempotentes — `migrations/1780057136.sh` · `ensure_alacritty_shift_return`
✓ Funções genéricas de inserção de keybind em config de ghostty e kitty, com detecção de entrada existente — `migrations/1780057136.sh` · `ensure_ghostty_binding`
✓ Migração que adiciona a extensão yt-dlp a navegadores Chromium editando arquivos de flags e registrando native messaging host — `migrations/1780517689.sh` · `add_ytdlp_extension`
✓ Migração que move estado de tema de ~/.config/omarchy/current para ~/.local/state/omarchy/current reescrevendo literais e refazendo symlinks — `migrations/1781043107.sh` · `replace_literal_in_file`
✓ Corrige o caminho de estado no hyprland.lua inserindo linha de package.path via awk idempotente — `migrations/1781043107.sh` · `ensure_hyprland_state_path`
✓ Migração que compara SHA-256 de configs de usuário do Hyprland com versões stock e as substitui pelas empacotadas quando intocadas — `migrations/1781485962.sh` · `file_sha`
✓ Detecção de input.lua stock sincronizado com o instalador, normalizando sha e cruzando com /etc/vconsole.conf — `migrations/1781485962.sh` · `input_is_stock_or_installer_synced`
✓ Migração jq que corrige formato de data do relógio da barra em shell.json — `migrations/1780294774.sh` · `update_clock_format`

### razorpay/ai-playbook — descartar

- Código: 296 arquivos, 116 KB; linguagens: mjs 4 arq., py 3 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (aparentemente proprietário/copyright Razorpay))
- Serve ao zylos: nada
- Já no plano: não

✓ O hub é apenas um site de documentação Astro/Starlight que renderiza o conteúdo Markdown em páginas, sem lógica de agentes — `hub/astro.config.mjs` · `defineConfig`
✓ O script central de 'conhecimento' monta um bundle de texto para um Project do Claude, não um motor de memória ou RAG — `scripts/build-project-knowledge.mjs` · `buildSpine`
✓ Gerador de ilustrações SVG com estilo desenhado à mão, irrelevante para execução de agentes — `scripts/generate-handdrawn-svg.py` · `rough_line`
✓ Script de revisão de estilo que mede densidade de travessões e marcadores de prosa em Markdown, sem relação com gateways ou sandbox — `scripts/polish-detector.py` · `scan_file`
✓ Substituições mecânicas de texto em arquivos Markdown (passe de polimento editorial) — `scripts/polish-substitute.py` · `substitute_line`
✓ As 'skills' são apenas documentos SKILL.md com casos de teste descritivos, não implementações executáveis — `skills/security-review-subagent/SKILL.md` · `SKILL.md`
✗ O núcleo do repositório são centenas de arquivos .md organizados como currículo de faixas (belts), sem biblioteca ou aplicação executável — `belts/04-black/a-platform/B05-multi-agent-orchestration.md` · `README.md`

### revanthrsai/intent-md — descartar

- Código: 19 arquivos, 1 KB; linguagens: tsx 2 arq., js 1 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Ponto de entrada React padrão que só monta <App /> sem nenhuma lógica de intenção — `src/main.tsx` · `createRoot`
✓ Configuração Vite apenas com plugin React e babel, sem nada específico do projeto — `vite.config.ts` · `defineConfig`
✓ Config de ESLint genérica para TS/React, sem regras próprias — `eslint.config.js` · `defineConfig`
✓ Componente App existente como arquivo, mas sem trecho mostrado indicando implementação real (1 KB de código total) — `src/App.tsx` · `App`

### seemly/ai-playbook — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Nenhum byte de código em nenhuma linguagem (resumo informa 'nenhuma') — `ai/PLAYBOOK.md` · `arquivo/operacao/PLAYBOOK.md`
✓ Playbook específico de WordPress é tutorial de processo — `ai/stacks/wordpress/PLAYBOOK.md` · `arquivo/operacao/PLAYBOOK.md`
✗ Árvore contém apenas arquivos .md, .gitignore e templates de PR, sem nenhum arquivo de código — `README.md` · `README.md`
✗ Padrões de CSS são documento de convenções, não implementação — `ai/standards/css.md` · `css.md`
✗ Padrões de JS idem, só texto — `ai/standards/js.md` · `js.md`
✗ Padrões de PHP sem código associado — `ai/standards/php.md` · `php.md`
✗ Índice de padrões é lista de links/conteúdo, sem mecânica — `ai/standards/INDEX.md` · `INDEX.md`
✗ Planejamento de adições futuras é nota, não código — `planning/next-additions.md` · `next-additions.md`

### vishakhasadhwani/devops-ai-playbook — descartar

- Código: 186 arquivos, 24 KB; linguagens: ts 32 arq., tsx 18 arq., js 17 arq., py 6 arq., sh 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Chat Streamlit que apenas repassa o prompt ao agente do Bedrock e concatena os chunks da resposta, sem lógica de agente própria — `projects/aiops-assistant/app.py` · `invoke_agent`
✓ Cliente Bedrock construído com boto3 a partir de variáveis de ambiente (AGENT_ID, ALIAS) — `projects/aiops-assistant/app.py` · `get_bedrock_client`
✓ Gateway Express que só faz proxy reverso para quatro serviços internos via http-proxy-middleware — `projects/boutique-microservices/backend/services/gateway/src/index.ts` · `createProxyMiddleware`
✓ Serviço de pedidos em JavaScript que consulta o serviço de produtos por HTTP e insere em Postgres — `projects/boutique-microservices/backend/services/order-service/src/server.js` · `init`
✓ Middleware de métricas Prometheus padronizado nos serviços, sem relação com rastro de agentes — `projects/boutique-microservices/backend/services/auth/src/index.ts` · `setupMetrics`
✓ Frontend React/MUI de e-commerce com rotas protegidas, sem qualquer componente de agente ou cockpit — `projects/boutique-microservices/frontend/src/App.tsx` · `App`
✓ Pipeline de CI do GitHub Actions para o portfólio, com arquivo de workflow desabilitado ao lado — `.github/workflows/ci.yml` · `ci`
✗ Esquemas JSON de ferramentas Lambda apenas como arquivos estáticos de exemplo (fetch_logs, fetch_metrics, fetch_health) — `projects/aiops-assistant/schemas/fetch_logs.json` · `fetch_logs`

### vllm-project/vllm — descartar

- Código: 10016 arquivos, 109 KB; linguagens: py 3902 arq., rs 453 arq., sh 98 arq., cpp 58 arq., h 51 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos já consome provedores locais como cliente (F28A, item 28.6 menciona vLLM explicitamente) e não precisa do motor, dos kernels CUDA nem do snapshot CRIU. No máximo, confirmar compatibilidade OpenAI-compatível do vLLM como provedor, o que não exige código daqui.
- Já no plano: 28.6 (linguas compatíveis incluem vLLM), F28 28A (provedores locais), 28.5 (descoberta automática)

✓ Define schemas de entrada do motor de inferência (tokens, embeddings, multimodal) em Python tipado, não em Rust — `vllm/inputs/engine.py` · `TokensInput`
✓ Implementa snapshot/restauração de processo de engine via CRIU com inventário de processos e validação de sockets TCP — `vllm/snapshot/runtime.py` · `LocalSnapshotTools`
✓ Servidor-filho que roda canário de geração, descarta e recarrega pesos/KV e espera marcador de liberação antes de servir HTTP — `vllm/snapshot/server.py` · `run_vllm_snapshot_child`
✓ Crates Rust existentes são só bindings de protobuf/gRPC para as APIs de inferência — `rust/proto/src/lib.rs` · `VERSION`
✓ Benchmark de forward como grafo CUDA com casos (query_len, kv_len, draft tokens) e jitter de KV — `vllm/benchmarks/forward/main.py` · `run_case`
✓ Gerenciador de processo de servidor para benchmarks com kill de grupo e reset de caches via endpoints HTTP — `vllm/benchmarks/sweep/server.py` · `ServerProcess`
✓ Alocação de memória host compartilhada com mbind NUMA, huge pages e visualização CUDA para RDMA — `vllm/distributed/engram_pool/memory.py` · `SharedHost`

### resources/insights — indisponível

repositório inexistente ou privado
