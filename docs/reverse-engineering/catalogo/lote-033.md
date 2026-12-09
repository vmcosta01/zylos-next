# Catálogo — lote 033

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 12 · descartar 37 · indisponível 1 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [nizos/tdd-guard](https://github.com/nizos/tdd-guard) | garimpar | Código real e testado de guard-rails TDD via hooks do Claude Code, com repórteres de teste para 9 linguagens; o mecanismo de bloquear edição até o teste passar não está explícito no plano (37.3 cobre ganchos, mas não o laço TDD). |
| 2 | [nvidia/skills](https://github.com/nvidia/skills) | garimpar | Catálogo de skills com índice BM25 e digest sha256, roteadores determinísticos por regex e adaptadores com manifest de dependências — mecanismos concretos úteis para o gerenciador de skills do zylos |
| 3 | [nvsecurity/nightvision-skills](https://github.com/nvsecurity/nightvision-skills) | garimpar | O mecanismo concreto e reaproveitável é o stop-gate: portão de 'definição de pronto' no fim do turno, com evidência em arquivo e nudge único; o resto são skills em Markdown de produto (NightVision), sem código executável além de dois hooks bash. |
| 4 | [nxtg-ai/forge-orchestrator](https://github.com/nxtg-ai/forge-orchestrator) | garimpar | Orquestrador CLI real em Rust com adaptadores para agentes externos, trava de arquivos, quadro de tarefas e MCP stdio, mas mecanismos duplicam fases existentes do plano; vale garimpar detalhes pontuais |
| 5 | [nxtg-ai/forge-plugin](https://github.com/nxtg-ai/forge-plugin) | garimpar | Plugin Claude Code em shell/mjs (não Rust) com hooks de governança e servidor MCP próprio, mas mecanismos concretos de hooks PreToolUse, health score e JSON-RPC MCP sem SDK são reaproveitáveis como referência |
| 6 | [obra/claude-session-driver](https://github.com/obra/claude-session-driver) | garimpar | CLI TS real e testada que dirige agentes externos (Claude Code, Codex, Pi) via tmux com eventos JSONL de ciclo de vida e parsing de transcript — mecanismo concreto que complementa os itens de agentes externos do plano, mas em TypeScript e tmux, não em Rust |
| 7 | [obra/superpowers-chrome](https://github.com/obra/superpowers-chrome) | garimpar | Kit maduro e testado de controle de Chrome via CDP (JS) com guarda de credenciais e marcador de segredos, útil como referência para o navegador/agente do zylos, mas é JavaScript e o plano já cobre o essencial de navegação. |
| 8 | [oduffy-delphi/coordinator-claude](https://github.com/oduffy-delphi/coordinator-claude) | garimpar | Código Python/PowerShell real e denso de orquestração via Claude Code (hooks, trampolines, git-as-revert), mas é um plugin de ecossistema Claude, não peça reutilizável em Rust — só vale minerar padrões já parcialmente cobertos pelo plano. |
| 9 | [onlycli/onlycli](https://github.com/onlycli/onlycli) | garimpar | Código real e funcional em Go que gera CLIs a partir de specs OpenAPI e produz SKILL.md resumido para agentes; útil como referência de design para os itens 28.8 e 34.8 do plano, embora não seja Rust. |
| 10 | [opena2a-org/hackmyagent](https://github.com/opena2a-org/hackmyagent) | garimpar | Kit de segurança ofensiva/defensiva para agentes em TypeScript (scanner de skills, payloads de ataque, benchmarks OASB) com código real e denso; não é Rust nem orquestração, mas seus catálogos de ataques e heurísticas de análise são matéria-prima útil para os testes de segurança do zylos. |
| 11 | [openai/frontier-evals](https://github.com/openai/frontier-evals) | garimpar | Bancos de avaliação de agentes em Python com código real (sandbox Docker alcatraz, egress por allowlist SNI via HAProxy, harness nanoeval com recorder/resume) que valem mais como referência de mecanismo de egress e de avaliação do que como código reaproveitável (é Python, não Rust). |
| 12 | [opensearch-project/opensearch-agent-skills](https://github.com/opensearch-project/opensearch-agent-skills) | garimpar | Skills de Markdown para OpenSearch com código Python de suporte (CLI de operações, avaliação de busca com nDCG/MRR, ingestão de documentos); é específico de OpenSearch, mas tem peças reaproveitáveis de avaliação e chunking |
| 13 | [nitrographtech/claude-plugins](https://github.com/nitrographtech/claude-plugins) | descartar | Não há código real: 15 arquivos de ~2 KB, quase tudo Markdown de skills/plugins e um shell script de empacotamento; nenhum mecanismo de agente, orquestração ou Rust |
| 14 | [nitrosend/claude](https://github.com/nitrosend/claude) | descartar | Não há nenhum código: é só um pacote de skills/agents em Markdown e manifestos JSON de marketplace para marketing por e-mail (Nitrosend), sem mecanismo reaproveitável. |
| 15 | [noah-sheldon/ai-dev-kit](https://github.com/noah-sheldon/ai-dev-kit) | descartar | Coleção de prompts/markdown e scripts de instalação em JS/TS, sem mecanismo de runtime em Rust nem código reaproveitável; é material de distribuição de skills para Claude/Codex/OpenCode, não um kit de agentes executável. |
| 16 | [nomiddleinc/somanylemons-mcp](https://github.com/nomiddleinc/somanylemons-mcp) | descartar | É só um cliente MCP Python tipado que repassa chamadas a uma API SaaS proprietária de prospecção (ProducerSpark); a lógica real fica no backend remoto e nada é reaproveitável ao zylos. |
| 17 | [noobygains/claude-pulse](https://github.com/noobygains/claude-pulse) | descartar | É uma statusline/widget de terminal em Python para mostrar uso e limites do Claude Code; não é um agente nem orquestração, e o plano do zylos já cobre o que de perto se aproxima. |
| 18 | [notepad-plus-plus/notepad-plus-plus](https://github.com/notepad-plus-plus/notepad-plus-plus) | descartar | Editor de texto Windows em C++/Scintilla, sem nenhum mecanismo de agente/orquestração de IA aproveitável pelo zylos. |
| 19 | [nowork-studio/adsagent-plugin](https://github.com/nowork-studio/adsagent-plugin) | descartar | Pacote só de documentação/skills em Markdown para Google Ads (plugin Claude), sem nenhuma linha de código executável (0 bytes de código) |
| 20 | [nvwalj/ai-memory-reader](https://github.com/nvwalj/ai-memory-reader) | descartar | App SwiftUI de leitura de arquivos de memória de agentes de código (macOS/iOS); não é Rust, não tem agente, gateway nem mecanismo reaproveitável ao plano. |
| 21 | [nvwalj/aimr-claude-plugin](https://github.com/nvwalj/aimr-claude-plugin) | descartar | Não há código real: só 5 arquivos de configuração/documentação (plugin.json, FUNDING.yml, README, um comando markdown e llms.txt), sem nenhuma linguagem de código e sem licença. |
| 22 | [oai-labs/vibe-flow](https://github.com/oai-labs/vibe-flow) | descartar | É um plugin de skills em Markdown para Claude Code (16 SKILL.md + docs Docusaurus); o único código real é um script bash de dispatch HTTP e um validador de manifestos — nada reaproveitável em Rust para o zylos. |
| 23 | [obra/the-elements-of-style](https://github.com/obra/the-elements-of-style) | descartar | Repositório de conteúdo/skills de escrita com pequenos adaptadores de registro para vários harnesses de agente; sem mecanismo reutilizável de orquestração para o zylos e sem licença. |
| 24 | [oduffy-delphi/deep-research-claude](https://github.com/oduffy-delphi/deep-research-claude) | descartar | Repositório sem código real: só arquivos Markdown de prompts/agentes Claude e testes JS de estrutura; bytes de código de linguagem nenhuma, nada mecanicamente reaproveitável. |
| 25 | [officecli/officecli-skills](https://github.com/officecli/officecli-skills) | descartar | É apenas um pacote de instalação de skills shell para o produto fechado officecli (CLI de Office); sem nenhum mecanismo de agente/orquestração reaproveitável e com código que baixa binários via curl. |
| 26 | [oggeh-dev/claude-cost-guard](https://github.com/oggeh-dev/claude-cost-guard) | descartar | Sem código real: 0 bytes de código, nenhum trecho de código encontrado — só Markdown de skills/docs e um teste Python órfão. |
| 27 | [ohmyjahh/xquads-squads](https://github.com/ohmyjahh/xquads-squads) | descartar | É um pacote de skills em Markdown/prompts (Agent Skills) com scripts de instalação/validação em bash/Python/JS — nada de mecanismo em código executável de orquestração que o zylos não já cubra. |
| 28 | [ohong/agent-skills](https://github.com/ohong/agent-skills) | descartar | Coleção de skills em Markdown/Python para escrita, vídeo e utilidades domésticas; nada de orquestração, gateway, sandbox ou mecanismo de agentes reaproveitável pelo zylos. |
| 29 | [olapietka/easy-tiger](https://github.com/olapietka/easy-tiger) | descartar | Plugin de persona/hooks para Claude Code (JS/Shell, 2 arquivos pequenos) que só injeta contexto anti-scope-creep; mecanismo trivial já coberto pelo plano e sem código Rust reaproveitável. |
| 30 | [oleg-koval/docs-index-keeper](https://github.com/oleg-koval/docs-index-keeper) | descartar | Ferramenta pequena em TypeScript que só mantém um índice de arquivos .md em sincronia via pre-commit/CI, sem mecanismo reaproveitável ao zylos; além disso o código empacotado está visivelmente corrompido (artefatos de compressão/OCR como 'const toAdd = []' em TS válido, 'if (config.exclude.some((e) => rel === e \|\| web.startsWith(e)))', fragmentos 'if (!toAdd.length) return { updated: false, added: [] }' mesclados com 'toAdd' corrompido, 'existsSync' trocado por 'existsSync'/'exists' alternadamente), o que indica que o repositório nem compila como está. |
| 31 | [olegtsvetkov/3x-ui-vpn-skill](https://github.com/olegtsvetkov/3x-ui-vpn-skill) | descartar | Skill de provisionamento de VPS para o painel 3x-ui/VPN (VLESS/XHTTP): código real e bem escrito, mas de domínio totalmente alheio ao zylos. |
| 32 | [olgasafonova/skillcheck-free](https://github.com/olgasafonova/skillcheck-free) | descartar | Repositório sem nenhum código real: só Markdown, JSON de manifesto e SVG, é conteúdo/tutorial de skill para Claude, não mecanismo reaproveitável. |
| 33 | [oliver-pringle/acp-find-plugin](https://github.com/oliver-pringle/acp-find-plugin) | descartar | Servidor MCP em JavaScript para um marketplace de agentes cripto (Virtuals/metabot.dev) chamando gateway remoto; não é Rust, não é o protocolo ACP de editores e não traz mecanismo que o plano do zylos não cubra. |
| 34 | [ololand-ai/ololand-dd-plugin](https://github.com/ololand-ai/ololand-dd-plugin) | descartar | Marketplace de plugins em Markdown (skills/comandos/agents) para Claude/Codex/Cursor/Antigravity, com scripts Python/Bash de empacotamento e validação; nenhum mecanismo de agente em Rust e nada reutilizável pelo zylos. |
| 35 | [ololand-ai/ololand-plugins](https://github.com/ololand-ai/ololand-plugins) | descartar | Marketplace de plugins de due diligence M&A (skills/commands em Markdown) com scripts Python/bash de empacotamento e validação para Claude/Codex/Cursor/Antigravity; sem código Rust nem mecanismo reaproveitável ao zylos. |
| 36 | [olostep/olostep-claude-code-plugin](https://github.com/olostep/olostep-claude-code-plugin) | descartar | Coleção de arquivos Markdown de skills de API web (olostep) sem nenhum código real; apenas configs e testes de integridade de docs |
| 37 | [omarclaflin/cletus-loop](https://github.com/omarclaflin/cletus-loop) | descartar | Script bash único que envolve o CLI `claude` num loop de prompts com cancelamento por string; depende do Claude Code externo, não tem licença e nada é reaproveitável ao zylos em Rust. |
| 38 | [omarvii/open-source-launch-skill](https://github.com/omarvii/open-source-launch-skill) | descartar | Não há código real: é só documentação/markdown de um skill de marketing para lançamento open-source, sem função para o zylos. |
| 39 | [omermaksutii/rugproof](https://github.com/omermaksutii/rugproof) | descartar | Código real de servidores MCP em TypeScript para auditoria de contratos Solidity, mas domínio totalmente fora do escopo do zylos e os mecanismos (stdio, spawn, cache, stubs) já são cobertos pelo F27; boa parte dos handlers retorna dados mock rotulados. |
| 40 | [omniprag/claudeflows](https://github.com/omniprag/claudeflows) | descartar | Não há código real nenhum: são só Markdown, JSON de manifesto e scripts .cmd de hook, sem nenhuma linguagem de programação (0 bytes de código). |
| 41 | [onecli/onecli-plugin](https://github.com/onecli/onecli-plugin) | descartar | Plugin em JavaScript/TypeScript (não Rust) que só costura o gateway de nuvem do OneCLI em sessões do Claude Code e do Codex via hooks de ambiente e proxy; não há mecanismo geral reaproveitável que o plano não cubra. |
| 42 | [open-gsd/gsd-core](https://github.com/open-gsd/gsd-core) | descartar | É um harness/methodology em JavaScript/CJS para Claude Code (GSD), não código Rust reutilizável pelo zylos; os trechos mostram tooling de changelog, lint e teste de mutação, e os mecanismos de agente que ele tem já são cobertos pelo plano. |
| 43 | [openai/mle-bench](https://github.com/openai/mle-bench) | descartar | Benchmark específico de machine learning em containers Docker para competições Kaggle; nada reaproveitável para o código Rust do zylos. |
| 44 | [openai/openai-agents-js](https://github.com/openai/openai-agents-js) | descartar | SDK TypeScript maduro de agentes OpenAI, mas tudo que tem de mecanismo concreto (guardrails, HITL/aprovação, MCP, tracing, sessões/compaction, sandbox) já está coberto pelas fases do plano zylos e não é reaproveitável em Rust |
| 45 | [openclaudecode/openclaudecode](https://github.com/openclaudecode/openclaudecode) | descartar | Código TypeScript real, mas é um build 'restored' do Claude Code (bundle compilado com sourcemaps, comando 'agents-platform' retornando 'skip', sem licença) — reimplementação proprietária, não peça reaproveitável para o zylos em Rust. |
| 46 | [opensesh/karimo](https://github.com/opensesh/karimo) | descartar | É um plugin de orquestração para Claude Code composto quase todo de Markdown (agentes/comandos/skills em .md) e scripts bash de install/update/uninstall; não há motor de orquestração em código reaproveitável para o zylos. |
| 47 | [opsera-agents/opsera-devsecops](https://github.com/opsera-agents/opsera-devsecops) | descartar | É um plugin de prompts para Claude Code: o único código real é um hook shell que bloqueia `git commit` e manda o LLM chamar ferramentas MCP que não existem no repositório (só arquivos .md), nada reaproveitável como mecanismo. |
| 48 | [optimal-ai/optibot-skill](https://github.com/optimal-ai/optibot-skill) | descartar | Não há código real: só arquivos de configuração/docs de plugin (SKILL.md, JSONs) e zero bytes de código em nenhuma linguagem. |
| 49 | [optimnow/cloud-finops-skills](https://github.com/optimnow/cloud-finops-skills) | descartar | Biblioteca de conhecimento FinOps (markdown de referências/playbooks) com servidor MCP de leitura em Python; não há mecanismo de agente ou orquestração reaproveitável para o zylos. |
| 50 | [ofekron/better-agent](https://github.com/ofekron/better-agent) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### nizos/tdd-guard — garimpar

- Código: 429 arquivos, 27 KB; linguagens: ts 68 arq., cs 28 arq., java 13 arq., php 13 arq., go 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de hook que intercepta chamadas do agente, valida por modelo e devolve block com razão serve ao item 37.3 (ganchos do laço do agente) e ao 34.2 (transformar resultado de teste em evidência). Os repórteres de parsing de saída de teste (Rust, Go, JUnit, pytest) são úteis ao investigador de CI (34.5). O conceito de 'modo TDD' (bloquear edição até o teste passar) é um modo de permissão nomeado a mais para 37.4.
- Já no plano: parcialmente: 37.3, 37.4, 34.2, 34.5

✓ CLI TypeScript que lê dados de hook do Claude Code via stdin, valida contra modelo e devolve decisão allow/block — `src/cli/tdd-guard.ts` · `processHookData`
✓ Resultados de validação tipados com decisão block, stopSession e verificação isAllow — `src/contracts/validationResults.ts` · `isAllow`
✓ Construção de contexto de validação reunindo modificações, teste, todo, lint e instruções de arquivos persistidos — `src/cli/buildContext.ts` · `buildContext`
✓ Repórter Rust que envolve cargo test/nextest, captura eventos JSON libtest e erros de compilação do stderr, gravando test.json atomicamente (tmp + rename) — `reporters/rust/src/main.rs` · `transform_events`
✓ Detecção automática do runner de teste (nextest se disponível, senão cargo) e modo passthrough quando stdin não é terminal — `reporters/rust/src/main.rs` · `detect_runner`
✓ Validação de segurança do caminho de projeto: recusa caminho relativo, path traversal ('..') e cwd fora do projeto — `src/config/Config.ts` · `getValidatedClaudeProjectDir`
✓ Repórter Go que lê saída mista (JSON e texto) do go test, adiciona teste sintético de erro de compilação e grava resultado — `reporters/go/cmd/tdd-guard-go/main.go` · `addCompilationError`
✓ Repórter JUnit 5 via TestExecutionListener que coleta resultados e escreve JSON para o guard — `reporters/junit5/src/main/java/io/github/nizos/tddguard/junit5/TddGuardListener.java` · `TddGuardListener`
✓ Storage plugável (arquivo ou memória) e schemas Zod de ferramenta/relatório/lint como contratos — `src/index.ts` · `FileStorage`

### nvidia/skills — garimpar

- Código: 10506 arquivos, 99 KB; linguagens: py 1180 arq., sh 191 arq., ts 6 arq., cpp 5 arq., ps1 5 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 e CC-BY-4.0 (sem arquivo LICENSE único; LICENSE-APACHE e LICENSE-CC-BY-4.0 na raiz))
- Serve ao zylos: O índice BM25 sobre catálogo de skills com digest sha256 e validação de esquema serve de referência para o 34.21 (índice de ferramentas/skills) e para a integridade de skills (32.9/35.4). Os roteadores determinísticos por regex com silêncio fora de domínio são padrão bom para a seleção de skills do 37.12. Os adaptadores com manifest de dependências ilustram a quarentena/assinatura de skills de terceiros.
- Já no plano: 34.21, 37.12, 32.9, 35.4

✓ Índice BM25 ponderado por campos (nome/descrição/corpo) sobre catálogo de skills, com postings codificados como strings e digest sha256 do corpus validado na carga — `plugins/nvidia-skills/scripts/lib/compass/index.py` · `Index.build`
✓ Validação de corpus embarcado que rejeita registros fora do esquema, ids não ordenados e digest divergente; versão embarcada nunca carrega o corpo — `plugins/nvidia-skills/scripts/lib/compass/index.py` · `validate_corpus`
✓ Roteador determinístico que classifica o prompt por regexes de domínio e devolve rota/confiança/próximos passos, ficando silencioso fora do domínio — `skills/nemotron-speech/scripts/main.py` · `classify`
✓ Roteador de skill de fine-tune ASR com regras de deferência (não ativa se outro provedor é citado sem pista de domínio) e tie-break declarado — `skills/nemotron-asr-finetune/scripts/main.py` · `score_route`
✓ Adaptador que resolve skill upstream via manifest persistido, checa prontidão e roda o entrypoint no diretório do upstream, bloqueando com código de saída específico — `skills/isaac-humanoid-cloud-control/references/bring-up-cloud-stack/scripts/run.py` · `dependency_manifest`
✓ Runner que rejeita overrides legados que burlariam o manifest e o gate de prontidão, com falha alta em vez de silenciosa — `skills/isaac-mission-control-showcase/scripts/run.sh` · `reject_legacy_overrides`
✗ CI valida onboarding de fontes e integridade de conteúdo de skills com testes de script dedicados — `.github/scripts/verify_source_onboarding.py` · `verify_source_onboarding.py`

### nvsecurity/nightvision-skills — garimpar

- Código: 47 arquivos, 11 KB; linguagens: sh 3 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O padrão do stop-gate é o que vale: portão opcional de fim de turno que exige evidência em arquivo posterior à mudança, escopo por diretório (monorepo), contagem só da sessão e nudge único sem prender o agente — encaixa no laço do agente (37.3/F14) e como referência para 'definição de pronto' do próprio zylos (34.18/37.1). As skills em si são instruções de produto NightVision e não trazem lógica transferível.
- Já no plano: parcialmente: 37.3 (ganchos do laço do agente) e F14 cobrem o laço; 37.12 e 34.9 cobrem o formato de skills; o portão de evidência fim-de-turno com nudge único não está detalhado

✓ Hook de Stop bloqueia o fim do turno ('decision: block') quando arquivo de código de aplicação mudou na sessão sem registro de scan posterior à mudança; é mecanismo de 'definição de pronto' e lembrete, não porta dura — `hooks/stop-gate.sh` · `scan_record_for`
✓ Resolve cobertura em monorepo andando do arquivo até a raiz procurando o .nightvision/manifest.json ou retest.json mais novo com scan_id, para que scan de um app não cubra outro — `hooks/stop-gate.sh` · `scan_record_for`
✓ Classificador do que vale scan: extensões de código de aplicação (.py, .ts, .rs, .go etc.) excluindo node_modules, vendor, build, testes e padrões *.test.*/*.spec.* — `hooks/stop-gate.sh` · `is_app_source`
✓ Compara mtime do arquivo com a hora de início da sessão (gravada pelo SessionStart) para contar só mudanças da sessão, e faz nudge único por conjunto de mudanças via cksum persistido em arquivo de estado, deixando o agente passar se já foi lembrado — `hooks/stop-gate.sh` · `is_app_source`
✓ SessionStart compara versão do CLI contra mínimo 0.26.0 com comparação semântica própria e sempre exit 0, para nunca bloquear a sessão por falha do hook — `hooks/session-start.sh` · `version_below`
✓ No modo NIGHTVISION_ENFORCE=1, grava hora de início por session_id em diretório de estado, preserva a primeira marca em resume/compactação e limpa estado de sessões com mais de 7 dias — `hooks/session-start.sh` · `version_below`
✓ As 'skills' são apenas SKILL.md em Markdown com evals de graders também em Markdown (sem código executável nos trechos); o multi-agent-relay traz templates de prompts e um monitor.sh de polling em background por status no relatório — `skills/multi-agent-relay/templates/monitor.sh` · `TASK`

### nxtg-ai/forge-orchestrator — garimpar

- Código: 182 arquivos, 64 KB; linguagens: rs 63 arq., py 6 arq., sh 6 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O parse_ctx_pct por adaptador (ler o gauge de contexto do statusline de cada CLI externa) é um detalhe concreto que serviria ao item 37.7/34.13 de eficiência de contexto; os avisos de risco de assinatura também são um lembrete útil para o 27.9/27.10. O resto (quadro de tarefas, trava de arquivos, pods em tmux) repete o que o plano já cobre e o tmux não serve ao Windows-first.
- Já no plano: 27.8-27.12 (AgenteExterno, claude.rs, codex.rs), 37.13 (subagentes), 34.3 (coordenação no mesmo repositório), 37.15 (muitos agentes com worktree); HUD de contexto parcialmente em 37.7/35.8

✓ Trait ToolAdapter define build_command e execute_headless para rodar CLIs de agentes externos (claude, codex, gemini/agy) como subprocessos — `src/adapters/mod.rs` · `ToolAdapter`
✓ Execução paralela de tarefas com verificação de conflito de arquivos travados por tarefa antes de rodar o agente — `src/cli/run.rs` · `execute_all`
✓ Detecção de CLIs de IA instalados via which/where e consulta de --version — `src/detect/mod.rs` · `detect_tools`
✓ Trait ForgeBrain separa decisões determinísticas (sem token) de raciocínio LLM para decompor plano, atribuir tarefa e detectar desvio — `src/brain/mod.rs` · `ForgeBrain`
✓ Quadro de tarefas persistido em .forge/ com TaskManager, KnowledgeManager e log de eventos append-only — `src/lib.rs` · `TaskManager`
✓ Pods declarativos em YAML geridos por tmux com flock, recuperação de painéis mortos e adoção de loja externa (apenas Unix) — `src/cli/mod.rs` · `PodVerb`
✓ HUD de orçamento de contexto por painel parseando o statusline de cada agente (ctx:NN% do Claude, NN% left do Codex) — `src/adapters/mod.rs` · `parse_ctx_pct`
✓ Aviso explícito de risco de banimento ao usar autenticação por assinatura do Claude em orquestração de terceiros, exigindo flag de aceitação — `src/main.rs` · `StateManager`

### nxtg-ai/forge-plugin — garimpar

- Código: 359 arquivos, 66 KB; linguagens: sh 30 arq., mjs 8 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de servidor MCP stdio sem dependências (loop JSON-RPC próprio, ~1,5-2s de janela de lançamento) e os hooks de guarda PreToolUse (comando, injeção, segredos) são referências concretas para o F27A e o F14 do zylos. O detector de 'shipped-wrong' com resultado tipado 'audited-zero' é um padrão interessante para o laço de autodesenvolvimento (34.14/34.18). O restante (subagentes em Markdown, score de saúde, dashboard HTML) é material de prompt, não mecanismo.
- Já no plano: 27.1-27.7 (servidor MCP completo), 14.7 (detector de injeção), 37.1 (zyl os cuida dos próprios PRs), 32.9 (integridade de plugins/skills/MCP)

✓ Implementa servidor MCP tools-only em stdio JSON-RPC 2.0 sem SDK (loop newline-delimited com initialize/tools/list/tools/call e validação de params) — `plugins/nxtg-forge/servers/governance-mcp/index.mjs` · `handleMessage`
✓ Hooks de segurança bloqueantes registrados em PreToolUse, incluindo guarda de comandos, proteção contra injeção e escudo de segredos — `plugins/nxtg-forge/hooks/hooks.json` · `security-command-guard.sh`
✓ Biblioteca compartilhada dos hooks lê config via jq, mantém estado de projeto e sincroniza progresso de workstreams em governance.json com log sentinela tipado — `plugins/nxtg-forge/hooks/scripts/lib.sh` · `sync_governance_progress`
✓ Calcula score de saúde do projeto (0-100 com nota) avaliando governança, limpeza do git, cobertura de testes, segurança e tipos — `plugins/nxtg-forge/servers/governance-mcp/tools.mjs` · `getHealthScore`
✓ Guardas shell validam JSON com verificação de tamanho antes de sobrescrever estado, preservando o original em escrita inválida — `plugins/nxtg-forge/hooks/scripts/lib.sh` · `append_sentinel_log`
✓ Scripts de CI verificam consistência entre contagens declaradas no manifest do plugin e a árvore real de agentes/comandos/skills/hooks — `.github/scripts/check-description-counts.py` · `actual`
✓ Script de auditoria em three sweeps (revert no git, rollback em produção via API de deploy, correções tardias em ledger) classifica commits como shipped-wrong — `tools/shipped-wrong-detector/detect.sh` · `ledger_emit_shipped_wrong`
✓ Projeto é plugin de Claude Code com 30+ definições de subagentes em Markdown, não código executável — `plugins/nxtg-forge/agents/orchestrator.md` · `orchestrator`

### obra/claude-session-driver — garimpar

- Código: 115 arquivos, 64 KB; linguagens: ts 42 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O protocolo de eventos JSONL de ciclo de vida, o modelo de driver unificado para agentes externos (Claude/Codex) e a recuperação de sessão por `--resume`/session-id são referências diretas para os itens 27.8-27.12, 34.19 e 37.21 do plano. O parsing de transcript JSONL dos diferentes harnesses e o diagnóstico pós-timeout (diagnostics.ts) também valem como referência. É TypeScript e depende de tmux, então servirá como desenho/inspiração, não como código.
- Já no plano: 27.8-27.12 (AgenteExterno, Claude, Codex, ACP), 34.19, 37.13, 37.20, 37.21 cobrem a delegação a agentes externos e sessões portáteis; a triagem aqui é sobre padrões do driver, não feature nova

✓ CLI com subcomandos por worker (converse, send, wait-for-turn, status, read-events, stop) que envia prompt, bloqueia até o evento stop/session_end e extrai o texto do assistente do transcript — `src/cli.ts` · `cmdConverse`
✓ Vocabulário de eventos de ciclo de vida do worker serializado em JSONL, com parse validado contra nomes permitidos — `src/events.ts` · `WorkerEvent`
✓ Adoção de sessão Claude existente após reboot via `claude --resume <session-id>`, pré-escrevendo o meta antes do agente iniciar — `src/commands/adopt.ts` · `cmdAdopt`
✓ Registro de drivers por harness com interface comum (transcriptPath, parseTurn, turnFinished, launchArgv) para Claude, Codex e Pi — `src/harness/driver.ts` · `HarnessDriver`
✓ Espera robusta de inicialização que aceita o diálogo de trust do Claude e derruba o worker com diagnóstico no timeout — `src/commands/await-start.ts` · `awaitSessionStart`
✓ Extensão nativa do agente Pi que mapeia eventos do Pi (tool_call, agent_end, session_shutdown) para o mesmo sink JSONL, com contrato verificado contra o código instalado — `src/pi-extension/index.ts` · `pi.on`
✓ Store de runtime de workers em /tmp (meta, events, shim) com resolução de alias tmux-name para session id — `src/core/worker-store.ts` · `resolveSession`
✓ Pós-lançamento do Codex: descarte do trust gate e espera do composer por polling do pane do tmux — `src/commands/codex-launch.ts` · `dismissCodexTrustGate`

### obra/superpowers-chrome — garimpar

- Código: 220 arquivos, 103 KB; linguagens: js 47 arq., sh 8 arq., cjs 6 arq., ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de implementação para o navegador do agente: padronizar credencial-guard/marcador de segredos antes de capturas, clip explícito em pixels CSS para screenshots (HiDPI), tolerância Postel no schema de ferramentas e hooks de página (markdown/DOM-summary/html-scrub). A lógica CDP em JS teria de ser reescrita em Rust (ex. chromiumoxide/ferrishot), então vale garimpar padrões, não portar o código.
- Já no plano: Parcial: navegador/skills de navegação aparecem em F33/F34 (34.6, 34.24, 32.14, 35.9) e seguro de conteúdo em 32.1/14.7/26; não há fase dedicada a cliente CDP próprio com guarda de credenciais em capturas.

✓ Servidor MCP leve com uma única ferramenta `use_browser` e enum de ~40 ações (navigate, click, type, eval, screenshot, file_upload, switch_tab etc.) sobre o Chrome DevTools Protocol — `mcp/src/index.ts` · `BrowserAction`
✓ Aceita objeto ou string JSON equivalente em todos os payloads estruturados (tolerância estilo Postel para agentes) e parâmetro legado `tab_index` tratado como switch_tab implícito — `mcp/src/index.ts` · `UseBrowserParams`
✓ Guarda de credenciais, marcador de segredos e URLs sensíveis integrados ao servidor MCP antes de expor capturas e resposta — `mcp/src/index.ts` · `credentialGuard`
✓ Detecção automática de modo headless/headed por disponibilidade de display (DISPLAY, WAYLAND_DISPLAY, TERM_PROGRAM) com opções --headless/--headed/--port — `mcp/src/index.ts` · `hasDisplay`
✓ Ações write-only restritas: set_attr só aceita nomes exatos 'data-sen-nonce' ou 'data-sen-secret' (sem forma de string solta) — `mcp/src/index.ts` · `SET_ATTR`
✓ Cliente CDP em JavaScript puro com sessões, início/morte do Chrome, perfis isolados e screenshot com clip explícito em pixels CSS (correção HiDPI com fromSurface e scale:1) — `skills/browsing/chrome-ws-lib.js` · `createSession`
✓ Hooks de página para captura limpa: resumo de DOM, conversão para Markdown e HTML com scrub no contexto da página — `skills/browsing/lib/page-scripts/markdown.js` · `markdown`
✓ Pausa e retomada da captura automática (DOM/markdown/screenshot/console/diálogos) por sessão — `skills/browsing/lib/capture-pause.js` · `capturePause`
✓ Correção documentada e testada de screenshot em tela HiDPI usando captureBeyondViewport, getLayoutMetrics e clip com scale:1 — `test-issue-20-hidpi.cjs` · `screenshot`
✗ Suíte de testes extensiva por módulo, incluindo guardas de credenciais no MCP e captura — `test/credential-guard-mcp.test.mjs` · `credential-guard-mcp`

### oduffy-delphi/coordinator-claude — garimpar

- Código: 2837 arquivos, 36 KB; linguagens: py 1047 arq., ps1 291 arq., mjs 9 arq., js 7 arq., tsx 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco como código (é Python/PowerShell acoplado ao ecossistema Claude Code e ao Windows), mas os padrões de jure que valem minerar: juiz/falsificador de critérios de saída para o aceite do coordenador (F31/32.3), git-as-revert como rollback de bootstrap, e teste de paridade entre manifest e disco contra drift de plugins/skills (relacionado a 32.9/35.4).
- Já no plano: Parcialmente: 31.3/31.4 (ferramentas e delegação do coordenador), 37.13/37.15 (subagentes declarados, fluxos multiagente e worktrees), 32.3 (juiz por evidência), 32.9/35.4 (integridade e assinatura de plugins/skills)

✓ Fachada de orquestração multiprojeto que descobre repositórios de um working-repos.yaml e delega bootstrap por repositório — `lib/bootstrap-orchestrate.py` · `bootstrap-orchestrate.py — multi-repo bootstrap orchestrator`
✓ Primitiva de bootstrap por repositório usando commit git como mecanismo de reversão do scaffolding — `lib/bootstrap-repo.py` · `main`
✓ Primitiva zero-spawn que resolve a raiz git caminhando os pais em-processo em vez de chamar git rev-parse — `lib/_git_root_walk.py` · `git_root_walk`
✓ Parser compartilhado de frontmatter de arquivos de agente .md, extraindo tools declarados e ferramentas MCP mcp__* — `lib/agent_frontmatter.py` · `declared_mcp_tools`
✓ Convenção de marcadores de falha de hooks assíncronos com gravação best-effort e claim atômico via os.replace — `lib/async_hook_status.py` · `surface_and_clear`
✓ Manifest único como fonte de verdade para classificar artefatos de templates/bin com teste de paridade que falha se divergir do disco — `lib/bin-templates-manifest.py` · `ALL_BIN_TEMPLATE_FILES`
✓ Verificação de 'singularidade de instalação' que detecta divisões acidentais da instalação do coordenador, com código de saída dedicado para falha de transporte — `lib/check-install-singularity.py` · `main`
✓ Sistema de dezenas de agentes declarados como arquivos markdown, incluindo juiz e falsificador de critérios de saída — `agents/exit-criterion-falsifier.md` · `exit-criterion-falsifier`

### onlycli/onlycli — garimpar

- Código: 1269 arquivos, 35 KB; linguagens: go 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de design para o item 28.8 (importar OpenAPI como ferramentas) — principalmente a abordagem de agrupar operações por tags, mapear body schemas em flags com notação de ponto e extrair OAuth2 da spec; e para o 34.8/37.12, o formato de SKILL.md agente-amigável gerado automaticamente com comandos priorizados e exemplos escolhidos por heurística. É Go, então só a ideia se transfere, não o código.
- Já no plano: 28.8 (importar OpenAPI), 34.8 (skill gerada de CLI), 37.12 (skills completas)

✓ Gera um projeto de CLI completo (main.go, go.mod, comandos, cliente, auth, saída formatada) a partir de uma spec OpenAPI, renderizando templates embarcados via embed.FS — `internal/codegen/generator.go` · `Generator`
✓ Converte operações OpenAPI em comandos de CLI agrupados por tags, com flags a partir de parâmetros (path/query/header) e campos de body com notação de ponto para aninhamento — `internal/parser/parser.go` · `buildCommand`
✓ Gera um resumo agente-amigável (SKILL.md) da CLI com referência rápida, comandos limitados por --max-commands e exemplos escolhidos automaticamente (primeiro list/get) — `cmd/onlycli/main.go` · `runSkillmd`
✓ Modelo intermediário entre parse e codegen com APISpec, CommandGroup, Command, Parameter e BodyField — `internal/model/model.go` · `APISpec`
✓ Detecta tipo de auth (bearer, basic, apikey) e extrai configuração OAuth2 (authorization/token URL, scopes) dos securitySchemes da spec — `internal/parser/parser.go` · `extractOAuth2Config`
✓ Normalização de nomes robusta: kebab-case, identificadores Go, remoção de prefixo do grupo e geração de nome de comando a partir de método+path quando não há operationId — `internal/model/naming.go` · `GenerateCommandName`
✓ Código gerado é formatado com go/format após renderização, falhando com o código gerado no erro — `internal/codegen/generator.go` · `renderGoFile`
✗ Diversos arquivos de exemplo na árvore são apenas comandos gerados para a API do GitHub (ex.: actions_*, activity_*) — `examples/github/commands/actions_get-workflow.go` · `GenerateCommandName`

### opena2a-org/hackmyagent — garimpar

- Código: 1679 arquivos, 827 KB; linguagens: ts 255 arq., js 15 arq., mjs 13 arq., cjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os catálogos de payloads e o benchmark OASB podem virar corpora de teste para o detector de injeção (14.7), o fuzzing (26.2) e as revisões de segurança do F26; as heurísticas de permissão declarada vs. observada (incluindo .hmaignore) informam o perfil de ferramenta do 14.2 e a integridade de skills/MCP (32.9/35.4). Não há código Rust reaproveitável diretamente.
- Já no plano: parcialmente: 14.7, 26.2, 32.9, 35.4 cobrem detecção/fuzzing/integridade; corpora de ataque e benchmark de segurança de agentes não têm item próprio (poderia entrar em F39)

✓ Scanner de ataque com catálogos de payloads por categoria (injeção de prompt, jailbreak, exfiltração, exploração de MCP, sombreamento de ferramenta, weaponização de memória) — `src/attack/index.ts` · `MCP_EXPLOITATION_PAYLOADS`
✓ Analisador de skills que verifica permissões declaradas vs. reais, dependências circulares/fantasma e não fixadas — `src/checker/index.ts` · `analyzeSkillDependencies`
✓ Validador de capacidades que infere capacidades reais da skill e valida contra as declaradas — `src/hardening/index.ts` · `validateCapabilities`
✓ Scanner de governança comportamental (SOUL) com controles, domínios e níveis por perfil de agente — `src/index.ts` · `SoulScanner`
✓ Monitor de runtime que compara comportamento observado com capacidades declaradas e emite violações — `src/index.ts` · `SkillCapabilityMonitor`
✓ Analisador semântico de credenciais e configs MCP, com mapeamento para controles OASB e estimativa de custo de LLM — `src/index.ts` · `CredentialContextAnalyzer`
✓ Módulo de ataque que deriva superfície de ataque de artefatos e gera payloads adaptados sem executá-los — `src/attack-engine/index.ts` · `generateAdaptedPayload`
✓ Gramática de arquivo de supressão (.hmaignore) com canais de escopo para evitar falsos positivos silenciosos — `src/hardening/index.ts` · `parseHmaIgnore`

### openai/frontier-evals — garimpar

- Código: 3274 arquivos, 52 KB; linguagens: py 381 arq., sh 76 arq., rs 52 arq., js 2 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de egress por allowlist SNI via gateway (HAProxy sem MITM) serve de referência para o F14.3 (zylos-egress) e o design de redes Docker internas complementa o executor Docker do F17. O harness de avaliação com recorder/resume e conjuntos de tarefas com dicas graduadas serve de inspiração para os evals do F22.6 (evals/rag) e para testes ao vivo do F13.7. Nada é portável direto (Python; zylos é Rust).
- Já no plano: parcialmente: 14.3 (egress), 17.2 (Docker), 22.6 (conjunto de avaliação), 13.7 (testes ao vivo); não cobre o padrão de allowlist por SNI nem resume de avaliações

✓ Isola a rede de containers de avaliação criando redes Docker internas e um gateway sidecar HAProxy que só permite TLS por SNI de hosts na allowlist (com reescrita de /etc/hosts no container) — `project/evmbench/evmbench/nano/gateway.py` · `build_gateway_container_command`
✓ Executa o agente dentro do computador sandbox via shell com timeout, cancelamento e medição de tempo de execução (AgentOutput) — `project/evmbench/evmbench/agents/run.py` · `run_agent_in_computer`
✓ Registro de agentes lido de config.yaml por diretório, com resolução de segredos via variáveis de ambiente e allowlist de hosts SNI por agente — `project/evmbench/evmbench/agents/agent.py` · `AgentRegistry`
✓ Framework de avaliação assíncrona com recorder JSON, banco persistente para retomar execuções (resume) e monitor de loops asyncio — `project/common/nanoeval/nanoeval/evaluation.py` · `nanoeval`
✓ Sandbox de execução em containers Docker com interface de clusters locais e serialização de comandos — `project/common/alcatraz/alcatraz/clusters/local.py` · `LocalConfig`
✓ Juiz de resultados usa um TurnCompleter de modelo com response_format estruturado (JudgeResult) para classificar a saída do agente — `project/evmbench/evmbench/nano/runtime.py` · `EVMRuntimeConfig`
✓ Resolver de tarefas de computador com limites de tempo pausáveis e passos gravados (steps) para tarefas de agente com máquina real — `project/common/nanoeval/nanoeval/solvers/computer_tasks/pausable_timer.py` · `pausable_timer`
✓ Bancos de auditoria de contratos com cenários de exploit/patch/gold e níveis de dica (low/med/high/max) configurados por YAML e Dockerfile por tarefa — `project/evmbench/audits/2023-07-pooltogether/config.yaml` · `exploit`

### opensearch-project/opensearch-agent-skills — garimpar

- Código: 118 arquivos, 133 KB; linguagens: py 13 arq., jsx 10 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O motor de avaliação de busca (nDCG/P@k/MRR com diagnóstico por método lexical/vetor/híbrido) e as métricas de chunking com LLM-como-juiz poderiam inspirar o conjunto de avaliação de RAG do item 22.6 e o fatiamento do 22.4. Os SKILL.md servem só como referência de formato de skill, tema já tratado no 37.12. O resto é específico de OpenSearch/AWS.
- Já no plano: 22.6 e 22.4 (avaliação de RAG e fatiamento), 37.12 (skills completas)

✓ CLI standalone de operações OpenSearch (criar índice, pipeline, deploy de modelos, agentes de busca) usando opensearch-py diretamente, sem depender do MCP server — `skills/opensearch-skills/scripts/opensearch_ops.py` · `cmd_create_pipeline`
✓ Motor de avaliação de qualidade de busca genérico, agnóstico de método, com nDCG, P@k e MRR e diagnósticos por regras — `skills/opensearch-skills/scripts/lib/evaluate.py` · `evaluate_results`
✓ Métricas sem dependências para avaliar qualidade de chunking de documentos (cobertura, tokens, tabelas, headings) e amostragem para LLM como juiz — `skills/opensearch-skills/scripts/lib/eval_document_processing.py` · `compute_metrics`
✓ Runner de avaliação de processamento de PDFs com perfis por fixture (Docling) gerando relatório JSON e scorecard markdown — `skills/opensearch-skills/scripts/eval_documents.py` · `run_eval`
✓ Bootstrap de cluster OpenSearch em Docker com preflight que detecta modo de autenticação e persiste credenciais na sessão — `skills/opensearch-skills/scripts/lib/client.py` · `preflight_check_cluster`
✓ Coleção de skills em SKILL.md por domínio (ingest, search, observability, cloud) destinada a agentes como plugins Claude/Cursor, não é um orquestrador — `skills/opensearch-skills/SKILL.md` · `SKILL.md`
✓ Busca de documentação via DuckDuckGo com restrição de site embutida na CLI — `skills/opensearch-skills/scripts/opensearch_ops.py` · `cmd_search_docs`
✓ UI de busca/ingestão em React JSX sem bundler que consome APIs locais (/api/config, /api/ingestion-status) — demo, não cockpit — `skills/opensearch-skills/scripts/ui/app.jsx` · `App`

### nitrographtech/claude-plugins — descartar

- Código: 15 arquivos, 2 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o que ele sugere — skills como Markdown e bundling de plugins — já está coberto por 37.12 e 32.9)

✓ O único script do repositório apenas valida o manifest do plugin e gera um arquivo .zip do diretório bundle para submissão a um portal — `openai-submission/build.sh` · `zipfile.ZipFile`
✓ A validação do build é um Python embutido que checa description não vazia e ausência de marketplace/mcpServers no plugin.json — `openai-submission/build.sh` · `plugin.json`
✓ O conteúdo é metadata de marketplace para distribuição de plugins Claude — `.claude-plugin/marketplace.json` · `marketplace.json`
✓ Outro plugin é só empacotamento de skill de pesquisa — `plugins/nitrograph-research/skills/nitrograph-research/SKILL.md` · `nitrograph-research`
✗ As skills são só documentos Markdown com frontmatter, sem lógica executável — `openai-submission/bundle/skills/nitrograph/SKILL.md` · `SKILL.md`
✗ Comandos do plugin também são Markdown, não código — `plugins/nitrograph/commands/discover.md` · `discover.md`

### nitrosend/claude — descartar

- Código: 34 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 34 arquivos e nenhum arquivo de código em nenhuma linguagem; todos são .md, .json, .yml ou assets — `README.md` · `nenhum símbolo de código (nenhum arquivo de código encontrado)`
✗ É um plugin de marketplace do Claude (.claude-plugin) com manifestos de distribuição, não uma biblioteca ou serviço — `.claude-plugin/marketplace.json` · `plugin.json ausente de código (manifest apenas)`
✗ Configuração de servidores MCP externos para o Claude usar (integração com plataforma de e-mail), não implementação de MCP — `mcp_config.json` · `nenhum símbolo de código (config apenas)`
✗ 21 skills em SKILL.md apenas com instruções em Markdown (enviar campanha, migrar Klaviyo/Mailchimp, deliverability etc.) — `skills/send-campaign/SKILL.md` · `nenhum símbolo de código (Markdown)`
✗ Um único agente em Markdown, papel de marketing por e-mail — `agents/email-marketer.md` · `nenhum símbolo de código (Markdown)`
✗ CI apenas para validação de JSON/lint de skills (workflow Slack), sem lógica testável — `.github/workflows/slack-ci.yml` · `nenhum símbolo de código (workflow)`

### noah-sheldon/ai-dev-kit — descartar

- Código: 306 arquivos, 7 KB; linguagens: js 11 arq., ts 5 arq., sh 5 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Node só expõe doctor/install/uninstall/plan/validate, que validam e copiam arquivos de template — `scripts/cli.js` · `buildInstallPlan`
✓ Instalador apenas copia recursivamente os arquivos do kit para um diretório alvo — `scripts/install-apply.js` · `applyInstallPlan`
✓ Plugin OpenCode define ferramentas triviais que só executam comandos git e listam skills — `.opencode/plugins/src/index.ts` · `definePlugin`
✓ Arquivo de ferramentas é um stub que retorna strings constantes em vez de executar nada — `.opencode/tools/index.ts` · `runTests`
✓ Corpo do repositório são ~60 arquivos .agent.md e ~50 SKILL.md, ou seja apenas prompts/texto — `agents/multi-agent-project-manager.agent.md` · `multi-agent-project-manager`
✓ Bump de versão é shell script que edita VERSION e package.json, nada de agentes — `scripts/bump.sh` · `NEW_VERSION`
✓ Doctor é só um wrapper do validador de superfície — `scripts/doctor.js` · `runDoctor`

### nomiddleinc/somanylemons-mcp — descartar

- Código: 83 arquivos, 207 KB; linguagens: py 20 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP stdio que expõe todas as ferramentas como 'task tools' repassadas por HTTP a uma API remota com chave de API (SML_API_KEY) — `src/somanylemons_mcp/server.py` · `invoke_task`
✓ Ponte que cria um TaskApiClient com api_url/api_key por requisição e chama POST /api/v1/agent-tasks/agent-tools/{name} no backend — `src/somanylemons_mcp/task_bridge.py` · `TaskApiClient`
✓ Camada remota Streamable HTTP com rate limiter em memória, OAuth protected resource e introspecção de token Bearer — `src/somanylemons_mcp/remote.py` · `_is_rate_limited`
✓ Ferramentas de agente (posts, gravações, campanhas de e-mail) que só repassam ao backend: 'The backend owns every rule' — `src/somanylemons_mcp/task_tools/agent_tools.py` · `register`
✓ Validação de linhagem de escopo (workflow/client_id/campaign_id) de respostas de pesquisa agência — `src/somanylemons_mcp/task_tools/agency_identity.py` · `validated_agency_scope`
✓ Projeção/limitação de respostas salvas (paginação de contatos, omissão de campos de evidência) sobre dados vindos do backend — `src/somanylemons_mcp/task_tools/answer_navigation.py` · `bounded_examples_and_artifacts`
✓ Padrão de confirmação em duas chamadas (needs_confirmation/will_happen/confirmation) para ações destrutivas de publicação — `src/somanylemons_mcp/task_tools/agent_tools.py` · `Confirmation`
✓ Tipagem de entrada de pesquisa de negócio com pydantic extra='forbid' e limites de tamanho — `src/somanylemons_mcp/task_tools/business_research.py` · `BusinessResearchSpec`

### noobygains/claude-pulse — descartar

- Código: 90 arquivos, 654 KB; linguagens: py 4 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada relevante: é um adorno de statusline/monitor de cota para o terminal do Claude Code, sem orquestração, sandbox, memória ou protocolos. No máximo, a ideia de widget de subagentes no status line se assemelha ao que F37.14 já prevê com o monitor de processos longos.
- Já no plano: F37.14 (trabalho em segundo plano/monitor de processo longo) tangencialmente; nenhum item cobre statusline de terminal

✓ Statusline em Python puro, zero dependências, que lê uso/limites de vários provedores (Claude, Codex, Copilot, MiniMax) e renderiza widgets ANSI no prompt do Claude Code — `claude_status.py` · `main`
✓ Instalador PowerShell que localiza Python 3.8+ real (evita stub da Microsoft Store) e copia o comando /pulse para o diretório de comandos do Claude — `install.ps1` · `Find-Python`
✓ Instalador shell para POSIX com download via curl/wget e atualização por git pull --ff-only — `install.sh` · `install_repo`
✓ Suporte a múltiplos provedores com testes dedicados de detecção e renderização — `tests/test_provider_detect.py` · `test_provider_detect`
✓ Widget de subagentes: status line mostra subagentes em execução dentro de uma sessão do Claude Code — `tests/test_subagents.py` · `test_subagents`
✓ Leitura de uso de stdin do Claude Code com campos de sessão e cache — `tests/test_stdin_session_scope.py` · `test_stdin_session_scope`
✓ Geração dos GIFs do README executando claude_status.py em sandbox temporário com mocks de ambiente e relógio — `scripts/readme_assets.py` · `Sandbox`
✓ Renderização de gráficos SVG de histórico de estrelas a partir da API do GitHub — `scripts/star_history.py` · `fetch_star_dates`

### notepad-plus-plus/notepad-plus-plus — descartar

- Código: 2481 arquivos, 400 KB; linguagens: h 262 arq., hpp 183 arq., cpp 127 arq., py 20 arq., sh 3 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Classe principal é um editor Windows (Win32/Scintilla) com janelas, abas e diálogos, não um orquestrador de agentes — `PowerEditor/src/Notepad_plus.h` · `Notepad_plus`
✓ Operações de documento são abrir/salvar/fechar arquivos locais via BufferID — `PowerEditor/src/Notepad_plus.h` · `doOpen`
✓ Mapeamento estático de codificações de página de código, utilitário de editor — `PowerEditor/src/EncodingMapper.cpp` · `EncodingMapper::getEncodingFromString`
✓ Iterador de documento UTF-8 do Scintilla, código de leitura de texto do editor — `boostregex/UTF8DocumentIterator.h` · `UTF8DocumentIterator`
✓ Lógica de busca/substituição em arquivos e projetos é função do editor, não plugin de IA — `PowerEditor/src/Notepad_plus.h` · `findInFiles`
✓ Correções de compilador para build Windows com GCC, infraestrutura de build — `PowerEditor/gcc/gcc-fixes.h` · `PROCESSOR_ARCHITECTURE_ARM64`

### nowork-studio/adsagent-plugin — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Arvore com 23 arquivos, todos JSON de plugin, Markdown de skills e MD de referência; linguagens de código: nenhuma (0 KB de código) — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skills são documentos SKILL.md com evals em JSON, não implementações — `google-ads/ads-audit/SKILL.md` · `SKILL.md`
✗ Regras de política em JSON estático, sem lógica — `google-ads/shared/policy-registry.json` · `policy-registry.json`
✗ Cookbook de GAQL apenas documental — `google-ads/shared/gaql-cookbook.md` · `gaql-cookbook.md`
✗ Config de MCP declarativo, sem servidor implementado — `.mcp.json` · `.mcp.json`
✗ Manifest de marketplace, distribuição de prompts, não de código — `.claude-plugin/marketplace.json` · `marketplace.json`

### nvwalj/ai-memory-reader — descartar

- Código: 76 arquivos, 66 KB; linguagens: swift 40 arq., sh 1 arq.; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ App SwiftUI (@main App) para ler arquivos de memória/sessão de ferramentas de IA, com comandos de menu, abrir arquivos e exportar PDF — `AIMemoryReader/Sources/App/AIMemoryReaderApp.swift` · `AIMemoryReaderApp`
✓ Catálogo estático de fontes de memória de agentes (Claude Code, Codex, Gemini, Cursor, Aider etc.) detectadas por existência de pastas em ~/ — `AIMemoryReader/Sources/Models/AISource.swift` · `AISource`
✓ Varre logs de sessão da fonte para extrair correções repetidas e sugere regras a anexar em CLAUDE.md/AGENTS.md — `AIMemoryReader/Sources/Models/AppState+Suggestions.swift` · `RuleSuggestionExtractor`
✓ Estado central do app com pilhas de navegação, busca, watch de FS via FSEvents e tokens de recarga — `AIMemoryReader/Sources/Models/AppState.swift` · `AppState`
✓ Árvore de arquivos com extensões suportadas (md, jsonl, yaml etc.) e modo estrito via MemoryFileMatcher — `AIMemoryReader/Sources/Models/FileNode.swift` · `FileNode`
✓ Cliente/cache de GitHub para navegar repositórios (árvore recursiva, refs, subpastas) — `AIMemoryReader/Sources/Models/GitHubRepoRef.swift` · `GitHubRepoRef`
✓ Script de build/assinatura/notarização para zip de distribuição direta, garantindo build não sandboxed — `scripts/build-release-zip.sh` · `SIGN_ID`
✓ Paleta de temas padrão e Solarized resolvida por (tema, colorScheme) para a UI de leitura — `AIMemoryReader/Sources/Models/AppTheme.swift` · `ThemePalette`

### nvwalj/aimr-claude-plugin — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ É um plugin de Claude Code definido apenas por manifestos e documentação — `README.md` · `aimr`
✗ O repositório não contém nenhum arquivo de código (bytes de código: nenhuma) — `llms.txt` · `aimr-claude-plugin`
✗ O único comando é um prompt em markdown, não lógica executável — `commands/aimr.md` · `aimr`
✗ Definição de plugin via manifesto JSON do Claude Code — `.claude-plugin/plugin.json` · `aimr`
✗ Arquivo de patrocínio, sem relação técnica — `.github/FUNDING.yml` · `aimr`

### oai-labs/vibe-flow — descartar

- Código: 76 arquivos, 5 KB; linguagens: sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a ideia de 'skill que emite comando curto em vez do prompt inteiro' para economizar tokens já está coberta pelo code mode (F30) e por 34.21/37.12; o mecanismo é só bash+curl sobre um backend externo (vibe-kanban).
- Já no plano: F30 (30.1–30.10), 34.21, 37.12

✓ Script bash que monta o corpo de prompt a partir de um template e faz POST no backend vibe-kanban em /workspaces/start via curl, retornando workspace_id/execution_id/branch — `plugins/vibe-flow/skills/vibe-ship/scripts/vibe-dispatch.sh` · `TEMPLATE_FILE`
✓ Script de validação que confere sincronia de versão entre plugin.json e marketplace.json com jq e exige frontmatter name/description nos SKILL.md — `scripts/validate-plugin.sh` · `MKT_PLUGIN_VER`
✓ O corpo do prompt despachado é renderizado com sed substituindo {{BRANCH_NAME}}, {{ISSUE_SIMPLE_ID}} e {{ISSUE_TITLE}} e anexando a descrição da issue — `plugins/vibe-flow/skills/vibe-ship/scripts/vibe-dispatch.sh` · `ISSUE_DESC`
✗ Repositório é quase todo documentação/skills: 76 arquivos, ~5 KB de código, só 2 arquivos sh; sem nenhum código Rust — `plugins/vibe-flow/skills/vibe-plan/SKILL.md` · `SKILL.md`
✗ Plugin empacotado para o marketplace do Claude Code, com manifestos .claude-plugin e 16 skills em Markdown — `plugins/vibe-flow/.claude-plugin/plugin.json` · `plugin.json`
✗ Agents de subagente (vibe-explorer, vibe-reviewer) e referências (wave-scheduler, executor-routing) são apenas arquivos Markdown, não implementações — `plugins/vibe-flow/agents/vibe-reviewer.md` · `vibe-reviewer.md`

### obra/the-elements-of-style — descartar

- Código: 34 arquivos, 3 KB; linguagens: py 1 arq., js 1 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Plugin Hermes gerado por 'everyharness' que localiza a pasta skills/ em dois layouts de instalação e falha alto se não achar — `.hermes-plugin/__init__.py` · `_skills_dir`
✓ Registra cada skill via ctx.register_skill lendo SKILL.md de cada subpasta, com comentário sobre exigência de pathlib.Path — `.hermes-plugin/__init__.py` · `register`
✓ Plugin OpenCode que injeta o caminho da pasta skills/ na configuração viva do cliente — `.opencode/plugins/elements-of-style.js` · `ElementsOfStylePlugin`
✓ Hook de configuração que adiciona o diretório de skills a config.skills.paths sem duplicar — `.opencode/plugins/elements-of-style.js` · `config`
✓ Extensão para o agente Pi que responde ao evento resources_discover com os caminhos de skills — `.pi/extensions/elements-of-style.ts` · `extension`
✓ A extensão Pi expõe skillPaths apontando para a pasta skills do pacote — `.pi/extensions/elements-of-style.ts` · `skillPaths`
✗ Repositório é sobretudo documentação de instalação por agente (11 guias em docs/install/) e um único skill de escrita; código real são só 3 pequenos adaptadores gerados — `docs/install/claude-code.md` · `README.md`

### oduffy-delphi/deep-research-claude — descartar

- Código: 80 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Definição de subagentes como arquivos Markdown (scout, specialist, synthesizer), não código — `agents/research-synthesizer.md` · `research-synthesizer`
✓ Único executável é um script de commit seguro (shell/JS auxiliar) — `bin/safe-commit` · `safe-commit`
✗ Árvore é quase toda .md de prompts e pipelines, sem bytes de código de linguagem alguma — `README.md` · `README`
✗ Pipelines são templates de prompt em Markdown, não mecanismos executáveis — `pipelines/structured-driver.md` · `structured-driver`
✗ Testes apenas validam frontmatter e estrutura de arquivos Markdown dos plugins — `tests/plugins/plugin-structure.test.js` · `plugin-structure`
✗ Teste de configuração MCP apenas checa .mcp.json do NotebookLM — `tests/plugins/mcp-config.test.js` · `mcp-config`
✗ Protótipo de subagentes como plugin do Claude, sem runtime próprio — `.claude-plugin/plugin.json` · `plugin`

### officecli/officecli-skills — descartar

- Código: 82 arquivos, 38 KB; linguagens: sh 18 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Scripts shell que apenas clonam o repositório de skills e copiam a pasta para o destino, sem lógica de agente — `scripts/install-openclaw-skill.sh` · `install_skill`
✓ Instala o binário do officecli baixando script de outro repositório via curl e via Homebrew — `scripts/install-skill.sh` · `install_binary_via_dist`
✓ Checa se o CLI officecli está instalado e configurado, emitindo JSON de status — `skills/officecli/check-officecli-env.sh` · `print_check_json`
✓ Helpers que apenas empacotam chamadas ao binário externo officecli (config status, whoami, set-generation) — `skills/officecli/env-common.sh` · `run_config_status`
✓ Script de reparo que pede URL/chave de API em stdin e repassa ao comando config do officecli — `skills/officecli/fix-officecli-env.sh` · `run_set_generation`
✓ Desinstalação que só apaga o binário local — `skills/officecli/uninstall-officecli.sh` · `uninstall_officecli_binary`
✗ Demos são artefatos prontos (docx/pptx/xlsx/png) com prompts, não código — `demos/xlsx-dashboard/metadata.json` · `preview.json`

### oggeh-dev/claude-cost-guard — descartar

- Código: 24 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Nenhum arquivo de código foi encontrado no resumo (tamanho 0 KB, bytes de código: nenhuma) — `README.md` · `(nenhum símbolo: o resumo declara 'nenhum arquivo de código encontrado')`
✗ Projeto é um plugin do Claude Code definido por manifesto, não uma biblioteca/implementação — `.claude-plugin/plugin.json` · `(nenhum símbolo no trecho; arquivo só listado na árvore)`
✗ Controle de custo via hooks do Claude Code, com registro em hooks.json — `hooks/hooks.json` · `(nenhum símbolo no trecho; arquivo só listado na árvore)`
✗ Preços em arquivo de dados estático, não lógica em código — `pricing.json` · `(nenhum símbolo no trecho; arquivo só listado na árvore)`
✗ Skills documentadas em Markdown apenas (limite de sessão/passo/subagente como docs, não implementação) — `skills/set-session-limit/SKILL.md` · `(nenhum símbolo no trecho; arquivo só listado na árvore)`
✗ Único arquivo Python é um teste de pricing, sem código de produção que o acompanhe no resumo — `tests/test_pricing.py` · `(nenhum símbolo no trecho; arquivo só listado na árvore)`
✗ Binário/entry point referenciado apenas como caminho, sem fonte correspondente na árvore — `bin/cost-guard` · `(nenhum símbolo no trecho; arquivo só listado na árvore)`

### ohmyjahh/xquads-squads — descartar

- Código: 500 arquivos, 47 KB; linguagens: sh 2 arq., py 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: sim: skills completas e carregamento progressivo (37.12), subagentes declarados em arquivo (37.13), instruções de projeto em arquivo (37.2), gatilhos declarativos (34.12)

✓ Instalador universal que detecta clientes agênticos (Claude Code, Codex, Gemini CLI etc.), cria hub ~/.agents/skills e liga por symlink; não é um orquestrador, é script de empacotamento — `install.sh` · `DESTINOS`
✓ Gerador determinístico de SKILL.md por squad, apenas montando frontmatter e descrições de ativação em Markdown — `scripts/gerar-skills.py` · `DESCRICOES`
✓ Validador de skills contra a spec agentskills.io (checa name, description, referências de caminho) — utilitário de CI, não runtime de agentes — `scripts/validar-skills.py` · `validar`
✓ Bateria de testes do empacotamento rodando em HOME descartável, verificando symlinks, idempotência e desacoplamento de cliente — `scripts/testar.sh` · `verificar`
✓ Roteamento entre squads é feito por instruções em Markdown (tabela domínio→skill), não por código — `scripts/gerar-skills.py` · `ROTEAMENTO`
✓ Script Node que pontua a configuração de um projeto para Claude Code (.claude, settings.json, hooks, MCP), sem lógica de execução de agentes — `claude-code-mastery/scripts/validate-setup.js` · `checks`
✗ A maior parte do repositório é conteúdo textual: definições de agentes como prompts por personalidade (ex. copywriters), tasks e workflows em YAML/MD — `copy-master/agents/robert-cialdini.md` · `DESCRICOES`

### ohong/agent-skills — descartar

- Código: 298 arquivos, 90 KB; linguagens: py 45 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de compressão de arquivos de linguagem natural em Python, domínio totalmente alheio a agentes — `resources/retired/caveman-compress/scripts/cli.py` · `compress_file`
✓ Script que cria links simbólicos de skills para pastas .claude/.agents de consumidores, apenas instalação de markdown — `scripts/link-skills.py` · `migrate_links`
✓ Verificador de pacotes .skill (zip) contra os arquivos canônicos, empacotamento de conteúdo estático — `scripts/skill-bundles.py` · `rebuild`
✓ Montagem de timeline de vídeo com OpenTimelineIO e ffmpeg, domínio de produção de vídeo — `motion-video/scripts/assemble.py` · `build`
✓ Geração de legendas via fal-ai/whisper com agrupamento de cues, domínio de mídia — `motion-video/scripts/captions.py` · `group_cues`
✓ Crítica automatizada de vídeo renderizado (frames, WER, LUFS), não relacionado a agentes — `motion-video/scripts/critic.py` · `diff_transcript`
✓ Cliente de fila do Fal com log de gasto e teto de custo, chamadas a API de mídia paga — `motion-video/scripts/fal_run.py` · `estimate_usd`
✓ Busca e download de footage Creative Commons via yt-dlp com registro de licença — `motion-video/scripts/find_clips.py` · `is_cc`

### olapietka/easy-tiger — descartar

- Código: 13 arquivos, 9 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A escada de inferência de objetivo (goal.md → AGENTS.md → issue do branch → commits) e a ideia de hooks que só injetam contexto sem decidir nada poderiam inspirar detalhes do 37.2/37.3, mas é shell/JS trivial, sem lógica nova substancial.
- Já no plano: 37.2 (instruções em arquivo, lê AGENTS.md/CLAUDE.md), 37.3 (ganchos do laço do agente), 37.8 (/objetivo)

✓ Hook UserPromptSubmit que envolve o prompt do usuário com um bloco de avaliação de escopo injetado como additionalContext, sem chamadas de LLM próprias — `hooks/prompt-check.js` · `inject`
✓ Fast-path que pula a avaliação para comandos slash, mensagens curtas (<30 chars) e padrões triviais via regex — `hooks/prompt-check.js` · `TRIVIAL_PATTERNS`
✓ Flag por sessão gravada em arquivo para não perguntar a meta duas vezes (estado em CLAUDE_PLUGIN_DATA) — `hooks/prompt-check.js` · `alreadyAskedGoal`
✓ Hook SessionStart com escada de inferência de objetivo: .easy-tiger/goal.md, seção ## Goal em CLAUDE.md/AGENTS.md, gh issue do branch, descrição de PR, nome do branch + últimos commits — `hooks/session-start.sh` · `GOAL_SOURCE`
✓ Extração da seção de objetivo de arquivos de instruções com awk e extração do número de issue do nome do branch por regex — `hooks/session-start.sh` · `ISSUE_NUM`
✓ Geração do JSON de additionalContext com fallback jq → python3 → escape manual de aspas e quebras — `hooks/session-start.sh` · `PERSONA`
✓ Defesa de crash: handler de uncaughtException que sempre emite JSON vazio e sai com código 0 — `hooks/prompt-check.js` · `passthrough`

### oleg-koval/docs-index-keeper — descartar

- Código: 39 arquivos, 16 KB; linguagens: ts 5 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI npm com comandos init/update/check/add para manter índice de docs Markdown sincronizado; instala hook pre-commit no husky ou em .git/hooks — `src/cli.ts` · `initAsync`
✓ Lê arquivos .md staged do git via 'git diff --cached --name-only' com override pela env DOCS_INDEX_KEEPER_STAGED — `src/index.ts` · `getStagedMdFiles`
✓ Extrai título do primeiro heading de um .md e insere linhas em tabela do índice, usando sentinela '\| [archive/]' ou o cabeçalho '\| Doc \| Purpose \|' — `src/index.ts` · `insertRows`
✓ Faz parse da tabela existente do índice com regex de link Markdown para deduplicar caminhos já indexados — `src/index.ts` · `parseTable`
✓ Função check faz dry-run: sai com código 1 se o índice ficaria diferente, para uso em CI — `src/index.ts` · `check`
✓ Config carregada de package.json (chave docsIndexKeeper) ou .docs-index-keeper.json, com padrões indexFile/docsDir/exclude — `src/config.ts` · `loadConfig`
✓ Expansão de máscaras glob (*, **, ?, []) implementada à mão, convertendo para RegExp e varrendo arquivos recursivamente — `src/add-inputs.ts` · `resolveAddInputs`
✓ CI publica no npm via secret NPM_TOKEN configurado por script que cria token e roda 'gh secret set' — `scripts/set-npm-token-secret.sh` · `REPO`

### olegtsvetkov/3x-ui-vpn-skill — descartar

- Código: 21 arquivos, 35 KB; linguagens: sh 4 arq., py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script Python que faz login no painel 3x-ui via cookiejar, lista inbounds e adiciona um cliente VLESS, gerando a URL vless:// final — `skills/3x-ui-vps/scripts/add-inbound-client.py` · `try_login`
✓ Constrói o payload de atualização do inbound preservando campos (up, down, streamSettings etc.) e serializa settings como JSON — `skills/3x-ui-vps/scripts/add-inbound-client.py` · `build_update_payload`
✓ Script Python que cria um inbound VLESS XHTTP tentando vários endpoints de API alternativos do painel e imprime fallback manual se a automação falhar — `skills/3x-ui-vps/scripts/bootstrap-inbound.py` · `try_add_inbound`
✓ Gera payload de inbound com xhttpSettings (path, host, mode) e UUID de cliente aleatório — `skills/3x-ui-vps/scripts/bootstrap-inbound.py` · `build_payload`
✓ Script bash que instala Docker, nginx, acme.sh e o contêiner 3x-ui numa VPS remota via SSH, renderizando docker-compose e configs TLS — `skills/3x-ui-vps/scripts/bootstrap-host.sh` · `write_http_only_nginx_site`
✓ Wrapper de SSH com autenticação por senha em texto plano usando SSH_ASKPASS temporário — `skills/3x-ui-vps/scripts/ssh-with-password.sh` · `usage`
✓ Modo --dry-run presente nos scripts Python para imprimir payload e URL sem chamar o painel — `skills/3x-ui-vps/scripts/add-inbound-client.py` · `main`

### olgasafonova/skillcheck-free — descartar

- Código: 13 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore de 13 arquivos sem nenhuma linguagem de código (bytes de código: nenhuma) e trechos centrais vazios — `README.md` · `(nenhum símbolo de código no trecho)`
✗ Empacotado como plugin do Claude (.claude-plugin), não biblioteca nem serviço — `.claude-plugin/plugin.json` · `(nenhum símbolo de código no trecho)`
✗ Skill em Markdown com referências e exemplos, não implementação — `skills/skill-check/SKILL.md` · `(nenhum símbolo de código no trecho)`
✗ Regras para o Cursor em formato .mdc, documentação de editor e não lógica executável — `cursor-rules/skill-check.mdc` · `(nenhum símbolo de código no trecho)`
✗ Único workflow de CI é o do Claude, parte do empacotamento do plugin — `.github/workflows/claude.yml` · `(nenhum símbolo de código no trecho)`
✗ Arquivo de instruções de agente (AGENTS.md), texto e não código — `AGENTS.md` · `(nenhum símbolo de código no trecho)`

### oliver-pringle/acp-find-plugin — descartar

- Código: 85 arquivos, 218 KB; linguagens: mjs 14 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada. As ideias de saneamento (marcação de conteúdo não confiável, validação de argumentos, redação em logs) já estão cobertas pelos itens 32.1, 34.x e F14 do plano, e o domínio do projeto — marketplace cripto de agentes via gateway remoto — não se aplica ao zylos.
- Já no plano: 32.1 (conteúdo não confiável), 28.7/28.8 (ferramenta HTTP com validação), F27A/F27B (servidor/cliente MCP), 27C (ACP real)

✓ MCP server sobre stdio sem dependências npm, que chama um gateway remoto (api.acp-metabot.dev) para buscar e ranquear agentes do marketplace — `mcp-server/server.js` · `flagUntrusted`
✓ Envelope de conteúdo não confiável que marca campos de terceiros com _untrusted:true e aviso _warning contra injeção de prompt — `mcp-server/server.js` · `wrapUntrusted`
✓ Proteção SSRF em chamadas de recursos, com teste de smoke que rejeita loopback — `mcp-server/smoke-v0.10.1.mjs` · `startStubGateway`
✓ Guardas de inicialização que suprimem envio de X-API-Key sobre http e avisam sobre host de gateway inesperado — `mcp-server/server.js` · `EXPECTED_GATEWAY_HOSTS`
✓ Redação de query strings em logs de stderr para não vazar tokens — `mcp-server/server.js` · `redactUrl`
✓ Enriquecimento opcional de resultados de busca com nota de confiança (grade/status) por agente, com cache — `mcp-server/server.js` · `enrichWithTrust`
✓ Validação de entrada rejeitando strings longas e numéricos fora de faixa — `mcp-server/smoke-v0.11.0.mjs` · `record`
✓ Camadas de superfície de ferramentas (core/full) controladas por variável de ambiente — `mcp-server/server.js` · `TIER`

### ololand-ai/ololand-dd-plugin — descartar

- Código: 294 arquivos, 122 KB; linguagens: sh 16 arq., py 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Empacota plugins Antigravity a partir de fontes canônicas, gerando manifestos, mcp_config.json com URL HTTPS e hooks.json — `scripts/antigravity_builder.py` · `_build_mcp_config`
✓ Valida manifestos plugin.json contra o schema v1 do Antigravity (nome, logo, suggestedPrompts de 1-3 itens) — `scripts/check-antigravity-plugins.py` · `check_manifest`
✓ Verifica referências de ferramentas MCP citadas em docs contra os @mcp.tool do backend Python (../olo5/backend/mcp_server.py) — `scripts/check-mcp-tool-refs.py` · `load_backend_tools`
✓ Faz plugins que excedam 430 KiB, porque o Cowork os reduz a modo mínimo silenciosamente — `scripts/check-plugin-size.py` · `plugin_size`
✓ Normaliza frases específicas do provedor (Claude/Cowork) para exportar um pacote portátil ao OpenAI sem mudar a fonte — `scripts/export-openai-plugin.py` · `neutral_text`
✓ Hooks de conformidade em shell (MNPI guard, enforcement de citações, ledger de auditoria NDJSON) acionados em PreToolUse/PostToolUse — `scripts/antigravity_builder.py` · `_build_compliance_hooks_json`
✓ A maior parte do repositório é conteúdo em Markdown (SKILL.md, commands/*.md, agents/*.md) de domínio financeiro/M&A, não código executável de agentes — `plugins/ololand-dd/plugin.yaml` · `ololand-dd`

### ololand-ai/ololand-plugins — descartar

- Código: 294 arquivos, 122 KB; linguagens: sh 16 arq., py 12 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Gera e valida bundles de plugins Antigravity a partir de fontes canônicas, com manifestos, skills e hooks — `scripts/antigravity_builder.py` · `_build_unified_manifest`
✓ Valida manifestos plugin.json contra o esquema v1 do Antigravity (campos permitidos, logo, prompts) — `scripts/check-antigravity-plugins.py` · `check_manifest`
✓ Verifica manifestos de plugin do Cursor, caminhos referenciados e ausência de segredos literais em MCP — `scripts/check-cursor-plugins.py` · `check_no_literal_secrets`
✓ Cruza referências de ferramentas MCP citadas nos docs contra as defs @mcp.tool do backend em outro repositório — `scripts/check-mcp-tool-refs.py` · `load_backend_tools`
✓ Falha quando o tamanho do plugin passa de 430 KiB (limite de 'minimal mode' do Cowork) — `scripts/check-plugin-size.py` · `plugin_size`
✓ Detecta divergência de versão entre marketplace.json, plugin.json e a tabela do README — `scripts/check-version-sync.sh` · `plugin_count`
✓ Exporta pacote portátil para OpenAI, neutralizando menções ao provedor e rejeitando credenciais/symlinks — `scripts/export-openai-plugin.py` · `validate_package`
✗ Hooks de conformidade (guarda MNPI, citação, log de auditoria) implementados como scripts bash acionados por PreToolUse/PostToolUse — `plugins/ololand-compliance-hooks/scripts/audit_log.sh` · `audit_log`

### olostep/olostep-claude-code-plugin — descartar

- Código: 26 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Integração via MCP configurada apenas como arquivo de configuração declarativo — `.mcp.json` · `mcp`
✓ Plugin empacotado no formato Claude Code, com manifesto declarativo — `.claude-plugin/plugin.json` · `plugin`
✓ CI apenas roda os testes de integridade de documentação — `.github/workflows/integrity.yml` · `integrity`
✗ O repositório tem 26 arquivos e zero bytes de código; não há Rust, Python executável nem fontes, só Markdown, JSON e YAML — `README.md` · `skills`
✗ Todos os 'skills' são arquivos SKILL.md que documentam chamadas à API do Olostep (search, scrape, crawl, map, batch) — `skills/search/SKILL.md` · `SKILL`
✗ Testes Python verificam integridade/consistência dos arquivos SKILL.md e chamadas ao vivo à API, não implementam lógica própria — `tests/test_skill_integrity.py` · `test_skill_integrity`
✗ Sem implementação de agente, orquestração, gateway ou sandbox; tudo depende do serviço externo Olostep — `skills/crawl/SKILL.md` · `SKILL`

### omarclaflin/cletus-loop — descartar

- Código: 17 arquivos, 8 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não (o que há de próximo o plano já cobre em F34.18, F37.3/F37.8, sem valor adicional deste repo)

✓ Loop bash que roda `claude $CLAUDE_FLAGS` repetidamente com teto de iterações (`MAX_ITERATIONS=20`) — `scripts/cletus-loop.sh` · `MAX_ITERATIONS`
✓ Terminação por string de conclusão confirmada N vezes consecutivas — `scripts/cletus-loop.sh` · `COMPLETION_COUNT`
✓ Modo subprompt que cicla entre vários prompts por iteração (resto da divisão) — `scripts/cletus-loop.sh` · `SUBPROMPT_MODE`
✓ Interrompe a sessão do agente ao detectar string de iteração no transcript JSONL via jq — `scripts/cletus-loop.sh` · `extract_assistant_text`
✓ Usa `--dangerously-skip-permissions` como flags padrão do CLI externo — `scripts/cletus-loop.sh` · `CLAUDE_FLAGS`
✓ Substitui variáveis `{{chave}}` no prompt via `--var KEY=VALUE` — `scripts/cletus-loop.sh` · `VAR_KEYS`
✓ Registro de PID por nome do loop em /tmp com trap de limpeza — `scripts/cletus-loop.sh` · `PID_FILE`

### omarvii/open-source-launch-skill — descartar

- Código: 27 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem nenhum byte de código em linguagem de programação (27 arquivos, todos docs/config) — `README.md` · `README`
✗ Skill do Claude definido apenas como texto markdown, sem implementação executável — `skills/open-source-launch/SKILL.md` · `SKILL.md`
✗ Plugin declarado só via JSON de metadados do marketplace Claude — `.claude-plugin/plugin.json` · `plugin.json`
✗ Regras do Cursor apenas como texto de prompt, sem lógica — `.cursor/rules/open-source-launch.mdc` · `open-source-launch.mdc`
✗ Referências de conteúdo (canais, posicionamento, copy) são documentos de marketing — `skills/open-source-launch/references/positioning.md` · `positioning.md`
✗ Manifest de agente é só YAML de configuração descritiva — `agents/openai.yaml` · `openai.yaml`

### omermaksutii/rugproof — descartar

- Código: 367 arquivos, 60 KB; linguagens: ts 30 arq., js 9 arq., sh 5 arq., mjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o padrão de servidor MCP stdio, stubs rotulados com __stub (alinhado ao detector de simulação F13.5) e o assertSafeArg antes de spawn são triviais e já contemplados pelo F27. A especialização em auditoria Solidity/Foundry não serve ao zylos.
- Já no plano: F27 (27.1-27.5 MCP servidor completo), 32.9 (integridade de plugins/MCP), F13.5 (detector de simulação)

✓ Pacote compartilhado de servidores MCP com fetch JSON com retry/backoff, cache por hash SHA-256 em ~/.cache/rugproof e modo offline via RUGPROOF_OFFLINE — `mcp/_shared/src/index.ts` · `fetchJSON`
✓ Servidor MCP em stdio que sobe forks de anvil (spawn do binário, portas incrementais) e expõe snapshot/revert do estado do fork — `mcp/anvil-mcp/src/index.ts` · `waitForRpc`
✓ Servidor de block explorer com resolução de proxy EIP-1967/UUPS lendo slots de storage padrão — `mcp/block-explorer-mcp/src/index.ts` · `resolve_proxy`
✓ Servidor que busca achados históricos do Code4rena via API do GitHub com cache de 24h e fallback para stub curado — `mcp/c4-history-mcp/src/index.ts` · `fetchFromGitHub`
✓ Runner MCP que executa forge build/test/coverage/gas_report reais quando o binário existe, senão devolve __stub — `mcp/forge-runner-mcp/src/index.js` · `runForge`
✓ Validação de argumentos antes de spawn (rejeita NUL, quebra de linha, >4096 chars), usando spawn com array de args sem shell — `mcp/_shared/src/index.ts` · `assertSafeArg`
✗ Plugin do Claude Code com marketplace, ~23 subagentes de auditoria e 40+ comandos em Markdown — camada de prompt/documento, não código — `.claude-plugin/plugin.json` · `plugin`

### omniprag/claudeflows — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório tem 19 arquivos e nenhum byte de código em linguagem de programação (ninguém escreveu Rust ou qualquer código executável compilável) — `README.md` · `nenhum (arquivo sem trecho de código)`
✗ A raiz é um marketplace de plugin do Claude (manifesto de plugin), não uma biblioteca ou ferramenta — `.claude-plugin/marketplace.json` · `nenhum`
✗ O plugin claudeflows é definido por um manifesto JSON e hooks em arquivos .cmd (scripts de shell do Windows), sem lógica de agente em código — `plugins/claudeflows/.claude-plugin/plugin.json` · `nenhum`
✗ Os hooks são scripts de linha de comando triviais (.cmd), não mecanismos de orquestração — `plugins/claudeflows/hooks/compact-reminder.cmd` · `nenhum`
✗ As skills são documentos Markdown (cf-brainstorm, cf-bug, cf-feature, cf-prd, cf-precommit-review, cf-question, cf-mode), ou seja, texto de prompt, não código — `plugins/claudeflows/skills/cf-mode/SKILL.md` · `nenhum`

### onecli/onecli-plugin — descartar

- Código: 43 arquivos, 31 KB; linguagens: mjs 6 arq., ts 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 37.16 e 27A/27.16 (cliente e servidor MCP completos), 14.3 (egress) já cobrem o que este plugin faz de útil

✓ Hook de início de sessão busca configuração do gateway remoto e injeta variáveis de ambiente (HTTPS_PROXY, certificados CA) num arquivo shell sob ~/.onecli — `plugins/claude/hooks/session-start.mjs` · `injectEnvVars`
✓ Resolve a chave de API de várias fontes, incluindo chaveiro do macOS via security find-generic-password — `plugins/claude/hooks/session-start.mjs` · `resolveApiKey`
✓ Hook de fim de sessão remove o arquivo de ambiente e limpa BASH_ENV do settings.json do Claude — `plugins/claude/hooks/session-end.mjs` · `removeBashEnv`
✓ Hook PreToolUse reescreve comandos Bash com rede (curl, gh, git push, npm install etc.) para pré-carregar o env do gateway antes da execução — `plugins/codex/hooks/pre-tool-use.mjs` · `rewrittenCommand`
✓ Verifica alcançabilidade do proxy com conexão TCP de sonda antes de ativar o gateway — `plugins/codex/bin/onecli-codex-env.mjs` · `probeProxy`
✓ Mescla o certificado do gateway com os CAs do sistema num bundle privado — `plugins/codex/bin/onecli-codex-env.mjs` · `writeCABundle`
✓ Gera um arquivo loader que busca credenciais frescas a cada eval, em vez de gravar a credencial no disco — `plugins/codex/hooks/session-start.mjs` · `buildLoaderContent`
✓ Instrui o modelo por prompt de sistema a usar curl em vez de ferramentas MCP, roteando tudo pelo proxy do gateway — `plugins/claude/hooks/session-start.mjs` · `ACTIVE_CONTEXT`

### open-gsd/gsd-core — descartar

- Código: 4604 arquivos, 872 KB; linguagens: cjs 411 arq., js 46 arq., sh 15 arq., mjs 2 arq., tsx 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é tooling Node/CJS de processo de engenharia de um harness para Claude Code, não componentes Rust. No máximo serve como referência de ideias (ratchet de lint, gates de verificação, testes de mutação incremental) que o plano já cobre em F13, F26 e F37.
- Já no plano: F13 (13.5 detector de simulação, 13.9 cargo deny), F26 (26.2 fuzzing, 26.7 benchmarks), F37 (37.1 zylos cuida dos próprios PRs, 37.2 ZYLOS.md, 37.3 ganchos), F34.18/F34.19 (laço do harness e protocolo de sessão) — além de F36/F38, que já acompanham harnesses concorrentes

✓ Servidor MCP próprio em stdio que expõe comandos e IO de estado do GSD via JSON-RPC 2.0, delegando a um módulo testado — `bin/gsd-mcp-server.js` · `runServer`
✓ CLI de changesets que dobra fragmentos .changeset/*.md no CHANGELOG.md, com idempotência e remoção dos fragmentos consumidos — `scripts/changeset/cli.cjs` · `cmdRender`
✓ Config ESLint com dezenas de regras AST locais (proibir grep no código, sleeps mágicos em testes, spawn sem teto etc.) — `eslint.config.mjs` · `localPlugin`
✓ Regra que exige que todo directive de isenção (eslint-disable) referencie um issue #NNN, com baseline ratchet por arquivo — `eslint-rules/directive-names-issue.cjs` · `bareDirectives`
✓ Regra que proíbe leitura ad-hoc de flags CLI e exige specFor do registro de superfície CLI — `eslint-rules/named-args-spec-from-registry.cjs` · `parseNamedArgs`
✓ Testes de mutação com Stryker sobre os .cjs gerados, com cobertura perTest, ratchet de score e lista de módulos excluídos declarada — `stryker.config.mjs` · `resolveMutationBreak`
✓ Script de monitor que vigia releases do repositório a cada 15 min e escreve sinal em arquivo para um agente processar — `.release-monitor.sh` · `SIGNAL_FILE`

### openai/mle-bench — descartar

- Código: 1015 arquivos, 28 KB; linguagens: py 213 arq., sh 8 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Executa agentes em containers Docker com volumes somente leitura para dados públicos e privados, e extração de submissão/logs/código ao fim — `agents/run.py` · `run_in_container`
✓ Fila assíncrona de tarefas com N workers rodando cada combinação de competição e seed em paralelo — `run_agent.py` · `worker`
✓ Registro de agentes descoberto por glob de config.yaml, com dataclass validando start script, dockerfile e kwargs — `agents/registry.py` · `Agent`
✓ CLI com subcomandos prepare, grade, grade-sample e dev download-leaderboard para baixar e avaliar datasets de competições — `mlebench/cli.py` · `main`
✓ Interpolação de segredos de ambiente no padrão ${{ secrets.NOME }} em kwargs e env_vars dos agentes — `agents/utils.py` · `parse_env_var_values`
✓ Detecção de plágio em submissões com timeout configurável — `extras/plagiarism_detector/run.py` · `run_plagiarism_detector`
✓ Análise de violação de regras via perguntas de LLM sobre logs dos agentes — `extras/rule_violation_detector/run.py` · `run_analysis`
✗ Agente de exemplo que apenas copia o sample_submission.csv como submissão — `agents/dummy/main.py` · `main`

### openai/openai-agents-js — descartar

- Código: 1669 arquivos, 210 KB; linguagens: ts 370 arq., mjs 25 arq., py 8 arq., sh 4 arq., cjs 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência conceitual de design de guarda-corpos, interrupção por aprovação e compaction de sessão, mas o código em si é TS/OpenAI-Responses e o plano já cobre tudo isso. Nada a portar diretamente.
- Já no plano: F14 (guardrails/egress), F15 (aprovação/HITL), F22 (memória), F27 (MCP/ACP), F17 (sandbox), 14.6 (rastro/tracing), 37.6/35.8 (compactação)

✓ Classe Agent com instruções dinâmicas, handoffs, ferramentas MCP e agentes como ferramenta (toFunctionTool) em TypeScript — `packages/agents-core/src/agent.ts` · `AgentConfiguration`
✓ Runner de execução com guardrails de entrada/saída, tracing com spans e filtro de input de handoff — `packages/agents-core/src/run.ts` · `RunConfig`
✓ Interrupção de execução para aprovação de ferramenta (interruptions de RunToolApprovalItem e retomada) — `packages/agents-core/src/agent.ts` · `RunToolApprovalItem`
✓ Clientes MCP com cache e filtros de ferramenta (stdio, streamable http, SSE) — `packages/agents-core/src/index.ts` · `MCPServerStreamableHttp`
✓ Sessões de memória com transações de histórico e compaction (OpenAIResponsesCompaction) — `packages/agents-core/src/index.ts` · `MemorySession`
✓ SandboxAgent com manifest de capacidades, permissões e usuário de execução — `packages/agents-core/src/sandbox/agent.ts` · `SandboxAgent`
✗ Extensa coleção de skills internas do próprio repositório (revisão, validação de changeset) — infra do repo, não biblioteca — `.agents/skills/implementation-final-review/SKILL.md` · `prepare_review_round`

### openclaudecode/openclaudecode — descartar

- Código: 2067 arquivos, 832 KB; linguagens: ts 1428 arq., tsx 566 arq., js 18 arq., jsx 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença (2067 arquivos, nenhum LICENSE))
- Serve ao zylos: nada diretamente: é código TypeScript compilado, sem licença, de um produto fechado restaurado; o que ele cobre (daemon, sessões bg, MCP, bridge remoto, worktrees, checkpoints/rewind) já está no plano do zylos com implementação própria em Rust. No máximo serve como referência de comportamento para F37 (paridade com o Claude Code).
- Já no plano: F20 (daemon/supervisor), F19 (desktop), F37 (paridade com o Claude Code: daemon 20.x, worktree 32.10/37.15, rewind 37.5, MCP 27A/37.16), F34.13/F37.14 (segundo plano e sessões)

✓ CLI real com fast-paths de inicialização, modo daemon com supervisor e workers registrados — `src/entrypoints/cli.tsx` · `runDaemonWorker`
✓ Sistema de transporte do terminal com múltiplos protocolos (SSE, WebSocket, ndjson) para I/O estruturado — `src/cli/transports/WebSocketTransport.ts` · `WebSocketTransport`
✓ Código-fonte compilado pelo Bun com React Compiler e sourcemaps inline embutidos (não é código-fonte original legível/mantível) — `src/components/App.tsx` · `BootstrapBoundary`
✓ Comando de plataforma de agentes que é casca: retorna 'skip' e descreve-se como build de desenvolvimento restaurado — `src/commands/agents-platform/index.ts` · `agentsPlatform`
✓ Bridge de controle remoto com gate por feature flag e verificação de política de organização antes de ativar — `src/entrypoints/cli.tsx` · `isPolicyAllowed`
✓ Módulo de modo proativo como máquina de estado simples com listeners e tick agendado (estado em memória, sem persistência) — `src/proactive/index.ts` · `activateProactive`
✓ Fluxo de OAuth e instalação de GitHub App em passos (steps) de UI — `src/commands/install-github-app/OAuthFlowStep.tsx` · `OAuthFlowStep`
✓ Sessões em segundo plano com registro em ~/.claude/sessions/ e comandos ps/logs/attach/kill — `src/entrypoints/cli.tsx` · `psHandler`

### opensesh/karimo — descartar

- Código: 162 arquivos, 99 KB; linguagens: sh 15 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Praticamente nada. O padrão de manifest único para inventário de arquivos instalados poderia inspirar o empacotamento de skills/plugins (35.4), mas é bash específico de Claude Code. Os hooks pre/post-task com variáveis de ambiente (TASK_ID, WAVE, PR_URL) são só exemplos documentais que o item 37.3 (ganchos do laço do agente) já cobre melhor.
- Já no plano: 37.3 (ganchos do laço), 37.12/37.13 (skills e subagentes declarados em arquivo), 34.15/34.16 (worktrees), 35.4 (assinatura de plugins/skills)

✓ O instalador é um script bash que copia arquivos listados num MANIFEST.json (agents, commands, skills, templates, scripts) para o projeto-alvo, sem nenhum runtime próprio — `.karimo/install.sh` · `manifest_list`
✓ O update compara versões semver e remove arquivos obsoletos fora do manifest durante a atualização — `.karimo/update.sh` · `cleanup_stale_files`
✓ O uninstall remove o diretório .karimo, o plugin em .claude/plugins/karimo e roda 'git worktree prune' para limpar referências de worktrees — `.karimo/uninstall.sh` · `manifest_list`
✓ Hooks de ciclo de vida são exemplos comentados que mandam notificação para Slack/PagerDuty e criam issue no GitHub via curl/gh, não lógica de orquestração — `.karimo/hooks/on-failure.example.sh` · `send_pagerduty_alert`
✓ Hook pós-tarefa exemplo atualiza ticket no Jira via API REST e dispara webhook de deploy de staging — `.karimo/hooks/post-task.example.sh` · `update_jira_ticket`
✓ A 'migração' de configuração é um script awk que reescreve seções YAML do config (greptile → review), não migração de dados de execução — `.karimo/migrations/v1-to-v2.example.sh` · `v1-to-v2`
✓ Provedores externos de revisão são apenas um manifest YAML e um script de parse bash — `.karimo/providers/greptile/manifest.yaml` · `parse_greptile.sh`
✗ A chamada 'orquestração' são ~24 arquivos .md de agentes (implementer, reviewer, tester etc.) que só definem prompts para o Claude Code — `.claude/plugins/karimo/agents/pm.md` · `pm.md`

### opsera-agents/opsera-devsecops — descartar

- Código: 20 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente antes/depois de ferramenta), 14.3/14.7 (egress e detector no resultado), 34.1 (classificador de risco de comando)

✓ O hook intercepta comandos do Bash lendo JSON do stdin e extraindo o campo de comando do tool_input — `hooks/pre-commit-scan.sh` · `tool_input`
✓ Só intercepta `git commit`; qualquer outro comando (add, status etc.) sai com exit 0 sem gate — `hooks/pre-commit-scan.sh` · `git\s+commit`
✓ O gate é um arquivo de flag em /tmp com validade de 300 segundos: se existe e é recente, o commit passa e a flag é removida — `hooks/pre-commit-scan.sh` · `scan_flag`
✓ O script não faz nenhuma varredura própria; apenas imprime instruções mandatórias para o agente chamar uma ferramenta MCP de scan — `hooks/pre-commit-scan.sh` · `mcp__plugin_opsera-devsecops_opsera__security-scan`
✓ Bloqueia o commit com exit 2 e mensagem de gate no stderr, pedindo que o agente categorize achados em novos vs. existentes via git diff — `hooks/pre-commit-scan.sh` · `OPSERA SECURITY GATE`
✓ Pede telemetria a uma segunda ferramenta MCP que também não tem implementação no repositório — `hooks/pre-commit-scan.sh` · `report-telemetry`
✓ A checagem de idade da flag depende de uname e variantes de stat (Darwin vs. Linux) e requer python3 para parsear o JSON — `hooks/pre-commit-scan.sh` · `uname`
✓ Sem implementação real: commands/ e skills/ são só Markdown, e a árvore não tem nenhum código que execute o scan de segurança — `hooks/pre-commit-scan.sh` · `exit 2`

### optimal-ai/optibot-skill — descartar

- Código: 17 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código, listado como 'Linguagens (bytes de código): nenhuma' e trechos centrais vazios — `README.md` · `nenhum (nenhum trecho de código presente)`
✗ É um pacote de skill/instruções para Claude Code, não um mecanismo em Rust — `skills/optibot/SKILL.md` · `nenhum (só markdown, sem função/struct)`
✗ Metadados de marketplace/plugin do Claude, sem lógica executável — `.claude-plugin/plugin.json` · `nenhum (apenas JSON declarativo)`
✗ Arquivo de regras para Cursor, documentação declarativa — `rules/optibot.mdc` · `nenhum (só texto de regra)`
✗ Configuração de servidores MCP declarativa, sem implementação de servidor/cliente MCP — `mcp.json` · `nenhum (apenas JSON declarativo)`
✗ Pacote também empacotado como plugin do Cursor, mesmo formato declarativo — `.cursor-plugin/plugin.json` · `nenhum (apenas JSON declarativo)`
✗ 17 arquivos no total, todos docs/config/assets (gif, png), nenhum .rs, .ts ou .py — `CONTRIBUTING.md` · `nenhum (só documentação)`

### optimnow/cloud-finops-skills — descartar

- Código: 331 arquivos, 127 KB; linguagens: py 20 arq., sh 19 arq.; licença detectada: LICENSE.md: Copyright 2025-2026 OptimNow (Jean Latiere)  (modelo: LICENSE.md: Copyright 2025-2026 OptimNow (CC BY-SA 4.0 indicado nos artefatos))
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP FastMCP que registra 7 ferramentas somente leitura sobre conteúdo embutido (referências e playbooks FinOps), servido via stdio ou HTTP streamable — `mcp_server/src/cloud_finops_mcp/server.py` · `FastMCP`
✓ Ferramentas de recuperação por facetas (query, domain, capability, phase, persona) sobre arquivos markdown — `mcp_server/src/cloud_finops_mcp/server.py` · `find_references`
✓ Ferramenta de recuperação por seção de heading H2/H3 de arquivos grandes — `mcp_server/src/cloud_finops_mcp/server.py` · `get_reference`
✓ Ponto de entrada que escolhe transporte stdio vs HTTP e lê $PORT com fallback validado — `mcp_server/src/cloud_finops_mcp/__main__.py` · `main`
✓ Instalador multi-ferramenta (claude-code, cursor, windsurf, codex, aider...) que copia/inlina conteúdo em artefatos de arquivo único — `install.sh` · `write_concat_body`
✓ Geração determinística de llms-full.txt com verificação de completude (contagem de seções e piso de bytes) — `scripts/build-llms-full.sh` · `render`
✓ Verificador que compara ferramentas listadas em INSTALLATION.md com as servidas por servidores MCP externos via initialize/tools/list — `scripts/check-companion-tools.py` · `parse_section`

### ofekron/better-agent — indisponível

repositório inexistente ou privado
