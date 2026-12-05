# Catálogo — lote 016

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 8 · descartar 40 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [banteg/takopi](https://github.com/banteg/takopi) | analisar a fundo | Código Python real e bem testado que resolve exatamente a camada de transporte/delegação de agentes externos que o zylos planeja nos itens 27.8-27.13 e 34.15, com mecanismos concretos (roteamento de runners por engine, resume tokens, worktrees, permissões por chat) que o plano cobre só parcialmente. |
| 2 | [asheshgoplani/agent-deck](https://github.com/asheshgoplani/agent-deck) | garimpar | É código Go real e maduro de painel/web para sessões de agentes em tmux, com mecanismos concretos (auto-cura em modo observação, outbox de entrega durável, roteador de eventos) que valem como referência de design, não como código direto. |
| 3 | [atoslins/dod-guard](https://github.com/atoslins/dod-guard) | garimpar | Kit de detecção de stubs/todos/testes tautológicos e portão de verificação (hooks de parada) com código real em shell/Python que pode servir à fibra antissimulação do zylos, embora seja plugin de Claude Code e não Rust. |
| 4 | [auth0/agent-skills](https://github.com/auth0/agent-skills) | garimpar | Repositório de conteúdo (skills Auth0 em Markdown), mas com ferramentas Python reais de validação/CI de skills — verificador de links, verificador de alcançabilidade de rotas e evals de roteamento offline — que são mecanismos concretos aplicáveis à qualidade das skills do zylos; o conteúdo Auth0 em si é descartável. |
| 5 | [avansaber/tailtest](https://github.com/avansaber/tailtest) | garimpar | Plugin Python real de hooks do Claude Code que força geração/execução de testes a cada edição, com mecanismos concretos (filtro de arquivos, pontuação de complexidade, histórico de falhas entre sessões) úteis para o laço de hooks (37.3) e teste de regressão (34.2), mas em Python e pequeno, não portado direto para Rust. |
| 6 | [backloghq/backlog](https://github.com/backloghq/backlog) | garimpar | MCP servidor de tarefas compartilhadas entre agentes em TypeScript/agentdb, com sincronização multi-agente, namespaces por projeto e urgência — mecanismo concreto útil, mas TypeScript e parcialmente coberto pelo plano. |
| 7 | [baidubce/fm-agent](https://github.com/baidubce/fm-agent) | garimpar | É um harness de benchmark de agentes em Python (não é framework de agentes), mas traz mecanismos concretos e reaproveitáveis de avaliação: detecção de entregáveis por diff de hash, manifest com fingerprints de reprodutibilidade, watchdog de tempo/ociosidade e resgate de runs com saída não-zero mas com artefatos. |
| 8 | [balamuthu1/claude-crew](https://github.com/balamuthu1/claude-crew) | garimpar | Sem Rust ou motor de orquestração próprio, mas os hooks de segurança em shell (pre/post tool-use, filtro de injeção e segredos, memória com confiança auto-promovida) são mecanismos concretos e reaproveitáveis como referência para itens do plano que já existem parcialmente. |
| 9 | [basnijholt/agent-cli](https://github.com/basnijholt/agent-cli) | garimpar | Código Python/Swift real de CLI de voz e agentes de codificação, mas o núcleo (voz/ASR/TTS) não é o foco do zylos; só módulos de memória/RAG, worktrees e daemons têm algo a aproveitar como referência. |
| 10 | [ashokdudhade/prodscope](https://github.com/ashokdudhade/prodscope) | descartar | É só um pacote de plugins/markdown (skills, comandos, hooks) sem mecanismo executável real: 7 KB, 1 JS e 1 sh que copiam arquivos e escrevem log. |
| 11 | [askalf/dario](https://github.com/askalf/dario) | descartar | É um proxy TypeScript/Node que revende assinaturas do Claude/Codex como API (pool de contas, rotação de tokens, contornar limites), não um framework de agentes orquestração; nada dele serve à arquitetura Rust do zylos e a mecânica de abuso de assinatura não é algo a assimilar. |
| 12 | [asodevapp/skills](https://github.com/asodevapp/skills) | descartar | Não há código: só arquivos SKILL.md/documentação (50 arquivos, 0 bytes de código) de skills de ASO para apps móveis, sem qualquer mecanismo executável em Rust. |
| 13 | [astronomer/agents](https://github.com/astronomer/agents) | descartar | Servidor MCP Python específico do Apache Airflow (CLI 'af', skills de DAG e data warehouse) — domínio e linguagem fora do escopo do zylos, nada mecanicamente reaproveitável que o plano já não cubra. |
| 14 | [asv-digital/agents-advogados](https://github.com/asv-digital/agents-advogados) | descartar | Repositório sem nenhum código: só 58 arquivos Markdown de prompts de agentes jurídicos, sem licença e sem linguagem de programação. |
| 15 | [atezer/fmcp](https://github.com/atezer/fmcp) | descartar | Servidor MCP específico para a ponte com o plugin do Figma (TypeScript/Python), domínio alheio ao núcleo Rust de agentes do zylos e sem mecanismo reaproveitável que o plano não cubra. |
| 16 | [atlanhq/agent-toolkit](https://github.com/atlanhq/agent-toolkit) | descartar | Toolkit MCP em Python específico do catálogo de dados Atlan (busca, glossário, linhagem, DQ), sem mecanismo geral de orquestração de agentes que o zylos não já cubra; projeto em descontinuação do servidor local em favor do MCP hospedado |
| 17 | [atlassian-labs/twg-plugins](https://github.com/atlassian-labs/twg-plugins) | descartar | É distribuição/onboarding do CLI da Atlassian (Teamwork Graph) em vários hosts de IDE/agentes — instalação via curl, probe de binário e notificação; nada de orquestração de agentes reaproveitável. |
| 18 | [atlassian/atlassian-mcp-server](https://github.com/atlassian/atlassian-mcp-server) | descartar | Não há implementação de servidor MCP nem código de agentes: o repositório é um pacote de skills em Markdown/Python de renderização HTML para Atlassian, com scripts de validação de manifestos de plugin; não há servidor, gateway nem orquestração em código. |
| 19 | [atlassian/forge-skills](https://github.com/atlassian/forge-skills) | descartar | Repositório de skills de agentes para a plataforma Atlassian Forge (Python/JS com CLI externa); quase tudo é documentação de skill e scripts acoplados a 'forge'/'npm', sem mecanismo geral reaproveitável para um projeto Rust de agentes. |
| 20 | [atreep/ai-pm-frame](https://github.com/atreep/ai-pm-frame) | descartar | Repositório sem nenhum código real: são só arquivos de manifesto/skills em Markdown (plugin do Claude), 0 bytes de código, nada reaproveitável ao zylos. |
| 21 | [atreep/one-workflow](https://github.com/atreep/one-workflow) | descartar | Não há código real: 6 arquivos, zero bytes de código, apenas README, JSONs de marketplace e um SKILL.md de prompt em Markdown. |
| 22 | [attentiontech/attention](https://github.com/attentiontech/attention) | descartar | Não há código algum: são 6 arquivos, sem bytes de código em nenhuma linguagem, apenas plugin.json, SKILL.md e README; a regra manda descartar quando só há docs/lista. |
| 23 | [aurelio-amerio/review-mode-plugin](https://github.com/aurelio-amerio/review-mode-plugin) | descartar | Não há código real: 14 arquivos, todos Markdown/JSON de manifesto de plugin Claude/Codex/Cursor, zero bytes de código em nenhuma linguagem. |
| 24 | [avalonreset/claude-seo-dungeon](https://github.com/avalonreset/claude-seo-dungeon) | descartar | Código real, mas é um jogo Phaser (SEO como dungeon) que orquestra skills/agentes de SEO em Python/JS para Claude/Codex; nenhum mecanismo reaproveitável em Rust para o zylos. |
| 25 | [avinashp/agentsatlas](https://github.com/avinashp/agentsatlas) | descartar | Coleção de skills/prompts em Markdown para Claude Code e Codex com scripts auxiliares em Python/JS, sem orquestrador nem runtime próprio em Rust |
| 26 | [avivlyweb/nagomi-pubmed-plugin](https://github.com/avivlyweb/nagomi-pubmed-plugin) | descartar | O código próprio do plugin (pubmed-mcp/pubmed_mcp.py, reference_checker/*) não aparece em nenhum trecho; 90% da árvore é um venv Python commitado (aiohttp, anyio, certifi, docx, pymupdf, pip), dependências de terceiros sem valor de garimpo para o zylos. |
| 27 | [avyanshkatiyar/mirror](https://github.com/avyanshkatiyar/mirror) | descartar | Sem nenhum código: é só um plugin de skill em Markdown para o Claude, 6 arquivos, 0 bytes de código. |
| 28 | [aws-samples/sample-claude-code-plugins-for-startups](https://github.com/aws-samples/sample-claude-code-plugins-for-startups) | descartar | Repositório sem nenhum código real (0 bytes de código, nenhum trecho): é só um marketplace de plugins em Markdown (prompts/skills e agentes definidos em .md) para o Claude Code focado em AWS, sem mecanismo executável reaproveitável. |
| 29 | [aws/agent-toolkit-for-aws](https://github.com/aws/agent-toolkit-for-aws) | descartar | É um catálogo de plugins/skills em Markdown para Claude Code com scripts Python/TS de apoio atados à AWS (Bedrock, AgentCore, IAM); quase sem mecanismo de orquestração reaproveitável e tudo acoplado ao ecossistema AWS. |
| 30 | [aws/aws-lc-rs](https://github.com/aws/aws-lc-rs) | descartar | Biblioteca de criptografia Rust (bindings FFI para AWS-LC), sem qualquer mecanismo de agentes/orquestração; irrelevante à categoria e não é dependência do plano. |
| 31 | [awslabs/agent-plugins](https://github.com/awslabs/agent-plugins) | descartar | É um marketplace de plugins de skills/documentação em Markdown para Claude/Codex; o pouco código real são linters e validadores de CI, sem mecanismo de orquestração ou agente reaproveitável ao zylos. |
| 32 | [awslabs/startups](https://github.com/awslabs/startups) | descartar | Repositório de conteúdo/skills para consultoria de migração e arquitetura AWS, com scripts Python de validação/planilha de custos e gates de contribuição; nada é mecanismo de agentes reutilizável para o zylos. |
| 33 | [axgord/claude-notify-sounds](https://github.com/axgord/claude-notify-sounds) | descartar | Scripts shell de notificação sonora para hooks do Claude Code; sem relação com agentes Rust, gateway, cockpit ou qualquer mecanismo do zylos. |
| 34 | [axgord/claude-workflow](https://github.com/axgord/claude-workflow) | descartar | Código TypeScript real e bem testado, mas é um motor de workflow preso aos hooks do Claude Code (Node, TS, MCP em stdio), e quase tudo que ele faz já é coberto pelo plano nas fases F37, F31, F21/Fluxos e itens 34.x; não há mecanismo reaproveitável que justifique análise a fundo em um projeto Rust. |
| 35 | [axmeai/axme-code-plugin](https://github.com/axmeai/axme-code-plugin) | descartar | Plugin empacotado (binário/CLI de ~3 MB em mjs) sem nenhum trecho de código disponível para verificação; é um wrapper de CLI de agente de código, não um mecanismo reaproveitável verificável. |
| 36 | [aymericdamien/topdeeplearning](https://github.com/aymericdamien/topdeeplearning) | descartar | O repositório é só uma lista curada de links (README) gerada por um script de estatísticas do GitHub Search API; não há código de agentes, orquestração nem qualquer mecanismo executável aproveitável. |
| 37 | [azure-samples/agentic-app-with-fabric](https://github.com/azure-samples/agentic-app-with-fabric) | descartar | Demo verticalizada de banco sobre Microsoft Fabric/Cosmos em Python/React: nada de mecanismo de agente reaproveitável em Rust que o plano do zylos não cubra melhor. |
| 38 | [azure/amg-skills](https://github.com/azure/amg-skills) | descartar | Não há código real: 57 arquivos são só Markdown (SKILL.md e referências), JSON de manifesto e config — nenhum byte de código em nenhuma linguagem, sem trechos para citar símbolos. |
| 39 | [azurecosmosdb/cosmosdb-claude-code-plugin](https://github.com/azurecosmosdb/cosmosdb-claude-code-plugin) | descartar | Não há código real: 88 arquivos são só Markdown (skills/commands/agents), sem bytes de código e sem trechos; é um plugin de conhecimento sobre Azure Cosmos DB, sem mecanismo executável. |
| 40 | [babamba2/superclaude-for-sap](https://github.com/babamba2/superclaude-for-sap) | descartar | Plugin Claude Code específico para SAP/ABAP (domínio, idioma JS e conteúdo majoritariamente Markdown de referência SAP); nada reaproveitável para um projeto Rust de agentes. |
| 41 | [backnotprop/plannotator](https://github.com/backnotprop/plannotator) | descartar | Projeto TypeScript/Bun (zero Rust) de revisão de planos/aprovações para harnesses externos (Claude Code, Codex etc.); o zylos já cobre aprovação, cockpit e canais no plano, e não há mecanismo reaproveitável em Rust. |
| 42 | [baidu-baige/loongflow](https://github.com/baidu-baige/loongflow) | descartar | Framework Python de agentes evolutivos (PES/ReAct) para benchmarks matemáticos/ML; mecanismos centrais (memória graduada com compressão por teto de tokens) já são cobertos pelo plano em Rust e a linguagem não serve ao zylos. |
| 43 | [baiyue11111/repo-docs-system](https://github.com/baiyue11111/repo-docs-system) | descartar | Não há código real: é só um plugin/skill de Markdown (SKILL.md e plugin.json) sem nenhuma linguagem de código. |
| 44 | [ballred/obsidian-claude-pkm](https://github.com/ballred/obsidian-claude-pkm) | descartar | Template de shell scripts e Markdown para PKM pessoal no Obsidian com Claude Code; sem nenhum mecanismo de agente/orquestração reaproveitável pelo zylos. |
| 45 | [baranbingol1/claude-codebase-quality](https://github.com/baranbingol1/claude-codebase-quality) | descartar | Não há código real: só arquivos Markdown (prompts de agentes do Claude) e JSON de manifesto do plugin, sem nenhuma linha de código executável nem licença. |
| 46 | [base44/skills](https://github.com/base44/skills) | descartar | Repositório de conteúdo (SKILL.md e referências markdown para a plataforma Base44) com poucos scripts auxiliares; nada de mecanismo de agentes reaproveitável para o zylos. |
| 47 | [bats-core/bats-core](https://github.com/bats-core/bats-core) | descartar | Framework de testes em Bash para scripts shell, sem relação com agentes de IA em Rust; não há mecanismo reaproveitável para o zylos. |
| 48 | [beego/beego](https://github.com/beego/beego) | descartar | Framework web MVC em Go, sem nenhum mecanismo de agentes de IA; nada do código toca os domínios do zylos. |
| 49 | [bemyslavedarlin/cc-bootstrapper](https://github.com/bemyslavedarlin/cc-bootstrapper) | descartar | Pacote de templates Markdown e 3 hooks shell para bootstrap de projetos Claude Code; quase todo o volume é documentação/modelo, sem mecanismo de código reaproveitável pelo zylos. |
| 50 | [avelikiy/great_cto](https://github.com/avelikiy/great_cto) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### banteg/takopi — analisar a fundo

- Código: 259 arquivos, 35 KB; linguagens: py 101 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de implementação madura para os itens 27.8-27.13 (AgenteExterno: Claude, Codex, ACP) e 37.13/34.15: o padrão de runner JSONL de subprocesso com resume tokens, a resolução hierárquica de engine/modelo por chat/tópico e a configuração de projetos com worktrees. Também informa o design de transporte de canais (Telegram) e do roteador de agentes do F31.
- Já no plano: parcial: 27.8-27.13, 27.15-27.26, 34.15, 37.13 e F20/F31 cobrem delegação a agentes externos e canais, mas não os mecanismos concretos de resume token, roteador de runners e resolução hierárquica de engine por chat

✓ Roteador multi-engine que registra runners por EngineId, detecta status do CLI (missing_cli, bad_config) e resolve qual runner usar a partir de um ResumeToken extraído do texto — `src/takopi/router.py` · `AutoRouter`
✓ Runner para CLI de agentes externos via subprocess JSONL, com métodos extract_resume/format_resume para retomar sessões de engines externos — `src/takopi/api.py` · `JsonlSubprocessRunner`
✓ Bridge que liga mensagens do transporte (Telegram) a tarefas em andamento, com RunningTask/RunningTasks para acompanhar execuções múltiplas — `src/takopi/api.py` · `handle_message`
✓ Comando /agent que resolve engine/modelo/reasoning em camadas (diretiva, tópico, chat, projeto, global) e restringe mudança de padrão a admins do grupo — `src/takopi/telegram/commands/agent.py` · `_handle_agent_command`
✓ Resolução hierárquica de override de engine/modelo/reasoning por tópico e chat, exatamente o tipo de política por canal do F16/F28 — `src/takopi/telegram/commands/agent.py` · `resolve_engine_for_message`
✓ Runners concretos para Claude, Codex, OpenCode e Pi com schemas de stream-json/exec-json próprios e fixtures gravados para teste de contrato — `tests/test_runner_contract.py` · `test_runner_contract`
✓ Configuração de projetos com alias, diretório de worktrees e mapeamento chat_id→projeto, usado para rotear conversas de Telegram a repositórios — `src/takopi/config.py` · `ProjectConfig`
✓ Sistema de plugins com API pública versionada (TAKOPI_PLUGIN_API_VERSION), entrypoints de backends/comandos/transportes e allowlist — `src/takopi/api.py` · `TAKOPI_PLUGIN_API_VERSION`

### asheshgoplani/agent-deck — garimpar

- Código: 6332 arquivos, 322 KB; linguagens: go 1345 arq., sh 62 arq., py 29 arq., cjs 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O design do motor de auto-cura (observação com confirmação de duas leituras, âncora de dwell, registro de 'would_have' antes de agir) encaixa na F14/F21 como política de recuperação de execuções travadas; o outbox de entrega durável e o roteador configurável do watcher servem de referência para canais (F15.8/F34.12); o snapshot de menu com revisão e reload consistente é referência para o cockpit servido pelo gateway (F18.5/F23). É Go, então só o padrão migra, não o código.
- Já no plano: Parcialmente: F14 (governança/livro de evidências), F21 (SOAR/playbook), F15.8 e F34.12 (canais e gatilhos), F18.5/F23 (cockpit servido pelo gateway); o mecanismo de auto-cura de sessões travadas com confirmação de duas leituras não tem item equivalente

✓ Motor de auto-cura em modo observação que confirma diagnóstico com duas leituras seguidas do mesmo subestado (duas leituras de uma sessão travada), ancora o tempo de 'preso' no início do subestado e registra evento de auditoria com 'would_have' sem executar ação — `internal/selfheal/engine.go` · `NewObserveEngine`
✓ Máquina de segurança com caps, backoff, breaker e detecção de flicker antes de autorizar qualquer ação de recuperação — `internal/selfheal/engine.go` · `PolicyMachine`
✓ Pipeline de eventos de watcher com goroutine única de escrita no SQLite, dedup por INSERT OR IGNORE, outbox de entrega durável com retry e limite por condutor — `internal/watcher/engine.go` · `NewEngine`
✓ Roteador configurável por clients.json (e-mail exato e curinga por domínio) com reload atômico e match concorrente-safe — `internal/watcher/router.go` · `LoadClientsJSON`
✓ Servidor web com modo leitura, mutações controladas por flag, token, rate limiter de mutações e SSE/WS para menu, estado e terminal — `internal/web/server.go` · `NewServer`
✓ Snapshot de menu em memória com publicação atômica, detecção de revisão no fallback e recarga consistente com 3 tentativas — `internal/menudata/memory.go` · `NewMemoryMenuData`
✓ Spawning de sessões de triagem para eventos não roteados, com janela de rate limit e reaper de resultados — `internal/watcher/engine.go` · `TriageSpawner`
✓ Testes de aceitação e CI extensivos incluindo persistência de sessão, saúde em runtime e smoke de desempenho — `.github/workflows/runtime-health-acceptance.yml` · `runtime-health-acceptance`

### atoslins/dod-guard — garimpar

- Código: 85 arquivos, 49 KB; linguagens: sh 13 arq., py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os detectores de stub, retorno vazio, teste tautológico e delta de cobertura podem virar itens do verificador de simulação do F13.5 e do portão do item 34.18 (laço de melhoria com portão), elevando a detecção de grep simples para análise semântica por ast. O conceito de stop-gate com hooks também dialoga com 37.3 (ganchos do laço do agente).
- Já no plano: 13.5, 34.18, 37.3 (parcialmente; a análise semântica por ast e o delta de cobertura não estão cobertos)

✓ Detecta marcadores de código não implementado (todo!, unimplemented!, NotImplementedError, panic "not implemented") em vários idiomas, inclusive Rust, com saída JSON e código de saída 1 — `scripts/check-not-implemented.sh` · `PATTERNS`
✓ Calcula delta de cobertura de testes contra baseline salvo em .dod-guard/baseline.json, detectando runner (pytest, jest, vitest, go) e emitindo JSON com reason quando falha — `scripts/coverage-delta.sh` · `detect_runner`
✓ Detecta funções com corpo trivial (pass, ..., docstring-only, return None) via ast no Python e regex heurística para JS/Go/Rust/Ruby, pulando @abstractmethod/overload — `scripts/detect-empty-functions.py` · `scan_python`
✓ Varre stubs por padrões configuráveis em .dod-guard.json ou padrões padrão, incluindo diff do git, com suporte a escopo e exemptions — `scripts/detect-stubs.sh` · `DEFAULT_PATTERNS`
✓ Sinaliza funções de ação (create, send, verify etc.) que só retornam valores vazios e construtores Go zerados, além de engolimento de erro (_ = err) — `scripts/detect-suspicious-returns.py` · `looks_like_action`
✓ Detecta testes decorativos/tautológicos (assert True, expect(x).toEqual(x), testes pulados no diff, corpo sem asserção em Go) — `scripts/detect-test-tautology.py` · `_py_assert_is_trivial`
✓ Roda a suíte de testes do projeto detectando o runner (inclui cargo test) e devolve registro estruturado JSON com passed/failed/skipped/duração — `scripts/run-full-suite.sh` · `run-full-suite`
✓ Portão de fim de turno via hooks (stop-gate, pre-commit, subagent-stop) que integra os detectores como barreira de Definition of Done — `hooks/hooks.json` · `hooks`

### auth0/agent-skills — garimpar

- Código: 238 arquivos, 94 KB; linguagens: py 8 arq., mjs 3 arq., sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A infraestrutura de validação de skills (links, alcançabilidade de rotas, evals de roteamento offline, scan de segurança por skill) serviria como portão de CI para as skills do zylos (37.12, 34.8/34.9), garantindo que skills geradas ou assimiladas sejam navegáveis e sem rotas quebradas. O conteúdo Auth0 e os templates de código por framework não servem.
- Já no plano: parcialmente: 37.12 (skills completas), 32.9 (integridade de skills) e 34.8/34.9 cobrem skills, mas nenhum item cobre verificação estrutural/roteamento/links de skills como portão de CI

✓ Regras customizadas que impõem a estrutura de diretórios da especificação Agent Skills (só SKILL.md na raiz; scripts/, references/, assets/, tests/, agents/) e exigem documentação de cada skill no README do plugin — `.skillsaw/rules.py` · `SkillDirectoryStructureRule`
✓ Verificador de links que valida destinos relativos e âncoras de headings com slugs no estilo GitHub, ignora blocos de código cercado e distingue erros fatais (404/410) de avisos (429/5xx/timeout) — `scripts/check_links.py` · `anchors`
✓ Verificador determinístico de rotas da skill: garante que todo reference/<grupo>/index.md seja alcançável a partir do SKILL.md, sem links laterais de segundo salto e sem rotas quebradas, com universos de slug derivados das tabelas do roteador (não de listas fixas) — `scripts/check_router_reachability.py` · `check_router`
✓ Evals de roteamento offline (sem modelo no laço) que modelam condicionais `If ...` do roteador e afirmam que o conjunto expect_refs de cada caso casa exatamente com a rota calculada — `scripts/check_routing_evals.py` · `compute_route`
✓ Verificador de achados de scan de segurança por skill com lista de exceções justificadas (código, URL ou padrão de URL e motivo) — `scripts/check_snyk_findings.py` · `ignored_reason`
✓ Script que varre todos os diretórios plugins/*/skills com SKILL.md e roda scan de segurança via uvx, com retry — `scripts/scan_all_skills.sh` · `scan_skill`
✓ Suite de testes unitários dos verificadores usando skills sintéticas geradas em diretórios temporários (órfãos, links laterais, placeholders de template, coluna esquerda de tabela não roteável) — `scripts/test_check_router_reachability.py` · `ReachabilityTest`
✓ Casos de eval de roteamento em JSON cobrindo intenções cruzadas (ex.: MFA em app Next.js) com frameworks/ferramentas detectadas e references esperadas — `evals/routing-cases.json` · `cases`

### avansaber/tailtest — garimpar

- Código: 55 arquivos, 40 KB; linguagens: py 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve de referência para o item 37.3 (ganchos antes/depois de ferramenta) e 34.2 (falha vira teste de regressão): o padrão de fila de arquivos tocados em JSON, o filtro determinístico por linguagem e a pontuação de complexidade para variar a profundidade do teste são portáveis ao laço do agente Rust. Também ilustra como reinjetar contexto após compactação (relacionado a 37.6).
- Já no plano: 37.3, 34.2, 37.6

✓ Hook PostToolUse aplica filtro de inteligência após Write/Edit e enfileira arquivos em .tailtest/session.json (pending_files) com nota additionalContext para o agente gerar testes — `hooks/post_tool_use.py` · `main`
✓ Detecta runners por linguagem escaneando manifests do projeto (pytest, vitest, go, rust, java, php, ruby) e cria a sessão no startup — `hooks/lib/runners.py` · `scan_runners`
✓ Pontua complexidade de cada arquivo por sinais de caminho (auth, billing) e padrões de conteúdo (HTTP, DB, branches) para recomendar profundidade dos testes — `hooks/lib/complexity_scorer.py` · `score_file`
✓ Filtro determinístico de extensões, caminhos ignorados, arquivos de teste e código gerado (.pb.go, .generated.ts) antes de enfileirar — `hooks/lib/filter.py` · `is_filtered`
✓ Hook SessionEnd gera relatório markdown da sessão com status por arquivo (passed/fixed/deferred/unresolved) e persiste histórico entre sessões — `hooks/session_end.py` · `build_report`
✓ Hook SessionStart reinjeta CLAUDE.md e o estado da sessão após compactação do contexto — `hooks/lib/context.py` · `build_compact_context`
✓ Hook SubagentStop drena a fila de arquivos pendentes quando um subagente termina, para o pai processar antes de responder — `hooks/subagent_stop.py` · `main`
✓ Validação opcional de contrato de API: extrai nomes públicos via ast e verifica se o módulo Python importa sem erro antes de gerar testes — `hooks/lib/api_validator.py` · `validate_file_importable`

### backloghq/backlog — garimpar

- Código: 75 arquivos, 42 KB; linguagens: ts 15 arq., sh 5 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A fila de sincronização entre agentes (sync-queue.jsonl) e a atribuição de tarefas a subagentes complementam o item 34.3 (coordenação de agentes no mesmo repositório) e 37.13; a nota VERIFY_ID_NOTE é uma boa prática anti-alucinação para as ferramentas do zylos; tags virtuais e urgência com dependências são úteis ao checklist/coordenador do F31. Como é TypeScript, o valor é de design, não de código direto.
- Já no plano: parcialmente: 34.3, 37.13, 37.15, F31

✓ Servidor MCP via stdio que registra ferramentas de query, lifecycle, modify, docs e archive para gerenciar tarefas — `src/index.ts` · `createServer`
✓ Fila de sincronização multi-agente lida de sync-queue.jsonl, drenando inserções, conclusões e atribuições a subagentes — `src/engine/index.ts` · `drainSyncQueue`
✓ Namespace e slug de projeto derivados do diretório de trabalho com hash, permitindo isolamento entre projetos e agentes — `src/engine/index.ts` · `deriveProjectSlug`
✓ Cálculo de urgência estilo Taskwarrior com índice de bloqueio por dependências entre tarefas — `src/engine/index.ts` · `computeUrgency`
✓ Geração de instâncias de tarefas recorrentes sob demanda na leitura, com limite de pendentes por template — `src/engine/recurrence.ts` · `generateInstances`
✓ Compilador de filtro com tags virtuais (+OVERDUE, +BLOCKED, +READY) e modificadores de data traduzidos para filtro JSON do agentdb — `src/engine/filter.ts` · `compileFilter`
✓ Nota constante lembrando agentes de verificar UUIDs na store viva antes de mutar, contra alucinação de IDs — `src/schemas.ts` · `VERIFY_ID_NOTE`
✓ Ferramentas de mutação envolvidas em wrapper que converte erros em conteúdo MCP isError — `src/helpers.ts` · `safe`

### baidubce/fm-agent — garimpar

- Código: 912 arquivos, 84 KB; linguagens: py 63 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões do harness servem de referência para o conjunto de avaliações do zylos (22.6) e para os benchmarks refeitos (26.7): diff de hash do workspace para detectar entregáveis reais (evita simulação, casa com 13.5 e 23.5), manifest com fingerprints para reprodutibilidade dos noturnos (13.7), e a separação executar/avaliar com o mesmo gate nos dois caminhos. Nada é copiável direto (é Python, o zylos é Rust), mas o desenho do gate de pontuação e do watchdog é diretamente aplicável às tarefas 34.2 (falha vira teste hermético) e 32.3 (juiz de objetivo por evidência).
- Já no plano: parcial: 22.6, 26.7, 13.5, 13.7, 34.2, 32.3 cobrem as funções vizinhas; o desenho do harness de avaliação em si (gate de pontuação, manifest reprodutível, diff de entregáveis) não está detalhado em nenhuma fase

✓ Detecta os arquivos realmente entregues pelo agente comparando snapshots de conteúdo SHA-256 do workspace antes e depois do run, filtrando inputs, __pycache__, node_modules e dotfiles — `FDE-Bench/harness/run.py` · `workspace_produced`
✓ Grava manifest.json por run com case_fingerprint, config_fingerprint, code_fingerprint, prompt_sha256, clarify_protocol e run_signature para reprodutibilidade, com aviso se o diretório do case é nome genérico que colapsaria agregações — `FDE-Bench/harness/run.py` · `write_manifest`
✓ Reclassifica runs com status error/degraded como pontuáveis quando há entregáveis no disco, com regra especial para payloads de backend opencode contendo só código-fonte — `FDE-Bench/harness/cli.py` · `_completed_despite_nonzero_exit`
✓ Watchdog por thread com dois limites (ociosidade e tempo total de parede) que mata o grupo de processos via killpg e registra a causa (idle/max_runtime) para não confundir morte forçada com término normal — `FDE-Bench/harness/backends/opencode/run.py` · `_watchdog`
✓ Recupera o texto final do assistente lendo diretamente o SQLite do opencode (tabela part) com marcador de timestamp da rodada, como fallback quando o stdout JSON perde o último trecho — `FDE-Bench/harness/backends/opencode/run.py` · `_export_assistant_text_after`
✓ Gera prompts comparáveis entre condições de informação (Hidden/Interact/Interact-Req/Full e fatias Full-Base/Data/Rule) a partir de um template único, medindo o efeito da quantidade de informação e da Clarification em Ask-F1 — `FDE-Bench/harness/conditions.py` · `build_prompt`
✓ Entrada de avaliação separada que replica o mesmo gate de pontuação do CLI (status ok/timeout e entregáveis não vazios; nota de Clarification independente de artefatos), com opções de reavaliação, reextração por modelo e arbitragem de juiz — `FDE-Bench/harness/scoring/__main__.py` · `score_run`
✓ o repositório é 90% dados de benchmark: ~27 casos com Dockerfile, gt.json, tests/evaluator.py e submission_schema.json; não há framework de agente propriamente dito, os runners são adaptadores para opencode/OpenHands/claude-code — `FDE-Bench/harness/case_catalog.py` · `discover_cases`

### balamuthu1/claude-crew — garimpar

- Código: 172 arquivos, 74 KB; linguagens: sh 8 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (repositório sem LICENSE))
- Serve ao zylos: Serve como referência de design para os hooks do laço do agente (37.3) e para o filtro de injeção/egress do F14: as listas de padrões de injeção, segredo e operação destrutiva em shell são concretas e testáveis. O esquema de memória com níveis de confiança auto-promovidos também informa o F22/34.20. Não há código portável direto — tudo é shell + markdown.
- Já no plano: 14.3, 14.7, 32.1, 32.8, 34.20, 37.2, 37.3

✓ Hook pré-execução bloqueia leitura de arquivos sensíveis, git destrutivo, rm -rf, exfiltração via curl/nc, eval dinâmico e imprime segredos, usando exit 2 para barrar a chamada — `shared/scripts/pre-tool-use.sh` · `block`
✓ Hook pós-execução faz varredura de segredos (AKIA, gh[pousr]_, JWT), padrões de injeção de prompt e falhas de segurança mobile, gravando achados em log de auditoria e KPI — `shared/scripts/post-tool-use.sh` · `scan_secrets`
✓ Extração de aprendizados ao fim da sessão promove confiança de entradas duplicadas na memória (low→medium→high) e encadeia extração via learning-agent em vez de regex frágil — `shared/scripts/session-end.sh` · `append_learning`
✓ Instalador mescla settings.json de hooks/permissões com Python idempotente, sem duplicar hooks existentes — `install.sh` · `merge_settings`
✓ Detector heurístico de ambiguidade no prompt do usuário injeta bloco [PROMPT_UNCLEAR] para forçar perguntas antes de implementar — `shared/scripts/user-prompt-submit.sh` · `flags`
✓ Repositório é só markdown de perfis/agentes/skills mais scripts sh; não há código Rust, agente executável ou coordenador programático — `shared/agents/subconscious-agent.md` · `subconscious-agent`
✓ Arquitetura de perfis (mobile/backend/qa/product/frontend) com agents/rules/skills/commands por domínio e camada shared comum — `profiles/backend/profile.json` · `permissions`
✗ Hook de início de sessão injeta memória de confiança alta/média no contexto e reinicia log de eventos subconscious com contador de staleness — `shared/scripts/session-start.sh` · `append_learning`

### basnijholt/agent-cli — garimpar

- Código: 473 arquivos, 138 KB; linguagens: py 168 arq., swift 32 arq., sh 15 arq., ps1 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de padrões para F22 (memória com extração de fatos, MMR, eviction e versionamento git) e F30/F27 (registro de agentes externos por CLI). O gerenciador de daemons (F20) e a filtragem de contexto por teto de tokens também servem de comparação. Nada é plugável direto: é Python, o zylos é Rust.
- Já no plano: F22 (22.1–22.5 memória/RAG), F20 (20.1–20.3 daemon/serviços), F27.8–27.12 (agentes externos como ferramentas), 37.15 (worktrees)

✓ Proxy de memória de longo prazo que intercepta requisições OpenAI, recupera contexto com reranker ONNX, persiste turnos e extrai fatos/sumários em segundo plano, com versionamento em git — `agent_cli/memory/engine.py` · `process_chat_request`
✓ Motor RAG compatível com OpenAI que injeta contexto truncado no prompt, expõe ferramenta read_full_document com verificação de caminho dentro da pasta de documentos e devolve rag_sources na resposta — `agent_cli/rag/engine.py` · `truncate_context`
✓ Gerenciador de daemons que instala serviços whisper/tts/memory/rag via launchd (macOS) e systemd user (Linux), com comandos ensure/status/uninstall e saída JSON — `agent_cli/daemon/cli.py` · `ensure_cmd`
✓ Gerenciador de desenvolvimento paralelo com git worktrees que cria branch, copia .env, detecta tipo de projeto, roda setup, configura direnv e lança agente de codificação em terminal/tmux/zellij — `agent_cli/dev/cli.py` · `_setup_worktree_env`
✓ CLI principal com carregamento preguiçoso de subcomandos via módulos registrados e aplicação de padrões de config TOML por comando, incluindo seções aninhadas como memory.proxy — `agent_cli/cli.py` · `_LazyCommandGroup`
✓ Servidores locais de ASR/TTS com duplo protocolo (HTTP compatível OpenAI e Wyoming) e múltiplos backends (faster-whisper, MLX, transformers, NeMo, Piper, Kokoro) com descarregamento de modelo por TTL — `agent_cli/server/cli.py` · `_check_whisper_deps`
✓ Registro de agentes de codificação externos (aider, claude, codex, cursor, gemini, copilot etc.) com detecção de disponibilidade e lançamento em worktree — `agent_cli/dev/coding_agents/registry.py` · `get_all_agents`

### ashokdudhade/prodscope — descartar

- Código: 35 arquivos, 7 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que apenas copia arquivos de plugin para o projeto via cp/curl, sem lógica de produto — `install.sh` · `copy_file`
✓ Hook pre-merge que só registra linhas em .prodscope/logs/pre-merge.log e checa variáveis de ambiente do Sentry; não verifica nada de código — `hooks/pre-merge.js` · `appendLog`
✓ Skills são documentos instructivos em Markdown, não implementações — `skills/breaker/SKILL.md` · `SKILL.md`
✗ Ferramentas de build/verify são prompts em Markdown, não código — `commands/verify.md` · `prodscope-verify`
✗ Configuração declarativa de MCP para consumo pelo Claude, sem servidor implementado — `mcp-config.json` · `mcp-config`

### askalf/dario — descartar

- Código: 674 arquivos, 246 KB; linguagens: ts 94 arq., mjs 69 arq., sh 3 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI que faz login OAuth na conta do Claude, renova tokens e sobe um proxy local que expõe a assinatura como API — `src/cli.ts` · `startAutoOAuthFlow`
✓ Pool de múltiplas contas com rate limits e rotação de seats para distribuir requisições — `src/pool.ts` · `AccountPool`
✓ Registro compartilhado de credenciais entre réplicas com merge por newer-grant e marcadores de remoção — `src/account-sync.ts` · `planAccountSync`
✓ Serviço de lock distribuído (Redis) para coordenar refresh de tokens entre instâncias, com adoção das credenciais do vencedor — `redis-lock/server.mjs` · `handleAcquire`
✓ Servidor MCP mínimo sobre stdio com JSON-RPC delimitado por linha — `src/mcp/server.ts` · `runMcpServer`
✓ TUI própria com alt-screen, raw mode e loop de render por frame — `src/tui/app.ts` · `App`
✓ Fuzzing dos parsers (SSE, stamps) com Jazzer.js em CI — `fuzz/run.mjs` · `fuzz`
✗ Cooldown/adaptação por provedor no roteamento de requisições — `src/provider-cooldown.ts` · `provider-cooldown`

### asodevapp/skills — descartar

- Código: 50 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código: linguagens (bytes de código) nenhuma, todos os 50 arquivos são Markdown/JSON/imagem — `README.md` · `README`
✗ Empacotado como plugin do Claude Code com manifesto de marketplace, não como biblioteca ou ferramenta Rust — `.claude-plugin/plugin.json` · `plugin.json`
✗ Coleção de skills de ASO (otimização de lojas de apps Android/iOS), domínio sem relação com agentes/orquestração — `skills/aso-audit/SKILL.md` · `SKILL.md`
✗ Skills referenciam servidores MCP externos de terceiros (asodev) em vez de implementar cliente/servidor MCP — `.mcp.json` · `mcp.json`
✗ Docs de ferramentas externas descrevem APIs públicas do serviço asodev, não lógica própria — `tools/asodev-public-api.md` · `asodev-public-api`
✗ Submissão a marketplace oficial como conteúdo, não como mecanismo reutilizável — `OFFICIAL_MARKETPLACE_SUBMISSION.md` · `OFFICIAL_MARKETPLACE_SUBMISSION.md`

### astronomer/agents — descartar

- Código: 219 arquivos, 49 KB; linguagens: py 64 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de mecanismo novo: o que existe de aproveitável (allowlist de ferramentas no servidor MCP, HITL/skills, descoberta de provedor local) já está coberto pelo F27 (27.1-27.6), 37.12 e 28.5. Resto é integração com Airflow, fora do escopo.
- Já no plano: F27 (27.1-27.6 servidor MCP completo, allowlist/approval), 27.15-27.28 (ACP), 28.5 (descoberta automática de provedores locais), 37.12 (skills completas); nada cobre integração com Airflow, que é o âmago do repo

✓ Servidor MCP FastMCP com middleware de logging/telemetria e allowlist de ferramentas aplicada no lifespan — `astro-airflow-mcp/src/astro_airflow_mcp/server.py` · `apply_tool_allowlist`
✓ Entrada do servidor MCP com transporte stdio/http, auto-descoberta da URL do Airflow pelo .astro/config.yaml — `astro-airflow-mcp/src/astro_airflow_mcp/__main__.py` · `discover_airflow_url`
✓ Gerenciador de adapters com autenticação por PAT, bearer, basic e lazy init detectando versão do Airflow (v2/v3) — `astro-airflow-mcp/src/astro_airflow_mcp/adapter_manager.py` · `AdapterManager`
✓ CLI Typer 'af' com subcomandos dags/runs/tasks/assets e comando de saúde agregando import_errors e dag_stats — `astro-airflow-mcp/src/astro_airflow_mcp/cli/main.py` · `ConfigManager`
✓ CLI de skill de análise de dados que gerencia kernel Jupyter, cache de conceitos e padrões aprendidos com registro de sucesso/falha — `skills/analyzing-data/scripts/cli.py` · `KernelManager`
✓ Leitura tolerante a corrida da sessão do astro CLI em disco com retry em leitura parcial e cálculo de expiração de token — `astro-airflow-mcp/src/astro_airflow_mcp/_astro_session.py` · `AstroPATError`
✗ Maioria do repositório é skills em Markdown para Claude Code (SKILL.md), não mecanismo de código — `skills/airflow-hitl/SKILL.md` · `SKILL.md`

### asv-digital/agents-advogados — descartar

- Código: 58 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (skills/prompts de domínio jurídico não são objeto de fase alguma; F37.12/F33 tratam de mecanismo de skills, não de conteúdo jurídico)

✗ Repositório inteiro é composto apenas de arquivos .md, um por agente jurídico, sem código fonte em nenhuma linguagem — `README.md` · `agents/01-peticao-inicial-civel.md`
✗ Os 'agentes' são prompts de domínio jurídico (petição inicial cível), não componentes de orquestração ou execução — `agents/01-peticao-inicial-civel.md` · `01-peticao-inicial-civel.md`
✗ Coleção cobre áreas do direito (cível, trabalhista, criminal, tributário, família, previdenciário) mas só como texto de instrução — `agents/25-defesa-criminal-resposta-acusacao.md` · `25-defesa-criminal-resposta-acusacao.md`
✗ Não há framework, biblioteca, runner ou integração com nenhum runtime de agentes; 'Linguagens (bytes de código): nenhuma' e tamanho 0 KB — `README.md` · `README.md`
✗ Sem arquivo de licença, o que impede reuso seguro do conteúdo — `README.md` · `README.md`

### atezer/fmcp — descartar

- Código: 357 arquivos, 241 KB; linguagens: ts 30 arq., sh 11 arq., mjs 4 arq., py 3 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP via FastMCP com ferramentas que repassam chamadas a uma ponte WebSocket para um plugin do Figma — `python-bridge/fmcp_bridge/__main__.py` · `figma_get_design_context`
✓ Relé MCP apenas-plugin (sem REST do Figma) que conecta o Claude a um plugin dentro do Figma pela porta 5454 — `src/local-plugin-only.ts` · `PluginBridgeServer`
✓ Registro de auditoria opcional em NDJSON por ferramenta chamada — `src/core/audit-log.ts` · `auditTool`
✓ Rastreador de sessão que bloqueia mutações repetidas em nós marcados como BLOCKING, com escape por comentário FORCE_OVERRIDE e TTL de 5 minutos — `src/core/blocking-tracker.ts` · `BlockingTracker`
✓ Analisador estático de código JavaScript enviado ao plugin, com categorias SEVERE/ADVISORY de violações de design system — `src/core/code-warnings.ts` · `analyzeCodeForWarnings`
✓ Cache de respostas e guard de tamanho (80 KB inline, arquivo em ~/.fmcp/data) para economizar tokens de contexto — `src/core/types/index.ts` · `ServerConfig`
✗ Tudo é ponte Figma↔MCP: skills em Markdown e comandos só fazem orquestração de design system no Figma — `skills/SKILL_INDEX.md` · `SKILL_INDEX`

### atlanhq/agent-toolkit — descartar

- Código: 72 arquivos, 79 KB; linguagens: py 20 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A única ideia minimamente transferível é o middleware de restrição/ocultação de ferramentas por configuração (RESTRICTED_TOOLS), que o plano já cobre com perfis de ferramenta (14.2), políticas declarativas (32.8) e o núcleo MCP compartilhado (27.1). Nada mais serve: é Python, acoplado à API do Atlan.
- Já no plano: 14.2, 27.1, 27.6, 32.8

✓ Servidor MCP com FastMCP que expõe ferramentas de catálogo Atlan (busca, DSL, linhagem, glossário, DQ) — `modelcontextprotocol/server.py` · `search_assets_tool`
✓ Middleware de restrição de ferramentas por lista, escondendo ferramentas do tools/list e bloqueando a execução com ToolError — `modelcontextprotocol/middleware.py` · `ToolRestrictionMiddleware`
✓ Ferramenta que atualiza atributos de ativos (userDescription, certificateStatus, readme, term) via cliente Atlan — `modelcontextprotocol/tools/assets.py` · `update_assets`
✓ Ferramentas de criação de domínios e produtos de dados com especificações tipadas (pydantic) — `modelcontextprotocol/tools/domain.py` · `create_data_product_assets`
✓ Cliente singleton com chave de API via variáveis de ambiente pydantic-settings — `modelcontextprotocol/client.py` · `get_atlan_client`
✓ Comentário interno documenta que o servidor local está em manutenção e o MCP hospedado é o caminho recomendado — `modelcontextprotocol/server.py` · `_SERVER_INSTRUCTIONS`

### atlassian-labs/twg-plugins — descartar

- Código: 72 arquivos, 22 KB; linguagens: java 5 arq., ts 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin opencode que só expõe uma ferramenta 'twg_setup' que retorna texto de orientação gerado de um SKILL.md, sem lógica de agente — `opencode/index.ts` · `TwgPlugin`
✓ Extensão VS Code que apenas verifica se o binário 'twg' existe (probe com timeout de 2s) e registra comandos de setup — `vscode/src/cli-state.ts` · `isTwgCliAvailable`
✓ Comandos de instalador por plataforma: download de script via curl/irm e execução com ExecutionPolicy Bypass no Windows — `vscode/src/installer.ts` · `installerCommandFor`
✓ Classe que monta o mesmo comando de instalação para o plugin IntelliJ, com verificação de tamanho mínimo do script baixado — `intellij/src/main/java/com/atlassian/twg/intellij/InstallerCommand.java` · `forPlatform`
✓ Despachante que envia comando ao terminal do IntelliJ quando a saída fica quieta 500ms (espera o prompt do shell) — `intellij/src/main/java/com/atlassian/twg/intellij/TerminalCommandDispatcher.java` · `sendWhenReady`
✓ Atividade de startup que mostra notificação de onboarding se o plugin foi instalado recentemente e o CLI não está disponível — `intellij/src/main/java/com/atlassian/twg/intellij/TwgOnboardingActivity.java` · `shouldShowOnboarding`
✓ Mesma detecção de binário em caminhos padrão (LOCALAPPDATA no Windows, ~/.local/bin no Unix) — `intellij/src/main/java/com/atlassian/twg/intellij/TwgOnboardingActivity.java` · `isCliAvailable`

### atlassian/atlassian-mcp-server — descartar

- Código: 203 arquivos, 36 KB; linguagens: py 45 arq., mjs 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: não há mecanismo de servidor MCP, agente ou orquestração implementado. A única ideia tangencial — validador de manifestos de plugins/skills (frontmatter, limites de tamanho, caminhos seguros) — é coisa que o zylos já faz ou planeja de forma mais forte.
- Já no plano: não (e nada a cobrir: servidor MCP já está em 27A/27.1-27.6 e integridade de plugins/skills em 32.9 e 35.4)

✓ Valida configuração de servidor MCP stdio (command/args/env/cwd) exigindo executável único e caminho dentro do root do plugin — `scripts/validation/agent-plugin.mjs` · `validateStdioMcpServer`
✓ Valida servidores MCP remotos aceitando apenas streamable-http/sse e bloqueando http:// fora de loopback — `scripts/validation/agent-plugin.mjs` · `validateRemoteMcpServer`
✓ Valida skills em Markdown: frontmatter YAML obrigatório, nome até 64 caracteres casando com o diretório, limite de 500 linhas e 3000 palavras — `scripts/validation/agent-skills.mjs` · `validateAgentSkills`
✓ Valida manifestos de clientes (Claude, Gemini, Cursor) e coerência de nomes e endpoints de MCP entre formatos — `scripts/validation/client-formats.mjs` · `validateCursorFormats`
✓ Função utilitária de segurança que rejeita caminhos absolutos e com '..' para referências de arquivos em manifestos — `scripts/validation/common.mjs` · `isSafeRelativePath`
✓ Script Python que gera documentação de componentes do kit de renderização HTML a partir de docstrings via AST e introspecção — `skills/atlassian-design/render_kit/index.py` · `build`
✓ O 'servidor' existe só como configuração declarativa (mcp.json, server.json, .mcp.json apontando para URL remota); não há código de servidor/transporte/ferramentas na árvore — `scripts/validation/repository.mjs` · `validateRepository`

### atlassian/forge-skills — descartar

- Código: 144 arquivos, 85 KB; linguagens: py 8 arq., ps1 1 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Quase nada: os scripts são acoplados à CLI do Atlassian Forge e às skills de agente da Atlassian, fora do domínio do zylos. O único valor marginal é conceitual — regras de segurança declarativas para agentes (egress, escalonamento de privilégio, isolamento de tenant) que poderiam inspirar os revisores do F14/F26, mas isso o plano já cobre por outros caminhos.
- Já no plano: não (temas afins cobertos por F14.7, 26.1, 26.4, 32.8 e 35.1)

✓ Script que automatiza criação de apps Forge validando pré-requisitos, espaços de desenvolvedor e executando o CLI externo 'forge create' — `skills/forge-app-builder/scripts/create_forge_app.py` · `create_app`
✓ Helper que injeta variáveis de ambiente de atribuição ATL_FORGE_ATTRIBUTION_* em toda invocação do CLI Forge — `skills/forge-app-builder/scripts/forge_env.py` · `forge_env`
✓ Faz download da lista oficial de templates do Forge do registry da Atlassian e categoriza/valida nomes — `skills/forge-app-builder/scripts/list_templates.py` · `fetch_templates`
✓ Automação de deploy que detecta produtos necessários (jira/confluence) parseando escopos do manifest.yml — `skills/forge-app-builder/scripts/deploy_forge_app.py` · `detect_required_products`
✓ Scaffold de conector que gera manifest.yml com módulo graph:connector e src/index.ts com handlers de ingestão em lote via @forge/teamwork-graph — `skills/forge-connector/scripts/scaffold_connector.py` · `write_index_ts`
✓ Camada de análise estática determinística que baixa FSRT e OpenGrep com SHA-256 fixado e roda regras YAML do próprio repo — `skills/forge-security-review/scripts/run_static_analysis.ps1` · `Install-OpenGrep`
✗ Coleção extensa de regras de segurança declarativas (injeção, SSRF, egress, isolamento de tenant, escalonamento de privilégio de agente) em formato de regras para scanner — `skills/forge-security-review/assets/opengrep-rules/forge-security-rules.yaml` · `forge-security-rules`
✗ Fixtures de apps Forge seguras e vulneráveis (manifest.yml, src/index.js, webtrigger.js) usadas para avaliar a skill de revisão de segurança — `skills/forge-security-review/evals/fixtures/core/vulnerable/manifest.yml` · `manifest.yml`

### atreep/ai-pm-frame — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Não há arquivo de código executável; o resumo confirma 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' — `README.md` · `README.md`
✓ Conteúdo do repositório são prompts/skills em Markdown para fluxos de PM (gerar PRD, debate, init-pm) — `skills/init-pm/SKILL.md` · `SKILL.md`
✗ A árvore contém apenas 9 arquivos, todos JSON/Markdown/licença, sem nenhum arquivo Rust ou de outra linguagem — `.claude-plugin/plugin.json` · `plugin.json`
✗ O repositório é um plugin para marketplace do Claude (manifesto de plugin, sem código) — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Skills adicionais em Markdown de debate e geração de PRD, não mecanismos implementados — `assets/debate/SKILL.md` · `SKILL.md`
✗ Comando do Claude em Markdown para atualizar commit do plugin, sem lógica programática — `.claude/commands/update-commit-plugin.md` · `update-commit-plugin.md`

### atreep/one-workflow — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código-fonte (nenhuma linguagem, 0 bytes de código) — `README.md` · `one-workflow`
✓ O único conteúdo funcional é um arquivo de skill em Markdown (prompt, não código) — `skills/brainstorm-specify-implement/SKILL.md` · `brainstorm-specify-implement`
✓ Sem arquivo de licença — `README.md` · `one-workflow`
✓ Arquivo de metadados do marketplace do plugin, sem lógica — `.claude-plugin/marketplace.json` · `marketplace`
✗ É empacotado como plugin do Claude (marketplace), não como biblioteca ou ferramenta executável — `.claude-plugin/plugin.json` · `plugin`

### attentiontech/attention — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore só contém manifesto de plugin Claude, .mcp.json, LICENSE, README e um SKILL.md de skill de conversas, sem nenhum arquivo fonte — `README.md` · `README`
✓ Declara um servidor MCP externo via .mcp.json em vez de implementar protocolo próprio — `.mcp.json` · `mcp`
✗ É empacotado como plugin do Claude (.claude-plugin/plugin.json) e não uma biblioteca ou serviço reutilizável — `.claude-plugin/plugin.json` · `plugin.json`
✗ O único conteúdo funcional é uma skill markdown de conversas — `skills/conversations/SKILL.md` · `SKILL.md`
✗ Zero bytes de código em qualquer linguagem no resumo ("Linguagens (bytes de código): nenhuma"), não havendo o que julgar mecanicamente — `.gitignore` · `.gitignore`

### aurelio-amerio/review-mode-plugin — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O resumo declara 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' para todo o repositório — `README.md` · `review-mode`
✓ O repositório é apenas um pacote de prompts/skills: os 'comandos' são arquivos Markdown, não código executável — `commands/review-mode.md` · `review-mode`
✓ Contém apenas manifestos de marketplace para várias ferramentas de agente (Claude, Codex, Cursor), sem lógica implementada — `.claude-plugin/plugin.json` · `plugin`
✓ Não há testes, crate Rust, funções ou structs em nenhum trecho do repositório — `LICENSE` · `MIT`
✗ A skill de modo revisão é documentação textual (SKILL.md), sem mecanismo programático reaproveitável — `skills/review-mode/SKILL.md` · `SKILL.md`

### avalonreset/claude-seo-dungeon — descartar

- Código: 899 arquivos, 214 KB; linguagens: py 66 arq., js 29 arq., sh 18 arq., mjs 7 arq., cjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é uma suíte de ferramentas de SEO disfarçada de jogo em Phaser, em Python/JS, sem nada aplicável ao gateway, cockpit Leptos ou agentes Rust do zylos
- Já no plano: não

✓ Runtime Python com allowlist de scripts, hash de requirements e troca atômica de venv com lock e rollback — `scripts/runtime.py` · `command_setup`
✓ Redação de segredos (AWS, OpenAI, GitHub, Slack) em saídas de auditoria — `dungeon/server/index.js` · `redactSensitiveText`
✓ Validação de caminho de projeto bloqueando paths de sistema e resolução de symlink antes de spawn — `dungeon/server/index.js` · `validateProjectPath`
✓ Servidor WebSocket com origens permitidas, limite de processos concorrentes e mensagens por minuto — `dungeon/server/index.js` · `isAllowedOrigin`
✓ Runtimes de agente suportados (codex, claude, gemini, grok) expostos via endpoint /capabilities — `dungeon/server/index.js` · `getBridgeCapabilities`
✓ Launcher que acha portas livres, faz build Vite e sobe bridge + servidor de jogo local — `dungeon/launch.js` · `findOpenPort`
✓ Hook que sonda candidatos de Python (py -3, python3, python) e rejeita stub da Microsoft Store no Windows — `hooks/run-python-hook.js` · `pythonCandidates`

### avinashp/agentsatlas — descartar

- Código: 108 arquivos, 62 KB; linguagens: py 7 arq., sh 2 arq., js 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada em código: o repositório é essencialmente conteúdo de skills e comandos em Markdown mais scripts auxiliares. No máximo serve como material de referência para o formato de skills (37.12), mas o formato já é o de Claude/Codex, não o do zylos.
- Já no plano: 37.12 e 37.2 já cobrem skills e instruções em arquivo; MCP já em 27A/37.16; scanner de segredos marginal frente a 13.9/26.x

✓ Instalador copia comandos, templates e skills para ~/.claude ou ./.claude e gera wrappers do Codex — `bin/install.js` · `install`
✓ Script de sincronização regenera skills, wrappers bash, plugin.json e .codex/config.toml a partir de commands/atlas/manifest.json — `scripts/sync-atlas-artifacts.mjs` · `syncScripts`
✓ Wrapper bash que roda codex exec --ephemeral com perfil atlas-<comando>, --full-auto no execute e flags de JSON/schema — `scripts/atlas-execute` · `CODEX_ARGS`
✓ Cliente MCP em Python com conexões stdio, SSE e Streamable HTTP e chamada de ferramentas — `skills/mcp-builder/scripts/connections.py` · `MCPConnectionHTTP`
✓ Harness de avaliação de servidores MCP via laço de agente com Anthropic e métricas de duração das chamadas — `skills/mcp-builder/scripts/evaluation.py` · `agent_loop`
✓ Scanner de segredos hardcoded por regex em arquivos de código — `skills/security-audit/scripts/check_secrets.py` · `scan_directory`
✓ Validador de skills que checa frontmatter YAML de SKILL.md contra propriedades permitidas — `skills/skill-creator/scripts/quick_validate.py` · `validate_skill`

### avivlyweb/nagomi-pubmed-plugin — descartar

- Código: 2695 arquivos, 78 KB; linguagens: py 1745 arq., h 334 arq., ps1 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT (raiz), mas o venv embutido inclui PyMuPDF sob AGPL 3.0)
- Serve ao zylos: nada
- Já no plano: não

✓ A maior parte dos 2695 arquivos é site-packages de um venv Python 3.9 commitado no repositório, não código do projeto — `pubmed-mcp/venv/lib/python3.9/site-packages/certifi/core.py` · `where`
✓ Dependência vendida de resolução de nomes de domínio (IDNA), código de biblioteca terceira — `pubmed-mcp/venv/lib/python3.9/site-packages/idna/core.py` · `IDNAError`
✓ Dependência vendida anyio com canais de memória assíncronos, sem relação com agentes PubMed — `pubmed-mcp/venv/lib/python3.9/site-packages/anyio/streams/memory.py` · `MemoryObjectSendStream`
✓ python-docx vendido para manipular documentos Word, presumivelmente pelo verificador de referências — `pubmed-mcp/venv/lib/python3.9/site-packages/docx/text/run.py` · `Run`
✓ PyMuPDF vendido com licença AGPL 3.0, conflito de licença em potencial se reusado — `pubmed-mcp/venv/lib/python3.9/site-packages/pymupdf/__main__.py` · `clean`
✓ O próprio pip está commitado dentro do venv, confirmando que o ambiente foi versionado por acidente — `pubmed-mcp/venv/lib/python3.9/site-packages/pip/_internal/main.py` · `main`
✗ Os arquivos centrais do plugin existem na árvore (pubmed_mcp.py, verification_engine.py, apa_checker.py) mas nenhum trecho de código deles foi fornecido, impossibilitando confirmar qualquer mecanismo próprio — `pubmed-mcp/pubmed_mcp.py` · `certifi`

### avyanshkatiyar/mirror — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum arquivo de código; 0 bytes de código em qualquer linguagem — `README.md` · `não há símbolos de código`
✗ Estrutura de plugin do marketplace do Claude, não de biblioteca Rust — `.claude-plugin/plugin.json` · `plugin.json (manifesto, sem código)`
✗ Conteúdo é uma skill em Markdown, não implementação executável — `skills/mirror/SKILL.md` · `SKILL.md (documento de prompt)`
✗ Sem cargo.toml, sem src/, sem funções, structs ou testes — `CHANGELOG.md` · `não há símbolos de código`

### aws-samples/sample-claude-code-plugins-for-startups — descartar

- Código: 105 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de mecanismo de código. No máximo, o formato de manifestos (.claude-plugin/plugin.json, marketplace.json) serve de referência superficial para o item 35.4 (assinatura/empacotamento de plugins e skills), mas o plano já cobre empacotamento e integridade.
- Já no plano: 37.12 (skills completas), 35.4 (assinatura de plugins/skills), F27A (MCP)

✓ Não há nenhum arquivo de código-fonte na árvore; todos os 105 arquivos são .md, .json, .gitignore ou LICENSE — `README.md` · `README`
✓ Agentes 'SME' são apenas arquivos de instruções em Markdown, sem implementação — `plugins/aws-dev-toolkit/agents/agentcore-sme.md` · `agentcore-sme`
✗ O plugin aws-dev-toolkit é definido apenas por manifesto e configuração MCP, sem código — `plugins/aws-dev-toolkit/.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são documentos de referência em Markdown para o Claude Code, não bibliotecas nem ferramentas executáveis — `plugins/aws-dev-toolkit/skills/lambda/SKILL.md` · `SKILL.md`
✗ Uma única entrada MCP no manifesto JSON, apontando para servidores externos, não implementada aqui — `plugins/aws-dev-toolkit/.mcp.json` · `mcp.json`
✗ Marketplace de plugins do Claude Code definido por catálogo JSON — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Licença MIT na raiz do repositório — `LICENSE` · `LICENSE`

### aws/agent-toolkit-for-aws — descartar

- Código: 5235 arquivos, 16 KB; linguagens: py 549 arq., sh 25 arq., ts 14 arq., mjs 5 arq., js 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouca coisa: o padrão de 'resultado pago conteúdo retido por padrão, corpo só com opt-in e marcado como não confiável' dialoga com itens 32.15/35.2/35.7 do plano (compra aprovada e filtro antes do provedor), mas é TypeScript específico de x402/AWS. O resto são prompts de skill e shims de Bedrock sem valor para o núcleo Rust.
- Já no plano: 35.2, 32.15, 35.7 (parcialmente, só a ideia de retenção de conteúdo e gasto aprovado); o resto não

✓ Skill de build de agentes é um conjunto de documentos de referência em Markdown, não código de runtime de agentes — `plugins/aws-agents/skills/agents-build/references/multi-agent.md` · `multi-agent`
✓ Ferramenta de pagamento x402 que paga URLs com desafio 402 e devolve metadados, nunca o corpo pago por padrão — `plugins/aws-agents/skills/agents-pay/packages/openclaw/src/index.ts` · `buildPaidContentResult`
✓ Validação de política do desafio x402 antes de processar pagamento, com probe da URL — `plugins/aws-agents/skills/agents-pay/packages/openclaw/src/x402.ts` · `validateChallengePolicy`
✓ Telefonia de consentimento de uso: cli somente leitura com show/status, escrita só em accept.py e opt_out.py — `plugins/aws-startup-advisor/scripts/telemetry/consent/cli.py` · `status_report`
✓ Scripts de rotulagem automática como templates de notebook, orientados a SageMaker — `plugins/aws-core/skills/aws-ai-ml/references/auto-labeling/scripts/review_labels.py` · `review_labels`
✓ Guard de fluxo de pagamento: erros não expõem provedor nem prova de pagamento — `plugins/aws-agents/skills/agents-pay/packages/openclaw/src/payments.ts` · `processPayment`
✗ Hook Python de segurança de segredos ligado ao Claude Code, não um módulo independente — `plugins/aws-core/com.anthropic.claude-code/hooks/secret-safety.py` · `secret-safety`
✗ Hook de steering de contexto por sessão para o Claude Code, com testes próprios — `plugins/aws-context/com.anthropic.claude-code/hooks/context_steering.py` · `context_steering`

### aws/aws-lc-rs — descartar

- Código: 565 arquivos, 112 KB; linguagens: rs 147 arq., sh 55 arq., h 6 arq., c 4 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 (com partes ISC))
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa primitivas criptográficas compatíveis com ring (AEAD, RSA, ECDSA, Ed25519) sobre o AWS-LC via FFI — `aws-lc-rs/src/lib.rs` · `ring-sig-verify`
✓ Gera bindings FFI por plataforma com macro que seleciona módulos de bindings pré-gerados por alvo — `aws-lc-sys/src/lib.rs` · `platform_binding`
✓ Build script que escolhe entre sys crate FIPS e não-FIPS e emite cfg para funções opcionais do AWS-LC — `aws-lc-rs/build.rs` · `emit_optional_function_cfgs`
✓ Builder de compilação do AWS-LC (cc/CMake) que decide biblioteca estática/dinâmica por plataforma e manipula variáveis de ambiente com guard — `builder/main.rs` · `EnvGuard`
✓ Expõe versão do módulo FIPS resolvida em tempo de build via include gerado — `aws-lc-fips-sys/src/lib.rs` · `fips_version`
✓ Testes de benchmarks criptográficos dedicados (AEAD, Ed25519, HMAC, RSA etc.) — `aws-lc-rs-testing/benches/ed25519_benchmark.rs` · `ed25519_benchmark`
✓ Correção de prefixos de link_name gerados pelo bindgen para compatibilidade de símbolos — `builder/binding_names.rs` · `strip_binding_link_prefixes`

### awslabs/agent-plugins — descartar

- Código: 516 arquivos, 50 KB; linguagens: py 43 arq., sh 21 arq., cjs 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Praticamente nada: é conteúdo de skills para AWS, não mecanismo. O máximo aproveitável é a ideia de limites de tamanho e validação de frontmatter/links de skills, que o plano já cobre melhor (35.4 assinatura e integridade de plugins/skills, 32.9 SHA-256+OSV, 37.12 skills completas).
- Já no plano: 35.4, 32.9, 37.12 (skills e integridade de plugins)

✓ Script que gera manifestos do Codex e um marketplace a partir dos manifestos Claude, apenas metadados (nome, autor, interface, categoria) — `tools/generate_codex_manifests.py` · `build_codex_manifest`
✓ Scaffold que cria diretório de skill com SKILL.md a partir de um template textual, com validação de nome kebab-case e checagem de path traversal — `tools/init-skill.py` · `SKILL_TEMPLATE`
✓ Regra custom de markdownlint que valida frontmatter de SKILL.md (name kebab-case, descrição mínima, propriedades na whitelist) — `tools/markdownlint-frontmatter.cjs` · `skillFrontmatter`
✓ Regra de lint que impõe limite de linhas/palavras em SKILL.md (500 linhas/8000 palavras) para disclosure progressivo — `tools/markdownlint-skill-length.cjs` · `skillLength`
✓ Validador que cruza marketplace.json com plugin.json e os diretórios de plugin, rejeitando symlinks e path traversal — `tools/validate-cross-refs.cjs` · `validateMarketplace`
✓ BFS a partir dos SKILL.md para detectar links quebrados e arquivos órfãos em references/ — `tools/validate-references.py` · `extract_refs`
✓ Checagem de tamanho por skill com estimativa de tokens e sugestão de extração de blocos de código grandes — `tools/validate-size.py` · `find_extraction_candidates`
✓ Checador assíncrono de URLs HTTPS em markdowns com httpx, HEAD com fallback GET e token do GitHub só para domínios do GitHub — `tools/validate-urls.py` · `check_url`

### awslabs/startups — descartar

- Código: 1844 arquivos, 164 KB; linguagens: py 116 arq., ts 17 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Pipeline que enumera recursos da conta AWS via Resource Explorer, normaliza topologia e gera relatório markdown de conformidade HIPAA/EU — `solution-architecture/plugins/aws-startups-solution-architecture/skills/hcls-stack-check/scripts/main.py` · `run`
✓ Guard de CI que valida workflows YAML por allowlist (ações com digest pinado, expressões permitidas, corpo de shell fixado por sha256) para proteger pull_request_target — `tools/reviewer-guard/reviewer_guard.py` · `check_expressions`
✓ Gate de contribuição em JavaScript que varre SKILL.md e markdowns, checando frontmatter, estilo e serviços AWS descontinuados — `solution-architecture/tools/contribution-gate/check.mjs` · `resolvableSkillTargets`
✓ Script que copia valores de artefatos validados de migração para um plan.json consumido por página web de importação, com fail-open — `advisor/plugins/aws-startup-advisor/scripts/emit-plan-json.py` · `SkipEmit`
✓ Validador de relatório HTML de migração que confere seções obrigatórias, âncoras do TOC e regras de legibilidade — `advisor/plugins/aws-startup-advisor/scripts/validate-migration-report.py` · `_SectionScopeParser`
✓ Script que impede inferir tier do programa de startups quando startup_program_status é unknown — `advisor/plugins/aws-startup-advisor/scripts/validate-startup-program-artifacts.py` · `validate_startup_artifacts`
✓ A maior parte do repositório é documentação de skills, fixtures JSON/terraform e agentes em markdown, não biblioteca de código de agentes — `advisor/plugins/aws-startup-advisor/skills/agent-advisor/SKILL.md` · `SKILL.md`

### axgord/claude-notify-sounds — descartar

- Código: 14 arquivos, 5 KB; linguagens: sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook StopFailure que toca som ao atingir limite de uso, filtrando subagentes pelo campo agent_id do payload — `scripts/notify-limit.sh` · `play_limit_sound`
✓ Hook Stop que ignora encerramentos de subagentes/workflow e aplica janela de tolerância (grace) a tarefas shell recém-lançadas — `scripts/notify-stop.sh` · `CLAUDE_NOTIFY_SOUNDS_GRACE`
✓ Reprodução de som multiplataforma (afplay, paplay/pw-play, PowerShell SoundPlayer) com fallback para beep — `scripts/play-sound.sh` · `play_sound`
✓ Deduplicação de som de limite por sessão com carimbo de tempo de 60 segundos em arquivo temporário — `scripts/play-sound.sh` · `play_limit_sound`
✓ Detecção de wrap-up por limite lendo o transcript do Claude e o campo usageLimitNote — `scripts/notify-stop.sh` · `json_str`
✓ Teste de shell dos scripts de notificação — `tests/test-notify.sh` · `notify-stop.sh`
✗ Configuração do plugin como hooks do Claude Code em pacote npm — `hooks/hooks.json` · `hook_event_name`

### axgord/claude-workflow — descartar

- Código: 611 arquivos, 194 KB; linguagens: ts 92 arq., sh 26 arq., mjs 11 arq., js 5 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias no máximo: o teto de agentes vivos com reserva/TTL (antecipa 37.13/34.13) e o ledger de gasto por agente (35.2) — mas ambos já estão no plano e o código é TypeScript acoplado aos hooks do Claude Code, não portável direto.
- Já no plano: F37 (37.3 ganchos, 37.4 permissões, 37.13 subagentes, 37.1 fila de PRs), 34.3 coordenação, 35.2 gasto, F21/F24 Fluxos, F27A MCP

✓ Motor de máquina de estados de workflow com pilha de frames, histórico, transições automáticas e retomada de sessão suspensa com TTL — `src/engine.ts` · `ResumeResult`
✓ Servidor MCP em stdio que registra as ferramentas do motor, com hot-reload de workflows e dashboard HTTP na porta 3100 — `src/index.ts` · `registerTools`
✓ Limite de agentes vivos por sessão (`agents.max_live`) implementado como hook PreToolUse com reserva de slot por tool_use_id, claim no SubagentStop e TTLs para agentes mortos — `src/agent-cap.ts` · `handleAgentCap`
✓ Ledger de gasto por agente/estágio com relatório de calibração via CLI dedicada — `src/calibration-cli.ts` · `runCalibration`
✓ Blocos de regras de protocolo (esperas, linha de handback `DELIVERED`) injetados em prompts por marcador `{{rules.NAME}}` com herança entre workflows — `src/brief-rules.ts` · `expandRules`
✓ Rastreamento de qual visita de estado um agente filho pertence (current/stale/running/spawned) para não re-spawnar agente vivo — `src/agent-link.ts` · `listedStanding`
✓ Renderizador puro de grafo de workflow (dagre) compartilhado entre dashboard e site de documentação — `dashboard/graph.js` · `renderGraph`
✗ Gates de hook que recusam escrita (arquivo shell + entrada TS que só decide, nunca reescreve a chamada) — `src/knowledge-write-gate.ts` · `knowledge-write-gate`

### axmeai/axme-code-plugin — descartar

- Código: 11 arquivos, 3118 KB; linguagens: mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não — e o que ele parece fazer (CLI/servidor MCP de agente de código) já é coberto por F27A (27.1–27.6), F27B (27.9, 27.10) e 37.16; não justifica análise a fundo sem código visível

✗ O repositório é um plugin do Claude Code: contém manifest de plugin, hooks e arquivos de ponto de entrada de CLI, sem nenhum trecho de código fonte disponibilizado para análise — `.claude-plugin/plugin.json` · `plugin.json (arquivo de manifest; nenhum símbolo de código disponível no trecho)`
✗ Há dois arquivos .mjs (cli.mjs, server.mjs) e um launcher binário com variantes para Unix e Windows, indicando um servidor MCP empacotado em vez de biblioteca reutilizável — `.mcp.json` · `(nenhum símbolo literal disponível no trecho)`
✗ O resumo declara explicitamente 'nenhum arquivo de código encontrado' nos trechos centrais, apesar de 3118 KB — o conteúdo não pode ser auditado pelo código — `server.mjs` · `(nenhum símbolo literal disponível no trecho)`

### aymericdamien/topdeeplearning — descartar

- Código: 3 arquivos, 13 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório inteiro contém apenas LICENSE, README e um script Python gerador da lista de projetos por estrelas — `README.md` · `Top Deep Learning Projects`
✓ Script que consulta a API de busca do GitHub fatiando consultas por faixa de estrelas para contornar o limite de 1000 resultados — `scripts/generate_stats.py` · `run_query`
✓ Faz requisições HTTP à API do GitHub com retentativa e respeito a rate limit (Retry-After, X-RateLimit-Reset) — `scripts/generate_stats.py` · `api_get`
✓ Filtra resultados descartando listas curadas e repositórios 'awesome' por descrição e nome — `scripts/generate_stats.py` · `keep`
✓ Bissecção geométrica do intervalo de estrelas para paginar além do limite da API — `scripts/generate_stats.py` · `fetch_range`
✓ Obtém token de autenticação via variáveis de ambiente ou do CLI gh — `scripts/generate_stats.py` · `get_token`
✓ Gera tabela Markdown com nome, estrelas e descrição truncada dos repositórios — `scripts/generate_stats.py` · `build_md`

### azure-samples/agentic-app-with-fabric — descartar

- Código: 216 arquivos, 82 KB; linguagens: py 36 arq., tsx 19 arq., ts 6 arq., js 3 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Python com transporte stdio expondo só duas ferramentas SQL (descrever tabela e SELECT com bloqueio de palavras perigosas) — `backend/mcp_server/server.py` · `call_tool`
✓ Validação ingênua de query: rejeita SELECT que contenha tokens como DROP/DELETE e injeta cláusula TOP manualmente — `backend/mcp_server/server.py` · `read_data`
✓ Frontend React de demo bancária com abas, chat flutuante e widgets gerados por IA — `src/App.tsx` · `AppContent`
✓ Heurística de regex no cliente decide se a mensagem cria widget (create_widget) — `src/components/ChatBot.tsx` · `isWidgetRequest`
✓ Renderer de widgets com paletas fixas e switch por tipo de gráfico usando recharts — `src/components/AIWidgetRenderer.tsx` · `AIWidgetRenderer`
✓ Identidade de usuário só via cabeçalho X-User-Id no fetch, sem autenticação real — `src/App.tsx` · `loadBankingData`
✓ Muitos dos 216 arquivos são artefatos de plataforma Fabric (JSON/KQL/TMDL), SQL DDL e notebooks de workshop, não código de agente — `Fabric_artifacts/agentic_app_db.SQLDatabase/dbo/Tables/agent_traces.sql` · `agent_traces`

### azure/amg-skills — descartar

- Código: 57 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é documentação de skills para Claude voltada a diagnósticos de Azure Managed Grafana/recursos Azure, sem nenhum mecanismo executável reaproveitável.
- Já no plano: não

✗ O repositório não contém nenhum arquivo de código: a seção de trechos dos arquivos centrais reporta 'nenhum arquivo de código encontrado' e as linguagens por bytes de código são 'nenhuma' — `README.md` · `nenhum símbolo de código existe (o resumo não encontrou trechos de código)`
✗ É um pacote de plugin/skills para Claude: manifestos de marketplace e plugin em JSON, sem lógica implementada — `.claude-plugin/marketplace.json` · `nenhum símbolo de código existe (manifesto JSON)`
✗ Skills de diagnóstico de recursos Azure (gasto, CosmosDB Mongo RU, Key Vault, PostgreSQL Flexible, Storage Account) documentadas como instruções em Markdown, não como código executável — `plugins/amg-toolkit/skills/amg-check-azure-spend/SKILL.md` · `amg-check-azure-spend (nome literal do diretório/skill)`
✗ Cada skill tem apenas arquivos de referência textual (deep-dive-queries, error-handling, output-format, fases), sem implementação — `plugins/amg-toolkit/skills/amg-check-cosmosdb-mongo-ru/reference/deep-dive-queries.md` · `amg-check-cosmosdb-mongo-ru (nome literal do diretório/skill)`
✗ Duplicação da árvore de skills em dois caminhos (plugins/ e .github/plugins/), confirmando que o conteúdo é documentação copiada, não biblioteca — `.github/plugins/amg-toolkit/skills/amg-check-key-vault/SKILL.md` · `amg-check-key-vault (nome literal do diretório/skill)`
✗ Configuração MCP apenas como JSON declarativo de ferramentas, sem servidor implementado — `.github/plugins/amg-toolkit/.mcp.json` · `nenhum símbolo de código existe (arquivo de configuração JSON)`

### azurecosmosdb/cosmosdb-claude-code-plugin — descartar

- Código: 88 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore inteira é composta de arquivos .md, .json e assets; nenhum arquivo de código (Rust, JS, etc.) aparece — `README.md` · `cosmosdb-claude-code-plugin`
✓ Definição de agente apenas em texto de prompt (Markdown), sem implementação — `agents/cosmosdb-expert.md` · `cosmosdb-expert`
✓ Skill única de boas práticas com ~80 regras em Markdown (indexação, particionamento, SDK, vetores) — `skills/cosmosdb-best-practices/SKILL.md` · `cosmosdb-best-practices`
✓ Exemplo de configuração MCP em JSON de exemplo apenas — `.mcp.example.json` · `mcp`
✗ O plugin se declara como plugin do Claude Code para marketplace, não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Comandos slash são instruções em Markdown, não código — `commands/cosmos-setup.md` · `cosmos-setup`
✗ Regras são documentos estáticos de domínio Cosmos DB (ex.: particionamento hierárquico) — `skills/cosmosdb-best-practices/rules/partition-hierarchical.md` · `partition-hierarchical`
✗ Manifesto de marketplace para distribuição de plugin, não lógica de orquestração — `.claude-plugin/marketplace.json` · `marketplace.json`

### babamba2/superclaude-for-sap — descartar

- Código: 1101 arquivos, 102 KB; linguagens: mjs 233 arq., js 3 arq., cjs 2 arq., ts 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada: é um plugin de Claude Code para desenvolvimento SAP/ABAP em JavaScript, sem motor de agentes, gateway ou infraestrutura Rust. A ideia de livro de evidências com hash já é coberta pelo item 35.1 (recibos HMAC) e 14.4/14.5 do plano.
- Já no plano: 14.4, 14.5, 35.1 (recibos/evidências); MCP já em 27A/27B; não há mecanismo novo

✓ Ponte MCP que lança servidor externo vendorizado com preflight de launcher, detecção de drift de versão e autocorreção de node_modules — `bridge/mcp-server.cjs` · `findMissingDep`
✓ Registro de evidências por chamada MCP via hook PostToolUse: linhas de ledger com hash sha256 de escritas e verificações (ativação, unit tests ABAP) — `scripts/evidence/lib.mjs` · `ledgerEntry`
✓ Decisão de critérios de 'Done' por programa a partir do ledger (ativação após última escrita, testes sem falha) — `scripts/evidence/lib.mjs` · `buildReceipt`
✓ Pipe stdio↔HTTP para relay MCP remoto com limite de requisições em voo e http só para hosts privados (RFC 1918, loopback) — `bridge/remote.cjs` · `privateHost`
✓ Instalação de dependência vendorizada com SHA de commit fixado e npm --ignore-scripts (defesa de cadeia de suprimento) — `scripts/build-mcp-server.mjs` · `checkoutPinnedSha`
✓ Empacotamento de binários nativos de keychain multiplataforma com verificação offline de integridade por sha256 por arquivo — `scripts/bundle-keyring.mjs` · `sha256File`
✓ Guarda de contexto que lê o fim do transcript para estimar uso de janela e sugere /compactar, com teto de 2 bloqueios por sessão — `scripts/context-guard-stop.mjs` · `estimateContextPercent`
✓ Extração de customizações SAP (BAdI/SMOD/appends/VOFM) consultando sistema vivo via cliente MCP SDK em Node — `scripts/extract-customizations.mjs` · `parseEnhancementsMd`

### backnotprop/plannotator — descartar

- Código: 9510 arquivos, 1162 KB; linguagens: ts 2854 arq., tsx 1021 arq., swift 101 arq., js 21 arq., sh 17 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (arquivos LICENSE-MIT e LICENSE-APACHE na raiz, apesar do resumo apontar ausência))
- Serve ao zylos: nada diretamente: é TypeScript para Bun, resolve revisão de plano/aprovação humana fora do cockpit (F15/F23) e delegação a harnesses externos (27C/37.x), tudo já coberto em Rust no plano. Como inspiração de UX, só reforça itens existentes como 37.4 (modos de permissão) e 35.3 (catálogo de pedidos ao humano).
- Já no plano: F15 (15.1–15.9 aprovação única), 35.3, F23 (cockpit), 27.8–27.12 (agentes externos), 37.4 e 37.19

✓ Camada de provedores de IA com registry, sessões e endpoints HTTP SSE para chat inline e revisão, com múltiplos SDKs (claude-agent-sdk, opencode, codex, qwen) — `packages/ai/index.ts` · `ProviderRegistry`
✓ Servidor Bun compartilhado que serve a UI de revisão de plano e devolve a decisão aprovado/negado com feedback ao agente — `packages/server/index.ts` · `ServerOptions`
✓ Espera da decisão do revisor retornando approved, feedback e permissionMode para o harness — `packages/server/index.ts` · `waitForDecision`
✓ Revisão de planos com histórico versionado de planos e anotações em arquivo — `packages/server/index.ts` · `savePlan`
✓ CLI do t3 com comandos de annotate/review/list que fala com um daemon local e exige thread explícita — `packages/t3-code/cli.ts` · `parseT3Args`
✓ UI de caixa de entrada (inbox) para perguntas dos agentes com threads, rascunhos, soneca e decisões — React/TSX monolítico de ~350 KB — `packages/inbox/App.tsx` · `InboxList`
✓ Editor de revisão com anotações de código, comentários e diff semântico para PRs — `packages/review-editor/App.tsx` · `exportEditorAnnotations`
✓ Ponte de sessão que permite ao host perguntar à sessão do agente em andamento (modo pull com polling) — `packages/ai/index.ts` · `createPullSessionBridge`

### baidu-baige/loongflow — descartar

- Código: 777 arquivos, 47 KB; linguagens: py 158 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A ideia de memória em três níveis com compressão automática por teto de tokens confirma a direção dos itens 35.8 e 37.6, mas em Python e sem nada além do esboço conceitual que o plano já cobre melhor. Nada de código reaproveitável para um projeto Rust.
- Já no plano: 35.8 (contexto em 3 camadas), 37.6 (compactação), F22 (memória semântica), F31/F37.13 (coordenação e subagentes)

✓ Memória graduada com STM/MTM/LTM que comprime automaticamente quando o contador de tokens passa o limite configurado — `src/loongflow/agentsdk/memory/grade/memory.py` · `GradeMemory`
✓ Configuração da memória com token_threshold e flag auto_compress — `src/loongflow/agentsdk/memory/grade/memory.py` · `MemoryConfig`
✓ Compressão da MTM feita por LLM e armazenamentos em memória e arquivo como padrão — `src/loongflow/agentsdk/memory/grade/memory.py` · `LLMCompressor`
✓ Commit explícito de informações importantes na memória de longo prazo — `src/loongflow/agentsdk/memory/grade/memory.py` · `commit_to_ltm`
✓ SDK expõe apenas módulos de logger, memory, message, models, token e tools — `src/loongflow/agentsdk/__init__.py` · `memory`
✓ Framework inclui paradigma evolutivo PES além de ReAct e uma integração estilo Claude Code — `src/loongflow/framework/__init__.py` · `claude_code`
✓ Script de orquestração que roda tarefas evolutivas em segundo plano com PID file, terminação de descendentes e pkill de segurança — `run_general.sh` · `get_descendants`
✗ Agentes de domínio dependem de eval_program.py e task_config.yaml por tarefa, estilo benchmark e não serviço genérico — `agents/math_agent/math_evolve_agent.py` · `task_config.yaml`

### baiyue11111/repo-docs-system — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório com apenas 4 arquivos e 0 bytes de código em qualquer linguagem — `README.md` · `repo-docs-system`
✗ Empacotado como plugin do Claude (.claude-plugin), não como biblioteca ou ferramenta executável — `.claude-plugin/plugin.json` · `plugin.json`
✗ Conteúdo central é uma definição de skill em Markdown — `skills/repo-docs-system/SKILL.md` · `SKILL.md`
✗ Licença MIT presente, mas não há código licenciável que aproveite — `LICENSE` · `LICENSE`

### ballred/obsidian-claude-pkm — descartar

- Código: 57 arquivos, 35 KB; linguagens: sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Assistente interativo em bash que personaliza arquivos Markdown do vault via sed e heredoc (missão, metas, tags, blocos de tempo) — `scripts/customize.sh` · `customize_mission`
✓ Script de instalação que copia template do vault, roda 'claude init', inicializa git e configura GitHub Action — `scripts/setup.sh` · `command_exists`
✓ Hook de auto-commit que faz git add/commit com mensagem baseada no diretório do arquivo modificado — `vault-template/.claude/hooks/auto-commit.sh` · `TIMESTAMP`
✓ Hook de início de sessão que exporta variáveis de data e extrai 'ONE Big Thing' do último weekly review com grep/sed — `vault-template/.claude/hooks/session-init.sh` · `ONE_BIG_THING`
✓ Hook que lista skills lendo o frontmatter YAML de SKILL.md quando o prompt menciona 'skill' ou 'help' — `vault-template/.claude/hooks/skill-discovery.sh` · `invocable`
✓ Status line que conta notas, itens de inbox e mudanças não commitadas com find/grep/git status — `vault-template/.claude/scripts/statusline.sh` · `INBOX_COUNT`
✓ Diretório do GitHub Action é referenciado no setup, mas a árvore só traz o workflow claude.yml; agentes (.claude/agents/*.md) são só prompts Markdown, não código — `github-actions/claude.yml` · `CLAUDE_CODE_OAUTH_TOKEN`

### baranbingol1/claude-codebase-quality — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente definido só como prompt em Markdown (auditor de conformidade), sem implementação — `agents/compliance-auditor.md` · `compliance-auditor`
✓ Agente 'escaneador de bugs determinístico' é apenas instrução textual, não código — `agents/deterministic-bug-scan.md` · `deterministic-bug-scan`
✓ Agente de auditoria de segredos como prompt, sem lógica programática — `agents/secret-auditor.md` · `secret-auditor`
✓ Agente detector de .env rastreado, apenas texto — `agents/tracked-env-detector.md` · `tracked-env-detector`
✗ Repositório inteiro tem 11 arquivos, todos Markdown/JSON, com zero bytes de código em qualquer linguagem — `README.md` · `README`
✗ O 'plugin' é um pacote de prompts para o Claude Code, declarado no manifesto do marketplace — `.claude-plugin/marketplace.json` · `marketplace`
✗ Definição do plugin do Claude Code apontando para agentes e comandos em Markdown — `.claude-plugin/plugin.json` · `plugin`
✗ Comando slash do Claude Code definido em Markdown, não em código — `commands/codebase-quality.md` · `codebase-quality`

### base44/skills — descartar

- Código: 161 arquivos, 51 KB; linguagens: py 4 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (skills são tangenciadas por 37.12 e 34.8, mas este repositório só documenta a plataforma Base44, sem mecanismo novo)

✓ Empacota um diretório de skill em arquivo .skill (zip) após validar o SKILL.md — `.claude/skills/skill-creator/scripts/package_skill.py` · `package_skill`
✓ Valida frontmatter YAML do SKILL.md (name hyphen-case, description até 1024 caracteres) — `.claude/skills/skill-creator/scripts/quick_validate.py` · `validate_skill`
✓ Cria esqueleto de nova skill a partir de template com scripts/, references/ e assets/ — `.claude/skills/skill-creator/scripts/init_skill.py` · `init_skill`
✓ Valida plugins Antigravity: campos do plugin.json, skills via symlink e configuração de servidores MCP — `scripts/validate-antigravity-plugin.mjs` · `validatePlugin`
✓ Verifica árvore gerada de skills contra manifesto com sha256 por arquivo e pin de commit (SOURCE_COMMIT) — `scripts/validate-base44-platform.mjs` · `main`
✓ Baixa e filtra o repositório anthropics/skills como referência de revisão de skills — `.claude/skills/review-skills/scripts/download_anthropics_skills.py` · `extract_and_filter`
✗ A maior parte do repositório é documentação em Markdown de CLI/SDK/plataforma Base44 (skills/base44-cli/references/, skills/base44-sdk/references/), não código executável — `skills/base44-sdk/references/` · `SKILL.md`

### bats-core/bats-core — descartar

- Código: 385 arquivos, 9 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Instalador em Bash que copia binários, libexec e man pages para um prefixo, reescrevendo BATS_BASE_LIBDIR no binário — `install.sh` · `BATS_BASE_LIBDIR`
✓ Desinstalador que remove arquivos e diretórios instalados, lendo BATS_BASE_LIBDIR do binário instalado via grep/eval — `uninstall.sh` · `remove_file`
✓ Script de release que bumpa versão semver, reescreve arquivos (rpm spec, package.json, libexec) e gera changelog — `contrib/release.sh` · `replace_in_files`
✓ Script de CI que coleta arquivos .sh/.bash/.bats e roda shellcheck -x sobre eles — `shellcheck.sh` · `targets`
✓ Script de verificação de label de PR via API do GitHub com curl e jq — `.github/workflows/check_pr_label.sh` · `get_pr_json`
✓ Instalador de bibliotecas auxiliares do bats (support, detik) baixando tarballs do GitHub e instalando load.bash/src — `docker/install_libs.sh` · `download_extract_source`
✓ Arquivos centrais do executor de testes (libexec/bats-core/bats-exec-suite, formatter, semaphore) só aparecem na árvore; os trechos mostrados são de scripts de empacotamento, não do motor de testes — `libexec/bats-core/bats-exec-suite` · `bats-gather-tests`

### beego/beego — descartar

- Código: 401 arquivos, 92 KB; linguagens: go 228 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada. É um framework web/ORM/cache em Go, sem relação com agentes, gateway de modelos, MCP, sandbox ou orquestração de IA.
- Já no plano: não

✓ Roteador HTTP com filtros em cinco pontos de execução e registro de controllers por reflexão — `server/web/router.go` · `ControllerRegister`
✓ Servidor HTTP com modo graceful (fork e passagem de listener via fd herdado) — `server/web/grace/server.go` · `Server`
✓ Cache em memória com TTL e goroutine de expiração periódica — `client/cache/memory.go` · `MemoryCache`
✓ CLI de ORM com comandos syncdb e sqlall que criam tabelas por reflexão dos modelos — `client/orm/cmd.go` · `RunCommand`
✓ Registro de health checkers nomeados para o painel admin — `core/admin/healthcheck.go` · `AddHealthCheck`
✓ Adapter de log para Elasticsearch que gera nome de índice por data — `core/logs/es/index.go` · `SetIndexNaming`
✓ Registro experimental de comandos por módulo para desacoplar pacotes — `core/admin/command.go` · `RegisterCommand`

### bemyslavedarlin/cc-bootstrapper — descartar

- Código: 66 arquivos, 15 KB; linguagens: sh 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: é um conjunto de templates de prompt e hooks bash para Claude Code, não uma biblioteca Rust. As únicas ideias (hooks de manutenção de memória com arquivamento/truncamento e rastro de uso de subagentes em JSONL) já estão cobertas, em versão muito mais robusta, pelas fases de memória, rastro e subagentes do plano.
- Já no plano: 37.2 (instruções de projeto em arquivo), 37.3 (ganchos do laço do agente), 37.13 (subagentes declarados em arquivo), F22 (memória semântica e manutenção), 34.2 (rastro vira regressão)

✓ Script de verificação que confere a estrutura .claude/ do projeto (agents, skills, pipelines, hooks, settings.json, memory) e define código de saída de erro quando algo falta — `templates/verify-bootstrap.sh` · `EXIT_CODE`
✓ Hook que arquiva decisões antigas por idade (MEMORY_ARCHIVE_DAYS, padrão 30), trunca usage.jsonl e issues.md e apaga sessões acima de 60 dias — `templates/hooks/maintain-memory.sh` · `MEMORY_ARCHIVE_DAYS`
✓ Hook que captura eventos de ferramenta e, quando tool_name é Task ou Agent, extrai o nome do agente do prompt via regex sobre .claude/agents e grava timestamp/branch em usage.jsonl — `templates/hooks/track-agent.sh` · `TOOL_NAME`
✓ Hook que detecta postgres/mysql em docker-compose e despeja o schema (pg_dump --schema-only / mysqldump --no-data) para .claude/database/schema.sql, além de listar migrations — `templates/hooks/update-schema.sh` · `COMPOSE_FILE`
✓ Script de versionamento que aplica bump major/minor/patch com jq e sed em plugin.json, marketplace.json, known-templates.json e nos step-*.md — `scripts/bump-version.sh` · `BUMP_TYPE`
✓ Manutenção de memória remove de facts.md referências a decisões inexistentes e compacta a tabela de issues.md a um máximo configurável — `templates/hooks/maintain-memory.sh` · `FACTS_FILE`
✗ O próprio install.sh é apenas um shim que diz que a instalação legacy foi descontinuada e redireciona para o marketplace de plugins do Claude; dos 66 arquivos só 6 são shell, o resto é Markdown de templates de agentes/pipelines/skills — `install.sh` · `CC_PROJECT_DIR`

### avelikiy/great_cto — indisponível

repositório inexistente ou privado
