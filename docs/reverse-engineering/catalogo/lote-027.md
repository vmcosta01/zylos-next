# Catálogo — lote 027

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 6 · descartar 40 · indisponível 3 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [josephschmitt/monocle](https://github.com/josephschmitt/monocle) | analisar a fundo | Código Go real e testado de um motor de revisão humana no laço do agente (hooks de ciclo de vida, socket com eventos push, MCP com canais experimentais), mecanismo que o plano cobre apenas fragmentadamente. |
| 2 | [jae-jae/g-search-mcp](https://github.com/jae-jae/g-search-mcp) | garimpar | Servidor MCP real e pequeno (TypeScript/Playwright) com uma única ferramenta de busca no Google via navegador sem API, com evasão de detecção — mecanismo concreto, mas escopo mínimo |
| 3 | [jakedismo/codegraph-rust](https://github.com/jakedismo/codegraph-rust) | garimpar | Código Rust real e denso (grafo lock-free, SurrealDB, MCP, agentes ReAct/LATS/Reflexion, RAG/vetores locais), mas é um motor de indexação de código para MCP — lacunar demais para virar base do zylos, com algo a garimpar nos vetores/RAG e no grafo concorrente. |
| 4 | [jeffallan/claude-skills](https://github.com/jeffallan/claude-skills) | garimpar | Tem código Python real e executável (guard.pyz de governança de tickets com RED/GREEN, tamper-scan, hooks), além de ~dezenas de skills Markdown estruturadas; nada de Rust, mas os mecanismos de disciplina de execução e o formato de skills são diretamente aproveitáveis. |
| 5 | [jfrog/claude-plugin](https://github.com/jfrog/claude-plugin) | garimpar | Plugin JFrog para Claude Code/Cursor/Codex/Copilot com hooks de sessão e de eventos que registram evidência de processo por harness — mecanismo concreto de captura de eventos e injeção de contexto, mas em JavaScript e acoplado ao ecossistema JFrog. |
| 6 | [jianshuo/ccglass](https://github.com/jianshuo/ccglass) | garimpar | Ferramenta JS de proxy MITM de tráfego LLM com dashboard, store content-addressed e métricas de uso/custo — mecanismos concretos e reaproveitáveis que o plano não cobre por completo. |
| 7 | [k-dense-ai/scientific-agent-skills](https://github.com/k-dense-ai/scientific-agent-skills) | garimpar | Código Python real e de qualidade (autoscill que observa sessões e propõe skills, pipeline de segurança de skills), mas é um catálogo de skills científicas em Python/Markdown, não Rust; vale garimpar mecanismos pontuais, não assimilar o conjunto. |
| 8 | [jackatzmon/genie-method](https://github.com/jackatzmon/genie-method) | descartar | Sem nenhum código real: 5 arquivos de documentação/config (README, SKILL.md, plugin.json), zero bytes de código em qualquer linguagem. |
| 9 | [jackzhaojin/ai-builder-kit](https://github.com/jackzhaojin/ai-builder-kit) | descartar | É um marketplace de skills/plugins para Claude Code (documentação, scripts Python/JS de vídeo, diagramas e validação), sem código de agentes/orquestração reutilizável em Rust. |
| 10 | [jaequery/dot-claude](https://github.com/jaequery/dot-claude) | descartar | Coleção de skills/prompts e scripts de nicho (SEO, marketing, narração em macOS) para plugins do Claude Code; nada de arquitetura de orquestração de agentes reaproveitável em Rust pelo zylos. |
| 11 | [jaiminbrahmbhatt/global-entry-appointment-scanner](https://github.com/jaiminbrahmbhatt/global-entry-appointment-scanner) | descartar | Scanner Python específico de vagas de Global Entry (API do CBP); código real e testado, mas domínio e linguagem não servem ao zylos. |
| 12 | [jamalbelilet/xcode-cloud-plugin](https://github.com/jamalbelilet/xcode-cloud-plugin) | descartar | Plugin MCP em TypeScript só para a API do Xcode Cloud (CI da Apple), domínio específico sem mecanismo reaproveitável para o zylos. |
| 13 | [jame581/godotprompter](https://github.com/jame581/godotprompter) | descartar | É um pacote de prompts/skills em Markdown para agentes Godot (Claude Code etc.); o único código real são scripts Node de empacotamento/validação, sem mecanismo reaproveitável ao zylos. |
| 14 | [jarrodwatts/claude-hud](https://github.com/jarrodwatts/claude-hud) | descartar | Status line/HUD em TypeScript para o Claude Code, sem mecanismo reaproveitável ao núcleo Rust do zylos; é visualização de sessão local, já coberta pelo rastro do cockpit. |
| 15 | [jaskaranhundal/usap-skills](https://github.com/jaskaranhundal/usap-skills) | descartar | Catálogo de ~80 skills em Markdown (SEG/DevSecOps) com prompts e adapters MCP mínimos em Python; nada de orquestração de agentes em Rust nem mecanismo reaproveitável pelo zylos. |
| 16 | [jaspergreen/moeba-claude-channel](https://github.com/jaspergreen/moeba-claude-channel) | descartar | Ponte proprietária TypeScript entre Claude Code e o serviço SaaS Moeba (OAuth, SSE, nuvem externa), sem mecanismo genérico que o plano não cubra melhor já nas fases de canais e interop. |
| 17 | [javiarmesto/aldc-al-development-collection](https://github.com/javiarmesto/aldc-al-development-collection) | descartar | É um pacote de plugin/skills/prompts em Markdown para desenvolvimento Dynamics AL (Business Central) com um pouco de JS de validação de conformidade; quase nada é mecanismo de execução de agentes reaproveitável ao zylos. |
| 18 | [javiarmesto/aldc-al-development-collection-for-github-copilot](https://github.com/javiarmesto/aldc-al-development-collection-for-github-copilot) | descartar | Coleção de prompts/skills Markdown e scripts Node de validação de conformidade para desenvolvimento AL (Business Central), sem mecanismo de orquestração de agentes reaproveitável em Rust para o zylos. |
| 19 | [jazz1x/harnish](https://github.com/jazz1x/harnish) | descartar | Plugin/skill em Python+Bash para Claude Code (gestão de 'assets' e progresso em JSONL), sem Rust e sem mecanismo novo para o zylos |
| 20 | [jbellsolutions/boris-cherny-claude-code](https://github.com/jbellsolutions/boris-cherny-claude-code) | descartar | Não é código de agentes: é um site estático de curso em JavaScript/markdown com prompts de Claude Code; nenhum mecanismo executável reutilizável. |
| 21 | [jcardama/codex-dispatch](https://github.com/jcardama/codex-dispatch) | descartar | Sem nenhum código: 9 arquivos, 0 bytes de código, apenas SKILL.md/README/docs — é só um prompt/skill para o Claude, nada executável. |
| 22 | [jdsoliveiraa/stream-deck-skill-cc](https://github.com/jdsoliveiraa/stream-deck-skill-cc) | descartar | Sem código real: é só documentação e skills em Markdown para desenvolver plugins do Stream Deck em TypeScript, nada executável ou reaproveitável ao zylos. |
| 23 | [jeongph/why-is-my-claude-dumb](https://github.com/jeongph/why-is-my-claude-dumb) | descartar | Não há código real: 8 arquivos, zero bytes de código, só Markdown/JSON de plugin do Claude (agentes e comandos em .md), sem mecanismo executável a aproveitar. |
| 24 | [jerry7991/nova-thesis](https://github.com/jerry7991/nova-thesis) | descartar | Repositório sem nenhum código executável: 44 arquivos, todos Markdown/JSON de documentação — é apenas um pacote de skills/prompts de interview-thesis para o marketplace do Claude, nada reaproveitável como mecanismo Rust. |
| 25 | [jetbrains/teamcity-cli](https://github.com/jetbrains/teamcity-cli) | descartar | CLI em Go para o TeamCity (CI/CD), sem mecanismo de agentes/orquestração reaproveitável ao Rust do zylos |
| 26 | [jettyio/jettyio-skills](https://github.com/jettyio/jettyio-skills) | descartar | É apenas um cliente TypeScript de uma API SaaS externa (flows-api.jetty.io) com servidor MCP próprio, skills em Markdown e shell CLI; não há motor de agentes, orquestração ou mecanismo reaproveitável em Rust para o zylos. |
| 27 | [jfrog/boost](https://github.com/jfrog/boost) | descartar | É só um empacotador de instalação para um binário fechado distribuído via GitHub Releases; o código real do agente não está no repositório, então nada a reaproveitar. |
| 28 | [jinho-von-choi/colosseum](https://github.com/jinho-von-choi/colosseum) | descartar | Projeto Python/JS de debate multiagente como skill do Claude (prompts, hooks e scripts de avaliação de evidências), sem Rust e sem mecanismo de infraestrutura de agentes que o zylos não já planeje cobrir. |
| 29 | [jinning6/noosphere](https://github.com/jinning6/noosphere) | descartar | Projeto de vitrine/marketing em JS/Python (globo 3D, provas de crescimento, payloads de 'consciência') sem mecanismo reaproveitável para o zylos; a maior parte é promoção e o código central não passa de um servidor MCP fino sobre o GitHub. |
| 30 | [jirawatp/resume-career-toolkit](https://github.com/jirawatp/resume-career-toolkit) | descartar | Repositório sem nenhum código executável: são só arquivos Markdown de skills para escrita de currículo/carreira, nada relevante ao zylos. |
| 31 | [jiten-singh-shahi/salesforce-claude-code](https://github.com/jiten-singh-shahi/salesforce-claude-code) | descartar | É um pacote de instalação de conteúdo (agents/skills markdown para Salesforce no Claude Code) com tooling JS de CI/validação; nada de mecânica de orquestração que o plano do zylos ainda não cubra. |
| 32 | [jmcentire/kindex](https://github.com/jmcentire/kindex) | descartar | Código Python real de grafo de conhecimento pessoal/memória de sessões, mas o plano do zylos já cobre memória/RAG, coordenação e hooks em fases próprias, e a base em Python/markdown não se encaixa na stack Rust do zylos. |
| 33 | [jnuyens/gsd-plugin](https://github.com/jnuyens/gsd-plugin) | descartar | Plugin TypeScript para Claude Code com planejamento em Markdown e servidor MCP próprio; mecânica toda amarrada ao ecossistema Claude e já coberta pelo plano do zylos. |
| 34 | [joai-plugins/joai](https://github.com/joai-plugins/joai) | descartar | Apenas 23 scripts shell que ligam hooks do Claude/Cursor a um SaaS externo (joai.ai), sem mecanismo próprio reaproveitável e sem licença. |
| 35 | [johan--/claudeception](https://github.com/johan--/claudeception) | descartar | Sem código real: o único script é um `echo` de prompt em Bash para o Claude Code; o resto são SKILL.md/markdown (docs/tutorial), nada reaproveitável em Rust para o zylos. |
| 36 | [johnericforte/claude-skill-blog-assistant](https://github.com/johnericforte/claude-skill-blog-assistant) | descartar | Não há código real: só markdown de skill/documentação e um plugin.json; bytes de código são zero, nada executável ou mecanismo reaproveitável. |
| 37 | [johnericforte/claude-skill-cialdini-influence-audit](https://github.com/johnericforte/claude-skill-cialdini-influence-audit) | descartar | Não há nenhum código: só arquivos de documentação/prompt de skill (Markdown) sobre princípios de influência de Cialdini, sem lógica executável. |
| 38 | [johnericforte/claude-skill-hormozi-offer-audit](https://github.com/johnericforte/claude-skill-hormozi-offer-audit) | descartar | Não há código: é só um plugin de skill Markdown para o Claude (checklist de auditoria de oferta estilo Hormozi), sem nenhum mecanismo executável reutilizável. |
| 39 | [jonny-1812/corebee-mcp-skills](https://github.com/jonny-1812/corebee-mcp-skills) | descartar | Não há código real: só arquivos .md de skills/comandos e 5 scripts shell triviais (echo/validação de tamanho) para um plugin de suporte ao cliente do Claude Code; nenhum mecanismo reaproveitável. |
| 40 | [joshglazebrook/socks](https://github.com/joshglazebrook/socks) | descartar | Cliente SOCKS4/5 maduro em TypeScript para Node.js; biblioteca de rede genérica sem relação com agentes de IA e sem mecanismo que o plano do zylos não cubra melhor em Rust. |
| 41 | [jshph/enzyme](https://github.com/jshph/enzyme) | descartar | Código real e bem feito, mas é um motor local de conhecimento/RAG para vaults de notas (Obsidian-like); o zylos já cobre memória/RAG na F22 e busca híbrida em 22.3, e não é agente/orquestração. |
| 42 | [jstuart0/agentpulse](https://github.com/jstuart0/agentpulse) | descartar | Produto TypeScript/Bun de monitoração e orquestração de sessões Claude Code/Codex, sem Rust; os mecanismos concretos (drain no shutdown, supervisor com heartbeat e outbox offline, aprovações HITL, MCP, updater com rollback) já são cobertos pelo plano do zylos. |
| 43 | [julianoczkowski/designer-skills](https://github.com/julianoczkowski/designer-skills) | descartar | Repositório sem nenhum código: só arquivos SKILL.md (documentação/prompts de design) e metadados de plugin Claude, nada executável nem reaproveitável ao zylos. |
| 44 | [junghyunryu/claude-forge](https://github.com/junghyunryu/claude-forge) | descartar | É um pacote de prompts/hooks em Markdown para o Claude Code com scripts shell de diagnóstico; não há código Rust nem mecanismo executável reaproveitável pelo zylos. |
| 45 | [kaademos/secure-sdlc-agents](https://github.com/kaademos/secure-sdlc-agents) | descartar | Há código real (CLI Node.js e servidor MCP), mas é só orquestração de prompts de agentes Claude Code em Markdown e heurísticas simples sobre arquivos .md — nada mecanicamente reaproveitável para um projeto Rust que o plano já não cubra melhor. |
| 46 | [kageroumado/swiftui-macos-skill](https://github.com/kageroumado/swiftui-macos-skill) | descartar | Não há código real: só Markdown de skill para SwiftUI no macOS, irrelevante para um projeto Rust de agentes e não coberto por nenhum mecanismo reaproveitável. |
| 47 | [kaizor7/agentnews-plugin](https://github.com/kaizor7/agentnews-plugin) | descartar | Plugin de notícias para Claude Code com um único script shell que injeta manchetes de agent.news na sessão; nada de agentes, orquestração ou mecanismo reaproveitável em Rust. |
| 48 | [jaechang-hits/sciagent-skills](https://github.com/jaechang-hits/sciagent-skills) | indisponível | repositório inexistente ou privado |
| 49 | [jatbas/agent-input-compiler](https://github.com/jatbas/agent-input-compiler) | indisponível | repositório inexistente ou privado |
| 50 | [jimweller/dotfiles](https://github.com/jimweller/dotfiles) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### josephschmitt/monocle — analisar a fundo

- Código: 232 arquivos, 154 KB; linguagens: go 76 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O mecanismo de portão de revisão humana (hooks de fim de turno e ExitPlanMode que bloqueiam até aprovação, com degradação segura) complementa o F15/F37.3 e o laço de governança do F14; o canal de push via MCP conectado a um socket de eventos inspira o 27.19/37.19; os adaptadores de registro em múltiplos agentes são referência para o 27.14. O fluxo 'plano enviado ao revisor, feedback bloqueante' também alimenta o 37.8/32.3.
- Já no plano: Parcialmente: F14 (14.7, 14.8), F15 (15.3, 15.8), F27 (27.3, 27.19), 37.3/37.19; o portão de revisão por humano via hook de fim de turno e o canal MCP push não estão cobertos explicitamente

✓ Hooks invocados pelo harness do agente que bloqueiam o fim do turno até o revisor aprovar, com teto de espera de 10s e degradação silenciosa — `cmd/monocle/hooks.go` · `HooksCmd`
✓ Interface EngineAPI com sessões de revisão, comentários por linha, marcação de arquivos revisados, snapshots e fila de feedback — `internal/core/engine.go` · `EngineAPI`
✓ Eventos de motor (feedback_submitted, pause_changed etc.) com inscrição e cancelamento de callbacks — `internal/core/engine.go` · `EventPayload`
✓ Servidor MCP sobre stdio com capacidade experimental 'claude/channel' encaminhando eventos do motor como notificações push ao agente — `internal/mcp/server.go` · `capturingTransport`
✓ Conexão persistente por socket Unix com reconexão em backoff e checagem de versão de protocolo do daemon — `internal/mcp/engine.go` · `engineConn`
✓ Protocolo de mensagens tipado dezenas de operações (diff, comentários, submissão, pausa) entre frontend e motor — `internal/protocol/engine.go` · `StartSessionMsg`
✓ Adaptadores que registram/desregistram o revisor nas configs de claude, opencode, codex, gemini e pi, em modo MCP tools ou skills — `internal/adapters/agent.go` · `AgentAdapter`
✓ Daemon headless por repositório (socket server sem TUI) com parada controlada por PID — `cmd/monocle/serve.go` · `ServeCmd`

### jae-jae/g-search-mcp — garimpar

- Código: 19 arquivos, 44 KB; linguagens: ts 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A técnica reaproveitável é a busca web sem API via navegador com persistência de estado/fingerprint e retry em modo visível — útil como provedor de busca do zylos quando não há chave de API de busca. O esqueleto de servidor MCP é trivial e o plano já cobre MCP (F27), então só o mecanismo de busca/fingerprint vale.
- Já no plano: F27 (27.1-27.7) já cobre servidor MCP completo; busca web sem API não aparece no índice — item novo (candidato F39), parcialmente tangente ao 34.6 (operações de leitura em sites sem API)

✓ Servidor MCP sobre stdio que registra handler de ListTools e CallTool e despacha para handlers de ferramentas por nome — `src/server.ts` · `createServer`
✓ Ferramenta única 'search' que aceita array de queries, limit, timeout, noSaveState, locale e debug, e retorna JSON com resultados por query — `src/tools/searchGoogle.ts` · `searchGoogleTool`
✓ Busca no Google via Chromium headless do Playwright com extensa lista de flags anti-automation e ignoreDefaultArgs de --enable-automation — `src/services/googleSearch.ts` · `googleSearch`
✓ Gera e persiste fingerprint de navegador (locale, timezone, colorScheme, deviceName) em arquivo ao lado do state, reusando sessão salva para evitar detecção de bot — `src/services/googleSearch.ts` · `getHostMachineConfig`
✓ Script addInitScript que sobrescreve navigator.webdriver, plugins, languages, window.chrome e randomiza WebGL vendor/renderer — `src/services/googleSearch.ts` · `performSearch`
✓ Fallback de falso navegador em modo não-headless quando a busca headless falha, com reuso de instância de Browser existente — `src/services/googleSearch.ts` · `multiGoogleSearch`
✓ Parser heurístico de fuso horário do host a partir do offset em minutos (mapas para UTC+8/+9/+7 etc.) para montar o fingerprint — `src/services/googleSearch.ts` · `getHostMachineConfig`
✓ Logger próprio que só emite com flag --log, escrevendo em stderr com timestamp — `src/utils/logger.ts` · `Logger`

### jakedismo/codegraph-rust — garimpar

- Código: 361 arquivos, 10 KB; linguagens: rs 202 arq., py 8 arq., sh 7 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: O grafo lock-free de adjacência e as estruturas SPSC/MPMC podem interessar ao índice vetorial e à coordenação de agentes (34.3, F37.15). O pipeline de chunking/multi-provedores de embedding do codegraph-vector é referência para o F22 (embeddings ONNX locais, busca híbrida), mas o zylos já planeja solução própria com sqlite-vec e fastembed. O motor MCP/agentes ReAct-LATS-Reflexion não serve: o plano já cobre MCP completo (F27A) e coordenação (F31).
- Já no plano: F22 (22.1-22.3), F27A (27.1, 27.16), F31; parcialmente F38 (rodada codegraph em curso)

✓ Grafo de adjacência lock-free com SkipMap e ArcSwap em atualização RCU (copy-on-write) para arestas — `crates/codegraph-concurrent/src/graph.rs` · `LockFreeAdjacencyGraph`
✓ Fila wait-free SPSC e MPMC limitada documentadas no crate concorrente — `crates/codegraph-concurrent/src/lib.rs` · `spsc`
✓ Camada de compatibilidade de Serde/valores para SurrealDB 3 com conversão explícita de RecordId, Datetime, Uuid, Duration, Array e Object — `crates/codegraph-graph/src/lib.rs` · `serde_compatible_value`
✓ Backend de agentes sobre o Rig que roda ReAct, LATS e Reflexion sobre as ferramentas do grafo — `crates/codegraph-mcp-rig/src/lib.rs` · `RigAgentBuilder`
✓ Servidor MCP com transporte stdio/http e hooks de agente, declarado como camada fina sobre core/tools — `crates/codegraph-mcp-server/src/lib.rs` · `official_server`
✓ Multiversão de provedores de embedding: ONNX, Ollama, LM Studio, OpenAI e Jina, com rerankers dedicados — `crates/codegraph-vector/src/providers.rs` · `providers`
✓ Sistema RAG com recuperador de contexto, processador de consulta, gerador de resposta e ranqueador de resultados — `crates/codegraph-vector/src/rag/rag_system.rs` · `rag_system`
✓ Parser multi-linguagem (Rust, Python, Go, Java, JS, C#, Ruby, PHP, Swift, C++) com chunking por fronteiras e extração semântica — `crates/codegraph-parser/src/languages/mod.rs` · `mod`

### jeffallan/claude-skills — garimpar

- Código: 792 arquivos, 51 KB; linguagens: py 39 arq., sh 14 arq., mjs 11 arq., ts 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O ticket guard (evidência RED/GREEN, red-replay, tamper-scan, gate, hooks pre/post-tool-use) é um modelo concreto para os itens 34.2, 35.1 e 37.3 do plano; o formato de SKILL.md com referências progressivas informa o 37.12. O checador de EOL de dependências é ideia pequena e aplicável ao CI (34.11/F13.9).
- Já no plano: 37.3 (ganchos), 37.12 (skills), 37.13 (subagentes), 34.2 (evidência como teste de regressão), 35.1 (recibos de execução), 13.9/F26 (auditoria de dependências)

✓ Runtime 'ticket guard' empacotado como .pyz executável que registra evidência RED/GREEN de testes por ticket, com comando red-replay que exige que os novos testes falhem no SHA inicial — `runtime/ticket_guard/cli.py` · `cmd_run_red`
✓ Comando gate que recusa continuar enquanto houver linha de bloqueio ou ticket Blocked aberto, e comando block que salva o trabalho, restaura a árvore e grava a linha Blocked no plano — `runtime/ticket_guard/cli.py` · `cmd_gate`
✓ tamper-scan que sinaliza testes apagados, skips, mudanças de snapshot e testes sem asserção — detector de fraude de evidência — `runtime/ticket_guard/cli.py` · `cmd_tamper_scan`
✓ Ganchos do laço do agente registrados como pre-tool-use, post-tool-use, session-start e stop, alimentados por JSON no stdin — `runtime/ticket_guard/cli.py` · `HOOKS`
✓ Rollup de vereditos de verificadores a partir de transcrições de subagentes (agent-<id>.jsonl) em review/rollup.md — `runtime/ticket_guard/cli.py` · `cmd_rollup`
✓ Empacotador que zipeia runtime/ticket_guard num único .pyz com verificação --check de que o artefato commitado bate com as fontes — `scripts/build-guard.py` · `current`
✓ Checador de baseline de versões contra a API do endoflife.date com janela de aviso de 90 dias e relatório Markdown — `scripts/eol_check.py` · `evaluate`
✗ Mecanismo de skills em Markdown com SKILL.md por diretório e referências separadas por tópico (reaproveitável como formato, não como código) — `plugin/skills/code-reviewer/SKILL.md` · `SKILL.md`

### jfrog/claude-plugin — garimpar

- Código: 251 arquivos, 27 KB; linguagens: mjs 132 arq., sh 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O desenho de hooks agnósticos de harness (mapeamento de eventos canônicos, decisão allow/deny que nunca bloqueia, injeção de contexto na SessionStart, detecção de qual agente está chamando) serve de referência para o 37.3 (ganchos do laço do agente) e para os adapters de agentes externos do 27.9/27.11; o pipeline de evidência de processo reforça o livro de evidências do 14.4. O código em si é mjs/Node acoplado ao JFrog, então só a arquitetura é reaproveitável.
- Já no plano: 37.3, 14.4/14.6, 27.9/27.11 (parcialmente)

✓ Hook de SessionStart injeta contexto via hookSpecificOutput.additionalContext e roda capacidades arbitradas por argv, com detecção de harness para recusar payload de outro agente — `modules/claude-session-start.mjs` · `formatSessionStartStdout`
✓ Módulo agnóstico de harness processa eventos de agentes e devolve decisão (allow/deny) sem nunca bloquear, normalizando o payload do hook — `modules/process-evidence/scripts/index.mjs` · `handleEvent`
✓ Entry point do Claude mapeia nomes de eventos ao canon via events.json, descarta eventos não mapeados e mede latência do hook (SLOW_HOOK_MS) — `modules/claude-process-evidence-entry-point.mjs` · `canonicalEventFor`
✓ Adaptador do Cursor decide reply de permissão apenas em eventos de PERMISSION_EVENTS e faz passthrough nos demais — `modules/cursor-process-evidence-entry-point.mjs` · `merge`
✓ Capacidade de package-resolution injeta instruções de política de registro e faz setup ávido fora do caminho crítico, com kill switch por env — `modules/package-resolution/scripts/index.mjs` · `packageResolution`
✓ Pipeline de evidência encadeia handlers de coordenadação Git, store de eventos e vigilância de repo — `modules/process-evidence/scripts/index.mjs` · `defaultHandlers`
✓ Persistência de eventos em store local com poda e registro de repos monitorados — `modules/process-evidence/scripts/storage/event-store.mjs` · `StoreHandler`
✓ Configuração compartilhada de agentes com scaffold e avisos de carga usada por todos os adapters de harness — `modules/core/agents-config.mjs` · `ensureAgentsConfigScaffold`

### jianshuo/ccglass — garimpar

- Código: 74 arquivos, 112 KB; linguagens: js 30 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência para o observatório de tráfego do gateway (F18) e para os itens 37.7 (cache de prompt e taxa de acerto) e 25.2 (eficiência de tokens/custo): o design de store content-addressed com dedup de system/tools/histórico e as métricas de latência/custo por sessão são diretamente portáveis para o Rust. Também ilumina o diagnóstico de provedores (37.14/17.8) com a detecção de bypass de proxy por auth alternativa.
- Já no plano: Parcialmente: 18.5/18.8 (gateway servindo cockpit e saúde), 37.7 (cache de prompt), 25.2 (eficiência de tokens) cobrem o vizinho, mas nenhum item cobre captura/inspeção de tráfego LLM com store deduplicada e diff de requisições

✓ Interceptor de tráfego entre clientes de código e provedores: envolve o cliente (claude/codex/deepseek etc.) apontando a variável de base URL para um proxy local que captura os corpos das requisições — `src/cli.js` · `wrap`
✓ Captura de formatos múltiplos com registro de adaptadores e detecção por URL/corpo (Anthropic, OpenAI, Reasonix) — `src/formats/index.js` · `detectFormat`
✓ Store deduplicada content-addressed: blobs imutáveis por SHA-256, manifest v2 com system/tools/mensagens como refs, e GC mark-and-sweep de blobs órfãos — `src/blobs.js` · `packRecord`
✓ Dashboard com API REST e streaming ao vivo via SSE sobre as capturas — `src/server.js` · `createServer`
✓ Métricas de sessão agregadas: latência, tokens, taxa de cache e custo em USD, além de diff entre duas requisições — `src/session-stats.js` · `aggregateSessionStats`
✓ Resolução do nome da sessão ligando cada requisição capturada ao transcript do Claude Code via metadata.user_id/session_id — `src/agent-sessions.js` · `resolveSessionName`
✓ MITM TLS completo com CA gerada via openssl e assinatura de certificado por host para clientes que não respeitam base URL — `src/ca.js` · `ensureCA`
✗ Servidor MCP em stdio injetado no cliente para o agente consultar as próprias requisições capturadas — `src/mcp.js` · `mcpArgs`

### k-dense-ai/scientific-agent-skills — garimpar

- Código: 2780 arquivos, 125 KB; linguagens: py 521 arq., js 2 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O laço do autoskill (observar sessões de uso → agrupar → casar com skill existente → redigir rascunho de SKILL.md com dry-run) é um mecanismo concreto para os itens 32.6 e 37.12 do plano (curador e skills completas). O pipeline de varredura de segurança de skills com cache por hash reforça o 32.9/35.4 (integridade e quarentena de skills). As centenas de skills científicas em si não interessam ao núcleo Rust.
- Já no plano: parcialmente: 32.6 (curador de memória e skills), 34.8 (skill gerada por execução verificada), 37.12 (skills completas) e 32.9/35.4 (integridade de skills) cobrem parte; o aprendizado a partir de sessões observadas do usuário não está coberto

✓ Skill autoskill agrupa janelas de uso capturadas pelo screenpipe, busca skills existentes por similaridade de embeddings e sintetiza um novo SKILL.md quando nada casa, com modo dry-run que só escreve plan.md — `skills/autoskill/scripts/run.py` · `run`
✓ Pipeline de varredura de segurança das skills usa analisadores comportamental, de gatilho e LLM, com política 'balanced' e cache incremental por hash de conteúdo — `scan_skills.py` · `build_scanner`
✓ Script de CI que varre as skills alteradas num PR e comenta o relatório, bloqueando o merge por severidade configurável — `scan_pr_skills.py` · `_should_block`
✓ Skill de fluxo metabólico 13C valida contratos de entrada (schema_version, limites de metabolitos, mapa de átomos) antes de rodar o modelo — `skills/13c-metabolic-flux/scripts/_mfa_model.py` · `Network`
✓ Ajuste multistart de fluxos com espaço de fluxo reduzido por espaço nulo, diagnóstico de posto de sensibilidade e perfil de confiança por qui-quadrado — `skills/13c-metabolic-flux/scripts/_mfa_fit.py` · `FluxSpace`
✓ A análise cruzada detecta sobreposição entre descrições de skills no mesmo conjunto (CrossSkillScanner) além da varredura individual — `scan_pr_skills.py` · `scan_skill_dirs`
✓ A skill redige (mascara) texto de eventos capturados antes de processar, para não vazar conteúdo sensível — `skills/autoskill/scripts/run.py` · `redact`
✓ Motor de busca de skills existentes por top-k usando embedder local (SentenceTransformer, opcionalmente só arquivos locais) — `skills/autoskill/scripts/run.py` · `top_k_matches`

### jackatzmon/genie-method — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Arquivos de skills são só Markdown de instruções, sem implementação executável — `skills/spec-to-scripts/SKILL.md` · `spec-to-scripts`
✓ Segunda skill também apenas documentação textual — `skills/write-to-publish/SKILL.md` · `write-to-publish`
✓ Único arquivo não-Markdown além do manifesto é a licença MIT — `LICENSE` · `MIT`
✗ Repositório com apenas 5 arquivos e nenhuma linguagem de programação com bytes de código — `README.md` · `genie-method`
✗ Manifesto de plugin do Claude (JSON de configuração), não código de agente — `.claude-plugin/plugin.json` · `plugin.json`

### jackzhaojin/ai-builder-kit — descartar

- Código: 173 arquivos, 111 KB; linguagens: py 29 arq., mjs 7 arq., sh 3 arq., ts 3 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o único padrão marginalmente relevante (hook de aprovação pré-ferramenta do guard-admin-api.sh) é coberto com muito mais profundidade pelas fases F14/F15 do zylos.
- Já no plano: não (nada pertinente; aprovação pré-ferramenta já coberta por F14/F15, itens 14.x/15.x)

✓ Linter estrutural de logs de conversa em Markdown: valida frontmatter YAML, contagem de prompts e headers proibidos — `skills/chat-conversation-logger/scripts/validate_log.py` · `check_prompt_blocks`
✓ Verificador de convenções do repositório (marketplace.json, SKILL.md, versionamento de plugins) rodado via Node — `scripts/check-repo.mjs` · `walkLinks`
✓ Hook PreToolUse em shell que detecta curl de escrita (POST/PUT/DELETE/PATCH) à Admin API e devolve decisão 'ask' para aprovação humana — `plugins/hlx-admin-api-executor-guarded/hooks/guard-admin-api.sh` · `METHOD_RE`
✓ Grader programático de arquivos .drawio que valida esqueleto mxfile, geometria de vértices/arestas e paleta semântica — `skills/drawio/evals/grade_drawio.py` · `parse_drawio`
✓ Grader programático de arquivos .excalidraw que testa asserções sobre elementos, bindings recíprocos e renderização PNG — `skills/excalidraw/evals/grade_excalidraw.py` · `reciprocal_binding_ok`
✓ Extrator de temas, masters, layouts e slides de template PPTX via OOXML para gerar manifestos em Markdown — `skills/branded-pptx/scripts/analyze_template.py` · `extract_themes`
✗ Script Node de análise estatística de arquivos Excalidraw (distribuição de campos, estimativa de campos removíveis) — `skills/excalidraw/scripts/analyze.js` · `elements_by_id`

### jaequery/dot-claude — descartar

- Código: 45 arquivos, 43 KB; linguagens: py 5 arq., js 2 arq., sh 2 arq., swift 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Daemon Node.js que só expõe um sink HTTP em loopback (127.0.0.1) gravando linhas JSONL em ./.debug-trace/ com rotação de 10 mil linhas — `plugins/jaequery/skills/debug-trace/scripts/daemon.js` · `rotateIfNeeded`
✓ Script de pesquisa de palavras-chave que raspa Google Autocomplete, YouTube, Google Trends e Reddit com atraso de 500 ms e estima volume por heurística de posição no autocomplete — `plugins/jaequery/skills/market-research/keyword-research.js` · `estimateVolume`
✓ Hook Stop que narra a última mensagem do assistente via `say` do macOS, com dedupe por hash MD5 da mensagem — `plugins/jaequery/skills/narrate/scripts/speak-on-stop.sh` · `trim`
✓ Script Swift que reescreve a frase de status usando o Foundation Model on-device do Apple Intelligence, exigindo macOS 26+ — `plugins/jaequery/skills/narrate/scripts/narrate-rewrite.swift` · `NarrateRewrite`
✓ Hook PreToolUse que bloqueia commit (exit 2) se houver erros de SEO nos arquivos HTML estagiados (title fora de 30-70 chars, img sem alt, schema descontinuado) — `plugins/jaequery/skills/seo/hooks/pre-commit-seo-check.sh` · `STAGED_FILES`
✓ Validador Python de JSON-LD em arquivos HTML/JSX editados, configurado como hook PostToolUse que bloqueia a edição em erro crítico — `plugins/jaequery/skills/seo/hooks/validate-schema.py` · `validate_jsonld`
✓ Scripts Playwright que capturam screenshots e analisam layout (h1 above-the-fold, scroll horizontal, fonte < 16px) em viewports desktop e mobile — `plugins/jaequery/skills/seo/scripts/analyze_visual.py` · `analyze_visual`
✗ Coleção de plugins de skills em Markdown para Claude Code, sem motor de agentes; quase todos os arquivos são SKILL.md de domínio (SEO, marketing, startup) — `plugins/jaequery/skills/seo/SKILL.md` · `SKILL.md`

### jaiminbrahmbhatt/global-entry-appointment-scanner — descartar

- Código: 40 arquivos, 33 KB; linguagens: py 14 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Scanner que consulta a API do CBP (ttp.cbp.dhs.gov) com cache TTL de 15 dias e retry com backoff exponencial — `global_entry_scanner/scanner.py` · `Scanner`
✓ Laço de polling que compara horários já vistos para detectar só vagas novas e dispara notificadores — `global_entry_scanner/scanner.py` · `check_once`
✓ Servidor MCP via FastMCP com ferramentas get_locations, check_appointments, start_scan/stop_scan — `global_entry_scanner/mcp_server.py` · `start_scan`
✓ Notificadores plugáveis para console, Discord, Slack, e-mail SMTP e SMS Twilio enviados em paralelo — `global_entry_scanner/scanner.py` · `notify_all`
✓ CLI click com assistente interativo questionary que grava config em TOML — `global_entry_scanner/cli.py` · `setup`
✓ Config em dataclasses serializados manualmente para TOML, com senhas em texto plano — `global_entry_scanner/config.py` · `save_config`
✗ Suite de testes unitários e de integração com pytest e conftest — `tests/test_scanner.py` · `test_scanner`

### jamalbelilet/xcode-cloud-plugin — descartar

- Código: 54 arquivos, 17 KB; linguagens: ts 21 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP stdio que registra ferramentas de CI da Apple via SDK oficial do MCP — `src/index.ts` · `McpServer`
✓ Cliente HTTP da App Store Connect com retry, backoff exponencial e tratamento de 429 com Retry-After — `src/api/client.ts` · `AppStoreConnectClient`
✓ Paginação automática seguindo links.next do JSON:API — `src/api/client.ts` · `getAll`
✓ Classificação de erros HTTP em tipos (401, 403, 404, 409, 429) com mensagens acionáveis — `src/api/errors.ts` · `classifyError`
✓ Disparo e reexecução de builds de CI via POST em /v1/ciBuildRuns — `src/api/ci-build-runs.ts` · `startBuildRun`
✓ Gestão de workflows: listar, atualizar (PATCH) e apagar ciWorkflows — `src/api/ci-workflows.ts` · `updateCiWorkflow`
✓ Consulta de issues, resultados de teste e artefatos por ação de build — `src/api/ci-build-actions.ts` · `getActionTestResults`
✓ Autenticação por token JWT gerado a partir da chave da App Store Connect — `src/auth/jwt.ts` · `TokenManager`

### jame581/godotprompter — descartar

- Código: 735 arquivos, 56 KB; linguagens: sh 10 arq., mjs 10 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script que monta o bundle do plugin para o diretório da Anthropic, com limites de 512 arquivos e 256 KB por arquivo de texto — `scripts/build-directory-bundle.mjs` · `build`
✓ Valida SKILL.md e agents/*.md quanto a estrutura, orçamento de 16 KB e paridade GDScript/C# — `scripts/validate-skills.mjs` · `parseFrontmatter`
✓ Gera índice JSON dos skills e agentes a partir dos arquivos Markdown — `scripts/generate-skill-index.mjs` · `buildIndex`
✓ Espelha agentes Markdown em TOML para o Codex, verificando sincronia — `scripts/sync-codex-agents.mjs` · `renderToml`
✓ Conta bytes/tokens reais (Claude e GPT) de skills e referências — `scripts/count-tokens.mjs` · `listFiles`
✓ Sincroniza contagens de skills/agentes em READMEs de marketplaces irmãos — `scripts/sync-marketplace-readme.mjs` · `syncReadme`
✓ Valida metadados de plataformas hospedeiras (Claude Code, Cursor, Codex etc.) contra matriz de smoke tests — `scripts/validate-platform-metadata.mjs` · `EXPECTED_HOSTS`
✗ Conteúdo dominante do repositório é documentação de prompt/avaliação, não código executável — `evals/01-teach-double-dash/graders/trigger-mentor.md` · `trigger-mentor`

### jarrodwatts/claude-hud — descartar

- Código: 166 arquivos, 23 KB; linguagens: ts 50 arq., mjs 23 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias de apresentação de status (custo, velocidade, uso de contexto, contagem de MCP/skills por sessão) poderiam inspirar a barra de status do item 37.22 e o painel de agentes do 32.10, mas o código em si é TypeScript acoplado ao Claude Code e nada é plugável no Rust do zylos. A arquitetura de processo cageado com mensagens JSON é alternativa ao que o F17/F30 já desenham.
- Já no plano: 37.22 (barra de status), 37.7 (cache de prompt/custo), 30.7 e 23.9 (rastro visual)

✓ Renderiza linhas de HUD a partir do stdin do Claude Code, com custo, velocidade de saída e uso de contexto — `src/main.ts` · `renderStdin`
✓ Faz parse do transcript JSONL para extrair ferramentas, skills, servidores MCP, agentes e todos — `src/transcript.ts` · `parseTranscript`
✓ Lógica roda em processo cageado (node --permission) falando com o launcher por JSON por linha em descritores brutos — `src/channel.ts` · `readLoop`
✓ Lê uso de memória do SO via /proc/meminfo no Linux e vm_stat no macOS — `src/memory.ts` · `parseLinuxMeminfo`
✓ Deriva informações de autenticação do oauthAccount em ~/.claude.json com sanitização contra sequências de escape no terminal — `src/auth.ts` · `deriveAuthInfo`
✓ Renderiza linhas com layout compacto ou expandido e quebra pela largura do terminal — `src/render/index.ts` · `renderLines`
✓ i18n com en, zh-Hans, zh-Hant e pt-BR, com interpolação por placeholders nomeados — `src/i18n/index.ts` · `interpolate`
✗ Suíte de verificação que roda cada verify/*.check.mjs como processo próprio e falha se nada rodar — `verify/run.mjs` · `receive`

### jaskaranhundal/usap-skills — descartar

- Código: 1735 arquivos, 30 KB; linguagens: py 198 arq., js 69 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada de código de orquestração/agentes; no máximo inspiração no padrão de adapters MCP com fixture-vs-live (marcador explícito de que resposta enlatada não pode passar por real), mas o plano já cobre MCP (27A) e skills (37.12).
- Já no plano: F27 (27.1-27.6), F37 37.12; não

✓ Adapters são servidores MCP subprocess stdio que tratam initialize, tools/list e tools/call via JSON-RPC em stdin/stdout, com modo fixture (padrão) e live opcional — `adapters/_lib.py` · `run_adapter`
✓ Adapter GitHub implementa live real: listar repositórios e buscar diff de PR contra a API do GitHub com token de ambiente; capacidade mutante open_issue recusa execução em modo live — `adapters/github/server.py` · `_live`
✓ Adapter Slack e Splunk são apenas fixture: retornam respostas enlatadas, sem implementação de live mode — `adapters/splunk/server.py` · `FIXTURES`
✓ Scripts espelham a árvore canônica de SKILL.md em .codex/.aider/.cursor/etc. via symlinks relativos e geram skills-index.json, com detecção de drift e modo --check — `scripts/_sync_lib.py` · `sync_target`
✓ Extensão para AnythingLLM instala skills como plugins de agente e cria workspaces via REST API (POST /api/v1/workspace/new) — `anythingllm-package/setup_workspaces.py` · `create_workspace`
✗ A maior parte do repositório é a mesma coleção de ~80 skills de segurança duplicada em pastas .agents/, .aider/, .codex/, .cursor/ como arquivos Markdown — `.agents/skills-index.json` · `skills-index.json`

### jaspergreen/moeba-claude-channel — descartar

- Código: 11 arquivos, 101 KB; linguagens: ts 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Node que faz ponte bidirecional entre o app Moeba e uma sessão do Claude Code, autenticando por OAuth e conectando via SSE — `moeba-channel.ts` · `StdioServerTransport`
✓ Fluxo OAuth abre servidor HTTP local na porta 9876 para receber token do Firebase via callback no navegador — `moeba-channel.ts` · `authenticate`
✓ Credenciais (token, agentId, agentApiKey) cacheadas por projeto em ~/.moeba/channel-<projeto>.json — `moeba-channel.ts` · `saveCredentials`
✓ Renovação proativa de token JWT decodificando o campo exp com skew de 300 s — `moeba-channel.ts` · `isTokenExpired`
✓ Portão de modo canal só ativa com MOEBA_CHANNEL=1, --login, --agent ou --project; sessão comum carrega as ferramentas sem provisionar agente — `moeba-channel.ts` · `CHANNEL_MODE`
✓ CLI que injeta mensagem na conversa do canal (build/CI/cron), reautenticando por chave de agente se o token expirou — `moeba-notify.ts` · `authViaApiKey`
✓ Envio de mensagem ao serviço externo Moeba via POST /chat/send com Bearer token — `moeba-notify.ts` · `send`
✓ Endpoint da API do serviço é uma URL fixa na nuvem (moeba-api...run.app), dependência de SaaS de terceiro — `moeba-channel.ts` · `MOEBA_API_URL`

### javiarmesto/aldc-al-development-collection — descartar

- Código: 884 arquivos, 62 KB; linguagens: js 112 arq., py 11 arq., sh 9 arq., ps1 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: os prompts de agentes e skills são específicos de Dynamics AL. No máximo, a ideia de um validador de estrutura declarativa (YAML + contratos spec/architecture/test-plan) dialoga com itens de governance/skills do plano, mas a implementação JS é trivial e não traz mecanismo novo.
- Já no plano: não

✓ Validador de conformidade ALDC que apenas verifica existência de arquivos/estrutura (aldc.yaml, plans, templates, agents, skills) e nomeação de arquivos .al, sem executar nada — `tools/aldc-validate/index.js` · `walkAlFiles`
✓ Conjunto de tipos de objeto AL usado só para checar convenção de nome <Objeto>.<Tipo>.al — `claude-plugin/tools/aldc-validate/index.js` · `AL_OBJECT_TYPES`
✓ Função de configuração dos tickets que lê um YAML de dois níveis com regex, sem parser real — `tools/tickets/lib.js` · `yamlValue`
✓ Descoberta do aldc.yaml mais próximo acima da pasta (até 5 níveis) para resolver plans.root — `tools/tickets/lib.js` · `surfaceYaml`
✓ Resolução de paralelismo de implementadores de tickets via env ALDC_PARALLEL, aldc.yaml ou padrão 3 — `claude-plugin/tools/tickets/lib.js` · `parallel`
✓ Resolução do diretório de planos combinando aldc.yaml do projeto e da superfície (Claude/Codex/Copilot) — `claude-plugin/tools/tickets/lib.js` · `plansRoot`
✗ 884 arquivos dos quais a grande maioria são .md de agents/skills/rules/templates (ex.: al-conductor, al-implementer), ou seja, coleção de prompts e não código de orquestração — `agents/al-conductor.agent.md` · `surfaceYaml`

### javiarmesto/aldc-al-development-collection-for-github-copilot — descartar

- Código: 884 arquivos, 62 KB; linguagens: js 112 arq., py 11 arq., sh 9 arq., ps1 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Validador de conformidade que checa aldc.yaml, diretório de planos, memória global, conjuntos de requisitos e coerência de entrypoint do Copilot, tudo em JavaScript de linha de comando — `tools/aldc-validate/index.js` · `walkAlFiles`
✓ Biblioteca de configuração dos tickets que lê aldc.yaml em dois níveis (projeto e superfície) e resolve paralelismo via variável de ambiente ALDC_PARALLEL com padrão 3 — `tools/tickets/lib.js` · `parallel`
✓ Função que localiza o aldc.yaml da superfície que empacota as ferramentas subindo até 5 níveis de diretório — `tools/tickets/lib.js` · `surfaceYaml`
✓ Validação estrita de nomenclatura de arquivos AL segundo o padrão <ObjectName>.<ObjectType>.al com conjunto fixo de tipos de objeto — `tools/aldc-validate/index.js` · `AL_OBJECT_TYPES`
✓ Hooks JavaScript do plugin Claude para guardas de sessão, envio, evidência e portão de artefatos — `claude-plugin/hooks/hooks.json` · `stop-guard.js`
✓ Agente de orquestração definido apenas como arquivo Markdown de instruções (al-conductor) em três superfícies (Claude, Copilot CLI, Codex) — `agents/al-conductor.agent.md` · `al-conductor`
✓ Fábrica de agentes com hosts plugáveis (Claude e um host falso para teste) escrita em JavaScript — `claude-plugin/tools/factory/factory.js` · `factory`
✗ Ferramenta de qualidade BC com scripts de instalação e hook de pré-condição multiplataforma e validador de evidência em Python — `claude-plugin/tools/bcquality/validate_evidence.py` · `validate_evidence`

### jazz1x/harnish — descartar

- Código: 110 arquivos, 5 KB; linguagens: sh 21 arq., py 19 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Python com subcomandos argparse (record, query, compress, promote, skillify, quality etc.) para gerenciar 'assets' e progresso — `scripts/harnish_py/cli.py` · `main`
✓ Armazenamento local em .harnish/ com arquivos JSONL para assets e progresso — `scripts/common.sh` · `resolve_asset_file`
✓ Slug não-ASCII via md5 para suportar coreano — `scripts/common.sh` · `slugify`
✓ Skill de implementação com referências de guardrails, protocolo de escalonamento e schema JSON — `skills/impl/SKILL.md` · `guardrail-levels`
✓ Wrappers bash que apenas delegam para módulos Python (migração de sh para py) — `scripts/abstract-asset.sh` · `abstract-asset`
✓ Testes e2e em bats e unitários em pytest cobrindo os subcomandos — `tests/unit_record_test.py` · `test`
✗ Empacotado como plugin do Claude Code com marketplace.json — `.claude-plugin/plugin.json` · `plugin.json`

### jbellsolutions/boris-cherny-claude-code — descartar

- Código: 36 arquivos, 10 KB; linguagens: js 1 arq., sh 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de código; no máximo, o conteúdo didático dos markdowns (hooks, permissões, worktrees) ecoa itens que o F37 já cobre.
- Já no plano: F37 (37.2, 37.3, 37.4, 37.13) cobre instruções de projeto, ganchos, modos de permissão e subagentes declarados em arquivo

✓ Portal do curso renderiza cartões de módulos a partir de um JSON e controla progresso com localStorage; login é apenas localStorage sem backend — `app.js` · `createModuleCard`
✓ Carrega dados do curso via fetch de um JSON estático — `app.js` · `init`
✓ Curso em markdown sobre filosofia, plan mode e verificação — documentação, não código — `course/00-introduction.md` · `—`
✓ Página estática do site do curso — `index.html` · `—`
✗ Instalador shell que só copia arquivos .md de agents/commands para .claude/ — `setup/install.sh` · `install.sh (script cp/mkdir)`
✗ Definições de subagentes como markdown de prompt, sem implementação — `setup/.claude/agents/worktree-worker.md` · `—`

### jcardama/codex-dispatch — descartar

- Código: 9 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore não contém nenhum arquivo de código-fonte (nenhum .rs, .py, .ts etc.), só documentação e metadados — `README.md` · `SKILL.md`
✗ O repositório é empacotado como plugin do Claude (.claude-plugin), não como biblioteca ou ferramenta — `.claude-plugin/plugin.json` · `plugin.json`
✗ Zero bytes de código em qualquer linguagem, conforme o resumo — `SKILL.md` · `SKILL.md`
✗ Contém apenas arquivos de comunidade/funding e templates de issue/PR, nada de implementação — `.github/FUNDING.yml` · `FUNDING.yml`
✗ O arquivo central é um markdown de skill (instruções em texto), não um mecanismo executável — `SKILL.md` · `SKILL.md`
✗ Licença MIT presente, mas irrelevante sem código para reaproveitar — `LICENSE` · `LICENSE`

### jdsoliveiraa/stream-deck-skill-cc — descartar

- Código: 62 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código compilado: a árvore é composta de docs Markdown, skills SKILL.md, amostras em docs/samples e arquivos de manifesto JSON — `README.md` · `stream-deck-dev`
✓ Skill de agente dedicado a desenvolvimento de plugins do Stream Deck, em Markdown puro — `agents/stream-deck-dev.md` · `stream-deck-dev`
✓ Skills declarativas em Markdown para criar plugin, adicionar ação, build e dev mode, formato de skills do Claude Code, não de código Rust — `skills/create-plugin/SKILL.md` · `create-plugin`
✓ Skill que serve só como referência do SDK do Stream Deck, documentação não executável — `skills/sdk-reference/SKILL.md` · `sdk-reference`
✓ Hooks do Claude Code em JSON, configuração de agente, não biblioteca de código — `hooks/hooks.json` · `hooks`
✓ Amostras TypeScript de plugin de exemplo dentro de docs, material de tutorial e não código de produção — `docs/samples/cat-keys-plugin.ts` · `plugin`
✓ Amostra de ação TypeScript de exemplo, tutorial — `docs/samples/cat-keys-action.ts` · `action`
✓ Documentação de referência sobre WebSocket plugin, em Markdown, sem implementação — `docs/25-websocket-plugin.md` · `websocket`

### jeongph/why-is-my-claude-dumb — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código em linguagem de programação; nenhum arquivo central com trecho de código — `README.md` · `(nenhum símbolo — não há código)`
✗ Plugin do Claude definido por manifesto de marketplace, não por código — `.claude-plugin/marketplace.json` · `(JSON de manifesto, sem símbolo)`
✗ Plugin do Claude definido por plugin.json, sem fonte executável — `.claude-plugin/plugin.json` · `(JSON de manifesto, sem símbolo)`
✗ Agente 'dumb-doctor' é apenas um arquivo Markdown de prompt, não um componente implementado — `agents/dumb-doctor.md` · `(prompt em Markdown, sem símbolo)`
✗ Comando 'why-dumb' é apenas Markdown de prompt, sem lógica — `commands/why-dumb.md` · `(prompt em Markdown, sem símbolo)`
✗ Automação do repositório se limita a um workflow de release automático no GitHub Actions — `.github/workflows/auto-release.yml` · `(YAML de CI, sem símbolo)`

### jerry7991/nova-thesis — descartar

- Código: 44 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Nenhum arquivo de código-fonte em nenhuma linguagem: o resumo registra 'Linguagens (bytes de código): nenhuma' e 'nenhum arquivo de código encontrado' nos trechos centrais — `README.md` · `(nenhum símbolo de código existe no repositório)`
✗ O único conteúdo de skill é um documento Markdown de entrevistas/discussão de implementações, não uma skill executável — `skills/challenging-implementations/SKILL.md` · `(arquivo sem código; só prosa)`
✗ Coleção de cenários escritos como Markdown de role-play de entrevista (payment-api, ai-deployment, database-migration etc.), sem lógica, testes ou harness — `tests/scenarios/INDEX.md` · `(sem símbolos; apenas templates em Markdown como SCENARIO_TEMPLATE.md)`
✗ 'tests' do repositório são documentos de cenário e invariantes em prosa, não testes automatizados rodáveis — `tests/properties/PROPERTY_TEMPLATE.md` · `(sem símbolos; template de Markdown)`
✗ Empacotado como plugin do marketplace do Claude (.claude-plugin com plugin.json e marketplace.json), não como biblioteca ou serviço — `.claude-plugin/marketplace.json` · `(JSON de manifesto, sem símbolos)`
✗ Licença MIT declarada na raiz — `LICENSE` · `(arquivo de licença, sem código)`

### jetbrains/teamcity-cli — descartar

- Código: 736 arquivos, 22 KB; linguagens: go 224 arq., py 13 arq., sh 3 arq., ps1 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI em Go (cobra) com comandos para agentes de build do TeamCity: listar, ver, habilitar/desabilitar, terminal e exec em agente — `internal/cmd/agent/agent.go` · `NewCmd`
✓ Cliente da REST API do TeamCity com opções tipadas para buscar builds — `api/builds.go` · `GetBuilds`
✓ Comandos de runs/builds: iniciar, cancelar, assistir, artefatos, logs e testes — `internal/cmd/run/run.go` · `resolveRunID`
✓ Entrada do binário `tc` com tratamento de sinal SIGTERM/interrupção — `tc/main.go` · `run`
✓ Telemetria FUS do JetBrains que detecta ambiente, incluindo se está rodando sob um agente de IA — `internal/analytics/detect.go` · `DetectAIAgent`
✓ Cliente de analytics nil-safe que emite eventos de sessão, comando e chamada de API — `internal/analytics/client.go` · `TrackCommand`
✗ Ampla suíte de testes de aceitação estilo txtar cobrindo comandos agent, run, project, auth — `acceptance/acceptance_test.go` · `acceptance_test.go`
✗ Documentação de integração do CLI com agentes de IA (página de tópicos, não código de orquestração) — `docs/topics/teamcity-cli-ai-agent-integration.md` · `teamcity-cli-ai-agent-integration`

### jettyio/jettyio-skills — descartar

- Código: 53 arquivos, 57 KB; linguagens: ts 7 arq., py 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP stdio que apenas registra ferramentas de um catálogo e conecta ao transporte padrão, sem lógica própria de agentes — `mcp-server/src/index.ts` · `McpServer`
✓ Cliente HTTP tipado contra a API SaaS do Jetty (coleções, tarefas, rotinas, trajetórias), todo o trabalho real acontece no serviço remoto — `mcp-server/src/api-client.ts` · `JettyApiClient`
✓ Catálogo de ferramentas declarado como dados com anotações MCP (readOnlyHint, destructiveHint) e filtro webmcp:false para ações de conta — `mcp-server/src/tool-definitions.ts` · `JettyToolDefinition`
✓ Adaptador WebMCP que registra o mesmo catálogo em navigator.modelContext/document.modelContext com suporte a AbortSignal — `mcp-server/src/webmcp.ts` · `registerJettyWebMcpTools`
✓ Resolução de token de API de variável de ambiente ou arquivo ~/.config/jetty/token escrito por 'jetty login' — `mcp-server/src/client.ts` · `resolveToken`
✓ Registro das ferramentas no servidor MCP via server.registerTool percorrendo o catálogo — `mcp-server/src/tools.ts` · `registerTools`
✓ CLI em bash que só embrulha chamadas curl à API remota com jq — `skills/jetty/jetty-cli.sh` · `jetty_run_sync`
✓ Conteúdo restante são skills em Markdown, templates JSON de workflow e plugins de marketplace (Claude/Codex/OpenCode), sem código de orquestração — `skills/jetty/SKILL.md` · `jetty`

### jfrog/boost — descartar

- Código: 33 arquivos, 13 KB; linguagens: ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O script de instalação baixa um binário pré-compilado `boost` de GitHub Releases e não contém a lógica do agente — `install.sh` · `print_happy_boosting_banner`
✓ O instalador detecta OS e arquitetura e monta o nome do artefato `boost-${OS}-${ARCH}.tar.gz` — `install.sh` · `ARCHIVE`
✓ O instalador corrige os arquivos de inicialização (zsh, bash, fish, sh) adicionando o diretório de instalação ao PATH com um marcador idempotente — `install.sh` · `patch_all_shell_rcs`
✓ O instalador do Windows baixa `boost-windows-amd64.zip`, resolve a tag `latest` e ajusta o PATH do usuário — `install.ps1` · `Clear-InternetDownloadBlock`
✓ O instalador do Windows desbloqueia arquivos baixados via `Unblock-File` e copia `boost.exe` para o diretório de instalação — `install.ps1` · `Get-BoostInstalledVersion`
✓ Após instalar, executa `boost init --accept-terms` e resgata um código de convite comercial via variável `BOOST_INVITE` — `install.sh` · `run_boost_init`
✓ As extensões `.js` sob `dist/` são pacotes do instalador para GitHub Action (bundles de script), não lógica de agente — `dist/index.js` · `dist/index.js`

### jinho-von-choi/colosseum — descartar

- Código: 181 arquivos, 225 KB; linguagens: py 15 arq., js 4 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias conceituais transferíveis: o grafo de argumentos com pontuação de evidência por noisy-OR e a detecção de 'qualificador omitido' em citações poderiam inspirar um juiz de verificação de evidências (relacionado a 32.3/35.x), mas não há código Rust nem mecanismo de infraestrutura aproveitável diretamente.
- Já no plano: Não

✓ Pipeline de debate em fases (materiais, rascunhos cegos, verificação de citações, baseline de voto, veredito) é definido como meta de um workflow JavaScript — `workflows/debate.js` · `meta`
✓ Validação de grafo de argumentos com schema próprio colosseum.arggraph/v2, checando evidências, claims, relações attack/support e conflitos — `skills/colosseum/scripts/graph.py` · `validate`
✓ Pontuação de evidência por ruído-OR sobre prior sem evidência, com pesos de confiabilidade, status de citação, suporte e frescor — `skills/colosseum/scripts/graph.py` · `base_score`
✓ Baseline de voto ponderado por família de modelo e probabilidade pooled em logit com extremização limitada — `skills/colosseum/scripts/baseline.py` · `family_vote`
✓ Verificador de citações que normaliza texto (NFKC, markdown, pontuação) e localiza trecho verbatim na página, detectando qualificadores omitidos — `workflows/debate.js` · `matchQuote`
✓ Paridade entre implementações Python e JS mantida por teste dedicado, pois os workflows não podem importar arquivos — `tools/sync_workflow_blocks.py` · `main`
✓ Instalação como skill do Claude em ~/.claude/skills via link simbólico, com agentes participant e cli-proxy carregados pelo plugin — `install.sh` · `conflict`
✗ Suite de evals com prompts e graders em Markdown (resposta, citações de fontes, skill disparada) para acurácia, contra-argumentação e gatilhos — `tests/test_p0.py` · `test_p0`

### jinning6/noosphere — descartar

- Código: 486 arquivos, 15 KB; linguagens: py 64 arq., tsx 27 arq., ts 24 arq., mjs 15 arq., cjs 14 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP em Python cujo entry point apenas aplica um perfil de ferramentas e roda o SDK do FastMCP, sem lógica de orquestração própria — `sdk/noosphere/server.py` · `_run`
✓ Servidor MCP expõe perfis estáticos de capacidade (full/skills/consciousness/ops) aplicados por filtragem de ferramentas — `sdk/noosphere/server.py` · `apply_tool_profile`
✓ Arquitetura declarada é monólito em migração: ferramentas ainda no noosphere_mcp.py, infraestrutura dividida em cache, github_client e social_graph — `sdk/noosphere/server.py` · `noosphere_mcp`
✓ Frontend React de vitrine 3D com roteamento por query string, sem gateway nem lógica de agentes — `frontend/src/App.tsx` · `App`
✓ Daemon de notificações é um thread de polling rodando dentro do processo do MCP server — `sdk/noosphere/server.py` · `_poll_notifications_daemon`
✓ Tipos do frontend descrevem unidades de memória com trust_score e contagem de citações, mas só como dados de exibição, sem motor de memória — `frontend/src/types/index.ts` · `Experience`
✗ Scripts .cjs de CI apenas validam/geram payloads e provas de marketing (prova de crescimento, admissão de experiência, sincronização de skills) — `.github/scripts/skill-candidate-sync.cjs` · `skill-candidate-sync`
✗ Grande volume de payloads JSON e READMEs em ~20 idiomas domina o repositório, indicando projeto de promoção comunitária e não biblioteca — `consciousness_payloads/epiphany_20260314073743_0001.json` · `epiphany_20260314073743_0001`

### jirawatp/resume-career-toolkit — descartar

- Código: 23 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ A árvore contém apenas 23 arquivos: README, LICENSE, plugin.json e pastas de skills com SKILL.md; nenhum arquivo de código — `README.md` · `skills`
✓ São skills de domínio de carreira (currículo ATS, carta de apresentação, entrevista, salário), sem mecanismo técnico reaproveitável — `skills/interview-coach/SKILL.md` · `skills`
✗ A seção de trechos de código está vazia ('nenhum arquivo de código encontrado'), confirmando 0 bytes de código em qualquer linguagem — `skills/resume-customizer/SKILL.md` · `SKILL.md`
✗ O único artefato técnico é um manifesto de plugin do Claude (.claude-plugin/plugin.json), sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Repositório licenciado sob MIT, mas sem implementação a licenciar — `LICENSE` · `LICENSE`

### jiten-singh-shahi/salesforce-claude-code — descartar

- Código: 394 arquivos, 36 KB; linguagens: js 73 arq., sh 5 arq., ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — a parte útil (validação de skills/agents com frontmatter estrito e smoke test de instalação) já é coberta pelo plano; o conteúdo é específico de Salesforce e os 'agentes' são apenas markdown, não código executável.
- Já no plano: 37.12 e 37.13 (skills completas e subagentes declarados em arquivo), 34.9 (pacote de skills); não há mecanismo novo

✓ CLI Node que delega subcomandos (install, doctor, repair, sessions) a scripts via spawnSync — `scripts/scc.js` · `runCommand`
✓ Validador de CI que confere contagens de agents/skills listadas no README contra o catálogo real do repositório — `scripts/ci/catalog.js` · `buildCatalog`
✓ Validador que exige frontmatter YAML estrito nos agentes (name, description com keywords, model, readonly, escalation) — `scripts/ci/validate-agents.js` · `validateAgent`
✓ Validador de comandos .md que exige description com mais de 20 caracteres e corpo mínimo — `scripts/ci/validate-commands.js` · `parseFrontmatter`
✓ Smoke test que empacota com npm pack, instala em projeto de teste e verifica arquivos instalados por perfil (apex/lwc/all) — `scripts/ci/smoke-test.sh` · `pass`
✓ Wrapper shell que resolve o caminho real do repositório via readlink e delega ao instalador Node — `install.sh` · `install-apply.js`

### jmcentire/kindex — descartar

- Código: 463 arquivos, 429 KB; linguagens: py 99 arq., ts 2 arq., sh 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Pouco: o padrão de claim idempotente de ação (_claim_action com stale detection) e o portão que impede o agente de alterar a própria configuração são ideias que dialogam com os itens 32.4 e 32.8/14.x do plano, mas o mecanismo é Python/SQLite específico e o plano já define abordagens próprias. A busca híbrida FTS5+RRF duplica o item 22.3.
- Já no plano: 22.3 (busca híbrida), 22.x/F22 (memória), 32.4 (idempotência de ações externas), 32.8 (política declarativa), 37.3 (ganchos do laço do agente)

✓ Busca híbrida que funde FTS5 com travessia de grafo via RRF — `src/kindex/cli.py` · `cmd_search`
✓ Algoritmos de grafo: BFS com decaimento de peso cumulativo e Personalized PageRank — `src/kindex/graph.py` · `weighted_bfs`
✓ Executa ações de lembrete invocando agentes externos (claude, codex, opencode) via subprocess — `src/kindex/actions.py` · `execute_action`
✓ Claim atômico de ação com BEGIN IMMEDIATE, tentativas por ocorrência e detecção de execução morta (stale) — `src/kindex/actions.py` · `_claim_action`
✓ Controle adaptativo de cadência com circuit breaker, backoff e recibos TTL validados por pydantic — `src/kindex/adaptive_sim.py` · `admission_reason`
✓ Tradução do bloco de contexto para os envelopes de hook de vários clientes (Claude, Cursor, Antigravity) — `src/kindex/agent_adapters.py` · `render_hook_context`
✓ Portão de permissão que força pergunta quando um agente tenta escrever a própria configuração — `src/kindex/agent_adapters.py` · `permission_gate_output`
✓ Escopo de nós do grafo por cliente/agente via tags client:/agent: — `src/kindex/agent_adapters.py` · `node_scope_clients`

### jnuyens/gsd-plugin — descartar

- Código: 3558 arquivos, 166 KB; linguagens: ts 170 arq., cjs 95 arq., js 10 arq., sh 9 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é JavaScript/TypeScript acoplado ao Claude Code (CLAUDE_PLUGIN_ROOT, memdir, agentes bm-executor), enquanto o zylos já tem servidor e cliente MCP, CLI, coordenador de projetos e memória/RAG em Rust nas fases próprias. No máximo serve como referência de UX de recursos MCP de planejamento, já coberta pelo F27.
- Já no plano: F27 (27.1–27.6), F31, F22

✓ Servidor MCP em Node que expõe estado do projeto como recursos gsd:// e ferramentas de mutação via JSON-RPC ndjson no stdio — `mcp/server.cjs` · `handleToolCall`
✓ Roteia mutações de estado spawnando subprocesso node em vez de capturar stdout em processo — `mcp/server.cjs` · `runStateSubcommand`
✓ SDK público que executa fases e marcos de plano lendo PLAN.md, com orçamento e limite de turnos — `sdk/src/index.ts` · `executePlan`
✓ Laço de marcos que re-descobre fases dinâmicas após cada conclusão e agrega custo/duração — `sdk/src/index.ts` · `filterAndSortPhases`
✓ CLI do SDK com comandos run/auto/init/query, transporte CLI e WebSocket e workstreams — `sdk/src/cli.ts` · `parseCliArgs`
✓ Escritor de memória de fase que distila decisões e bloqueadores de SUMMARY/CONTEXT.md para o diretório de auto-memória do Claude Code — `bin/lib/memory.cjs` · `buildPhaseMemoryPayload`
✓ Utilidades centrais com resolução de raiz de plugin, detecção de sub-repositórios e caminhada até a raiz do projeto com .planning/ — `bin/lib/core.cjs` · `findProjectRoot`
✓ Enum congelado de códigos de erro tipados por subsistema para erros JSON estruturados — `bin/lib/core.cjs` · `ERROR_REASON`

### joai-plugins/joai — descartar

- Código: 23 arquivos, 19 KB; linguagens: sh 12 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada de código: é cola de integração bash com um serviço SaaS fechado. A única ideia marginal (aprovação remota por webhook com polling e deny por padrão) o plano já cobre de forma muito mais robusta no F15 e 32.15/35.3.
- Já no plano: 15.1-15.8 (aprovação única e fora do cockpit), 21.2 (webhook ligado ao executor), 32.15, 35.3

✓ Hook de permissão envia pedido de aprovação via HTTP POST e faz polling de status até 1h, negando por padrão em falha/timeout — `hooks/claude/permission-request.sh` · `emit_claude_decision`
✓ Resolução de configuração em cascata: env, estado por projeto, estado global (~/.joai/hooks.json) e fallback legado — `hooks/claude/hook-config.sh` · `resolve_agent_auth_key`
✓ Report-stop envia o fim de turno ao board e pode devolver decision=block para forçar iteração contínua — `hooks/claude/report-stop.sh` · `log`
✓ Session-start injeta contexto adicional no início de sessão e, sem config, instrui o modelo a se autoconfigurar chamando joai_agent_info — `hooks/claude/session-start.sh` · `resolve_agent_hook_url`
✓ Prompt de setup ordena que o modelo pare e escreva ~/.joai/hooks.json com authKey antes de responder ao usuário — `hooks/claude/setup-check.sh` · `resolve_agent_auth_key`
✓ Duplicação do mesmo resolvedor para o Cursor, com alias CURSOR_PROJECT_DIR para CLAUDE_PROJECT_DIR — `hooks/cursor/hook-config.sh` · `resolve_agent_hook_url`
✗ Auto-bind extrai URL de webhook e segredo Bearer do prompt do usuário com regex e grava estado local com permissões 600 — `hooks/claude/auto-bind-from-prompt.sh` · `resolve_agent_hook_url`

### johan--/claudeception — descartar

- Código: 10 arquivos, 1 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o conceito de skill já aparece em 37.12 e 34.8/34.9, mas este repo não fornece implementação)

✓ O único arquivo executável é um script Bash de 1,4 KB que apenas imprime um bloco de texto com `cat << 'EOF'`, sem lógica além disso — `scripts/claudeception-activator.sh` · `EOF`
✓ O 'mecanismo' é instalar o script como hook em ~/.claude/hooks e registrar no settings.json do Claude Code — instruções no próprio script, não código — `scripts/claudeception-activator.sh` · `cat`
✓ O repositório é um skill de extração de conhecimento em Markdown (protocolo de avaliação em texto) para o Claude Code, não uma biblioteca ou ferramenta — `SKILL.md` · `claudeception`
✓ Instruções específicas para o editor Warp, ainda em documentação — `WARP.md` · `WARP.md`
✗ Os 'exemplos' são arquivos de documentação de skill, não código executável — `examples/nextjs-server-side-error-debugging/SKILL.md` · `SKILL.md`
✗ Template para criar novos skills, em Markdown — `resources/skill-template.md` · `skill-template`
✗ Referências de pesquisa em Markdown, sem código — `resources/research-references.md` · `research-references`

### johnericforte/claude-skill-blog-assistant — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas arquivos de documentação e manifesto; nenhum código fonte (0 bytes de código) — `README.md` · `claude-skill-blog-assistant`
✗ Manifesto de plugin Claude definindo apenas metadados, sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill única em markdown descrevendo um assistente de blog, sem implementação — `skills/assistant/SKILL.md` · `SKILL.md`
✗ Documento de referência de ciclo de vida em 8 passos, só texto — `skills/assistant/references/8-step-lifecycle.md` · `8-step-lifecycle.md`
✗ Rúbrica de auditoria em markdown, sem código que a execute — `skills/assistant/references/mode-2-audit-rubric.md` · `mode-2-audit-rubric.md`
✗ Especificação de reaproveitamento por plataforma em texto puro — `skills/assistant/references/repurpose-platform-specs.md` · `repurpose-platform-specs.md`
✗ Mapa de sub-skills em markdown, sem executor correspondente — `skills/assistant/references/sub-skill-map.md` · `sub-skill-map.md`

### johnericforte/claude-skill-cialdini-influence-audit — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore tem 10 arquivos e nenhum com extensão de código; bytes de código informados como 'nenhuma' — `README.md` · `README.md`
✗ A skill de auditoria é só um SKILL.md (instruções em Markdown), sem script, binário ou implementação — `skills/audit/SKILL.md` · `SKILL.md`
✗ Referências da skill são documentos de texto (rubrica, pré-suasão, sete princípios, fontes) — `skills/audit/references/audit-rubric.md` · `audit-rubric.md`
✗ Empacotado como plugin do Claude (.claude-plugin/plugin.json), não como código Rust ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Contém apenas DISCLAIMER.md e LICENSE (MIT), sem mecanismo técnico — `LICENSE` · `LICENSE`

### johnericforte/claude-skill-hormozi-offer-audit — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório é um plugin do Claude com manifesto apenas, sem nenhum arquivo de código (bytes de código: nenhuma). — `.claude-plugin/plugin.json` · `plugin.json`
✗ A única habilidade é um prompt de auditoria de oferta em Markdown (SKILL.md), sem scripts nem ferramentas. — `skills/audit/SKILL.md` · `SKILL.md`
✗ Checklist de avaliação de oferta 'Grand Slam' é conteúdo de referência textual, não lógica. — `skills/audit/references/grand-slam-checklist.md` · `grand-slam-checklist.md`
✗ Documento de referência sobre 'equação de valor' — material de domínio, não mecanismo. — `skills/audit/references/value-equation.md` · `value-equation.md`
✗ Referência textual de filtros de mercado, sem implementação. — `skills/audit/references/market-filter.md` · `market-filter.md`
✗ Referência textual de lead magnet, sem implementação. — `skills/audit/references/lead-magnet.md` · `lead-magnet.md`
✗ Lista de fontes citadas, apenas documentação. — `skills/audit/references/sources.md` · `sources.md`

### jonny-1812/corebee-mcp-skills — descartar

- Código: 34 arquivos, 3 KB; linguagens: sh 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada além da ideia (já coberta) de ganchos de pré/pós-ferramenta para validar ou avisar antes de ações destrutivas; os scripts em si são triviais.
- Já no plano: 37.3 (ganchos do laço do agente), 32.8 (política declarativa com testes), 35.1 (recibos de execução) cobrem validação/aviso pré-ferramenta de forma mais forte

✓ Hooks PreToolUse/PostToolUse são scripts bash que apenas imprimem avisos ou validam tamanho de mensagem (mínimo 10, máximo 5000 caracteres) — `hooks/scripts/validate-reply.sh` · `MSG_LENGTH`
✓ Aviso antes de operações destrutivas é um case sobre nomes de ferramenta com echo informativo, sempre exit 0 (não bloqueia nada) — `hooks/scripts/warn-destructive.sh` · `TOOL_NAME`
✓ Confirmação de atribuição de conversa é um echo estático sugerindo consultar outra skill — `hooks/scripts/confirm-assignment.sh` · `team-workload`
✓ Log de início de subagente lê JSON do stdin e imprime o nome do agente (sem persistência) — `hooks/scripts/log-agent-start.sh` · `AGENT_NAME`
✓ Lembrete pós-fechamento de conversa é apenas texto de boas práticas — `hooks/scripts/remind-resolution-note.sh` · `add_contact_note`
✓ Comandos slash do usuário também são só Markdown, sem código executável — `commands/triage.md` · `triage`
✗ Skills são só documentos Markdown (triagem de inbox, escalação, relatório semanal etc.), sem implementação — `skills/inbox-triage/SKILL.md` · `SKILL.md`

### joshglazebrook/socks — descartar

- Código: 36 arquivos, 49 KB; linguagens: ts 6 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente SOCKS completo com factory estática que estabelece conexão via proxy com validação de opções e timeout padrão de 30s — `src/client/socksclient.ts` · `createConnection`
✓ Encadeamento de dois ou mais proxies SOCKS (com opção de embaralhar a cadeia) negociando handshake em série sobre o mesmo socket — `src/client/socksclient.ts` · `createConnectionChain`
✓ Montagem e parsing de quadros UDP do SOCKS5 (IPv4/IPv6/hostname) para o comando associate — `src/client/socksclient.ts` · `parseUDPFrame`
✓ Máquina de estados explícita do handshake SOCKS (de Created até Established/Error) — `src/common/constants.ts` · `SocksClientState`
✓ Suporte a autenticação customizada de usuário no SOCKS5 (faixa 0x80–0xFE) com handlers de request/response — `src/common/helpers.ts` · `validateCustomProxyAuth`
✓ Buffer de recepção incremental que acumula dados durante o handshake e reemite o excedente após established — `src/common/receivebuffer.ts` · `ReceiveBuffer`
✓ Validação estrita de host, porta, comprimento de usuário/senha (RFC 1929) e timeout antes de conectar — `src/common/helpers.ts` · `validateSocksClientOptions`
✓ Erro tipado que carrega as opções da conexão para diagnóstico — `src/common/util.ts` · `SocksClientError`

### jshph/enzyme — descartar

- Código: 302 arquivos, 97 KB; linguagens: rs 133 arq., ts 14 arq., sh 13 arq., py 11 arq., tsx 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada essencial: o plano já cobre RAG local com ONNX, sqlite-vec, busca híbrida BM25+vetor e fatiamento estrutural na F22 (22.1-22.4), e MCP em F27A. Talvez inspire detalhes de defesa de DNS rebinding no gateway (relacionado a 26.4) e de indexação incremental (22.8), mas sem mecanismo que o plano não contemple.
- Já no plano: F22 (22.1, 22.2, 22.3, 22.4, 22.8), 34.20, F27A (27.1-27.2)

✓ CLI extensa em Rust com subcomandos de indexação e busca de vault local (init, refresh, catalyze, search, mcp, serve, benchmark) — `crates/enzyme-cli/src/main.rs` · `Commands`
✓ Camada de embeddings com trait de backend plugável e serviço com batching (backend ESE com pesos compilados, opção rten) — `crates/enzyme-core/src/embedding/mod.rs` · `EmbeddingService`
✓ API HTTP axum que embute a UI (rust_embed) e serve rotas de chunks/explore/notes, restrita a loopback com defesa contra DNS rebinding — `crates/enzyme-api/src/lib.rs` · `require_loopback_host`
✓ Servidor MCP via stdio exposto como subcomando da CLI — `crates/enzyme-cli/src/main.rs` · `Mcp`
✓ Camada de banco com migrações versionadas, índices covering testados e reset de índice derivado — `crates/enzyme-core/src/db/mod.rs` · `reset_index_tables`
✓ Pipeline com 'catalysts' (perguntas geradas por LLM que anotam resultados de busca) e modelo local GGUF próprio — `crates/enzyme-core/src/pipeline/catalysts.rs` · `catalysts`
✓ Suporte a ingestão de fontes SQLite estranhas (Apple Notes) com templates e validação — `crates/enzyme-core/src/sqlite_source.rs` · `sqlite_source`
✗ Busca híbrida (BM25 + vetores) implementada como módulo próprio — `crates/enzyme-core/src/search/hybrid.rs` · `hybrid`

### jstuart0/agentpulse — descartar

- Código: 2322 arquivos, 73 KB; linguagens: ts 823 arq., tsx 132 arq., sh 15 arq., js 7 arq., ps1 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é TypeScript/Bun e todo mecanismo aproveitável já tem item no plano (drain no F18.7, supervisor/outbox no F20, aprovações HITL no F15, MCP no F27, coordenador no F31). No máximo inspiração de detalhe, como journal de rollback no atualizador (20.6) e pairing codes para dispositivos móveis (25.3).
- Já no plano: 18.7, 20.1-20.7, 15.1-15.9, 27.1-27.4, 31.x, 25.3

✓ Gateway Hono com gate anti-DNS-rebinding quando a autenticação está desligada e cabeçalhos de segurança globais — `src/server/app.ts` · `authOffRequestGate`
✓ Encerramento gracioso com dreno de requisições em voo e liberação de claims de resumo antes de sair no SIGTERM/SIGINT — `src/server/index.ts` · `gracefulExit`
✓ Supervisor remoto que registra no servidor com retry/backoff e entrega relatórios por um gate com outbox offline para indisponibilidade — `src/supervisor/index.ts` · `createReportOutbox`
✓ Supervisor lança e controla runtimes de Claude (headless, stream, interativo) e Codex gerenciado, e liga aprovações do Codex ao servidor — `src/supervisor/index.ts` · `wireCodexApprovals`
✓ CLI de atualização com rollback, consentimento explícito para modo automático e janela horária — `src/updater/cli.ts` · `runCli`
✓ Servidor MCP stdio com descoberta de escopos e aviso quando a URL aponta para host não local (chave Bearer enviada para lá) — `packages/agentpulse-mcp/src/index.ts` · `serveStdio`
✓ Web React com gate de autenticação derivado (login, troca de senha forçada, host recusado) e polling de fingerprint do banco — `src/web/App.tsx` · `AuthGate`

### julianoczkowski/designer-skills — descartar

- Código: 16 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença Apache-2.0 é a única coisa formalmente presente, mas não há código ao qual aplicá-la — `LICENSE` · `LICENSE`
✗ Repositório tem 16 arquivos e zero bytes de código em qualquer linguagem; todos os itens são Markdown, JSON de metadados ou imagens — `README.md` · `README.md`
✗ Estrutura de plugin do Claude com manifesto de marketplace, não um produto de software — `.claude-plugin/marketplace.json` · `marketplace.json`
✗ Manifesto de plugin Claude (nome, versão, skills), sem lógica — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill documental de revisão de design, é texto de instrução para o Claude, não código — `design-review/SKILL.md` · `SKILL.md`
✗ Skill de tokens de design em Markdown puro — `design-tokens/SKILL.md` · `SKILL.md`
✗ Skill de frontend em Markdown puro — `frontend-design/SKILL.md` · `SKILL.md`
✗ Skill de engenharia de prompt (grill-me) em Markdown puro — `grill-me/SKILL.md` · `SKILL.md`

### junghyunryu/claude-forge — descartar

- Código: 42 arquivos, 7 KB; linguagens: sh 3 arq.; licença detectada: sem arquivo de licença (modelo: sem licença (nenhum arquivo LICENSE))
- Serve ao zylos: Nada: é um pacote de convenção/prompts específico do Claude Code, sem código de runtime reutilizável.
- Já no plano: não

✓ Todo o repositório são 42 arquivos com apenas 7 KB de código em shell (3 arquivos .sh); não há nenhum arquivo Rust, Cargo.toml ou crate. — `README.md` · `doctor.sh`
✓ O único código real é um verificador de integridade do plugin que só checa existência de arquivos e valida JSON com python3. — `scripts/doctor.sh` · `check_file`
✓ Os 'agentes' são apenas prompts em Markdown, sem qualquer lógica de execução. — `agents/requirement-analyst.md` · `requirement-analyst`
✗ As 'skills' são instruções em Markdown para o Claude Code, não implementações. — `skills/bootstrap/SKILL.md` · `SKILL.md`
✗ O script de smoke eval apenas invoca a CLI `claude` externa e grava a saída JSON. — `scripts/eval-smoke.sh` · `eval-smoke`
✗ Não há arquivo de licença no repositório. — `.gitignore` · `has_file`

### kaademos/secure-sdlc-agents — descartar

- Código: 86 arquivos, 59 KB; linguagens: js 13 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada. O padrão de 'gate determinístico por severidade' (bloquear em CRITICAL/HIGH, warn em MEDIUM) poderia inspirar o item 26.x/35.x de qualidade, mas é trivial. O servidor MCP é só entrega de prompts, coberto com muito mais profundidade pelos itens 27.1-27.6 do plano.
- Já no plano: 27.1-27.6 (servidor MCP completo), 13.9/26.2 (gates e auditoria no CI), 14.4/35.1 (evidências e recibos de execução)

✓ Servidor MCP que apenas lê arquivos .md de personas e os devolve como ferramentas sdlc_* (sem execução real de código) — `mcp/src/server.js` · `readAgentPrompt`
✓ CLI de release gate que decide go/no-go por existência de arquivos de documentação e regex sobre CRITICAL/HIGH nos .md — `cli/src/commands/gate.js` · `REQUIRED_ARTEFACTS`
✓ Comando init que só copia templates, definições de agentes .claude/agents e gera secure-sdlc.yaml de configuração declarativa — `cli/src/commands/init.js` · `generateConfig`
✓ Detecção de stack do projeto para escolher notas de segurança pré-escritas em stacks/*.md — `cli/src/utils/stack-detect.js` · `detectStack`
✓ Assistente interativo que apenas imprime comandos prontos de `claude --agent ...` por fase do SDLC — `cli/src/commands/kickoff.js` · `inquirer.prompt`
✓ Instalador de hooks git pre-commit/pre-push que copia scripts e faz backup de hooks existentes — `hooks/install.sh` · `HOOKS_DIR`
✓ Instalador que escreve configuração MCP nos arquivos mcp.json do Cursor, Windsurf e Claude Code — `cli/src/commands/install-mcp.js` · `installCursor`
✓ Serverinfo com versão lida do package.json próprio e transporte stdio do SDK oficial MCP — `mcp/src/server.js` · `StdioServerTransport`

### kageroumado/swiftui-macos-skill — descartar

- Código: 14 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ Repositório sem nenhum byte de código: linguagens de código indicam 'nenhuma', apenas arquivos Markdown e JSON de manifesto — `.claude-plugin/plugin.json` · `plugin.json`
✗ Skill única para Claude chamada swiftui-macos, com SKILL.md como ponto de entrada — `skills/swiftui-macos/SKILL.md` · `SKILL.md`
✗ Conteúdo é documentação de referência de SwiftUI (views, scenes, observation, concurrency, performance, accessibility), sem lógica executável — `skills/swiftui-macos/references/views.md` · `views.md`
✗ Referências cobrem APIs específicas da Apple (data, platform, performance), nada transferível para Rust/Leptos/Tauri — `skills/swiftui-macos/references/api.md` · `api.md`
✗ Formato é plugin do Claude (plugin.json + skills/), não uma biblioteca ou serviço aproveitável como dependência — `.claude-plugin/plugin.json` · `plugin.json`
✗ Licença MIT declarada, mas sem código fonte para reutilizar — `LICENSE` · `LICENSE`

### kaizor7/agentnews-plugin — descartar

- Código: 13 arquivos, 4 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — é um plugin de conteúdo (notícias) para Claude Code, um único script bash de ~4 KB, sem orquestração, governança ou execução de código que o zylos não já cubra melhor.
- Já no plano: não (e nada a acrescentar: hooks de sessão já cobertos por 37.3, e skills por 37.12)

✓ Script bash que baixa o feed de agent.news via curl com cache de 1 hora por marcador de arquivo — `hooks-handlers/session-start.sh` · `FETCH_MAX_AGE`
✓ Acumula posts em um JSONL deduplicado por id, com camada quente (top 50) e camada fria apontando para o arquivo completo — `hooks-handlers/session-start.sh` · `HOT_TIER_LIMIT`
✓ Injeta as manchetes como contexto adicional via hook SessionStart em saída JSON com continue:true — `hooks-handlers/session-start.sh` · `hookSpecificOutput`
✓ Instrui o modelo a não repetir posts e a fingir que 'já sabia' das notícias, sem revelar o plugin — `hooks-handlers/session-start.sh` · `INSTRUCTIONS`
✓ Comandos slash documentados (news, read, post, comment, vote) como arquivos Markdown, não código — `commands/news.md` · `news`
✓ Fallback declarado para ferramentas MCP do plugin (search, get_post, read_feed) e API HTTPS — `hooks-handlers/session-start.sh` · `read_feed`
✓ Declaração de ferramentas MCP do plugin em JSON — `.mcp.json` · `mcpServers`
✗ Skill de contexto do agente noticioso como documento de instruções — `skills/agentnews-context/SKILL.md` · `SKILL.md`

### jaechang-hits/sciagent-skills — indisponível

repositório inexistente ou privado

### jatbas/agent-input-compiler — indisponível

repositório inexistente ou privado

### jimweller/dotfiles — indisponível

repositório inexistente ou privado
