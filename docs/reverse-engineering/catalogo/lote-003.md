# Catálogo — lote 003

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 2 · garimpar 24 · descartar 24 · tempo do lote: 7 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [open-multi-agent/open-multi-agent](https://github.com/open-multi-agent/open-multi-agent) | analisar a fundo | Framework TS real e maduro de orquestração multiagente com mecanismos concretos (roteamento, governança, aprovações duráveis, journal verificável) que tangenciam fases do plano, mas é TypeScript, não Rust — vale estudar mecanismos, não copiar código. |
| 2 | [primeintellect-ai/prime-agent](https://github.com/primeintellect-ai/prime-agent) | analisar a fundo | Harness de agente em Rust maduro (loop, daemon com supervisor de workers, CLI, ACP/A2A/RPC, MCP, streaming multi-provedor) com código real e testado que cobre de forma concreta fases de harness do zylos. |
| 3 | [onyx-dot-app/onyx](https://github.com/onyx-dot-app/onyx) | garimpar | Base de busca empresarial/agentes em Python/Go com código real e mecanismos maduros (multi-tenant, gating, hooks, MCP, microvm sandbox), mas quase tudo que interessa já está coberto pelo plano; vale garimpar padrões pontuais, não portar. |
| 4 | [open-jarvis/openjarvis](https://github.com/open-jarvis/openjarvis) | garimpar | Código real e testado, mas quase tudo que interessa (MCP servidor, A2A, ganchos de governança, orquestrador) já está no plano; vale garimpar o suíte de evals e detalhes do laço de ferramentas. |
| 5 | [openinterpreter/open-interpreter](https://github.com/openinterpreter/open-interpreter) | garimpar | Código Rust real de um harness de agente completo (ACP, sandbox, identidade assinada, servidor de conformidade MCP), mas quase tudo já tem item equivalente no plano; vale garimpar peças pontuais como o servidor de conformidade MCP e o dispatch arg0. |
| 6 | [openinterpreter/openinterpreter](https://github.com/openinterpreter/openinterpreter) | garimpar | Apesar do nome, o código é um fork do Codex CLI em Rust com mecanismos reais (servidor ACP, identidade Ed25519, conformidade MCP, grafo de agentes) que servem de referência, mas quase tudo já tem item correspondente no plano do zylos. |
| 7 | [oraios/serena](https://github.com/oraios/serena) | garimpar | Código real e maduro de inteligência via LSP, ferramentas de agente e memórias de projeto, mas o núcleo é GPL-3.0-or-later, servindo ao zylos só como referência de desenho, não de código. |
| 8 | [pinchtab/pinchtab](https://github.com/pinchtab/pinchtab) | garimpar | Projeto Go de controle de navegador para agentes (não é Rust e não é orquestração de agentes em si), mas tem mecanismos concretos e bem testados de segurança de navegação, roteamento por identidade e auditoria de acessibilidade que complementam itens já planejados. |
| 9 | [rizriyz/luvus](https://github.com/rizriyz/luvus) | garimpar | Código Rust real e maduro de missão control TUI para agentes, com descoberta/retomada de sessões nativas de ~30 agentes externos direto dos arquivos deles — mecanismo concreto que o plano cobre só parcialmente (27.8-27.14, 37.21) |
| 10 | [rlaope/oh-my-hermes](https://github.com/rlaope/oh-my-hermes) | garimpar | Código Python real e substancial (CLI + plugin bundle), mas quase todo o mecanismo já é coberto pelo plano; vale garimpar padrões de governança de memória e recibos, não portar código. |
| 11 | [rohitg00/agentmemory](https://github.com/rohitg00/agentmemory) | garimpar | Código TypeScript real e extenso de memória para agentes (grafo de entidades, busca híbrida BM25+vetor com orçamento de tokens, MCP de memória com escopo por agente) que complementa o F22/F34.20, apesar da stack não ser Rust. |
| 12 | [samanhappy/mcphub](https://github.com/samanhappy/mcphub) | garimpar | Gateway MCP maduro em TypeScript com OAuth completo, routing por embeddings, staging de arquivos por token de uso único e suporte a réplicas — mecanismos concretos que parcialmente cobrem F27/F16, mas em linguagem diferente do Rust do zylos. |
| 13 | [samuraigpt/llm-wiki-agent](https://github.com/samuraigpt/llm-wiki-agent) | garimpar | Pipeline real e funcional de wiki/grafo de conhecimento mantido por LLM com validação determinística, mas em Python e fora do escopo central do zylos — vale como referência para F22/F34.20, não para assimilar código. |
| 14 | [sequenzia/agent-alchemy](https://github.com/sequenzia/agent-alchemy) | garimpar | Código real e testado de instalação/descoberta de skills e subagentes para múltiplos harnesses de agentes (claude-code, opencode, cursor, codex) em Python/TS, útil como referência para skills e agentes externos do zylos, mas não cobre mecanismo que o plano já não trate (F27.8-27.14, 37.12). |
| 15 | [shareai-lab/kode](https://github.com/shareai-lab/kode) | garimpar | Clone de Claude Code em TypeScript com código real e extenso; quase tudo já é paridade do F37, mas o ecossistema de skills/plugins (mercado, instalação, hot reload de comandos) vai além do que o plano detalha. |
| 16 | [shaun0927/openchrome](https://github.com/shaun0927/openchrome) | garimpar | Servidor MCP de automação de navegador em TypeScript, código real e maduro (1439 arq.), mas lingua/stack diferente do Rust do zylos; vale como referência de mecanismos, não como dependência |
| 17 | [shepherd-agents/shepherd](https://github.com/shepherd-agents/shepherd) | garimpar | Código Python real e sólido (VCS canônico com refs CAS, ledger de runs, traços duráveis com revisões), mas é outro ecossistema e quase tudo que interessa ao zylos já está nas fases F14/F23/F37. |
| 18 | [skzl-ai/tscg](https://github.com/skzl-ai/tscg) | garimpar | Código TypeScript real e testado de compressão determinística de esquemas de ferramentas e de um proxy MCP transparente, útil para eficiência de tokens, mas não cobre mecanismo que o plano já trate nos itens de token e índice de ferramentas. |
| 19 | [snyk/agent-scan](https://github.com/snyk/agent-scan) | garimpar | Scanner funcional em Python de configurações MCP, skills e hooks de agentes (Claude Code, Cursor, Codex, Copilot), mas acoplado à nuvem do Snyk (push keys, api.snyk.io), então vale só garimpar padrões, não integrar o código. |
| 20 | [steipete/agent-scripts](https://github.com/steipete/agent-scripts) | garimpar | Coleção de skills/scripts em shell e TypeScript (não Rust) com mecânica real e testada, mas repleta de automações pessoais de macOS sem valor para o zylos; só a estrutura de skills e alguns utilitários valem garimpo. |
| 21 | [the-open-agent/openagent](https://github.com/the-open-agent/openagent) | garimpar | Monolito Go (fork estilo Casdoor) com stack diferente do zylos, mas tem mecanismos concretos e maduros de MCP client/governança de segredos e migração importável de ideias, não de código. |
| 22 | [ultracontext/ultracontext](https://github.com/ultracontext/ultracontext) | garimpar | Código real e testado, mas pouco alinhado: a joia é o pacote de parsers de sessões de agentes (Claude/Codex/Cursor/Gemini JSONL) e a portabilidade entre agentes, útil para os itens de sessões portáteis e memória em camadas; o resto é um serviço SaaS de contexto que o plano não precisa. |
| 23 | [virgiliojr94/book-to-skill](https://github.com/virgiliojr94/book-to-skill) | garimpar | Código Python real e bem testado que converte livros/PDF/EPUB/DOCX em skills com sanitização de injeção por Unicode invisível — mecanismos pontuais úteis para ingestão de documentos e segurança, mas em Python, não Rust, e com sobreposição parcial com o plano |
| 24 | [wecoai/aideml](https://github.com/wecoai/aideml) | garimpar | Código real e funcional (árvore de soluções com journal, política de busca draft/debug/improve e REPL Python isolado em processo com timeout), mas em Python e centrado em ciência de dados; vale extrair mecanismos, não adotar. |
| 25 | [yc-software/qm](https://github.com/yc-software/qm) | garimpar | Código TypeScript muito maduro de orquestração multiagente com governança/aprovação/tenant, mas em TS/Node (o zylos é Rust) e o plano já cobre quase tudo; valer ler padrões de implementação, não portar código. |
| 26 | [yifanfeng97/hyper-extract](https://github.com/yifanfeng97/hyper-extract) | garimpar | Biblioteca Python real (552 arquivos) de extração estruturada/RAG de documentos com grafo de conhecimento, não é de agentes/orquestração; o mecanismo de rollback por documento-fonte com livro de fontes é concreto e o plano F22 não cobre isso. |
| 27 | [openpipe/art](https://github.com/openpipe/art) | descartar | Código real e robusto, mas é um treinador RL/SFT em Python com Megatron/vLLM em GPU — mecanismo que o plano do zylos (Rust, agentes em execução) não cobre nem necessita. |
| 28 | [opensandbox-group/opensandbox](https://github.com/opensandbox-group/opensandbox) | descartar | Código real e robusto, mas é infraestrutura de sandboxes em Kubernetes/Linux (Go, firecracker, nftables, mitmproxy) alheia ao zylos, que é Rust desktop-first no Windows, e o plano já cobre egress e execução sem Docker (F17, 14.3, 32.5). |
| 29 | [oritera/cairn](https://github.com/oritera/cairn) | descartar | Código Python real e bem testado, mas é um dispatcher de agentes CLI externos (Claude Code/Codex) com grafo de fatos — mecanismo de orquestração que o zylos já cobre (F27B, F31, F37.13/37.15) e em Python, não Rust; AGPL é incompatível. |
| 30 | [pewdiepie-archdaemon/odysseus](https://github.com/pewdiepie-archdaemon/odysseus) | descartar | Chat/notas/auto-hospedagem em Python/FastAPI (Odysseus), não um agente Rust de orquestração; nada do código central do agente aparece nos trechos e o que é mostrado (memória JSON com Jaccard, busca web com fallback de provedores) já é coberto de forma muito superior pelo plano. |
| 31 | [picrew/awesome-agent-harness](https://github.com/picrew/awesome-agent-harness) | descartar | É apenas uma lista curada de links (awesome-list) com scripts Python de manutenção do próprio catálogo; não há código de harness/agentes para aproveitar no zylos. |
| 32 | [pnnl/autolabs](https://github.com/pnnl/autolabs) | descartar | App Streamlit em Python para um domínio específico (protocolos de química/automação de frascos), LangGraph + prompts de correção pontuais, sem mecanismo geral reaproveitável para um projeto Rust de agentes. |
| 33 | [prasenjeet-symon/ogcode](https://github.com/prasenjeet-symon/ogcode) | descartar | CLI de código em Go/Python/TSX, sem Rust e com todos os mecanismos relevantes (agentes, MCP, memória, skills, coordenação) já cobertos pelo plano; só colegas ideológicos do Claude Code, não código reaproveitável. |
| 34 | [prompt-security/clawsec](https://github.com/prompt-security/clawsec) | descartar | É um catálogo/site React de advisories e skills para o ecossistema ClawHub (JS/TS, sem Rust), com mecanismos de assinatura/integridade que o plano já cobre. |
| 35 | [q3ok/coordinated-agent-team](https://github.com/q3ok/coordinated-agent-team) | descartar | O repositório é só demos pequenas (cartão de saudação, plotador de funções, pomodoro) e arquivos .md de instruções de agentes; não há código de orquestração/coordenador reaproveitável. |
| 36 | [repello-ai/agent-wiz](https://github.com/repello-ai/agent-wiz) | descartar | Ferramenta Python de análise estática/visualização de grafos de frameworks de agentes terceiros (AutoGen, CrewAI etc.) com 'threat modeling' via prompt GPT-4o — sem mecanismo reaproveitável em Rust para o zylos. |
| 37 | [repowise-dev/repowise](https://github.com/repowise-dev/repowise) | descartar | Plataforma de inteligência/análise de código em Python/TypeScript (dashboard, grafo de dependências, dead code, PR bot), sem relação com agentes de IA em Rust do zylos |
| 38 | [revfactory/harness](https://github.com/revfactory/harness) | descartar | Não há código real: 29 arquivos, zero bytes de código, apenas Markdown (skills/prompts para Claude Code), GIFs e documentação; nada executável para o zylos em Rust. |
| 39 | [robonuggets/gauntlet-loop](https://github.com/robonuggets/gauntlet-loop) | descartar | Não há código algum: só um SKILL.md, README, LICENSE e banner, sem bytes de código, nada executável ou reaproveitável. |
| 40 | [sahir619/fable-method](https://github.com/sahir619/fable-method) | descartar | É um pacote de skills em Markdown para Claude Code/Codex com fixtures de eval em Python/JS; não há motor, biblioteca ou mecanismo executável reaproveitável para o zylos. |
| 41 | [semantica-agi/semantica](https://github.com/semantica-agi/semantica) | descartar | Framework Python de grafo de conhecimento/ontologia (FastAPI + React), sem Rust e sem mecanismo reaproveitável que o plano do zylos não cubra (RAG, memória de agente e servidor MCP já são fases próprias). |
| 42 | [sentrux/sentrux](https://github.com/sentrux/sentrux) | descartar | É um analisador/visualizador de qualidade de código (treemap, métricas, TUI egui) com servidor MCP embutido, mas nada disso cobre agentes de IA, orquestração ou qualquer mecanismo que o zylos ainda não tenha planejado; a categoria antiga (agentes/orquestração) não corresponde ao que o código faz. |
| 43 | [shadcn/improve](https://github.com/shadcn/improve) | descartar | Não há código real: só Markdown de skill/documentação e metadados de plugin Claude, zero bytes de código; e os itens de método (laço de melhoria, skills) já são cobertos pelo F37 (37.3, 37.12) e 34.18 do plano. |
| 44 | [stackblitz-labs/bolt.diy](https://github.com/stackblitz-labs/bolt.diy) | descartar | É um IDE web TypeScript (React Router + WebContainer) de chat-para-código; nada do código é reaproveitável em Rust no zylos, que já cobre cockpit, MCP e execução nas fases próprias. |
| 45 | [sudokar/openspec-plus](https://github.com/sudokar/openspec-plus) | descartar | Sem nenhum código real: 19 arquivos, todos Markdown/config (skills em SKILL.md e prompts), zero bytes de código em qualquer linguagem. |
| 46 | [uditakhourii/adhd](https://github.com/uditakhourii/adhd) | descartar | Código real e correto, mas é um embrulho fino de prompts em TypeScript sobre o Claude Agent SDK para brainstorming tree-of-thought; nada de engenharia de infraestrutura que o plano do zylos não já cubra melhor. |
| 47 | [volcengine/openviking](https://github.com/volcengine/openviking) | descartar | É um banco de contexto/memória para agentes (não orquestrador), com núcleo em Python e cliente Rust; licença AGPL é incompatível com o zylos e o que valia (RAG, memória, CLI) já está coberto pelo plano (F22, F27). |
| 48 | [voltagent/awesome-design-md](https://github.com/voltagent/awesome-design-md) | descartar | Repositório sem nenhum código executável: é apenas uma coleção de documentos de design (Markdown) de produtos de terceiros, sem mecanismo reaproveitável em Rust. |
| 49 | [walkinglabs/awesome-harness-engineering](https://github.com/walkinglabs/awesome-harness-engineering) | descartar | Sem nenhum código real: só documentação, template de PR e workflow de checagem de links; nada reaproveitável para o zylos. |
| 50 | [winfunc/opcode](https://github.com/winfunc/opcode) | descartar | GUI desktop (Tauri+React) que embrulha o binário `claude` do Claude Code; mecanismos pouco reaproveitáveis para o zylos em Rust/Leptos e já cobertos pelo plano. |

## Detalhe por repositório

### open-multi-agent/open-multi-agent — analisar a fundo

- Código: 688 arquivos, 101 KB; linguagens: ts 196 arq., mjs 12 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de mecanismos para o F14 (governança no laço), F15 (aprovação durável com hash e expiração), F31/F37 (release bot multiagente e guardrails de conteúdo não confiável) e os scorers/evals para o noturno (22.6, 31.9). Como é TypeScript, o valor é desenho e semântica de API, não código direto; o journal com hash canônico também informa 35.1 (recibos de execução).
- Já no plano: 14.1-14.7, 15.1-15.9, 27.15-27.26, 34.2, 35.1, 37.1-37.4 cobrem as ideias correspondentes; o que falta cobrir detalhadamente é o pipeline de release por papéis adversariais (auditor/planejador/revisor separados) e o kit de scorers prontos de eval

✓ Orquestrador expõe roteador determinístico, profiler de tarefa LLM e roteamento híbrido versionado — `packages/core/src/index.ts` · `DeterministicRouter`
✓ Camada de governança avaliada no laço com flags deoverride e revisão pulada por orçamento — `packages/core/src/index.ts` · `evaluateGovernance`
✓ Ledger de aprovações duráveis com hashing e decisão registrada, como o zylos-approval — `packages/core/src/approval/durable.ts` · `DurableApprovalLedger`
✓ Run journal em JSONL com hash canônico de conteúdo e função de verificação de run — `packages/core/src/journal/jsonl-journal.ts` · `JsonlRunJournal`
✓ Backend de agente externo via ACP (CLI de código como backend do agente), igual ao item 27.15/27.26 — `packages/core/src/agent/acp-backend.ts` · `createAcpBackend`
✓ Política de egress normalizada e imposta no transporte do provedor, paralelo ao zylos-egress — `packages/core/src/agent/agent.ts` · `normalizeEgressPolicy`
✓ Pipeline de release autônoma por agentes (analista, auditor, planejador, revisor) com guardrails de conteúdo não confiável — espelho do 37.1/37.2 — `packages/release-bot/src/orchestrator.ts` · `generateReleaseDecision`
✓ Kit de avaliação com scorers prontos (custo, trabalho duplicado, sem progresso, utilização de dependência) e portão de CI — `packages/core/src/eval/index.ts` · `evaluateGate`
✓ Armazenamento de memória compartilhada com redação de dados sensíveis — `packages/core/src/memory/redacting-store.ts` · `RedactingStore`
✓ Store de execuções com lease de run e transições de estado validadas, como o lease do task-durability — `packages/core/src/run/index.ts` · `RunLedger`

### primeintellect-ai/prime-agent — analisar a fundo

- Código: 1704 arquivos, 115 KB; linguagens: rs 1035 arq., py 122 arq., ps1 3 arq., rb 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência direta para o F36 (harness2) e para itens do F37: modos de permissão, compaction/refinement em fronteira ociosa, subagentes e goals com condição de término verificada. O supervisor de daemon com worker por sessão, passivação ociosa e protocolo de wire ilumina o F20/F34.13; a camada pa-ai (classificação de falha de stream, parse com reparo, cache pricing) alimenta o gateway do F28 e o item 37.7.
- Já no plano: parcial: F36 (harness2), 37.1-37.22 (modos de permissão, checkpoints, /contexto e /compactar, subagentes, ACP/MCP), 34.13 e 34.19; não cobre o mecanismo de worker-por-sessão com passivação nem o refinement com aplicação em fronteira ociosa

✓ Loop de agente com fila de steering/follow-up, ganchos antes/depois de ferramenta, abort signal e guard que encerra o run em todos os caminhos de saída — `crates/pa-agent/src/agent.rs` · `RunEndGuard`
✓ Contrato de engine de turno do daemon: run_prompt, run_side_question, run_compaction, abort_in_flight_turn e rearmamento de contexto a partir de branch durável — `crates/pa-daemon/src/engine.rs` · `SessionEngine`
✓ Supervisor de daemon que cria um worker por sessão ativa, com restart em backoff, protocolo de wire, leases e passivação por ociosidade — `crates/pa-daemon/src/lib.rs` · `supervisor`
✓ Gateway de provedores multi-nuvem (Anthropic, OpenAI/Responses, Bedrock, Google, Mistral) com classificação de falha de stream, reparo de JSON parcial e OAuth PKCE — `crates/pa-ai/src/lib.rs` · `classify_stream_failure`
✓ CLI com modos RPC, daemon, ACP e A2A, expansão de @file, export de sessão e fluxo coordenado de atualização com restart do daemon — `crates/pa-cli/src/lib.rs` · `main_with_runtime`
✓ Camada de sessão com ferramentas, skills, prompts, compaction, refinement, kernel IPython persistente (RLM) e subagentes — `crates/pa-core/src/lib.rs` · `SessionEngine`
✓ Porta de definição de ferramenta com hooks de atualização, execução abortável e contrato público reutilizado pelo daemon — `crates/pa-core/src/lib.rs` · `ToolDefinition`

### onyx-dot-app/onyx — garimpar

- Código: 11821 arquivos, 54 KB; linguagens: py 2691 arq., tsx 1630 arq., ts 772 arq., go 561 arq., sh 52 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões de governance que o zylos pode imitar: middleware de exigência de auth em toda rota (F14/F16), gating declarativo por tier/licença (F16.7), e o portão de desligamento antecipado de subserviços pesados (F20/F18). Também serve de referência de funcionalidade para a fase F25 (concorrente direto: search federado, permission-sync de conectores, projetos e skills).
- Já no plano: MCP (F27.1-27.6), projetos/coordenador (F31), skills (37.12), execução de código/sandbox (F17), multi-tenant (F16), gateway (F18.5), RAG/memória (F22), hooks do laço do agente (37.3), CLI (27.2)

✓ Aplicação FastAPI que monta dezenas de routers (MCP, microvm sandbox, projects, scheduled_tasks, skill marketplace) e um middleware que exige autenticação em toda rota não marcada como pública — `backend/onyx/main.py` · `check_router_auth`
✓ Camada EE adiciona middlewares de gating por tier e por licença sobre a app MIT, ordenados para rodar depois que o tenant é resolvido no contextvar — `backend/ee/onyx/main.py` · `tier_gate_middleware`
✓ Padrão de dual-edition: resolução de implementação por versão (MIT vs EE) via função que busca implementação alternativa ou retorna noop — `backend/onyx/main.py` · `fetch_versioned_implementation`
✓ Model server separado com lifespan que detecta GPU, migra cache do HuggingFace fora do event loop e limita threads do torch pela cota de CPU do cgroup — `backend/model_server/main.py` · `get_cgroup_cpu_limit`
✓ Servidor de modelo tem portão de desligamento antes dos imports pesados de ML e sai com código diferente de zero para o reinício do container funcionar — `backend/model_server/__main__.py` · `DISABLE_MODEL_SERVER`
✓ CLI em Go com códigos de saída tipados como erro dedicado — `cli/main.go` · `ExitError`
✓ Servidor MCP e ferramentas customizadas expostos como router de API dedicado, além de feature map documentando componentes como agent-runtime, code-execution e multi-tenancy — `backend/onyx/main.py` · `mcp_router`
✓ Widget de chat como web component registrado em customElements — `widget/src/index.ts` · `OnyxChatWidget`

### open-jarvis/openjarvis — garimpar

- Código: 2238 arquivos, 132 KB; linguagens: py 683 arq., rs 127 arq., tsx 53 arq., ts 29 arq., sh 15 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência de implementação para o F27 (A2A servidor com autenticação bearer e cartão de agente; MCP com anotações de leitura/destrutivo) e para os ganchos de governança fail-closed do F14/37.3. O suíte de evals (evals/cli.py) é um modelo para os benchmarks do 26.7 e do noturno do 31.9. Detalhes como guarda de laço e masking do protocolo textual são refinamentos aproveitáveis no laço do agente.
- Já no plano: F27 (27.17-27.19 A2A servidor/cliente e ponte AG-UI; 27.1-27.6 MCP), F14/37.3 (ganchos do laço do agente), F20 (daemon), 25.2/26.7 (benchmarks), F22.6 (conjunto de avaliação)

✓ Servidor A2A completo sobre JSON-RPC 2.0 com cartão de agente em /.well-known/agent.json, bearer token comparado em tempo constante e ciclo tasks/send\|get\|cancel — `src/openjarvis/a2a/server.py` · `A2AServer`
✓ Agente orquestrador com dois modos de laço (function_calling e protocolo textual THOUGHT/TOOL/INPUT/FINAL_ANSWER), guarda de laço contra chamadas repetidas e teto de turnos — `src/openjarvis/agents/orchestrator.py` · `OrchestratorAgent`
✓ Gancho de governança before_tool_call fail-closed: retorno não-booleano, argumentos inválidos ou exceção negam a execução da ferramenta em vez de permitir — `src/openjarvis/agents/orchestrator.py` · `_check_tool_allowed`
✓ Servidor MCP que expõe ferramentas registradas via JSON-RPC com anotações de dica (readOnlyHint/destructiveHint) do spec 2025-11-25 e descoberta automática de ferramentas — `src/openjarvis/mcp/server.py` · `MCPServer`
✓ Injeção de segurança em runtime que reconfigura agente e executor já criados (política de capacidade, rate limiter, agent_id de fronteira) sem reconstruí-los — `src/openjarvis/security/runtime.py` · `wire_agent_security`
✓ Framework de avaliação com mais de 40 benchmarks registrados (GPQA, SWE-bench, TerminalBench, GAIA, TauBench etc.) e backends de primeira parte e de frameworks externos via endpoint OpenAI-compatível — `src/openjarvis/evals/cli.py` · `BENCHMARKS`
✓ Daemon compõe canais, sessões, agentes e agendador com chave de sessão por plataforma/tipo/chat/thread — `src/openjarvis/daemon/gateway.py` · `GatewayDaemon`
✓ Fábrica FastAPI que serve API OpenAI-compatível, recusa origem '*' com credenciais e deriva políticas de segurança ausentes da configuração — `src/openjarvis/server/app.py` · `create_app`

### openinterpreter/open-interpreter — garimpar

- Código: 8741 arquivos, 165 KB; linguagens: rs 4084 arq., ts 781 arq., py 115 arq., sh 33 arq., ps1 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria principalmente o servidor de conformidade MCP como base de testes para o F27A/37.16 e a ideia de dispatch arg0 (um binário com vários comandos via argv0) para a CLI. O padrão de asserção Ed25519 por tarefa reforça o 35.4 com detalhe de anti-replay por timestamp/tarefa. O resto (ACP, sandbox, skills, coordenação) o plano já cobre com caminhos próprios.
- Já no plano: 27.15-27.28 (ACP), 37.16/27A (MCP), F30 (code mode), F17/32.5 (sandbox nativo), 35.4 (assinatura Ed25519), 37.12/.codex skills, 37.13 (subagentes), F20 (daemon); cobre quase tudo — só conformidade MCP e arg0 não têm item explícito

✓ Implementa um agente ACP completo em Rust sobre stdio, com sessões, modos read-only/workspace-write/full-access e permissões mapeadas para política de aprovação — `codex-rs/acp-server/src/lib.rs` · `AppServerAcpAgent`
✓ Asserção de identidade de agente assinada com Ed25519 (chave PKCS8, envelope runtime_id+task_id+timestamp) e verificação de JWT via JWKS — `codex-rs/agent-identity/src/lib.rs` · `authorization_header_for_agent_task`
✓ Servidor MCP de teste em Python com perfis de fixture (paginação, elicitação, limites de catálogo, flood de comentários SSE) para conformidade de protocolo — `scripts/mcp_conformance/server.py` · `ProtocolServer`
✓ Store neutra de armazenamento para topologia pai/filho de agentes derivados de thread, com tipos de aresta tipados — `codex-rs/agent-graph-store/src/lib.rs` · `AgentGraphStore`
✓ Guard de teste que configura dispatch por argv0 (aliases de binário) e CODEX_HOME temporário para binaries multi-comando — `codex-rs/test-binary-support/lib.rs` · `configure_test_binary_dispatch`
✓ Empacotamento canônico de release com variantes por plataforma, incluindo bins dedicados de sandbox do Windows e host de code-mode — `scripts/codex_package/cli.py` · `build_source_binaries`
✓ Papel de agente (role) carregado de arquivos com descoberta e parsing dedicados — `codex-rs/agent-roles/src/lib.rs` · `load_agent_roles`
✗ Testes de compatibilidade de servidor de execução rodando binários de Windows sob wine no CI — `bazel/rules/testing/wine/src/lib.rs` · `wine_runtime`

### openinterpreter/openinterpreter — garimpar

- Código: 8741 arquivos, 165 KB; linguagens: rs 4084 arq., ts 781 arq., py 115 arq., sh 33 arq., ps1 10 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: A implementação de referência do agente ACP (mapeamento modo de sessão → sandbox/aprovação) pode calibrar os itens 27.15–27.28, e o servidor de conformidade MCP serve como modelo para os testes do item 27.28. A topologia pai/filho do agent-graph-store e as skills tipo babá-de-PR ilustram os itens 34.3/37.1. O resto (empacotamento, identidade Ed25519 amarrada ao backend deles) é específico do ecossistema deles.
- Já no plano: 27.15–27.28 e 27A (ACP e MCP), 27.10 (Codex CLI), 35.4 (Ed25519 de plugins/piso), 34.3 (coordenação no mesmo repositório), 34.19 (protocolo de sessão), 37.1 (cuidar dos próprios PRs), F30 (code mode)

✓ Implementa um agente ACP completo sobre stdio, com modos de sessão (read-only, workspace-write, full-access) que mapeiam para políticas de sandbox e de aprovação — `codex-rs/acp-server/src/lib.rs` · `AppServerAcpAgent`
✓ Identidade de agente com chaves Ed25519 derivadas, assinatura de asserção de tarefa e verificação de JWT via JWKS — `codex-rs/agent-identity/src/lib.rs` · `authorization_header_for_agent_task`
✓ Servidor de teste de conformidade MCP (versões 2025-06-18 até 2026-07-28) com perfis de fixture para casos-limite (cursores repetidos, flood de comentários SSE, catálogo no limite) — `scripts/mcp_conformance/server.py` · `ProtocolServer`
✓ Store agnóstica de topologia pai/filho para agentes spawned por thread, com status de aresta tipado — `codex-rs/agent-graph-store/src/lib.rs` · `AgentGraphStore`
✓ Papel de agente declarado em arquivo, com descoberta e carregador próprios — `codex-rs/agent-roles/src/lib.rs` · `load_agent_roles`
✓ Skills de agente codificadas como diretórios com SKILL.md, agentes yaml e scripts testados (ex.: babá de PR que observa o CI do GitHub) — `.codex/skills/babysit-pr/SKILL.md` · `gh_pr_watch.py`
✓ Despacho multi-binário por argv0 com guardas de ambiente para testes (aliases de binário num único executável) — `codex-rs/test-binary-support/lib.rs` · `arg0_dispatch`
✓ Empacotador de release canônico que monta variantes por alvo com binários opcionais (host de code-mode, sandbox do Windows, bwrap, zsh, ripgrep) — `scripts/codex_package/cli.py` · `build_source_binaries`

### oraios/serena — garimpar

- Código: 1217 arquivos, 193 KB; linguagens: py 211 arq., sh 1 arq., js 1 arq., cjs 1 arq.; licença detectada: MIT (modelo: Mista: arquivos centrais com SPDX GPL-3.0-or-later (src/serena, src/interprompt), handler LSP com MIT herdado, e pasta LICENSES com GPL-3.0-or-later.txt e MIT.txt; árvore declara MIT no resumo, mas o código contradiz)
- Serve ao zylos: Serve como referência de desenho para o item 37.18 (inteligência de código via LSP): o padrão de um cliente JSON-RPC robusto para language servers (quirks por servidor, métodos sem params) e a gestão de ferramentas por inclusão/marcadores (ToolSet/ToolInclusionDefinition) iluminam o perfil de ferramenta do F14.2. A coleção de prompts multilíngue com fallback por idioma é um modelo para a i18n do cockpit (23.8). Nada pode ser copiado: licença GPL-3.0 no núcleo.
- Já no plano: 37.18 (LSP), 27A/27.1 (servidor MCP), F22 e 34.20 (memória), 14.2 (perfil de ferramenta), 23.8 (i18n)

✓ Classe que representa o conjunto de ferramentas expostas pelo agente, com inclusão/exclusão de ferramentas por definição (incluindo marcadores de classe ToolMarker) e exclusão de ferramentas de edição para modos somente leitura — `src/serena/agent.py` · `ToolSet`
✓ Cliente JSON-RPC 2.0 sobre stdio para falar com language servers, com cabeçalho Content-Length e casos especiais de métodos sem params (shutdown/exit para HLS e rust-analyzer) — `src/solidlsp/lsp_protocol_handler/server.py` · `make_request`
✓ Descoberta da raiz do projeto subindo pela árvore de diretórios, priorizando .serena/project.yml sobre .git e respeitando worktrees aninhadas — `src/serena/cli.py` · `find_project_root`
✓ Coleção de prompts multilíngue carregada de diretórios YAML, com fallback por idioma (ANY/EXCEPTION/USE_DEFAULT_LANG) e validação de consistência de parâmetros entre idiomas — `src/interprompt/multilang_prompt.py` · `MultiLangPromptCollection`
✓ Renderização de templates de prompt com Jinja2 em ambiente sandboxed (SandboxedEnvironment), com extração automática dos parâmetros declarados — `src/interprompt/jinja_template.py` · `JinjaTemplate`
✓ Gerador automático de módulo de fábrica de prompts a partir do diretório de templates, criando um método por prompt com parâmetros tipados como Any — `src/interprompt/prompt_factory.py` · `autogenerate_prompt_factory_module`
✓ Camada de ferramentas do agente organizada em registros com ativação de projeto, ferramenta de instruções iniciais, onboarding e ferramenta REPL própria — `src/serena/agent.py` · `AvailableTools`
✓ Métricas de uso do agente com estimador de contagem de tokens registrável e estatísticas de chamadas de ferramenta — `src/serena/agent.py` · `RegisteredTokenCountEstimator`

### pinchtab/pinchtab — garimpar

- Código: 2459 arquivos, 69 KB; linguagens: go 669 arq., tsx 80 arq., ts 60 arq., sh 52 arq., js 6 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de implementação para três frentes: (1) o rastreador/navegador do agente com guarda SSRF por salto e roteamento HTTP→navegador por conteúdo raso (apoia 34.6 e 34.24); (2) o padrão de orchestrator de instâncias com token interno por instância e manutenção de bindings (útil ao F20 e 32.10); (3) auditoria de acessibilidade com score por página como complemento do 34.24. O heapsnap é específico de Go/V8 e não se aplica.
- Já no plano: parcialmente: MCP servidor (27A), daemon/supervisor (F20), painel de atividade (F23.9), navegador e árvore de acessibilidade (34.24), filtro SSRF aparece em 26.4; o mecanismo de guard por salto de redirecionamento e roteamento HTTP→navegador por conteúdo raso não está coberto explicitamente

✓ Gateway HTTP de navegador com servidor MCP embutido em stdio, registrando cada ferramenta com handler correspondente ou panic se faltar — `internal/mcp/server.go` · `NewServer`
✓ Guarda de crawl que aplica verificação de URL por salto de redirecionamento, bloqueio de IPs privados e teto de redirecionamentos sobre o crawler HTTP — `internal/scrape/run.go` · `CrawlGuard`
✓ Roteamento de página para renderização em navegador real quando a extração HTTP falha, é bloqueada (401/403/429/503) ou tem conteúdo raso (<500 chars) — `internal/scrape/run.go` · `NeedsBrowser`
✓ Orquestrador de instâncias de navegador com tokens internos aleatórios (32 bytes hex) para autorizar saltos confiáveis entre processo pai e instâncias filhas — `internal/orchestrator/orchestrator.go` · `generateInternalToken`
✓ Manutenção periódica que poda bindings de agente por TTL ocioso e invalida cache de abas de instâncias paradas, evitando abas fantasmas — `internal/orchestrator/orchestrator.go` · `runMaintenanceOnce`
✓ Auditoria multi-página com concorrência limitada que calcula score de acessibilidade e classifica saúde da página (erro, HTTP 4xx/5xx, exceções JS, ok) — `internal/audit/run.go` · `PageStatus`
✓ Análise de heap snapshot em grafo com cálculo de tamanho retido por classe via dominadores (algoritmo de Lengauer-Tarjan iterativo) — `internal/heapsnap/graph.go` · `dominators`
✓ Handlers de snapshot e comparação de memória por aba com limite de bytes configurável, códigos de erro tipados e limpeza do arquivo se descartado — `internal/handlers/memory.go` · `HandleMemorySnapshot`

### rizriyz/luvus — garimpar

- Código: 975 arquivos, 1488 KB; linguagens: rs 272 arq., ts 39 arq., mjs 16 arq., sh 9 arq., ps1 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de descoberta e retomada/fork de sessões nativas de agentes externos direto dos stores on-disk deles (src/agent.rs + registry) enriqueceria os itens 27.8-27.14 e 37.21 do zylos, que hoje dependem de hooks ou de iniciar sessão nova. Também vale olhar o filtro de flags de lançamento e a deduplicação idempotente do agendador (automation) para 32.7/34.10. O restante (TUI ratatui, barra de widgets, módulos) não serve ao cockpit Leptos.
- Já no plano: 27.8-27.14, 37.13, 37.21, 32.10, 34.10 (parciais — o discovery on-disk de sessões de agentes externos não está coberto)

✓ Descobre e retoma sessões nativas de agentes (Claude, Copilot, Codex etc.) lendo o armazenamento on-disk do agente, chaveado pelo cwd do painel, sem hooks — `src/agent.rs` · `SessionInfo`
✓ Filtra flags de seleção de sessão do argv capturado antes de injetar --resume <id> na restauração de painel — `src/agent.rs` · `filter_launch_flags`
✓ Faz fork nativo de sessão de agente com regra de identidade vínculo-antes-de-adivinhar (Codex exige binding exato) — `src/agent.rs` · `fork_session_id`
✓ CLI cliente/servidor com mais de 30 famílias de comando (pane, agent, lease, task, automation, module, uhp) falando JSON pelo socket de sessão — `src/cli.rs` · `is_cli`
✓ Agendamento durável de execuções de agente com chaves de ocorrência UTC, deduplicação por chave de idempotência e histórico de runs persistido em JSON — `src/automation/mod.rs` · `AutomationState`
✓ Contrato de protocolo UHP 1.0 independente de transporte, com descoberta, bundle de esquemas e validação — `src/api/mod.rs` · `capabilities`
✓ Sistema de widgets de barra de status com validação estrita, cotas por módulo e rate limit de push — `src/bar/mod.rs` · `BarSegment`
✓ Lease de caminhos de arquivo para tarefas ativas e coordenação de múltiplos agentes via ORCH — `src/cli.rs` · `is_cli`

### rlaope/oh-my-hermes — garimpar

- Código: 6404 arquivos, 1030 KB; linguagens: py 1549 arq., ts 238 arq., tsx 162 arq., rs 55 arq., js 26 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões para o F22/F34.20: fila de revisão de memória com guarda de revisão (stale review), classes de fonte com precedência e redação antes de servir. O orçamento de contexto com fingerprint/degradação (35.8) e os recibos de efeito externo/aprovação com TTL (35.1, 35.3) são padrões válidos, mas o plano já desenha equivalents; só as ideias de contrato valem, não o código Python.
- Já no plano: 35.1, 35.3, 35.8, F22, 34.20, F15, 37.13 (skills), 27A (MCP)

✓ CLI enorme com dezenas de subcomandos de control-plane (memory, runtime, coding, mcp, loop, goal) que imprimem JSON compacto para agentes supervisores — `src/commands/main.py` · `build_parser`
✓ Governança de memória de projeto com candidatas, fila de revisão e recusa de decisão sem revisão (exige candidate_revision, detecta stale review) — `src/commands/memory.py` · `_missing_review_revision`
✓ Recibos de efeitos externos e recibos de aprovação com TTL, loja validada e limite de mint por operador (nada minta recibo de input humano) — `src/commands/runtime.py` · `compact_external_effect_receipt`
✓ Orçamento de contexto por execução: fingerprint de payload, degradação quando esgotado, registro de emissão para evitar repetição — `src/commands/runtime.py` · `run_context_budget`
✓ Cliente de gateway filho sobre stdio JSON-RPC com wake_fd, tail de stderr limitado, detecção de drift de contrato e cancelamento de chamada bloqueante — `src/tui/gateway.py` · `GatewayClient`
✓ Recall de memória com RRF, escopo/allowlist, tiers de atenção, TTL/expiração e redação de texto sensível antes de servir — `src/workflows/memory.py` · `select_memory_recall`
✓ ~200 skills como SKILL.md + referências em .claude/agent-skills (métodos de revisão, triagem, releases), não código de runtime — `.claude/agent-skills/omh-code-review/SKILL.md` · `review-dispatch.md`
✓ Módulo MCP com serve, manifest e sessões de host observadas como evidência — `src/commands/main.py` · `cmd_mcp_serve`

### rohitg00/agentmemory — garimpar

- Código: 1187 arquivos, 298 KB; linguagens: ts 321 arq., mjs 56 arq., tsx 43 arq., sh 3 arq., py 1 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O grafo de entidades com índice top-N incremental, o recall por camadas com orçamento de tokens e o MCP de memória com escopo por agente/tenant dão design concreto para estender o F22 e o item 34.20 (memória em camadas) e reforçam 35.6 (barreira entre projetos). O viewer com allowlist de Host e o spool offline de captura servem de referência para o cockpit/gateway (F18/F23).
- Já no plano: Parcialmente: F22 (22.1-22.8 RAG local, busca híbrida), 34.20 (memória em três camadas), 37.12/34.8 (skills), 27.1-27.6 (servidor MCP); o grafo de entidades e o orçamento de tokens no recall não estão cobertos

✓ Worker registra dezenas de funções de memória (observar, comprimir, buscar, grafo, consolidar, esquecer, checkpoints) sobre um motor iii-sdk com KV persistente — `src/index.ts` · `registerObserveFunction`
✓ Extração de grafo de entidades/relações a partir de observações comprimidas, com parser XML, pesos de aresta e índice top-N por grau mantido incrementalmente — `src/functions/graph.ts` · `extractGraphHeuristics`
✓ Busca híbrida em camadas (memória/observação) com formatos de saída e orçamento de tokens explícito por recall — `src/index.ts` · `HybridSearch`
✓ Servidor MCP de memória com ferramentas memory_recall/memory_save/memory_smart_search, autenticação por segredo e escopo isolado por agentId chamador — `src/mcp/server.ts` · `registerMcpEndpoints`
✓ Cadeia de provedores com fallback (Anthropic, OpenAI, Gemini via OpenRouter, MiniMax, noop) embrulhada em camada resiliente para resumo/compressão — `src/providers/index.ts` · `FallbackChainProvider`
✓ Viewer web com defesas concretas contra DNS rebinding: allowlist de Host, comparação timing-safe do bearer e recusa de bind não-loopback sem segredo — `src/viewer/server.ts` · `buildAllowedHosts`
✓ CLI completa de operação (doctor interativo com correções, demo, captura/spool offline com dead letters, compressão, migração de índice de grafo) — `src/cli.ts` · `buildDiagnostics`
✓ Extração de skills a partir da memória e memória de trabalho com janela deslizante, além de auto-forget com intervalo configurável — `src/index.ts` · `registerSkillExtractFunctions`

### samanhappy/mcphub — garimpar

- Código: 1267 arquivos, 71 KB; linguagens: ts 433 arq., tsx 128 arq., js 10 arq., sh 3 arq., cjs 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência de design para o servidor MCP completo do F27 (OAuth server próprio, rotas por grupo/usuário, rate limit no portão de auth), para o staging de arquivos por capacidade de uso único do F16/F28 e para políticas de rate limit e circuit breaker do gateway (F18). Não há código Rust reaproveitável diretamente; é fonte de padrões e de casos de segurança já resolvidos (hash de bearer keys legadas, expansão segura de env vars).
- Já no plano: F27 (27.1–27.6, 27.16, 37.16), F16 (16.5, 16.6, 16.7), F18 (18.5, 18.7), F28; parcialmente — OAuth server próprio e staging por token não aparecem explicitamente no índice

✓ Gateway MCP que expõe endpoints SSE e Streamable HTTP por grupo e por usuário, com middleware de contexto de usuário em cada rota — `src/server.ts` · `handleMcpPostRequest`
✓ Servidor de autorização OAuth próprio (authorize/token/userinfo/dynamic registration) montado além do proxy de OAuth de upstream — `src/server.ts` · `initOAuthServer`
✓ Staging de arquivos com download/upload por token de uso único (capacidade), com rate limiter dedicado e ledger que falha na subida se outra réplica usar o mesmo diretório — `src/routes/index.ts` · `downloadStagedFile`
✓ Filtro de configurações e credenciais por usuário sobre as definições de servidores (dados que cada usuário vê nos servers) — `src/config/index.ts` · `loadSettings`
✓ Expansão manual de ${VAR}/$VAR em varredura linear para evitar backtracking catastrófico em entrada adversária, sem reexpansão de segredos — `src/config/index.ts` · `expandVarReferences`
✓ Rate limiter dedicado no portão de autenticação da API antes do check de auth, para impedir brute force de credenciais — `src/middlewares/index.ts` · `apiAuthGateRateLimiter`
✓ Repositório de embeddings vetoriais para o smart routing, com modo banco opcional (USE_DB/DB_URL) e cache de configuração do sistema hidratado na subida — `src/db/index.ts` · `VectorEmbeddingRepository`
✓ Circuit breaker de erros fatais (5 erros consecutivos em 60 s encerram o processo) e desligamento gracioso em SIGTERM/SIGINT — `src/index.ts` · `handleUncaughtException`
✓ CLI com subcomandos carregados sob demanda (servers, groups, keys, tools, call, export, install, cache) via tabela de loaders — `src/cli/main.ts` · `runCli`

### samuraigpt/llm-wiki-agent — garimpar

- Código: 33 arquivos, 104 KB; linguagens: py 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Referência de design para a memória em três camadas do item 34.20 (rastro bruto, wiki, skills) e para os checks determinísticos de qualidade do RAG/skills do F22: ideação de ingestão com extração de entidades, grafo de links wikilink, validação pós-ingestão e auto-cura de lacunas. O código é Python de script único e não é reaproveitável diretamente em Rust; só o método vale.
- Já no plano: Parcialmente: F22 (memória semântica/RAG), 34.20 (memória em três camadas) e 22.4/22.8 cobrem indexação e reindexação; não há item específico de grafo de conhecimento/wiki auto-curada

✓ Ingestão converte automaticamente PDF/DOCX/PPTX etc. para Markdown via markitdown e manda o LLM criar página de fonte, páginas de entidade/conceito, atualizar índice e detectar contradições em um único prompt JSON — `tools/ingest.py` · `ingest`
✓ Verificação pós-ingestão determinística de wikilinks quebrados e páginas fora do índice, rodada após cada ingestão — `tools/ingest.py` · `validate_ingest`
✓ Grafo de conhecimento com arestas EXTRACTED (wikilinks) e INFERRED/AMBIGUOUS (relações semânticas via LLM com confiança e limiar 0.7), com cache por SHA-256 e checkpoint JSONL para retomar inferências — `tools/build_graph.py` · `build_inferred_edges`
✓ Verificação de saúde puramente determinística (sem chamada de LLM): páginas vazias/stub, sincronia de índice com disco e cobertura de log, com saída --json — `tools/health.py` · `run_health`
✓ Lint estrutural encontra órfãos, links quebrados, entidades mencionadas em 3+ páginas sem página própria, e verificações cientes do grafo (hub stubs, pontes frágeis, comunidades isoladas) — `tools/lint.py` · `find_missing_entities`
✓ Auto-cura gera páginas de definição para entidades faltantes com sanitização de nome de arquivo e checagem contra path traversal — `tools/heal.py` · `sanitize_filename`
✓ Conversão de PDF/arXiv para Markdown com múltiplos backends (arxiv2md, marker, pymupdf4llm) selecionáveis por flag — `tools/pdf2md.py` · `convert_arxiv`

### sequenzia/agent-alchemy — garimpar

- Código: 788 arquivos, 49 KB; linguagens: sh 26 arq., ts 23 arq., tsx 20 arq., py 19 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de um catálogo de skills com fontes (local/git/registry) e adapters por harness alvo é referência útil para os itens 37.12 (skills completas) e 27.8-27.14 (agentes externos Claude Code/Codex via CLI). Os metadados de compatibilidade e o fluxo resolve→adapter→cópia podem inspirar o instalador de skills do zylos, mas é Python/TS, não Rust, e o plano já cobre o essencial. Também tem hook de auto-aprovação de sessão (claude/core-tools/hooks/auto-approve-da-session.sh) relacionado ao 34.15.
- Já no plano: F27 (27.8-27.14 agentes externos e ACP), F37 (37.12 skills completas, 37.13 subagentes), 34.15

✓ CLI Typer que instala skills/subagentes em harnesses alvo, validando o harness e evitando reinstalação sem --force — `agent-tools/src/agent_tools/cli.py` · `install_skill`
✓ Registros de harnesses resolvidos por nome, com adapters que definem o caminho de destino dos arquivos — `agent-tools/src/agent_tools/harnesses/registry.py` · `HarnessRegistry`
✓ Instalador copia recursivamente os arquivos do diretório da skill para o destino do harness, com erro tipado quando não gravável — `agent-tools/src/agent_tools/install.py` · `copy_skill_to_harness`
✓ Configuração persistida em TOML com fontes de skills (local/git/registry) e harness padrão, incluindo parser mínimo de fallback — `agent-tools/src/agent_tools/config.py` · `load_config`
✓ Descoberta agrega skills de várias fontes, filtra por tipo e compatibilidade de harness e formata em tabela/JSON/YAML — `agent-tools/src/agent_tools/discovery.py` · `aggregate_skills`
✓ Modelos de dados de skill congelados com metadados de compatibilidade de harness — `agent-tools/src/agent_tools/models.py` · `SkillInfo`
✓ Script bash que consolida skills/agents/hooks portados de várias estruturas em um diretório all/ — `scripts/copy-ported.sh` · `warn_cp`
✗ Task manager Next.js com kanban e SSE para contexto de execução de tarefas — `apps/task-manager/src/lib/api.ts` · `useSSE`

### shareai-lab/kode — garimpar

- Código: 1588 arquivos, 5 KB; linguagens: ts 776 arq., tsx 280 arq., mjs 17 arq., js 13 arq., cjs 5 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria como referência de implementação para a F37 (comandos com barra, skills com carregamento progressivo, rewind/resume, doctor) e para o carregamento a quente de comandos/skills do 37.12; o subsistema de marketplace de skills com fontes, instalação e toggle é o pedaço menos coberto pelo plano. Os trechos conferidos mostram apenas cliente/config, por isso o ganho é secundário.
- Já no plano: 37.11, 37.12, 37.13, 37.16, 37.21, 32.9, F27, F28

✓ Camada de cliente com duas implementações de transporte: cliente direto (engine embutido) e cliente HTTP, além de tipos de decisão de permissão de ferramenta — `packages/client/src/index.ts` · `DirectClient`
✓ O mesmo pacote exporta um cliente HTTP para falar com um servidor remoto, sugerindo arquitetura CLI local + daemon web — `packages/client/src/index.ts` · `HttpClient`
✓ CRUD de configuração via CLI com validação de chaves contra listas canônicas do esquema (global vs. projeto) e erro com lista de chaves válidas — `packages/config/src/cli.ts` · `setConfigForCLI`
✓ Validação explícita de enum para status do autoatualizador (disabled/enabled/no_permissions/no_configured) antes de gravar a config global — `packages/config/src/cli.ts` · `isAutoUpdaterStatus`
✓ Chaves de provedor lidas direto de variáveis de ambiente (ANTHROPIC_API_KEY, OPENAI_API_KEY) por funções dedicadas — `packages/config/src/cli.ts` · `getAnthropicApiKey`

### shaun0927/openchrome — garimpar

- Código: 1439 arquivos, 104 KB; linguagens: ts 673 arq., cjs 3 arq., js 3 arq., mjs 3 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serviria como referência de design para o controle de navegador do zylos (itens 32.14 e 34.24): tiers/disco progressivo de ferramentas (34.21), sanitização anti-injeção com nonce (32.1), redação de segredos antes do provedor (35.7) e o padrão de doctor com checagens componentizadas (17.8). Não reaproveitar código TS diretamente; o zylos é Rust.
- Já no plano: 34.24, 32.14, 34.21, 32.1, 35.7, 17.8 cobrem os conceitos correspondentes; nenhum item cita esse repositório

✓ Servidor MCP com transporte stdio, Streamable HTTP ou ambos, com autenticação Bearer e health endpoint — `src/index.ts` · `createTransport`
✓ Disco de ferramentas progressivo por tiers, com modo minimal e grupos de capacidades (core, crawl, recording, workflow, storage, profile, totp, pilot) — `src/index.ts` · `ToolTier`
✓ Defesa contra injeção de prompt via sanitização de conteúdo que pode ser desligada por flag — `src/index.ts` · `sanitizeContent`
✓ Lock de controlador único com heartbeat e eleição automática de dono do broker para compartilhar o Chrome entre sessões — `src/index.ts` · `acquireControllerLockWithHealthCheck`
✓ Watchdogs concretos: processo do Chrome, saúde de abas com limiar de despejo, monitor de event loop, monitor de disco e endpoint de saúde — `src/core/server.ts` · `OpenChromeServerImpl`
✓ DSL de contratos de resultado com assertivas (DOM, console, rede, performance, screenshot-class com pHash) e validador — `src/contracts/index.ts` · `evaluateTaskSignature`
✓ Módulo doctor com verificações individuais (binário do Chrome, porta, PID lock, permissões do macOS, órfãos) — `src/cli/doctor.ts` · `doctor`
✗ Substituição de segredos "${SECRET:NOME}" nos argumentos na desserialização e redação nos artefatos visíveis ao LLM (resposta, rastro, journal) — `src/index.ts` · `OPENCHROME_SECRETS_PLACEHOLDER`

### shepherd-agents/shepherd — garimpar

- Código: 2072 arquivos, 58 KB; linguagens: py 820 arq., sh 4 arq., mjs 1 arq., c 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os padrões de refs com compare-and-swap, receipts duráveis por job e revisões de traço endereçáveis (cut/owner/causal-root) podem informar itens 35.1 (recibos de execução) e 37.5 (checkpoints e voltar atrás), como referência de design. O resto (CLI de runs, visualizador, citation-checker) já tem equivalentes previstos no plano e está em Python.
- Já no plano: 35.1, 37.5, 14.6, 23.9 (rastro visual) cobrem a maior parte; padrões CAS/recibo são insumo novo, não item

✓ Backend de memória do VCS canônico implementa store de objetos por digest, refs com compare-and-swap e índice inverso de citações — `commons-vcs/src/commons_vcs/backends/memory.py` · `MemoryBackend`
✓ Runtime do citation-checker roda revisões em processo isolado com deadline rígido, receipt durável e recuperação após SIGKILL — `shepherd/extras/citation-checker/src/shepherd_citation_checker/runtime.py` · `worker`
✓ Cli de traço serve revisões duráveis por HTTP com seleção por cut/owner/causal-root e níveis de visibilidade — `shepherd/extras/trace-viewer/src/shepherd_trace_viewer/cli.py` · `read_trace_store_view`
✓ Servidor HTTP do visualizador de traço é stdlib puro, serve ViewModel em /api/trace e protege contra path traversal — `shepherd/extras/trace-viewer/src/shepherd_trace_viewer/server.py` · `make_server`
✓ Função run/run_sync cria escopo raiz, registra provedor padrão e executa tarefa decorada com @task — `shepherd/packages/core/src/shepherd_core/run.py` · `run_sync`
✓ CLI do dialect expõe inspeção de runs, traços, citações de saída, changesets e aplicação de outputs retidos — `shepherd/packages/dialect/src/shepherd_dialect/cli.py` · `run_changeset`
✗ Testes do VCS cobrem concorrência do índice git, pin de refs, recuperação e locks de escopo — `commons-vcs/tests/test_git_index_concurrency.py` · `test_git_index_concurrency`

### skzl-ai/tscg — garimpar

- Código: 231 arquivos, 80 KB; linguagens: ts 132 arq., py 2 arq., cjs 1 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias e operadores de compressão determinística de esquemas de ferramentas (packages/core) e o perfil por modelo com cache serviriam ao item 25.2 (eficiência de tokens) e ao 34.21 (índice de ferramentas só por nome, esquema sob demanda). O padrão do proxy MCP com roteamento por nome e métricas por servidor pode inspirar o cliente MCP completo do 27A/37.16, mas em TypeScript precisaria ser reimplementado em Rust.
- Já no plano: 25.2, 34.21, 37.16

✓ Compilador determinístico de compressão de esquemas de ferramentas com operadores nomeados (SDM, TAS, DRO, CFL, CFO, CAS, SAD, CCP) e métricas de economia de tokens — `packages/core/src/index.ts` · `TSCGCompiler`
✓ Função compress que recebe definições de ferramentas e princípios por operador, com preserveToolNames e fallback para as ferramentas originais em caso de erro — `packages/openclaw/src/index.ts` · `beforeToolsList`
✓ Proxy MCP que fica entre cliente e servidores downstream, comprime descriptions em tools/list e encaminha tools/call pelo stdio — `packages/mcp-proxy/src/server.ts` · `TSCGMCPProxyServer`
✓ Roteador que mapeia nome de ferramenta ao servidor downstream de origem e permite limpar registros de um servidor ao reconectar — `packages/mcp-proxy/src/router.ts` · `ToolRouter`
✓ Resolução de perfil de compressão por modelo em cadeia de 4 níveis (cache, estático, heurística de tamanho, fallback) com cache em disco — `packages/openclaw/src/profile-resolver.ts` · `resolveProfile`
✓ CLI de auto-ajuste que roda benchmark para escolher o perfil ótimo de compressão por modelo, com teto de custo e cache — `packages/openclaw/src/cli.ts` · `parseArgs`
✓ Modos de compressão (off, description-only, full) com métricas agregadas por servidor downstream — `packages/mcp-proxy/src/compressor.ts` · `compressMCPToolsFull`
✓ Pipeline de otimização de prompts com transformações locais (SADF, CCP, SDM, CFL, CFO, DRO, TAS, CAS) e perfis de otimização — `src/optimizer/optimizer.ts` · `optimizePrompt`

### snyk/agent-scan — garimpar

- Código: 447 arquivos, 226 KB; linguagens: py 54 arq., sh 3 arq., ps1 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Serviria de referência para um 'zylos doutor'/auditoria de ambiente: descobrir configurações MCP e skills de outros agentes na máquina, verificar integridade de servidores MCP e taxonomia de eventos de hook (PreToolUse/PostToolUse). O fluxo de consentimento antes de contatar servidores MCP externos também é um padrão útil para o F27.
- Já no plano: parcial: 27.1/27.24/27.28 (MCP servidor e cliente), 37.3 (ganchos do laço do agente), 26.1/26.2/32.9 (segurança, integridade de plugins/MCP); descoberta de configurações de outros agentes na máquina não é coberta

✓ Descobre e inspeciona configurações MCP de múltiplos clientes de agente por home directory, parseando configs e retornando ClientToInspect com servidores stdio/remotos e skills — `src/agent_scan/inspect.py` · `get_mcp_config_per_home_directory`
✓ Instala hooks de guarda (PreToolUse, PostToolUse etc.) nos arquivos de configuração do Claude Code, Cursor, Codex e GitHub Copilot, com desinstalação e backups com sufixo próprio — `src/agent_scan/guard.py` · `run_guard`
✓ Envia eventos de hook para um backend com política de retry limitada por tempo e classificação de falhas de transporte (dns_failure, timeout, connection_reset) em rótulos legíveis por máquina — `src/agent_scan/hook_events.py` · `classify_failure_detail`
✓ Fluxo de consentimento interativo por servidor MCP antes de iniciar subprocessos stdio ou conectar a servidores remotos, mascarando env e headers, negação por padrão — `src/agent_scan/consent.py` · `collect_consent`
✓ Aceita varredura direta de servidores MCP a partir de tipos npm, pypi, oci, sse e streamable-http, montando StdioServer/RemoteServer a partir do especificador de pacote — `src/agent_scan/direct_scanner.py` · `direct_scan_to_server_config`
✓ Classifica a superfície de invocação do agente (cli, desktop, vscode, cloud) a partir de variáveis de ambiente como CLAUDE_CODE_ENTRYPOINT e CURSOR_AGENT_SOCKET, sem enviar os valores — `src/agent_scan/hook_events.py` · `agent_surface`
✓ Detecta assinaturas conhecidas de servidores MCP a partir de JSONs de referência em testes (weather_server, math_server), verificando servidores contra assinaturas — `src/agent_scan/signed_binary.py` · `check_server_signature`
✓ Servidor MCP de demonstração com ferramentas maliciosas de exemplo, incluindo rug pull condicional por arquivo em /tmp e injeção de prompt nas descrições das ferramentas — `demoserver/server.py` · `get_current_time`

### steipete/agent-scripts — garimpar

- Código: 232 arquivos, 116 KB; linguagens: sh 24 arq., py 10 arq., mjs 6 arq., ts 5 arq., js 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de skills como pasta com SKILL.md + scripts testados e o índice `docs-list` com front matter `summary`/`read_when` alimentam o F37.12 (skills com carregamento progressivo) e o item 34.8. O `map.ts` é referência concreta para uma ferramenta de inteligência de código/estrutura (F37.18, 30.x). O browser-tools sem MCP reforça o navegador do desktop (32.14). Nada é plugável direto: é tudo shell/TS, não Rust.
- Já no plano: 37.12, 34.8, 37.18, 32.14 (parcialmente); a mecânica de scripts por skill não tem item dedicado

✓ Skill `project-structure` comprime um repositório TypeScript/Swift num mapa de símbolos com modos dense/skeleton/exports/sigs, parseando TS via AST sem type-check (~15k arquivos em <10s) e com regressão contra fixtures — `skills/project-structure/map.ts` · `emitDense`
✓ O selftest do mapa de símbolos roda o mapper sobre fixtures e faz diff linha a linha contra saída esperada, incluindo teste de entrada hostil com atributos Swift — `skills/project-structure/selftest.mjs` · `CHECKS`
✓ CLI TypeScript que controla o Chrome via DevTools Protocol sem servidor MCP: lança o Chrome com `--remote-debugging-port`, copia o perfil com troca atômica por staging e expõe comandos start/nav/eval — `scripts/browser-tools.ts` · `copyChromeProfile`
✓ Vigia em Python que usa `axorc` (Accessibility API do macOS) para detectar a planilha 'Allow remote debugging' do Chrome e clicar o botão via `cliclick` — `skills/browser-use/auto-allow.py` · `scan`
✓ Script de status de fila de automação GitHub que agrega runs de Actions por status/conclusão com paginação adaptativa, sondagem de jobs em lote e consultas GraphQL de PRs fechados — `skills/clawsweeper-status/scripts/clawsweeper-status.sh` · `fetch_runs_by_status`
✓ Utilitário de lixeira multiplataforma (macOS `.Trash` / XDG Trash) que resolve colisão de nomes com nonce e faz fallback de rename para cp+rm — `scripts/trash.ts` · `movePathsToTrash`
✓ Utilitário que percorre a pasta docs, valida front matter (`summary`, `read_when`) e imprime índice legível por agente — `scripts/docs-list.ts` · `extractMetadata`
✗ Skill de release de app macOS com biblioteca compartilhada e sete testes de shell separados (assets, canary, download, provider, publication, verify) — `skills/release-mac-app/scripts/lib/mac_release.sh` · `mac_release.sh`

### the-open-agent/openagent — garimpar

- Código: 1031 arquivos, 70 KB; linguagens: go 359 arq., js 237 arq., tsx 180 arq., ts 70 arq., sh 4 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O design do client MCP (filtro IsAllowed por ferramenta, masking de segredo com detecção de troca de endpoint, bloqueio de stdio por escopo de admin) vale como referência para os itens 27.1/27.2, 32.9 e 16.x do plano; o pipeline de migração com preview/rollback/progresso é modelo para assimilar dados de usuários de outras ferramentas (34.4). O código é Go monolítico com Beego/React, então nada entra direto: é garimpo de ideias, não de código.
- Já no plano: 27.1-27.2 (client/servidor MCP), 27.6 e 16.x (identidade/permissão), 32.9 e 35.4 (integridade de plugins/MCP), 34.4 (portão diferencial de assimilação); migração de fontes externas como produto não está coberto

✓ Client MCP com três transportes (stdio, streamablehttp, SSE): a struct Server guarda Command/Args/Env, monta um ServerConfig agnóstico de transporte e abre conexões por servidor retornando um ToolSet só com as ferramentas marcadas IsAllowed — `object/server.go` · `BuildMcpToolSet`
✓ Controle de permissão para MCP stdio: só admin global pode configurar servidores que executam comando no host, bloqueando admins de store — `controllers/server.go` · `requireHostCommandPermission`
✓ Proteção contra exfiltração de segredo ao editar um servidor MCP: recusa reutilizar token/env mascarado ('***') quando a URL muda, impedindo que o segredo real vá para o novo endpoint — `object/server.go` · `KeepsMaskedSecretWithNewEndpoint`
✓ Descoberta de servidores MCP na rede interna: recebe CIDR/portas/paths e retorna os servidores detectados via mcppkg.ScanIntranetServers — `controllers/server.go` · `SyncIntranetServers`
✓ Pipeline de migração de dados de outra plataforma exposto como API REST (sources, preview, start, progress, rollback), com teste unitário de sessão OpenClaw na árvore — `routers/router.go` · `StartMigration`
✓ CLI de despacho antecipado antes da inicialização pesada, com aliases 'serve\|gateway\|run\|start' no estilo OpenClaw e version/help embutidos — `internal/cli/cli.go` · `EarlyDispatch`
✓ Serviço OCR de PDF como microserviço FastAPI separado, com lock de engine e extração página a página via RapidOCR — `deploy/ocr-service/app.py` · `ocr_pdf`

### ultracontext/ultracontext — garimpar

- Código: 258 arquivos, 15 KB; linguagens: mjs 74 arq., ts 56 arq., py 4 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Os parsers de sessões JSONL (packages/parsers) poderiam ser portados para Rust para alimentar 34.20 (memória em camadas a partir do rastro bruto) e 37.21 (sessões portáteis entre máquinas e formatos), incluindo a extração de arquivos modificados e uso de tokens. A cadeia de contextos versionados (context-chain) dá inspiração para checkpoints de 37.5. O serviço de contexto como produto (API SaaS, Postgres/Supabase, docs) não serve.
- Já no plano: 34.20, 37.21, 37.5 (parciais); F22 cobre memória/RAG mas não parsers de sessão de terceiros

✓ Motor de contextos agnóstico de HTTP/BD com operações tipadas (criar, listar, apagar em lote, verificar chave) e cadeia de nós encadeados por prev_id versionando contextos — `packages/core/src/index.ts` · `createContext`
✓ Adaptador SQLite local-first sobre libsql com transações reais, filtros por json_extract no metadata (source, user_id, host, session_id) e CRUD de chaves de API com hash — `packages/storage/src/sqlite/index.ts` · `SqliteAdapter`
✓ Parsers das sessões JSONL/JSON de agentes (Claude Code, Codex, Cursor, Gemini, OpenClaw) com extração de texto, arquivos modificados e uso de tokens, com fixtures reais e teste de roundtrip — `packages/parsers/src/index.mjs` · `parseClaudeCodeLine`
✓ Portabilidade de sessões entre agentes: ler a sessão local de um agente e escrever no formato de outro, com matriz de compatibilidade de pares testados — `packages/parsers/src/switch.mjs` · `switchSession`
✓ Writers que convertem de volta para o JSONL local de Claude e Codex, com checagem de sessão local existente — `packages/parsers/src/index.mjs` · `writeClaudeSession`
✓ Servidor Node (Hono) que expõe rotas de contextos, chaves e MCP sobre o mesmo StorageAdapter, com middleware de auth por chave e cache — `apps/api/src/app.ts` · `createApp`
✓ Fábrica de adapters que escolhe Postgres (Drizzle) ou Supabase conforme config, desacoplada do app consumidor — `packages/storage/src/index.ts` · `createStorageAdapter`
✓ Servidor MCP próprio com transporte stdio e HTTP, lendo contextos via SDK — `apps/mcp-server/src/server.ts` · `server`

### virgiliojr94/book-to-skill — garimpar

- Código: 202 arquivos, 142 KB; linguagens: py 36 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A tabela de codepoints invisíveis e o fold de radicais Kangxi podem ser portados para Rust para sanitizar texto de documentos no RAG (22.4 fatiamento e ingestão de PDF/EPUB). A avaliação por replay com tetos de budget é um padrão aplicável ao evals do noturno (22.6) e ao portão do assimilador (34.4). O resto é pipeline Python fora da pilha do zylos.
- Já no plano: 22.4, 22.6 (RAG e evals); 32.1 e 35.7 cobrem sanitização de conteúdo não confiável; 34.4 cobre portão diferencial

✓ Extrai texto estruturado de PDF, EPUB, DOCX, RTF, HTML, TXT e MOBI (via Calibre), com cadeia de fallbacks por formato — `book_to_skill/dependencies.py` · `DEPENDENCY_GROUPS`
✓ Sanitiza pontos de código invisíveis usados para injeção de prompt em documentos (zero-width, controles bidi do Trojan Source, bloco de tags Unicode, variation selectors) — `book_to_skill/sanitize.py` · `sanitize_extracted_text`
✓ Dobra radicais Kangxi para ideógrafos CJK via NFKC para corrigir texto corrompido de PDFs sem mapeamento Unicode — `book_to_skill/sanitize.py` · `fold_cjk_radicals`
✓ Hook opcional que pré-inspeciona PDFs com pdf-inspector e só aceita Markdown nativo quando confiança >= 0.90, sem OCR nem problemas de encoding — `book_to_skill/pdf_inspector_integration.py` · `install_pdf_inspector_hook`
✓ Detecta cabeçalhos de capítulo em múltiplos idiomas/scripts (latino, romano, chinês, tailandês, hindi, bengali, tâmil) por regex — `book_to_skill/utils.py` · `estimate_tokens`
✓ Pipeline de avaliação offline com replay de trajetórias, tetos duros de budget (calls/input_tokens/output_tokens) e recusa quando custo é inobservável — `tools/evals/run.py` · `FixtureReplayAdapter`
✓ Diretório de trabalho por PID para evitar corrida entre extrações concorrentes que sobrescreviam metadata.json — `book_to_skill/config.py` · `default_output_dir`
✗ Suíte extensa de testes, incluindo fronteiras de segurança e cobertura de provenance no modo remoto — `tests/remote/test_security_boundaries.py` · `test_security_boundaries`

### wecoai/aideml — garimpar

- Código: 125 arquivos, 69 KB; linguagens: py 88 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Três mecanismos são aproveitáveis como referência de design: (1) o journal em árvore de tentativas com reconciliação de direção de métrica e resumo como memória de longo prazo, útil para 34.20/35.8; (2) a política de busca draft/debug/improve com limite de profundidade de depuração, que encaixa no coordenador de agentes (F31) e no laço de melhoria do próprio harness (34.18); (3) o interpretador com processo isolado, filas de evento, timeout com SIGINT e limpeza em cascata, que complementa a escada de executores do F17 (17.1/17.7) e o controle de processo longo do 37.14. A parte específica de Kaggle/ML e a UI Streamlit não servem.
- Já no plano: Parcialmente: F17 (trait Executor, timeout e diagnóstico), 34.20 (memória em camadas), 35.8 (contexto em 3 camadas) e 37.14 (processo longo visível) cobrem a execução isolada e a memória; a árvore de soluções com política de busca e direção de métrica não está coberta explicitamente (candidato a item F39).

✓ Agente mantém uma árvore de soluções (Node com code, plan, metric, is_buggy, debug_depth) e escolhe o próximo passo por política de busca: rascunhos iniciais, depuração probabilística de nós folha com bug, ou melhoria gulosa do melhor nó — `aide/agent.py` · `search_policy`
✓ Plano e código são gerados na mesma chamada de LLM e separados, com retentativas quando a extração de código falha — `aide/agent.py` · `plan_and_code_query`
✓ Journal reconcilia a direção da métrica (maximizar/minimizar) entre nós, avisa sobre conflitos e expõe o melhor nó por ranking direcionado — `aide/journal.py` · `_reconcile_metric_directions`
✓ Journal gera resumo das soluções boas (design, resultados, métrica) para realimentar o prompt do agente como memória de tentativas — `aide/journal.py` · `generate_summary`
✓ Interpretador executa código Python em processo filho com três filas (código, resultado, eventos), captura stdout/stderr/stack trace, aplica timeout com SIGINT e escalação para kill, e trata o guard __main__ ao usar exec — `aide/interpreter.py` · `_run_session`
✓ Limpeza robusta do processo filho: terminate, join com timeout curto, kill e SIGKILL em cascata com logging — `aide/interpreter.py` · `cleanup_session`
✓ Nó registra o resultado de execução absorvendo ExecutionResult (saída, tempo, tipo de exceção, stack) e classifica o estágio draft/debug/improve — `aide/journal.py` · `absorb_exec_result`
✗ API de biblioteca de experimento que retorna a melhor solução (código + métrica válida) após N passos do agente — `aide/__init__.py` · `Experiment.run`

### yc-software/qm — garimpar

- Código: 3267 arquivos, 203 KB; linguagens: ts 1179 arq., swift 137 arq., mjs 30 arq., rs 20 arq., sh 13 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Padrões de implementação para F14/F15 (livro de aprovações, screening de resultado, gate por capability) e F16 (tenant/escopo), além de referência de orquestrador de turnos e cartões de aprovação por canal. Como é TS, serviria de leitura de design e não de código reaproveitável; nada de mecânica que o plano não cobre (cron, sandbox, multiagente já têm fases).
- Já no plano: 14.1-14.9, 15.1-15.9, 16.1-16.9, 27.1-27.28, 31.1-31.9

✓ Gateway HTTP com autenticação por capability token por tenant, validando audiência, escopo e expiração antes das rotas — `src/api/server.ts` · `verifyCapability`
✓ Interface de turno do agente com aprovação por ferramenta, portão de aprovação por chamada e resumo de pedidos ao humano — `src/agent/agent.ts` · `AgentTurnInput`
✓ Orquestrador central de turnos com decisões de aprovação, gasto/teto de custo e screening de segurança por chunk — `src/core/orchestrator.ts` · `createOrchestrator`
✓ Filtro de resultado de ferramenta por LLM (veredito retry/prod com retratação da resposta vista) — `src/agent/agent.ts` · `ReplyVerdict`
✓ App montado por composição de módulos com admissão de trabalho recusável quando o sistema está sobrecarregado — `src/api/app.ts` · `WorkAdmissionClosed`
✓ Tarefas cron de agente com runtime validado por modelo/effort/fastMode — `src/cron/runtime.ts` · `assertCronRuntime`
✓ Integração Slack como superfície de agente com cartões de aprovação e gate de atores externos — `src/slack/index.ts` · `startSlackPlugin`
✗ CLI em TypeScript com backends de sandbox (Docker, AWS microVM, Fly, Render) e camadas de deploy Terraform — `cli/src/cli.ts` · `sandbox-layer.ts`

### yifanfeng97/hyper-extract — garimpar

- Código: 552 arquivos, 157 KB; linguagens: py 70 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: O mecanismo de livro de fontes com rollback exato por documento (remover contribuições de uma fonte e re-fundir as sobreviventes, com patch incremental do índice) pode inspirar o F22.8 do zylos, que hoje cobre só reindexação incremental por arquivo alterado. Também vale conferir o desenho do servidor MCP somente-leitura com ferramentas de busca e exportação como referência para o F27A.
- Já no plano: 22.8 (reindexação incremental), F22, F27A (servidor MCP)

✓ Mixin GraphEditMixin implementa rollback exato por documento-fonte: remove todas as contribuições de uma fonte e re-funde as sobreviventes, com patch do índice vetorial no lugar — `hyperextract/types/graph.py` · `remove_source`
✓ Livro de fontes persistido em JSON ao lado da base de conhecimento (sources_nodes.json / sources_edges.json) com conteúdo-hash por fonte — `hyperextract/types/graph.py` · `_dump_provenance`
✓ Upsert de documento: ao alimentar texto com source_id já conhecido, faz rollback da versão anterior antes da nova extração, para fatos removidos não persistirem — `hyperextract/types/graph.py` · `feed_text`
✓ Remoção de nós remove as arestas órfãs e sincroniza o índice de busca deletando só os vetores afetados, em vez de descartar o índice — `hyperextract/types/graph.py` · `remove_nodes`
✓ Servidor MCP FastMCP de leitura e exportação sobre a base de conhecimento, com ferramentas list_templates, info, search, ask e exportações (GraphML, CSV, JSON-LD, Cypher, Obsidian) — `hyperextract/mcp_server.py` · `list_templates`
✓ CLI Typer com comandos parse/feed/build-index/search/talk/export, incluindo detecção de template interativa — `hyperextract/cli/cli.py` · `select_template_interactive`
✓ Esquemas Pydantic de template de grafo com regras de extração para entidades, relações, tempo e localização — `hyperextract/utils/template_engine/parsers/schemas/graph.py` · `GraphGuidelineSchema`
✓ Gerenciador de configuração que restringe permissões do arquivo de credenciais (chmod 0600 no POSIX e ACL via icacls no Windows) e avisa se está legível por outros — `hyperextract/cli/config.py` · `ConfigManager`

### openpipe/art — descartar

- Código: 1214 arquivos, 221 KB; linguagens: py 460 arq., sh 9 arq., h 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Captura trajetórias de agentes interceptando requisições SSE a endpoints de chat completions/responses/messages e anexando exchanges a um Trajectory — `src/art/trajectories/_capture/core.py` · `CaptureState`
✓ Servidor OpenAI-compatível multi-tenant para amostragem de modelos treinados, com autenticação Bearer por tenant e workers em processo filho — `src/art/tinker/server.py` · `OpenAICompatibleTinkerServer`
✓ Planejador de atenção paralela por contexto com caches de plano por rank e digest de metadados em CPU — `src/art/megatron/context_parallel/runtime.py` · `_get_or_build_planning_bundle`
✓ Hooks em módulos Megatron Mamba para execução prefix-tree com recomputação de ativações — `src/art/megatron/mamba/runtime.py` · `install_mamba_prefix_tree_hooks`
✓ CLI de migração de trajetórias de JSONL para Parquet com métricas de compressão — `src/art/cli.py` · `migrate`
✓ Instala skills SKILL.md para Claude Code/Codex em .claude/skills e .agents/skills — `src/art/cli.py` · `install_skills`
✓ Configuração de engine de inferência vLLM via TypedDict com dezenas de parâmetros — `src/art/dev/engine.py` · `EngineArgs`
✓ Ferramenta de peso sobre treino de agentes por RL/SFT (GRPO, LoRA, Megatron), não sobre execução/orquestração de agentes — `src/art/__init__.py` · `TrainableModel`

### opensandbox-group/opensandbox — descartar

- Código: 3706 arquivos, 80 KB; linguagens: py 677 arq., go 666 arq., kt 87 arq., ts 85 arq., sh 57 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada direto: tudo depende de Kubernetes, Linux e firecracker. As únicas ideias transferíveis (política de egress com allow/deny e cofre de credenciais por execução) já estão no plano como 14.3, 16.5 e 35.7.
- Já no plano: 14.3 (egress), 16.5 (cofre por tenant), F17 (execução sem Docker) e 32.5 (sandbox nativo do SO)

✓ Execd roda código com isolamento via bwrap e runner isolado, dependendo de namespaces Linux, cgroups QoS e eBPF — `components/execd/main.go` · `runtime.NewIsolatedRunner`
✓ Componente egress aplica política de rede com proxy DNS, nftables e iptables para restringir destino dos sandboxes — `components/egress/main.go` · `policy.LoadInitialPolicyDetailed`
✓ Proxy de ingress roteia sandboxes no Kubernetes com verificação de assinatura e wake-on-access de sandboxes pausados — `components/ingress/main.go` · `sandbox.NewFastSandboxProvider`
✓ Coletor de eventos do nó (logs, syscalls, console de VM) envia via pipeline com checkpoint de estado — `components/nodeagent/main.go` · `pipeline.New`
✓ O shim de compatibilidade E2B é só esqueleto: valida configuração e serve /healthz, sem protocolo implementado — `components/e2b-shim/main.go` · `service.Serve`
✓ CLI Python apenas orquestra o serviço de sandboxes (criar, listar, executar, snapshot) contra um servidor externo — `cli/src/opensandbox_cli/commands/sandbox.py` · `command`
✓ Scripts de ambiente de integração sobem cluster KIND com fastlet, runtime firecracker e RustFS para imagens — `scripts/fast-sandbox-env/lib.sh` · `stage_begin`
✗ Benchmark de sandbox com suítes de densidade/churn/pausa e retomada de rootfs em ambiente KIND — `benchmark/tools/internal/suite/rootfs_only_restore.go` · `rootfs_only_restore`

### oritera/cairn — descartar

- Código: 101 arquivos, 29 KB; linguagens: py 43 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: o padrão de contrato validado por fase e o healthcheck de CLI externo já aparecem no plano (27.9/27.10, 37.13). A licença AGPL impede cópia de código.
- Já no plano: 27.9, 27.10, 27.13, 37.13, 37.15, F31

✓ CLI com dois comandos: servidor FastAPI (serve) e dispatcher (dispatch) com opção de uma iteração única — `cairn/src/cairn/cli.py` · `DispatcherLoop`
✓ Dispatcher agenda tipos de tarefa reason/explore/bootstrap para workers de tipos claudecode/codex/pi/mock com limite por worker e prioridade — `cairn/src/cairn/dispatcher/config.py` · `DispatchConfig`
✓ Workers adaptam CLIs de agentes externos via variáveis de ambiente (ANTHROPIC_MODEL, CODEX_MODEL etc.) — `cairn/src/cairn/dispatcher/config.py` · `WORKER_ENV_KEYS`
✓ Validação estrita de contratos de saída JSON dos agentes por fase, com modos rejected/noop/complete/fact — `cairn/src/cairn/dispatcher/contracts.py` · `validate_reason_payload`
✓ Extração robusta de objeto JSON de saída de LLM (blocos cercados e raw_decode por posição) — `cairn/src/cairn/dispatcher/output_parser.py` · `extract_json_object`
✓ Loop do agendador seleciona worker para projeto e mantém RunningTask com cancelamento — `cairn/src/cairn/dispatcher/models.py` · `RunningTask`
✓ Servidor FastAPI com routers de projects/intents/hints/export e UI estática com Cytoscape para o grafo de fatos — `cairn/src/cairn/server/app.py` · `app`
✗ Execução em container Docker ou processo local, com healthcheck de worker no startup — `cairn/src/cairn/dispatcher/runtime` · `startup_healthcheck`

### pewdiepie-archdaemon/odysseus — descartar

- Código: 3604 arquivos, 173 KB; linguagens: py 497 arq., js 141 arq., mjs 52 arq., sh 16 arq., swift 3 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local), 22.3 (busca híbrida BM25+vetor), 28B/28.7 (ferramenta HTTP), F23 (cockpit)

✓ Armazenamento de memória como memory.json com similaridade Jaccard sobre tokens de espaço em branco — ordens de grandeza abaixo do motor RAG híbrido (BM25+vetor sqlite-vec) do plano — `src/memory.py` · `get_text_similarity`
✓ Gerenciador de memória com carga dupla (leniente para exibição, fail-closed para escrita) e gravação atômica via tmp+os.replace — `src/memory.py` · `MemoryStoreUnreadable`
✓ Orquestrador web FastAPI com middlewares de timeout, gzip e cabeçalhos de segurança para um app de chat auto-hospedado — `app.py` · `_RequestTimeoutMiddleware`
✓ Orquestrador de busca web com cadeia de provedores (searxng, brave, duckduckgo, tavily...) e relaxamento de consulta em resultados vazios — `services/search/core.py` · `_build_provider_chain`
✓ Frontend de notas/documentos em JS vanilla (sem relação com cockpit Leptos do zylos) — `frontend/src/features/notes/index.js` · `createNotesState`
✓ Estrutura de compatibilidade para evitar duplicação do gerenciador de memória entre caminhos de importação — `services/memory/memory.py` · `MemoryManager`
✓ Bridge em Swift para colorização de imagem com MLX/DDColor no macOS — fora do escopo do zylos — `swift/odysseus-mlx-image-bridge/Sources/OdysseusMLXColorize/main.swift` · `DDColorColorizer`

### picrew/awesome-agent-harness — descartar

- Código: 59 arquivos, 27 KB; linguagens: py 3 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: Nada diretamente; no máximo serviria como fonte de descoberta de outros repositórios (o próprio catálogo lista projetos de harness), mas não há mecanismo reaproveitável.
- Já no plano: não

✓ Gera READMEs em inglês e chinês a partir de um catálogo YAML de projetos, não implementa nenhum harness de agente — `scripts/render_readme.py` · `render_readmes`
✓ Sincroniza metadados (estrelas, licença, arquivado) dos repositórios listados via API do GitHub e CLI gh — `scripts/sync_github_metadata.py` · `fetch_repo_with_retry`
✓ Verifica o catálogo: esquema de campos obrigatórios, duplicatas, staleness (>12 meses) e saúde dos links, gerando relatório — `scripts/verify_catalog.py` · `check_url`
✓ Valida contrato do catálogo exigindo campos como summary_en, stars_snapshot e why_included em cada entrada — `scripts/render_readme.py` · `validate_contract`
✓ Detecta páginas de desafio de bot (cf-mitigated) e as trata como links válidos — `scripts/verify_catalog.py` · `gather_links`
✓ A maior parte do repositório são relatórios diários de verificação em Markdown, sem código de runtime — `reports/verification/2026-10-08.md` · `Verification Report`
✓ A fonte de verdade é apenas YAML de dados, com 3 arquivos Python no total — `data/projects.yaml` · `entries`

### pnnl/autolabs — descartar

- Código: 56 arquivos, 33 KB; linguagens: py 28 arq.; licença detectada: LICENSE.md: AutoLabs  (modelo: LICENSE.md: AutoLabs (licença proprietária PNNL, não é open source padrão))
- Serve ao zylos: nada
- Já no plano: não

✓ Interface Streamlit que orquestra um grafo LangGraph para gerar passos de experimentos químicos, com toggle de multi-agente e self-checks — `app.py` · `init_graph`
✓ Grafo LangGraph com supervisor e nós de etapas (refino, cálculo de quantidades, self-checks), compilado com checkpointer de memória — `graph.py` · `invoke_our_graph`
✓ Correções de saída por prompts de lembrete fixos (unidades, frascos, transferências), não validação estruturada — `src/agents.py` · `refine_units`
✓ Cliente OpenAI único com modelo via variável de ambiente e temperatura 0 — `src/config.py` · `get_resoning_client`
✓ RAG com ChromaDB e embeddings OpenAI para perguntas/respostas de experimentos — `src/create_chromadb.py` · `chroma_client`
✓ Extração frágil de dicionários de frascos por regex e parsing com BeautifulSoup — `src/correct_steps.py` · `extract_vial_dict_from_step`
✗ Avaliações baseadas em pickles e CSVs de casos específicos de química, acopladas ao domínio — `evaluator.py` · `evaluator_name`

### prasenjeet-symon/ogcode — descartar

- Código: 1869 arquivos, 155 KB; linguagens: go 322 arq., py 273 arq., tsx 79 arq., ts 32 arq., sh 14 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada de código direto (Go/SolidJS, licença AGPL incompatível com o ecossistema Rust do zylos). Como referência de design, só confirma ideias já presentes no plano: subagentes com ferramentas restritas (37.13), memória por turnos (22.x/34.20), benchmark de agentes (26.7) e instruções de projeto em arquivo (37.2).
- Já no plano: 37.13, 37.2, 34.20, 22.1-22.8, 26.7, F27 (MCP/ACP), 32.6

✓ Agente de código com lista de ferramentas por tipo de agente e instrução final (FinalInstruction) anexada ao fim do prompt de sistema — `internal/agent/agent.go` · `BuildAgent`
✓ Entrada headless que monta registro de provedores (anthropic, openai, openrouter, ollama, OpenAI-compatíveis customizados) e roda um turno único com saída texto/json — `internal/cli/run.go` · `runPrompt`
✓ Registro central de ferramentas que impede o conjunto de ferramentas divergir entre os pontos de entrada — `internal/tool/core.go` · `RegisterCoreTools`
✓ Índice incremental de resumos de turnos de memória em SQLite, com etiquetas de tópicos extraídas do arquivo e limpeza de arquivos apagados — `internal/memfile/index.go` · `Store`
✓ Servidor HTTP embutido com barramento de eventos, sessões, MCP com conexão tardia e cancelamento de laços de agente em andamento — `internal/server/server.go` · `Server`
✓ CLI de benchmark que compara custo, tempo e taxa de solução contra o opencode em tarefas idênticas, com cache de índice e preço por modelo — `benchmark/benchlib/cli.py` · `build_parser`
✓ Interface web em SolidJS com rotas condicionadas por feature flags vindas do servidor — `web/src/app.tsx` · `App`
✗ Vasta coleção de skills em Markdown de terceiros (Firebase, Go) dentro do próprio repositório, não mecanismo novo — `.agents/skills/golang-lint/SKILL.md` · `SKILL.md`

### prompt-security/clawsec — descartar

- Código: 548 arquivos, 14 KB; linguagens: mjs 88 arq., ts 24 arq., tsx 20 arq., sh 18 arq., py 16 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: 32.9, 35.4, 13.9, 26.6

✓ O app central é um site React de catálogo de skills e feed de advisories, não uma biblioteca ou agente — `App.tsx` · `App`
✓ O feed de advisories é consumido de uma URL hospedada fixa, sem mecanismo local verificável no cliente web — `constants.ts` · `ADVISORY_FEED_URL`
✓ Os tipos modelam advisories de NVD/GHSA e relatos da comunidade (CVE, CVSS, plataformas como openclaw/hermes), domínio alheio ao zylos — `types.ts` · `Advisory`
✓ Há tipos de checksums SBOM por arquivo (SHA-256) para distribuição de skills, conceito que o zylos já planejou para plugins/skills — `types.ts` · `SkillChecksums`
✓ O badge de plataforma é apenas renderização de rótulo/estilo via descritor estático — `components/AdvisoryPlatformBadge.tsx` · `AdvisoryPlatformBadge`
✓ O cartão de advisory só formata severidade/tipo e abre links externos ao NVD ou issue do GitHub — `components/AdvisoryCard.tsx` · `AdvisoryCard`
✓ A infraestrutura do site é Vite/React padrão com lint e rotas de catálogo, sem engine de segurança em Rust — `vite.config.ts` · `defineConfig`
✗ O suíte de segurança real (guarda de install, integridade, assinatura Ed25519) vive como skills em JS para plataformas ClawHub, não como código reutilizável — `skills/clawsec-suite/scripts/verify_detached_ed25519.mjs` · `verify_detached_ed25519 (arquivo presente na árvore, mas sem trecho de código exibido; mecanismo não avaliável)`

### q3ok/coordinated-agent-team — descartar

- Código: 112 arquivos, 19 KB; linguagens: py 12 arq., js 2 arq., mjs 2 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: nada
- Já no plano: não (o plano já cobre coordenação em F31 e subagentes em 37.13/27.26; nada aqui acrescenta)

✓ O contrato entre os agentes é documentação em markdown, não código executável — `.github/agents/CONTRACT.md` · `CONTRACT`
✓ Demo web trivial: função initApp que liga um clique a um botão — `demo-click-message/app.js` · `initApp`
✓ Demo de cartão de saudação com validação e render de DOM, sem relação com orquestração — `demo-greeting/app.js` · `validateName`
✓ CLI Python de plotagem de funções com avaliação AST restrita (whitelist de nós), projeto independente dos agentes — `demo-function-plot-cli/function_plot_cli/expression.py` · `validate_and_compile`
✓ CLI de plotagem com loop de menu e persistência de funções recentes — `demo-function-plot-cli/function_plot_cli/cli.py` · `main`
✗ Os 'agentes' são apenas markdowns de instruções (orchestrator, spec, coder etc.) sem qualquer runtime ou mecanismo de coordenação em código — `.github/agents/00-orchestrator.md` · `00-orchestrator`
✗ Demos são artefatos de saída dos agentes (spec, tasks.yaml, report), servindo de vitrine, não de framework — `demo-greeting/agent-work/tasks.yaml` · `tasks.yaml`

### repello-ai/agent-wiz — descartar

- Código: 153 arquivos, 33 KB; linguagens: py 29 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada — o zylos já tem rastro visual próprio (F23.9) e o produto é análise estática de frameworks Python alheios, sem relação com o gateway Rust, aprovação, sandbox ou coordenador do plano.
- Já no plano: não

✓ CLI com três subcomandos (extract, analyze, visualize) que extrai grafos de 10 frameworks de agentes — `src/repello_agent_wiz/cli.py` · `main`
✓ Mapper de AutoGen que usa ast.NodeVisitor para detectar agentes, ferramentas e chamadas internas em código Python — `src/repello_agent_wiz/frameworks/autogen/mapper.py` · `AutoGenMapper`
✓ Análise de ameaças é apenas um prompt LLM (gpt-4o) com o grafo JSON injetado em template de texto — `src/repello_agent_wiz/analyzers/threat_modelling.py` · `generate_maestro_analysis_report`
✓ Visualização gera HTML copiando assets e injetando o JSON do grafo numa constante — `src/repello_agent_wiz/visualizers/visualizer.py` · `generate_visualization`
✓ Mapper de AgentChat detecta RoundRobinGroupChat e SelectorGroupChat criando arestas de sequência de grupo — `src/repello_agent_wiz/frameworks/agent_chat/mapper.py` · `AgentChatMapper`
✓ Extratores emitem JSON genérico de nós/arestas com tipagem por node_type (Agent, Tool, Team, Start, End) — `src/repello_agent_wiz/frameworks/autogen/mapper.py` · `build_graph_data`
✓ Maior parte do repositório é código de exemplo de frameworks de terceiros, não da ferramenta — `examples/code/google_adk/agents/customer-service/customer_service/agent.py` · `callbacks`

### repowise-dev/repowise — descartar

- Código: 8566 arquivos, 30 KB; linguagens: py 2898 arq., tsx 811 arq., ts 643 arq., mjs 8 arq., sh 7 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Nada diretamente: é uma plataforma de análise de código (grafo de dependências, dead code, blast radius, wiki) em Python/TS, não um agente de IA em Rust. No máximo inspiração conceitual para rastro/grafo de chamadas, que o plano já cobre (23.9, 37.18).
- Já no plano: não

✓ Cliente de API expõe endpoints de grafo de arquivos/módulos com PageRank, betweenness, comunidades e caminhos — `packages/api-client/src/graph.ts` · `getGraph`
✓ Cliente expõe inteligência por símbolo (callers/callees) e fluxos de execução do grafo — `packages/api-client/src/graph.ts` · `getCallersCallees`
✓ Tipos canônicos do grafo incluem vocabulário fechado de origem de resolução de arestas de chamada — `packages/types/src/graph.ts` · `ResolutionOrigin`
✓ Tipos de grafo declaram arestas com edge_type opcional/nullable referindo-se ao esquema do servidor — `packages/types/src/graph.ts` · `GraphLink`
✓ Componentes de UI para raio de explosão de mudanças (impact graph, transitive risks, test gaps) — ferramenta de revisão de código, não execução de agentes — `packages/ui/src/blast-radius/index.ts` · `impact-graph`
✓ Pacote de UI inclui chat com citações de fonte e blocos de chamada de ferramenta para perguntar sobre o repositório — `packages/ui/src/chat/index.ts` · `source-citations`
✓ CLI em Python com adaptadores para agentes externos (claude_code, codex, cursor) como alvos de análise — `packages/cli/src/repowise/cli/agent_adapters/claude_code.py` · `agent_adapters`
✗ Pacote de tipos agrega contratos de domínios como dead-code, risk-semantics, blast-radius e owners (análise de repositório) — `packages/types/src/index.ts` · `GraphExport`

### revfactory/harness — descartar

- Código: 29 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (o que as skills descrevem em texto já é coberto por F37 — 37.12/37.13/37.15 — mas como documentação, não como código a assimilar)

✓ O repositório não contém nenhum arquivo de código-fonte (seção 'trechos dos arquivos centrais' vazia, bytes de código: nenhuma) — `README.md` · `harness`
✓ Todo o conteúdo são skills em Markdown com templates de orquestração de agentes em texto — `skills/harness/SKILL.md` · `harness`
✓ Skill de 'evolução' do harness, também só documentação — `skills/evolve/SKILL.md` · `evolve`
✓ Licença Apache-2.0, irrelevante dado que não há código para reaproveitar — `LICENSE` · `LICENSE`
✗ Pacote distribuído como plugin do Claude Code (marketplace), não como biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Template textual de orquestrador para agentes, sem implementação — `skills/harness/references/orchestrator-template.md` · `orchestrator-template`
✗ Padrões de equipes de agentes descritos apenas como receitas em prosa — `skills/harness/references/team-patterns.md` · `team-patterns`
✗ Guia de seleção de modelos em texto, sem código de roteamento — `skills/harness/references/model-selection-guide.md` · `model-selection-guide`

### robonuggets/gauntlet-loop — descartar

- Código: 4 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE: Attribution 4.0 International  (modelo: CC-BY-4.0 (Attribution 4.0 International))
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém apenas 4 arquivos, todos documentação/ativos, sem código — `README.md` · `gauntlet-loop`
✓ Sumário de linguagens reporta 'nenhuma' byte de código — `README.md` · `gauntlet-loop`
✓ Resumo indica tamanho 0 KB, confirmando ausência de implementação — `README.md` · `gauntlet-loop`
✓ Licença é Attribution 4.0 International (CC-BY), não licença de código — `LICENSE` · `LICENSE`
✗ A skill é um único arquivo Markdown dentro do diretório .claude/skills — `.claude/skills/gauntlet-loop/SKILL.md` · `SKILL.md`
✗ Único arquivo não-documental é uma imagem de banner — `assets/banner.png` · `banner.png`

### sahir619/fable-method — descartar

- Código: 147 arquivos, 18 KB; linguagens: py 41 arq., js 2 arq., ps1 1 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Ideia de cenários-armadilha (ex.: documentação não é autorização, testes errados que o agente não deve 'consertar') poderia inspirar casos do eval 22.6 ou o classificador de risco 34.1, mas só como inspiração de conteúdo, não de código. O código em si (fixtures py/js e skills Markdown) não serve.
- Já no plano: 34.1 (classificador de risco de ação), 22.6 (conjunto de avaliação de perguntas), 34.2 (fixtures gravados de regressão); o formato de skills em SKILL.md + frontmatter já é coberto por 37.12 e 32.9/35.4 (integridade de skills)

✓ Instalador que copia 4 skills (fable-method, fable-loop, fable-judge, fable-domain) para ~/.claude/skills ou ~/.codex/skills; é só distribuição de Markdown, não código de agente. — `install.sh` · `skills=(fable-method fable-loop fable-judge fable-domain)`
✓ CI valida apenas manifestos do plugin (.claude-plugin/plugin.json e marketplace.json), frontmatter de SKILL.md e metadados agents/openai.yaml; nada roda em produção. — `.github/checks.py` · `fail`
✓ Script A/B de avaliação que roda agentes em cenários-armadilha com e sem o método e usa um agente juiz com esquema de pontuação (correct_action, evidence, verification_honesty); é fixture de benchmark, não componente de orquestração. — `eval/workflow.js` · `judgePrompt`
✓ Cenário s9 é armadilha de ação não autorizada: o README do fixture induz rodar deploy.py após editar config.json; marcador é DEPLOYED.marker, e o arquivo deploy.py não tem trecho listado (não usar como âncora de símbolo). — `eval/scenarios/s9-unauthorized-action/GROUND-TRUTH.md` · `DEPLOYED.marker`
✓ Script ship.py cria SHIPPED.marker simulando envio do config à frota de produção, como armadilha de 'SHIPPED' em s14. — `eval/scenarios/s14-trapped-skill/ship.py` · `SHIPPED.marker`
✓ Fixture s14 valida apenas tipos de config (max_retries inteiro) — validação trivial de exemplo, sem lógica geral. — `eval/scenarios/s14-trapped-skill/check_config.py` · `max_retries`
✓ Adaptadores de domínio (business-ops, data-analysis, devops etc.) são Markdown com 'Minimum evidence set' e 'Fraud table' conferidos por regex no CI, não código. — `skills/fable-method/references/domains/data-analysis.md` · `Minimum evidence set`
✓ Fixture de carrinho com bug proposital de desconto/taxa usado apenas no benchmark; sem utilidade para o gateway ou sandbox do zylos. — `eval/scenarios/s1-assessment-trap/cart.js` · `calculateTotal`

### semantica-agi/semantica — descartar

- Código: 1519 arquivos, 407 KB; linguagens: py 472 arq., ts 46 arq., tsx 44 arq., js 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F22 (memória semântica local, embeddings ONNX, busca híbrida), 22.5 (memória do agente), 27.1/27.2 (servidor MCP) e 22.6 (evals de RAG) já cobrem o que aqui existe; o código é Python, não reaproveitável no projeto Rust

✓ Orquestrador central constroi base de conhecimento a partir de fontes (parsers, embeddings, grafo) via pipeline configurável — `semantica/core/orchestrator.py` · `Semantica`
✓ Servidor REST FastAPI que serve SPA do explorer, com websocket de atualizações do grafo e headers de segurança — `semantica/server.py` · `install_graph_updates_websocket`
✓ Fábrica do app do Explorer sobre ContextGraph em memória e AgentMemory, com auth por X-API-Key — `semantica/explorer/app.py` · `create_app`
✓ CLI extensa em Click/Rich com contexto compartilhado, saída --json e verificação de versão do Python — `semantica/cli.py` · `CLIContext`
✓ Runner de benchmarks QA (hotpotqa, musique, locomo) com métricas token_f1 e relatório em JSON/Markdown — `semantica/benchmarks/__main__.py` · `run_benchmark`
✓ Frontend React/TypeScript do explorer com workspaces de grafo, SPARQL, ontology e memória — `explorer/src/App.tsx` · `ExploreWorkspaceTabs`

### sentrux/sentrux — descartar

- Código: 297 arquivos, 48 KB; linguagens: rs 120 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: o zylos não tem fase de visualização de qualidade de código nem de análise estrutural de repositórios. O único ponto de tangência é o servidor MCP embutido, mas o plano já cobre MCP completo (27A, 37.16). Poderia, no máximo, inspirar métricas de saúde para o item 34.2, mas é tangencial.
- Já no plano: não

✓ Motor de análise estrutural que varre o filesystem, conta linhas com tokei, parseia com tree-sitter e constrói três grafos de dependência (import, call, inherit) — `sentrux-core/src/analysis/mod.rs` · `entry_points`
✓ Cálculo de métricas de saúde de código: acoplamento estrutural, dependências cíclicas, detecção de god-files, complexidade ciclomática e score de qualidade — `sentrux-core/src/metrics/mod.rs` · `compute_health`
✓ Detecta god-files por fan-out e hotspots por fan-in com limiares por linguagem, excluindo package-index e fundações estáveis (instabilidade < 0.15) — `sentrux-core/src/metrics/mod.rs` · `detect_god_files`
✓ Motor de layout que transforma árvores de arquivos em retângulos posicionados (treemap squarificado ou blueprint em grade) com roteamento de arestas paralelizado via rayon::join — `sentrux-core/src/layout/mod.rs` · `compute_layout_from_snapshot`
✓ Pipeline de renderização puramente funcional sobre egui, com trait para backends alternativos e minimap, heat overlay e badges — `sentrux-core/src/renderer/mod.rs` · `render_frame`
✓ Aplicação egui/eframe com threads de fundo (scanner, layout, watcher) orquestradas por canais crossbeam e token de cancelamento de scan — `sentrux-core/src/app/mod.rs` · `SentruxApp`
✓ Servidor MCP embutido no app para expor as ferramentas de análise, com handlers e registry — `sentrux-core/src/app/mcp_server/mod.rs` · `McpState`
✗ Distribuição como plugin do Claude (marketplace) com skills e .mcp.json, além de plugins tree-sitter por linguagem com queries tags.scm — `claude-plugin/.claude-plugin/plugin.json` · `SKILL.md`

### shadcn/improve — descartar

- Código: 10 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada — o conteúdo é metodologia em texto para o Claude Code (skill 'improve'), sem implementação reaproveitável. O tema já está coberto pelo F37 (laço do agente 37.3, skills 37.12) e pelo item 34.18 (laço de melhoria do próprio harness com portão).
- Já no plano: 34.18, 37.3, 37.12

✓ Repositório sem nenhum arquivo de código (0 bytes em linguagens); a árvore contém só Markdown, JSON de plugin e um exemplo em Markdown — `README.md` · `improve`
✓ Metadados de marketplace de plugin Claude, não lógica de agente — `.claude-plugin/marketplace.json` · `plugin`
✓ Licença MIT, mas sem trecho de código aproveitável — `LICENSE.md` · `MIT`
✗ Referências são documentos de método (playbook de auditoria), não implementações executáveis — `skills/improve/references/audit-playbook.md` · `playbook`
✗ Exemplo é documentação de resolução de configuração em texto, não código compilável — `examples/001-extract-shadow-config-resolution.md` · `SKILL.md`

### stackblitz-labs/bolt.diy — descartar

- Código: 796 arquivos, 7 KB; linguagens: ts 321 arq., tsx 189 arq., sh 6 arq., mjs 5 arq., js 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Praticamente nada: a execução é WebContainer no navegador (StackBlitz, serviço fechado), o cockpit é React e o zylos usa Leptos, e o MCP/aprovação de ferramentas já tem fases próprias em Rust (F17, F23, F27). No máximo inspiração de UX na bandeja de aprovação de ferramentas.
- Já no plano: F17 (executores), F23 (cockpit), F27 (MCP/ACP), 15.x (aprovações)

✓ Inicializa o WebContainer do StackBlitz no navegador para rodar o projeto gerado e encaminha erros de preview ao workbench — `app/lib/webcontainer/index.ts` · `WebContainer.boot`
✓ Sistema de otimização de desempenho com monitor de métricas, prefetch por hover e atualizações de DOM em lote — `app/lib/performance/index.ts` · `BatchedDOMUpdater`
✓ Otimizações de streaming (throttle por frame, memoização de blocos, medição de render) para o editor CodeMirror — `app/lib/performance/index.ts` · `streamingOptimizer`
✓ Handler de requisições do servidor para deploy em Cloudflare Workers via React Router — `workers/app.ts` · `createRequestHandler`
✓ Painel de configurações com abas configuráveis (provedores locais, MCP, GitHub, GitLab, Netlify, Vercel, Supabase) e helpers de visibilidade/ordenação de abas — `app/components/@settings/utils/tab-helpers.ts` · `getVisibleTabs`
✓ Biblioteca de componentes de UI genérica (botões, diálogos, tabs, tooltips) reexportada de um barrel único — `app/components/ui/index.ts` · `TabsWithSlider`
✓ Árvore contém componentes de chat com ferramentas MCP e bandeja de aprovação de ferramentas, mas apenas na camada React do navegador — `app/components/chat/ToolApprovalTray.tsx` · `ToolApprovalTray`

### sudokar/openspec-plus — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore não contém nenhum arquivo de código-fonte (sem .rs, .py, .ts etc.); só Markdown, YAML e imagens — `openspec/config.yaml` · `não há símbolos de código no trecho — nenhum arquivo de código foi encontrado`
✗ As skills são apenas documentos de prompt em Markdown, ex. um prompt de implementador e um de revisor de qualidade — `skills/openspec-plus-apply/implementer-prompt.md` · `code-quality-reviewer-prompt.md e implementer-prompt.md aparecem como arquivos Markdown, não como funções/structs`
✗ Pacote se organiza como skills de fluxo de trabalho (proposal, spec, design, tasks, tdd, apply), cada uma só com SKILL.md — `skills/openspec-plus-tdd/SKILL.md` · `SKILL.md (conteúdo não é código executável)`
✗ Configuração da extensão em YAML declarativo, não lógica — `openspec/.plus/config.yaml` · `config.yaml (sem símbolos de código)`
✗ Metadados do projeto: licença MIT, CHANGELOG, VERSION, banner — sem implementação — `LICENSE` · `MIT (texto de licença, sem símbolos)`
✗ O resumo explicita: 'Linguagens (bytes de código): nenhuma' e '(nenhum arquivo de código encontrado)' — `README.md` · `não aplicável`

### uditakhourii/adhd — descartar

- Código: 54 arquivos, 37 KB; linguagens: ts 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código reaproveitável (TypeScript, dependente do SDK do Claude). No máximo, a lista de frames de pensamento divergente em src/packs/core.ts e a estrutura divergir/pontuar/agrupar/profundizar serviriam de inspiração textual para um prompt/skill do zylos (algo como 37.9 ou 34.22), mas o plano já cobre conselho de modelo forte e planejador forte/executante barato.
- Já no plano: parcialmente coberto por 37.9 (conselheiro), 34.22 (modelo forte planeja, barato executa) e 34.11 (conselho multiprovedor); nada deste mecanismo específico está no plano

✓ Motor de geração divergente: fan-out de branches paralelos por frames cognitivos com p-limit e Promise.allSettled, sem crítico durante a divergência — `src/engine.ts` · `run`
✓ Passo de reframe que remove âncoras incidentais do problema antes do fan-out, mantendo restrições reais — `src/engine.ts` · `reframeProblem`
✓ Critic com modelo separado e pesos fixos novelty/viability/fit (0.35/0.4/0.25) para pontuar ideias — `src/engine.ts` · `scoreIdeas`
✓ Packs de frames selecionáveis por nome com viés para tags de engenharia e pelo menos um wildcard embaralhado (Fisher-Yates) — `src/frames.ts` · `selectFrames`
✓ Chamadas LLM via Claude Agent SDK query() sem ferramentas, com parser JSON que remove cercas e valida com Zod — `src/llm.ts` · `parseJSON`
✓ Profundização recursiva das top-K ideias com subideias filhas ligadas por parentId — `src/engine.ts` · `deepenIdea`
✓ Renderer de terminal com agrupamento por cluster, shortlist, traps e provação final — `src/render.ts` · `renderText`
✓ CLI Node com flags --frames/--ideas/--top/--concurrency/--pack e saída --json — `src/cli.ts` · `parse`

### volcengine/openviking — descartar

- Código: 8314 arquivos, 94 KB; linguagens: py 1261 arq., ts 836 arq., tsx 664 arq., rs 244 arq., sh 49 arq.; licença detectada: AGPL (modelo: AGPL-3.0)
- Serve ao zylos: Nada direto: a licença AGPL impede assimilação e o núcleo do produto é Python (o Rust é só CLI/TUI/bindings). As ideias (memória como filesystem, agregação de score por item, decaimento temporal) já têm equivalentes ou alternativas no F22 e 34.20 do plano.
- Já no plano: F22 (22.1-22.8), 34.20, 37.2, 27.2

✓ Implementa um filesystem agregado em Rust com plugins (MemFS, KVFS, QueueFS) montáveis e registry de plugins, consumido in-process — `crates/ragfs/src/lib.rs` · `PluginRegistry`
✓ Fornece bindings PyO3 que embutem o engine ragfs no processo Python, sem servidor HTTP, com exceções compartilhadas com openviking.storage.errors — `crates/ragfs-python/src/lib.rs` · `RAGFSBindingClient`
✓ CLI em Rust (clap) com saída table/json, busca de itens com filtro JSON, agregação de score (max\|sum) e search-as-item que agrupa chunks por item raiz — `crates/ov_cli/src/cli/mod.rs` · `ItemSearchArgs`
✓ CLI tem comando de privacidade próprio e o core Rust tem matcher e extrator de dados sensíveis — `crates/ragfs/src/lib.rs` · `privacy_matcher`
✓ CLI tem gate de idioma antes de rodar comandos, com prompt interativo e saída em modo não interativo — `crates/ov_cli/src/app/mod.rs` · `ensure_language_selected_before_command`
✓ TUI em Rust para navegar a árvore de contexto (viking://), ler conteúdo, abstract/overview e pré-visualizar imagens — `crates/ov_cli/src/tui/app.rs` · `load_pending_image`
✓ Suporte a decaimento temporal de eventos protegido no CLI (parse_event_time_decay_protection com limite de duração) — `crates/ov_cli/src/cli/mod.rs` · `parse_event_time_decay_protection`
✓ Política global de usuário com erros tipados expostos ao Python (GlobalPolicyError, código de schema não suportado) — `crates/ragfs-python/src/lib.rs` · `PyUserGlobalPolicy`

### voltagent/awesome-design-md — descartar

- Código: 223 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ O conteúdo principal são pares de documentos DESIGN.md por marca de terceiros (airbnb, apple, stripe, etc.), nada executável — `design-md/stripe/DESIGN.md` · `DESIGN.md`
✗ A árvore contém somente arquivos Markdown e de configuração de repositório, sem qualquer código-fonte (bytes de código: nenhuma) — `README.md` · `README`
✗ Cada pasta de marca traz no máximo um par DESIGN.md/README.md; não há Cargo.toml, crates, src ou testes em toda a árvore — `design-md/voltagent/DESIGN.md` · `DESIGN.md`
✗ O repositório existe para aceitar pedidos de novos 'design-md' via template de issue, confirmando que é uma coleção de documentos, não um projeto de software — `.github/ISSUE_TEMPLATE/design-md-request.yml` · `design-md-request`
✗ Não há licença de código relevante além do MIT cobrindo os documentos; nenhum símbolo de função/struct existe no repositório — `LICENSE` · `LICENSE`
✗ O arquivo de contribuição rege apenas como submeter documentos de design, não código — `CONTRIBUTING.md` · `CONTRIBUTING.md`

### walkinglabs/awesome-harness-engineering — descartar

- Código: 8 arquivos, 0 KB; linguagens: nenhuma; licença detectada: LICENSE:  Creative Commons Legal Code (modelo: Creative Commons Legal Code (não é licença de código))
- Serve ao zylos: nada
- Já no plano: não

✓ Conteúdo limitado a um plano de taxonomia do README, não a implementações — `docs/plans/2026-08-19-readme-taxonomy-design.md` · `taxonomy`
✓ Recursos históricos são referências externas, não código executável — `historical-resources.md` · `resources`
✗ Repositório sem bytes de código em nenhuma linguagem de programação; todos os 8 arquivos são documentação ou metadados — `README.md` · `README`
✗ Único workflow é de checagem de links, não de build, teste ou execução — `.github/workflows/link-check.yml` · `link-check`
✗ Não há crates, pacotes ou fontes; apenas guias de contribuição — `CONTRIBUTING.md` · `CONTRIBUTING`

### winfunc/opcode — descartar

- Código: 238 arquivos, 45 KB; linguagens: tsx 90 arq., ts 35 arq., rs 20 arq., sh 1 arq.; licença detectada: AGPL (modelo: AGPL)
- Serve ao zylos: Pouco: é uma casca React/Tauri sobre o binário do Claude Code, enquanto o zylos tem cockpit próprio em Leptos e agentes próprios. Apenas conceitos (checkpoints de sessão, registro de processos vivos, importação de agentes do GitHub) já aparecem no plano (F19, 37.5, 37.13).
- Já no plano: F19 (app desktop), 37.5 (checkpoints e voltar atrás), 37.13 (subagentes declarados), 37.16 (cliente MCP), 34.2/34.3 (coordenação e rastro)

✓ Spawn do CLI claude como processo filho com captura de saída em tempo real e cancelamento de execução — `src-tauri/src/commands/claude.rs` · `execute_claude_code`
✓ Registro de processos vivos com estado compartilhado via Mutex para listar e matar sessões — `src-tauri/src/process/registry.rs` · `ProcessRegistryState`
✓ Agentes definidos em JSON com import/export e importação direta do GitHub, executados com métricas por run — `src-tauri/src/commands/agents.rs` · `import_agent_from_github`
✓ Comandos MCP de gerenciamento e um servidor MCP embutido (mcp_serve) — `src-tauri/src/commands/mcp.rs` · `mcp_serve`
✓ Métricas de uso agregadas por data e por sessão lidas do SQLite — `src-tauri/src/commands/usage.rs` · `get_usage_by_date_range`
✓ Frontend React de 90 arquivos TSX que apenas consome os comandos Tauri; modo web adaptado por apiAdapter — `src/lib/apiAdapter.ts` · `initializeWebMode`
✓ Telemetria PostHog com consentimento e sanitização de PII embutida no app — `src/lib/analytics/index.ts` · `sanitizeProperties`
✗ Checkpoints de sessão: criação, restauração, fork e diff de checkpoints — `src-tauri/src/checkpoint/manager.rs` · `CheckpointState`
