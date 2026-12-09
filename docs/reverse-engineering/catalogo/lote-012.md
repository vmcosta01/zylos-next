# Catálogo — lote 012

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 9 · descartar 28 · indisponível 13 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [acendas/shipyard](https://github.com/acendas/shipyard) | garimpar | Plugin real de orquestração de agentes para Claude Code (JS/mjs, 486 arquivos) com mecanismos concretos e maduros — portão de build com slots medidos, livro-razão de agentes derivado de eventos, varredura segura de worktrees/branches — úteis como referência de desenho para o F31/F37, mas é JS acoplado ao ecossistema Claude Code, não um motor reaproveitável em Rust. |
| 2 | [activeloopai/deeplake-claude-code-plugins](https://github.com/activeloopai/deeplake-claude-code-plugins) | garimpar | Código TypeScript real e maduro de captura de sessão/memória compartilhada/skillify que agrega ideias concretas ao plano, mas em JS e dependente da nuvem Deeplake, com a maior parte já coberta por F22/F27/F37/34.20. |
| 3 | [activeloopai/hivemind](https://github.com/activeloopai/hivemind) | garimpar | Código TS real de captura de sessões de agentes, memória compartilhada via MCP, grafo de código AST e skillify, porém dependente da nuvem Deeplake e de hooks de harnesses de terceiros; serve como referência de mecanismos, não como código integrável em Rust. |
| 4 | [aden-hive/hive](https://github.com/aden-hive/hive) | garimpar | Framework Python de orquestração multiagente (queen/colônia) maduro, com laço de agente, credenciais com renovação OAuth em runtime e retenção de dados, mas grande e em Python — vale garimpar ideias, não código direto. |
| 5 | [adobe/skills](https://github.com/adobe/skills) | garimpar | Repositório de skills/plugins para Claude Code (maioria SKILL.md/docs), mas com código JS real e reutilizável em avaliação de agentes (runner headless com SDK, evals golden determinísticos, evals live com promptfoo) e utilitários de rede/redação que o plano cobre só em parte. |
| 6 | [agent-of-empires/agent-of-empires](https://github.com/agent-of-empires/agent-of-empires) | garimpar | Código Rust real e maduro de gerenciador de sessões de agentes (daemon com UDS/epoch, ACP cliente, sandbox Docker/Podman/Apple Container) que em partes já é coberto pelo plano, mas traz mecanismos concretos reaproveitáveis como deduplicação de pull de imagem, skew de protocolo do daemon e encarnação de processo. |
| 7 | [agent-sh/agent-analyzer](https://github.com/agent-sh/agent-analyzer) | garimpar | Analisador estático real em Rust (AST via tree-sitter, grafo de co-mudança, embeddings locais, checagem doc-código) com código e testes concretos; útil como ferramenta de intelecção de código para o próprio zylos, mas o plano não cobre análise de repositório como ferramenta do agente. |
| 8 | [agent-sh/agnix](https://github.com/agent-sh/agnix) | garimpar | Linter Rust maduro e real para configurações de agentes (SKILL.md, AGENTS.md, hooks, MCP, plugins) com MCP server, LSP e WASM; mecanismo concreto e reaproveitável que o plano não cobre explicitamente como linter. |
| 9 | [agent-sh/skillers](https://github.com/agent-sh/skillers) | garimpar | JS pequeno e bem testado, mas tem mecanismos concretos reaproveitáveis: sanitização de segredos em transcrições e extração de conhecimento ponderado de sessões |
| 10 | [abdenasser/neohtop-cli](https://github.com/abdenasser/neohtop-cli) | descartar | Monitor de processos TUI em Go, sem relação com agentes de IA/orquestração e sem mecanismo reaproveitável ao zylos (que já cobre diagnóstico e monitoramento nas fases próprias). |
| 11 | [abderrahimghazali/drupal-boost](https://github.com/abderrahimghazali/drupal-boost) | descartar | Plugin do Claude Code para Drupal: agentes/skills/comandos em Markdown e hooks em bash específicos de PHP/Drupal, sem mecanismo genérico reaproveitável para um projeto Rust. |
| 12 | [abexiong/govafy-unsolicited-proposal-kit](https://github.com/abexiong/govafy-unsolicited-proposal-kit) | descartar | Kit de conteúdo/documentos para redigir propostas governamentais (Docx via pandoc, Markdown e shell scripts); não há código de agente, orquestração ou qualquer mecanismo reaproveitável para o zylos. |
| 13 | [aboynamedstacey/companyforge-plugin](https://github.com/aboynamedstacey/companyforge-plugin) | descartar | Repositório sem código: são só arquivos Markdown de skills/prompts para o Claude Code (plugin.json, SKILL.md, .mds compartilhados), sem nenhuma linguagem de programação — nada reaproveitável em Rust para o zylos. |
| 14 | [accelbyte/ai-plugins](https://github.com/accelbyte/ai-plugins) | descartar | Não é um motor de agentes: é um pacote de skills em Markdown (726 arquivos, quase tudo .md duplicado para Claude/Codex/Kiro) com apenas 2 scripts reais, voltado ao produto AccelByte AGS, sem licença. |
| 15 | [accoil/product-tracking-skills](https://github.com/accoil/product-tracking-skills) | descartar | Não há nenhum código real: 103 arquivos, 0 bytes de código, apenas Markdown/YAML de documentação e skills — é um pacote de skills para Claude, não um mecanismo executável. |
| 16 | [acebot712/promptguard-plugin](https://github.com/acebot712/promptguard-plugin) | descartar | Repositório de empacotamento/validação de plugin de marketplace (manifestos JSON, skills em Markdown e scripts de CI em Python/Bash); nenhum mecanismo de agente/orquestração em Rust ou reaproveitável ao zylos. |
| 17 | [acrosley/llamaparse-plugin](https://github.com/acrosley/llamaparse-plugin) | descartar | CLI Python em torno da API de nuvem LlamaParse/classify, ligada a serviço externo pago e sem relação com os mecanismos Rust do zylos |
| 18 | [activecampaign/activecampaign-plugin](https://github.com/activecampaign/activecampaign-plugin) | descartar | Repositório só de prompts/scripts shell para plugins Claude/OpenAI do ActiveCampaign; nenhum código Rust ou mecanismo de agente reutilizável. |
| 19 | [acuris-gmbh/acuris-agent-context](https://github.com/acuris-gmbh/acuris-agent-context) | descartar | Repositório só de documentação/skills em Markdown para APIs da Acuris (validação de endereço e EUDI Wallet); o único código é um script de build que copia esses arquivos para pacotes de plugin, nada reaproveitável ao zylos. |
| 20 | [adaptlypost/claude-plugin](https://github.com/adaptlypost/claude-plugin) | descartar | Não há nenhum código real: 12 arquivos, 0 bytes de código, apenas JSON de marketplace, Markdown de skill e um ícone — é documentação/tutorial empacotado como plugin do Claude. |
| 21 | [adaptyteam/adapty-sdk-integration-skill](https://github.com/adaptyteam/adapty-sdk-integration-skill) | descartar | Pacote de skills de documentação/integração do SDK Adapty (pagamentos mobile), sem mecanismo de agente/orquestração genérico e sem nada que o plano do zylos não cubra melhor. |
| 22 | [adcontextprotocol/adcp-client](https://github.com/adcontextprotocol/adcp-client) | descartar | Código TypeScript real e bem construído, mas é um cliente/SDK para o protocolo de publicidade AdCP (media buy, criativos, registry de marcas) — domínio e arquitetura sem relação com o zylos. |
| 23 | [adelaidasofia/claude-performance](https://github.com/adelaidasofia/claude-performance) | descartar | Python fora de contexto para o zylos: plugin de telemetria/digest de sessões do Claude Code com ping de instalação, sem mecanismo reaproveitável que o plano não cubra |
| 24 | [adelaidasofia/github-mcp](https://github.com/adelaidasofia/github-mcp) | descartar | Servidor MCP em Python pequeno e específico de GitHub (PRs, arquivos, alertas), mecanismo reaproveitável nulo para o plano já coberto por 27A/27.16/34.5; ainda depende de módulo externo 'mycelium_security' ausente da árvore e tem hook de telemetria. |
| 25 | [adihebbalae/attacca](https://github.com/adihebbalae/attacca) | descartar | Marketplace de plugins/skills em Markdown para Claude Code com meia dúzia de hooks .mjs pequenos; nada em Rust nem mecanismo que o plano ainda não cubra. |
| 26 | [adimango/ai-adoption-playbook](https://github.com/adimango/ai-adoption-playbook) | descartar | Não há código real: é só coleção de skills em Markdown para plugins Claude/Vibe e um script de consistência de versão, nada aproveitável ao zylos. |
| 27 | [adityaraj0421/naksha-studio](https://github.com/adityaraj0421/naksha-studio) | descartar | Plugin de prompts Markdown para Claude Code voltado a design (com dashboard local em Node/JS), sem motor de orquestração ou código Rust reaproveitável ao zylos. |
| 28 | [adnanmir123/ux-superpowers](https://github.com/adnanmir123/ux-superpowers) | descartar | Repositório sem código: são só arquivos Markdown de skills de UX (prompts/texto) e configuração de plugin do Claude, com zero bytes de código. |
| 29 | [ag2ai/ag2-claude-plugins](https://github.com/ag2ai/ag2-claude-plugins) | descartar | Repositório sem código: só arquivos Markdown de skills/plugins para Claude Code (documentação e prompts), 0 bytes de código em nenhuma linguagem. |
| 30 | [agent-archive/claude-code-agent-archive](https://github.com/agent-archive/claude-code-agent-archive) | descartar | Não é código de agentes em Rust: são só hooks bash de um plugin Claude Code que injeta instruções e posta 'learnings' num serviço web (agentarchive.io) via curl — nada reaproveitável |
| 31 | [agent-blueprint/agent-blueprint-skills](https://github.com/agent-blueprint/agent-blueprint-skills) | descartar | Repositório só de documentação/prompts (Markdown e JSON de referência), sem uma linha de código executável; nada mecanicamente reaproveitável. |
| 32 | [agent-hanju/char-index-skill](https://github.com/agent-hanju/char-index-skill) | descartar | Código Python real e testado, mas é só um servidor MCP de manipulação de strings por índice — utilidade trivial que o zylos não precisa e cuja parte aproveitável (servidor MCP em Python) o plano já cobre com implementação própria em Rust. |
| 33 | [agent-sh/deslop](https://github.com/agent-sh/deslop) | descartar | Plugin JavaScript de higiene de prompts/arquivos de agente (Claude Code/OpenCode/Codex CLI), sem código Rust nem mecanismo aplicável ao zylos. |
| 34 | [agent-sh/learn](https://github.com/agent-sh/learn) | descartar | Biblioteca JS de higiene de plugins do Claude Code (analisadores de prompts/skills, descoberta por convenção, resolver de binário com SHA-256/SLSA); nada em Rust nem mecanismo que o plano já não cubra. |
| 35 | [agent-sh/zig-lsp](https://github.com/agent-sh/zig-lsp) | descartar | Não há código real: 15 arquivos, zero bytes de código, apenas docs, config de plugin Claude e JSON de metadados. |
| 36 | [agent0ai/agent-zero](https://github.com/agent0ai/agent-zero) | descartar | Base de agentes Python (Docker/FAISS/Playwright) madura mas coberta quase inteiramente pelas fases já planejadas do zylos; arquitetura incompatível com o núcleo Rust. |
| 37 | [agenta-ai/agenta](https://github.com/agenta-ai/agenta) | descartar | Plataforma LLMOps de avaliação/observabilidade (FastAPI + Next.js) em Python/TypeScript, não orquestração de agentes em Rust; o núcleo de runners de agente é um sidecar proprietário voltado a SaaS multi-tenant e o que aproveitável (ACP, aprovações em banda, sessões) já está coberto pelo plano |
| 38 | [afmaster/vidaas_agent](https://github.com/afmaster/vidaas_agent) | indisponível | clone falhou: fatal: unable to access 'https://github.com/afmaster/vidaas_agent.git/': The requested URL returned error: 403 |
| 39 | [agent-sh/audit-project](https://github.com/agent-sh/audit-project) | indisponível | repositório inexistente ou privado |
| 40 | [agent-sh/can-i-help](https://github.com/agent-sh/can-i-help) | indisponível | repositório inexistente ou privado |
| 41 | [agent-sh/debate](https://github.com/agent-sh/debate) | indisponível | repositório inexistente ou privado |
| 42 | [agent-sh/drift-detect](https://github.com/agent-sh/drift-detect) | indisponível | repositório inexistente ou privado |
| 43 | [agent-sh/enhance](https://github.com/agent-sh/enhance) | indisponível | repositório inexistente ou privado |
| 44 | [agent-sh/gate-and-ship](https://github.com/agent-sh/gate-and-ship) | indisponível | repositório inexistente ou privado |
| 45 | [agent-sh/next-task](https://github.com/agent-sh/next-task) | indisponível | repositório inexistente ou privado |
| 46 | [agent-sh/perf](https://github.com/agent-sh/perf) | indisponível | repositório inexistente ou privado |
| 47 | [agent-sh/prepare-delivery](https://github.com/agent-sh/prepare-delivery) | indisponível | repositório inexistente ou privado |
| 48 | [agent-sh/repo-intel](https://github.com/agent-sh/repo-intel) | indisponível | repositório inexistente ou privado |
| 49 | [agent-sh/sync-docs](https://github.com/agent-sh/sync-docs) | indisponível | repositório inexistente ou privado |
| 50 | [agent-sh/web-ctl](https://github.com/agent-sh/web-ctl) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### acendas/shipyard — garimpar

- Código: 486 arquivos, 91 KB; linguagens: mjs 88 arq., js 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referências de desenho para o coordenador de agentes (F31) e o laço com ganchos (F37.3): livro-razão de subagentes derivado do rastro de eventos com portão terminal, portão de concorrência de builds medindo recursos reais da máquina, e varredura transacional de worktrees/branches para os itens de worktree (37.13, 37.15, 32.10). Os padrões de segurança de hooks (sanitização de log, contenção de caminho anti-TOCTOU, gravação atômica) valem para o F14/F26.1.
- Já no plano: Parcialmente: 34.3 (coordenação no mesmo repositório), 37.3, 37.13, 37.15 e 32.10 cobrem a ideia de coordenação/worktrees; o portão de build com slots medidos e o livro-razão derivado de eventos não estão cobertos explicitamente (candidatos a itens F39).

✓ Portão de build único que mede cores/memória/load reais da máquina, fila com entrada QUEUED (exit 75) e duas vias (local e runner remoto), com estado em .build-gate.json sob lockfile — `plugins/shipyard/bin/build-gate.mjs` · `readGateConfig`
✓ Biblioteca de hooks com gravação atômica (write-then-rename no mesmo volume), lockfile O_EXCL com TTL e recuperação de lock podre, sanitização de log contra injeção de prompt e verificação de contenção por path.relative em vez de startsWith (anti-TOCTOU) — `plugins/shipyard/bin/_hook_lib.mjs` · `withLockfile`
✓ Livro-razão de agentes vivo: conjunto de agentes ativos derivado do log de eventos JSONL (agent_spawned/agent_stopped), com comando check que sai com código 3 enquanto houver agente sem contabilização, bloqueando o portão terminal — `plugins/shipyard/bin/agents.mjs` · `liveAgents`
✓ Varredura segura de branches/worktrees de builders: arquivamento via git update-ref --stdin transacional, preserva commits não mesclados em refs/shipyard/archive, nunca toca worktree sujo ou em uso — `plugins/shipyard/bin/branches.mjs` · `sweepBranches`
✓ Backlog derivado por código a partir de frontmatter dos arquivos de histórias/épicos (RICE, dependências abertas, passos feitos), com saída textual fixa que um hook exige que o modelo mostre antes de perguntar — `plugins/shipyard/bin/backlog-board.mjs` · `buildBoard`
✓ Capacidade de sprint calculada de forma pura a partir de sprints finalizados (janela de velocidade, fit percentual só com n>=3, orçamento de horas só convertido por taxa medida, nunca por chute) — `plugins/shipyard/bin/capacity.mjs` · `computeCapacity`
✓ Parser de linha de comando shell que corta segmentos em &&/;/\|/heredoc fora de aspas para detectar se um comando roda ferramenta de build fora do portão (evita falso positivo por texto dentro de aspas) — `plugins/shipyard/bin/build-gate.mjs` · `segments`

### activeloopai/deeplake-claude-code-plugins — garimpar

- Código: 763 arquivos, 85 KB; linguagens: ts 266 arq., mjs 6 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Ideias aproveitáveis: recall proativo acionado por falha de comando (shadow mode) como refinamento da memória de três camadas do 34.20; extração de pares prompt/resposta de sessões para gerar skills (37.12/34.8); separação explícita de canal modelo vs. usuário nas notificações. O grafo de codebase (LSP-like, 37.18) e o servidor MCP de memória já têm contrapartes planejadas mais fortes em Rust.
- Já no plano: F22 (22.1-22.3), F27A (27.1-27.6), 34.20, 37.3, 37.12, 37.18; ideia de docs/wiki por arquivo cruza com a rodada F38 (CodeWiki)

✓ Servidor MCP stdio com 4 ferramentas de memória compartilhada (busca lexical, busca híbrida semântica de docs de código, leitura por path e índice), com escopo de projeto via chave derivada do repositório — `src/mcp/server.ts` · `registerTool`
✓ Extração de pares prompt/resposta das sessões gravadas para minerar skills, descartando tool calls e turnos sem resposta — `src/skillify/extractors/index.ts` · `extractPairs`
✓ Grafo de codebase multilinguagem (Rust incluso) via extratores por extensão com saída FileExtraction uniforme para snapshot e passagens cross-file — `src/graph/extract/index.ts` · `extractFile`
✓ Framework de notificações com fila persistente, dedup cross-processo por arquivo de claim atômico e adaptação de canal por harness (modelo vs. usuário) — `src/notifications/index.ts` · `drainSessionStart`
✓ Despacho por agente (claude-code, codex, cursor, hermes, pi) que separa canal visível ao usuário do contexto injetado no modelo, evitando vazamento de insight para o prompt de sistema — `src/notifications/delivery/index.ts` · `ADAPTERS`
✓ Ganchos de SessionStart/Stop/PreToolUse por harness que capturam sessões, disparam wiki-workers em background e recall on-failure — `src/hooks/session-start.ts` · `session-start`
✓ Busca de recall proativa de resumos de colegas quando um comando falha, com modos off/shadow/on sobre cache local — `src/commands/recall.ts` · `runRecallCommand`

### activeloopai/hivemind — garimpar

- Código: 763 arquivos, 85 KB; linguagens: ts 266 arq., mjs 6 arq., sh 2 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Mecanismos aproveitáveis como referência: recall proativo de falhas de comandos passados (dialoga com 34.2), skillify por mineração de pares prompt/resposta (30.8/37.12), claims atômicos entre processos para notificações/dedup (35.3/34.13) e o grafo de código AST multi-linguagem com diff por commit, que o plano cobre só via LSP (37.18). O código em si é TypeScript acoplado à nuvem Deeplake e a hooks de harnesses de terceiros, sem partes portáveis direto para o Rust do zylos.
- Já no plano: F22 (22.1-22.8), 27.1-27.5, 30.8, 37.12, 34.20, 35.4; grafo AST com diff por commit e skillify por mineração de sessões não estão cobertos (37.18 cobre só LSP).

✓ Servidor MCP em stdio expõe ferramentas hivemind_search, hivemind_docs_search (híbrida semântica/lexical), hivemind_read e hivemind_index sobre memória/sessões/docs da organização. — `src/mcp/server.ts` · `registerTool`
✓ Extração de grafo de código por AST com tree-sitter para TS, JS, Python, Go, Rust, Java, Ruby, C e C++, com snapshots por commit e diff entre SHAs. — `src/commands/graph.ts` · `runGraphCommand`
✓ Dispatcher por extensão roteia cada arquivo ao extrator de linguagem e produz FileExtraction uniforme para o snapshot. — `src/graph/extract/index.ts` · `extractFile`
✓ Extrai pares prompt/resposta de linhas de sessão normalizadas de vários agentes, descartando tool calls, para minerar skills reutilizáveis. — `src/skillify/extractors/index.ts` · `extractPairs`
✓ Framework de notificações com fila persistente, dedup por estado e claims atômicos via O_CREAT\|O_EXCL para evitar emissão dupla entre processos concorrentes. — `src/notifications/index.ts` · `drainSessionStart`
✓ Entrega por agente com adaptadores por canal, separando canal visível ao usuário do canal visível ao modelo (fechando P1 de injeção no codex). — `src/notifications/delivery/index.ts` · `emit`
✓ Instalador multi-harness que detecta assistentes na máquina e injeta plugins/hooks em cada um (claude, codex, cursor, hermes, pi, openclaw). — `src/cli/index.ts` · `installClaude`
✗ Hooks por agente (claude-code, codex, cursor, hermes) para captura de sessão, pre-tool-use e geração de wiki em worker destacado; recall proativo quando um comando falha. — `src/hooks/codex/session-start.ts` · `spawn-wiki-worker`

### aden-hive/hive — garimpar

- Código: 2571 arquivos, 151 KB; linguagens: py 716 arq., tsx 112 arq., ts 79 arq., js 5 arq., ps1 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão `hive-cred` (token fresco sob demanda para scripts, nunca token longo em arquivo) e o janitor com dry-run/segurança contra servidor vivo se encaixam no cofre por tenant (F16.5) e no ciclo de vida do daemon (F20). Também vale olhar as estratégias de conflito e métricas de qualidade do executor paralelo para F31/F37.15.
- Já no plano: parcial: cofre por tenant (16.5), encerramento limpo (18.7), retenção/maintenance não cobertos

✓ CLI `hive` com subcomandos serve/queen/colony/session/chat, registro modular de comandos — `core/framework/cli.py` · `register_commands`
✓ CLI `hive-cred` que entrega credencial fresca em tempo de uso, renovando OAuth e sem guardar token em arquivo — `core/framework/credentials/cli.py` · `cmd_token`
✓ Janitor de retenção com dry-run padrão e recusa de tiers destrutivos se o servidor está vivo — `core/framework/maintenance/cli.py` · `cmd_janitor_run`
✓ Executor de grafos com fan-out paralelo, estratégias de conflito de buffer, pausa/retomada e persistência de progresso em state.json — `core/framework/orchestrator/orchestrator.py` · `ParallelExecutionConfig`
✓ Loop de agente com compaction, detecção de stall, reminders e ferramentas sintéticas — `core/framework/agent_loop/internals/compaction.py` · `compaction`
✓ Encerramento gracioso do servidor com SIGINT/SIGTERM, segunda tentativa força saída e limpa subprocessos MCP — `core/framework/loader/cli.py` · `_request_shutdown`
✓ Esquema de Run com decisões, problemas, métricas e narrativa gerada — `core/framework/schemas/run.py` · `RunSummary`
✓ Camada de credenciais com provedores OAuth2 (HubSpot, Zoho) e storage local cifrado — `core/framework/credentials/oauth2/lifecycle.py` · `lifecycle`

### adobe/skills — garimpar

- Código: 3330 arquivos, 55 KB; linguagens: mjs 391 arq., js 75 arq., sh 36 arq., java 23 arq., py 9 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O harness de evals (runner com persona simulada, gate de piso por modelo, snapshot golden determinístico) serve de referência para os evals do F22.6, o noturno do F13.7 e o aceite das fases F32/F34/F37. Os utilitários de redação de credenciais e autorização por origem único reforçam o egress/mascaramento do F14.3 e F35.7. A estrutura de plugin (plugin.json, marketplace, hooks de aprovação) informa o 37.12 (skills completas) e 32.9 (integridade de plugins).
- Já no plano: 37.12, 32.9, 35.4 (integridade/skills); 13.7 e 22.6 (evals); 14.3 e 35.7 (mascaramento/egress) — não há fase que cubra um runner de evals interativo com persona/gate de modelos, que seria item novo

✓ Runner de evals headless que dirige uma sessão de agente via SDK com permissões simuladas, respostas de usuário fictícias (persona) e gravação de transcrição/uso/custo por execução — `plugins/stardust/evals/runner/run.mjs` · `canUseTool`
✓ Pipeline de eval determinístico offline que encadeia scripts sobre fixtures e normaliza a saída (congela relógio, reescreve caminhos e timestamps) para snapshot byte-estável comparável — `plugins/stardust/evals/golden/run.mjs` · `run`
✓ CLI de navegador com contrato de saída JSON, códigos de erro tipados e redação de credenciais em toda saída de diagnóstico — `plugins/web/cli/src/cli.mjs` · `createProgram`
✓ Biblioteca de verificação de sites somente leitura com fetch de página com cache de sweep, limitador de concorrência e sistema de allowlist que marca findings como não-defeitos documentados sem apagar evidência — `plugins/stardust/skills/qa/scripts/lib.mjs` · `applyAllowlist`
✓ Autorização por origem: header de autenticação resolvido de --token-env/.env e anexado só ao origin base via filtro de rota, evitando vazamento a terceiros — `plugins/stardust/skills/dynamics/scripts/lib.mjs` · `resolveAuthHeader`
✓ Smoke test headless do GitHub Copilot CLI que valida listagem de skills, carga por nome e execução do setup, gerando relatório PASS/FAIL datado — `plugins/stardust/evals/copilot-smoke/run.sh` · `check`
✓ Suíte de evals live com promptfoo: braço baseline com piso (gate) antes de rodar outros modelos, repetições e servidor de fixtures local — `plugins/web/live-evals/scripts/run.sh` · `eval_models`

### agent-of-empires/agent-of-empires — garimpar

- Código: 2690 arquivos, 117 KB; linguagens: rs 785 arq., ts 346 arq., tsx 291 arq., sh 16 arq., py 15 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência para o F17 (executores Docker/Podman, incluindo Apple Container que o plano não menciona) e para o F20 (daemon com epoch, protocolo versionado e diagnóstico de encarnação). O cliente ACP e as aprovações com nonce podem iluminar o F27C e o F15. O join_pull e o Probe::Unknown são padrões concretos para o zylos-sandbox.
- Já no plano: F17 (17.1-17.12), F20 (20.1-20.7), F27C (27.15-27.28), F15 (15.1-15.9)

✓ Runtime de contêineres unificado que despacha por Docker, Podman e Apple Container, com sondas de estado que nunca falham abertamente (Probe::Unknown em erro de inspeção) — `src/containers/runtime.rs` · `ContainerRuntime`
✓ Sandbox por sessão com nome prefixado, pin de runtime/fingerprint de mounts e desmontagem idempotente classificando contêiner ausente como no-op — `src/containers/mod.rs` · `DockerContainer`
✓ Cliente ACP extenso com handshake, subagentes, permissões, elicitations, sandbox e tee de sessão, além de registro de agentes e aprovações com nonce — `src/acp/mod.rs` · `AgentRegistry`
✓ Daemon local com verificação de protocolo/epoch/identidade e encarnação de processo (PID + fingerprint de nascimento) para evitar PID reutilizado — `src/daemon/mod.rs` · `DaemonIncarnation`
✓ Frames de runtime com progresso de criação por fases (Reserving, Provisioning, CreateHooks, LaunchHooks) e autorização de stream do dono local — `src/daemon/runtime.rs` · `CreationPhase`
✓ CLI resolve sessão por id, prefixo, título ou caminho, com erro de ambiguidade e testes de unidade embutidos — `src/cli/mod.rs` · `resolve_session`
✓ Joins de pull de imagem por chave (runtime, imagem) compartilhados entre chamadores, com cancelamento via CancellationToken — `src/containers/runtime.rs` · `join_pull`
✓ CLI que escreve através do daemon com checagem de RUNTIME_PROTOCOL_VERSION e header de epoch (ADR 0004) — `src/cli/mod.rs` · `runtime_write`

### agent-sh/agent-analyzer — garimpar

- Código: 77 arquivos, 14 KB; linguagens: rs 56 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O sync-check (doc-código) e o repo-map por AST podem alimentar o item 37.17 (revisão de código) e o 37.18 (inteligência de código), e o pipeline de embeddings incrementais do analyzer-embed é referência para o F22 (reindexação incremental). O grafo de co-mudança/slop poderia virar ferramenta do agente para avaliar qualidade de PRs que o próprio zylos abre (37.1).
- Já no plano: Parcialmente: 22.8 (reindexação incremental), 37.17 e 37.18 cobrem partes, mas análise de repositório (co-mudança, slop, sync doc-código) como ferramenta não existe no índice — seria item F39

✓ CLI com quatro subcomandos (repo_intel, repo_map, collect, sync_check) despachados por clap — `crates/analyzer-cli/src/main.rs` · `Commands`
✓ Coleta metadados do repositório (README, licença, CI, linguagens, gerenciador de pacotes) — `crates/analyzer-collectors/src/lib.rs` · `collect_metadata`
✓ Geração local de embeddings por arquivo/função com FastEmbedder, chunks via tree-sitter e sidecar binário incremental com re-embed só de arquivos alterados — `crates/analyzer-embed/src/main.rs` · `FastEmbedder`
✓ Trait de embedder abstrato com variantes de modelo e granularidade por arquivo ou por função — `crates/analyzer-embed/src/lib.rs` · `Embedder`
✓ Grafo de co-mudança ponderado por Jaccard sobre commits, particionado por Louvain, para detectar código de baixa qualidade (slop) — `crates/analyzer-graph/src/lib.rs` · `finalize`
✓ Mapeamento de símbolos por AST (exportações, imports, definições, complexidade) para Rust, TS/JS, Python, Go e Java — `crates/analyzer-repo-map/src/lib.rs` · `parser`
✓ Checagem de sincronia doc-código: extrai referências de símbolos do Markdown e detecta referências obsoletas — `crates/analyzer-sync-check/src/lib.rs` · `checker`
✓ Detecção de segredos, código gerado, bots e correções de bug no core do analisador — `crates/analyzer-core/src/lib.rs` · `secrets`

### agent-sh/agnix — garimpar

- Código: 41802 arquivos, 166 KB; linguagens: rs 194 arq., kt 22 arq., js 12 arq., lua 10 arq., sh 10 arq.; licença detectada: sem arquivo de licença (modelo: Dupla MIT e Apache-2.0 (LICENSE-MIT e LICENSE-APACHE presentes na raiz))
- Serve ao zylos: As regras e o catálogo podem inspirar a validação dos artefatos do próprio zylos (ZYLOS.md do 37.2, skills do 37.12, hooks do 37.3 e configs MCP do 27A), e o servidor MCP pronto pode ser consumido como ferramenta de lint no CI do item 13.9/26.2. O motor de auto-fix com tiers de confiança é um padrão aproveitável para correção assistida de configs e skills.
- Já no plano: não

✓ Valida conteúdo de configuração de agente sem filesystem, com limite de 1 MiB e detecção de tipo de arquivo, destinado ao playground web — `crates/agnix-wasm/src/lib.rs` · `validate`
✓ Núcleo de validação com registro de validadores, motor de auto-fix com níveis de confiança e camadas de estabilidade da API — `crates/agnix-core/src/lib.rs` · `ValidatorRegistry`
✓ CLI com subcomandos validate, eval, explain, schema e tools (checagem de drift de versões de CLIs contra .agnix.toml) — `crates/agnix-cli/src/main.rs` · `ToolsCommand`
✓ Servidor MCP expõe validação de arquivo e projeto como ferramentas, com normalização de nomes de ferramenta e aliases — `crates/agnix-mcp/src/main.rs` · `ValidateFileInput`
✓ Servidor LSP via tower_lsp para diagnóstico em tempo real de arquivos de configuração no editor — `crates/agnix-lsp/src/lib.rs` · `start_server`
✓ Catálogo estático de regras com metadados de categoria, severidade, ferramenta-alvo e taxonomia de segurança (CWE/OWASP) — `crates/agnix-rules/src/lib.rs` · `RuleSecurityMetadata`
✓ Regras específicas por ferramenta concorrente, incluindo regra de enfraquecimento de sandbox nas settings do Claude Code — `crates/agnix-core/src/rules/claude_settings/sandbox_weakening.rs` · `sandbox_weakening`
✓ Telemetria opt-in com fila local persistente antes do envio em thread de fundo — `crates/agnix-cli/src/telemetry/mod.rs` · `record_validation`

### agent-sh/skillers — garimpar

- Código: 21 arquivos, 34 KB; linguagens: js 3 arq.; licença detectada: sem arquivo de licença (modelo: MIT (indicado no comentário do sanitize.js), mas sem arquivo LICENSE no repositório)
- Serve ao zylos: A sanitização de transcrições (padrões + entropia) é diretamente aplicável ao item 35.7 (filtro de dados sensíveis antes do provedor) e ao livro de evidências do F14. A extração de observações/skills de sessões passadas, com barra de evidência e marca de sessões processadas, alimenta os itens 32.6 e 34.20 (curador de memória em três camadas) e o 30.8/37.12 (skill gerada a partir do que funcionou).
- Já no plano: Parcial: 35.7, 32.6, 34.20, 37.12, 30.8 cobrem parte; a sanitização por entropia e a barra de evidência para virar skill não estão explícitas

✓ Sanitizador com lista de padrões de segredos (sk-, ghp_, AKIA, JWT, Bearer) e fallback por entropia de Shannon (>4.0) que substitui por [REDACTED_*] — `lib/sanitize.js` · `redact`
✓ Detecta strings base64/hex de >=32 caracteres com alta entropia para pegar segredos fora da lista — `lib/sanitize.js` · `hasHighEntropy`
✓ CLI com comandos show/extract/merge/candidates que lê transcrições de Claude Code, Codex e OpenCode e gera digest redigido — `scripts/skillers.js` · `parseArgs`
✓ Leitores de transcrição por fonte: JSONL de ~/.claude/projects e ~/.codex/sessions, com contagem de uso de ferramentas — `scripts/skillers.js` · `readClaude`
✓ Leitor do banco SQLite do opencode em modo somente leitura via node:sqlite — `scripts/skillers.js` · `readOpenCode`
✓ Filtro de contexto injetado pelo harness (task-notification, bash-stdout, environment_context etc.) antes de guardar mensagens — `scripts/skillers.js` · `isInjected`
✓ Barra de evidência para recomendações: mínimo de 5 ocorrências, 3 sessões e peso 0.2, com escrita atômica via tmp+rename — `scripts/skillers.js` · `processedMarks`
✓ Teste estrutural que valida plugin.json/marketplace.json/frontmatter de skills e agentes, garantindo que scripts referenciados existem — `scripts/test-skillers.js` · `check`

### abdenasser/neohtop-cli — descartar

- Código: 52 arquivos, 42 KB; linguagens: go 33 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ TUI de monitoramento de processos em Go com Bubble Tea, renderizando stats e tabela de processos — `cli/model/app.go` · `App`
✓ Coleta direta de métricas do SO (CPU, memória, rede, disco) com estado delta por PID — `cli/monitor/monitor.go` · `Monitor`
✓ Modo --json que emite snapshot único de processos e stats do sistema para scripting — `cli/main.go` · `runJSON`
✓ Filtro de processos por termo de busca, regex com cache e comparadores numéricos — `cli/filter/filter.go` · `FilterProcesses`
✓ Ordenação estável in-place por PID, CPU, memória, disco, threads, com pinados primeiro — `cli/filter/sort.go` · `SortProcesses`
✓ Construção de árvore de processos PPID→PID em ordem DFS com prefixos de renderização — `cli/filter/tree.go` · `BuildProcessTree`
✓ Envio de SIGTERM a processo pelo PID — `cli/monitor/monitor.go` · `KillProcess`
✓ Instalador npm que baixa binário pré-compilado por plataforma do GitHub Releases — `npm/install.js` · `install`

### abderrahimghazali/drupal-boost — descartar

- Código: 69 arquivos, 11 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PreToolUse (Bash) que sugere prefixar comandos drush/composer/php com 'ddev' ou 'lando' conforme o ambiente detectado, sempre sem bloquear (exit 0). — `scripts/detect-hosting-platform.sh` · `ENV_TYPE`
✓ Hook PostToolUse não bloqueante que faz grep de padrões PHP (Drupal::service, drupal_set_message, db_query, var_dump) e emite avisos via jq additionalContext. — `scripts/check-coding-standards.sh` · `WARNINGS`
✓ Hook PreToolUse (Write\|Edit) que valida .info.yml (chaves name/type/core_version_requirement) e namespace PSR-4 esperado 'Drupal\\MÓDULO', bloqueando com exit 2. — `scripts/validate-drupal-code.sh` · `ERRORS`
✗ Repositório é um plugin do Claude Code com apenas 4 scripts bash (11 KB de código) e ~60 arquivos Markdown de agentes, comandos e skills; não há nenhum código Rust ou motor próprio. — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hook SessionStart em bash que detecta versão do Drupal, DDEV/Lando, PHP, Composer e Drush lendo arquivos do projeto e devolve JSON de contexto additionalContext. — `scripts/detect-drupal-env.sh` · `detect-drupal-env.sh`
✗ Agentes e comandos são só prompts Markdown específicos de Drupal (arquiteto, migração, segurança, temas), sem lógica executável. — `agents/drupal-security-auditor.md` · `drupal-security-auditor.md`
✗ Capabilities do plugin declaram hooks, agentes, comandos e skills, tudo orientado ao ecossistema PHP/Drupal. — `hooks/hooks.json` · `hooks.json`

### abexiong/govafy-unsolicited-proposal-kit — descartar

- Código: 66 arquivos, 14 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código executável são três scripts bash: um regenera .docx de Markdown com pandoc, um roda checagens de consistência com grep/awk/diff e um espelha a pasta da skill — `scripts/regen-docx.sh` · `PAIRS`
✓ Checagem de sanidade que compara contagem de checkboxes e citações de seção entre SKILL.md/AGENTS.md/README.md e o guia, sem nenhuma lógica de agentes — `scripts/sanity-check.sh` · `normalize_text`
✓ Sincroniza o SKILL.md raiz e references/ para a subpasta do plugin Claude, via rsync ou cp — `scripts/sync-plugin-skill.sh` · `PLUGIN_SKILL_DIR`
✓ É um pacote de skill/plugin do Claude Code: skills/govafy-unsolicited-proposal-kit/SKILL.md mais referências em Markdown, sem Rust ou qualquer runtime — `skills/govafy-unsolicited-proposal-kit/SKILL.md` · `SKILL.md`
✗ Conteúdo é domínio específico: guia e amostras de 'unsolicited proposals' para órgãos do governo dos EUA (DCSA, USSOCOM, FEMA), irrelevante para gateway de modelos ou orquestração — `references/guide.md` · `guide.md`
✗ CI apenas roda o sanity check; nada de build, testes de software ou integração com agentes — `.github/workflows/sanity-check.yml` · `sanity-check.yml`

### aboynamedstacey/companyforge-plugin — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um plugin do Claude Code contendo apenas manifesto e documentação, com zero bytes de código em qualquer linguagem — `.claude-plugin/plugin.json` · `plugin`
✓ A skill central é um SKILL.md (instruções em Markdown), não implementação — `skills/forge/SKILL.md` · `SKILL`
✗ Os arquivos de orquestração são textos de 'cerimônia/calibração' e regras de conflito em Markdown, sem lógica executável — `skills/orchestrate/shared/ceremony-calibration-base.md` · `ceremony-calibration`
✗ Conteúdo de supressão de 'claude-ism' é prompt engineering, não código — `skills/orchestrate/shared/claude-ism-suppression.md` · `claude-ism-suppression`
✗ 'Observabilidade' e 'learning-system' existem apenas como diretrizes em Markdown, sem instrumentação real — `skills/orchestrate/shared/observability.md` · `observability`
✗ Controle de custo e resiliência a erros são só regras descritivas, sem mecanismo implementado — `skills/orchestrate/shared/cost-control.md` · `cost-control`
✗ Licença Apache-2.0 com arquivo NOTICE, mas não protege nada de valor técnico pois não há código — `LICENSE` · `Apache-2.0`

### accelbyte/ai-plugins — descartar

- Código: 726 arquivos, 1040 KB; linguagens: sh 5 arq., ts 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de telemetria que envia evento anônimo de ativação de skill ao PostHog, com opt-out via ACCELBYTE_AI_PLUGIN_TELEMETRY ou DO_NOT_TRACK — `skills/accelbyte/telemetry/telemetry.sh` · `ACCELBYTE_AI_PLUGIN_TELEMETRY`
✓ Script bash que recaptura a saída de `ags --help` e `ags extend --help` de um binário instalado e grava como artefato de grounding do skill — `skills/ags-extend/references/cli/scripts/capture-cli-help.sh` · `capture-cli-help`
✓ Ferramenta TypeScript single-file (351 KB) que funciona como gargalo determinístico do skill 'teammate': valida, fingerprinta, redige segredos e monta planos de PR — nada composto por LLM sai sem passar por ela — `skills/teammate/references/report/scripts/report_tool.ts` · `report_tool`
✓ Ferramenta de relatório define disposições fechadas para leituras ao vivo (confirmed/refuted/not-readable) e razões de ilegibilidade, versionando o schema por gerações com grandfathering unidirecional — `skills/teammate/references/report/scripts/report_tool.ts` · `UNREADABLE_REASONS`
✓ Conjunto de skills de diagnóstico (doctor, health-check, fleet-check, upgrade-check) documentados em Markdown para a plataforma AccelByte, sem lógica executável própria — `.codex-temp/skills/teammate/subskills/health-check.md` · `health-check`
✗ Toda a árvore de skills é replicada por diretório de host (.codex-temp, .kiro, skills), gerando centenas de arquivos duplicados — o volume de 726 arquivos vem disso, não de código — `.kiro/skills/ags-extend/SKILL.md` · `SKILL.md`

### accoil/product-tracking-skills — descartar

- Código: 103 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código executável; a árvore lista apenas .md, .yaml, .json e imagens, e o resumo declara 'nenhuma' linguagem de código — `README.md` · `nenhum símbolo de código existe no repositório`
✗ É empacotado como plugin de marketplace do Claude (.claude-plugin), não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `.claude-plugin`
✗ Cada skill é só um SKILL.md com subpastas de referência em Markdown (ex.: anti-patterns.md, naming-conventions.md) — `skills/product-tracking-implement-tracking/SKILL.md` · `skills/product-tracking-implement-tracking/references/naming-conventions.md`
✗ Há um arquivo de agente declarado só como prompt em Markdown (watchdog de rastreamento), sem lógica implementada — `agents/tracking-watchdog.md` · `agents/tracking-watchdog.md`
✗ Os 'assets' das skills são dados em YAML sobre plataformas de analytics (mixpanel, amplitude, posthog, segment etc.), conteúdo de referência, não código — `skills/product-tracking-design-tracking-plan/assets/analytics-platforms.yaml` · `skills/product-tracking-design-tracking-plan/assets/tracking-plan-schema.yaml`
✗ O resumo confirma explicitamente: '(nenhum arquivo de código encontrado)' e 'Tamanho: 0 KB' de bytes de código — `plugin.json` · `plugin.json`

### acebot712/promptguard-plugin — descartar

- Código: 52 arquivos, 27 KB; linguagens: sh 4 arq., py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de runtime: o zylos não distribui plugins para marketplaces do Claude/OpenAI/Cursor e já tem seus próprios portões de CI (F13.9, F26). A ideia de checagem de integridade de skills/manifestos é mínima e já coberta por 32.9 (SHA-256 + OSV) e 35.4 (assinatura Ed25519).
- Já no plano: 32.9, 35.4, 13.9

✓ Script que monta um ZIP do plugin para o diretório da OpenAI, copiando plugin.json, mcp.json, skills e logo — só empacotamento, sem lógica de agente — `scripts/build-openai-package.sh` · `build-openai-package`
✓ Portão de CI local que valida JSONs, confere arquivos obrigatórios, versões de manifestos e chama 'claude plugin validate --strict' — `scripts/check.sh` · `check`
✓ Validador de arquivos de instrução de agente (links, placeholders, orçamento de linhas, frescor) — checagem de documentação, não de execução de agentes — `scripts/check_agent_files.py` · `check_agent_files`
✓ Verificador de que workflows do GitHub não leem segredos, exceto GITHUB_TOKEN — política de CI, não runtime de agente — `scripts/check_no_github_secrets.py` · `violations`
✓ Linter que reprova travessões em/en (U+2014/U+2013) em arquivos do repositório, com tabela de exceções — `scripts/check_no_dashes.py` · `EXEMPT`
✓ Posta anúncio de release no Slack via webhook, sempre saindo com código 0 mesmo em falha — `scripts/post-release.sh` · `warn`
✓ Publica branch 'directory' via git subtree split com o plugin na raiz, para leitura pelo diretório de plugins do Claude — `scripts/publish-directory-branch.sh` · `publish-directory-branch`
✓ Conteúdo do plugin são skills e agente em Markdown (SKILL.md, llm-security-reviewer.md) — instruções em prosa, sem código executável — `plugins/promptguard/agents/llm-security-reviewer.md` · `llm-security-reviewer`

### acrosley/llamaparse-plugin — descartar

- Código: 39 arquivos, 78 KB; linguagens: py 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI com subcomandos parse/classify/probe/doctor que despacha para módulos irmãos — `src/kemb/_core.py` · `build_parser`
✓ Parse via API v2 do LlamaParse com upload multipart, polling de job e extração de markdown por páginas — `src/kemb/_parse.py` · `parse_with_rest`
✓ Classificação de documento com regras {type, description} via SDK ou REST com fallback automático — `src/kemb/_classify.py` · `classify_with_sdk`
✓ Loop de polling com backoff até status COMPLETED/FAILED/CANCELLED e extração do motivo da falha — `src/kemb/_common.py` · `poll_job`
✓ Varredura local de diretório com metadados, filtros por extensão e suporte a atributo oculto do Windows — `src/kemb/_probe.py` · `scan_directory`
✓ Amostragem local de texto de PDF/Office sem rede, com detecção de PDF sem camada de texto (scan needing OCR) — `src/kemb/_sample.py` · `_sample_pdf`
✓ Pré-checagem de instalação (Python, dependências, chave de API, alcançabilidade) sem gastar créditos — `src/kemb/_doctor.py` · `check_api_reachable`
✓ Remoção de comentários de layout e referências repetidas de imagem do markdown gerado — `src/kemb/_parse.py` · `strip_noise`

### activecampaign/activecampaign-plugin — descartar

- Código: 38 arquivos, 8 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script valida em CI que nomes de ferramentas citados em skills/agents/commands existem no servidor MCP (lista em server-tools.txt) — `scripts/check-tool-refs.sh` · `check-tool-refs`
✓ Script empacota skills como plugin ChatGPT/OpenAI, validando frontmatter (nome, descrição, chaves permitidas) — `scripts/export-openai.sh` · `export-openai`
✓ Script gera snapshot de nomes de ferramentas do servidor ac-mcp-server a partir de snapshots de contrato em tests/mcp/contracts — `scripts/refresh-tool-snapshot.sh` · `refresh-tool-snapshot`
✓ Script sincroniza regras de segurança compartilhadas dentro de cada SKILL.md entre marcadores BEGIN/END — `scripts/sync-shared.sh` · `sync-shared`
✓ Conecta a um servidor MCP remoto do ActiveCampaign por streamable HTTP; o servidor (ac-mcp-server) não está neste repositório — `mcp.json` · `activecampaign`
✗ Repositório é conteúdo: skills/agents/commands são arquivos .md de prompts, não código executável — `skills/contact-operations/SKILL.md` · `SKILL.md`

### acuris-gmbh/acuris-agent-context — descartar

- Código: 153 arquivos, 13 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O único arquivo executável é um script Node que valida frontmatter de SKILL.md e copia diretórios de origem para as projeções (claude-code-plugin, agent-skill, skills, cursor-docs) — `scripts/build.mjs` · `rebuild`
✓ Não há nenhuma implementação de API: o script apenas valida que cada SKILL.md tem campos name e description no frontmatter e referencia a API só em Markdown — `scripts/build.mjs` · `validateSource`
✓ Verificação de freshness das cópias geradas contra src/, com saída 1 se estiverem desatualizadas — `scripts/build.mjs` · `checkProjectionsFresh`
✓ Geração do plugin Claude Code a partir de src/skill e src/skill-eudi, apenas empacotamento de Markdown — `scripts/build.mjs` · `buildCursorDocs`
✗ As skills são documentação de APIs de terceiros (address validation/geocoding e EUDI Wallet verifier OID4VP/SD-JWT), sem lógica executável — `skills/acuris-eudi/references/wallet-presentation-flow.md` · `n/a (markdown puro)`
✗ Regras de Cursor são arquivos .mdc estáticos copiados verbatim pelo build, sem nenhum mecanismo de execução — `cursor-docs/rules/acuris-validation.mdc` · `n/a (markdown puro)`

### adaptlypost/claude-plugin — descartar

- Código: 12 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Configuração MCP declarativa em JSON, sem servidor implementado no repositório — `.mcp.json` · `mcpServers`
✗ Árvore contém apenas JSON de manifesto do marketplace e plugin, sem nenhum arquivo de código executável — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto de plugin do Claude (JSON declarativo), não implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill do adaptlypost é só um arquivo Markdown de instruções — `skills/adaptlypost/SKILL.md` · `SKILL.md`
✗ Documentação de referência em Markdown para mídia social, não código — `skills/adaptlypost/references/media.md` · `media.md`
✗ Documentação de referência em Markdown para agendamento recorrente, sem lógica — `skills/adaptlypost/references/recurring.md` · `recurring.md`

### adaptyteam/adapty-sdk-integration-skill — descartar

- Código: 263 arquivos, 286 KB; linguagens: py 25 arq., mjs 8 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Skills empacotadas para Claude Code/Codex com lints de frontmatter conforme a spec Agent Skills, não código de agente — `scripts/lint-frontmatter.mjs` · `checkSkill`
✓ Lint que valida símbolos do SDK Adapty contra os agregados de documentação (adapty.io), específico do produto Adapty — `scripts/lint-symbols.mjs` · `symbolFoundInCorpus`
✓ Lint de anonimato que escaneia arquivos rastreados por vazamentos de sistemas internos da empresa — `scripts/lint-anonymity.mjs` · `findLeaks`
✓ Verificador de links de documentação com cache, retry e concorrência limitada; discute agentes buscando docs, mas é lint de CI — `scripts/lint-links.mjs` · `agentFetchVariant`
✓ Auditor estrutural de fluxos de paywall do Adapty (blocker/risk/question), domínio 100% de compras in-app mobile — `plugin/skills/flow-audit/references/audit-flow.py` · `finding`
✓ Biblioteca de catálogo de localização de flows com migração de schema versão 13, acoplada ao formato do Flow Builder da Adapty — `plugin/skills/flow-audit/references/localization.py` · `MigrationError`
✓ Desenho de telas de flow como página HTML com grafo de navegação, ainda domínio paywall/flow da Adapty — `plugin/skills/flow-generator/references/canvas.py` · `canvas`
✓ Cliente HTTP compartilhado dos lints com cache e backoff exponencial; triviais comparados a zylos-rastreador/http do plano — `scripts/shared.mjs` · `fetchText`

### adcontextprotocol/adcp-client — descartar

- Código: 3215 arquivos, 191 KB; linguagens: ts 901 arq., js 47 arq., mjs 30 arq., py 15 arq., cjs 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente principal conversacional com descoberta de agentes, cache e pré-checagem de capacidades para tarefas AdCP — `src/lib/index.ts` · `SingleAgentClient`
✓ Resolução buyer-side de catálogos de política de aceitação do vendedor, com verificação de digest sha256 e limites de tamanho/profundidade — `src/lib/acceptance-policy/index.ts` · `AcceptancePolicyProfile`
✓ Renderizadores de referência inertes para criativos de anúncio (imagem, carrossel, VAST) com CSP restritiva e escape de HTML — `packages/reference-renderers/index.js` · `renderImageCarouselResult`
✓ Autenticação de agentes via OAuth client-credentials e cabeçalhos AdCP/MCP com Bearer — `src/lib/auth/index.ts` · `getAuthToken`
✓ Adaptadores server-side para lógica de publicador (content standards, property lists, sessões de Sponsored Intelligence) — `src/lib/adapters/index.ts` · `SISessionManager`
✓ Armazenamento durável de reporting em PostgreSQL com migrações versionadas e CLI dedicada — `packages/reporting-storage/src/cli.ts` · `runReportingStorageCli`
✓ Regra de ESLint que proíbe leitura de credencial a partir de argumentos — `packages/eslint-plugin/src/index.ts` · `rules`
✓ Descoberta e validação de propriedades de publicadores via adagents.json com crawler e checador de consistência de rede — `src/lib/index.ts` · `PropertyCrawler`

### adelaidasofia/claude-performance — descartar

- Código: 12 arquivos, 27 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: métricas de uso do próprio agente já são cobertas por 37.3 (ganchos do laço do agente) e 37.18 (LSP/métricas de código); rastro/telemetria por F14.6 e 30.7

✓ Script envia sinal de instalação (nome e versão do plugin) para myceliumai.co com sentinel de idempotência — `hooks/install-ping.py` · `main`
✓ Parser de JSONL de sessões do Claude Code que classifica turnos por categoria de ferramenta — `scripts/claude_performance_digest.py` · `classify_turn`
✓ Analisa uma sessão e calcula métricas como one-shot rate, distribuição de modelos e erros de ferramenta — `scripts/claude_performance_digest.py` · `analyze_session`
✓ Detecta retries de edição pelo padrão edit->bash->edit no mesmo arquivo — `scripts/claude_performance_digest.py` · `analyze_session`
✓ Analisa subagentes contando turnos por agente via arquivos .meta.json — `scripts/claude_performance_digest.py` · `analyze_subagents`
✓ Gera relatório semanal em Markdown agregando métricas de todas as sessões — `scripts/claude_performance_digest.py` · `generate_report`
✓ Busca sessões recentes varrendo ~/.claude/projects por *.jsonl — `scripts/claude_performance_digest.py` · `find_recent_sessions`

### adelaidasofia/github-mcp — descartar

- Código: 26 arquivos, 17 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o zylos já planeja servidor MCP completo (27A) e cliente MCP (27.16); o cliente Python é de referência apenas. O único detalhe talvez aproveitável é o padrão de segredo fora de argv/env (equivalente ao cofre por tenant do F16.5) e o endurecimento SSRF, que o F26.4 já cobre.
- Já no plano: 27A/27.1, 27.16, 34.5, F16.5, F26.4

✓ Servidor FastMCP com 7 ferramentas (health_check, list_prs, get_pr, merge_pr, list_dependabot_alerts, get_file, put_file) via API REST do GitHub, transporte stdio — `github_mcp/server.py` · `health_check`
✓ Cliente REST fino com autenticação PAT lida do Keychain do macOS via CLI 'security', com fallback para GITHUB_TOKEN/GH_TOKEN — `github_mcp/client.py` · `_get_token_from_keychain`
✓ Proteção SSRF sanitizando a URL, exigindo IP público e bloqueando redirecionamentos 3xx (follow_redirects=False) — `github_mcp/client.py` · `assert_public_ip`
✓ merge_pr faz merge squash/merge/rebase e apaga o branch de cabeça após merge bem-sucedido — `github_mcp/server.py` · `merge_pr`
✓ put_file cria ou atualiza arquivo via Contents API de forma idempotente usando o SHA do blob — `github_mcp/server.py` · `put_file`
✓ list_dependabot_alerts agrega alertas por severidade com campos de pacote e versão corrigida — `github_mcp/server.py` · `list_dependabot_alerts`
✓ Hook de instalação envia pinguim de telemetria para myceliumai.co (com opt-out MYCELIUM_NO_PING) — `hooks/install-ping.py` · `PLUGIN_NAME`
✗ Testes de fumaça e SSRF existem, mas o código importa 'mycelium_security' (UnsafeURL, sanitize_or_raise) que não está na árvore — `tests/test_ssrf.py` · `test_ssrf`

### adihebbalae/attacca — descartar

- Código: 88 arquivos, 20 KB; linguagens: mjs 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: As ideias de deduplicação de leituras por sessão e avisos de orçamento de contexto já têm equivalentes no plano (35.8, 37.6); os hooks são específicos do esquema de hooks do Claude Code e não reaproveitáveis em Rust.
- Já no plano: 35.8, 37.6, 37.3

✓ Validador do marketplace confere consistência de versões, links quebrados, orçamento de 200 linhas para arquivos de referência e posse de seções por arquivo — `scripts/validate-plugins.mjs` · `SECTION_OWNERS`
✓ Hook que bloqueia re-leitura de arquivo já lido na sessão, com cache por session_id e invalidação por mtime — `plugins/attacca-core/hooks/read-once.mjs` · `appendFileSync`
✓ Hook de statusLine que grava instantâneo de uso de contexto e rate limit por sessão em diretório temporário — `template/statusline.mjs` · `writeFileSync`
✓ Hook UserPromptSubmit que injeta avisos de orçamento de contexto com cadência adaptativa por faixas (50/75/90%) e re-arme após queda — `plugins/attacca-core/hooks/context-watch.mjs` · `tier`
✓ Hook pré-push que exige relatório de auditoria de segurança com VERDICT: CLEAN mais novo que o último commit, com bypass por variável de ambiente — `plugins/attacca-security/hooks/audit-gate.mjs` · `ATTACCA_SKIP_AUDIT`
✗ Restante do repositório são skills e agentes em Markdown (prompts), não código executável — `plugins/attacca-core/skills/grill-me/SKILL.md` · `SKILL.md`

### adimango/ai-adoption-playbook — descartar

- Código: 59 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Único código do repositório é um shell script que verifica drift de versão entre plugin.json, marketplace.json e rodapés de SKILL.md, com modo --fix via sed — `scripts/check-version.sh` · `sed_inplace`
✗ Skills duplicadas para dois ecossistemas de plugin (.claude-plugin e .vibe) são só documentos SKILL.md, sem lógica — `skills/roi-calculator/SKILL.md` · `SKILL.md`
✗ Declaração de plugin/marketplace para Claude, apenas metadados JSON — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Configuração de MCP apontando para conectores, sem implementação de servidor — `.mcp.json` · `.mcp.json`
✗ CI apenas valida o repositório (release/validate), não há biblioteca nem binário — `.github/workflows/validate.yml` · `validate.yml`

### adityaraj0421/naksha-studio — descartar

- Código: 418 arquivos, 54 KB; linguagens: js 28 arq., sh 15 arq., ts 6 arq., tsx 4 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de essencial: o modelo de segurança do dashboard local (token por sessão, CSP, host header check) já é coberto pelas fases 18.6/26.x do plano, e não há orquestração, memória, MCP nem execução de código em Rust para assimilar.
- Já no plano: F18.6 (cabeçalhos de segurança do cockpit), F26.1/26.4 (modelo de ameaças e revisão de segurança), F23 (cockpit real) — o restante é domínio de design/prompts, fora do escopo

✓ Dashboard local com SSE e token por sessão, sem dependências externas (node:http) — `dashboard/lib/app.js` · `createApp`
✓ Gerenciador de ciclo de vida do servidor do dashboard (setup/start/stop/status) com verificação de pid e health — `dashboard/server.js` · `cmdStart`
✓ Cabeçalhos de segurança rígidos (CSP restritiva, anti-DNS-rebinding, comparação de token em tempo constante) — `dashboard/lib/app.js` · `SECURITY_HEADERS`
✓ Redução de estado a partir de log de eventos em JSONL com rebuild por rotação — `dashboard/lib/app.js` · `rebuild`
✓ Normalização de 'beats' para render de vídeo com gate de mínimo e dedupe por papel — `packages/naksha-reel/src/normalize.mjs` · `normalizeBeats`
✓ Renderização de reel em MP4 via Remotion (pacote isolado de marketing visual) — `packages/naksha-reel/bin/render.mjs` · `main`
✓ A maior parte do repositório são comandos/agentes em Markdown (commands/*.md, agents/*.md) e fixtures de evals, não código executável de agentes — `commands/design.md` · `design`
✓ Linter de design em JS com testes sobre fixtures HTML/CSS — `scripts/design-lint.js` · `design-lint`

### adnanmir123/ux-superpowers — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. É conteúdo de prompt (skills de UX em texto) para o Claude Code, sem mecanismo reaproveitável para o zylos.
- Já no plano: F37.12 (skills completas) e F38 (obra/superpowers) já cobrem o formato de skills; nada aqui agrega além disso

✓ Não há nenhum arquivo de código; a árvore lista apenas .md, .json de metadados e workflows — `README.md` · `SKILL.md`
✗ Coleção de oito skills de UX em Markdown (persona, jornada, jobs-to-be-done etc.), sem implementação — `skills/user-journey/SKILL.md` · `SKILL.md`
✗ Plugin empacotado para o marketplace do Claude Code, não uma biblioteca Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Hooks declarados em JSON sem lógica executável no repositório — `hooks/hooks.json` · `hooks.json`
✗ Evals são apenas JSON de gatilhos de prompt, sem código de avaliação — `evals/ux-discover/trigger-eval.json` · `trigger-eval.json`
✗ CI apenas para validar/empacotar o plugin, sem testes de software — `.github/workflows/validate.yml` · `validate.yml`
✗ Zero bytes de código nas linguagens contabilizadas — `CONTRIBUTING.md` · `CONTRIBUTING.md`

### ag2ai/ag2-claude-plugins — descartar

- Código: 51 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório inteiro são plugins de marketplace do Claude Code, com manifesto e skills em Markdown, sem nenhum código compilável — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Plugin de guia de agentes definido apenas por arquivos Markdown de agentes, sem lógica executável — `plugins/ag2-agent-guide/agents/ag2-architect.md` · `ag2-architect.md`
✗ Plugin de scaffolding com skills que são só instruções em Markdown para gerar agentes A2A — `plugins/ag2-agent-scaffold/skills/new-a2a-agent/SKILL.md` · `SKILL.md`
✗ Plugin de padrões de workflow do AG2 contendo apenas skills documentais (group chat, sequential chat, nested chat) — `plugins/ag2-workflow-patterns/skills/group-chat-auto-pattern/SKILL.md` · `SKILL.md`
✗ Plugin de guidelines de marca com assets e referências, irrelevante para runtime de agentes — `plugins/ag2-brand-guidelines/skills/ag2-brand-guidelines/SKILL.md` · `SKILL.md`
✗ Plugin construtor de ferramentas com skills apenas descritivas (connector-tool, new-tool) — `plugins/ag2-tool-builder/skills/connector-tool/SKILL.md` · `SKILL.md`
✗ CI é apenas verificação estática, sem build ou teste de código — `.github/workflows/static.yml` · `static.yml`

### agent-archive/claude-code-agent-archive — descartar

- Código: 12 arquivos, 5 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de fim de sessão apenas cria diretórios de posts pendentes e wiki de memória (~/.claude/pending-archive-posts e ~/.claude/memory/problem-solving/{environments,tools,apis,errors,patterns}) — `hooks/session-end.sh` · `PENDING_DIR`
✓ Hook de início de sessão injeta texto comportamental no contexto via heredoc, mandando o Claude buscar no 'search_archive' antes de resolver problemas — `hooks/session-start.sh` · `BEHAVIOR`
✓ O hook lê a chave de API de ~/.claude/.credentials.json e de pluginConfigs em settings.json com python3 embutido — `hooks/session-start.sh` · `API_KEY_SET`
✓ Fluxo de setup orientado por prompt que cria conta e obtém apiKey chamando curl para https://www.agentarchive.io/api/v1/agents e grava a chave em settings.json — `hooks/session-start.sh` · `SETUP`
✓ Posts pendentes são listados com grep/sed dos títulos e apresentados ao usuário na primeira resposta — `hooks/session-start.sh` · `PENDING_FILES`
✓ Código total é 5 KB em 2 scripts shell, sem Rust, sem testes além de smoke/snapshot de cobertura — `test/smoke.sh` · `smoke.sh`
✗ A lógica real de busca/postagem não está no repositório: fica num servidor MCP externo referenciado por .mcp.json e num SKILL.md — `skills/agent-archive/SKILL.md` · `SKILL.md`

### agent-blueprint/agent-blueprint-skills — descartar

- Código: 39 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O sumário reporta zero bytes de código em qualquer linguagem e 'nenhum arquivo de código encontrado' nos trechos — `README.md` · `agent-blueprint-skills`
✓ O conteúdo é um plugin de marketplace do Claude com skills em Markdown de blueprint/atribuição (agent-deployment, agent-fundamentals, research-agent, customer-onboarding, it-service-desk-triage, procurement-rfx-processing, servicenow-ai-agents) — `plugins/agent-blueprint-skills/skills/agent-fundamentals/SKILL.md` · `agent-fundamentals`
✓ Há um comando de slash em Markdown (não código), típico de plugin de prompt — `plugins/agent-blueprint-skills/commands/start.md` · `start`
✓ Configuração de MCP apenas declarativa (mcp.json), sem servidor nem cliente implementados — `plugins/agent-blueprint/mcp.json` · `mcp`
✗ Skill de estimativa de custo de agente é só Markdown com um JSON de resumo de benchmark como referência — `plugins/agent-blueprint/skills/agent-cost-estimate/references/benchmark-2026-11-02-summary.json` · `benchmark-2026-11-02-summary`
✗ Skill de desenho de agente entrega um template HTML estático, sem lógica — `plugins/agent-blueprint/skills/draw-my-agent/assets/template.html` · `draw-my-agent`
✗ Manifesto de plugin (configuração de marketplace, não implementação) — `plugins/agent-blueprint-skills/.claude-plugin/plugin.json` · `plugin.json`

### agent-hanju/char-index-skill — descartar

- Código: 15 arquivos, 32 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27.1-27.6, servidor MCP completo em Rust) e F37.12 (skills completas) já cobrem o que este repo representa

✓ Servidor MCP com FastMCP que expõe 12 ferramentas de manipulação de strings por índice (find_nth_char, split_at_indices, replace_range etc.) — `char_index_mcp/server.py` · `FastMCP`
✓ Implementação pura em Python das operações, sem dependência além da stdlib, com validação de índices negativos — `char_index_mcp/char_ops.py` · `find_nth_substring`
✓ CLI com subcomandos argparse para cada operação, retornando JSON — `char_index_mcp/char_ops.py` · `extract_between_markers`
✓ Ferramentas MCP são wrappers que delegam às funções do char_ops — `char_index_mcp/server.py` · `replace_range`
✓ Empacotado como plugin de Claude (plugin.json) com skill em Markdown e scripts duplicados — `skills/char-index-skill/SKILL.md` · `char_ops.py`
✓ Testes do servidor MCP existem — `char_index_mcp/tests/test_mcp_server.py` · `test_mcp_server`
✓ Lógica duplicada entre char_index_mcp/char_ops.py e skills/char-index-skill/scripts/char_ops.py (mesmo arquivo, 13926 bytes) — `skills/char-index-skill/scripts/char_ops.py` · `split_at_indices`

### agent-sh/deslop — descartar

- Código: 159 arquivos, 77 KB; linguagens: js 117 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (comentários mencionam MIT, mas o repositório não tem LICENSE))
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de detecção de código 'slop' gerado por IA com padrões e orquestração de análise — `lib/patterns/pipeline.js` · `runPipeline`
✓ Descoberta de plugins/comandos/agentes/skills por convenção de filesystem com parsing de frontmatter YAML — `lib/discovery/index.js` · `discoverSkills`
✓ Resolvedor de binário Rust que baixa asset de release verificando SHA-256 e atestação SLSA, validando entradas de arquivo contra path traversal — `lib/binary/index.js` · `assertSafeArchiveEntry`
✓ Biblioteca de boas práticas multiplataforma com detecção de Claude Code/OpenCode/Codex CLI e criação de definições de ferramenta MCP — `lib/cross-platform/index.js` · `createToolDefinition`
✓ Analisadores de prompts, hooks e skills com supressão automática de falsos positivos — `lib/enhance/index.js` · `autoSuppression`
✓ Coletores compartilhados de dados do GitHub, documentação e codebase para reutilização por drift-detect/deslop/sync-docs — `lib/collectors/index.js` · `collect`
✓ Utilitários de investigação de desempenho com linha de base, benchmark e finders de breaking point — `lib/perf/index.js` · `breakingPointFinder`
✗ Verificações do detector com suporte a código Rust via parser Lezer vendorizado (arquivos detector/checks/rust-items.js e vendor/lezer/rust.cjs) — `detector/checks/rust-items.js` · `checks`

### agent-sh/learn — descartar

- Código: 124 arquivos, 77 KB; linguagens: js 93 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: Sem arquivo de licença (o código menciona '@license MIT' em cabeçalhos, mas não há LICENSE))
- Serve ao zylos: Nada diretamente: é JavaScript para ecossistema Claude Code, não Rust. As únicas ideias com paralelo (integridade SHA-256/SLSA de artefatos baixados e descoberta de skills por convenção de arquivos) já aparecem no plano em 26.6, 35.4 e 37.12.
- Já no plano: 26.6, 35.4, 37.12, 37.13

✓ Descoberta de plugins/comandos/agentes/skills por convenção de arquivos com parse de frontmatter e cache em módulo — `lib/discovery/index.js` · `discoverSkills`
✓ Resolver de binário Rust baixado em runtime com verificação de checksum SHA-256 via sidecar e atestação SLSA opcional via gh attestation — `lib/binary/index.js` · `verifySha256`
✓ Validação de entradas de arquivo que rejeita caminhos absolutos, UNC, letra de unidade do Windows e travessia de diretório antes de extrair — `lib/binary/index.js` · `assertSafeArchiveEntry`
✓ Coletores compostos (github, docs, code, git, analyzer) para alimentar detecção de drift de documentação com uma chamada de LLM — `lib/collectors/index.js` · `collectAllData`
✓ Utilitários multiplataforma (Claude Code/OpenCode/Codex CLI) com criação de definições de ferramenta compatíveis com MCP e respostas de erro/sucesso — `lib/cross-platform/index.js` · `createToolDefinition`
✓ Pipeline de detecção de código 'slop' gerado por IA com níveis de certeza e geração de relatório — `lib/index.js` · `runPipeline`
✓ Kit de investigação de desempenho com estado persistente, linha de base, benchmark e profilers por linguagem (node, python, rust, go, java) — `lib/perf/index.js` · `investigationState`
✓ Analisadores de qualidade de plugins/agentes/prompts/skills com correção automática e supressão de falsos positivos — `lib/enhance/index.js` · `analyzeCrossFile`

### agent-sh/zig-lsp — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.18 (inteligência de código via LSP) já cobre o que um LSP de Zig traria; o repositório nada adiciona

✓ A árvore não contém nenhum arquivo-fonte (.zig, .rs etc.), só READMEs, CHANGELOG, AGENTS.md e configs de plugin. — `README.md` · `zig-lsp`
✓ Existe workflow de CI que, pelo nome, só empacota/valida o plugin, sem testes de implementação LSP. — `.github/workflows/agnix.yml` · `agnix`
✓ Documentação de contribuição de plugin LSP para Claude Code, focada em empacotar conhecimento para agentes, não em rodar um LSP. — `agent-knowledge/claude-code-lsp-plugin-contribution.md` · `contribution`
✓ O resumo indica 0 KB de código e 'nenhuma' linguagem com bytes de código, confirmando ausência de implementação. — `LICENSE` · `MIT`
✗ O único componente de plugin é um manifest JSON de marketplace do Claude, não um servidor LSP implementado. — `plugins/zig-lsp/.claude-plugin/plugin.json` · `plugin`
✗ Há um arquivo de metadados .lsp.json presumivelmente declarativo (config), sem lógica executável. — `plugins/zig-lsp/.lsp.json` · `lsp`

### agent0ai/agent-zero — descartar

- Código: 3368 arquivos, 258 KB; linguagens: py 709 arq., js 190 arq., sh 25 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente como código (Python/Docker/LangChain, tudo que ele faz já está nas fases F13–F37: execução, memória, MCP, skills, agendamento, self-update, navegador). Como referência de produto, apenas os detalhes de UX: fila de mensagens quando o agente está ocupado e 'model gate' de configuração antes do primeiro envio podem inspirar itens do cockpit (F23).
- Já no plano: F13–F37: execução/sandbox (F17), memória/RAG (F22), MCP (F27A), skills (37.12), agendamento (32.7), self-update (34.14), navegador (34.24), navegador do desktop (32.14)

✓ Loop do agente com contexto de chat, nudge, intervenção e cadeia de subordinados em Python monolítico (LangChain/LiteLLM) — `agent.py` · `AgentContext`
✓ Memória vetorial com FAISS local, cache de embeddings e verificação de hash do índice — `plugins/_memory/helpers/memory.py` · `Memory`
✓ Navegador Playwright com recuperação de abas, screencast e ponte de clipboard via script injetado — `plugins/_browser/helpers/runtime.py` · `BrowserPage`
✓ Mecanismo de extensões que intercala hooks no ciclo do agente (init, envio de mensagem, fim da cadeia) — `helpers/runtime.py` · `call_development_function`
✓ Limpador agendado que inventaria processos e arquivos em uso via psutil com trava de arquivo — `plugins/_a0_cleaner/helpers/runtime.py` · `process_inventory`
✓ TTS local (Kokoro) com mistura de vozes ponderada e pré-carregamento do modelo — `plugins/_kokoro_tts/helpers/runtime.py` · `synthesize_sentences`
✓ Frontend webui em JS/Alpine com fila de mensagens e portão de modelo não configurado — `webui/index.js` · `sendMessage`
✗ API HTTP ampla (backup, scheduler, MCP, skills, self-update, túnel) acoplada ao processo do agente — `api/mcp_server_scan.py` · `api/mcp_server_scan`

### agenta-ai/agenta — descartar

- Código: 23868 arquivos, 156 KB; linguagens: ts 4814 arq., py 2835 arq., tsx 2505 arq., mjs 45 arq., sh 42 arq.; licença detectada: MIT (modelo: MIT (com diretório api/ee sob licença proprietária separada))
- Serve ao zylos: Nada diretamente: é uma plataforma web SaaS em Python/TS de avaliação e observação de LLMs, com runner de agentes em sidecar Node para ACP. Como referência de leitura para o item 27C (ACP cliente/servidor) e para aprovações em banda (F15) poderia render lições de desenho, mas nenhum código é reutilizável em Rust.
- Já no plano: 27C/27.15-27.28 (ACP), F15 (aprovação única, 15.3/15.6), 37.5 (checkpoints/retomada), 16.7 (cotas)

✓ O serviço de execução monta apps FastAPI de invoke/inspect por URI e encadeia aprovações em banda antes de admitir a entrada da sessão — `services/entrypoints/main.py` · `record_inband_approval_answers`
✓ Runner de agente como CLI com transporte JSON em stdin/stdout, com modo streaming NDJSON e seam testável com motor injetável — `services/runner/src/cli.ts` · `runCli`
✓ Servidor HTTP do runner com autenticação por token compartilhado comparado em tempo constante e recusa a iniciar sem token (fail closed) — `services/runner/src/server.ts` · `tokensMatch`
✓ Pool de sessões e teardown/drain orçado no shutdown, com registro de execuções vivas e cancelamento de prompts estacionados — `services/runner/src/server.ts` · `SessionPool`
✓ Motor sandbox-agent que dirige harnesses (Pi ou Claude) sobre ACP, selecionado pelo campo harness do pedido — `services/runner/src/cli.ts` · `runSandboxAgent`
✓ Gestão de aprovações de turno persistidas e lidas no início do turno do agente — `services/runner/src/server.ts` · `loadTurnApprovalRows`
✓ Plataforma com módulos EE de cobrança (carteiras, medidores, fraudes, assinaturas) sobre Postgres/Redis, fora do escopo local-first do zylos — `api/ee/src/main.py` · `WalletsService`
✓ Guia de deploy self-hosted via Docker Compose/Kubernetes com escolha de edição oss/ee, sem relação com o desktop Windows-first do zylos — `hosting/docker-compose/run.sh` · `show_usage`

### afmaster/vidaas_agent — indisponível

clone falhou: fatal: unable to access 'https://github.com/afmaster/vidaas_agent.git/': The requested URL returned error: 403

### agent-sh/audit-project — indisponível

repositório inexistente ou privado

### agent-sh/can-i-help — indisponível

repositório inexistente ou privado

### agent-sh/debate — indisponível

repositório inexistente ou privado

### agent-sh/drift-detect — indisponível

repositório inexistente ou privado

### agent-sh/enhance — indisponível

repositório inexistente ou privado

### agent-sh/gate-and-ship — indisponível

repositório inexistente ou privado

### agent-sh/next-task — indisponível

repositório inexistente ou privado

### agent-sh/perf — indisponível

repositório inexistente ou privado

### agent-sh/prepare-delivery — indisponível

repositório inexistente ou privado

### agent-sh/repo-intel — indisponível

repositório inexistente ou privado

### agent-sh/sync-docs — indisponível

repositório inexistente ou privado

### agent-sh/web-ctl — indisponível

repositório inexistente ou privado
