# Catálogo — lote 091

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** garimpar 9 · descartar 37 · indisponível 4 · tempo do lote: 5 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [fwdai/fletch](https://github.com/fwdai/fletch) | garimpar | Base de código real e robusta (Rust + Tauri + React) que orquestra CLIs de agentes (Claude, Codex, Cursor, Antigravity, opencode, pi) com worktrees, egress com política e VM/sandbox — sobreposição parcial com o zylos, mas com mecanismos concretos que o plano não cobre (VM microVM via fletch-vm/krun, pareamento de hosts remotos, egress_log). |
| 2 | [inferstep/atlas](https://github.com/inferstep/atlas) | garimpar | Código real e maduro (proxy Go com laço de agente, portões de honestidade de conclusão, sanitização de log, permissões interativas) que complementa a F14/32.3 sem duplicar o plano; não é só doc nem propaganda. |
| 3 | [iyadhkhalfallah/clauditor](https://github.com/iyadhkhalfallah/clauditor) | garimpar | Código TypeScript real e testado de observabilidade de sessões do Claude Code (parse de JSONL, cache/loop/custo, hooks) com mecanismos reaproveitáveis, mas é CLI externa ao ecossistema Rust e o plano já cobre rastro, memória e paridade com Claude Code. |
| 4 | [orkas-ai/orkas](https://github.com/orkas-ai/orkas) | garimpar | Plataforma de agentes em Electron/TypeScript com mecanismos reais de memória com varredura de injeção, validação de skills/agentes e sandbox, mas quase tudo já coberto pelas fases do plano; só padrões pontuais valem a garimpagem. |
| 5 | [pbakaus/impeccable](https://github.com/pbakaus/impeccable) | garimpar | Não é segurança/auditoria: é um detector de antipadrões de UI que escaneia páginas via CDP, mas traz código real e reaproveitável (journal transacional de configuração de harnesses, engine de navegador sem puppeteer, empacotamento WASM in-page). |
| 6 | [perplexityai/bumblebee](https://github.com/perplexityai/bumblebee) | garimpar | Scanner de inventário de pacotes (npm, pypi, homebrew, MCP configs, skills de agentes) com catálogo de exposição e selftest — mecanismo concreto de segurança de cadeia de suprimentos que o plano zylos não cobre diretamente. |
| 7 | [tellahq/opensession](https://github.com/tellahq/opensession) | garimpar | Produto TS/Electron/Swift de sessões de agente self-hosted com código real e denso; a maior parte o plano já cobre, mas tem mecanismos pontuais de segurança de execução que valem extração. |
| 8 | [thruwire/foreman](https://github.com/thruwire/foreman) | garimpar | Código real e testado (Python) de supervisor de agentes de código com evidência, roteamento de responsabilidades e orçamento de tokens; mecanismos são conceitualmente reutilizáveis, mas o plano zylos já cobre a maior parte e a linguagem é Python. |
| 9 | [zunoworks/gateguard](https://github.com/zunoworks/gateguard) | garimpar | Projeto Python de hooks para o Claude Code (não Rust), mas traz mecanismos concretos e testados de governança de ferramentas que o plano só descreve em itens abertos (34.1, 14.x, 32.1). |
| 10 | [akshayg999/mistralocr---ai-powered-document-extraction](https://github.com/akshayg999/mistralocr---ai-powered-document-extraction) | descartar | Python/Streamlit com wrapper fino sobre a API de nuvem do Mistral OCR; sem Rust, sem mecanismo local reaproveitável e nada que o plano não cubra melhor. |
| 11 | [getasterisk/opcode](https://github.com/getasterisk/opcode) | descartar | É um wrapper GUI (Tauri + React/TSX) para o Claude Code, não segurança/auditoria: os poucos mecanismos concretos (checkpoints, MCP, agentes) já estão cobertos pelo plano e a interface é React, não Leptos. |
| 12 | [google/oss-fuzz](https://github.com/google/oss-fuzz) | descartar | É a infraestrutura de fuzzing contínuo do Google (Dockerfiles, scripts de build, biseção em Python) para testar projetos de terceiros — nada de agentes de IA em Rust e mecanismos que o plano já cobre no F26.2. |
| 13 | [imp0rtp3/js-yara-rules](https://github.com/imp0rtp3/js-yara-rules) | descartar | É apenas um conjunto de regras YARA (dados de assinatura para varredura de JavaScript malicioso), sem código executável reaproveitável para um projeto Rust de agentes; o resumo não contém trechos de código reais. |
| 14 | [inquest/awesome-yara](https://github.com/inquest/awesome-yara) | descartar | É apenas uma lista de links curada (awesome list) sem nenhum código real — 0 bytes de código em 6 arquivos de documentação. |
| 15 | [intellectronica/oss-ai-swe](https://github.com/intellectronica/oss-ai-swe) | descartar | Não há nenhum código real: 28 arquivos, zero bytes de código, é só um site MkDocs com documentação/apostilas sobre ferramentas de IA (licença Creative Commons, não código). |
| 16 | [kaderkck/hewn-forge](https://github.com/kaderkck/hewn-forge) | descartar | Repositório sem código real: 6 arquivos (SVGs, HTML e workflow) e zero bytes de código em nenhuma linguagem; nada aproveitável. |
| 17 | [kyverno/kyverno](https://github.com/kyverno/kyverno) | descartar | Política-as-code para Kubernetes em Go (admission webhooks, CEL policies) sem relação com os agentes de IA Rust do zylos nem com o plano |
| 18 | [llvm/llvm-project](https://github.com/llvm/llvm-project) | descartar | Monorepo do compilador LLVM/Clang (C++), sem qualquer mecanismo aplicável a agentes de IA em Rust; categoria 'segurança e auditoria' não bate com o conteúdo. |
| 19 | [mandiant/flare-floss](https://github.com/mandiant/flare-floss) | descartar | FLOSS é uma ferramenta Python de extração de strings ofuscadas de malware (análise binária estática/emulação via vivisect), sem relação com agentes de IA, gateways de modelo, MCP ou qualquer mecanismo do ecossistema zylos. |
| 20 | [michaelho02/open-dots](https://github.com/michaelho02/open-dots) | descartar | App web Next.js de canvas pixel-art (TSX/TS, sem Rust) voltado a ilustração com agentes via WebMCP; nada de segurança/auditoria nem mecanismo reaproveitável ao zylos. |
| 21 | [n0zom1z0/dx-ball](https://github.com/n0zom1z0/dx-ball) | descartar | Reconstrução inversa em C/C++ do jogo DX-Ball (engine, heap, DirectDraw, MIDI): código real e bem documentado, mas um jogo retro Win32, sem qualquer relação com agentes de IA, gateway, sandbox para código de agente, RAG ou coordenação. |
| 22 | [nabilrfg12/reverse-engineer-anything](https://github.com/nabilrfg12/reverse-engineer-anything) | descartar | Ferramentas de engenharia reversa em TypeScript/Node (Ghidra, Hopper, browser, EVM), domínio sem relação com o código do zylos e já coberto de forma diferente pelo plano. |
| 23 | [neo23x0/yara-style-guide](https://github.com/neo23x0/yara-style-guide) | descartar | Guia de estilo YARA sem código real (0 bytes, nenhuma linguagem); regra de assinatura YARA não serve ao Rust do zylos |
| 24 | [newton-software/devil](https://github.com/newton-software/devil) | descartar | Depurador Node.js de 2015 via protocolo V8/DevTools em JavaScript puro (nw.js), sem relação com os executores/sandbox WASM-planejados do zylos e sem mecanismo reaproveitável |
| 25 | [nickcrew/claude-cortex](https://github.com/nickcrew/claude-cortex) | descartar | É um gerenciador em Python de assets do Claude Code (agents/skills/rules/hooks em Markdown) com TUI tmux; nada de runtime de agentes, gateway ou mecanismo de segurança que o plano não cubra melhor |
| 26 | [node-inspector/node-inspector](https://github.com/node-inspector/node-inspector) | descartar | Debugger de Node.js legado (2011-2015) baseado no protocolo V8 antigo e no front-end do DevTools do Chrome empacotado; nada de segurança/auditoria e irrelevante para um gateway de agentes em Rust. |
| 27 | [openssl/openssl](https://github.com/openssl/openssl) | descartar | Biblioteca criptográfica C de uso geral (TLS, certificados, providers); nada reaproveitável como código para os agentes do zylos, que já resolvem TLS/segurança via dependências e não reescrevem cripto. |
| 28 | [orlp/foldhash](https://github.com/orlp/foldhash) | descartar | Biblioteca de hash não criptográfico para HashMap, sem relação com agentes de IA, segurança de auditoria ou qualquer componente do zylos; serve apenas como dependência de desempenho se o projeto precisar trocar o hasher padrão. |
| 29 | [ossf/criticality_score](https://github.com/ossf/criticality_score) | descartar | Ferramenta Go de métricas de popularidade de repositórios OSS (coleta de sinais GitHub/deps.dev e score); nada de agentes de IA nem mecanismo reaproveitável pelo zylos. |
| 30 | [primeintellect-ai/verifiers](https://github.com/primeintellect-ai/verifiers) | descartar | Framework Python de avaliação/RL para harnesses de agentes (traces, judges, sandboxes na nuvem Prime), sem relação com a categoria segurança/auditoria nem com código Rust reaproveitável pelo zylos |
| 31 | [reversinglabs/reversinglabs-yara-rules](https://github.com/reversinglabs/reversinglabs-yara-rules) | descartar | É apenas um conjunto de arquivos de regras YARA de detecção de malware, sem nenhum código executável (0 bytes de código), nada que o zylos possa reaproveitar como mecanismo. |
| 32 | [rocketchat/rocket.chat](https://github.com/rocketchat/rocket.chat) | descartar | Chat corporativo em TypeScript/Meteor (Node/Mongo/React), sem mecanismo de agentes de IA, sandbox Rust ou gateway de modelos reaproveitável pelo zylos. |
| 33 | [rohitg00/everything-claude-code](https://github.com/rohitg00/everything-claude-code) | descartar | Coleção de prompts/hooks em Markdown e scripts bash para Claude Code, sem código Rust ou mecanismo reaproveitável; além disso, o plano já cobre os conceitos equivalentes (memória de sessão, compactação, skills, subagentes). |
| 34 | [rust-lang-nursery/lazy-static.rs](https://github.com/rust-lang-nursery/lazy-static.rs) | descartar | Crate maduro, oficialmente substituído por std::sync::LazyLock (estável desde Rust 1.80) e sem mais atualizações; utilidade como dependência do zylos é nula. |
| 35 | [rust-lang/cfg-if](https://github.com/rust-lang/cfg-if) | descartar | Macro utilitária de compilação condicional, mantida em modo de manutenção (substituída pelo cfg_select! estável), sem relação com segurança/auditoria nem com os mecanismos do zylos. |
| 36 | [rustcrypto/stream-ciphers](https://github.com/rustcrypto/stream-ciphers) | descartar | Biblioteca criptográfica madura de cifras de fluxo (ChaCha20, Salsa20, HC-256, Rabbit, RC4), sem mecanismo reaproveitável que o plano do zylos não cubra. |
| 37 | [ruvnet/open-claude-code](https://github.com/ruvnet/open-claude-code) | descartar | Reimplementação em JavaScript do Claude Code (v2 real, mas JS/Node, não Rust) cujos mecanismos aproveitáveis — hooks pré/pós-ferramenta, subagentes com herança de permissões, roteador custo-cascata, checkpoints e cache de prompt — já estão todos cobertos pelo plano (F37, 34.22, 25.2). |
| 38 | [sboghossian/master-claude-for-legal](https://github.com/sboghossian/master-claude-for-legal) | descartar | Sem nenhum código real: só Markdown, transcrições de webinar e JSON de perguntas; linguagens de código somam 0 bytes. |
| 39 | [snarktank/antfarm](https://github.com/snarktank/antfarm) | descartar | Projeto TypeScript/Node (não Rust) que orquestra crons de agentes via 'openclaw'; mecanismos centrais (workflows multiagente com steps em SQLite, crons por agente, dashboard daemon, medic watchdog, prompts com claim/complete de step) já são cobertos e superados pelas fases do plano do zylos (F20, F21, F31, F34.12, 37.13, 37.15). |
| 40 | [thehive-project/cortex-analyzers](https://github.com/thehive-project/cortex-analyzers) | descartar | Coleção de ~300 analisadores Python de enriquecimento OSINT/threat-intel para o Cortex/TheHive, todos dependentes do framework cortexutils e de APIs de terceiros; não há mecanismo reaproveitável em Rust para o zylos. |
| 41 | [tomasf/cadova](https://github.com/tomasf/cadova) | descartar | Cadova é uma biblioteca Swift de CAD paramétrico/3D para macOS (geometria, malhas, XCFramework); não tem nada de segurança, auditoria ou agentes de IA. |
| 42 | [trailofbits/testing-handbook](https://github.com/trailofbits/testing-handbook) | descartar | É um handbook em Hugo (documentação/tutorial de fuzzing e análise estática), sem código reaproveitável — só materiais didáticos mínimos de exemplo. |
| 43 | [veorq/cryptocoding](https://github.com/veorq/cryptocoding) | descartar | Repositório sem nenhum código: apenas um README, zero bytes de código e sem licença — nada a reaproveitar. |
| 44 | [viktor-silakov/bdd-best-practices](https://github.com/viktor-silakov/bdd-best-practices) | descartar | Skill de Claude Code (markdown + instalador + render de relatório HTML) para auditar testes BDD; sem mecanismo Rust reaproveitável ao zylos e sem licença. |
| 45 | [yhirose/cpp-httplib](https://github.com/yhirose/cpp-httplib) | descartar | Biblioteca HTTP em C++ header-only madura, mas o zylos é Rust e já resolve HTTP com o stack próprio; não há mecanismo reaproveitável que o plano não cubra. |
| 46 | [zizmorcore/zizmor-pre-commit](https://github.com/zizmorcore/zizmor-pre-commit) | descartar | É só um script de espelhamento de versões do PyPI para o hook pre-commit do zizmor; nenhum mecanismo de segurança/auditoria reaproveitável para o zylos. |
| 47 | [akshayg999/mistralocr](https://github.com/akshayg999/mistralocr) | indisponível | repositório inexistente ou privado |
| 48 | [akshayg999/mistralocr---ai-powered-document-](https://github.com/akshayg999/mistralocr---ai-powered-document-) | indisponível | repositório inexistente ou privado |
| 49 | [mshahiddigital/local-seo-audit](https://github.com/mshahiddigital/local-seo-audit) | indisponível | repositório inexistente ou privado |
| 50 | [security/clawsec](https://github.com/security/clawsec) | indisponível | repositório inexistente ou privado |

## Detalhe por repositório

### fwdai/fletch — garimpar

- Código: 2387 arquivos, 20 KB; linguagens: ts 580 arq., tsx 537 arq., rs 496 arq., sh 33 arq., swift 6 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Os adaptadores Rust de provedores de agente CLI (claude/codex/cursor/antigravity) reforçam o 27.8–27.14 com exemplos de spawn, probe e limites; a política e o log de egress do fletch-box dão referência concreta para o 14.3; e o design de engines por host pareado inspira o acesso remoto (F29/32.12). A VM do fletch-vm é alternativa ao Docker/Podman no 17.2, mas pesada para o escopo atual.
- Já no plano: 27.8-27.14, 14.3, 17.1-17.2, F29

✓ Registro completo de adaptadores para seis CLIs de agentes, com erro de compilação se um ProviderId ficar sem adapter — `src/adapters/index.ts` · `ADAPTERS`
✓ Provedores de agente implementados em Rust, incluindo antigravity e codex, com spawn, probe e limites por provedor — `crates/fletch-core/src/agent/providers/antigravity.rs` · `antigravity`
✓ Sandbox em máquina virtual própria (fletch-vm) com binário krun, pipes, discos e imagem chunked — `crates/fletch-box/src/bin/fletch-vm/krun.rs` · `krun`
✓ Política de egress do box, com log de egress migrado no banco (0056_egress_log.sql) — `crates/fletch-box/src/egress/policy.rs` · `policy`
✓ Camada de git com hardening, checkpoint, publish e PR history para agentes trabalhando em worktrees — `crates/fletch-core/src/git/checkpoint.rs` · `checkpoint`
✓ Autopilot que dirige sessões de agente em ciclos com readiness e passos, persistidos em store — `crates/fletch-core/src/autopilot/step.rs` · `step`
✓ Frontend Tauri/React com engines roteados por host pareado (local e remoto) sobre transportes plugáveis — `src/api/engine.ts` · `makeEngine`
✗ Máquina de estado de 'motor' de execução por workspace com 66 migrações SQLite versionadas (user_version-like) — `crates/fletch-core/migrations/0013_workspace_sandbox_engine.sql` · `workspace_sandbox_engine`

### inferstep/atlas — garimpar

- Código: 582 arquivos, 281 KB; linguagens: py 119 arq., go 27 arq., sh 18 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: O mecanismo de portões de honestidade de conclusão (exitGates/runState) é o achado principal: completa o item 32.3 (juiz de objetivo por evidência) com detalhes operacionais testados em campo — bounce com cap por portão, detecção de verificação falhada e saída esperada no disco. A sanitização de log com filtro de valores privados e o cancelamento confiável de turnos reforçam F14/F26 e 35.10. O resto (instalação Docker, TUI própria, lens geométrico) não interessa.
- Já no plano: 32.3, 34.11, 35.1, F14 (14.3-14.6); o portão de honestidade por evidência e o filtro de dados sensíveis em log (35.7) são complementos parciais

✓ Laço de agente com portões de honestidade de conclusão: um estado por execução rastreia ferramentas rodadas, verificação falhada e saídas esperadas, e bloqueia/bounce um `done` que declara trabalho inexistente (até 3 bounces por portão) — `proxy/agent.go` · `exitGates`
✓ Estrutura de evidência por execução com contadores por portão e corretivas enfileiradas para o próximo turno do modelo — `proxy/agent.go` · `runState`
✓ Endpoint de aprovação interativa para ferramentas destrutivas no proxy, junto a cancelamento de turno por sessão — `proxy/main.go` · `handlePermission`
✓ Filtro de valores privados e sanitização de CR/LF aplicado a toda linha de log e às mensagens de erro HTTP (mascara credenciais e não vaza caminhos internos) — `geometric-lens/main.py` · `_safe_log`
✓ O arquivo do workspace não pode escolher execução no host: só o operador escolhe, via env; `target = "host"` no config.toml é ignorado com log — `proxy/main.go` · `resolveVerifyTarget`
✓ Autoteste na inicialização que carrega pesos, checa incompatibilidade de dimensão de embedding e fingerprint de drift; degrada /ready para 503 e retira alegações de calibração das respostas — `geometric-lens/main.py` · `_run_lens_self_test`
✓ CLI gerencia proxy local: mata processo órfão antigo (varredura /proc + porta) antes de relançar, evitando binário velho em memória — `atlas/runtime.py` · `_kill_stale_proxy`
✓ Cancelamento confiável de turnos com mapa de sessões ativas e remoção atômica comparável, além de corte de corpo de geração para evitar geração zumbi sem teto de tokens — `proxy/main.go` · `clampGenerationBody`

### iyadhkhalfallah/clauditor — garimpar

- Código: 100 arquivos, 95 KB; linguagens: ts 50 arq., tsx 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de detectores sobre o rastro de execução (degradação de cache, loop de ferramentas, taxa de queima de cota, waste factor por turno) poderiam inspirar métricas e alertas no gateway/cockpit do zylos, já que o rastro do agente (14.6) registra usage por turno. O mecanismo de hooks pré/pós ferramenta e rotação de sessão com checkpoint de contexto dialoga com 37.3 e 37.5. Não convém portar a CLI em si (TypeScript, acoplada ao Claude Code).
- Já no plano: 37.3, 37.5, 37.6, 37.7, 34.10, 14.6, 23.9

✓ Faz parse de linhas JSONL de sessão e extrai turnos com uso de tokens agregado — `src/daemon/parser.ts` · `parseJsonlLine`
✓ Armazena e observa sessões ativas com callbacks de atualização para um watcher — `src/daemon/store.ts` · `SessionStore`
✓ Detecta degradação de cache e loops de chamadas repetidas de ferramenta a partir do histórico de turnos — `src/features/cache-health.ts` · `detectCacheDegradation`
✓ Detecta loops de sessão e padrões repetidos — `src/features/loop-detector.ts` · `detectLoop`
✓ Estima custo por modelo com tabela de preços e economia por cache — `src/features/cost-tracker.ts` · `estimateCost`
✓ Registra hooks do Claude Code (UserPromptSubmit, PreCompact, SessionStart, Stop, PostToolUse) mesclando de forma não destrutiva no settings.json — `src/install.ts` · `installHooks`
✓ Reinicia o claude automaticamente em rotação de sessão (exit code 2) com proteção contra crash loop — `src/commands/run.ts` · `runLoop`
✗ Scrub de segredos do output — `src/features/secret-scrubber.ts` · `secret-scrubber`

### orkas-ai/orkas — garimpar

- Código: 3208 arquivos, 368 KB; linguagens: ts 663 arq., cjs 194 arq., js 144 arq., mjs 38 arq., py 34 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões pontuais: as regex de detecção de injeção e a ideia de validador em dois níveis (na escrita e na instalação) podem alimentar os itens 32.1, 32.9 e o detector de simulação; a memória com escopos e limite de capacidade é referência para F22 e 34.20. O resto é Electron/Node, não reaproveitável direto em Rust.
- Já no plano: Memória (F22, 34.20), validação/integridade de skills e plugins (32.9, 35.4), code mode (F30), instruções de projeto (37.2), sandbox (F17) — só os detalhes citados seriam acréscimo.

✓ Memória multiagente persistente em Markdown separada por §, com escopos user/agent/project, limites de capacidade por entradas e caracteres e escrita atômica sem evicção — `src/main/features/memory.ts` · `MemoryScope`
✓ Varredura de injeção de prompt e exfiltração em conteúdo gravado na memória, rejeitando padrões e controles bidi antes do commit — `src/main/features/memory.ts` · `scanForInjection`
✓ Validador de qualidade de skills e agentes em dois níveis (arquivo na escrita e diretório na instalação do marketplace), com regras de red flags em scripts e contrato de runner — `src/main/quality/index.ts` · `validateSkillDir`
✓ IPC de memória resolve e autoriza escopo no processo principal; o renderer nunca envia caminho de arquivo, evitando superfície de revelação arbitrária — `src/main/ipc/memory.ts` · `resolveScope`
✓ Core agent exporta harness com executor de sandbox, captura de saída de processo e política de ferramentas programáticas — `src/core-agent/src/index.ts` · `SandboxExecutor`
✓ Descoberta de instruções de repositório para o agente (equivalente ao item 37.2 do plano) — `src/core-agent/src/index.ts` · `discoverRepositoryInstructions`
✓ Habilidade de criação de programas que chamam ferramentas em lote (precursor do code mode) com limites de execução — `src/core-agent/src/index.ts` · `createRunProgramTool`
✓ Janela principal com protocolos privilegiados restritos (kb-file, chat-media, chat-app), guardas de navegação externa e preferências web endurecidas — `src/main/index.ts` · `hardenedWebPreferences`

### pbakaus/impeccable — garimpar

- Código: 5211 arquivos, 192 KB; linguagens: rs 407 arq., js 205 arq., mjs 36 arq., ts 12 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O crate agents (journal transacional com plan/apply/undo/recover para instalar hooks e MCP em harnesses externos) serve como referência sólida para os itens 37.3 (ganchos do laço) e 37.16 (cliente MCP completo) e para o zylos escrever configuração de terceiros com segurança. O engine de navegador com CDP, validação de página e replay determinístico reforça o 34.24/35.9. O restante (detecção de antipadrões de UI, conta Pro, bundler de extensão) não interessa ao zylos.
- Já no plano: parcialmente: 37.3, 37.16, 34.24, 35.9 cobrem partes; o journal transacional de instalação em harnesses não tem item equivalente

✓ Gerencia instalação de hooks, servidores MCP e instruções em cinco harnesses (claude, codex, cursor, copilot, opencode) com journal versionado, lock com flock, operações plan/apply/undo/status/recover e PendingTransaction para recuperação — `crates/agents/src/lib.rs` · `PendingTransaction`
✓ Valida specs por harness: restringe mcp_approvals a codex/cursor, wake_plugin a opencode e hooks assíncronos a claude — `crates/agents/src/cli.rs` · `validate`
✓ Login OAuth com loopback PKCE, lock de store, geração/tombstone contra corrida de sign-out durante o sign-in, e revogação do grant antigo com herança de refresh token — `crates/account/src/lib.rs` · `LoggedIn`
✓ Engine de navegador que descobre Chromium instalado, dirige por CDP, oculta banners de consentimento/overlays, valida a página (challenge de bot, erro HTTP, consent wall) antes de escanear, e injeta snapshot JS sem WASM na página — `crates/browser/src/lib.rs` · `BrowserEngine`
✓ Empacota o JS da página com módulo WASM embutido em base64 e gera peças de extensão (snapshot, overlay, core offscreen); verifica drift entre as listas do JS e do core — `crates/bundle/src/lib.rs` · `check_capture_contract`
✓ CLI como roteador de verbos: cada subcomando é run(args, io) -> i32 e o main é o único lugar que decide exit codes e flush — `crates/cli/src/main.rs` · `is_scan`
✓ Varredura reprodutível: replay de passes determinísticos sobre captura gravada sem abrir navegador, e modo attach via porta DevTools deixando a página como encontrou — `crates/browser/src/lib.rs` · `SharedBrowserHandle`

### perplexityai/bumblebee — garimpar

- Código: 107 arquivos, 67 KB; linguagens: go 31 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência de design para um inventário de segurança de plugins/skills/MCP do zylos: verificar que servidores MCP e skills instalados no host não são pacotes maliciosos, com catálogo OSV offline (conecta com os itens 32.9 e 35.4 de integridade, mas adiciona detecção de pacotes maliciosos que o plano não cobre). A estrutura de selftest com fixtures embutidas também serve de modelo para o detector de simulação (F13.5).
- Já no plano: parcialmente: 32.9 e 35.4 cobrem integridade/assinatura de plugins, skills e MCP, mas nenhum item cobre varredura de pacotes maliciosos via catálogo OSV

✓ CLI de varredura read-only que coleta inventário de pacotes instalados em lockfiles e metadados, emitindo NDJSON (stdout, arquivo ou HTTP) sem executar gerenciadores de pacotes nem acessar rede — `cmd/bumblebee/main.go` · `runScan`
✓ Resolução de raízes por perfil (baseline, project, deep) que recusa raízes de home em profiles não-deep e reconhece diretamentos de MCP de hosts como ~/.claude, ~/.codex, ~/.gemini e ~/.cursor — `cmd/bumblebee/roots.go` · `resolveRoots`
✓ Catálogo de exposição em JSON que casa (ecosistema, nome normalizado, versão) e emite findings de pacotes maliciosos; versões ["*"] casam qualquer versão — `tools/osvcatalog/main.go` · `osv.Convert`
✓ Selftest determinístico com fixtures embutidas (npm, pypi, MCP, Homebrew) que extrai para diretório temporário e exige exatamente 5 findings detectados — `cmd/bumblebee/selftest.go` · `runSelftest`
✓ Sink HTTP com autenticação bearer ou HMAC-SHA256, leitura de chave de arquivo com verificação de modo 0600 e dono — `cmd/bumblebee/managed_scan.go` · `readHMACKeyFile`
✓ Lock de varredura atômico baseado em symlink e flock com recuperação de lock órfão via verificação de PID — `cmd/bumblebee/managed_scan.go` · `acquireScanLock`
✓ Classificação de raízes reconhece diretórios de skills de agentes (~/.agents, ~/.local/state/skills) e extensões de editores/browsers como categorias de inventário — `cmd/bumblebee/roots.go` · `classifyRoot`
✓ Coletor OSV offline que converte registros maliciosos do OSSF malicious-packages em catálogo de exposição sem contato com rede na hora da varredura — `tools/osvcatalog/main.go` · `loadZip`

### tellahq/opensession — garimpar

- Código: 4831 arquivos, 141 KB; linguagens: ts 1885 arq., tsx 525 arq., swift 502 arq., js 30 arq., sh 17 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referências de mecanismo para F37/F30: o smoke test de codemode no release e o subcomando de binário único com dispatch. O padrão de plano de ação com prazo e confirmação por SHA (32.4/35.1) e o host externo para consultas de agente pesado são ideias aproveitáveis no gateway e no zylos-acp.
- Já no plano: F27 (MCP servidor/cliente, 27.2/27.16), F30 (code mode, 30.1-30.10), F37 (37.1-37.4, 37.20), F20 (daemon/serviço), 32.4 (ações idempotentes/confirmadas)

✓ Binário único compilado que roteia subcomandos (server, runner-host, mcp-proxy, executor, script-host, codemode-smoke) para módulos internos, com diagnóstico de boot rotulado e exit 1 — `packages/core/opensession-server/src/main.ts` · `runCodemodeSmoke`
✓ Serviço host dedicado que roda consultas do Claude Code fora do processo da sessão, com token bearer comparado por timingSafeEqual, limite maxQueries e sonda /live — `packages/core/opensession-server/src/claude-host/server.ts` · `startClaudeHostServer`
✓ CLI de operação completa (onboard, bind, doctor, service install, sandbox test/ingress, runners pair, plugins, automations) com health-gated restart — `scripts/cli.ts` · `installRunnerService`
✓ Plano de release Apple com prazo de uma hora vinculado a commit e SHA-256 do IPA, e execução só com confirmation igual ao SHA planejado — `packages/integrations/apple-mobile/src/server.ts` · `executePlan`
✓ Shell Electron que isola origem do servidor (falha fechada sem servidor escolhido), fixa userData/sessionData por perfil, migra estado legado por cópia inteira sem sobrescrever — `packages/clients/mac/src/main.js` · `adoptLegacyUserData`
✓ Contrato de protocolo neutro de motor com módulos separados (eventos, runner NDJSON, executor, sessão, notices, tool-presentation) — `packages/core/protocol/src/index.ts` · `LiveTextBuffer`
✓ Smoke test de release que roda um script codemode real para não enviar build sem o QuickJS wasm do worker — `packages/core/opensession-server/src/main.ts` · `codemode-smoke`
✓ Servidor MCP em stdio com ferramentas separadas por modo build/release, sem revelar credenciais no doctor — `packages/integrations/apple-mobile/src/server.ts` · `StdioServerTransport`

### thruwire/foreman — garimpar

- Código: 145 arquivos, 107 KB; linguagens: py 54 arq., ts 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideias aproveitáveis como referência de design (não código, é Python): orçamento de contexto em bytes por decisão, roteamento dinâmico de responsabilidades/checagens conforme a tarefa, provedores de evidência por comando com saída limitada, e steering de worker em andamento. Alguns conceitos mapeiam para F31 (coordenador), 37.3 (ganchos) e 34.22 (modelo forte planeja, barato executa).
- Já no plano: Parcialmente: F31 (31.1-31.9) cobre coordenador de projetos; 37.3 cobre ganchos do laço do agente; 34.3 cobre coordenação no mesmo repositório; 34.22 cobre planejador forte + executor barato; 35.1-35.3 cobrem recibos e pedidos ao humano. Não cobertos explicitamente: orçamento de bytes por decisão e roteamento dinâmico de responsabilidades.

✓ Runtime assíncrono supervisiona workers de código (Codex, DeepAgents, OpenCode, Hermes), observando, avaliando e intervindo com eventos do tipo WORKER_COMPLETED/FAILED e verificações — `src/foreman/runtime.py` · `FactoryRuntime`
✓ Provedores de evidência por comando (argv sem shell, timeout, buffer de saída limitado) coletados após worker completar — `src/foreman/evidence.py` · `run_command_evidence`
✓ Modelo de decisão do supervisor com orçamento de bytes por par e por requisição (controle de custo de contexto) configurável por ambiente — `src/foreman/config.py` · `FactoryConfig`
✓ Roteamento hierárquico de responsabilidades que ativa checagens conforme a tarefa, com trace de decisão persistido — `src/foreman/runtime.py` · `resolve_hierarchical_routing`
✓ Adaptadores de hooks que traduzem protocolos de assistentes (Codex/DeepAgents) e podem bloquear/injetar contexto nas ações do agente — `src/foreman/hook_adapters.py` · `CodexHookAdapter`
✓ Instalação atômica de hooks v2 (arquivo temporário + os.replace) mesclando handlers sem destruir configuração existente — `src/foreman/deepagents_setup.py` · `install_deepagents_hooks`
✓ Sistema de extensões com descoberta por entry points, snapshots sincronizados com revisão/expiração e credenciais no keyring do SO — `src/foreman/extensions.py` · `ExtensionManager`
✓ Direção de worker em andamento (steering) com limite de intervenções por worker e janela de tolerância — `src/foreman/config.py` · `steering_enabled`

### zunoworks/gateguard — garimpar

- Código: 78 arquivos, 78 KB; linguagens: py 19 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de design para o item 34.1 (classificador de risco por raio de explosão), para o 35.1 (recibos/trilha à prova de violação com âncoras externas) e para o laço de governança da F14: medir o efeito de um comando destrutivo antes de negar, exigir evidência observada em vez de autorelato, e o portão ' rode testes após N edições'. O código em si é Python acoplado aos hooks do Claude Code, então o valor é o mecanismo, não a reimplementação direta.
- Já no plano: 34.1 (classificador por raio de explosão) parcialmente, e conceitos de F14 (14.3/14.5) e 32.1; o portão bughunt e as âncoras de trilha não têm item equivalente

✓ Mede o raio de explosão de comandos destrutivos (rm, git reset --hard, drop table, terraform destroy) antes de negar: conta arquivos, bytes, arquivos 'unbacked' (só na árvore de trabalho) e fora do repositório, e embute os números na mensagem de negação — `src/gateguard/blast.py` · `analyze_blast`
✓ Retorno estruturado do reconhecimento de destruição com campos kind/targets/file_count/total_bytes/unbacked/outside_repo/truncated, resumo limitado para caber no registro de auditoria — `src/gateguard/blast.py` · `BlastReport`
✓ Classifica o risco de uma edição em 'high'/'elevated'/'normal' por caminhos sensíveis (auth, payment, migrações, .env, CI) e por mudança de assinatura de função/classe/import — `src/gateguard/audit.py` · `risk_tier`
✓ Ledger de evidências observadas: registra Read/Grep/Glob/Bash investigativo com TTL de 1800s e teto de 200 entradas, e libera o portão quando a investigação realmente ocorreu (confia no comportamento observado, não no autorelato) — `src/gateguard/audit.py` · `evidence_entry`
✓ Portão bughunt: após N edições sem comando de verificação (pytest/cargo test/npm test), nega a próxima operação com cooldown e debounce por arquivo — `src/gateguard/bughunt.py` · `bughunt_gate_should_fire`
✓ Trilha de auditoria à prova de violação: cadeia de hash verificável dos registros, com âncoras fixadas como objetos git em refs/gateguard/anchors/ e envio a um remoto externo — `src/gateguard/trail.py` · `verify_chain`
✓ Seguro de destruição: nega uma vez, e só libera a repetição após capturar e verificar um snapshot git pré-destruição que comprovadamente contém os arquivos (fail-closed) — `src/gateguard/config.py` · `InsuranceConfig`
✓ Hook PreToolUse que emite permissionDecision deny/allow para o Claude Code, com padrões destrutivos extensíveis por .gateguard.yml e autoproteção do próprio arquivo do guardião — `src/gateguard/hook.py` · `BUILTIN_DESTRUCTIVE_BASH`

### akshayg999/mistralocr---ai-powered-document-extraction — descartar

- Código: 11 arquivos, 23 KB; linguagens: py 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: o zylos já planeja ingestão de documentos no RAG (F22.4 fatiamento por estrutura) e RAG multimodal (34.7), que seriam locais. No máximo a ideia de extrair tópicos/idiomas de um documento para indexação, mas aqui depende de API de nuvem paga.
- Já no plano: não (F22.4 e 34.7 já cobrem fatiamento e RAG multimodal com abordagem melhor)

✓ OCR de imagens e PDFs delegado por completo ao serviço em nuvem do Mistral (modelos mistral-ocr-latest, pixtral-12b, ministral-8b), sem OCR local — `app.py` · `process_pdf_ocr`
✓ Saída estruturada via Pydantic, com raw_markdown anexado ao resultado do OCR — `app.py` · `StructuredOCR`
✓ Endpoint FastAPI único de upload que salva em temporário, processa e apaga — `app.py` · `structured_ocr_endpoint`
✓ Chave de API lida do ambiente ou do cabeçalho X-API-Key; nenhuma sanitização além disso — `app.py` · `get_mistral_client`
✓ UI Streamlit que só consome o endpoint local http://localhost:8000/api/structured-ocr — `streamlit_app.py` · `process_document`
✓ Script que sobe FastAPI e Streamlit como subprocessos com threads e abre o navegador — `run_app.py` · `run_command`
✓ Exibição recursiva do JSON extraído em tabelas e links de download base64 — `streamlit_app.py` · `display_nested_structure`

### getasterisk/opcode — descartar

- Código: 238 arquivos, 45 KB; linguagens: tsx 90 arq., ts 35 arq., rs 20 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Quase nada: o plano já cobre desktop Tauri (F19), checkpoints de execução (37.5), cliente/servidor MCP (27A/37.16) e agentes com banco. O único detalhe aproveitável seria a ideia de fork/restauração de sessão a partir de checkpoint, já prevista em 37.5.
- Já no plano: F19 (app desktop Tauri), 37.5 (checkpoints), 27.1-27.4 e 37.16 (MCP), 37.12/37.13 (skills e subagentes), 14.8/23.x (painéis do cockpit)

✓ Backend Tauri gerencia checkpoints de sessão do Claude Code, com comandos para criar, restaurar, listar, forkar e obter diff, e estado compartilhado via CheckpointState gerenciado pelo app — `src-tauri/src/main.rs` · `CheckpointState`
✓ Expõe comandos MCP ao frontend (adicionar, listar, remover, testar conexão e até importar do Claude Desktop), mas como cliente que edita configuração, não como servidor MCP próprio — `src-tauri/src/main.rs` · `mcp_add_from_claude_desktop`
✓ Sistema de agentes com banco SQLite (rusqlite) e comandos de execução, histórico, métricas em tempo real, importação/exportação e busca de agentes no GitHub — `src-tauri/src/main.rs` · `AgentDb`
✓ Telemetria PostHog embutida com gerenciamento de consentimento e sanitização de PII (caminhos de arquivo, chaves, e-mails) antes do envio — `src/lib/analytics/index.ts` · `sanitizeProperties`
✓ Interface em React com sistema de abas, painéis de sessões, editor de CLAUDE.md e widgets de ferramentas, inicializando modo web — `src/App.tsx` · `TabManager`
✓ Registro de processos em Rust para sessões do Claude Code em execução (listar, matar, streaming de saída) — `src-tauri/src/main.rs` · `ProcessRegistryState`
✓ A maior parte do repositório é frontend TSX/TS (90+ arquivos) com reexports de widgets e componentes UI; o Rust é o invólucro Tauri com ~20 arquivos — `src/components/widgets/index.ts` · `BashWidget`

### google/oss-fuzz — descartar

- Código: 7204 arquivos, 35 KB; linguagens: sh 1601 arq., py 532 arq., java 430 arq., cc 304 arq., c 195 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente. A ideia de fuzzing contínuo e reproducibilidade de build já está coberta pelo F26.2 (cargo fuzz para parser de argumentos, egress, deep links) e F26.6 (SBOM/proveniência); o resto é infraestrutura Cloud/Docker do Google, fora do escopo.
- Já no plano: 26.2 (cargo fuzz) e 26.6 (SBOM e proveniência), fase F26

✓ Bisecta commits para achar onde um bug de fuzzing foi introduzido ou corrigido, rodando containers Docker e checando marcadores de crash como '==ERROR' e 'DEDUP_TOKEN:' — `infra/bisector.py` · `_check_for_crash`
✓ Constrói fuzzers de um projeto OSS-Fuzz em um commit específico, recontratando a imagem e substituindo o digest do base-builder quando o build falha — `infra/build_specified_commit.py` · `build_fuzzers_from_commit`
✓ Fuzzer Atheris (Python) que gera testcases JSON para exercitar o código de cobertura do próprio OSS-Fuzz, com empacotamento via pyinstaller no build.sh — `.clusterfuzzlite/coverage_atheris_fuzzer.py` · `TestOneInput`
✓ Script de build da própria integração ClusterFuzzLite que empacota o fuzzer Python standalone e gera wrapper com LD_PRELOAD do sanitizer — `.clusterfuzzlite/build.sh` · `fuzzer_package`
✓ Projeto de exemplo que fuzzeriza um serviço userver via honggfuzz netdriver, com stub de LLVMFuzzerTestOneInput vazio para libfuzzer — `projects/userver/main.cpp` · `LLVMFuzzerTestOneInput`
✓ Servidor HSQLDB em memória como fixture de fuzzing para o projeto spring-framework-jdbc, com polling de estado no fechamento — `projects/spring-framework/spring-jdbc/Server.java` · `Server`
✓ Ferramenta Go que funde perfis pprof de cobertura em um único arquivo de saída — `infra/base-images/base-runner/gocoverage/pprof-merge/main.go` · `profile.Merge`
✗ Imagens base Dockerfile para builder/runner de fuzzing em cada linguagem (incluindo Rust), usadas só como ambiente de compilação, não como biblioteca — `infra/base-images/base-builder-rust/Dockerfile` · `Dockerfile`

### imp0rtp3/js-yara-rules — descartar

- Código: 21 arquivos, 0 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos não tem motor YARA nem item de varredura de conteúdo malicioso por assinatura no plano; no máximo serviria como dado para um futuro escaneador de arquivos JS baixados por agentes, que o plano não prevê. Não há código Rust, mecanismo ou algoritmo a reaproveitar.
- Já no plano: não

✗ Repositório de regras YARA: as assinaturas são agregadas num arquivo único consolidado — `all_rules.yar` · `all_rules.yar`
✗ Regras de APT para JavaScript, como a regra do EvilNum de julho de 2021 — `yara/APT_EvilNum_JS_Jul_2021_1.yara` · `APT_EvilNum_JS_Jul_2021_1.yara`
✗ Regras de crimes informáticos, incluindo SocGholish e Emotet — `yara/crime_socgholish.yar` · `crime_socgholish.yar`
✗ Regras genéricas de deteção de JavaScript ofuscado e cloaking — `yara/general_cloaking.yar` · `general_cloaking.yar`
✗ Script shell para gerar os rulefiles individuais, o único código não-YARA (1 arquivo sh) — `create_one_rulefile.sh` · `create_one_rulefile.sh`
✗ Regra de minerador de criptomoedas em JavaScript (me0w) — `yara/me0w-js-miner.yar` · `me0w-js-miner.yar`

### inquest/awesome-yara — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Attribution 4.0 International License (CC BY 4.0)  (modelo: CC BY 4.0)
- Serve ao zylos: nada — é uma lista de links sobre regras YARA, sem mecanismo reaproveitável. No máximo serviria como referência de leitura para o SOAR (F21) detectar IOC via YARA, mas não há código para assimilar.
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código; a árvore tem só README, README_CN, LICENSE, CONTRIBUTING, .travis.yml e uma imagem PNG — `README.md` · `awesome-yara`
✓ O resumo indica 0 KB de tamanho e nenhuma linguagem de programação com bytes de código — `README.md` · `awesome-yara`
✓ Não há trechos de código central: o resumo marca explicitamente '(nenhum arquivo de código encontrado)' — `README.md` · `awesome-yara`
✓ Licença é CC BY 4.0 (conteúdo editorial), confirmando natureza de documento e não de software — `LICENSE` · `Creative Commons`
✗ É uma lista curada de recursos/regras YARA (documentação de links, não implementação) — `CONTRIBUTING.md` · `YARA`
✗ Configuração de CI do Travis presente apenas para checagem de links da lista, não para compilar/executar nada — `.travis.yml` · `language: none`

### intellectronica/oss-ai-swe — descartar

- Código: 28 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Creative Commons Legal Code  (modelo: Creative Commons Legal Code (não é licença de software))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório não contém nenhum arquivo de código executável (trechos centrais vazios, bytes de código: nenhuma) — `mkdocs.yml` · `site_name`
✓ Estrutura é de site de documentação MkDocs com tema customizado e deploy via GitHub Actions — `.github/workflows/deploy.yml` · `deploy`
✓ Páginas são resumos/dicas de ferramentas de SWE com IA, não implementações — `docs/aider.md` · `aider`
✓ Página dedicada a outra ferramenta de agente CLI, conteúdo textual — `docs/codex-cli.md` · `codex-cli`
✓ Licença é Creative Commons Legal Code, não uma licença de software reutilizável — `LICENSE` · `Creative Commons Legal Code`
✗ Página dedicada ao agente OpenHands, conteúdo textual — `docs/open-hands.md` · `open-hands`
✗ Nenhum crate, pacote ou diretório de código-fonte na árvore; apenas docs/, overrides/ e stylesheets/ — `docs/index.md` · `index`

### kaderkck/hewn-forge — descartar

- Código: 6 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore não contém nenhum arquivo .rs nem diretório de código; só README, SVGs, index.html e um workflow — `README.md` · `index.html`
✗ Nenhum byte de código em nenhuma linguagem reportado no resumo — `index.html` · `index.html`
✗ Arquivos SVG são apenas assets visuais (botão e preview), não implementação — `button.svg` · `button.svg`
✗ Workflow com nome ofuscado, sem código-fonte associado para auditar — `.github/workflows/rkOlZLuKNeHr.yml` · `rkOlZLuKNeHr.yml`
✗ Arquivo solto e aleatório dentro de .github, indício de repositório gerado/placeholder — `.github/QTVWsSjFqPxgvs` · `QTVWsSjFqPxgvs`
✗ Sem arquivo de licença — `README.md` · `README.md`

### kyverno/kyverno — descartar

- Código: 5634 arquivos, 98 KB; linguagens: go 1111 arq., sh 35 arq., py 22 arq., js 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Controlador de background que processa UpdateRequests de políticas (geração/mutação) com leader election e workers — `cmd/background-controller/main.go` · `background.NewController`
✓ Webhook TLS de cleanup com handlers encadeados de admission (dump, metrics, denial de policies legadas) — `cmd/cleanup-controller/server.go` · `NewServer`
✓ Compilador e engine de políticas CEL (validating, mutating, generating, image-validating) com provider por informer — `cmd/cleanup-controller/main.go` · `engine.NewFetchProvider`
✓ Validação de flags HTTP allowlist/blocklist em fail-fast no startup — `cmd/background-controller/main.go` · `celcompiler.ValidateHTTPFlags`
✓ Init container que adquire lease kyvernopre-lock e limpa webhooks/reports órfãos de instalação antiga — `cmd/kyverno-init/main.go` · `acquireLeader`
✓ Store de entradas de contexto global com limite máximo configurado — `cmd/background-controller/main.go` · `store.New`
✓ Breaker que pausa background scan quando excede o máximo de reports efêmeros — `cmd/background-controller/main.go` · `breaker.NewBreaker`
✓ Utilitário de CLI para checar prontidão de endpoints/HTTP e deletar webhooks gerenciados — `cmd/readiness-checker/main.go` · `runDeleteWebhooks`

### llvm/llvm-project — descartar

- Código: 193397 arquivos, 266 KB; linguagens: h 14948 arq., cpp 12471 arq., c 936 arq., py 604 arq., hpp 600 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0 WITH LLVM-exception)
- Serve ao zylos: nada
- Já no plano: não

✓ Libclang expõe API C estável para parsear código em AST e extrair informações de símbolos para ferramentas de desenvolvimento — `clang/include/clang-c/Index.h` · `clang_createIndex`
✓ clangd define interface abstrata de índice de símbolos com busca fuzzy, lookup e relações — `clang-tools-extra/clangd/index/Index.h` · `SymbolIndex`
✓ clangd implementa índice delegável com snapshot trocável sob mutex — `clang-tools-extra/clangd/index/Index.cpp` · `SwapIndex`
✓ libcxx implementa contagem de referência atômica de shared_ptr com locks segmentados — `libcxx/src/memory.cpp` · `__shared_weak_count`
✓ Runtime de Blocks usa CAS atômico multiplataforma para refcount com latch — `compiler-rt/lib/BlocksRuntime/runtime.c` · `latching_incr_int`
✓ lld usa alocador específico por contexto do linker — `lld/Common/Memory.cpp` · `getOrCreate`
✗ Máquina de CI infraestrutura de build/teste do compilador, não de auditoria de agentes — `.ci/monolithic-linux.sh` · `main`

### mandiant/flare-floss — descartar

- Código: 276 arquivos, 108 KB; linguagens: py 77 arq., tsx 2 arq., ts 2 arq., js 1 arq., mjs 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI de análise de malware com tipos de strings (static, stack, tight, decoded, language) e filtros por seção/estrutura/tag — `floss/cli.py` · `make_parser`
✓ Pipeline de análise que roda sobre o emulador vivisect com hooks de API do Windows (VirtualAlloc, memcpy, strlen etc.) para decodificar strings — `floss/api_hooks.py` · `ApiMonitor`
✓ Motor de tags que classifica strings via bancos de dados (winapi, oss, expert, prevalência global, junk code) — `floss/tags/engine.py` · `load_databases`
✓ Cache de resultados endereçado por conteúdo (SHA-256 da amostra + versão + formato) com gravação atômica e lock — `floss/cache.py` · `compute_key`
✓ Renderização de resultados em texto, JSON, sumário e HTML standalone — `floss/render/html.py` · `require_html_template`
✓ Viewer web React com lista virtualizada para navegar o documento de resultados — `viewer/src/App.tsx` · `VirtualList`
✗ Extração específica de strings de binários Go e Rust (identificação de linguagem, cobertura e hashes) — `floss/language/rust/extract.py` · `extract_rust_hashes`

### michaelho02/open-dots — descartar

- Código: 108 arquivos, 170 KB; linguagens: tsx 36 arq., ts 29 arq., mjs 3 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Estado de sessão do agente que rastreia revisões de assets e exige inspeção visual antes de aprovar revisão (verdict approved/revise) — `lib/agent-session.ts` · `reviewAsset`
✓ Heurística que infere a próxima passada de desenho (outline/fill/shade/highlight/verify) a partir de cobertura e contagem de cores — `lib/agent-session.ts` · `inferPassHint`
✓ Renderização de matriz de pontos decorativa com presets de cor e padrões (diamond, rose, rings) — `lib/dotmatrix-core.tsx` · `getPatternIndexes`
✓ Primitivas de desenho em grade de pixels (pincel, linha de Bresenham, flood fill, rasterização de formas com máscara) — `lib/draw.ts` · `floodFill`
✓ Store client-side do filme/páginas com undo/redo, camadas e persistência em localStorage com migração de versões antigas — `lib/film-store.tsx` · `migratePage`
✓ Galeria de histórias hospedada no Vercel Blob, listando manifestos story.json validados — `lib/gallery.ts` · `isGalleryStory`
✗ Rotas de API do app limitadas a stories; nada de gateway de modelos, MCP servidor ou sandbox — `app/api/stories/route.ts` · `route.ts`

### n0zom1z0/dx-ball — descartar

- Código: 813 arquivos, 50 KB; linguagens: h 109 arq., c 103 arq., cpp 57 arq., py 38 arq., java 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Implementa física do jogo (bola, rebote na raquete, colisão com tijolos) em C procedural — `src/core.c` · `dxball_update_balls`
✓ Define ops de quadro como struct de ponteiros de função para ciclo de vida do jogo — `src/core.h` · `DxBallFrameOps`
✓ Camada de despacho de modos (intro, jogo, editor, game over, splash) com máquina de estados — `src/runtime.cpp` · `dxball_dispatch_frame`
✓ Struct de ops de runtime (carregar PCX, bancos de sprites, sons) como interface plugável — `src/runtime.h` · `DxBallRuntimeOps`
✓ Heap própria com API de create/allocate/release ligável em tempo de execução — `src/allocator.h` · `DxBallHeapApi`
✓ Backend de heap nativo Win32 (HeapCreate/HeapAlloc/HeapFree) e fallback malloc para outros hosts — `src/allocator_host.c` · `host_allocate`
✓ Lista duplamente encadeada de projéteis/efeitos com travessia FASTCALL — `src/core.h` · `DxBallProjectileList`

### nabilrfg12/reverse-engineer-anything — descartar

- Código: 2217 arquivos, 26 KB; linguagens: ts 990 arq., mjs 169 arq., py 16 arq., java 8 arq., swift 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é um MCP server de engenharia reversa em TypeScript, fora do domínio do zylos. No máximo, o padrão de catálogo tipado de ferramentas com digest do catálogo (item 34.21 do plano) é uma inspiração, mas o plano já cobre isso.
- Já no plano: 34.21 (catálogo de ferramentas com esquema sob demanda), 37.16 e F27A (servidor/cliente MCP) já cobrem os mecanismos MCP equivalentes; engenharia reversa não é objetivo do plano

✓ CLI de análise binária com dezenas de comandos (decompile, xrefs, inspect-macho, analyze) registrados sobre a biblioteca 'incur' — `src/cli.ts` · `createCli`
✓ Servidor MCP de longa duração via stdio com sessão binária, handlers idempotentes de SIGINT/SIGTERM e recarga de configuração por SIGHUP — `src/main.ts` · `startMcpTransport`
✓ Catálogo de ferramentas MCP com esquemas Zod convertidos a JSON Schema e digests SHA-256 canônicos do catálogo — `src/catalogIdentity.ts` · `createToolCatalog`
✓ Bundle de evidências importável/exportável/comparável com exportação atômica e validação — `src/cliEvidenceCommands.ts` · `exportEvidenceBundleCommand`
✓ Comando de cenário controlado de navegador Playwright que retorna evidência limitada — `src/cliBrowserScenarioCommands.ts` · `captureBrowserScenario`
✓ Observação passiva de targets V8 Inspector de Node/Electron com janela de observação configurável — `src/cliJavaScriptRuntimeCommands.ts` · `observeJavaScriptRuntime`
✓ Inventário canônico de comandos CLI com aliases e mapeamento de comandos para operações MCP — `src/cliCommandNames.ts` · `CLI_COMMANDS`
✓ Pontes nativas para ferramentas externas: Ghidra em Java, mitmproxy, pwndbg/pwntools em Python, LLDB tracer e UI nativa em Swift — `bridge/ghidra/ReaGhidraBridge.java` · `ReaGhidraBridge`

### neo23x0/yara-style-guide — descartar

- Código: 11 arquivos, 0 KB; linguagens: nenhuma; licença detectada: GPL (modelo: GPL)
- Serve ao zylos: nada
- Já no plano: não

✓ Sem LICENSE de código funcional relevante ao plano; licença GPL — `LICENSE` · `LICENSE`
✗ Sem arquivos de código: 11 arquivos com 0 KB e nenhuma linguagem detectada — `README.md` · `README.md`
✗ Todos os arquivos de conteúdo são amostras de regras YARA (.yar), não código executável — `samples/demo.yar` · `demo.yar`
✗ Amostras destinadas a ilustrar problemas de QA e regras quebradas, típicas de material didático de escrita de regras — `samples/demo-qa-issues.yar` · `demo-qa-issues.yar`
✗ Amostras de más práticas de escrita de regras YARA — `samples/demo-bad.yar` · `demo-bad.yar`
✗ Exemplo de gerador de regras para webshells, apenas como amostra de regra YARA — `samples/gen_webshells.yar` · `gen_webshells.yar`
✗ Exemplo de regra privada (private rule), conteúdo didático de estilo — `samples/private-rule-example.yar` · `private-rule-example.yar`

### newton-software/devil — descartar

- Código: 205 arquivos, 1681 KB; linguagens: js 53 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor WebSocket que spawna o processo a depurar e cria uma Session de depuração, com autenticação por token e aperto de mão literal ('Greetings, Master!') — `src/server/Server.js` · `Server`
✓ Cliente WebSocket que conecta ao servidor e repassa opções de execução (run/pause/resume/stop) para abrir o frontend DevTools num iframe — `src/client/Client.js` · `Client`
✓ Camada de agentes do protocolo Chrome DevTools que mapeia comandos como Runtime.evaluate para chamadas no depurador V8 interno — `src/server/agents/Runtime.js` · `agents.Runtime`
✓ Base dos agentes com métodos dummies e despacho de comandos não implementados retornando erro — `src/server/Agent.js` · `Agent`
✓ Módulo que converte objetos JS em RemoteObject com objectId, preview e grupos de objetos para o protocolo do inspector — `src/server/Debuggee.js` · `RemoteObject`
✓ UI em jQuery para o app nw.js com diálogo de arquivo, argumentos e botões de controle do debuggee — `src/client/Ui.js` · `Ui`
✓ Vendored de biblioteca colors.js dentro do testapp (não é código do projeto em si) — `testapp/lib/colors/lib/index.js` · `extendStringPrototype`

### nickcrew/claude-cortex — descartar

- Código: 1547 arquivos, 387 KB; linguagens: py 179 arq., sh 20 arq., ts 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o padrão de índice determinístico de agentes por front matter (37.13) e o esquema de hooks de laço (37.3) já estão no plano em Rust, e o resto é cola específica do ecossistema Claude Code/tmux em Python.
- Já no plano: 37.3, 37.12, 37.13, 32.9, F14

✓ Constrói índice determinístico agents/agent-index.json a partir do front matter YAML de agents/*.md, com validação de campos como keywords e delegate_when — `claude_ctx_py/agent_index.py` · `build_index`
✓ CLI com subcomandos de skills (list, validate, rebuild-index, curate, recommend, audit, move) que gerencia arquivos Markdown, não execução de agentes — `claude_ctx_py/cli.py` · `_build_skills_parser`
✓ Hooks que se registram no settings.json do Claude/Codex (agent_suggest, commit_cadence, large_file_gate, workspace_validator), válidos só para esses harnesses — `claude_ctx_py/hooks/__init__.py` · `HOOK_SUBCOMMANDS`
✓ Camada git com commit/patch/push/stash protegidos, recusando operações em main/master e árvore suja — `claude_ctx_py/git/run.py` · `is_protected_branch`
✓ TUI Textual de 253 KB que lista/instala assets, gerencia worktrees e diálogos de MCP; orquestração de UI, não de agentes — `claude_ctx_py/tui/main.py` · `AgentTUI`
✓ Statusline decorativa do Claude Code com cache em /tmp e ícones ANSI — `bin/cortex_statusline.py` · `get_git_info`
✓ Diretório archive/ com ~100 definições de agentes desativadas em Markdown puro, sem código executável — `archive/agents/multi-agent-coordinator.md` · `multi-agent-coordinator`

### node-inspector/node-inspector — descartar

- Código: 620 arquivos, 75 KB; linguagens: js 386 arq., sh 3 arq., py 1 arq.; licença detectada: LICENSE: Copyright (c) 2011, Danny Coates All rights reserved. (modelo: MIT (copyright Danny Coates, 2011; componentes do front-end com licenças BSD do Google/Apple))
- Serve ao zylos: nada
- Já no plano: não

✓ A API pública só monta URLs do inspector e do WebSocket a partir de host/porta/porta de debug, sem qualquer mecanismo de auditoria — `index.js` · `buildInspectorUrl`
✓ O lado servidor traduz eventos do debugger V8 em eventos do front-end do DevTools, caso de uso é depuração de processos Node — `lib/BreakEventHandler.js` · `BreakEventHandler`
✓ Converte backtraces do protocolo V8 em call frames do inspector, com resolução de escopos por objectId sintético — `lib/CallFramesProvider.js` · `CallFramesProvider`
✓ Agente de console que injeta código no processo depurado para capturar mensagens do console — `lib/ConsoleAgent.js` · `ConsoleAgent`
✓ Front-end é um snapshot do DevTools do Chromium (copyright Google/Apple/WebKit), não código próprio do projeto — `front-end/Runtime.js` · `Runtime`
✓ Overridades específicas do Node apenas adaptam o front-end empacotado — `front-end-node/NodeInspectorOverrides.js` · `NodeInspectorOverrides`
✗ Projeto é JavaScript legado (jshint, travis), sem Rust, sem conceitos de agentes, gateway ou políticas de segurança — `bin/node-debug.js` · `node-debug`

### openssl/openssl — descartar

- Código: 6214 arquivos, 154 KB; linguagens: c 1346 arq., h 468 arq., sh 17 arq., py 3 arq., rb 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: o zylos não implementaria TLS/cripto próprio. No máximo, o padrão de tabelas de dispatch e providers carregáveis do OpenSSL inspira conceitualmente a arquitetura de plugins/skills, mas isso já está coberto pelo plano (F27A, 35.4).
- Já no plano: não (nada específico; temas de segurança já cobertos por F26, 32.9 e 35.4)

✓ Implementação TLS/DTLS com demonstrações de servidor DTLSv1.3 stateless usando cookies de HelloRetryRequest vinculados ao endereço do par — `demos/dtlsecho/main.c` · `generate_cookie`
✓ Ouvinte DTLS multi-conexão com SSL_poll, threads por conexão e backoff de retransmissão limitado — `demos/dtlslistenerecho/main.c` · `dtls_timer_cb`
✓ Núcleo de construção e cache de métodos por <operation_id, nome, propriedade> com stores temporários e callbacks get/put/construct — `include/internal/core.h` · `ossl_method_construct`
✓ API pública de providers baseada em tabelas de dispatch OSSL_DISPATCH e ponto de entrada OSSL_provider_init_fn para módulos carregáveis — `include/openssl/core.h` · `ossl_dispatch_st`
✓ Sistema de parâmetros genéricos tipados (inteiros, strings UTF-8, octets, ponteiros) com terminação por chave NULL — `include/openssl/core.h` · `ossl_param_st`
✓ API Engine removida no OpenSSL 4.0, mantida apenas como stubs de compatibilidade que retornam valores padrão com mensagens de deprecação — `include/openssl/engine.h` · `ENGINE_FUNC`
✓ Fuzzing do handshake de servidor TLS reutilizando certificado DER fixo copiado do BoringSSL — `fuzz/server.c` · `kCertificateDER`

### orlp/foldhash — descartar

- Código: 21 arquivos, 54 KB; linguagens: rs 8 arq., py 3 arq.; licença detectada: LICENSE: Copyright (c) 2024 Orson Peters  (modelo: Copyright (c) 2024 Orson Peters (Zlib/Apache style permissive license, proprietary copyright header in LICENSE))
- Serve ao zylos: Nada diretamente; poderia apenas substituir o hasher padrão em HashMaps do zylos para ganho de desempenho, o que é uma micro-otimização sem valor estratégico.
- Já no plano: não

✓ Implementa algoritmo de hash rápido não criptográfico e minimamente resistente a DoS para hashmaps, bloom filters e count sketching — `src/lib.rs` · `folded_multiply`
✓ Oferece variantes fast e quality para tabelas hash e algoritmos estatísticos como HyperLogLog e MinHash — `src/lib.rs` · `RandomState`
✓ Expõe alias de conveniência HashMap/HashSet com RandomState do foldhash e traits de extensão para new/with_capacity — `src/convenience.rs` · `HashMapExt`
✓ Hasher otimizado para velocidade com sponge de 128 bits e rotacionamento dependente do comprimento para evitar extensão de comprimento — `src/fast.rs` · `FoldHasher`
✓ Variante de qualidade que aplicará um folded_multiply extra sobre o resultado para melhor independência estatística — `src/quality.rs` · `FoldHasher`
✓ Geração de semente global usando ASLR (ponteiro de pilha, ponteiro de função), tempo e atomic spin lock, sem dependências — `src/seed.rs` · `generate_global_seed`
✓ Funciona em no_std com fallback de semente global fixa quando não há suporte a atomics de 8 bits — `src/seed.rs` · `GlobalSeed`

### ossf/criticality_score — descartar

- Código: 185 arquivos, 46 KB; linguagens: go 81 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Coleta sinais de repositórios via coletores GitHub e deps.dev e escreve em BigQuery — `cmd/collect_signals/main.go` · `NewWorker`
✓ Calcula score de criticalidade por algoritmo configurável em YAML (ex.: pike) sobre sinais coletados — `cmd/scorer/main.go` · `scorer.FromConfig`
✓ Enumera repositórios do GitHub por data e estrelas via GraphQL — `cmd/enumerate_github/main.go` · `searchWorker`
✓ Agrega CSVs fragmentados de um bucket de armazenamento para um CSV final — `cmd/csv_transfer/main.go` · `processShardSet`
✓ Worker processa lotes de repositórios e grava JSON/CSV em blob store — `cmd/collect_signals/worker.go` · `collectWorker`
✓ Fila de prioridade que ordena linhas por score para saída — `cmd/scorer/pq.go` · `PriorityQueue`
✓ Coletores plugáveis registrados por tipo de fonte — `internal/collector/registry.go` · `registry`

### primeintellect-ai/verifiers — descartar

- Código: 391 arquivos, 205 KB; linguagens: py 234 arq., mjs 4 arq., js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Executa rollouts de avaliação em lote com semáforo de concorrência e gravação incremental em traces.jsonl — `verifiers/v1/cli/run.py` · `run_episodes`
✓ Representa o rollout como grafo de mensagens com nós que guardam tokens delta, mask e logprobs por token para treino — `verifiers/v1/graph.py` · `MessageNode`
✓ Agente reutilizável (harness x modelo x runtime) com run(task) -> Trace e interação turn a turn — `verifiers/v1/agent.py` · `AgentRun`
✓ Servidor de intercepção que faz proxy de tráfego de modelo e ferramentas de vários rollouts, com cache de replan por chave de idempotência — `verifiers/v1/interception/server.py` · `_prune_idempotent_requests`
✓ Configuração de runtime com política de rede allowlist/blocklist combinada por interseção de regras — `verifiers/v1/configs/runtime.py` · `NetworkPolicyConfig`
✓ Configuração de agente com limites por turno/tokens, timeouts por fase e checkpoint de rollout com snapshot de memória — `verifiers/v1/configs/agent.py` · `RolloutCheckpointConfig`
✗ Suite de testes de integração cobrindo multi-turn, ferramentas, user sim, políticas de rede e checkpoints — `tests/integration/test_multi_turn.py` · `conftest`

### reversinglabs/reversinglabs-yara-rules — descartar

- Código: 312 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório contém somente arquivos .yara de assinaturas de malware, organizados por categoria (backdoor, ransomware, trojan, infostealer, rootkit, downloader, exploit, pua) — `README.md` · `yara`
✓ Sem nenhum código em linguagem de programação: bytes de código por linguagem aparecem como 'nenhuma' e a seção de trechos de arquivos centrais está vazia — `LICENSE` · `MIT`
✓ Regras YARA para backdoors Linux e Windows, incluindo amostras como BPFDoor, GTPDOOR e Konni — `yara/backdoor/Linux.Backdoor.BPFDoor.yara` · `backdoor`
✓ Grande coleção de regras de ransomware cobrindo famílias como LockBit, BlackCat, Conti e WannaCry — `yara/ransomware/Win32.Ransomware.LockBit.yara` · `ransomware`
✓ Regras de infostealers, incluindo StealC, Skuld e WeaselStore — `yara/infostealer/Win64.Infostealer.WeaselStore.yara` · `infostealer`
✓ Regras de rootkits Linux (Pumakit) e wipers/trojans (Emotet, Dridex, AcidRain) — `yara/rootkit/Linux.Rootkit.Pumakit.yara` · `rootkit`
✗ Sem ferramenta de execução, motor de varredura, CLI ou biblioteca: só um diretório de assinaturas e um README — `README.md` · `README`

### rocketchat/rocket.chat — descartar

- Código: 14644 arquivos, 44 KB; linguagens: ts 5932 arq., tsx 3478 arq., js 73 arq., mjs 48 arq., sh 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Cliente REST tipado com 2FA (TOTP) retriable e upload via XHR, específico da API do Rocket.Chat — `packages/api-client/src/index.ts` · `RestClient`
✓ Autenticação por bcrypt + SHA-256 de token de login, lógica de conta do chat, não de agentes — `packages/account-utils/src/index.ts` · `hashStampedToken`
✓ Orquestrador de apps (engine de integrações do chat) via proxy, dependente do ecossistema Rocket.Chat — `packages/apps/src/orchestrator.ts` · `registerOrchestrator`
✓ Broker de serviços distribuídos do servidor Meteor, com proxies nomeados por serviço (presence, omnichannel etc.) — `packages/core-services/src/index.ts` · `proxify`
✓ Agendador de cron com lock renovável e histórico em MongoDB, para jobs do servidor de chat — `packages/cron/src/index.ts` · `AgendaCronJobs`
✓ Parser de mensagens em Rust exposto ao Node via NAPI-RS, apenas para formatação de mensagens do chat — `packages/message-parser-napi/index.js` · `parseFlat`
✗ Tipagens do domínio do chat (salas, mensagens, omnichannel, livechat), nada de agentes ou RAG — `packages/core-typings/src/index.ts` · `IAISearchService`

### rohitg00/everything-claude-code — descartar

- Código: 56 arquivos, 9 KB; linguagens: sh 6 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills completas), 37.13 (subagentes declarados), 37.6 (/contexto e /compactar), 32.6 (curador de memória/skills), 34.20 (memória em três camadas)

✓ Hooks de shell que gravam log de compactação em arquivo de texto e anotam sessões em Markdown, sem lógica além de echo/sed — `hooks/memory-persistence/pre-compact.sh` · `COMPACTION_LOG`
✓ Script de fim de sessão que cria/atualiza arquivo de sessão diário com template de contexto — `hooks/memory-persistence/session-end.sh` · `SESSION_FILE`
✓ Script de início de sessão que apenas lista arquivos .tmp recentes e conta skills aprendidas, sem carregar nada — `hooks/memory-persistence/session-start.sh` · `LEARNED_DIR`
✓ Contador de chamadas de ferramenta em /tmp que sugere /compact após 50 chamadas, só emitindo texto em stderr — `hooks/strategic-compact/suggest-compact.sh` · `COUNTER_FILE`
✓ Avaliador de sessão que conta mensagens 'user' no transcript e apenas sugere que o modelo extraia padrões, sem extração real — `skills/continuous-learning/evaluate-session.sh` · `MIN_SESSION_LENGTH`
✓ Mesmo script de compactação estratégica duplicado em dois caminhos (hooks/ e skills/), indicando organização por cópia — `skills/strategic-compact/suggest-compact.sh` · `THRESHOLD`
✓ Repositório é quase todo Markdown (agents/, commands/, rules/, skills/ em .md) com só 6 arquivos sh em 9 KB — `README.md` · `CLAUDE.md`
✓ Arquivo de exemplo de skills aprendidas em JSON, sem código que as gere ou valide — `skills/continuous-learning/config.json` · `min_session_length`

### rust-lang-nursery/lazy-static.rs — descartar

- Código: 19 arquivos, 9 KB; linguagens: rs 3 arq.; licença detectada: sem arquivo de licença (modelo: Apache-2.0 OU MIT (LICENSE-APACHE e LICENSE-MIT na árvore; sem arquivo de licença único))
- Serve ao zylos: nada
- Já no plano: não

✓ A documentação do crate declara que foi substituído por LazyLock da std e que não será mais atualizado além de correções — `src/lib.rs` · `LazyLock`
✓ A macro lazy_static gera tipos únicos que implementam Deref com inicialização via Once na primeira deref — `src/lib.rs` · `__lazy_static_internal`
✓ Implementação no_std usando spin::Once para inicialização preguiçosa — `src/core_lazy.rs` · `Lazy`
✓ Implementação padrão com Cell<MaybeUninit<T>> e std::sync::Once, com unsafe para retornar a referência estática — `src/inline_lazy.rs` · `Lazy`
✓ Trait público de suporte com método initialize para forçar a inicialização no ponto escolhido — `src/lib.rs` · `LazyStatic`
✓ Testes de falha de compilação garantem que visibilidade incorreta e static não-Sized são rejeitados — `tests/compile_fail/incorrect_visibility_restriction.rs` · `static`
✓ Testes cobrem uso em ambiente no_std — `tests/no_std.rs` · `no_std`

### rust-lang/cfg-if — descartar

- Código: 11 arquivos, 6 KB; linguagens: rs 1 arq.; licença detectada: sem arquivo de licença (modelo: MIT OR Apache-2.0 (LICENSE-APACHE e LICENSE-MIT presentes; o relatório 'sem arquivo de licença' está errado))
- Serve ao zylos: nada
- Já no plano: não

✓ A macro cfg_if permite cascata de blocos #[cfg] emitindo o primeiro que casa, negando os anteriores via #[cfg(all(..., not(any(...))))]. — `src/lib.rs` · `cfg_if`
✓ Recursão interna que acumula os cfgs já casados numa lista de negações. — `src/lib.rs` · `@__items`
✓ Agrupamento temporário de tokens para que o #[cfg] aplique a múltiplos itens (correção do issue #90). — `src/lib.rs` · `@__temp_group`
✓ Crate no_std, sem dependências, com negação de cfgs cumulativa testada em testes unitários. — `src/lib.rs` · `works2`
✓ O crate está oficialmente em modo de manutenção: substituído pelo cfg_select! estável desde Rust 1.95.0 e 'não será mais atualizado'. — `src/lib.rs` · `cfg_select!`
✗ Teste de integração de crate externo cobrindo o uso da macro fora do próprio crate. — `tests/xcrate.rs` · `xcrate`

### rustcrypto/stream-ciphers — descartar

- Código: 79 arquivos, 29 KB; linguagens: rs 27 arq.; licença detectada: sem arquivo de licença (modelo: Dual MIT OR Apache-2.0 nos crates (chacha20/LICENSE-MIT, LICENSE-APACHE), mas sem arquivo de licença na raiz do workspace)
- Serve ao zylos: Nada diretamente: o zylos não precisa implementar criptografia de fluxo própria; se algum dia cifrar dados locais, bastaria depender de chacha20poly1305 (mesmo ecossistema RustCrypto) como dependência, não garimpar este código.
- Já no plano: não

✓ Implementa ChaCha20 com múltiplos backends SIMD (AVX2, AVX512, SSE2, NEON, simd128) e detecção de CPU em runtime — `chacha20/src/lib.rs` · `ChaChaCore`
✓ Expõe PRNGs derivados de ChaCha como feature rng — `chacha20/src/lib.rs` · `ChaCha20Rng`
✓ Implementa XChaCha com nonce estendido e HChaCha — `chacha20/src/lib.rs` · `XChaCha20`
✓ Implementa o HC-256 com tabelas P/Q de 1024 palavras e zeroize no drop — `hc-256/src/lib.rs` · `Hc256Core`
✓ Implementa o Rabbit conforme RFC 4503 com setup de chave e IV — `rabbit/src/lib.rs` · `RabbitCore`
✓ Código no_std e com zeroize opcional, integrado às traits do crate cipher — `rabbit/src/lib.rs` · `StreamCipherCore`
✓ Benchmarks de desempenho por ciclos/byte para todos os tamanhos de bloco — `chacha20/benches/mod.rs` · `stream_cipher_bench`
✗ Testes KAT com vetores de teste binários empacotados — `chacha20/tests/kats.rs` · `kats`

### ruvnet/open-claude-code — descartar

- Código: 474 arquivos, 7496 KB; linguagens: mjs 107 arq., sh 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada direto: é JavaScript/Node, não Rust, e o plano já cobre hooks (37.3), subagentes com limites (37.13), roteador modelo forte/barato (34.22, 37.9), cache de prompt (37.7), checkpoints (37.5) e modos de permissão (37.4). Como referência de comportamento, o F37 já usa o Claude Code real como alvo de paridade.
- Já no plano: F37 (37.3-37.9, 37.13, 37.20), 34.22, 25.2

✓ Laço do agente com eventos tipados, modo sem tela (--prompt) e saída json/stream-json — `v2/src/index.mjs` · `createAgentLoop`
✓ Motor de hooks pré/pós-ferramenta e Stop com decisão allow/deny, timeout e veto por exit 2 — `v2/src/hooks/engine.mjs` · `HookEngine`
✓ Subagente com política de capacidade por interseção (nunca concessão nova), limite de profundidade de delegação e teto de turnos — `v2/src/tools/agent.mjs` · `createSubagentPolicy`
✓ Roteador custo-cascata que escolhe o modelo mais barato com sucesso previsto acima de um piso, aprendendo de resultados gravados — `v2/src/optimize/router.mjs` · `MetaHarnessRouter`
✓ Registro de ferramentas MCP conectado por configuração de servidores com registro dinâmico de ferramentas remotas — `v2/src/index.mjs` · `McpClient`
✓ UI de terminal em Ink com barra de status (modelo, tokens, custo, modo de permissão) e comandos com barra — `v2/src/ui/app.mjs` · `startInkApp`
✓ Checkpoint e cache de prompt como gerenciadores de sessão no estado do laço — `v2/src/index.mjs` · `CheckpointManager`
✓ Código antigo arquivado com autenticação contornada e cliente de API direto (prova de que parte do acervo é casca/tutorial) — `archive/open_claude_code/src/cli/app.mjs` · `initialize`

### sboghossian/master-claude-for-legal — descartar

- Código: 35 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório inteiro é documentação e dados: 35 arquivos sem nenhum byte de código em linguagem de programação — `README.md` · `nenhum`
✗ A pasta de skills contém apenas arquivos .md de metodologia jurídica (verificação de citações, triagem de NDA, revisão tabular) — `skills/citation-verifier.md` · `nenhum`
✗ A pasta de referências é tutorial/promocional (anti-padrões, quatro pilares, checklist de configuração) — `references/four-pillars.md` · `nenhum`
✗ Dados são transcrições de webinar em texto/VTT, não código executável — `data/webinar-transcript.vtt` · `nenhum`
✗ Templates são documentos de política e formulários, não implementações — `templates/firm-ai-policy.md` · `nenhum`
✗ O único JSON é um questionário de webinar, sem lógica associada — `data/webinar-questions.json` · `nenhum`

### snarktank/antfarm — descartar

- Código: 143 arquivos, 66 KB; linguagens: ts 31 arq., js 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de confirmação de design: o padrão two-phase de polling (peek barato antes de claim com modelo caro) pode inspirar detalhes do item 34.22 (modelo forte planeja, barato executa), e o watchdog 'medic' com verificações periódicas remete ao F20/34.5. A categoria SEGURANCA_E_AUDITORIA era enganosa: o workflow security-audit é só prompt/AGENTS.md, sem mecânica de auditoria de código.
- Já no plano: F20 (daemon/supervisor), F21 (SOAR com webhooks e playbooks), F31/37.13 (coordenador e subagentes), 34.12 (gatilhos por evento/horário), 34.22 (modelo forte planeja, barato executa), 34.5 (playbook de CI)

✓ CLI Node.js com comandos de workflow (install/run/status/resume/stop), dashboard daemon na porta 3333 e medic watchdog via cron — `src/cli/cli.ts` · `printUsage`
✓ Persistência em SQLite (node:sqlite) com tabelas runs/steps/stories e migrações incrementais por PRAGMA table_info — `src/db.ts` · `migrate`
✓ Execução de workflow cria run e steps numa transação, agenda crons por agente e emite evento run.started — `src/installer/run.ts` · `runWorkflow`
✓ Cada agente recebe um cron que roda prompt de polling two-phase (peek barato, depois claim com modelo de trabalho) contra o gateway openclaw — `src/installer/agent-cron.ts` · `buildPollingPrompt`
✓ Provisionamento de agentes cria diretórios de workspace por workflow/agente e copia skills externas — `src/installer/agent-provision.ts` · `provisionAgents`
✓ Eventos persistidos em JSONL rotativo com webhook fire-and-forget usando Authorization extraído de #auth= na URL — `src/installer/events.ts` · `emitEvent`
✓ Cliente do gateway tenta HTTP /tools/invoke primeiro e faz fallback para CLI openclaw em falha 404/5xx — `src/installer/gateway-api.ts` · `createAgentCronJob`
✓ Workflows empacotados (bug-fix, feature-dev, security-audit) são definições YAML com agentes especializados e arquivos de identidade em Markdown, não lógica de código — `workflows/security-audit/workflow.yml` · `security-audit`

### thehive-project/cortex-analyzers — descartar

- Código: 2051 arquivos, 52 KB; linguagens: py 314 arq., sh 9 arq., ps1 5 arq., c 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: tudo é Python acoplado ao framework cortexutils e a APIs de terceiros pagas/OSINT. No máximo serve como lista de referência de provedores de enriquecimento para a fase F28B (ferramenta HTTP/OpenAPI), mas isso o plano já cobre genericamente.
- Já no plano: 28.8, 28.9 (importar OpenAPI e integrações via HTTP) cobrem integrações externas; nada específico deste repositório

✓ Cada analisador herda de Analyzer do pacote cortexutils e implementa run/summary/artifacts, contrato próprio do Cortex, não um mecanismo genérico — `analyzers/AbuseIPDB/abuseipdb.py` · `AbuseIPDBAnalyzer`
✓ Runner local que executa um analisador via subprocess com shell=True e valida job definition (dataType/data) em JSON — `utils/analyzer-runlocal.py` · `AnalyzerRunlocal`
✓ Fábrica de conectores do sandbox ANY.RUN por sistema operacional (Windows, Linux, Android) e TI Lookup, dependente do SDK anyrun — `analyzers/AnyRun/tools.py` · `get_windows_sandbox_connector`
✓ Cliente de consulta à API v2 do AbuseIPDB para IP e bloco CIDR, com agregação de categorias e freshness; chamadas HTTP diretas com chave de API — `analyzers/AbuseIPDB/abuseipdb.py` · `_check_block`
✓ Analisador de lookup de domínios .onion contra API externa com enriquecimento de tags — `analyzers/AILOnionLookup/OnionLookup.py` · `AILOnionLookup`
✓ Repositório é catálogo de integrações (~2000+ arquivos JSON de definição + scripts), com pouco código central compartilhado além de utils/ — `utils/compile-manalyze.sh` · `compile_manalyze`
✓ Analisador Axur que só faz GET numa API de IOC e reporta o JSON bruto com taxonomias — `analyzers/Axur/axur_analyzer.py` · `AxurAnalyzer`

### tomasf/cadova — descartar

- Código: 720 arquivos, 52 KB; linguagens: swift 407 arq., js 14 arq., sh 5 arq., c 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Biblioteca de geometria 2D/3D com formas e operações CAD (círculos, booleanos, extrusão, loft, offset de malha) — `Sources/Cadova/Abstract Layer/Operations/Offsetting/Mesh Offset/MeshOffset.swift` · `MeshOffset`
✓ Modelagem declarativa de modelos 3D com primitivas e subtração booleana — `Sources/Cadova/Abstract Layer/Operations/Boolean/Difference.swift` · `Difference`
✓ Importação de formatos CAD (STL, 3MF, SVG) — `Sources/Cadova/Abstract Layer/Import/3D/ThreeMFLoader.swift` · `ThreeMFLoader`
✓ Distribuição binária via XCFramework do macOS com checksum gravado no manifesto SwiftPM — `Package.swift` · `binaryChecksum`
✓ Script que empacota a biblioteca em XCFramework universal (arm64+x86_64) escondendo símbolos internos — `Scripts/build-xcframework.sh` · `hide_internal_symbols`
✓ Correção e verificação de interfaces de módulo Swift usando o compilador como oráculo — `Scripts/repair-module-interface.py` · `ambiguous_witness_lines`
✓ Plugin SwiftPM que gera um customizador web (three.js/WASI) para modelos — `Plugins/GenerateCustomizer/Command.swift` · `CustomizerError`
✓ Verificação de release publicado baixando o pacote e rodando um modelo de teste — `Scripts/verify-published-release.sh` · `verify-published-release`

### trailofbits/testing-handbook — descartar

- Código: 318 arquivos, 13 KB; linguagens: rs 26 arq., cc 21 arq., c 9 arq., h 2 arq., sh 2 arq.; licença detectada: LICENSE: Attribution 4.0 International  (modelo: CC BY 4.0 (Attribution 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um site de documentação Hugo, não um projeto de software: a maior parte do conteúdo são páginas Markdown e layouts do tema — `config.toml` · `baseURL`
✓ Os exemplos de fuzzing C/C++ são alvos didáticos triviais (checa 'abc' e chama abort), não mecanismos reutilizáveis — `materials/fuzzing/aflpp/main.cc` · `check_buf`
✓ O exemplo libAFL é um guia de appsec mostrando Launcher/InProcessExecutor/StdFuzzer da biblioteca, não código próprio do handbook — `materials/fuzzing/libafl/appsec_guide/src/lib.rs` · `libafl_main`
✓ Crate de exemplo para demonstrar cobertura (llvm-cov/grcov) com funções de validação sintéticas — `materials/rust/coverage/src/main.rs` · `validate_data_simple`
✓ Utilitário de demonstração que lê arquivos de um diretório e chama LLVMFuzzerTestOneInput, código de tutorial — `materials/fuzzing/rust/run.rs` · `LLVMFuzzerTestOneInput`
✗ Exemplo de harness Rust com cargo-fuzz usando #[derive(Arbitrary)] para ilustrar fuzz targets, não um executor ou sandbox — `materials/fuzzing/rust/cargo-fuzz/fuzz/fuzz_targets/fuzz_arbitrary.rs` · `fuzz_arbitrary`
✗ Páginas de referência sobre CodeQL/Semgrep são documentação de instalação e uso em CI, sem implementação — `content/docs/static-analysis/semgrep/20-ci.md`

### veorq/cryptocoding — descartar

- Código: 1 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore de arquivos contém somente um README.md, sem qualquer código-fonte — `README.md` · `README.md`
✗ O resumo declara 1 arquivo e 0 KB, com nenhuma linguagem em bytes de código — `README.md` · `README.md`
✗ Não há trechos de código centrais: a seção de trechos indica 'nenhum arquivo de código encontrado' — `README.md` · `README.md`
✗ Não há arquivo de licença no repositório — `README.md` · `README.md`
✗ Nenhuma struct, função ou símbolo de código aparece na árvore ou nos trechos — `README.md` · `README.md`

### viktor-silakov/bdd-best-practices — descartar

- Código: 21 arquivos, 9 KB; linguagens: mjs 2 arq., js 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ CLI Node que apenas instala/atualiza/remove arquivos de skill na pasta .claude/skills do projeto — `bin/cli.js` · `install`
✓ Renderer que preenche placeholders de um template HTML com dados de um JSON de relatório — `skills/auditing-bdd-tests/scripts/render-html.mjs` · `replaceAll`
✓ Validação que falha se restarem placeholders não substituídos no HTML gerado — `skills/auditing-bdd-tests/scripts/render-html.mjs` · `leftovers`
✓ Classificação de severidade em critical/warning/info para o relatório — `skills/auditing-bdd-tests/scripts/render-html.mjs` · `severityClass`
✓ Smoke test que executa o renderer com um JSON de exemplo — `skills/auditing-bdd-tests/scripts/smoke-render-html.mjs` · `execFileSync`
✓ Atualizador de índice de skills que insere entrada numa lista em index.md — `bin/cli.js` · `updateIndex`
✗ Conteúdo do skill é quase todo documentação em Markdown (critérios, módulos, referência), não código — `skills/auditing-bdd-tests/SKILL.md` · `SKILL.md`

### yhirose/cpp-httplib — descartar

- Código: 395 arquivos, 1361 KB; linguagens: sh 7 arq., cpp 3 arq., h 3 arq., py 2 arq., cc 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada diretamente: é C++ header-only, e o gateway/cockpit do zylos já usa o stack HTTP Rust (tower-http, SSE) coberto pelas fases F18/F23. O que tem de paralelo (desligamento gracioso no 18.7, fuzzing no 26.2, headers de segurança no 18.6, benchmark no 26.7) já está planejado — no máximo serviria como referência de corpus de fuzzing e de teste A/B estatístico, não como código.
- Já no plano: 18.6, 18.7, 26.2, 26.7

✓ Servidor HTTP com logging em formato NGINX que escapa campos controlados pelo cliente para evitar forja de linhas de log (CRLF/bytes de controle viram \xHH) — `docker/main.cc` · `escape_log`
✓ Servidor com desligamento gracioso por sinal (SIGINT/SIGTERM) chamando stop() no objeto Server — `docker/main.cc` · `signal_handler`
✓ Suporte a proxies confiáveis para derivar o IP real do cliente via set_trusted_proxies — `docker/main.cc` · `ServerConfig`
✓ Benchmark A/B entre duas refs com medianas alternadas e teste de permutação (Mann-Whitney U exato) para separar sinal de ruído — `benchmark/ab.sh` · `exact_p`
✓ Script de release que decide bump de versão (patch vs minor) pelo resultado do abidiff de ABI e exige CI verde — `scripts/release.sh` · `DRY_RUN`
✓ Biblioteca central é um único header de ~1,3 MB com suporte a TLS, SSE, WebSocket e compressão — `httplib.h` · `httplib`
✗ Suite de fuzzing dedicada a decodificador chunked, cliente e servidor, com corpus extenso de casos maliciosos (traversal, boundary em corpo, CRLF faltante) — `test/fuzzing/chunked_decoder_fuzzer.cc` · `chunked_decoder_fuzzer`

### zizmorcore/zizmor-pre-commit — descartar

- Código: 13 arquivos, 3 KB; linguagens: py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (auditoria de dependências já coberta por F13.9/F26.6/F35.11, que usam cargo deny/OSV, não este espelho)

✓ Script Python que consulta o PyPI para listar todas as versões estáveis do pacote zizmor — `mirror.py` · `get_all_versions`
✓ Lê a versão atual do zizmor fixada em pyproject.toml via especificador '=='. — `mirror.py` · `get_current_version`
✓ Rewrita de pyproject.toml e README.md (rev do pre-commit e badge de versão) para cada versão nova. — `mirror.py` · `process_version`
✓ Para cada versão nova, faz git add/commit/tag automaticamente ('Mirror: {version}'). — `mirror.py` · `main`
✗ Arquivo de travas do pre-commit define o hook apontando para o pacote zizmor (configuração, sem lógica própria). — `.pre-commit-hooks.yaml`

### akshayg999/mistralocr — indisponível

repositório inexistente ou privado

### akshayg999/mistralocr---ai-powered-document- — indisponível

repositório inexistente ou privado

### mshahiddigital/local-seo-audit — indisponível

repositório inexistente ou privado

### security/clawsec — indisponível

repositório inexistente ou privado
