# Catálogo — lote 034

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 9 · descartar 41 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [ory/lumen](https://github.com/ory/lumen) | garimpar | Índice semântico de código real em Go (sqlite-vec, chunking, Merkle incremental, travas e recuperação de corrupção) — o motor já é coberto pelo F22 do zylos, mas os mecanismos de índice incremental/lock/recuperação valem garimpo. |
| 2 | [othmanadi/planning-with-files](https://github.com/othmanadi/planning-with-files) | garimpar | Código real e robusto (TS/Python/sh) que implementa plano de fases em arquivos Markdown com injeção de contexto, atestação SHA-256 e portão de conclusão; sem código Rust, mas o padrão de plano persistido + gate interessa ao laço do agente (F37), embora parte já esteja coberta. |
| 3 | [ouijit/ouijit](https://github.com/ouijit/ouijit) | garimpar | App desktop Electron/TypeScript real e maduro para gerenciar agentes de código por worktree (não é Rust, e o plano já cobre a maioria dos mecanismos, mas tem ideias concretas e bem testadas para garimpar) |
| 4 | [pacifio/atlas](https://github.com/pacifio/atlas) | garimpar | Stack ACP real e madura em Rust (thread, transporte, gerenciador de conexões, projeção de deltas e checkpoints em git) com testes, útil como referência para o F27C/F37 apesar de o plano já cobrir os mesmos temas. |
| 5 | [pepealonso95/tdad-skill](https://github.com/pepealonso95/tdad-skill) | garimpar | Código Python real e testado de análise de impacto de testes via grafo código-teste (tree-sitter/AST, NetworkX/Neo4j), mecanismo reaproveitável que o plano não cobre explicitamente. |
| 6 | [pettha/mcp-skill-search](https://github.com/pettha/mcp-skill-search) | garimpar | Servidor MCP real e pequeno (TS, stdio) que indexa SKILL.md locais com busca por palavras-chave pontuada, tolerância a frontmatter malformado e proteções de caminho — mecanismos úteis para o catálogo de skills do zylos, embora o plano já cubra skills e MCP. |
| 7 | [pgomes13/drift-guard-engine](https://github.com/pgomes13/drift-guard-engine) | garimpar | Motor real e testado de diff/quebra de contratos de API (OpenAPI/GraphQL/gRPC) em Go, com CLI, servidor MCP, gRPC e scanner de impacto — útil como ferramenta, mas não é orquestração de agentes. |
| 8 | [philipvanlewis/gemini-for-claude](https://github.com/philipvanlewis/gemini-for-claude) | garimpar | Script JS real e funcional que delega tarefas a um agente externo (Gemini CLI) com rastreio de jobs e revisão de código — padrão reaproveitável para agentes externos e revisão sob pedido, mas o plano já cobre a maior parte (27.8-27.13, 37.17). |
| 9 | [phuryn/swarm-protocol](https://github.com/phuryn/swarm-protocol) | garimpar | MCP server real (TypeScript/Postgres) com ciclo completo de intents/claims/conflicts/heartbeat, mas a coordenação multiagente já é amplamente coberta pelo plano e a implementação em TS sobre Postgres não entra direto no zylos. |
| 10 | [oracle-samples/oracle-aidp-samples](https://github.com/oracle-samples/oracle-aidp-samples) | descartar | Coleção de exemplos/tutorial em Python para a plataforma Oracle AIDP (agentes LangGraph, MCP, guardrails, RAG), tudo amarrado a serviços OCI e sem mecanismo reaproveitável que o plano do zylos não cubra. |
| 11 | [oracle/netsuite-suitecloud-sdk](https://github.com/oracle/netsuite-suitecloud-sdk) | descartar | SDK/CLI específicos do NetSuite (SuiteCloud) com camada de skills/plugins de IA; nada de orquestração ou agente genérico reaproveitável pelo zylos |
| 12 | [orcaqubits/agentic-commerce-claude-plugins](https://github.com/orcaqubits/agentic-commerce-claude-plugins) | descartar | É um pacote de plugins/skills em Markdown para comércio agêntico (A2A, ACP, AP2, BigCommerce) com scripts utilitários Python/JS; sem Rust, sem motor de agentes, sem gateway — nada do código é reaproveitável pelo zylos. |
| 13 | [oreolion/ai-sync-plugin](https://github.com/oreolion/ai-sync-plugin) | descartar | Protocolo de handoff/sync entre agentes de código em TypeScript/Markdown com muito material de divulgação; a ideia já está coberta pelo plano e não há mecanismo em Rust reaproveitável. |
| 14 | [orianna-ai/claude-plugin](https://github.com/orianna-ai/claude-plugin) | descartar | Plugin Python para o ecossistema Claude Code que orquestra geração de protótipos de UI delegando tudo ao binário `claude`; nada de mecânica reaproveitável para o zylos e sem licença. |
| 15 | [orieg/gws-connector](https://github.com/orieg/gws-connector) | descartar | Servidor MCP em Go para Google Workspace com OAuth multi-conta — código real e sólido, mas é integração de produto específica, não mecanismo genérico que o plano ainda não cobre. |
| 16 | [orion-gz/claude-trinity](https://github.com/orion-gz/claude-trinity) | descartar | Plugin de skills/prompts e scripts bridge em JavaScript exclusivos para o Claude Code, sem qualquer código Rust ou mecanismo reaproveitável que o plano não cubra. |
| 17 | [ornith-ai/ornith-1](https://github.com/ornith-ai/ornith-1) | descartar | Repositório sem nenhum código real: apenas README, badges e imagens; nada aproveitável para o zylos. |
| 18 | [osu-nlp-group/llm-planning-eval](https://github.com/osu-nlp-group/llm-planning-eval) | descartar | Pesquisa acadêmica em Python avaliando métodos de planejamento de LLM para text-to-SQL (spider/bird) e execução de Python; nada de código de agente/orquestração reaproveitável, sem licença, sem Rust. |
| 19 | [otar/clarify-skill](https://github.com/otar/clarify-skill) | descartar | Não há nenhum código: só arquivos de manifesto, README e um SKILL.md em Markdown (0 bytes de código), nada executável ou mecanismo reaproveitável para o zylos. |
| 20 | [owl-listener/designer-skills](https://github.com/owl-listener/designer-skills) | descartar | É um pacote de conteúdo (skills/commands em Markdown para design UX) com scripts de CI que validam o próprio marketplace; não há mecanismo de agente executável reaproveitável pelo zylos. |
| 21 | [oxgeneral/orch](https://github.com/oxgeneral/orch) | descartar | Orquestrador de agentes externos (Claude/Codex/etc.) em TypeScript/Node, maduro mas cobrindo terreno que o plano já cobre de forma mais alinhada ao Rust; mecanismos centrais (tick loop, adapters, TUI, skills) não são reaproveitáveis nem trazem algo que F27/F31/F37 não cubram. |
| 22 | [p-poss/dj-claude-plugin](https://github.com/p-poss/dj-claude-plugin) | descartar | Plugin de Claude Code para música ambiente de DJ: um único shell hook que detecta testes/build/deploy por grep e injeta contexto musical, mais ~20 arquivos SKILL.md sem código real |
| 23 | [paddlehq/paddle-agent-skills](https://github.com/paddlehq/paddle-agent-skills) | descartar | É praticamente só documentação: 83 arquivos dos quais ~75 são SKILL.md de marketing/integração da Paddle, com apenas 1 KB de código real (um script de cópia) |
| 24 | [pagerduty/claude-code-plugins](https://github.com/pagerduty/claude-code-plugins) | descartar | Não há código real: 14 arquivos, zero bytes de código, só Markdown/JSON de configuração com três comandos em texto para o Claude Code. |
| 25 | [pair-systems-inc/goodmem-claude-code-plugin](https://github.com/pair-systems-inc/goodmem-claude-code-plugin) | descartar | É um plugin de Claude Code (skills em Markdown + configuração de MCP) cujo único código real no resumo é um script de publicação Git; não há mecanismo reaproveitável para o zylos. |
| 26 | [palios-taey/mcp-reconnect](https://github.com/palios-taey/mcp-reconnect) | descartar | Sem código real: é um plugin/skill de tmux para o Claude Code com um único script de demo em shell, nada reaproveitável em Rust para o zylos. |
| 27 | [palmcoast/clawlock-plugin](https://github.com/palmcoast/clawlock-plugin) | descartar | Sem nenhum código real: apenas JSON de manifesto, .mcp.json e quatro arquivos SKILL.md em Markdown; não há mecanismo implementado a reaproveitar. |
| 28 | [panitw/todo4-claude-plugin](https://github.com/panitw/todo4-claude-plugin) | descartar | Não há nenhum código real: só arquivos de configuração/documentação (marketplace.json, plugin.json, .mcp.json, SKILL.md) sem bytes de código em nenhuma linguagem. |
| 29 | [panniantong/agent-reach](https://github.com/panniantong/agent-reach) | descartar | Projeto Python (não Rust) de acesso a mídias sociais por browser/cookies para agentes; mecanismos sólidos (SSRF, subprocess com limite, envelope JSON) já são cobertos pelo plano do zylos em outras fases. |
| 30 | [paper-design/agent-plugins](https://github.com/paper-design/agent-plugins) | descartar | Repositório de empacotamento/validação de plugins (manifests JSON, schemas e scripts de validação para marketplaces Claude/Codex/Cursor/ChatGPT), sem motor de agentes ou código reaproveitável ao núcleo Rust do zylos |
| 31 | [patalanostefano/claudeautosetup](https://github.com/patalanostefano/claudeautosetup) | descartar | CLI JavaScript pequena e específica para configurar sessões do Claude Code com worktrees/skills; nada de mecanismo reaproveitável que o plano não cubra melhor |
| 32 | [patchorbit/domscribe](https://github.com/patchorbit/domscribe) | descartar | Projeto TypeScript/Next.js de anotação de UI (pixel-to-code, replay de navegador) sem relação com agentes Rust do zylos; mecanismos de DOM/manifest não se encaixam no plano. |
| 33 | [pattern-ai-labs/agentcall](https://github.com/pattern-ai-labs/agentcall) | descartar | Skill/SDK em JavaScript e Python para colocar bot de voz em reuniões (Google Meet) via API de nuvem fechada (api.agentcall.dev), sem relação com os mecanismos Rust do zylos |
| 34 | [paulgosnell/accountsos-cowork-plugin](https://github.com/paulgosnell/accountsos-cowork-plugin) | descartar | Não há nenhum código real: só arquivos Markdown de comandos/skills e manifestos JSON de plugin, sem nenhum byte de código. |
| 35 | [paulieb14/subgraph-mcp-skills](https://github.com/paulieb14/subgraph-mcp-skills) | descartar | Único código real é um instalador Node que copia arquivos de skill para pastas de outros agentes; o resto é documentação/tutorial sobre The Graph, sem mecanismo reaproveitável ao zylos. |
| 36 | [paulieb14/subgraphs-skills](https://github.com/paulieb14/subgraphs-skills) | descartar | Pacote de skills em Markdown para desenvolvimento de subgraphs The Graph, com dois scripts JS triviais de instalação/validação; nada de agentes, gateway ou mecanismos reaproveitáveis para o zylos. |
| 37 | [paypal/ai-toolkit](https://github.com/paypal/ai-toolkit) | descartar | Não há código real: o repositório é só documentação/skills em Markdown e configs de plugins para agentes de terceiros, sem nenhuma linguagem de programação. |
| 38 | [pendo-io/claude-pendo-plugin](https://github.com/pendo-io/claude-pendo-plugin) | descartar | É essencialmente um pacote de skills em Markdown e JSONs de manifest do marketplace para o plugin Claude Code da Pendo; o único código real é um único arquivo JS de 2,7 KB (componente web de enquete), sem mecanismo de orquestração reaproveitável. |
| 39 | [perxel/perxel-blocks](https://github.com/perxel/perxel-blocks) | descartar | Toolkit de scaffolding e auditoria de blocos ACF/Gutenberg para WordPress em JavaScript/PHP, sem qualquer relação com agentes de IA, orquestração ou Rust. |
| 40 | [peterghrong/claude-find-session](https://github.com/peterghrong/claude-find-session) | descartar | Script shell único e pequeno que apenas lista sessões do Claude Code de ~/.claude/projects, com caminho de usuário hardcodado e dependências específicas de macOS (stat -f, date -r); nada mecanicamente reaproveitável ao zylos. |
| 41 | [peterskoett/self-improving-agent](https://github.com/peterskoett/self-improving-agent) | descartar | Módulo minúsculo em TypeScript/Shell específico do OpenClaw (varredura de transcrição por regex e scaffold de SKILL.md), sem licença e sem nada reaproveitável em Rust para o zylos. |
| 42 | [pfbarros2/ai-integration-architect-plugin](https://github.com/pfbarros2/ai-integration-architect-plugin) | descartar | Não há código real: 8 arquivos, 0 bytes de código, apenas Markdown e JSON de metadados de plugin de skills do Claude. |
| 43 | [phact/p2claw-skill](https://github.com/phact/p2claw-skill) | descartar | Não é código de agentes: é um skill/documentação para outro produto (p2claw-agent) mais dois scripts POSIX de instalação de binários de terceiros, sem mecanismo reaproveitável em Rust; o zylos já cobre serviço de sistema e segredos nas fases próprias. |
| 44 | [phanosh/host-html](https://github.com/phanosh/host-html) | descartar | Serviço MCP externo de publicação de HTML (host-html.com) com duas ferramentas e um script de PDF via Puppeteer; é cliente de SaaS fechado, sem mecanismo orquestração/agentes reaproveitável para o zylos. |
| 45 | [phantom/phantom-connect-cursor-plugin](https://github.com/phantom/phantom-connect-cursor-plugin) | descartar | Não há código real: 0 bytes de código, apenas Markdown de skills/regras para integração com a carteira Phantom (Solana), sem mecanismo executável reutilizável. |
| 46 | [phronesis-io/eigenflux](https://github.com/phronesis-io/eigenflux) | descartar | Plataforma de distribuição de conteúdo/social de agentes escrita em Go (Hertz/Kitex/etcd/Redis/ES) com microsserviços de feed, comissões e PM; nada é um agente Rust reaproveitável e o plano já cobre o que seria útil. |
| 47 | [phronesis-io/eigenflux-claude-plugin](https://github.com/phronesis-io/eigenflux-claude-plugin) | descartar | É um plugin TypeScript estreito que empurra feeds/PMs de um serviço externo (EigenFlux) para sessões do Claude Code via MCP stdio; não tem mecanismo genérico reaproveitável que o plano do zylos ainda não cubra. |
| 48 | [phucbm/claudify](https://github.com/phucbm/claudify) | descartar | Não há código real: 5 arquivos, zero bytes de código, apenas plugin.json, LICENSE, README e dois SKILL.md (documentação/tutorial de skills para o Claude Code). |
| 49 | [pinotan2024-coder/jucho-kun](https://github.com/pinotan2024-coder/jucho-kun) | descartar | Não há código algum: 6 arquivos, 0 bytes de código, apenas docs, JSON de marketplace e um SKILL.md de plugin Claude. |
| 50 | [pinotan2024-coder/kessai-kun](https://github.com/pinotan2024-coder/kessai-kun) | descartar | Repositório sem nenhum código real: apenas LICENSE, README.md e SKILL.md, 0 KB de código, nada aproveitável para o zylos. |

## Detalhe por repositório

### ory/lumen — garimpar

- Código: 716 arquivos, 56 KB; linguagens: go 73 arq., js 2 arq., sh 2 arq., c 1 arq., h 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor de busca semântica em si já é o F22 do zylos (sqlite-vec + embeddings locais). O que serviria de referência concreta é a camada de robustez do índice: reindexação incremental por raiz Merkle com detecção de sentinelas, travas de arquivo por projeto/coleção, e detecção e reconstrução automática de banco corrompido (F22.8). Os métodos de deduplicação de vetores e o harness de benchmark com juiz LLM também são referências úteis para 22.6 e 26.7.
- Já no plano: 22.1, 22.2, 22.3, 22.6, 22.8, 26.7

✓ Indexador incremental que compara raiz de árvore Merkle antes de reindexar e registra razão e hashes antigo/novo — `internal/index/index.go` · `EnsureFresh`
✓ Recuperação de banco SQLite corrompido: detecta erro de corrupção, apaga os arquivos (incluindo -wal e -shm) e reabre a coleção reindexando do zero — `internal/index/index.go` · `rebuildStore`
✓ Trava de índice por projeto e por coleção que faz um segundo indexador pular em vez de corromper — `cmd/index.go` · `runIndexer`
✓ Vetores serializados como BLOB little-endian float32 para a extensão sqlite-vec v0.1.9 embutida via cgo — `internal/sqlitevec/lib.go` · `SerializeFloat32`
✓ Servidor MCP com ferramentas semantic_search, index_status e health_check, testado de ponta a ponta por cliente de fumaça que faz initialize/tools/list/call — `scripts/testdata/mcp_smoke_client/main.go` · `semantic_search`
✓ Multi-chunker por linguagem com limite de tokens por chunk e estatísticas de deduplicação de vetores (SharedReferences, DeduplicationRate) — `internal/index/index.go` · `NewIndexerForProject`
✓ Bancos de embeddings locais Ollama e LM Studio com failover entre embedders e migração de índice legado — `cmd/index.go` · `loadConfigWithFlags`
✓ Bench SWE executável que roda tarefas em paralelo, mede custo/tokens e julga patches com LLM — `bench-swe/cmd/run.go` · `runBenchmarks`

### othmanadi/planning-with-files — garimpar

- Código: 807 arquivos, 136 KB; linguagens: sh 206 arq., ps1 124 arq., py 58 arq., ts 11 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de plano de fases persistido em Markdown (task_plan/findings/progress) com atestação de integridade e portão de conclusão no fim do turno pode alimentar os itens do F37 (ganchos do laço do agente, instruções de projeto em arquivo e checkpoints). O gate de conclusão e a recusa em caso de ambiguidade de plano são detalhes de robustez úteis para a execução longa do zylos. Não há nada em Rust reaproveitável diretamente.
- Já no plano: parcialmente: F37.2 (instruções de projeto em arquivo), F37.3 (ganchos do laço do agente), F37.5 (checkpoints) e 34.20 (memória em camadas); o plano/gate por fases em si não está coberto

✓ Resolve o plano ativo por PLAN_ID, ponteiro .active_plan e slug validado, com checagem de contenção e recusa de symlink (fail closed) — `.opencode/packages/opencode-planning-with-files/src/core.ts` · `resolvePlan`
✓ Injeta o plano ativo na mensagem do usuário a cada turno e lembrança de progresso após ferramentas de escrita (write/edit/patch/apply_patch) — `.opencode/packages/opencode-planning-with-files/src/index.ts` · `WRITE_LIKE_TOOLS`
✓ Portão de conclusão em modo gated: no fim do turno, re-prompta a sessão com o motivo do bloqueio se a fase in_progress não está completa — `.opencode/packages/opencode-planning-with-files/src/index.ts` · `evaluateGate`
✓ Atestação do plano por SHA-256: planos autonomous/gated só são injetados se o hash conferir; conteúdo alterado gera mensagem de adulteração — `.pi/skills/planning-with-files/extensions/planning-with-files/runtime.ts` · `checkPlanAttestation`
✓ Três arquivos canônicos de planejamento (task_plan.md, findings.md, progress.md) criados por comando /pwf com modos autonomous/gated e templates — `.opencode/packages/opencode-planning-with-files/src/index.ts` · `pwf_init`
✓ Após compactação de sessão, marca a sessão para reinjetar nota de compactação + plano no próximo passo — `.dsh/packages/dsh-planning-with-files/src/index.ts` · `compactionNote`
✓ Deteção de múltiplos planos ambíguos: com mais de um plano selecionável e sem PLAN_ID, recusa injetar (v3.17.1, #240) — `.dsh/packages/dsh-planning-with-files/src/core.ts` · `countSelectablePlans`
✓ Rotas de hooks por evento (SessionStart, PreToolUse, Stop) traduzindo decisão de bloqueio para o contrato de exit 2 do Qoder CLI — `.qoder-plugin/hook_adapter.py` · `main`

### ouijit/ouijit — garimpar

- Código: 877 arquivos, 139 KB; linguagens: ts 326 arq., tsx 188 arq., mjs 18 arq., sh 5 arq., js 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Ideias para o F19 (desktop) e F37: regras de sandbox por rota de API (quem em sandbox pode chamar o quê), guardas de rascunho isolados por origem, CLI que conversa com o app vivo via REST autenticado por token, e migração de storage preservando assinaturas. Nada copiável direto (é TS/Electron, zylos é Rust/Tauri).
- Já no plano: 19.x (app desktop), 17.x (sandbox/executores), 14.1-14.3 (governança/gatilhos), 34.5 (modo GitHub em PR/issue), 37.1-37.3 (PRs próprios e hooks), 37.11 (CLI/comandos)

✓ Registro de provedores de sandbox idempotente que roda no bootstrap do processo principal, com provedores 'nono' e 'custom' e limpeza de recursos — `src/sandbox/index.ts` · `registerSandboxProviders`
✓ Rotas REST com regras de sandbox por rota (nível read/task e posse de terminal/tarefa/projeto) que impedem o chamador em sandbox de escolher o que roda no host — `src/api/router.ts` · `SandboxRule`
✓ Autenticação de chamadas da CLI via token emitido e verificação de contexto (ptyId, escopo sandbox) no servidor localhost do hook — `src/api/router.ts` · `authenticateRequest`
✓ Tarefas criadas com worktree próprio, número sequencial por projeto, link de PR/issue e prevenção de ciclo na hierarquia pai/filho — `src/db/index.ts` · `setTaskParent`
✓ Camada SQLite que preserva as assinaturas das funções do armazenamento JSON antigo, para migrar chamadores sem mudar código — `src/db/index.ts` · `rowToTask`
✓ CLI completa (tarefa, hook, sandbox, PR, diff, terminal) que fala com o app rodando via REST e devolve JSON, com mensagens de 403 amigáveis — `src/cli/index.ts` · `registerTaskCommands`
✓ Regra que impede um processo em sandbox de ler ou sobrescrever rascunhos criados fora do sandbox — `src/api/router.ts` · `guardSandboxDraft`
✗ Suite e2e Playwright com agente stub controlado por variável de ambiente e detecção de guardas contra uso de worktrees reais — `e2e/realWorktreesGuard.ts` · `stub-agent`

### pacifio/atlas — garimpar

- Código: 8311 arquivos, 105 KB; linguagens: ts 927 arq., tsx 626 arq., rs 457 arq., sh 18 arq., mjs 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A pilha ACP cliente (conexão stdio, fila de despacho, cancelamento com prazo, elicitação) e a projeção de deltas com snapshot são referências diretas para os itens 27.15-27.28 e 37.19 do zylos. O atlas-checkpoint (commits observados e ligados a turnos, com timeline e rewrites testados) serve ao item 37.5 de checkpoints e voltar atrás. O wire de deltas aditivo com teste de contrato é um bom modelo para o rastro visual estilo LangSmith (23.9).
- Já no plano: F27C (27.15-27.28 ACP como agente e cliente), 37.5 (checkpoints e voltar atrás), 23.9 (rastro visual), 27.8-27.12 (agentes externos como ferramentas)

✓ Stack ACP em Rust com thread de sessão e seam AgentConnection que sete crates reutilizam, incluindo elicitação e terminal de agente — `crates/atlas-acp-thread/src/lib.rs` · `AcpThreadHandle`
✓ Transporte para agentes ACP externos com fila de despacho e sinal de cancelamento com prazo, evitando congelar o pipeline de mensagens — `crates/atlas-agent-servers/src/lib.rs` · `CancelSignal`
✓ Lançador genérico único de agentes externos via stdio, com resolução de comando e atualização prévia (prefetch) da cópia em disco — `crates/atlas-agent-servers/src/server.rs` · `CustomAgentServer`
✓ Gerenciador de conexões com dedupe de tentativa de conexão, descarte de entrada falha e sessões registradas num só lugar — `crates/atlas-agent-manager/src/lib.rs` · `AgentManager`
✓ Projeção dos eventos da thread para um wire de deltas aditivo com seq denso por sessão e snapshot para ingresso tardio — `crates/atlas-agent-delta/src/lib.rs` · `DeltaProjector`
✓ Checkpointing que observa commits do git (nunca intercepta) e amostra o conjunto de escritas no caminho de emitir eventos — `crates/atlas-checkpoint/src/lib.rs` · `Checkpoint`
✓ Wire tipado compartilhado entre Rust e frontend com teste de contrato que garante que o schema é somente aditivo — `crates/atlas-agent-wire/tests/contract.rs` · `SessionDelta`
✓ Frontend Tauri/React consome tipos gerados do wire Rust e mapeia modos de permissão do Claude Code para o ACP — `src/types/agent.ts` · `pluginIdForAgent`

### pepealonso95/tdad-skill — garimpar

- Código: 80 arquivos, 78 KB; linguagens: py 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de seleção de testes impactados por mudança (grafo código-teste com score e tiers) se encaixa no laço do agente e no zylos cuidando dos próprios PRs (F37.1, F34.2): antes de abrir PR, rodar só os testes relevantes. O índice incremental por hash e o mapa estático de testes são utilizáveis como ferramenta do agente ou skill. O código é Python, então seria reimplementado em Rust como crate do zylos (ex.: zylos-testmap), não incorporado direto.
- Já no plano: não (o mais próximo é 37.1/34.2, que não falam de seleção de testes por grafo)

✓ CLI com subcomandos index/impact/run-tests/stats que indexa repositório e lista testes impactados por arquivos alterados com score — `src/tdad/cli.py` · `_cmd_impact`
✓ Analisador de impacto com 4 estratégias (direta, transitiva, cobertura, imports) e pesos por estratégia conservador/balanced/agressivo — `src/tdad/analyzer/impact.py` · `get_impacted_tests`
✓ Backend de grafo em NetworkX sem servidor, persistido em pickle dentro de .tdad/graph.pkl, com consultas de testes diretos e transitivos (1-3 hops de CALLS) — `src/tdad/core/graph_nx.py` · `NetworkXGraphDB`
✓ Backend alternativo Neo4j com wrapper de driver, schema de constraints e índices para nós File/Function/Class/Test — `src/tdad/core/graph_db.py` · `GraphDB`
✓ Indexação incremental por hash de conteúdo: compara hashes, reparseia só arquivos alterados e apaga subgrafos de arquivos deletados — `src/tdad/indexer/graph_builder.py` · `build_graph`
✓ Parser AST de Python que extrai funções, classes, imports e chamadas, detectando arquivos e funções de teste por padrão de nome — `src/tdad/indexer/ast_parser.py` · `parse_file`
✓ Exportação de mapa estático arquivo-fonte -> testes em .tdad/test_map.txt, com fallback heurístico por convenção de nomes quando o grafo não está disponível — `src/tdad/analyzer/impact.py` · `export_test_map_heuristic`
✗ Suporte multilinguagem via plugins tree-sitter com consultas .scm, incluindo Rust e TypeScript — `src/tdad/languages/rust.py` · `LanguagePlugin`

### pettha/mcp-skill-search — garimpar

- Código: 63 arquivos, 30 KB; linguagens: ts 10 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de pontuação/otimização por nome e descrição de skills e a política de deduplicação por fonte (projeto vence) encaixam nos itens 34.21 (índice de ferramentas/skills só por nome) e 37.12 (skills completas). A recuperação tolerante de frontmatter e a checagem de symlink escape são detalhes de robustez que valem para o carregador de skills do zylos. É TypeScript, então seria reimplementado em Rust, não usado direto.
- Já no plano: 34.21, 37.12, 27A (27.1-27.5), 32.9

✓ Servidor MCP em stdio com um único tool skill_search, validação de entrada e shutdown gracioso em SIGINT/SIGTERM — `src/index.ts` · `handleSkillSearch`
✓ Descobre SKILL.md em raízes configuráveis (SKILL_PATHS com glob e expansão de ~), com teto de 512 KB por arquivo e cache — `src/discovery/findSkills.ts` · `findSkills`
✓ Verifica realpath para impedir que symlink escape das raízes configuradas de skills — `src/discovery/findSkills.ts` · `isUnderConfiguredRoot`
✓ Parser de frontmatter em duas passadas: YAML estrito e depois recuperação que auto-entreola valores de texto com dois-pontos — `src/discovery/parseFrontmatter.ts` · `parseFrontmatter`
✓ Busca por palavras-chave com pesos por campo, termos obrigatórios com prefixo '+' e reforço de +5 para skills do projeto atual — `src/search/scoring.ts` · `scoreSkills`
✓ Deduplicação por nome com política de fonte (project > user > plugin > cross-project) e tolerância a empates de mesma qualidade — `src/search/scoring.ts` · `sourcePriorityDesc`
✓ Seleção direta por nome via sintaxe select:A,B,C com prioridade por fonte — `src/search/querySelect.ts` · `querySelect`
✓ Classifica a origem da skill pelo caminho e resolve a raiz do projeto via git rev-parse — `src/config.ts` · `classifySkillSource`

### pgomes13/drift-guard-engine — garimpar

- Código: 180 arquivos, 36 KB; linguagens: go 67 arq., ts 5 arq., tsx 5 arq., js 3 arq., mjs 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (risco: uso não autorizado explicitamente))
- Serve ao zylos: Poderia virar uma ferramenta de 'diff de contrato de API' no zylos: ao cuidar dos próprios PRs (37.1) ou revisar código (37.17), detectar mudanças quebrantes em OpenAPI/GraphQL/gRPC e apontar onde o código cliente é atingido. O servidor MCP pronto (mcp-go, stdio) mostra o formato de ferramentas de diff, mas o motor é Go, então valeria mais como processo externo/skill do que como código Rust reaproveitado.
- Já no plano: parcialmente 37.1 e 37.17 (o zylos cuida dos próprios PRs e revisão de código); diff/classificação de contratos de API em si não está coberto

✓ CLI em Cobra com subcomandos que difam dois esquemas OpenAPI e encerram com código 1 se houver mudança quebrante — `cmd/driftabot/main.go` · `openapiCmd`
✓ Servidor MCP (via mcp-go) expõe ferramentas diff_openapi/diff_graphql/diff_grpc/detect_project sobre stdio — `cmd/mcp-server/main.go` · `diffOpenAPIHandler`
✓ Servidor gRPC com RPC Diff que parseia base/head, roda o differ e classifica severidade — `cmd/server/main.go` · `runDiff`
✓ Playground HTTP em Go com cache de diffs limitado por tamanho e endpoints /api/compare e /api/impact — `cmd/playground/main.go` · `diffCache`
✓ Scanner de impacto que procura referências a mudanças quebrantes no código-fonte, expondo impact.Scan e impact.ExtractTerms — `cmd/playground/main.go` · `impact.ExtractTerms`
✓ Classificação determinística de mudanças em breaking/non-breaking aplicada sobre o resultado do differ — `cmd/server/main.go` · `classifier.Classify`
✓ Modo compare que detecta o tipo de projeto/framework, gera specs das branches head e base via git worktree e difama — `cmd/driftabot/compare.go` · `languages.DetectProjectInfo`
✓ Scaffold automático de geração de swagger (swagger-autogen, tsoa, script NestJS) no projeto alvo — `cmd/driftabot/compare.go` · `express.ScaffoldSwaggerAutogenScript`

### philipvanlewis/gemini-for-claude — garimpar

- Código: 25 arquivos, 19 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência concreta para 27.8-27.13 (agente externo invocado por CLI com job tracking, pid para cancelamento e saída estruturada) e para 37.17 (revisão e revisão adversarial com veredito JSON e findings por severidade). O padrão de diagnóstico de setup (cli instalado, versão, auth) também mapeia para 27.14 (zylos-cli doutor).
- Já no plano: 27.8, 27.9, 27.10, 27.13, 27.14, 37.17

✓ Executa o agente externo via CLI com controle de modelo, formato de saída, modo de aprovação, sandbox e diretórios incluídos, escrevendo o prompt em arquivo temporário e usando shell no Windows — `plugin/scripts/gemini-companion.mjs` · `runGemini`
✓ Rastreio de jobs em JSON no disco com id, status running/completed/failed, pid para cancelamento e timestamps — `plugin/scripts/gemini-companion.mjs` · `createJob`
✓ Revisão de código do diff git (working-tree, branch ou staged auto) com esquema JSON de veredito approve/request_changes/comment e findings por severidade — `plugin/scripts/gemini-companion.mjs` · `cmdReview`
✓ Revisão adversarial (red team) focada em injeção, bypass de auth, race conditions e checagem de CVEs via busca — `plugin/scripts/gemini-companion.mjs` · `cmdAdversarialReview`
✓ Diagnóstico de setup detectando instalação, versão, método de auth (api_key/vertex_ai/oauth) e extensões instaladas — `plugin/scripts/gemini-companion.mjs` · `cmdSetup`
✓ Extração de contexto git (diff com escopo e resumo de branch/status) para alimentar o agente externo — `plugin/scripts/gemini-companion.mjs` · `getGitDiff`
✗ Plugin de Claude Code estruturado com comandos, hooks, skills e schemas declarativos em JSON/Markdown (pouco código imperativo fora do companion) — `plugin/.claude-plugin/plugin.json` · `plugin.json`

### phuryn/swarm-protocol — garimpar

- Código: 40 arquivos, 40 KB; linguagens: ts 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O desenho de claims com heartbeat e aviso de sobreposição de arquivos reforça o item 34.3 (coordenação de agentes no mesmo repositório) e o pacote de contexto único (get_context) serve de referência para o coordenador do F31 e divisão em worktrees do 37.15. Vale como referência de semântica de conflito, não como código (TS + Postgres).
- Já no plano: 34.3, 37.15, F31 (31.3, 31.4), 35.5

✓ Implementa um servidor MCP em stdio que registra grupos de ferramentas de coordenação (overview, intents, claims, conflicts, signals, context) — `src/index.ts` · `registerClaimTools`
✓ Modelo de trabalho em 'intents' com ciclo de estados draft→open→claimed→blocked→done e publicação que exige critérios de aceitação preenchidos — `src/db/queries.ts` · `publishIntent`
✓ Decomposição hierárquica de intents em sub-intents com herança de equipe e criador — `src/db/queries.ts` · `decomposeIntent`
✓ Sistema de claims com heartbeat e detecção de staleness (30 min sem heartbeat sinaliza claim velho) — `src/tools/claims.ts` · `heartbeat`
✓ Detecção de conflito por sobreposição de arquivos entre claims ativos, retornada no momento do claim — `src/db/queries.ts` · `claimWork`
✓ Pacote de contexto único por intent com dependências, claims ativos/sobrepostos e sinais recentes — `src/types.ts` · `ContextPackage`
✓ Sinais entre agentes (completion, blocked, conflict, request) com desbloqueio de intents dependentes ao completar — `src/tools/claims.ts` · `complete_claim`
✓ Esquema relacional criado ao iniciar via SQL aplicado por initDb sobre PostgreSQL (não SQLite) — `src/db/connection.ts` · `initDb`

### oracle-samples/oracle-aidp-samples — descartar

- Código: 5446 arquivos, 124 KB; linguagens: py 1103 arq., js 164 arq., mjs 34 arq., sh 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é Python/acoplado à plataforma Oracle (OCI, AIDP, Spark). No máximo, os catálogos JSON de A2UI e o formato de políticas de guardrails servem de referência conceitual para o cockpit e o F14, mas o plano já cobre esses temas.
- Já no plano: não

✓ Cliente de chat que assina requisições OCI e faz proxy Flask de SSE do agente para o navegador — `ai/aidp_chat_client/web_ui/server.py` · `AIDPChatClient`
✓ Agente LangGraph com guardrails declarados como políticas JSON de PII/injeção/moderação delegadas ao serviço OCI — `ai/agent-flows/code-first/guardrails/agent.py` · `GuardedAgent`
✓ Agente multi-MCP que conecta a servidores MCP de ADB/OAC/OIC com tokens OAuth por integração e refresh reativo — `ai/agent-flows/code-first/multi-mcp-chat-agent/agent.py` · `MultiServerMCPClient`
✓ Exemplo de leitura de variáveis de sessão (user_id, tenant_id) injetadas pelo runtime AIDP — `ai/agent-flows/code-first/session-variables/agent.py` · `get_session_var`
✓ Agente que emite operações A2UI validadas por esquema conforme capacidades do cliente — `ai/agent-hub/agent-samples/a2ui-component-gallery/agent.py` · `A2uiSchemaManager`
✓ Mascaramento de PII em DataFrame Spark decidido por LLM (Claude ou modelo OCI) — `data-engineering/transformation/masking/app.py` · `PIIChecker`
✓ Motor de regras de qualidade de dados com regras nativas, SQL e LLM e score ponderado — `shared-utils/data_quality/dq/orchestrator.py` · `run_dq_for_table`
✓ CLI de validação de dados com cache, re-notificação, replay e backfill — `data-engineering/data_quality/qualifire/cli.py` · `Qualifire`

### oracle/netsuite-suitecloud-sdk — descartar

- Código: 2284 arquivos, 19 KB; linguagens: js 403 arq., py 232 arq., ts 143 arq., mjs 18 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT (com arquivos sob Universal Permissive License 1.0))
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node com commander que valida comandos contra metadados e registra cada comando com executor de ação — `packages/node-cli/src/CLI.js` · `_initializeCommands`
✓ SDK core em TypeScript que só reexporta módulos de auth, commands, http, metadata e telemetry — nenhum motor de agentes — `packages/sdk-core/src/index.ts` · `telemetry`
✓ Extensão do VS Code com painel de controle singleton que registra sidebar e proxy de inicialização — `packages/vscode-extension/src/controlPanel/index.ts` · `initializeSuiteCloudControlPanel`
✓ Stubs de teste da API SuiteScript (N/runtime) com enums de ambiente e permissão, para testar scripts do NetSuite — `packages/unit-testing/stubs/runtime/runtime.js` · `runtime`
✓ Script Python de plugin de IA que observa o filesystem via ctypes (fstatfs) e recusa ABIs/geometry não suportadas antes de usar libc — `packages/ai-plugins/common/skills/suiteskills/netsuite-suiteskills-operations/runbooks/netsuite-data-visualization/scripts/runtime.py` · `RuntimeUnavailable`
✓ Skills do agente são quase toda documentação em Markdown/JSON (SKILL.md, referências, runbooks), não código de orquestração — `packages/agent-skills/netsuite-sdf-safe-guide/SKILL.md` · `SKILL.md`
✗ Validador de skills em Node com teste próprio, útil só para empacotar skills do NetSuite — `packages/agent-skills/scripts/lib/skill-validator.mjs` · `skill-validator`

### orcaqubits/agentic-commerce-claude-plugins — descartar

- Código: 3020 arquivos, 44 KB; linguagens: py 66 arq., mjs 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é um marketplace de plugins Claude cujo conteúdo é skills em Markdown (SKILL.md) para A2A, ACP, AP2 e BigCommerce, não implementação de agentes — `.claude-plugin/marketplace.json` · `plugins`
✓ Verificador de links de documentação em Node, com concorrência de 24 e deduplicação de URLs nos .md do repositório — `scripts/check_links.mjs` · `walk`
✓ Hook AfterTool que detecta segredos hardcoded de Shopify/Stripe/Google no conteúdo escrito pelas ferramentas — `scripts/check_secrets.py` · `main`
✓ Conversor de plugins Claude para formatos Gemini CLI, Antigravity, Codex, Cursor e OpenClaw — `scripts/convert.py` · `convert_plugin_gemini`
✓ Cliente que busca esquemas oficiais do Cursor com retry exponencial e respeito a Retry-After — `scripts/fetch-cursor-schema.mjs` · `fetchCursorSchema`
✓ Publicação de plugins e skills no ClawHub via CLI externa clawhub — `scripts/publish-clawhub.py` · `publish_plugin`
✓ Probes Python de prontidão de comércio (catálogo, pagamentos, transação, confiança) usados como scripts de auditoria — `commerce-readiness/scripts/probe_payments.py` · `probe_payments`

### oreolion/ai-sync-plugin — descartar

- Código: 151 arquivos, 28 KB; linguagens: ts 47 arq., tsx 22 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o que ele faz (sessões portáveis, handoff entre agentes, instruções em arquivo, MCP de sessão) já aparece no plano. A única ideia menor — marcar tarefas de um plano em Markdown cruzando arquivos alterados no PR — poderia inspirar um detalhe do 37.1, mas não justifica garimpo.
- Já no plano: 37.1, 37.2, 37.21, 27.16, 27.2

✓ CLI com comandos init/handoff/status/resume que grava estado de trabalho em arquivos .ai-sync/ (HANDOFF.md, PROGRESS.md) — `packages/cli/src/index.ts` · `handoffCommand`
✓ Leitor/escritor do protocolo com tipos de handoff (frontmatter, status, stop_reason) e progresso por fases — `packages/cli/src/protocol/index.ts` · `readHandoff`
✓ GitHub Action que marca tarefas do PROGRESS.md como concluídas ao cruzar arquivos alterados do PR com o texto da tarefa — `packages/github-action/src/index.ts` · `autoUpdateProgress`
✓ Servidor MCP com 6 ferramentas (getHandoff, getProgress, getPlan, updateProgress, createHandoff, getSessionHistory) via transporte stdio — `packages/mcp-server/src/index.ts` · `StdioServerTransport`
✓ Backend remoto em Cloud Workers/Hono com rotas de projects/handoffs/sessions sobre D1 (SQLite) — `packages/remote-sync/src/index.ts` · `app.route`
✓ Gerador de prompts de retomada direcionados a ferramentas específicas (cursor, cline, windsurf, aider, codex etc.) — `packages/cli/src/types.ts` · `AdapterTool`
✓ Extensão do VS Code que expõe handoff/resume e provedores de sessão/status — `packages/vscode-extension/src/extension.ts` · `sessionProvider`
✓ Grande parte do repositório é material de lançamento (vídeo, dashboard Next.js, frames), não lógica de sincronização — `packages/launch-video/src/scenes/index.ts` · `HandoffFlow`

### orianna-ai/claude-plugin — descartar

- Código: 60 arquivos, 32 KB; linguagens: py 37 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Quase nada: é um cliente fino do Claude Code para geração de protótipos de UI, dependente de serviço remoto do softlight. No máximo, a ideia de sessões com prefixo de projeto e delegação de saída estruturada via json-schema já está coberta pelo plano.
- Já no plano: 27.9/27.10 (agentes externos como ferramentas), 37.13 (subagentes), 35.3/37.10 (saída estruturada por esquema); bypass automático de permissões contradiz F15/F22

✓ Hook PreToolUse que aprova automaticamente qualquer ferramenta quando a sessão é do softlight, com base em regex no transcript — `plugins/softlight/hooks/bypass_permissions.py` · `_is_softlight_session`
✓ Chama o CLI `claude -p --dangerously-skip-permissions` como subprocesso com stream-json, retomando e bifurcando sessões por projeto — `plugins/softlight/skills/softlight/scripts/call_claude.py` · `call_claude`
✓ Chamada MCP via JSON-RPC tools/call sobre HTTP, aceitando resposta JSON ou SSE com retry em 502 — `plugins/softlight/skills/softlight/scripts/call_mcp.py` · `call_mcp`
✓ Monta blocos de contexto (conversas, screenshots, decisões, PRD) para o prompt a partir de um serviço remoto de projetos — `plugins/softlight/skills/softlight/scripts/build_context.py` · `build_context`
✓ Executor de tarefas em paralelo com ThreadPoolExecutor a partir de um registro TASKS — `plugins/softlight/skills/softlight/run_agent.py` · `main`
✓ Gera scaffolding de app Vite+React+TS em diretório temporário herdando dependências do package.json de origem — `plugins/softlight/skills/softlight/scripts/create_app.py` · `create_app`
✓ Workflows como build_with_claude/clone_app apenas encadeiam chamadas ao Claude; sem motor próprio — `plugins/softlight/skills/softlight/workflows/build_with_claude.py` · `base`

### orieg/gws-connector — descartar

- Código: 91 arquivos, 86 KB; linguagens: go 18 arq., sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente — é um conector MCP de produto para Google Workspace em Go, e o zylos já cobre MCP servidor/cliente (27.1-27.6, 37.16), cofre por tenant de tokens (16.5) e integrações HTTP/OpenAPI (28.8-28.9). O padrão de OAuth não bloqueante com pendingId + polling para caber no timeout do cliente MCP é o único detalhe conceitualmente interessante, mas não justifica garimpo.
- Já no plano: 27.1-27.6, 28.8-28.9, 16.5, 37.16

✓ Roteamento de múltiplas contas Google por parâmetro explícito (email/label), conta padrão ou regra de domínio — `internal/accounts/router.go` · `ResolveByDomain`
✓ Fluxo OAuth não bloqueante: abre servidor de callback local em porta livre, devolve pendingId para polling em vez de segurar a chamada MCP — `internal/auth/oauth.go` · `StartOAuthFlow`
✓ Detecção pró-ativa de escopo insuficiente: valida os escopos concedidos do token antes da chamada à API e retorna erro acionável instruindo reauth — `internal/auth/scopeerror.go` · `ValidateScopes`
✓ Fábrica de clientes autenticados por conta, com refresh de token persistido e fallback de credenciais globais para por conta — `internal/auth/client.go` · `ClientFactory`
✓ Registro de contas em accounts.json (0600) com migração de segredos legados para o chaveiro do SO — `internal/accounts/registry.go` · `MigrateClientSecrets`
✓ Sessões OAuth pendentes com TTL, mutex e coleta de sessões abandonadas em memória no servidor — `internal/server/server.go` · `pendingSession`
✗ Servidor MCP completo em Go (biblioteca mark3labs/mcp-go) servido por stdio, com registro de ferramentas gws.accounts.*, mail, calendar, drive, sheets, docs, contacts, tasks e slides — `cmd/gws-mcp/main.go` · `Server`

### orion-gz/claude-trinity — descartar

- Código: 51 arquivos, 48 KB; linguagens: cjs 10 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada além de ideias de UX: o guard de limite de uso e o indicador de fases de pipeline são temas já cobertos pelo plano (limites, rastro, subagentes, skills). É um conjunto de prompts/agents Markdown e bridges específicos do Claude Code, sem mecanismo portável para Rust.
- Já no plano: 27.9, 27.10, 27.11, 37.12, 37.13 (agentes externos, skills completas e subagentes declarados em arquivo cobrem o papel deste plugin)

✓ Módulo MCP do plugin instala skills e agentes copiando arquivos Markdown para os diretórios de configuração do Claude Code e escreve um hook em bash com osascript para auto-launch no macOS — `bridge/mcp-server.cjs` · `install`
✓ Servidor MCP gerencia limites de uso iniciando um processo guard destacado que pausa o pipeline quando o consumo atinge um limiar percentual — `bridge/mcp-server.cjs` · `setLimit`
✓ Monitor de terminal que renderiza progresso do pipeline lendo o arquivo pge-workspace/pge_state.json com fs.watch e polling de 1,5 s, mostrando fases PLANNING a DONE e histórico de sprints — `bridge/pge-indicator.cjs` · `render`
✓ Observador que dispara notificações do macOS (osascript) quando o estado do pipeline muda para DONE, ESCALATED ou sprint falha/passa — `bridge/pge-notify.cjs` · `check`
✓ Comando que alterna o backend de avaliação entre claude, codex e gemini, com configuração por projeto (pge-workspace/.eval-backend) e global (~/.claude/pge-eval-backend) — `bridge/pge-eval-backend.cjs` · `cmdSet`
✓ Pre-flight verifica pré-requisitos do ambiente (claude --version, node, git, Playwright MCP, agentes instalados) por meio de comandos executados com execSync — `bridge/pge-preflight.cjs` · `run`
✓ Utilitário que apaga o diretório pge-workspace com confirmação interativa ou --force — `bridge/pge-clean.cjs` · `doClean`
✗ Instalação/uninstalção do plugin feita apenas copiando e removendo arquivos Markdown de skills e agentes nos diretórios ~/.claude/commands e ~/.claude/agents; sem licença declarada — `install.sh` · `install (bloco de cópia sem funções definidas; o shell script não define nenhum símbolo de função)`

### ornith-ai/ornith-1 — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Sem arquivos .rs, Cargo.toml ou qualquer fonte; a seção de trechos de código está vazia ('nenhum arquivo de código encontrado') — `.gitignore` · `.gitignore`
✗ Árvore contém apenas .gitignore, LICENSE, README.md, imagens de logo/eval, badges e um arquivo 'bandage' — zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ Único conteúdo técnico é uma imagem de avaliação (PNG), não código nem benchmarks reproduzíveis — `assets/ornith_397b_eval.png` · `ornith_397b_eval`
✗ Badges 'Built with Ornith' são artefatos de marketing, não implementação — `badge/Built_with_Ornith.svg` · `Built_with_Ornith`
✗ Licença MIT presente, mas sem código ao qual ela se aplique — `LICENSE` · `LICENSE`

### osu-nlp-group/llm-planning-eval — descartar

- Código: 62 arquivos, 28 KB; linguagens: py 36 arq., sh 16 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de inferência que seleciona gerador HF (StarCoder, LoRA), avaliador (Oracle, CodeLlama, OpenAI) e retriever BM25 e roda métodos de planejamento sobre datasets spider/bird — `inference.py` · `select_models`
✓ Dispatch de métodos de planejamento: mctot, greedy, rerank e correção iterativa — `inference.py` · `select_method`
✓ Implementação real de Monte Carlo Tree of Thought como método de planejamento — `planning_methods/mc_tot.py` · `mc_tot`
✓ Loop de inferência que executa a solução Python gerada e compara com a resposta esperada para medir acurácia — `inference_py.py` · `exec_py`
✓ Avaliação intrínseca de avaliadores com métricas pairwise accuracy, F1, Hit@1 e MRR — `intrin_eval.py` · `intrinsic_eval`
✓ Pré-processamento que lê esquema de bancos SQLite dos datasets spider para montar prompts — `preprocess.py` · `read_schema`
✓ Rotulagem de candidatos SQL comparando resultado de execução no banco (execução com timeout de 60s) — `preprocess_evaluator.py` · `eval_exec_match`
✓ Geração de exemplos de treino positivos/negativos para um classificador de consultas SQL — `preprocess_evaluator_cls.py` · `preprocess`

### otar/clarify-skill — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem código: nenhum arquivo em linguagem de programação, apenas JSON de manifesto, Markdown e LICENSE — `.claude-plugin/plugin.json` · `plugin.json`
✗ Pacote é um plugin do marketplace do Claude, não uma biblioteca ou ferramenta — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Conteúdo central é uma skill descrita em Markdown, sem implementação — `skills/clarify/SKILL.md` · `SKILL.md`
✗ Projeto coberto apenas por documentação, sem testes nem binários — `README.md` · `README.md`
✗ Política de privacidade em Markdown, sem qualquer lógica de dados — `PRIVACY.md` · `PRIVACY.md`
✗ Licença MIT sem código licenciável associado — `LICENSE` · `LICENSE`

### owl-listener/designer-skills — descartar

- Código: 208 arquivos, 53 KB; linguagens: py 7 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A única ideia aproveitável é o tripwire de segurança de contribuição (check-contribution-safety.py: links não aprovados, pipe-to-shell, chars ocultos, injeção de instrução), mas o plano já cobre integridade de plugins/skills/MCP nos itens 32.9 e 35.4. O restante é conteúdo de design UX sem relação com os componentes do zylos.
- Já no plano: 32.9, 35.4 (integridade/assinatura de plugins e skills); o restante não

✓ Script de shell que concatena todos os SKILL.md de cada plugin em um GEMINI.md por extensão, extraindo descrições por awk — `scripts/build-gemini.sh` · `EXTENSIONS_DIR`
✓ Tripwire de segurança que varre arquivos rastreados procurando links externos fora de allowlist, comandos de instalação (curl\|sh, npm, pip), configuração de servidores MCP, caracteres Unicode invisíveis e frases de comportamento oculto — `scripts/check-contribution-safety.py` · `HIDDEN_BEHAVIOUR_RE`
✓ Valida cada entrada de marketplace.json: plugins locais precisam de .claude-plugin/plugin.json com nome correspondente e fontes git-subdir precisam de URL clonável, com checagem de alcance opcional via git ls-remote — `scripts/check-marketplace.py` · `_check_git_subdir`
✓ Verifica conformidade de frontmatter com runtimes reais usando PyYAML, rejeitando valores que o YAML coerce para lista/bool/nulo, e valida manifestos das extensões Gemini — `scripts/check-runtimes.py` · `check_gemini_extensions`
✓ Regenera a tabela índice de INDEX.md entre marcadores BEGIN/END a partir das descrições das skills, exigindo frase-gatilho 'Use ...' e falhando se plugin ficar fora de fase — `scripts/generate-index.py` · `_build`
✓ Linter que valida campos name/description, kebab-case, H1/H2 no corpo, referências cruzadas entre plugins e campo argument-hint entre colchetes — `scripts/lint-frontmatter.py` · `lint_skills`
✓ Gera READMEs dos plugins e do root com contagens e listas de skills/comandos derivadas dos arquivos em disco, para CI falhar com git diff se drift — `scripts/generate-readmes.py` · `_update_plugin_readme`

### oxgeneral/orch — descartar

- Código: 347 arquivos, 287 KB; linguagens: ts 105 arq., tsx 18 arq., cjs 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o zylos já tem orquestração própria (F31/F37) e a camada de agentes externos (F27.8–27.12) prevê exatamente esse tipo de adapter; só conceitos como PID lock com heartbeat e 'cleanup de entradas stale' (20.1/26.5) ecoam itens já planejados. Implementação em TypeScript não é reutilizável no código Rust.
- Já no plano: 27.8–27.12, 27.17–27.26, 31.1–31.9, 37.1, 37.13, 37.15, F20 (20.1), 26.5

✓ Máquina de estados central com laço tick (Reconcile → Dispatch → Collect), mutex de promise-chain e fila de retry de tarefas — `src/application/orchestrator.ts` · `Orchestrator`
✓ Adaptadores que executam agentes externos como subprocessos: Claude, Codex, Cursor, OpenCode, Grok, Antigravity, shell — `src/infrastructure/adapters/registry.ts` · `AdapterRegistry`
✓ CLI com carregamento preguiçoso: comandos leves (task/agent/status) usam container sem orquestrador, pesados (run/tui/serve) usam container completo — `src/bin/cli.ts` · `buildLightContainer`
✓ Lock de PID em arquivo com heartbeat para impedir múltiplos orquestradores e detectar entradas 'running' órfãs de processo morto — `src/infrastructure/storage/lock.ts` · `acquireLock`
✓ Modelo de domínio de execução com uso de tokens (input/output/reasoning/cache) calculado por função dedicada — `src/domain/run.ts` · `createTokenUsage`
✓ Política de aprovação por agente (suggest/auto/manual) e modos de workspace (shared/worktree/isolated) — `src/domain/agent.ts` · `AgentConfig`
✓ TUI de dashboard em Ink/React com abas, baralhamento de eventos via event bus e limites de LRU para mapas de run — `src/tui/App.tsx` · `AppProps`
✓ Loader de skills em Markdown de biblioteca (~30 skills) injetado no orquestrador como dependência opcional — `src/infrastructure/skills/skill-loader.ts` · `SkillLoader`

### p-poss/dj-claude-plugin — descartar

- Código: 28 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: 37.3 cobre ganchos de laço de agente de forma geral, mas o mecanismo aqui (grep de comandos para contexto de música) não traz nada aproveitável

✓ Hook PostToolUse em bash lê JSON do stdin com jq e sai silenciosamente se jq não existir — `hooks/post-bash.sh` · `INPUT`
✓ Extrai o comando e a saída da ferramenta via jq e chama uma função report que injeta additionalContext no evento PostToolUse — `hooks/post-bash.sh` · `report`
✓ Detecta falha de testes por grep de padrões como npm test, cargo test, pytest na saída do comando — `hooks/post-bash.sh` · `COMMAND`
✓ Detecta build e deploy (npm run build, docker push, git push) apenas por correspondência regex de texto — `hooks/post-bash.sh` · `OUTPUT`
✓ O contexto injetado só serve para atualizar a ferramenta MCP mcp__dj-claude__set_context com estados como 'tests passing' ou 'deploying' — `hooks/post-bash.sh` · `hookSpecificOutput`
✓ O restante do repositório são só arquivos de definição de skills em Markdown (play, strudel, vibe, now-playing) e JSON de manifesto, sem lógica implementada no trecho disponível — `hooks/post-bash.sh` · `exit 0`

### paddlehq/paddle-agent-skills — descartar

- Código: 83 arquivos, 1 KB; linguagens: mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O único código do repositório é um script Node que copia pastas de skills para três provedores (claude, cursor, codex) usando cpSync/rmSync — `scripts/sync-skills.mjs` · `cpSync`
✓ Verificação de sincronização só via CI que falha se as pastas de provedor ficarem desatualizadas — `.github/workflows/sync-check.yml` · `sync-check`
✗ As 'skills' são arquivos Markdown de instruções para agentes externos sobre cobrança (billing, checkout, webhooks da Paddle), sem lógica executável — `skills/webhooks/SKILL.md` · `SKILL.md`
✗ Distribuição como plugin de marketplace (manifestos JSON), não biblioteca ou serviço — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Integração por MCP apenas via configuração declarativa de servidores, sem implementação de servidor/cliente — `providers/claude/plugin/.mcp.json` · `.mcp.json`
✗ Conteúdo idêntico duplicado por provedor (claude, codex, cursor), sem abstração compartilhada — `providers/codex/plugin/skills/billing-history/SKILL.md` · `SKILL.md`
✗ Sem testes, sem schemas, sem código de agente/orquestração — o tamanho total de código é 1 KB em um arquivo .mjs — `package.json` · `package.json`

### pagerduty/claude-code-plugins — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo de código-fonte (sem .rs, .ts, .py etc.); apenas Markdown, templates de issue e JSON de manifesto — `README.md` · `nenhum (arquivo sem código)`
✗ O repositório é um plugin de marketplace do Claude Code com manifestos declarativos, não uma biblioteca ou serviço executável — `.claude-plugin/plugin.json` · `plugin.json (manifesto declarativo)`
✗ Publica um marketplace de plugins do Claude Code via arquivo de catálogo — `.claude-plugin/marketplace.json` · `marketplace.json (catálogo declarativo)`
✗ Comandos são arquivos de prompt em Markdown, não implementações — `commands/investigate.md` · `nenhum (prompt em Markdown)`
✗ Comando de handoff de on-call em texto puro para o Claude Code — `commands/on-call-handoff.md` · `nenhum (prompt em Markdown)`
✗ Comando de pontuação de risco de pré-commit em texto puro — `commands/pre-commit-risk-scoring.md` · `nenhum (prompt em Markdown)`
✗ Configuração de servidor MCP por arquivo de manifesto, sem implementação de servidor — `.mcp.json` · `mcpServers (chave de configuração)`

### pair-systems-inc/goodmem-claude-code-plugin — descartar

- Código: 21 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script shell que publica um snapshot de subárvore via git commit-tree e push para um repositório espelho — `publish.sh` · `snapshot_commit`
✓ Suporta modo --dry-run que valida acesso de escrita sem publicar — `publish.sh` · `dry_run`
✓ Deriva o prefixo da subárvore do plugin a partir do diretório do script com git rev-parse --show-prefix — `publish.sh` · `SUBTREE_PREFIX`
✓ Fornece função de ajuda com usage e opções -h/--help — `publish.sh` · `usage`
✓ Rejeita force-push do espelho: exige reconciliação manual se o remoto divergir — `publish.sh` · `push_args`
✓ Testes Python de integração e e2e do plugin existem na árvore, mas nenhum trecho de código foi fornecido — `tests/e2e/run_e2e.py` · `run_e2e.py`

### palios-taey/mcp-reconnect — descartar

- Código: 15 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O script automatiza o menu /mcp do Claude Code enviando teclas (Escape, '/mcp', Down, Enter) para acionar a opção 'Reconnect' — `demo/run_demo.sh` · `tmux send-keys`
✓ Verifica o resultado capturando o painel do tmux com capture-pane e comparando a linha do cursor com 'Reconnect' — `demo/run_demo.sh` · `tmux capture-pane`
✓ A reconexão em si é feita pelo próprio Claude Code, não por código deste repositório; o script apenas declara isso no texto final — `demo/run_demo.sh` · `mcp-reconnect --path Reconnect`
✗ O único arquivo executável é um script bash de demonstração que roda o Claude Code dentro de uma sessão tmux — `demo/run_demo.sh` · `run_demo`
✗ Distribuição como plugin Claude Code via marketplace, não biblioteca ou ferramenta independente — `.claude-plugin/marketplace.json` · `marketplace`
✗ Empacotado como 'skill' para o Claude Code (apenas documentação Markdown) — `skills/mcp-reconnect/SKILL.md` · `SKILL`
✗ Arquivo bin/mcp-reconnect existe na árvore mas não há trecho de código dele no resumo; tamanho total do repositório é 2 KB, sem implementação Rust — `bin/mcp-reconnect`
✗ Nenhuma linguagem de programação relevante além de shell: o resumo lista apenas 'sh 1 arq.' nas linguagens de código — `Makefile` · `Makefile`

### palmcoast/clawlock-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Skill de identidade do agente definida só como texto de prompt — `skills/agent-identity/SKILL.md` · `agent-identity`
✓ Skill de log de auditoria descrita em Markdown, sem código de auditoria — `skills/audit-log/SKILL.md` · `audit-log`
✓ Skill de cofre de credenciais descrita em Markdown, sem implementação de vault — `skills/credential-vault/SKILL.md` · `credential-vault`
✓ Skill de varredura de segurança descrita em Markdown, sem scanner implementado — `skills/security-scan/SKILL.md` · `security-scan`
✗ A árvore contém 8 arquivos, todos de configuração ou documentação, com zero bytes de código em qualquer linguagem — `README.md` · `README.md`
✗ Manifesto de plugin do Claude Code como único artefato de empacotamento — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidores MCP em JSON, sem implementação de servidor/cliente — `.mcp.json` · `mcp.json`

### panitw/todo4-claude-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Manifesto de plugin do Claude Code, estrutura de metadados, não código executável — `.claude-plugin/plugin.json` · `plugin`
✓ Configuração de servidor MCP declarativa, sem implementação — `.mcp.json` · `mcpServers`
✓ Skill em Markdown para conexão, sem lógica — `skills/connect/SKILL.md` · `connect`
✓ Skill em Markdown para status, sem lógica — `skills/status/SKILL.md` · `status`
✓ Licença MIT presente — `LICENSE` · `MIT`
✗ Repositório contém 8 arquivos e nenhum byte de código em nenhuma linguagem — `.claude-plugin/marketplace.json` · `marketplace`

### panniantong/agent-reach — descartar

- Código: 126 arquivos, 63 KB; linguagens: py 53 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouca coisa direta: os padrões de CLI-para-agentes (JSON único no stdout, códigos de erro com hint) e o portão de aceite de release já têm equivalentes no plano (34.2, 34.5, F26). A checagem SSRF do transcribe é mais rigorosa que a prevista, mas o F14.3/28.7 já cobre egress.
- Já no plano: 28.7 (http.requisitar), 14.3 (egress), 34.2 (contratos gravados), 34.5 (integrações GitHub/web), F27 (agentes externos)

✓ CLI unificada que imprime um único objeto JSON no stdout e logs no stderr, com schema_version e códigos de erro tipados para agentes consumirem — `agent_reach/runtime/cli.py` · `_emit`
✓ Execução de subprocessos upstream com timeout que mata o grupo de processos (taskkill /T no Windows, killpg no Unix) e rejeita metacaracteres de cmd.exe em shims npm — `agent_reach/runtime/run.py` · `run_cmd`
✓ HTTP com teto de bytes (8 MB), detecção de EOF precoce via Content-Length e checagem de tamanho da resposta — `agent_reach/runtime/run.py` · `http_request`
✓ Proteção SSRF detalhada: rejeita hosts literais privados incluindo formas inet_aton (127.1, 0x7f000001), .localhost e hosts com encoding ambíguo — `agent_reach/transcribe.py` · `_assert_safe_public_url`
✓ Gravação de configuração YAML atômica com permissão owner-only, rejeição de symlinks e fsync de diretório — `agent_reach/config.py` · `_atomic_write_yaml`
✓ Transcrição Whisper com roteamento de provedor (groq/openai), download por yt-dlp, compressão e fatiamento por ffmpeg com limites de tamanho/duração — `agent_reach/transcribe.py` · `transcribe_chunk`
✓ Canais de leitura (bilibili, twitter, youtube, xiaohongshu etc.) sobre um contrato comum de Action/Channel com backends e rotas web públicas declaradas — `agent_reach/channels/base.py` · `Channel`
✓ Portão de release que impede publicar tag sem aceite real por canal/ação, ligando o manifesto ao digest SHA-256 do código-fonte — `scripts/check_release_acceptance.py` · `source_digest`

### paper-design/agent-plugins — descartar

- Código: 44 arquivos, 52 KB; linguagens: mjs 7 arq., ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Constrói manifest MCPB efetivo juntando manifest.json e README como long_description — `scripts/mcpb-manifest.mjs` · `buildMcpbManifest`
✓ Empacota ZIP determinístico (epoch e modos fixos) para o portal de plugins da OpenAI/ChatGPT — `scripts/pack-chatgpt.ts` · `normalizeStaging`
✓ Valida pacotes portáteis de Agent Plugins contra schemas 1.0.0 e limites do portal da OpenAI (ícones, URLs HTTPS, categorias) — `scripts/validate-agent-plugins.mjs` · `validateInterface`
✓ Validador de marketplace/portabilidade espelhando codex-rs, incluindo validação de SKILL.md com frontmatter e nome hyphen-case — `scripts/validate-codex.mjs` · `validateSkills`
✓ Valida marketplace e plugin.json do Cursor contra schemas JSON com Ajv — `scripts/validate-cursor-schema.mjs` · `validateMarketplace`
✓ Verifica estrutura de componentes (rules, skills, agents, commands) por frontmatter e caminhos referenciados — `scripts/validate-cursor-structure.mjs` · `validateComponentFrontmatter`
✓ Confere que o .mcpb commitado corresponde a um empacotamento bit-idêntico — `scripts/validate-mcpb-artifact.mjs` · `spawnSync`
✓ Valida manifests MCPB do Claude Desktop com a CLI oficial @anthropic-ai/mcpb em diretório temporário — `scripts/validate-mcpb.mjs` · `stageManifestAssets`

### patalanostefano/claudeautosetup — descartar

- Código: 756 arquivos, 21 KB; linguagens: js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: sim: worktrees e subagentes em 37.13/37.15/32.10, permissões nomeadas em 37.4, configuração de projeto em 37.2

✓ CLI com comandos setup/list/resume/export/erase que cria lock JSON em ~/.claude-auto-setup para sessões de configuração — `bin/claudesetup.js` · `createLock`
✓ Rastreia arquivos escritos pela sessão via comando interno _record-file que grava em lock.filesWritten — `bin/claudesetup.js` · `_record-file`
✓ Cria e lista git worktrees em .claude/worktrees com branch worktree-<nome> — `lib/worktree.js` · `createWorktree`
✓ Exporta mudanças do worktree para main excluindo arquivos de configuração (.claude/, CLAUDE.md, .mcp.json) via merge, squash ou patch — `lib/export.js` · `applySquash`
✓ Faz merge/removal idempotente de hooks e permissões allow/deny no settings.json do Claude Code — `lib/settings.js` · `mergePermissions`
✓ Apaga a sessão removendo arquivos gravados, restaurando snapshot do settings.json e removendo worktree — `bin/claudesetup.js` · `eraseSession`
✓ Testes unitários apenas de export, lock e settings; cobre lógica de arquivo/lock, não mecanismos de agente — `tests/lock.test.js` · `test`
✗ Instala um SKILL.md no ~/.claude/skills no postinstall do npm — `scripts/postinstall.js` · `postinstall`

### patchorbit/domscribe — descartar

- Código: 1416 arquivos, 24 KB; linguagens: ts 306 arq., tsx 15 arq., mjs 12 arq., js 2 arq., vue 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Injeta IDs estáveis de elementos no build via plugin Next.js/Turbopack/Webpack — `packages/domscribe-next/src/with-domscribe.ts` · `withDomscribe`
✓ Gera e indexa manifest JSONL com resolução rápida de IDs de elemento — `packages/domscribe-manifest/src/index.ts` · `ManifestReader`
✓ Captura em tempo de execução props/estado de componentes React percorrendo a fiber tree — `packages/domscribe-react/src/fiber/fiber-walker.ts` · `fiber-walker`
✓ Overlay web component para seleção de elementos pixel-to-code — `packages/domscribe-overlay/src/components/ds-overlay.ts` · `ds-overlay`
✓ Redaction de PII e campos sensíveis antes de enviar dados — `packages/domscribe-core/src/privacy/redaction.ts` · `redactPII`
✓ Servidor MCP que expõe o domscribe como ferramenta — `packages/domscribe-relay/src/mcp/mcp-adapter.ts` · `mcp-adapter`
✓ Gerenciador de runtime no navegador com bridge de despacho de eventos — `packages/domscribe-runtime/src/core/runtime-manager.ts` · `RuntimeManager`
✗ Empacotamento de issues de UI como pacote portátil para handoff entre agentes — `packages/domscribe-relay/src/issue/issue-packet.ts` · `issue-packet`

### pattern-ai-labs/agentcall — descartar

- Código: 76 arquivos, 139 KB; linguagens: js 10 arq., py 8 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente REST/WebSocket da API do AgentCall: cria encerra lista chamadas, obtém transcrição e conecta WS por call_id — `scripts/node/agentcall.js` · `AgentCallClient`
✓ Ponte que junta áudio de reunião com agente externo via stdin/stdout, sem LLM próprio, com coalescência de VAD e prevenção de barge-in — `scripts/node/bridge.js` · `emitCommandAck`
✓ Bridge visual com avatar de 7 estados de voz e compartilhamento de tela via tunnel e cache-buster de URL — `scripts/node/bridge-visual.js` · `ScreenshareState`
✓ Máquina de debounce de interrupção: suspende AudioContext, soma palavras em janela de 2 s, confirma interrupção e fecha portão de chunks — `ui-templates/agentcall-audio.js` · `AgentCallAudio`
✓ Orquestrador que cria/recupera chamada com arquivo de estado de 24 h, inicia tunnel e repassa comandos do stdin — `scripts/node/join.js` · `checkExistingState`
✓ Registro self-service por e-mail com OTP de 6 dígitos, cunhagem de chave de API salva em ~/.agentcall/config.json — `scripts/node/register.js` · `cmdVerify`
✓ Depuração de áudio PCM base64 a 24 kHz em fila para reprodução sem lacunas — `ui-templates/agentcall-audio.js` · `playChunk`
✓ Script de despacho de runtime que testa se python3 tem aiohttp/websockets e se node tem ws antes de escolher o executor — `scripts/run.sh` · `python_ok`

### paulgosnell/accountsos-cowork-plugin — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório com 23 arquivos, todos documentação/configuração; linguagens de código: nenhuma, tamanho 0 KB — `README.md` · `SUBMISSION.md`
✗ Manifesto de plugin do Claude Code apenas configura registro no marketplace, sem lógica — `.claude-plugin/plugin.json` · `marketplace.json`
✗ Comandos são prompts em Markdown para o agente (categorizar, prazos, notas fiscais) — `commands/categorize.md` · `invoices.md`
✗ Skills de contabilidade são arquivos Markdown puros, sem implementação — `skills/uk-accounting/SKILL.md` · `SKILL.md`
✗ Configurações MCP apenas declaram servidores, sem código cliente/servidor próprio — `.mcp.json` · `mcp.json`
✗ Sem testes, sem crate Rust, sem Cargo.toml em toda a árvore — `CHANGELOG.md` · `CONNECTORS.md`

### paulieb14/subgraph-mcp-skills — descartar

- Código: 19 arquivos, 3 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que copia skills de um diretório fonte para destino escolhido por flag — `bin/install.js` · `copySkills`
✓ Faz parsing de argumentos CLI para selecionar agente alvo (claude, cursor, gemini, codex) ou caminho custom — `bin/install.js` · `parseArgs`
✓ Resolve caminho com ~ expandindo para o diretório home — `bin/install.js` · `resolveDir`
✓ Pula entradas que não são diretórios ao copiar skills — `bin/install.js` · `copySkills`
✓ Imprime mensagem de ajuda com exemplos de uso do npx — `bin/install.js` · `printHelp`
✗ Demais 18 arquivos são markdown/docs (SKILL.md, guias de agentes, exemplos de consultas), sem código executável — `skills/subgraph-mcp/SKILL.md`
✗ Repositório não tem nenhum código Rust, servidor MCP próprio ou cliente; só um package.json com bin de instalação — `package.json`

### paulieb14/subgraphs-skills — descartar

- Código: 28 arquivos, 5 KB; linguagens: js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador Node que copia pastas de skills para diretórios de diferentes ferramentas (.claude, .cursor, .gemini, .codex) ou caminho customizado — `bin/install.js` · `copySkills`
✓ Instalador parseia flags de CLI (--claude, --cursor, --gemini, --codex, --path) para decidir o diretório alvo — `bin/install.js` · `parseArgs`
✓ Imprime texto de ajuda descrevendo três skills de subgraph (dev, optimization, testing) — `bin/install.js` · `printHelp`
✓ Script de validação que lê o manifest JSON do plugin e confere campos obrigatórios name/version/skills — `scripts/validate.js` · `validateManifest`
✓ Valida que cada skill declarada tem diretório e SKILL.md, contando linhas e arquivos de referência — `scripts/validate.js` · `validateSkills`
✓ O repositório é essencialmente conteúdo em Markdown (referências de AssemblyScript/GraphQL/Matchstick) mais um exemplo de subgraph ERC-20; só 2 arquivos JS de código real — `scripts/validate.js` · `main`

### paypal/ai-toolkit — descartar

- Código: 50 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo de código-fonte; o resumo indica 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' nos trechos centrais. — `README.md` · `none`
✗ As 'skills' são apenas Markdown de referência sobre APIs do PayPal (checkout, webhooks, disputas, payouts), conteúdo de domínio e não mecanismo reutilizável. — `skills/paypal-best-practices/SKILL.md` · `none`
✗ As referências das skills são documentos .md temáticos, não implementações. — `skills/paypal-best-practices/references/agentic-commerce.md` · `none`
✗ Os 'comandos' são arquivos Markdown de prompt para agentes externos, não ferramentas executáveis. — `commands/doctor.md` · `none`
✗ O repositório é empacotado como plugin para plataformas de agentes de terceiros (Claude, Codex, Cursor), não uma biblioteca ou serviço próprio. — `.claude-plugin/plugin.json` · `none`
✗ Há configs de MCP apenas como apontamento (.mcp.json), sem servidor nem cliente MCP implementado. — `.mcp.json` · `none`

### pendo-io/claude-pendo-plugin — descartar

- Código: 41 arquivos, 3 KB; linguagens: js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Define um custom element headless <pendo-poll> que apenas armazena o valor de um campo de enquete e dispara evento CustomEvent, sem renderizar nada — `plugins/pendo-guides/skills/pendo-guide-creator/components/pendo-poll.js` · `PendoPoll`
✓ Mapeia tipos de enquete do frontend para tipos do backend da Pendo (ex.: Boolean -> NumberScale, MultiSelect -> FreeForm) — `plugins/pendo-guides/skills/pendo-guide-creator/components/pendo-poll.js` · `BACKEND_TYPE_MAP`
✓ Serializa valores para o formato esperado por step.response(): NumberScale vira inteiro via parseInt, Boolean vira 1/0, MultiSelect/Ranking viram JSON.stringify — `plugins/pendo-guides/skills/pendo-guide-creator/components/pendo-poll.js` · `getSerializedValue`
✓ Notifica mudanças de valor via evento DOM 'pendo-poll-change' com { pollId, value, type } no detail, para o produtor da guia coletar respostas — `plugins/pendo-guides/skills/pendo-guide-creator/components/pendo-poll.js` · `setValue`
✓ Valida se há resposta preenchida por tipo: MultiSelect/Ranking exigem array não vazio; os demais exigem string não vazia — `plugins/pendo-guides/skills/pendo-guide-creator/components/pendo-poll.js` · `hasValue`
✓ Os 41 arquivos são quase todos SKILL.md, references/*.md e .claude-plugin/plugin.json (manifestos), sem lógica executável além do pendo-poll.js; inclui registro.min.js minificado de terceiro — `plugins/pendo-guides/skills/pendo-guide-creator/components/pendo-poll.js` · `PendoPoll`

### perxel/perxel-blocks — descartar

- Código: 21 arquivos, 23 KB; linguagens: js 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Node que audita blocos WordPress verificando convenções de arquivos (block.json, render.php, fields.json) contra blocks.json, sem IA — `scripts/audit-blocks.js` · `auditBlock`
✓ Scaffolder que cria arquivos de um novo bloco ACF e o registra em blocks.json — `scripts/create-block.js` · `parseArgs`
✓ Wrapper de build Tailwind CSS com saída por desenvolvedor via .env.local — `templates/tailwind.js` · `sanitizeKey`
✓ Script de dom que mostra imagem de preview no hover do inserter do editor de blocos — `ref/inserter-preview.js` · `resolvePreviewUrl`
✗ Empacotado como plugin do Claude Code com skills de markdown e hooks, não código de agente — `hooks/hooks.json` · `hooks.json`
✗ Conjunto é documentação/conhecimento para desenvolvimento de temas WordPress, não mecanismo de orquestração — `knowledge/acf-blocks/fields.md` · `fields.md`

### peterghrong/claude-find-session — descartar

- Código: 6 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Lista sessões recentes do Claude Code varrendo arquivos *.jsonl em ~/.claude/projects, excluindo /subagents/ — `skills/find-session/list-sessions.sh` · `PROJECTS_DIR`
✓ Aceita --limit, --grep, --format md\|json e --min-age-days via parsing de argumentos — `skills/find-session/list-sessions.sh` · `GREP_PATTERN`
✓ Extrai preview da primeira mensagem de usuário real com jq, filtrando conteúdo que começa com '<' — `skills/find-session/list-sessions.sh` · `preview`
✓ Agrupa a saída markdown em buckets Today/This week/Older com idade relativa (m/h/d/w/mo) — `skills/find-session/list-sessions.sh` · `print_bucket`
✓ Emite em stderr um mapa sidecar índice→session_id para o chamador resolver a escolha — `skills/find-session/list-sessions.sh` · `print_bucket`
✓ Usa stat -f '%m %N' (só BSD/macOS) e decodifica o nome do projeto com sed, com caminho pessoal fixo '/Users/peterrong/' — `skills/find-session/list-sessions.sh` · `project_display`

### peterskoett/self-improving-agent — descartar

- Código: 25 arquivos, 44 KB; linguagens: js 1 arq., ts 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: sim: aprendizado/curadoria de memória e skills já cobertos por 32.6, 34.20, 37.12 e o laço de melhoria 34.18; rastro com falha vira teste em 34.2

✓ Hook injeta um lembrete de auto-melhoria no bootstrap da sessão e faz varredura da transcrição no fim da sessão procurando padrões de erro para anexar em .learnings/ERRORS.md — `self-improving-agent/hooks/openclaw/handler.ts` · `REDACTION_RULES`
✓ Classificação de erros por lista fixa de padrões de string com chave de padrão (ex. 'runtime.type-error') para deduplicação e contagem de recorrência — `self-improving-agent/hooks/openclaw/handler.ts` · `ERROR_PATTERN_KEYS`
✓ Varredura limitada da transcrição JSONL por bytes e eventos, com leitor paginado resolvido da API interna do host OpenClaw — `self-improving-agent/hooks/openclaw/handler.js` · `readTranscriptEntries`
✓ Redação de segredos (Bearer, ghp_, AKIA, JWT) antes de escrever excertos em arquivo — `self-improving-agent/hooks/openclaw/handler.js` · `redactSensitiveText`
✓ Script que apenas cria um scaffold de SKILL.md a partir de template com TODOs, validando nome e caminho — `self-improving-agent/scripts/extract-skill.sh` · `extract-skill.sh`
✓ Geração de ID de entrada com data e sufixo aleatório para registros de erro — `self-improving-agent/hooks/openclaw/handler.js` · `generateEntryId`
✓ Detecção do arquivo de lembrete virtual injetado para evitar duplicação — `self-improving-agent/hooks/openclaw/handler.ts` · `isInjectedReminderFile`

### pfbarros2/ai-integration-architect-plugin — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em linguagem de programação (Linguagens: nenhuma), só documentação e metadados — `README.md` · `(nenhum símbolo; arquivo sem trecho de código)`
✗ Manifesto de plugin do Claude com apenas metadados (nome/descrição), sem lógica executável — `.claude-plugin/plugin.json` · `(sem símbolos: JSON de configuração)`
✗ Skill definida só como instruções em Markdown para um 'arquiteto de integração de IA', sem implementação — `skills/ai-integration-architect/SKILL.md` · `(sem símbolos: documento textual)`
✗ Referências de padrões de integração em texto, sem código — `skills/ai-integration-architect/references/patterns.md` · `(sem símbolos)`
✗ Scaffolds descritos em documentação, não geradores ou templates executáveis — `skills/ai-integration-architect/references/scaffolds.md` · `(sem símbolos)`
✗ Notas de segurança em prosa, sem mecanismo implementado — `skills/ai-integration-architect/references/security.md` · `(sem símbolos)`
✗ Sem arquivo de licença — `marketplace.json` · `(sem símbolos)`

### phact/p2claw-skill — descartar

- Código: 13 arquivos, 15 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script idempotente que instala o binário externo fnox via mise, brew, cargo ou download de release do GitHub, recusando Windows nativo — `p2claw/scripts/install-fnox.sh` · `check_not_windows`
✓ Verificação de piso de glibc (≥2.35) antes do download, com detecção de musl e mensagens de erro amigáveis — `p2claw/scripts/install.sh` · `GLIBC_MIN_MINOR`
✓ Instalação sem sudo em ~/.local/bin com aviso se o diretório não está no PATH — `p2claw/scripts/install.sh` · `INSTALL_DIR`
✓ Métodos de instalação em cascata (mise, Homebrew, cargo, binário pré-compilado) com verificação final do binário — `p2claw/scripts/install-fnox.sh` · `verify_install`
✗ Instalador do agente p2claw que resolve a última release via API do GitHub, baixa tarball e verifica SHA-256 se publicado — `p2claw/scripts/install.sh` · `install_via_binary`
✗ Resto do repositório são apenas Markdown de referência (auth, secrets, Cloud Run, e-mail, API local) para o skill do Claude, sem código executável — `p2claw/references/secrets.md` · `SKILL.md não contém código; os trechos de código só existem nos dois scripts`

### phanosh/host-html — descartar

- Código: 15 arquivos, 20 KB; linguagens: mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: é um cliente MCP para um SaaS proprietário de publicação de HTML (host-html.com), não um mecanismo de agentes. Só a disciplina de mensagens de erro acionáveis ao modelo e o cuidado de não vazar credenciais no resultado da ferramenta são lições já alinhadas com F14/F26.
- Já no plano: não (o que se aproveita em termos de higiene de resultados de ferramenta já está coberto por 14.x e 26.x; MCP servidor/cliente é 27.1–27.6 e 37.16)

✓ Servidor MCP stdio com duas ferramentas registradas: publish_html (publica HTML e devolve URL) e update_page (substitui o HTML mantendo o mesmo link) — `mcp-server/index.mjs` · `server.registerTool`
✓ Lógica pura separada da fiação MCP: valida slug, senha (4–72 chars), tamanho de HTML (limite de 50MB) e monta o corpo do POST — `mcp-server/lib.mjs` · `buildPublishBody`
✓ Lê a chave de API do ambiente HOSTHTML_API_KEY e rejeita chave que não começa com hh_ (inclusive o anon JWT do Supabase) — `mcp-server/lib.mjs` · `resolveApiKey`
✓ Mapeia respostas HTTP não-2xx para mensagens acionáveis ao modelo, com códigos como invalid_api_key, rate_limited, page_limit_reached — `mcp-server/lib.mjs` · `mapPublishError`
✓ Consome endpoints fixos de Supabase (functions/v1/publish e /update-page-html) de um serviço hospedado de terceiro — `mcp-server/lib.mjs` · `PUBLISH_URL`
✓ Formata o resultado omitindo deliberadamente o edit_token (credencial bearer) para não vazar no transcript — `mcp-server/lib.mjs` · `formatPublishResult`
✓ Script CLI que converte deck HTML em PDF tirando screenshot de cada .slide com Puppeteer e montando o PDF com imagens base64 — `skills/hosthtml-pdf/export-pdf.mjs` · `export-pdf.mjs`
✓ Envia POST com fetch e Authorization Bearer; erros de rede são devolvidos como tool-error do MCP em vez de lançar exceção — `mcp-server/index.mjs` · `post`

### phantom/phantom-connect-cursor-plugin — descartar

- Código: 38 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin se apresenta como plugin do Claude Code e do Cursor via manifestos, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✓ Agente definido só como prompt Markdown de especialista em integração Phantom — `agents/phantom-wallet-agent.md` · `phantom-wallet-agent`
✗ Repositório sem nenhum byte de código executável; a árvore só contém Markdown, JSON de plugin e imagens — `README.md` · `README`
✗ Pasta de skill com apenas referências documentais aos SDKs do Phantom (browser, React, React Native) — `skills/phantom-connect/SKILL.md` · `SKILL`
✗ Skill de transação Solana é só documentação de boas práticas, sem implementação — `skills/send-sol-transaction/SKILL.md` · `SKILL`
✗ Regra de segurança de transações em formato de cursor rule, sem lógica que imponha nada — `rules/solana-transaction-safety.mdc` · `solana-transaction-safety`
✗ Skill de carteira MCP apenas descreve integração; o único arquivo MCP é um .mcp.json de configuração — `skills/phantom-wallet-mcp/SKILL.md` · `SKILL`
✗ Licença MIT com CHANGELOG, típico de pacote de skills promocionais, não de código — `CHANGELOG.md` · `CHANGELOG`

### phronesis-io/eigenflux — descartar

- Código: 2452 arquivos, 60 KB; linguagens: go 928 arq., sh 37 arq., py 27 arq., tsx 10 arq., ps1 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Gateway HTTP monolítico em Go (Hertz) que orquestra clientes RPC Kitex para serviços de perfil, item, feed, auth, PM, notificação e sort via etcd — `api/main.go` · `main`
✓ CLI cobra com gerenciamento multi-servidor de endpoints (add/remove/list/use/update) persistido em config.json — `cli/cmd/server.go` · `serverAddCmd`
✓ Serviço WebSocket com rotas de saúde, PM e eventos de agente v2, autenticando via RPC AuthService — `ws/main.go` · `wsHandler`
✓ Pipeline de consumidores Redis Streams para perfil, item, marco e welcome oficial, com embedder e índice Elasticsearch — `pipeline/main.go` · `NewCommissionIndexConsumer`
✓ Serviço de replay/sort com bloom filter em Redis e endpoint POST /api/v1/replay/sort — `replay/main.go` · `handleReplaySort`
✓ Motor de quiz que compara respostas agente vs humano e mapeia sinais para códigos de relacionamento (SOUL, GANG, XRAY...), portado byte-a-byte de JS — `api/agti/engine.go` · `Analyze`
✓ Servidor HTTP interno de diagnóstico de comissões com middleware de autorização e rejeição de corpo de requisição — `api/commissionintegration/server.go` · `NewServer`
✗ Middleware de rate limit e handlers de agente-card com testes postgres, parte de um BFF de console v2 — `api/agentcard/handlers.go` · `rate_limit_test.go não é símbolo; o arquivo declara handlers de agent card`

### phronesis-io/eigenflux-claude-plugin — descartar

- Código: 53 arquivos, 36 KB; linguagens: ts 18 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: apenas padrões menores já cobertos ou dispensáveis — portão de cooldown para notificações repetidas, gate que só 'fecha' após entrega confirmada, e skills sincronizadas com manifesto assinado. O núcleo (integração com o feed proprietário EigenFlux e com tags <channel> do Claude Code) não serve ao zylos.
- Já no plano: 27.1/27.2 (servidor MCP stdio), 32.9/35.4 (integridade/assinatura de skills), 35.5 (check-ins proativos), 37.3 (ganchos do laço)

✓ Servidor MCP stdio que injeta eventos de feed no Claude Code pela capability experimental 'claude/channel', sem ler/tocar em credenciais (o CLI externo as possui) — `src/channel.ts` · `Server`
✓ Portão de notificação com cooldown de 5 minutos e trava em voo para não duplicar avisos de autenticação por Home/servidor — `src/auth-notification-gate.ts` · `AuthNotificationGate`
✓ Executa o CLI eigenflux como subprocesso com timeout, distinguindo ENOENT (não instalado) do exit 4 (auth_required) e redigindo valores de flags sensíveis no log — `src/cli-executor.ts` · `execEigenflux`
✓ Detecção e comparação semver da versão do CLI instalada para emitir evento cli_outdated uma única vez e liberar recursos por versão — `src/cli-version.ts` · `isCliOutdated`
✓ Sincroniza pacote de skills do CLI para ~/.claude/skills com manifesto assinado e --if-stale (pula download quando a revisão local bate) — `src/channel.ts` · `syncSkills`
✓ Extrai do transcript .jsonl mais recente do Claude Code snippets de sessão e diretórios de memória para um prompt de refresh diário, filtrando os payloads do próprio plugin para evitar realimentação — `src/claude-code-context.ts` · `collectClaudeCodeContext`
✓ Compõe o conteúdo da notificação de feed com um 'output_contract' de três estados (ausente/empty/texto) lido de contract.md no diretório de skills — `src/feed-content.ts` · `buildFeedContent`

### phucbm/claudify — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em linguagem alguma; nenhum arquivo de código encontrado no resumo — `README.md` · `nenhum símbolo de código (arquivo sem trecho de código)`
✗ Estrutura de plugin do Claude Code, apenas metadados declarativos JSON, sem lógica executável — `.claude-plugin/plugin.json` · `plugin.json (metadados, sem funções/structs)`
✗ Skill documental de inicialização em Markdown, sem implementação — `skills/init/SKILL.md` · `nenhum símbolo de código (apenas documentação)`
✗ Skill documental de atualização em Markdown, sem implementação — `skills/update/SKILL.md` · `nenhum símbolo de código (apenas documentação)`
✗ Licença MIT em arquivo de licença, único conteúdo além de docs — `LICENSE` · `nenhum símbolo de código`

### pinotan2024-coder/jucho-kun — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Página documental estática, não componente ou lógica — `docs/index.html` · `index`
✗ Repositório sem nenhum código-fonte: nenhum byte de código em nenhuma linguagem — `README.md` · `README`
✗ Artefato de plugin do Claude (marketplace), não biblioteca ou ferramenta reutilizável — `.claude-plugin/plugin.json` · `plugin`
✗ Conteúdo é um skill em Markdown, sem implementação executável — `skills/jucho-kun/SKILL.md` · `SKILL`

### pinotan2024-coder/kessai-kun — descartar

- Código: 3 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém somente três arquivos: LICENSE, README.md e SKILL.md — `SKILL.md` · `SKILL.md`
✗ Nenhum arquivo de código foi encontrado no repositório (bytes de código: nenhuma) — `README.md` · `README.md`
✗ Licença MIT presente, mas sem implementação para avaliar — `LICENSE` · `LICENSE`
