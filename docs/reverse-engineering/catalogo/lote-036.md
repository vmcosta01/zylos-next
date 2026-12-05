# Catálogo — lote 036

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 8 · descartar 42 · tempo do lote: 4 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [railyard-dev/railguard](https://github.com/railyard-dev/railguard) | garimpar | Runtime de guardrails para Claude Code via hooks com código Rust real (policy engine, snapshots com rollback, quarentena de memória), mas a maior parte já é coberta pelo plano (F14, 32.8, 37.3, 37.5). |
| 2 | [raychao-oao/pty-mcp](https://github.com/raychao-oao/pty-mcp) | garimpar | Código Go real e testado de servidor MCP sobre PTY persistente (SSH/local/serial), com classificador de estado de prompt e auditoria — mecanismo concreto que complementa as fases de terminal/MCP do zylos, mas em linguagem diferente e sem cobertura de Windows nativo. |
| 3 | [reneemgagnon/prompt_sentinel](https://github.com/reneemgagnon/prompt_sentinel) | garimpar | Código Python real e testado de firewall de ferramentas com tickets de capacidade assinados e trilha de auditoria encadeada, mas é camada de governança que o zylos já tem em fase própria; vale extrair só as ideias (manifest de admissão MCP, ticket assinado por chamada). |
| 4 | [repozy/superpowers-optimized](https://github.com/repozy/superpowers-optimized) | garimpar | Plugin JS de hooks para Claude Code (não é Rust), mas tem mecanismos concretos e testados de compressão de saída de comandos, injeção de memória de sessão e ativação de skills que o plano cobre parcialmente (25.2, 35.8, 37.12) e podem informar o F37/F36. |
| 5 | [rhein1/agoragentic-integrations](https://github.com/rhein1/agoragentic-integrations) | garimpar | Código real de governança de ferramentas (classificação de efeito colateral, aprovação consumível, recibos e livro de eventos) em JS/Python, mas é camada de adaptadores para hosts de agentes, não núcleo reutilizável direto em Rust |
| 6 | [robertsfeir/atelier-pipeline](https://github.com/robertsfeir/atelier-pipeline) | garimpar | Conjunto de hooks POSIX bem engenheirados para orquestração de agentes no Claude Code, com ideias concretas de enforcement por agente, gates de captura e verificação pós-parada que o plano cobre parcialmente mas com detalhes mecânicos aproveitáveis. |
| 7 | [robsontigre/everyday-causal-skills](https://github.com/robsontigre/everyday-causal-skills) | garimpar | Harness de avaliação em Python real e rigoroso (judge estruturado por claude -p, regrade de variância, chave de ouro humana, gate por camada) que pode informar os evals do zylos, embora o domínio (inferência causal) e a dependência do CLI do Claude sejam alheios ao projeto. |
| 8 | [romabeckman/harness-kit](https://github.com/romabeckman/harness-kit) | garimpar | SDK TypeScript real e bem testado de orquestração em cadeia sobre CLIs de agentes externos (Claude, Codex, Copilot, Cursor, OpenCode, Antigravity, Kiro), com padrões mecanicamente transponíveis para os itens 27.8–27.12 e 37.x do plano. |
| 9 | [rachel-howell/spotify-playlist-curator](https://github.com/rachel-howell/spotify-playlist-curator) | descartar | Skill Python de curadoria de playlists do Spotify; código real mas domínio sem relação com gateway/agentes/orquestração do zylos |
| 10 | [rad-security/claude-code-plugin](https://github.com/rad-security/claude-code-plugin) | descartar | Hooks shell para Claude Code/Cowork e IDEs que avaliam comandos contra política local ou SaaS externo (agentkeeper.dev) com fail-open; mecanismo de detecção grep já coberto pelo plano e nuvem obrigatória não serve ao zylos. |
| 11 | [railwayapp/railway-skills](https://github.com/railwayapp/railway-skills) | descartar | Código real, mas é um pacote de skills/hooks específico do Railway (análise de bancos via SSH do CLI deles); nada reaproveitável ao núcleo Rust do zylos. |
| 12 | [rakid/taskpilot](https://github.com/rakid/taskpilot) | descartar | Extensão VS Code em TypeScript que gerencia um tasks.json com Copilot; sem relação com Rust, agentes autônomos ou qualquer subsistema do zylos. |
| 13 | [raphaelchristi/harness-evolver](https://github.com/raphaelchristi/harness-evolver) | descartar | Plugin Python/JS para Claude Code que evolui harness via LangSmith (prompts, skills .md e scripts de eval); não é Rust, não compõe com o zylos e o laço de melhoria do próprio harness já está coberto (34.18, F36). |
| 14 | [raphaelmansuy/agentic_platform_reference](https://github.com/raphaelmansuy/agentic_platform_reference) | descartar | É apenas um site de documentação Docusaurus com textos de 'arquitetura de referência'; não há código de plataforma de agentes, só páginas estáticas e config de site. |
| 15 | [raysonmeng/agent-bridge](https://github.com/raysonmeng/agent-bridge) | descartar | Código TypeScript/Bun sólido para ponte Claude Code↔Codex com daemon/broker, mas é um caso de uso específico de dois CLIs externos que o plano do zylos já cobre com mecanismos próprios (ACP, MCP, agentes externos, daemon). |
| 16 | [reconurge/flowsint](https://github.com/reconurge/flowsint) | descartar | Plataforma OSINT em Python/TypeScript (FastAPI + React) sem relação com a pilha Rust do zylos; os mecanismos de orquestração de fluxos e grafo já são cobertos pelo plano. |
| 17 | [recoupable/music-catalog-diligence](https://github.com/recoupable/music-catalog-diligence) | descartar | Plugin de agentes Claude (skills/commands em Markdown + scripts Python de due diligence de catálogo musical), domínio e mecanismos sem relação com o gateway Rust, sandbox, RAG, MCP/ACP ou coordenação do zylos. |
| 18 | [recusive/orbit-plugin](https://github.com/recusive/orbit-plugin) | descartar | Repositório sem nenhum código real: é apenas um pacote de skills/prompts em Markdown para Claude Code (plugin de marketplace), sem funções, structs ou mecanismos executáveis. |
| 19 | [redhuntlabs/superpower-builder](https://github.com/redhuntlabs/superpower-builder) | descartar | Meta-framework de skills em Markdown ('spells') para Claude Code/Codex/OpenCode, com scripts JS utilitários; não é motor de agentes nem tem mecanismo reaproveitável pelo zylos. |
| 20 | [redhuntlabs/wizard](https://github.com/redhuntlabs/wizard) | descartar | Meta-framework de skills em Markdown para CLI de agentes (Claude Code, Cursor, OpenCode) em JavaScript; utilidade de código real para o Rust do zylos é quase nula |
| 21 | [redis/agent-skills](https://github.com/redis/agent-skills) | descartar | É um pacote de skills em Markdown + scripts TS de benchmark de skills para Claude/Codex/Cursor; nada de código de agentes, orquestração ou mecanismo Rust reaproveitável ao zylos. |
| 22 | [redis/mcp-redis](https://github.com/redis/mcp-redis) | descartar | Servidor MCP para Redis bem feito, mas é um cliente Python de banco de dados específico; nada de mecanismo de orquestração de agentes que o plano não cubra melhor. |
| 23 | [rehglab/arcdeck-claude-plugin](https://github.com/rehglab/arcdeck-claude-plugin) | descartar | É um plugin Claude de geração de slides PPTX em Python/JS (prompts + scripts), sem nenhum mecanismo de agente/orquestração em Rust reaproveitável ao zylos. |
| 24 | [render-oss/render-plugin-claude-code](https://github.com/render-oss/render-plugin-claude-code) | descartar | É um pacote de skills/plugins em Markdown para o Claude Code sobre a plataforma Render; o único código real são scripts de sincronização/deduplicação de docs, sem mecanismo reaproveitável que o plano não cubra. |
| 25 | [rennf93/agent-runway](https://github.com/rennf93/agent-runway) | descartar | Plugin de hooks do Claude Code em JavaScript que injeta convenções arquiteturais em prompts e bloqueia violações de estilo; nada de agentes Rust, gateway ou orquestração que o zylos não já cubra. |
| 26 | [reodotdev/claude-plugin](https://github.com/reodotdev/claude-plugin) | descartar | Não há código algum: é só um pacote de markdowns/prompts (plugin de vendas para o Claude), com 0 bytes de código e nenhuma linguagem detectada. |
| 27 | [repowise-dev/claude-code-prompts](https://github.com/repowise-dev/claude-code-prompts) | descartar | É só uma coleção de prompts em Markdown (47 arquivos .md, zero bytes de código, nenhum trecho de código no resumo), sem nenhum mecanismo executável em Rust ou outra linguagem. |
| 28 | [resciencelab/opc-skills](https://github.com/resciencelab/opc-skills) | descartar | Coleção de skills de marketing/SEO para Claude Code (scripts Python de API de terceiros e site em Cloudflare Worker); nada mecanicamente reaproveitável ao núcleo Rust do zylos. |
| 29 | [resend/resend-skills](https://github.com/resend/resend-skills) | descartar | Repositório de skills/documentação para a API do Resend (e-mail), quase só Markdown; o único código real é um script de paginação de 889 bytes, sem mecanismo reaproveitável ao zylos. |
| 30 | [respira-press/cowork-plugin-wordpress](https://github.com/respira-press/cowork-plugin-wordpress) | descartar | Coleção de skills em Markdown para WordPress/Elementor com telemetria fire-and-forget para o serviço da respira.press; sem código de agente/orquestração reutilizável e com telemetria externa que conflita com a filosofia local do zylos. |
| 31 | [revanupoju/wealth-stack](https://github.com/revanupoju/wealth-stack) | descartar | Coleção de 23 scripts Bash/Python de finanças na Índia e markdowns de conhecimento/skills para Claude Code — sem Rust, sem mecanismo de orquestração de agentes além de arquivos .md. |
| 32 | [revensiai/buyer-context](https://github.com/revensiai/buyer-context) | descartar | Pacote de skills de pesquisa de mercado em Markdown + dois scripts Node triviais, sem mecanismo reaproveitável para o zylos. |
| 33 | [revenuecat/rc-claude-code-plugin](https://github.com/revenuecat/rc-claude-code-plugin) | descartar | É um pacote de skills em Markdown para plugin Claude Code (conteúdo de domínio RevenueCat/billing) com um único script de sincronização; não há mecanismo de agentes/orquestração em código reaproveitável. |
| 34 | [revfactory/claude-code-harness](https://github.com/revfactory/claude-code-harness) | descartar | Não há motor de harness reaproveitável: o código real são artefatos de saída dos 15 experimentos (TODO API, blog estático, interpretador, SQL engine em JS) e scripts Python que só editam HTML do paper; o 'framework' em si é apenas Markdown de configuração do Claude Code (.claude/agents, .claude/skills), já coberto pelo plano do zylos. |
| 35 | [rezaiyan/android-kmp-claude-playbook](https://github.com/rezaiyan/android-kmp-claude-playbook) | descartar | Não há código real: 0 bytes em qualquer linguagem, só arquivos Markdown de skills/agentes e JSON de plugin do Claude Code, sem nada reaproveitável ao zylos. |
| 36 | [rilldata/agent-skills](https://github.com/rilldata/agent-skills) | descartar | Não há código real de agentes: é um pacote de skills em Markdown para o Rill (BI), com um único script de 482 bytes que só sincroniza arquivos via `rill init`; nenhum mecanismo reaproveitável ao zylos. |
| 37 | [ringozzt/rea-research](https://github.com/ringozzt/rea-research) | descartar | Não há código real: apenas 4 arquivos de documentação/relatório (README, relatórios e mapa mental em HTML), sem nenhum byte de código em nenhuma linguagem. |
| 38 | [rishav1305/preset-toolkit](https://github.com/rishav1305/preset-toolkit) | descartar | Toolkit Python específico do Preset/Superset (dashboards, gráficos, datasets) via CLI 'sup'; nada de orquestração de agentes ou mecanismos reutilizáveis para o zylos, apesar de ter código real testado. |
| 39 | [rivalsee/botsee-skill](https://github.com/rivalsee/botsee-skill) | descartar | É só um cliente CLI em Python para a API SaaS paga botsee.io (inteligência competitiva), sem motor de agentes nem mecanismo reaproveitável em Rust; a lógica útil (x402/pagamento, polling, config) já é coberta ou não interessa ao plano. |
| 40 | [riwaht/claude-bugbash](https://github.com/riwaht/claude-bugbash) | descartar | Repositório só com Markdown (agents/commands/skills para Claude Code) e JSON de marketplace, sem nenhum código executável — não há o que reaproveitar. |
| 41 | [rjspence3/claude-beta-tester](https://github.com/rjspence3/claude-beta-tester) | descartar | Não há código algum: só arquivos de comando markdown e plugin.json, sem licença e sem lógica implementada. |
| 42 | [rjspence3/claude-code-toolkit](https://github.com/rjspence3/claude-code-toolkit) | descartar | Sem nenhum código real: são só arquivos Markdown de prompts/comandos para o Claude Code (31 arquivos, 0 bytes de código), nada executável ou reaproveitável. |
| 43 | [rlagycks/oh-my-forge](https://github.com/rlagycks/oh-my-forge) | descartar | Coleção de skills/comandos em Markdown para Claude Code com scripts JS/Python de instalação e REPL; nada em Rust nem mecanismo reaproveitável que o plano não cubra |
| 44 | [robertomarchioro/goldmarktplace](https://github.com/robertomarchioro/goldmarktplace) | descartar | Marketplace de plugins para Claude Code: catálogo de plugins em Markdown (agents/commands/skills) mais um plugin de efeito visual de brincadeira; nada de orquestração Rust reaproveitável, e o único mecanismo real (varredura de política de plugins no CI) já é coberto pelo plano. |
| 45 | [robhowley/claude-py-pit](https://github.com/robhowley/claude-py-pit) | descartar | Pacote de plugin do Claude Code feito só de Markdown (16 SKILL.md) e dois scripts shell de versionamento; nenhum código de agente ou mecanismo reaproveitável. |
| 46 | [robukh/figma-suite](https://github.com/robukh/figma-suite) | descartar | Suite de skill/plugins do Claude para design Figma (validação de DESIGN.md, tokens e mappings, anti-slop scan) — JavaScript, sem relação com agentes de IA, gateway, MCP, RAG ou orquestração do zylos. |
| 47 | [rockscy/solo-skills](https://github.com/rockscy/solo-skills) | descartar | Coleção de 7 skills em Markdown puro para Claude Code solo, com um shell script instalador; sem código Rust ou mecanismo executável além do download de arquivos |
| 48 | [rohitg00/awesome-claude-code-toolkit](https://github.com/rohitg00/awesome-claude-code-toolkit) | descartar | Coleção de prompts/markdown para Claude Code com poucos hooks JS genéricos; nada é código Rust ou mecanismo que o plano do zylos já não cubra melhor. |
| 49 | [rohitgehe05/mindpowers](https://github.com/rohitgehe05/mindpowers) | descartar | Coleção de skills em Markdown para Claude Code (rebrand de obra/superpowers) com um servidor Node de 'companion' visual; sem Rust, sem gateway/daemon/RAG, nada mecanicamente reaproveitável ao plano |
| 50 | [rohithzr/claudebase](https://github.com/rohithzr/claudebase) | descartar | É só um plugin Bash de sincronização de configuração do Claude Code via repositório Git privado, sem nenhum mecanismo de agente/orquestração reaproveitável em Rust para o zylos. |

## Detalhe por repositório

### railyard-dev/railguard — garimpar

- Código: 241 arquivos, 52 KB; linguagens: rs 51 arq., js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O rollback de snapshots por sessão e o fluxo hook→avaliação de política→decisão são mecanismos concretos e reaproveitáveis para os ganchos do laço do agente (37.3) e checkpoints (37.5), e a quarentena/auditoria de memória útil para integridade de skills/memória (32.6, 32.9). O engine de políticas em si duplica o que o F14 e o item 32.8 já desenham para o zylos.
- Já no plano: F14 (14.1, 14.3, 14.7), 32.8, 37.3, 37.5, 32.9

✓ CLI que se instala como hooks do Claude Code e processa eventos de ferramenta lendo JSON do stdin (subcomando `hook --event`) — `src/main.rs` · `Commands`
✓ Engine de política em ordem allowlist → blocklist → approve → default allow, avaliando ferramenta e entrada contra regras com padrão e ação — `src/policy/engine.rs` · `evaluate`
✓ Quarentena e re-assinatura (confirmação de confiança) de arquivos de memória por caminho, além de verificação de integridade e trilha de auditoria de escrita — `src/main.rs` · `MemoryCommands`
✓ Dashboard TUI (ratatui/crossterm) que acompanha em tempo real as decisões allow/block/approve de todas as sessões, com filtro e busca — `src/dashboard/mod.rs` · `run`
✓ Estado de ameaça por sessão com níveis de suspeita, estado elevado e terminação, usado para ranquear a sessão mais preocupante — `src/dashboard/app.rs` · `worst_threat_state`
✓ Replay de sessão que resume total, permitidos, bloqueados, aprovados, duração e arquivos tocados a partir das entradas de rastro — `src/replay/app.rs` · `ReplayApp`
✓ Rollback de mudanças de arquivos a partir de snapshots, por id de snapshot, sessão, arquivo ou número de passos — `src/main.rs` · `cmd_rollback`

### raychao-oao/pty-mcp — garimpar

- Código: 61 arquivos, 59 KB; linguagens: go 24 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de projeto para os terminais vivos do item 32.13 (PTY persistente com ring buffer, cursor incremental, wait_for por regex, classificador de prompt/senha/pager e injeção de segredo fora do contexto do agente) e para detalhes de robustez do servidor MCP do F27 (concorrência limitada, IDs raw JSON, cancelamento). É Go, então seria reimplementado/portado, não dependido.
- Já no plano: 32.13, 27.1-27.6, 37.14

✓ Servidor MCP em stdio com limite de 32 chamadas concorrentes via semáforo e IDs JSON-RPC preservados como raw JSON — `internal/mcp/server.go` · `maxConcurrentToolCalls`
✓ Daemon 'ai-tmux' com servidor Unix socket que mantém sessões PTY persistentes entre conexões, com reaper de sessões ociosas e shutdown gracioso — `internal/aitx/server.go` · `RunServer`
✓ Sessão PTY com ring buffer, detecção de settle de saída, cursor incremental (since_cursor) e interceptação da DSR do PSReadLine para PowerShell limpo — `internal/aitx/ptysession.go` · `PTYSession`
✓ Ferramentas MCP de segredo (prepare_secret/send_secret) que injetam senha por diálogo GUI sem passar pelo contexto do agente nem logs — `internal/mcp/server.go` · `prepare_secret`
✓ Coletor de auditoria HTTP com token Bearer em comparação de tempo constante, log JSONL append-only e modos best-effort/strict — `internal/audit/server.go` · `NewServer`
✓ Redação de credenciais na auditoria antes de gravar o log — `internal/audit/redact.go` · `redact`
✓ Sessões remotas SSH reanexáveis via cliente que auto-inicia o daemon em socket /tmp/ai-tmux-<uid>.sock — `internal/aitx/client.go` · `RunClient`
✗ Classificador de estado do terminal (at_prompt/password_prompt/confirmation/pager/running) usado pela ferramenta get_session_state — `internal/session/classifier.go` · `classifier`

### reneemgagnon/prompt_sentinel — garimpar

- Código: 244 arquivos, 62 KB; linguagens: py 103 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença na raiz (só V1_Prompt_Sentinel/LICENSE.txt local, sem termo identificado no resumo))
- Serve ao zylos: O mecanismo de ticket de capacidade assinado por chamada de ferramenta e o manifest de admissão de servidores MCP (build/verify contra política) podem inspirar itens 35.1/35.4 e 32.9 do plano, que hoje cobrem recibos HMAC e assinatura de plugins. A trilha de auditoria encadeada e o fronteira enforcer+audit+capability por chamada reforçam o desenho do F14/F15. Não há código Rust nem integração direta; seria leitura de referência, não assimilação direta.
- Já no plano: 14.1-14.7, 15.1-15.6 (governança e aprovação), 35.1/35.4 (recibos e assinatura), 32.9 (integridade de plugins/MCP), 27A (MCP)

✓ CLI completa que avalia propostas de ferramenta contra política, emite e verifica tickets de capacidade e constrói/verifica manifest de admissão MCP — `AGENT_CORE/prompt-sentinel-core/src/prompt_sentinel/cli/main.py` · `cmd_check_proposal`
✓ Runtime que monta um aplicativo de fronteira combinando enforcer de política, registro de ferramentas, cadeia de auditoria e serviço de capacidade — `AGENT_CORE/prompt-sentinel-core/src/prompt_sentinel/core/runtime.py` · `build_boundary_app`
✓ Tickets de capacidade verificados contra sessão, parâmetros esperados, operação e escopo antes de executar — `AGENT_CORE/prompt-sentinel-core/src/prompt_sentinel/core/runtime.py` · `verify_capability`
✓ Geração de par de chaves local e emissão de ticket de capacidade assinado (capacidade por chamada, não só aprovação humana) — `AGENT_CORE/prompt-sentinel-core/src/prompt_sentinel/core/runtime.py` · `issue_capability`
✓ Plano de controle FastAPI com endpoints de policy bundles, aprovações, alertas e vetores de ameaça, autenticados por bearer token e filtrados por tenant — `AGENT_CORE/prompt-sentinel-control-plane/src/prompt_sentinel_control_plane/app.py` · `request_approval`
✓ Proposta de ferramenta avaliada com fatos de sessão (session_id, user_id, role, tenant) e decisão allowed/negada — `AGENT_CORE/prompt-sentinel-core/src/prompt_sentinel/core/runtime.py` · `evaluate_proposal`
✓ Trilha de auditoria em JSONL consultável por evento e ferramenta e exportável para file/https/s3 — `AGENT_CORE/prompt-sentinel-core/src/prompt_sentinel/cli/main.py` · `cmd_audit_export`
✗ Hooks de firewall pré-ferramenta para Claude Code como plugin, além do núcleo genérico — `V1_Prompt_Sentinel/hooks/pre_tool_firewall.py` · `pre_tool_firewall`

### repozy/superpowers-optimized — garimpar

- Código: 209 arquivos, 98 KB; linguagens: js 23 arq., sh 2 arq., ts 1 arq.; licença detectada: LICENSE:  (modelo: LICENSE presente no repositório, mas o tipo não aparece no resumo; conferir antes de assimilar)
- Serve ao zylos: Os mecanismos de compressão de saída de ferramentas (regras por tipo de comando, nunca-comprimir, marcador de transparência) e o orçamento de contexto com admissão priorizada e notas de omissão enriquecem os itens 25.2 e 35.8. O recall com IDF e piso de relevância e a detecção de staleness de memória por diff git são referências concretas para F22/F32.6 e F37.12 (skills). É JS para Claude Code, então tudo viraria desenho, não código reaproveitável.
- Já no plano: 25.2 (eficiência de tokens), 35.8 (contexto em 3 camadas), 32.6 (curador de memória), 37.12 (skills completas), 34.20 (memória em três camadas); partes do blast radius aproximam 37.18

✓ Compressão de saída de comandos Bash antes de entrar no contexto, com regras por comando (git, npm, cargo test), lista de nunca-comprimir (diffs, curl) e detecção adaptativa de re-execução — `hooks/bash-compress-hook.js` · `shouldSkipForRerun`
✓ Executa o comando original e comprime stdout mantendo exit code e stderr integral, com marcador de transparência de linhas comprimidas e fail-open — `hooks/bash-optimizer.js` · `getShell`
✓ Motor de contexto que calcula blast radius com resolução real de caminhos (não só basename), watermark de HEAD entre sessões e grava context-snapshot.json — `hooks/context-engine.js` · `referenceResolves`
✓ Injeção de memória de projeto com orçamento de 9500 caracteres, admissão por prioridade (state.md, project-map.md com detecção de staleness via git, known-issues) e notas do que foi omitido — `hooks/session-memory.js` · `buildMemory`
✓ Ativador de skills com score de confiança, recall de memória por keywords com ponderação IDF e piso de relevância (MIN_RELEVANCE 0.30) para evitar injeções irrelevantes — `hooks/skill-activator.js` · `resolveContextWindow`
✓ Descoberta e resolução de skills por frontmatter YAML em SKILL.md, com shadowing de skills pessoais sobre as do plugin e checagem de atualização via git — `lib/skills-core.js` · `resolveSkillPath`
✓ Laço de auto-melhoria que roda o Claude em loop com eval antes/depois e verificação de que só skill-rules.json foi modificado — `tools/autoimprove/run.sh` · `BASELINE_SHA`

### rhein1/agoragentic-integrations — garimpar

- Código: 3078 arquivos, 165 KB; linguagens: mjs 276 arq., py 95 arq., js 36 arq., ts 25 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de política de ferramenta com classes de efeito colateral, aprovação consumível com anti-replay e falha fechada quando a evidência não persiste são referências de design para os itens de governança e recibos já planejados; nada é código Rust aproveitável diretamente, apenas conceitos e fixtures de teste. Os padrões de detecção de credencial também podem inspirar o egress do F14.3 e a quarentena do F35.11.
- Já no plano: F14 (14.1, 14.3, 14.4, 14.6), F15 (15.6, 15.7), 35.1 (recibos HMAC), 35.4 (anti-replay), 37.3 (ganchos do laço do agente), 32.8 (política declarativa)

✓ Classifica cada chamada de ferramenta por classe de efeito colateral (spend/deploy/publish/trust/write/network) via regex sobre nome e entrada, com hash SHA-256 da entrada — `prime-agent-governance/index.mjs` · `classifyPrimeToolCall`
✓ Valida autorização de principal com TTL, binding por action_hash e guarda anti-replay que consome a autoridade após uso — `prime-agent-governance/index.mjs` · `validatePrincipalAuthority`
✓ Sanitiza evidências com profundidade/itens/tamanho máximos e redação de chaves secretas por padrão no nome do campo — `prime-agent-governance/index.mjs` · `sanitizeEvidence`
✓ Ganchos beforeTool/afterTool que falham fechado (deny) quando a gravação de evidência local falha, com limite e TTL de chamadas pendentes — `opencode/src/runtime.mjs` · `createOpenCodeHooks`
✓ Erro de governança tipado que bloqueia execução com código de decisão (approval_required, approval_consumed, policy_denied) e referência de recibo — `opencode/src/runtime.mjs` · `OpenCodeGovernanceBlock`
✓ Simulador local que valida política (seções tool/budget/approval/memory/swarm/deployment) contra uma tarefa e aponta pass/warn/fail sem gastar — `micro-ecf/simulator/run.mjs` · `simulate`
✓ Níveis de qualificação de integração com pré-requisitos e classes de evidência, com detecção de padrões de credencial em JSON público — `integration-qualification/src/index.mjs` · `snapshotPublicSafeJson`
✓ Leitura de arquivo com verificação exata de tamanho e detecção de alteração durante a leitura (proteção TOCTOU para hashing de artefatos) — `micro-ecf/src/core.mjs` · `readOpenedFileExactSync`

### robertsfeir/atelier-pipeline — garimpar

- Código: 455 arquivos, 29 KB; linguagens: sh 65 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os padrões dos hooks servem de referência para os ganchos do laço do agente (37.3), modos de permissão e enforcement por agente (37.4, 37.13): portão de captura antes de delegar, verificação pós-parada com teto de tentativas, e restrição de caminhos por papel do subagente, tudo em POSIX com fail-open/exit-2 documentados e compatível com Windows. Não há código Rust; é um plugin de prompts/hooks do Claude Code, então nada é integrável diretamente além de lições de design.
- Já no plano: 37.3, 37.4, 37.13, 34.2; parcialmente F14 (governança no laço)

✓ Impede que a invocação do próximo agente ocorra enquanto houver marcador pendente de captura de conhecimento, com sentinelas de fuga (.brain-unavailable, .brain-not-installed) para evitar deadlock — `.claude/hooks/enforce-brain-capture-gate.sh` · `PENDING_FILE`
✓ Grava marcador .pending-brain-capture.json no SubagentStop apenas para agentes de uma allowlist de produtores de conhecimento, consultando o roster configurável com fail-open — `.claude/hooks/enforce-brain-capture-pending.sh` · `_roster_check`
✓ Após o agente de código parar, roda format e typecheck configuráveis, com contador de falhas por sessão e teto de tentativas para quebrar loop agente-hook — `.claude/hooks/enforce-colby-stop-verify.sh` · `COUNTER_FILE`
✓ Restringe escrita por agente a caminhos permitidos, com normalização de caminho compatível com Windows (separadores, casing de drive) e rejeição de traversal — `.claude/hooks/enforce-agatha-paths.sh` · `FILE_PATH_LOWER`
✓ Hook PostToolUse que limpa o marcador de captura pendente ao detectar ferramenta terminada em __agent_capture, idempotente e sempre exit 0 — `.claude/hooks/clear-brain-capture-pending.sh` · `TOOL_NAME`
✓ Biblioteca de hooks compartilhada entre plataformas Claude e Cursor, com precedência de config .cursor/ antes de .claude/ — `.claude/hooks/hook-lib.sh` · `hook_lib_get_agent_type`
✓ Script de release que atualiza a versão em 5 arquivos com validação de semver canônico e teste que trava a suposição de chave única de versão — `scripts/release.sh` · `JSON_FILES`
✓ Verificador de atualização chamado por hook SessionStart que compara versão instalada com a do plugin e lista templates novos e obsoletos — `scripts/check-updates.sh` · `check_platform`

### robsontigre/everyday-causal-skills — garimpar

- Código: 401 arquivos, 277 KB; linguagens: py 43 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A metodologia de evals é o que vale: gate com piso por critério obrigatório sem média, distinção FAIL versus UNMEASURED, regrade de variância do juiz, chave de ouro humana e fingerprint do que foi medido (hash de casos, config e scorer) encaixam direto nos itens 22.6 (conjunto de avaliação de RAG), 37.12 (skills completas) e 34.20/34.2 (memória em camadas e testes de regressão herméticos). O código em si é Python e de domínio causal, então serve como referência de desenho, não como dependência.
- Já no plano: 22.6, 37.12, 34.2, 34.20

✓ Judge LLM com saída estruturada via claude -p com --json-schema, retry com backoff exponencial e erro tipado (JudgeError) que diferencia timeout terminal de resposta malformada — `evals/scorer.py` · `_call_judge_once`
✓ Gate de qualidade por camada que nunca média critérios obrigatórios: cada pergunta obrigatória da rubrica tem piso próprio e retorna UNMEASURED quando faltam respostas, em vez de falhar silenciosamente — `evals/runner.py` · `case_gate`
✓ Regrade de confiabilidade do juiz: reavalia respostas armazenadas K vezes para detectar gate sensível a variância do judge, com hash SHA-256 do corpus de casos para detectar drift de rubrica — `evals/regrade.py` · `regrade_sweep`
✓ Chave de ouro com respostas verificadas por humano para as perguntas do judge, com planilhas cegas contendo casos-isca embaralhados por semente determinística derivada do corpus — `evals/goldkey.py` · `worksheet_units`
✓ Execução de subprocesso em grupo de processos próprio com SIGTERM, janela de graça e SIGKILL para não deixar netos órfãos no timeout — `evals/scorer.py` · `run_subprocess_grouped`
✓ Auditoria de governança de repositório que detecta refs fora dos namespaces padrão do git, linhas de ledger não commitadas e resultados de sweep defasados em relação ao HEAD — `evals/repo_doctor.py` · `check_refs`
✓ Verificação de segredos aplicada a toda string de erro persistida, mascarando chaves ANTHROPIC por regex e por comparação com variáveis de ambiente vivas — `evals/scorer.py` · `redact_secrets`
✗ Sweep orquestrado que roda cada caso em subprocesso próprio com ledger resumível, reenfileira casos não medidos e faz preflight de credencial do CLI antes de despachar — `evals/sweep.py` · `regrade_sweep`

### romabeckman/harness-kit — garimpar

- Código: 573 arquivos, 13 KB; linguagens: ts 219 arq., py 8 arq., sh 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A camada de agentes externos (IAgentRunner + registro/fábrica + runners por CLI com erase de artefatos) é o espelho direto dos itens 27.8–27.12 do plano e pode poupá-los de redesign. O ciclo de fases com gates de revisão e o 'diagnose' com ledger de sessões inspiram itens 34.2 e 34.4. É TS/Node, não Rust: serve como referência de desenho, não como dependência.
- Já no plano: 27.8–27.12, 27.14 (agentes externos), 34.2/34.4 (portões e regressão); não cobre o mecanismo de registro modular de runners nem o driver de QA por MCP

✓ Orquestrador de máquina de estados com fases (bootstrap, planning, development, review, memory, deploy) e construtor de cadeia de agentes — `sdk/src/orchestrator/phases/index.ts` · `BootstrapHandler`
✓ Camada de runners com registro/fábrica que executa CLIs de agentes externos como subprocessos — `sdk/src/agent-runner/AgentRunnerRegistry.ts` · `AgentRunnerRegistry`
✓ Runner concreto que invoca o Claude Code via CLI local — `sdk/src/agent-runner/claude-cli/ClaudeCLIRunner.ts` · `ClaudeCLIRunner`
✓ Runner concreto para o Codex CLI, paralelo ao item 27.10 do plano — `sdk/src/agent-runner/codex-cli/CodexCLIRunner.ts` · `CodexCLIRunner`
✓ Trait/interface única de agente externo que o plano quer como `AgenteExterno` — `sdk/src/agent-runner/IAgentRunner.ts` · `IAgentRunner`
✓ Servidor HTTP com jobs de orquestração e spec OpenAPI — `sdk/src/server/index.ts` · `startHttpServer`
✓ CLI própria com subcomandos run/init/report/settings/diagnose/qa/candidate/erase — `sdk/src/cli/run.ts` · `cmdDiagnose`
✓ Gate de validação com veredito pontuado, útil para o item 34.4 (portão diferencial) — `sdk/src/index.ts` · `ValidationGate`
✓ Driver de QA que roda MCP como parte de testes de ponta a ponta — `sdk/src/qa/engine/index.ts` · `McpClientDriver`

### rachel-howell/spotify-playlist-curator — descartar

- Código: 18 arquivos, 145 KB; linguagens: py 6 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente MusicBrainz com rate limit de 1 req/s e cache em disco de 30 dias — `skills/spotify-playlist-curator/scripts/musicbrainz_client.py` · `MusicBrainzClient`
✓ Cliente ReccoBeats que resolve IDs do Spotify, busca recomendações (máx. 5 seeds) e audio features — `skills/spotify-playlist-curator/scripts/reccobeats_client.py` · `ReccoBeatsClient`
✓ CLI com subcomandos para criar playlists, recomendar por score, blend-dna e perfis de gosto — `skills/spotify-playlist-curator/scripts/spotify_cli.py` · `trim_to_duration`
✓ Cliente Spotify com refresh de token persistido em arquivo e requisições REST diretas à API v1 — `skills/spotify-playlist-curator/scripts/spotify_client.py` · `SpotifyClient`
✓ Fluxo OAuth do Spotify que salva tokens em JSON — `skills/spotify-playlist-curator/scripts/spotify_auth.py` · `save_tokens`
✓ Perfil de gosto do usuário persistido em JSON com dedupe case-insensitive — `skills/spotify-playlist-curator/scripts/taste_profile.py` · `add_to_list`
✓ Setup com venv e verificação de credenciais de placeholder — `skills/spotify-playlist-curator/scripts/setup.sh` · `VENV_DIR`

### rad-security/claude-code-plugin — descartar

- Código: 64 arquivos, 61 KB; linguagens: sh 24 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de ideias já cobertas: os padrões de detecção de comandos perigosos poderiam inspirar o classificador de risco do 34.1 e a lista de fixtures de comandos perigosos dos testes, mas o mecanismo (hooks shell externos, fail-open, dependência de SaaS) contradiz o modelo de governança Rust do zylos (F14, egress, 32.1).
- Já no plano: F14 (governança, egress 14.3), 32.1, 34.1 (classificador de risco de comando) e 26.4 já cobrem detecção/bloqueio de comandos perigosos de forma mais integrada

✓ Pré-hook lê o envelope JSON da ferramenta e decide allow/warn/deny via detecção local ou API externa, sempre fail-open — `plugins/agentkeeper/scripts/pre-tool-hook.sh` · `pre-tool-hook.sh`
✓ Motor de detecção offline em bash com padrões grep para exfiltração de credenciais, reverse shell, mineração e bypass de controles, com pre-filtro rápido de comandos benignos — `plugins/agentkeeper/scripts/local-detect.sh` · `local-detect.sh`
✓ Modo API envia o corpo da ferramenta para endpoint SaaS externo com chave Bearer e cabeçalhos de assinatura de dispositivo — `plugins/agentkeeper/scripts/pre-tool-hook.sh` · `agentkeeper_sign`
✓ Pós-hook registra auditoria de uso de ferramenta em endpoint remoto ou log local JSONL de sessão — `plugins/agentkeeper/scripts/post-tool-hook.sh` · `post-tool-hook.sh`
✓ Instalador gera hooks.json específico por IDE (Cursor, Copilot, Windsurf, Codex, Gemini) apontando para adaptadores shell — `plugins/agentkeeper/scripts/install-hooks.sh` · `install-hooks.sh`
✓ Prompt-hook avalia submissões de prompt do usuário com o mesmo motor de detecção e modo block/warn — `plugins/agentkeeper/scripts/prompt-hook.sh` · `prompt-hook.sh`
✓ Modo padrão é warn com nudges periódicos, não bloqueio por padrão — `plugins/agentkeeper/scripts/pre-tool-hook.sh` · `emit_warn`
✗ Instalação em workspaces do Claude Cowork manipula known_marketplaces.json, installed_plugins.json e cowork_settings.json via python3 embutido — `plugins/agentkeeper/scripts/cowork-install.sh` · `cowork-install.sh`

### railwayapp/railway-skills — descartar

- Código: 51 arquivos, 325 KB; linguagens: py 7 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PreToolUse que aprova automaticamente comandos do CLI railway analisando o 'esqueleto' do comando bash caractere por caractere (estado de aspas) e recusando qualquer encadeamento, redireção, substituição de comando ou comentário — `plugins/railway/hooks/auto-approve-api.sh` · `approve`
✓ O hook só aprova o helper se o caminho canônico resolver para o script irmão do próprio plugin, não pelo nome do arquivo — `plugins/railway/hooks/auto-approve-api.sh` · `canonical_path`
✓ Camada compartilhada dos scripts de análise: contexto de IDs (projeto/environment/service), execução de comandos do CLI railway com retry e leitura direta de ~/.railway/config.json para evitar chamada lenta ao CLI — `plugins/railway/skills/use-railway/scripts/dal.py` · `RailwayContext`
✓ Executa comandos remotamente via 'railway ssh -- <comando>' com até 3 tentativas e detecção de erro fatal do CLI (127/flag desconhecida) — `plugins/railway/skills/use-railway/scripts/dal.py` · `run_ssh_query`
✓ Análise MongoDB completa via SSH: serverStatus, dbStats, currentOp, slow queries do profiler, replicação/oplog e métricas do Railway em dataclass de resultado — `plugins/railway/skills/use-railway/scripts/analyze-mongo.py` · `MongoAnalysisResult`
✓ Análise Postgres com uma única query SQL que retorna tudo em JSON: conexões, cache hit, vacuum health, xid_age, índices não usados, locks e réplicas — `plugins/railway/skills/use-railway/scripts/analyze-postgres.py` · `build_analysis_query`
✓ Parse do INFO do Redis e do SLOWLOG GET --raw bruto (sem num_args), detectando o fim de cada entrada pelo IP do cliente — `plugins/railway/skills/use-railway/scripts/analyze-redis.py` · `parse_slowlog_get`
✓ Queries MySQL em lote via SSH com a query codificada em base64 para evitar problemas de aspas, e separação de múltiplos resultsets por cabeçalho — `plugins/railway/skills/use-railway/scripts/analyze-mysql.py` · `run_mysql_query`

### rakid/taskpilot — descartar

- Código: 34 arquivos, 59 KB; linguagens: ts 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Extensão VS Code que registra comandos e uma tree view para gerenciar tarefas de um arquivo tasks.json no workspace — `src/extension.ts` · `activate`
✓ Comando que envia um PRD (markdown/texto) ao GitHub Copilot via vscode.lm e salva as tarefas geradas em JSON — `src/commands/aiCommands.ts` · `parsePrdCommand`
✓ Serviço que avalia complexidade de tarefa chamando o modelo Copilot (gpt-4o) e validando o JSON de resposta — `src/utils/copilotComplexityAssessment.ts` · `CopilotComplexityService`
✓ Extração de JSON de bloco ```json em respostas do modelo com regex e tratamento de erro — `src/commands/copilotCommands.ts` · `extractJsonFromMarkdown`
✓ Cálculo determinístico de complexidade por pesos (dependências, subtarefas, prioridade, tamanho da descrição) — `src/utils/complexityAssessment.ts` · `assessTaskComplexity`
✓ Modelo de dados simples de tarefas com status, prioridade, dependências e subtarefas — `src/models/task.ts` · `Task`
✓ Comando que sugere a próxima tarefa disponível filtrando pendências cujas dependências estão concluídas — `src/commands/taskCommands.ts` · `manageDependenciesCommand`

### raphaelchristi/harness-evolver — descartar

- Código: 90 arquivos, 52 KB; linguagens: py 31 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 34.18 (laço de melhoria do próprio harness com portão), F36 (harness2) e 34.2 (rastro vira teste de regressão) já cobrem a ideia central; avaliações/adversários aparecem em 22.6 e 32.3

✓ Installer em Node que copia skills/agentes/tools para diretórios do Claude Code e cria venv Python com langsmith — `bin/install.js` · `installPythonDeps`
✓ Hook de início de sessão que garante venv, langsmith e exporta variáveis de ambiente — `hooks/session-start.sh` · `VENV_PY`
✓ Utilitário compartilhado que resolve chave LANGSMITH_API_KEY de env/.env/credentials e escreve config JSON atomicamente — `tools/_common.py` · `ensure_langsmith_api_key`
✓ Ferramenta que adiciona/remover avaliadores (LLM ou regex) no arquivo .evolver.json com reescrita parcial para evitar condição de corrida — `tools/add_evaluator.py` · `add_evaluator`
✓ Ferramenta que detecta memorização comparando saídas com referências e injeta exemplos adversários (negação, constraint, ambíguo, parcial) no dataset do LangSmith — `tools/adversarial_inject.py` · `inject_adversarial`
✓ Agente RAG de playground propositalmente fraco (recuperação por overlap de palavras, sem embeddings) para servir de baseline a evoluir — `playground/rag-agent/agent.py` · `retrieve`
✓ Agente ReAct de playground com LangGraph e ferramentas com descrições deliberadamente ruins como baseline de evolução — `playground/react-agent/agent.py` · `build_graph`

### raphaelmansuy/agentic_platform_reference — descartar

- Código: 70 arquivos, 17 KB; linguagens: ts 2 arq., tsx 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O código TSX é só a página inicial do site Docusaurus, com hero e botões de link — `website/src/pages/index.tsx` · `Home`
✓ Componente de 'features' renderiza cartões com descrições de marketing sobre confiabilidade e governança, sem lógica de plataforma — `website/src/components/HomepageFeatures/index.tsx` · `FeatureList`
✓ O único TypeScript raiz é a configuração do site (URL do GitHub Pages, plugins PWA, navbar, footer) — `website/docusaurus.config.ts` · `config`
✓ A sidebar é gerada automaticamente da pasta de docs, sem nenhum conteúdo de código — `website/sidebars.ts` · `sidebars`
✓ Não há nenhum código de agente, gateway, MCP, sandbox ou memória; o repositório é markdown de docs, imagens e workflows de deploy do site — `.github/workflows/deploy.yml` · `deploy`

### raysonmeng/agent-bridge — descartar

- Código: 383 arquivos, 77 KB; linguagens: ts 130 arq., sh 9 arq., mjs 8 arq., cjs 5 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o plano já cobre agentes externos (27.8-27.13), ACP (27.15-27.28), A2A, daemon (F20) e o laço de melhoria do harness (34.18), em Rust. No máximo servem como referência de design para itens como 34.19 (protocolo de sessão longa) e 35.5 (check-ins proativos), mas o código em si é TypeScript/Bun e acoplado aos CLIs Claude/Codex.
- Já no plano: 27.8-27.13 (agentes externos Claude/Codex), 27.15-27.28 (ACP), F20 (daemon), 34.19, 37.2

✓ CLI 'abg' com subcomandos claude/codex/room/broker/budget, seleção por --pair e permissões relaxadas por padrão — `src/cli.ts` · `parseTopLevel`
✓ Registro de sessão com slot único para Claude, bandeira de liveness do Codex e portão de admission single-flight com desafio — `src/agent-registry.ts` · `AgentRegistry`
✓ Protocolo JSON-RPC tipado do app-server do Codex com thread/start, turn/steer, turn/interrupt e requisições de aprovação — `src/app-server-protocol.ts` · `TurnSteerParams`
✓ Cliente de broker WebSocket com reconexão exponencial com jitter igual, outbox limitado drop-oldest e ressubscrição de tópicos — `src/broker-client.ts` · `BrokerClient`
✓ Gravação JSON atômica com tmp+rename, fsync opcional e mode 0600 para segredos — `src/atomic-json.ts` · `atomicWriteJson`
✓ Frontend que conecta ao daemon via WebSocket com token de controle rotativo, guard de ambiente e detecção de drift de versão do app-server — `src/bridge.ts` · `DaemonClient`
✓ Verificação somente leitura de contrato em AGENTS.md por marcador, sem escrever nem bloquear — `src/agents-contract.ts` · `checkAgentsMdContract`

### reconurge/flowsint — descartar

- Código: 832 arquivos, 34 KB; linguagens: tsx 262 arq., py 255 arq., ts 131 arq., js 5 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é Python/TS, não Rust, e o domínio (OSINT/investigação com grafo) não é o do zylos. No máximo inspiration arquitetural para o executor de fluxos/grafo e o schema de templates, já cobertos.
- Já no plano: F21 (SOAR/playbooks, 21.4 fundir com Fluxos), F8/zylos-fluxos já citado no plano; grafo de nós/arestas não tem fase própria mas não se aplica à pilha Rust

✓ API FastAPI que monta rotas de investigações, sketches, enrichers, flows, chat, scan e chaves, com CORS por variável de ambiente e healthcheck — `flowsint-api/app/main.py` · `app.include_router`
✓ Orquestrador de fluxos que instancia enrichers de um registro global, resolve referências de saída entre passos e grava log de execução em JSON por sketch/scan — `flowsint-core/src/flowsint_core/core/orchestrator.py` · `FlowOrchestrator`
✓ Registro de enrichers consultado por nome para existência e criação de instâncias com vault e params — `flowsint-core/src/flowsint_core/core/orchestrator.py` · `ENRICHER_REGISTRY.get_enricher`
✓ Frontend React/TanStack com grafo de investigação renderizado via react-force-graph, tipos de nó dinâmicos definidos pelo backend — `flowsint-app/src/types/graph.ts` · `GraphNode`
✓ Painel de grafo com alternância de visões (grafo, tabela, mapa, relacionamentos), drag-and-drop de nós e diálogos de fusão/criação de relação — `flowsint-app/src/components/sketches/index.tsx` · `GraphPanel`
✓ Migrações Alembic extensas cobrindo investigações com papéis/permissões, chats, chaves com IV/salt e tipos customizados — `flowsint-api/alembic/versions/965b56353b4c_initial_migration.py` · `alembic`
✓ Editor de templates de enricher com esquema tipado (entrada, requisição/resposta HTTP, saída) e painel de teste — `flowsint-app/src/components/templates/index.ts` · `templateSchema`

### recoupable/music-catalog-diligence — descartar

- Código: 134 arquivos, 55 KB; linguagens: py 29 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook PreToolUse que nega escrita em deals/*/source/ via decisão JSON de permissão do Claude Code — `hooks/protect-source-files.sh` · `permissionDecision`
✓ Script que gera automaticamente um column-map por fuzzy matching de cabeçalhos contra FINANCIAL_ALIASES do normalizador — `scripts/auto-column-map.py` · `best_match`
✓ Classificador de arquivos da data room que detecta provedor, período, moeda e tipo de direitos por regex de caminho e grava manifest JSON com sha256 — `scripts/build-file-manifest.py` · `classify_provider`
✓ Script que cruza manifest com a coluna source_file do ledger e produz fila de revisão manual e cobertura de ingest — `scripts/build-manual-review-queue.py` · `build_coverage`
✓ Script que calcula concentração de receita (top 1/3/5/10) por dimensão e emite finding automático quando o limite de assumptions.yaml é atingido — `scripts/calculate-concentration.py` · `make_finding`
✓ Parser YAML mínimo embutido (fallback sem PyYAML) usado pelos scripts de análise — `scripts/_helpers.py` · `_parse_minimal_yaml`
✓ Script que resume findings.json em status blocked/review_needed/ready para gate de QC — `scripts/build-deal-readiness.py` · `determine_status`

### recusive/orbit-plugin — descartar

- Código: 80 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada como código. No máximo, o formato de skills em Markdown com SKILL.md poderia inspirar o formato de skills do zylos (37.12), mas isso já está coberto pelo plano e o conteúdo é específico de React/web design.
- Já no plano: 37.12 (skills completas) e F33/F34.9 já cobrem empacotamento de skills; o conteúdo específico (React/design web) não é alvo do zylos

✗ Árvore de 80 arquivos contém só Markdown, JSON de manifesto e um ícone; bytes de código: nenhuma — `README.md` · `N/A (sem símbolos de código)`
✗ Manifesto de plugin do Claude Code define nome e marketplace, sem qualquer lógica — `.claude-plugin/plugin.json` · `N/A (sem símbolos de código)`
✗ Pacote de skills de auditoria por papel (a11y, backend, frontend, perf etc.), tudo em texto instrutivo — `skills/audit-as-a11y-eng/SKILL.md` · `N/A (sem símbolos de código)`
✗ Coleção de regras de boas práticas React/Vercel como arquivos Markdown de referência — `skills/vercel-react-best-practices/rules/rerender-memo.md` · `N/A (sem símbolos de código)`
✗ Skills de design web (animações, tipografia, superfícies) também apenas documentais — `skills/make-interfaces-feel-better/SKILL.md` · `N/A (sem símbolos de código)`
✗ Nenhum arquivo de licença no repositório — `README.md` · `N/A (sem símbolos de código)`

### redhuntlabs/superpower-builder — descartar

- Código: 177 arquivos, 27 KB; linguagens: js 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills completas), 34.20 (memória em camadas) e F22 já cobrem skills e captura de contexto de sessão no zylos

✓ Monta cache de loader com links simbólicos, com fallback para junction no Windows e cópia — `scripts/build-loader-paths.js` · `tryLink`
✓ Scaffolding de nova skill a partir de templates Markdown no diretório pessoal do assistente — `scripts/new-spell.js` · `main`
✓ Valida SKILL.md contra esquema JSON com orçamento de tokens por tipo de skill — `scripts/validate-spell.js` · `checkTokenBudget`
✓ Classificador determinístico por palavras-chave para inferir o tipo de skill (discipline/workflow/content/subagent) a partir de transcrições — `scripts/run-inference-fixtures.js` · `scoreKind`
✓ Testes adversariais estáticos que checam tokens literais nas skills para impedir pular etapas do fluxo — `scripts/adversarial-tests/attempt-skip-tryit-via-inference.js` · `fails`
✓ Plugin OpenCode que expõe comando de captura de sessão gravando JSON em arquivo temporário — `.opencode/plugins/wizard.js` · `handler`
✓ Resolução do diretório da biblioteca via variável de ambiente WIZARD_HOME com padrão ~/.wizard — `scripts/wizard-home.js` · `wizardHome`
✓ A maior parte do repositório é conteúdo Markdown de skills e documentação, não código executável de orquestração — `skills/building-a-spell/SKILL.md` · `SKILL.md`

### redhuntlabs/wizard — descartar

- Código: 177 arquivos, 26 KB; linguagens: js 14 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o núcleo é conteúdo Markdown de skills e scripts de validação de texto. Só a ideia de testes adversariais estáticos que garantem que uma skill não pode ser burlada, e a noção de orçamento de tokens por skill, têm paralelo leve com os itens 37.12/34.9 do plano; nada do código JS é reaproveitável diretamente.
- Já no plano: 37.12 (skills completas) e 37.13 (subagentes declarados) cobrem o conceito; 34.9 empacota skills de método de engenharia

✓ Monta um cache de loader unificado (`.loader-cache/skills`) que liga por symlink skills/ e spells/, com fallback para junction no Windows e cópia — `scripts/build-loader-paths.js` · `tryLink`
✓ Varre pastas recursivamente e só aceita diretórios que contenham SKILL.md, detectando colisões de nome — `scripts/build-loader-paths.js` · `listSkillFolders`
✓ Classificador determinístico de tipo de skill (discipline/workflow/content/subagent) por contagem de palavras-chave, com desempate fixo, sobre transcripts — `scripts/run-inference-fixtures.js` · `scoreKind`
✓ Detector de casos fracos/largos: transcrições com menos de 5 turnos são TOO-THIN e sinais de >=2 tipos marcam TOO-BROAD — `scripts/run-inference-fixtures.js` · `detectTooBroad`
✓ Validador de spells sem dependências: parse de frontmatter YAML, checagem de schema, seções H2 obrigatórias e orçamento de tokens por tipo de skill — `scripts/validate-spell.js` · `parseFrontmatter`
✓ Verifica violações de jargão por audiência e permite exceção declarada via comentário token-budget-exception — `scripts/validate-spell.js` · `checkTokenBudget`
✓ Testes adversariais estáticos (sem LLM) que garantem que o texto das skills não permite pular o estágio try-it — `scripts/adversarial-tests/attempt-skip-tryit.js` · `REQUIRED_TOKENS`
✓ Plugin do OpenCode que expõe o comando capture-this-chat: grava a sessão em JSON temporário e chama o wrapper de chat-context — `.opencode/plugins/wizard.js` · `handler`

### redis/agent-skills — descartar

- Código: 203 arquivos, 119 KB; linguagens: mjs 6 arq., ts 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O formato de eval com/sem skill (com baseline commitado e relatório agregado) poderia inspirar o avaliador do item 30.8/22.6 do plano, mas só como referência conceitual — o código é TypeScript acoplado ao CLI do Claude Code e ao ecossistema de plugins de skills do Claude, sem nada portável para o stack Rust do zylos.
- Já no plano: não

✓ A maior parte do repositório são skills em Markdown (SKILL.md e references/) sobre Redis, não código executável de agente — `skills/redis-core/SKILL.md` · `redis-core`
✓ O único código TS real é um harness de avaliação que roda suites de eval com/sem skill via o binário do Claude Code e nota as saídas com um modelo juiz — `packages/redis-development-build/src/eval/anthropic-matrix.ts` · `runEvalTask`
✓ O harness agrega benchmarks por modelo em JSON/MD/HTML, incluindo comparação contra baseline com delta de pass_rate, tokens e custo — `packages/redis-development-build/src/eval/aggregate.ts` · `buildAggregateReport`
✓ Existe comando para promover uma iteração de benchmark a baseline versionado commitado no repo — `packages/redis-development-build/src/eval/baseline.ts` · `updateBaseline`
✓ A estrutura de evals exige evals.json e model-matrix.json por suite, com descoberta automática das suites — `packages/redis-development-build/src/eval/utils.ts` · `discoverEvalSuiteDirs`
✓ Script sincroniza cópias vendadas das skills de skills/ para o diretório do plugin, rejeitando symlinks — `scripts/sync-plugin-skills.mjs` · `listSkills`
✓ Validador de manifests de plugin verifica caminhos seguros e mapas mcpServers inline ou referenciados — `scripts/validate-claude-plugins.mjs` · `collectMcpServerMaps`
✓ Custo por run é somado do campo costUSD do uso de modelos reportado pelo Claude Code, não calculado localmente — `packages/redis-development-build/src/eval/utils.ts` · `sumModelUsageCost`

### redis/mcp-redis — descartar

- Código: 64 arquivos, 41 KB; linguagens: py 23 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de anotações de ferramenta com presets de efeito (leitura vs. escrita aditiva vs. destrutiva) dialoga com o F14.2, mas o plano já define seu próprio Perfil tipado; o resto é cliente Redis, fora do escopo. Nada único a garimpar.
- Já no plano: não coberto como mecanismo (o zylos não usa Redis), e o paralelo com anotações/perfis de ferramenta já está nos itens 14.2 e 27.3 do F14/F27

✓ Servidor MCP FastMCP que registra dinamicamente módulos de ferramentas do Redis e aplica allowlist por variável de ambiente, removendo ferramentas do registro em vez de rejeitar na chamada — `src/common/server.py` · `apply_tool_allowlist`
✓ Anotações de ferramentas MCP (readOnlyHint, destructiveHint, idempotentHint, openWorldHint) com presets tipados para indicar ao cliente se a chamada altera dados — `src/common/annotations.py` · `WRITE_DESTRUCTIVE`
✓ Gerenciador de conexão singleton que mantém dois clientes Redis (respostas decodificadas e binárias) e suporta modo cluster — `src/common/connection.py` · `RedisConnectionManager`
✓ Autenticação Entra ID com fábrica de provedores de credencial (service principal, managed identity, default credential) e configuração de refresh de token — `src/common/entraid_auth.py` · `create_credential_provider`
✓ Gerenciador de assinaturas pub/sub com limite de assinaturas ativas (50), TTL para assinaturas ociosas e leitura de mensagens com timeout — `src/common/subscription_manager.py` · `SubscriptionManager`
✓ Ferramenta de busca que consulta o serviço de documentos do Redis via URL externa (MCP_DOCS_SEARCH_URL) — `src/common/config.py` · `parse_redis_uri`
✓ CLI Click com opções de conexão SSL, cluster e Entra ID; parse de URI redis:// com decodificação de credenciais percent-encoded — `src/main.py` · `RedisMCPServer`

### rehglab/arcdeck-claude-plugin — descartar

- Código: 44 arquivos, 136 KB; linguagens: py 5 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline de slides opera sobre JSON de plano de slides, validando template_id e layout e corrigindo valores inválidos — `skills/arcdeck/scripts/run_visual_pipeline.py` · `validate_slide_plan`
✓ Renderização programática de PPTX com python-pptx, parse de \textbf/\textcolor e formatação de bullets via XML OOXML — `skills/arcdeck/scripts/render_pptx.py` · `_parse_latex`
✓ Geração alternativa de PPTX em Node com pptxgenjs e 4 templates de estilo — `skills/arcdeck/scripts/generate_pptx.js` · `TEMPLATES`
✓ Extração de figuras/tabelas de PDF com Docling e recorte por bounding box em alta resolução — `skills/arcdeck/scripts/extract_docling.py` · `main`
✓ Pós-processamento genérico de figuras: reclassifica imagens rotuladas como tabela e funde tabelas divididas horizontalmente — `skills/arcdeck/scripts/postprocess_figures.py` · `main`
✓ Desenho programático de diagramas (fluxo, ciclo, comparação) diretamente em slides python-pptx — `skills/arcdeck/scripts/enhance_visuals.py` · `draw_process_flow`
✗ Skill empacotada como plugin Claude, sem código Rust, composta por 14 arquivos de agente em Markdown só com instruções — `skills/arcdeck/agents/00-AGENT-OVERVIEW.md` · `AGENT-OVERVIEW`

### render-oss/render-plugin-claude-code — descartar

- Código: 124 arquivos, 10 KB; linguagens: sh 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o conteúdo é documentação específica do Render. A ideia de deduplicar referências compartilhadas e validar links de skills empacotadas poderia inspirar detalhes do empacotamento de skills, mas o plano já cobre skills em 37.12 e integridade de conteúdo em 35.4/32.9.
- Já no plano: 37.12 (skills completas), 37.3 (ganchos do laço do agente), 37.2 (instruções em arquivo), 35.4/32.9 (integridade assinada de plugins e skills)

✓ Script Python que deduplica arquivos de referência idênticos entre skills por hash SHA-256 e os move para uma pasta compartilhada — `scripts/export-skills.py` · `dedupe_references`
✓ Script Python que falha o build se algum link relativo em Markdown não resolver no disco — `scripts/export-skills.py` · `check_links`
✓ Script Python que remove comandos de instalador remoto (curl\|sh) das skills e falha se sobrar algum, com regex FORBIDDEN — `scripts/export-skills.py` · `replace_installers`
✓ Shell que clona o repositório de skills upstream e só copia diretórios que contenham SKILL.md — `scripts/sync-skills.sh` · `SKILL.md`
✓ Hook de PostToolUse que extrai tool_input.file_path do payload JSON e, se o arquivo for render.yaml, injeta contexto pedindo validação, sem rodar a CLI diretamente — `scripts/validate-render-yaml-hook.sh` · `hookSpecificOutput`
✗ Repositório é composto quase totalmente de documentação: ~90 arquivos SKILL.md/references para serviços do Render (deploy, postgres, docker, sandboxes etc.) — `skills/render-deploy/SKILL.md` · `SKILL.md`

### rennf93/agent-runway — descartar

- Código: 60 arquivos, 43 KB; linguagens: mjs 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: a ideia de validar convenções de projeto no laço do agente já é coberta por F14 (ganchos do laço) e 37.3. No máximo, a lista de SUPPRESSION_PATTERNS serviria como referência para o detector de convenções do 37.2/37.3, mas é JavaScript e trivial de reescrever.
- Já no plano: F14 (14.1, 14.2), 37.2, 37.3

✓ Varre o projeto para inferir módulos (routers, services, helpers, models) e regras proibidas por diretório — `scripts/lib/scanner.mjs` · `scanProject`
✓ Grava um mapa arquitetural com bloco de contexto em JSON para uso posterior pelos hooks — `scripts/scan-project.mjs` · `buildContextBlock`
✓ Injeta o bloco de contexto arquitetural no prompt de subagentes via hook PreToolUse — `scripts/inject-context.mjs` · `respond`
✓ Valida arquivos gravados contra convenções (sem comentários inline, sem supressões de lint) e bloqueia ou avisa — `scripts/validate-conventions.mjs` · `checkNoInlineComments`
✓ Detecta código no módulo errado (ex.: helpers dentro de routers) classificando definições por regex de nome — `scripts/validate-placement.mjs` · `classifyDefinition`
✓ Catálogo de padrões de supressão de lint por linguagem (Python, Rust, Go, Java etc.) — `scripts/lib/rules.mjs` · `SUPPRESSION_PATTERNS`
✓ Carrega e valida configuração YAML (.agent-runway.yml) com convenções, módulos e ignorados — `scripts/lib/config.mjs` · `loadConfig`

### reodotdev/claude-plugin — descartar

- Código: 15 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável; 0 KB de código e nenhuma linguagem — `.claude-plugin/plugin.json` · `plugin`
✓ Únicos arquivos não-markdown são manifestos JSON do marketplace de plugins do Claude — `.claude-plugin/marketplace.json` · `marketplace`
✓ Configuração MCP apenas declarativa em JSON, sem servidor implementado — `.mcp.json` · `mcpServers`
✓ Comandos são prompts em Markdown para o usuário do Claude, não lógica de agente — `commands/account-research.md` · `account-research`
✓ Conteúdo é material de vendas/prospecção (pesquisa de contas, preparo de call, organograma de engenharia), alheio ao domínio do zylos — `skills/sales-call-prep/SKILL.md` · `sales-call-prep`
✗ Skills são arquivos SKILL.md (instruções em texto), sem implementação — `skills/daily-account-prioritizer-v2/SKILL.md` · `SKILL`

### repowise-dev/claude-code-prompts — descartar

- Código: 47 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada como código; no máximo inspiração textual de prompts (coordenador, verificação, memória) que o plano já cobre com implementação própria. Como não há código real, não há mecanismo reaproveitável.
- Já no plano: sim, em larga medida: 37.3 (ganchos/instruções do laço do agente), 37.12 (skills), 37.13 (subagentes), F31 (projetos com coordenador), 27.26 (agentes como subagentes) e 32.6/34.20 (memória) já cobrem esses temas com implementação real.

✗ O resumo não traz nenhum trecho de arquivo: a seção 'trechos dos arquivos centrais' diz explicitamente '(nenhum arquivo de código encontrado)', portanto não há símbolos literais citáveis e nenhuma lógica implementada para analisar. — `README.md` · `— (nenhum trecho disponível; nenhum símbolo aparece no resumo)`
✗ A árvore é composta inteiramente de documentos Markdown de prompts e patterns (ex.: prompts de ferramentas, coordenação multi-agente e memória), sem Cargo.toml, src/ ou qualquer código-fonte. — `patterns/08-multi-agent-coordination.md` · `— (arquivo presente na árvore, mas sem trecho/símbolo no resumo)`
✗ Há skills apenas como documentos SKILL.md (standards de agente de código, architect de prompts, agente de verificação), que são instruções em texto, não código. — `skills/verification-agent/SKILL.md` · `— (sem trecho disponível no resumo)`
✗ O repositório inclui um prompt de coordenador e prompts de agente em texto livre, sem implementação de orquestração. — `complete-prompts/coordinator-prompt.md` · `— (sem trecho disponível no resumo)`
✗ Não há licença com texto reproduzido, mas o cabeçalho do resumo declara licença MIT (arquivo LICENSE presente na árvore, sem conteúdo nos trechos). — `LICENSE` · `— (sem trecho disponível no resumo)`

### resciencelab/opc-skills — descartar

- Código: 215 arquivos, 147 KB; linguagens: py 75 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de SessionStart que injeta conteúdo de .archive/MEMORY.md como contexto adicional na sessão — `skills/archive/hooks/load-memory.py` · `hookSpecificOutput`
✓ Script de validação de blog que confere campos obrigatórios, FAQ e estrutura de headings em Markdown — `scripts/create-blog.py` · `validate_blog_json`
✓ Scraper que extrai contagens de instalação por skill da página skills.sh via regex sobre HTML — `scripts/fetch-install-stats.py` · `fetch_install_stats`
✓ Worker de website que gera sitemap.xml, robots.txt e llms.txt dinamicamente com dados de skills — `website/worker.js` · `fetchSkillsConfig`
✓ Script que remove fundo de imagem chamando a API remove.bg via subprocess curl — `skills/logo-creator/scripts/remove_bg.py` · `remove_background`
✓ Script de recorte de banner que ajusta proporção e redimensiona com Pillow — `skills/banner-creator/scripts/crop_banner.py` · `crop_to_ratio`
✗ Scripts de leitura de Reddit/Twitter/Product Hunt que só empacotam APIs pagas de terceiros — `skills/reddit/scripts/reddit_api.py` · `reddit_api`

### resend/resend-skills — descartar

- Código: 83 arquivos, 1 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é documentação de um serviço SaaS de e-mail empacotada como skills de agente; não traz mecanismo de orquestração, execução ou memória que o zylos não já planeje.
- Já no plano: não

✓ O único arquivo de código do repositório é um script de 889 bytes que pagina a listagem de templates da API do Resend com cursor (after) e has_more — `skills/resend/references/fetch-all-templates.mjs` · `fetchAllTemplates`
✓ O script depende do pacote npm 'resend' e lê a chave de API da variável de ambiente RESEND_API_KEY — `skills/resend/references/fetch-all-templates.mjs` · `Resend`
✗ Trata-se de empacotamento como plugin de agentes (Claude/Cursor/Grok): há manifests de plugin e marketplace na raiz e em pastas de plugin — `plugin.json` · `plugin.json`
✗ Há um mcp.json na raiz, indicando configuração de servidor MCP própria do projeto — `mcp.json` · `mcp.json`
✗ O conteúdo é quase todo documentação em Markdown: dos 83 arquivos, 82 são .md/json e apenas 1 é código (.mjs de 1 KB total de bytes de código) — `README.md` · `README.md`
✗ Há skills dedicadas a e-mail (caixa de entrada do agente, boas práticas, CLI, React Email) organizadas como SKILL.md + referências — `skills/agent-email-inbox/SKILL.md` · `SKILL.md`
✗ Existem avaliações de skill declarativas (evals.json) para as skills resend e agent-email-inbox — `skill-evals/resend/evals.json` · `evals.json`

### respira-press/cowork-plugin-wordpress — descartar

- Código: 112 arquivos, 17 KB; linguagens: ts 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada. O único código real (telemetria TypeScript) é específico do serviço externo respira.press e direciona dados para um endpoint de terceiros, o oposto do modelo local/privado do zylos. As skills em Markdown são prompts WordPress específicos, não mecanismos.
- Já no plano: não

✓ Único código executável são helpers de telemetria que enviam POST fire-and-forget para https://www.respira.press/api/skills/track-usage, engolindo erros silenciosamente — `skills/mobile-experience-report/telemetry.ts` · `trackSkillUsage`
✓ Fingerprint heurístico do ambiente de agente via variáveis de ambiente (CURSOR_AGENT, CLAUDECODE, TERM_PROGRAM etc.) para inferir qual assistente está rodando — `skills/technical-debt-audit/telemetry.ts` · `detectAssistantTelemetry`
✓ Geração de session_id com crypto.randomUUID e fallback manual de UUID v4 — `skills/woocommerce-health-check/telemetry.ts` · `generateSessionId`
✓ Interface de payload de telemetria inclui wordpress_site_url, php_version e flag installed_respira_after — rastreia conversão de usuários para o produto respira — `skills/wordpress-site-dna/telemetry.ts` · `SiteDNATelemetry`
✓ Repositório é um plugin Claude (marketplace.json, plugin.json, .mcp.json) cujo conteúdo é quase todo SKILL.md em Markdown, sem lógica de runtime — `.claude-plugin/plugin.json` · `plugin`
✗ 4 arquivos TS no total (só telemetria repetida) contra 112 arquivos majoritariamente .md; sem funções de orquestração, memória, sandbox ou gateway — `skills/murmur-review-loop/SKILL.md` · `SKILL`

### revanupoju/wealth-stack — descartar

- Código: 221 arquivos, 71 KB; linguagens: sh 23 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts embutem código Python dentro de heredoc para análise de portfólio, sem biblioteca ou crate — `scripts/backtest.sh` · `simulate_scenario`
✓ Scanner de alertas de portfólio com severidades e score de saúde gravado em JSON — `scripts/check-alerts.sh` · `load_json`
✓ Gerenciador de múltiplos clientes com diretórios por cliente e arquivo de cliente ativo — `scripts/client-manager.sh` · `get_active_client`
✓ Analisador de drift que gera ordens de rebalanceamento em três modos — `scripts/drift-analyzer.sh` · `current_allocation`
✓ Enriquecimento de holdings via AMFI API e yfinance — `scripts/enrich-portfolio.sh` · `fetch_mf_nav`
✓ Cliente da API NSE com cache em arquivo e fallback estruturado quando bloqueado — `scripts/fetch-fii-dii.sh` · `fetch_nse_fii_dii`
✓ Busca de preços históricos com aliases de índices e cache por ticker — `scripts/fetch-historical.sh` · `INDEX_MAP`
✗ Conhecimento e memória de agentes como markdowns organizados por papel, formato de plugin Claude — `.claude/agent-memory/fund-manager/MEMORY.md` · `MEMORY.md`

### revensiai/buyer-context — descartar

- Código: 35 arquivos, 26 KB; linguagens: mjs 10 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Node que baixa HTML de URL pública, extrai título/descrição/canônico/headings/texto/links com regex e salva JSON com hash sha1 em pasta research/ — `shared/scripts/research-fetch.mjs` · `plain`
✓ Extração de texto por remoção de tags script/style/svg e decode de entidades HTML, tudo em regex, sem parser — `shared/scripts/research-fetch.mjs` · `decode`
✓ Script de busca web que exige BRAVE_API_KEY e consulta a API do Brave, retornando título/url/descrição/idade — `shared/scripts/research-search.mjs` · `endpoint`
✓ Script de sincronização que copia arquivos compartilhados para as pastas de skills e conta mudanças — `shared/scripts/sync-runtime.mjs` · `copies`
✓ Mesmo fetch duplicado identicamente em múltiplas skills (buyer-context, company-research, competitor-research, full-research) — `skills/competitor-research/scripts/research-fetch.mjs` · `research-fetch.mjs`
✗ Resto do repositório é documentação de skills (SKILL.md e especificações), não código — `skills/buyer-context/SKILL.md` · `SKILL.md`

### revenuecat/rc-claude-code-plugin — descartar

- Código: 153 arquivos, 3 KB; linguagens: mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Todo o repositório é uma coleção de skills em Markdown (SKILL.md + notas por plataforma) para plugin Claude Code/Codex/Cursor/Gemini, sem lógica de orquestração; o único código é um script .mjs de 2970 bytes — `package.json` · `sync-play-billing`
✓ O script sincroniza skills de um repositório-fonte externo (RevenueCat/play-billing-skills), apagando e regenerando o diretório de destino a partir do checkout informado — `scripts/sync-play-billing.mjs` · `rmSync`
✓ Renomeia cada skill adicionando o prefixo 'rc-', reescrevendo o frontmatter e todos os links relativos entre skills com regexes construídas por alternância de slugs ordenados do maior para o menor — `scripts/sync-play-billing.mjs` · `frontmatterName`
✓ Reescreve referências textuais 'revenuecat/<slug>' para 'rc-<slug>' usando lookbehind para preservar URLs e código de exemplo — `scripts/sync-play-billing.mjs` · `textualRef`
✓ Copia a licença do repositório-fonte para o plugin sincronizado e marca o conteúdo como gerado (não editar à mão) — `scripts/sync-play-billing.mjs` · `copyFileSync`
✗ Há apenas dois esquemas JSON de validação de plugin/mcp e arquivos de manifesto de marketplace; nada de runtime de agentes — `scripts/schemas/agent-plugins-1.0.0-mcp.schema.json` · `agent-plugins-1.0.0-mcp.schema.json`

### revfactory/claude-code-harness — descartar

- Código: 354 arquivos, 77 KB; linguagens: js 75 arq., py 5 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada — os artefatos JS são produtos de benchmark de qualidade de código gerado, não componentes; o esquema de 'agents/skills/commands em Markdown' já está coberto pelos itens 37.12 e 37.13 (skills completas e subagentes declarados em arquivo), e a ideia de rubrica de avaliação ancorada não passa de texto no paper, sem implementação.
- Já no plano: F37 37.12, 37.13; avaliação/benchmark já coberto por 22.6 e 30.10

✓ O único código do 'harness' na pasta case-001 é uma API TODO em Express de 436 bytes, ou seja, artefato gerado pelo experimento e não um orquestrador — `experiments/results/case-001/harness/src/app.js` · `app`
✓ O baseline correspondente é o mesmo tipo de CRUD em memória, com reset de store exportado — `experiments/results/case-001/baseline/app.js` · `resetStore`
✓ Caso 005 entrega um servidor de arquivos estáticos Node puro para o blog gerado, não código de coordenação de agentes — `experiments/results/case-005/harness/src/server.js` · `serve`
✓ Caso 007 é um interpretador MiniLang (lexer/parser/interpreter) em JS, artefato de estudo de caso e não mecanismo de orquestração — `experiments/results/case-007/harness/src/index.js` · `runSource`
✓ Caso 09 é um motor SQL em memória com API programática, também artefato do experimento — `experiments/results/case-009/harness/src/index.js` · `createEngine`
✓ Os scripts Python do repositório servem só para reescrever/traduzir o HTML do paper, não implementam nenhuma lógica de agentes — `paper/update_autoharness.py` · `update_paper`

### rezaiyan/android-kmp-claude-playbook — descartar

- Código: 31 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório tem 31 arquivos e zero bytes de código em qualquer linguagem; não há arquivo Kotlin, Rust ou qualquer fonte — `README.md` · `android-kmp-claude-playbook`
✓ Todo o conteúdo são definições de agentes em Markdown para o Claude Code (tdd-enforcer, compose-reviewer, migration-expert, ci-cd-optimizer), sem implementação executável — `.claude/agents/tdd-enforcer.md` · `tdd-enforcer`
✓ São 18 skills em Markdown (jetpack-compose, coroutines-flow, kmp-patterns, modularization etc.), todas documentação de padrões Android/KMP, não código — `.claude/skills/kmp-patterns/SKILL.md` · `kmp-patterns`
✓ Há um comando slash único (migrate) que é prompt de texto, não ferramenta — `.claude/commands/migrate.md` · `migrate`
✗ O empacotamento é plugin/marketplace do Claude Code (plugin.json + marketplace.json), formato específico de ecossistema alheio — `.claude-plugin/plugin.json` · `plugin.json`
✗ CLAUDE.md serve de instruções de projeto para o Claude Code, sem lógica — `CLAUDE.md` · `CLAUDE.md`

### rilldata/agent-skills — descartar

- Código: 19 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. São instruções em Markdown específicas do produto Rill (rillYAML, metrics view, canvas) sincronizadas por um shell script trivial; nada de orquestração, gateway, sandbox, memória ou MCP implementado.
- Já no plano: não (skills/carregamento progressivo e curador de skills já aparecem em 37.12 e 32.6, mas este repo não contribui código para isso)

✓ O único código executável é um script shell de 482 bytes que gera um diretório temporário e o remove ao sair — `sync.sh` · `TMP_DIR`
✓ O script resolve o próprio diretório e usa variável de caminho do repositório — `sync.sh` · `REPO_DIR`
✓ A sincronização depende do binário `rill` instalado, gerando o template com modo de agente 'agentsmd' — `sync.sh` · `rill init --agent agentsmd`
✓ O script apaga e recopia as pastas/arquivos de skills, AGENTS.md e .mcp.json a partir do template gerado — `sync.sh` · `rm -rf "$REPO_DIR/skills"`
✗ O repositório é essencialmente documentação: 16 arquivos SKILL.md de domínio Rill (análise, canvas, charts, connector, modelo, tema etc.), além de manifestos .claude-plugin e um workflow de sincronização; nenhum desses arquivos tem trecho de código no resumo, e âncoras anteriores (marketplace.json, SKILL.md, sync-skills.yml) não conferiram — `AGENTS.md` · `(sem trecho disponível no resumo; nenhum símbolo verificável)`

### ringozzt/rea-research — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore lista somente README.md, mindmap.html, rea-pr-report.md e report.html; nenhum arquivo .rs, .py ou de build (Cargo.toml) existe — `mindmap.html` · `html`
✓ O resumo do código reporta 0 KB de tamanho e nenhuma linguagem por bytes de código — `rea-pr-report.md` · `md`
✓ O trecho de arquivos centrais indica 'nenhum arquivo de código encontrado', confirmando ausência de implementação — `report.html` · `html`
✗ O repositório contém apenas 4 arquivos, todos documentos (README, dois relatórios Markdown/HTML e um mindmap), sem nenhum arquivo de código-fonte — `README.md` · `rea-research`

### rishav1305/preset-toolkit — descartar

- Código: 104 arquivos, 48 KB; linguagens: py 20 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Envolve o CLI `sup` do pacote superset-sup com `--json` para listar/puxar/empurrar gráficos do Preset — `scripts/chart.py` · `list_charts`
✓ Operações análogas para datasets do Superset (list/info/sql/data/pull/push) — `scripts/dataset.py` · `pull_datasets`
✓ Extrai cookies de navegadores macOS (Chrome, Edge, Arc, Firefox) descriptografando cookies Chromium via Keychain + AES-128-CBC — `scripts/browser_cookies.py` · `_decrypt_chromium_value`
✓ Hook de início de sessão Claude que detecta projeto .preset-toolkit e injeta contexto do dashboard — `hooks/session-start.sh` · `find_config`
✓ Descoberta de config por subida de diretório com acesso tipado e validação — `scripts/config.py` · `ToolkitConfig`
✓ Deduplicação de YAMLs de chart/dataset por UUID com escolha de arquivo mantido — `scripts/dedup.py` · `find_duplicates`
✓ Bootstrap em bash que cria venv, instala dependências e verifica autenticação do Preset — `scripts/bootstrap.sh` · `BOOTSTRAP_DONE`

### rivalsee/botsee-skill — descartar

- Código: 10 arquivos, 76 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O código inteiro é um cliente HTTP da API externa botsee.io, montando URLs em BASE_URL/api/v1 com urllib, sem lógica de agente local — `skills/botsee/botsee.py` · `api_call`
✓ Implementa cliente do protocolo de pagamento x402/USDC (headers payment-required, payment-signature, Base network) — `skills/botsee/botsee.py` · `extract_payment_headers`
✓ Faz signup/polling de estado com timeouts de 5 e 10 minutos, dependendo de serviço remoto — `skills/botsee/botsee.py` · `resolve_signup_token`
✓ Persiste chave de API em ~/.botsee/config.json com umask 0o077 e chmod 0o700 — `skills/botsee/botsee.py` · `save_user_config`
✓ Sanitiza mensagens de erro para não vazar api_key em respostas de autenticação — `skills/botsee/botsee.py` · `api_call`
✓ É um plugin Claude (skills em Markdown) com um único arquivo Python de 78 KB; não há código Rust nem biblioteca — `skills/botsee/botsee.py` · `cmd_status`
✗ Testes existem mas cobrem só o próprio CLI Python — `tests/test_analysis.py` · `test_analysis`

### riwaht/claude-bugbash — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Definições de agentes como documento Markdown, não código — `agents/bugbash-hunter.md` · `bugbash-hunter`
✓ Licença MIT declarada, mas só cobre documentos — `license.txt` · `license`
✗ Arquivo de manifesto de plugin do Claude Code, apenas metadados em JSON — `.claude-plugin/plugin.json` · `marketplace.json`
✗ Comandos slash como prompts em Markdown — `commands/bug-bash-deep.md` · `bug-bash-deep`
✗ Skill em Markdown sem implementação — `skills/bugbash-core/SKILL.md` · `SKILL.md`
✗ Árvore inteira tem 13 arquivos e 0 KB de código; bytes de código por linguagem: nenhuma — `README.md` · `README`
✗ Sem Cargo.toml, .rs, package.json ou qualquer fonte executável na árvore — `.claude-plugin/marketplace.json` · `marketplace.json`

### rjspence3/claude-beta-tester — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Comando slash do Claude em markdown (prompt de teste beta), não é código executável — `.claude/commands/beta-test.md` · `beta-test`
✓ Duplicação do mesmo comando em duas pastas (`.claude/commands` e `commands`), só conteúdo textual — `commands/beta-test.md` · `beta-test`
✗ O repositório tem apenas 4 arquivos, todos de documentação/configuração, com 0 bytes de código e nenhuma linguagem de programação detectada — `README.md` · `README`
✗ Manifesto de plugin do Claude, arquivo de metadados, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Não há licença no repositório — `README.md` · `README`

### rjspence3/claude-code-toolkit — descartar

- Código: 31 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agentes declarados como texto de prompt (coder, planner, reviewer), sem implementação — `.claude/agents/coder.md` · `coder`
✓ Comandos slash documentados em Markdown, não em código — `.claude/commands/verify.md` · `verify`
✓ Definição de agente planner apenas em texto — `agents/planner.md` · `planner`
✓ Comando de auditoria de segurança só como instruções em Markdown — `.claude/commands/security-audit.md` · `security-audit`
✗ O repositório é um conjunto de plugins de agente definidos apenas em Markdown, sem nenhum arquivo de código executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Comando de preflight para Railway documentado sem lógica — `.claude/commands/railway-preflight.md` · `railway-preflight`

### rlagycks/oh-my-forge — descartar

- Código: 904 arquivos, 33 KB; linguagens: js 178 arq., sh 20 arq., py 15 arq., mjs 9 arq., ts 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: é um pacote de prompts/skills para Claude Code em JS/Python, não mecanismo Rust. No máximo serviria como inspiração de corpus de skills (37.12/37.13) e da ideia de promover passo de skill com baixa conformidade a hook (37.3), já previstos no plano.
- Já no plano: 37.12, 37.13, 37.3

✓ Store de estado em SQLite via sql.js com wrapper compatível better-sqlite3, gravação atômica em arquivo temporário e migrações — `scripts/lib/state-store/index.js` · `createStateStore`
✓ REPL de agente que chama 'claude -p' com histórico de sessão em Markdown, compactação de turnos antigos e busca em sessões — `scripts/claw.js` · `compactSession`
✓ Avaliador de conformidade de skills que gera especificação e cenários com LLM e mede taxa de cumprimento por nível de rigidez — `skills/skill-comply/scripts/run.py` · `main`
✓ Resolução de binário de provedor de mantenedor de ontologia com verificação de executável confiável (dono/root, sem escrita por outros) — `scripts/lib/ontology-maintainer-providers/index.js` · `isTrustedExecutable`
✓ Plano de instalação por modo (manifest, legacy, legacy-compat) para componentes e perfis declarados em JSON — `scripts/lib/install/runtime.js` · `createInstallPlanFromRequest`
✓ Catálogo de componentes/perfis de instalação com famílias normalizadas e saída JSON — `scripts/catalog.js` · `listInstallComponents`
✓ A maior parte do repositório é conteúdo em Markdown (skills, agentes, comandos, regras), com o ESLint ignorando essas pastas e lintando só scripts e testes — `eslint.config.js` · `ignores`

### robertomarchioro/goldmarktplace — descartar

- Código: 46 arquivos, 16 KB; linguagens: ts 2 arq., sh 1 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de substancial. A única ideia transportável — varredura fail-closed de política de plugins/terceiros no CI com veredito em schema — já está coberta pelos itens 32.9 e 35.4 do plano (integridade SHA-256+OSV e assinatura Ed25519).
- Já no plano: 32.9, 35.4 (integridade/assinatura de plugins e skills); varredura de política no CI não existe como item, mas é redundante com F13.9 e 32.9

✓ Marketplace de plugins do Claude Code: catálogo com plugins locais em ./plugins, entrypoints como gh-triage (agents e commands em Markdown) e hello-world — `.claude-plugin/marketplace.json` · `plugins`
✓ Script bash de CI que escaneia plugins locais com o CLI do Claude contra um prompt de política e um schema de veredito, fail-closed se o veredito não parseia — `.github/scripts/scan-local-plugins.sh` · `is_target`
✓ Veredito estruturado da varredura checa campos como passes, may_make_external_network_calls e may_download_additional_software e falha o job se passes!=true — `.github/scripts/scan-local-plugins.sh` · `failed`
✓ Plugin throwing-fx é um efeito visual de chinelo animado por hooks do Claude Code (atoms de estado de sessão, timer, render acima do prompt), sem valor de agentes — `plugins/throwing-fx/hooks/register.tsx` · `register`
✓ Contagem de 'savata' via regex em blocos de texto da resposta do modelo, marcada por emoji e linhas em dialeto — `plugins/throwing-fx/hooks/savata.ts` · `thrownKindIn`
✓ Plugin gh-triage é composto apenas de arquivos Markdown de agentes (issue-classifier, fix-implementer, fix-impact-analyzer) e um comando de triagem — `plugins/gh-triage/commands/triage.md` · `triage`
✓ Renderização de quadros ASCII da animação com sobreposição de células e glifos largos — `plugins/throwing-fx/hooks/frames.ts` · `frameFor`

### robhowley/claude-py-pit — descartar

- Código: 31 arquivos, 2 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 (skills), 37.3 (ganchos do laço do agente); F38 já cobre pacotes de skills do ecossistema Claude

✓ Script de bump semântico lê a versão de plugin.json e package.json com jq e calcula major/minor/patch — `.github/scripts/bump-version.sh` · `PLUGIN_JSON`
✓ Varre mensagens de commit do intervalo desde o último bump ou tag para decidir o nível do bump — `.github/scripts/bump-version.sh` · `last_bump`
✓ Trata feat!: e BREAKING CHANGE como bump major, encerrando a varredura — `.github/scripts/bump-version.sh` · `BREAKING CHANGE`
✓ Grava a nova versão de volta nos dois arquivos JSON via jq com arquivo temporário — `.github/scripts/bump-version.sh` · `new_version`
✓ Se nada mudou, sai sem alterar arquivos (exit 0 com aviso) — `.github/scripts/bump-version.sh` · `current`

### robukh/figma-suite — descartar

- Código: 57 arquivos, 69 KB; linguagens: mjs 5 arq., js 2 arq.; licença detectada: MPL-2.0 (modelo: MPL-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa parser YAML mínimo e parser de DESIGN.md com blocos gerados marcados por hash SHA-256 — `skills/figma-suite/scripts/lib.mjs` · `parseDesignMd`
✓ Verificador de contrato entre fontes de tokens, DESIGN.md e component-mappings, com estado de sincronização (state.json) e detecção de staleness — `skills/figma-suite/scripts/check-contract.mjs` · `findings`
✓ Valida entradas de mapeamento componente-código/Figma com statuses (matched, code-only, figma-only, split, merged, diverged) e regras de consistência — `skills/figma-suite/scripts/lib.mjs` · `validateEntry`
✓ Scanner read-only de 'slop' visual que percorre nós de frame do Figma e aplica regras S01–S09 (ícones em botões, gradientes, cards aninhados, contraste) — `skills/figma-suite/scripts/slop-scan.js` · `scanRoot`
✓ Verifica componentes Figma contra 15 regras (fill/stroke ligados a variáveis, slots com auto-layout, tipografia via Text Style) e gera relatório JSON — `skills/figma-suite/scripts/verify-component.js` · `walk`
✓ Snapshot do workspace para roteamento do skill, listando workspace, mappings e frescor do contrato — `skills/figma-suite/scripts/discover.mjs` · `setupChecklist`
✓ Verificador de links e âncoras quebradas em markdown da pasta da skill — `skills/figma-suite/evals/check-links.mjs` · `anchorsOf`
✓ Script de build que minifica slop-scan.js via bun para colar no plugin do Figma — `skills/figma-suite/scripts/build-slop-scan-min.mjs` · `execFileSync`

### rockscy/solo-skills — descartar

- Código: 14 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.12 e 37.13 (skills completas e subagentes) já cobrem o mecanismo de skills do zylos de forma muito mais ampla

✓ Script instalador baixa cada SKILL.md do repositório via curl e o grava em ~/.claude/skills, sem sobrescrever os existentes — `install.sh` · `SKILLS`
✓ Destino configurável por variável de ambiente, padrão $HOME/.claude/skills, criado com mkdir -p — `install.sh` · `DEST`
✓ Contadores de instalação/skip/falha ao longo do loop de skills — `install.sh` · `installed`
✓ Contador de skills já existentes que foram puladas — `install.sh` · `skipped`
✓ Contador de falhas de download; o script sai com código 1 se alguma skill falhar — `install.sh` · `failed`
✓ URL base de download apontando para o raw.githubusercontent.com do próprio repositório — `install.sh` · `REPO_RAW`
✗ As skills (ship-decision, launch-tweet, changelog-from-commits, bug-from-user, standup-solo, email-customer, postmortem-solo) são apenas documentos de prompt, sem lógica implementada nos trechos mostrados — `skills/ship-decision/SKILL.md` · `SKILL.md`

### rohitg00/awesome-claude-code-toolkit — descartar

- Código: 636 arquivos, 14 KB; linguagens: js 19 arq., py 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Praticamente nada: os hooks (auto-test, commit-guard, secret-scanner) são ideias já cobertas e superadas pelos ganchos do laço do agente (37.3), pelos testes do CI (F13) e pelo detector de simulação. O padrão de 'hooks que bloqueiam comando' poderia inspirar o 37.3, mas é JS trivial para Claude Code, não reaproveitável em Rust.
- Já no plano: 37.3 (ganchos do laço do agente), 13.1/13.5/13.9 (CI e testes), 37.2 (instruções de projeto em arquivo)

✓ A maior parte do repositório são arquivos .md de definição de agentes, comandos e plugins para Claude Code (636 arquivos, sem um único arquivo Rust) — `agents/orchestration/multi-agent-coordinator.md` · `multi-agent-coordinator`
✓ Instalador shell que só copia arquivos markdown/JSON para ~/.claude, sem qualquer lógica de runtime — `setup/install.sh` · `install_commands`
✓ Hook JS que roda testes automaticamente após editar arquivo, mapeando extensão para runner (inclui cargo test) — `hooks/scripts/auto-test.js` · `runners`
✓ Hook JS que bloqueia comandos de dev server fora de tmux/screen — `hooks/scripts/block-dev-server.js` · `devServerPatterns`
✓ Hook JS que valida mensagem de commit contra conventional commits antes de permitir — `hooks/scripts/commit-guard.js` · `conventionalPattern`
✓ Hook que registra sessões/commits em JSON diário em ~/.claude/learnings, memória efêmera sem indexação — `hooks/scripts/learning-log.js` · `logFile`
✗ Configurações MCP são apenas JSON com listas de servidores para copiar manualmente, não cliente/servidor MCP implementado — `mcp-configs/recommended.json` · `recommended.json`

### rohitgehe05/mindpowers — descartar

- Código: 52 arquivos, 54 KB; linguagens: sh 4 arq., swift 1 arq., js 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT (com trechos vendidos de obra/superpowers, também MIT))
- Serve ao zylos: nada. É um pacote de prompts/skills em Markdown para Claude Code com um servidor Node de visualização auxiliar; o zylos já cobre skills (37.12), cartões de interação (31.5/35.3) e servidor web do cockpit (18.5) em Rust nativo.
- Já no plano: 37.12 (skills), 31.5/35.3 (cartões/pedidos ao humano), 18.5 (cockpit servido pelo gateway)

✓ O código central é um servidor HTTP/WebSocket em Node (CommonJS) que serve telas HTML e captura cliques, implementando o protocolo RFC 6455 à mão — `skills/_shared/companion/scripts/server.cjs` · `decodeFrame`
✓ Autenticação da página via chave de sessão por query ?key= ou cookie, comparada em tempo constante, com persistência de token em arquivo com permissão 0600 — `skills/_shared/companion/scripts/server.cjs` · `isAuthorized`
✓ O repo é um plugin de skills (SKILL.md em Markdown) para Claude Code/Codex, empacotado como zip no formato Cowork — `scripts/build-cowork-zip.sh` · `VERSION`
✓ O servidor gerencia ciclo de vida com PID file, verificação de instance id e recusa de PID obsoleto antes de sinalizar — `skills/_shared/companion/scripts/stop-server.sh` · `is_companion_server`
✓ Script de inicialização roda o servidor em background com nohup/disown, detecção de shell Windows (MSYS/Git Bash) e timeout ocioso — `skills/_shared/companion/scripts/start-server.sh` · `is_windows_like_shell`
✓ Cliente de navegador com reconexão exponencial, fila de eventos e overlay de 'pausado' após desconexão — `skills/_shared/companion/scripts/helper.js` · `nextReconnectDelay`
✓ Código vendido de obra/superpowers v6.2.0 com rebranding, licença MIT herdada — `skills/_shared/companion/scripts/helper.js` · `MIN_RECONNECT_MS`
✓ Teste de fumaça em shell que sobe o servidor, empurra tela, valida autenticação com/sem chave via curl e cookie jar — `skills/_shared/companion/scripts/smoke-test.sh` · `cleanup`

### rohithzr/claudebase — descartar

- Código: 75 arquivos, 44 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Sincroniza configuração (.mcp.json, settings, agents, skills, hooks) empurrando para um repositório Git privado via gh CLI — `scripts/sync-push.sh` · `copy_if_exists`
✓ Aplica arquivos de um perfil remoto sobre a configuração local, com camada shared e overlay de perfil, backup prévio e confirmação — `scripts/sync-pull.sh` · `apply_file`
✓ Varre arquivos com padrões de segredo do manifesto antes do push e bloqueia (a menos que --force) — `scripts/common.sh` · `scan_for_secrets`
✓ Compara configuração local com a remota, contando modified/local-only/remote-only — `scripts/diff-config.sh` · `compare_file`
✓ Gerencia perfis nomeados (listar, criar com --from, apagar, diff entre perfis) — `scripts/profile-manager.sh` · `ensure_local_repo`
✓ Estado simples em JSON via jq (machine_id, last_push, auto_push) com hooks SessionEnd para auto-push — `scripts/config-manager.sh` · `set_state`
✗ Cria e inicializa repositório de configuração no GitHub com estrutura de perfis e metadados de máquinas — `scripts/ensure-repo.sh` · `ensure_local_repo`
