# Catálogo — lote 026

Triagem curta lida no código (clone raso). Rascunho por um modelo barato; as âncoras (arquivo e símbolo) foram conferidas automaticamente contra o clone: ✓ = arquivo existe e o símbolo aparece nele; ✗ = não conferiu (fato mantido só como indício).

**Vereditos:** analisar a fundo 1 · garimpar 9 · descartar 40 · tempo do lote: 6 min

| # | repositório | veredito | motivo |
|---|---|---|---|
| 1 | [infinri/writ](https://github.com/infinri/writ) | analisar a fundo | Código Rust real e maduro de contenção de processos (cgroups/bwrap), clock confiável com detecção de rollback e aprovação humana via passkeys WebAuthn — mecanismos concretos que o plano não cobre por completo. |
| 2 | [iansmith/ticket-plugin](https://github.com/iansmith/ticket-plugin) | garimpar | Maioria é skills em Markdown, mas o router em Go tem código real de proxy de LLM com medição de tokens/custo por ticket que vale como referência para o gateway do zylos. |
| 3 | [ibrhmyi/coworker](https://github.com/ibrhmyi/coworker) | garimpar | CLI TS real e testada que orquestra o Claude Code via MCP (submit/iterate/wait sobre tarefas SQLite), com túnel Cloudflare e serviço launchd/systemd; é CoW em TypeScript, não Rust, mas tem mecanismos pontuais que o plano cobre parcialmente. |
| 4 | [iii-hq/iii](https://github.com/iii-hq/iii) | garimpar | Motor real de funções/triggers/workers em Rust (compose daemon, linguagem de filtros com índice persistente, contrato de sandbox) de altíssima qualidade, mas sob Elastic License 2.0 — só garimpar ideias/arquitetura, nunca código. |
| 5 | [ikamensh/kodo](https://github.com/ikamensh/kodo) | garimpar | Código Python real e bem testado de orquestração multiprovedor e benchmark SWE-bench, mas é Python (não Rust) e os mecanismos centrais já têm equivalentes no plano. |
| 6 | [ilang-ai/mem-forever](https://github.com/ilang-ai/mem-forever) | garimpar | Código Python real e testado de memória do agente baseada em repositório git (ledger de segredos com unlock/OTP, revisão de handoff contra baseline, varredura de chaves), mecanismos úteis mas em Python/arquivo-texto, não Rust |
| 7 | [infisical/agent-vault](https://github.com/infisical/agent-vault) | garimpar | Código Go real e maduro de cofre de credenciais para agentes com injeção via proxy MITM transparente e isolamento em contêiner — mecanismo concreto que o plano do zylos só cobre parcialmente no 16.5. |
| 8 | [iris-eval/mcp-server](https://github.com/iris-eval/mcp-server) | garimpar | Motor de avaliação de agentes real e maduro (regras determinísticas, veredicto com base e incerteza, juiz LLM com orçamento diário, portão de CI), mas em TypeScript — serve como referência de design, não como código a portar direto. |
| 9 | [itsuzef/goalkeeper](https://github.com/itsuzef/goalkeeper) | garimpar | Mecânica de estado de metas bem implementada e testada em Python (contrato, juiz com token de uso único, recibo de veredito, needs_human/park) que oferece ideias concretas para aprovação e coordenador do zylos, mas não é Rust nem reaproveitável direto. |
| 10 | [izll/agent-session-manager-desktop](https://github.com/izll/agent-session-manager-desktop) | garimpar | App desktop Go/Wails maduro para gerenciar sessões de agentes CLI (Claude/Codex/Gemini) via tmux/PTY, com acesso por celular via Tailscale e helper remoto por SSH — mecanismos concretos e reaproveitáveis, mas em Go e centrados em sessões de terminal, não orquestração de agentes. |
| 11 | [hysteam/dify](https://github.com/hysteam/dify) | descartar | Monolito enorme (TSX/Python) cujos trechos mostram apenas um proxy de dev em Hono e scaffolding de UI/skills; nada de orquestração de agentes reaproveitável e em Python/TS, não Rust. |
| 12 | [iamdxcom/dx-guard](https://github.com/iamdxcom/dx-guard) | descartar | Hook bash único para Claude Code que consulta OSV.dev em instalações npm/pip — ideia boa, mas já coberta pelo plano (35.11 quarentena de dependências, 32.9 integridade, 26.2 auditoria) e sem código Rust reaproveitável. |
| 13 | [ice-ice-bear/harnesskit](https://github.com/ice-ice-bear/harnesskit) | descartar | Coleção de hooks/skills em bash para plugin do Claude Code (JS/Python); nada em Rust nem mecanismo que o plano zylos ainda não cubra com mais profundidade. |
| 14 | [icxcnikaanon/claude-vitals](https://github.com/icxcnikaanon/claude-vitals) | descartar | Plugin de statusbar para o Claude Code em TypeScript (renderização de barra de contexto/custo/git), sem relação com agentes, gateway, sandbox ou qualquer peira do zylos. |
| 15 | [idiomaticrefactoring/lintconfig](https://github.com/idiomaticrefactoring/lintconfig) | descartar | Conjunto de scripts Python de web scraping que gera JSONs de regras de linters (Biome, ESLint, PMD, RuboCop, clang-tidy, cppcheck) empacotados como skill do Claude; não é Rust, não tem mecanismo de agentes/orquestração e é tangente ao zylos. |
| 16 | [ido4-dev/ido4shape](https://github.com/ido4-dev/ido4shape) | descartar | Plugin de skills/hooks em Markdown e shell para Claude Code/Cowork, sem código Rust nem mecanismo reaproveitável ao núcleo do zylos. |
| 17 | [ido4-dev/ido4specs](https://github.com/ido4-dev/ido4specs) | descartar | É um plugin Claude Code de especificações (skills em Markdown, validadores JS empacotados de npm e scripts shell de diagnóstico/release), sem mecanismo de orquestração de agentes reaproveitável para o projeto Rust. |
| 18 | [idodekerobo/draft-cli-plugin](https://github.com/idodekerobo/draft-cli-plugin) | descartar | Plugin em shell/TS/Python de injeção de contexto para CLIs de terceiros (Claude Code, Codex, Cursor), sem Rust e sem mecanismo que o plano não cubra. |
| 19 | [igorganapolsky/thumbgate](https://github.com/igorganapolsky/thumbgate) | descartar | Projeto JS/Node de hooks de governança para Claude Code e afins, sem Rust, com mecanismos que o plano zylos já cobre melhor nas fases de governança e injeção. |
| 20 | [ihlamury/design-drift](https://github.com/ihlamury/design-drift) | descartar | Sem nenhum código real: é só um pacote de skills/docs em Markdown (guia de design de marcas) para Claude, nada executável em Rust. |
| 21 | [ilang-ai/autocode](https://github.com/ilang-ai/autocode) | descartar | É um plugin Python de skills/persona/markdown para agentes externos (Claude Code etc.), sem mecanismo de orquestração Rust reaproveitável; a decisão determinística f_v5 é trivialemente reimplementável e a ideia já está coberta pelo plano. |
| 22 | [ilang-ai/imprint](https://github.com/ilang-ai/imprint) | descartar | Sem nenhum código: 0 bytes, apenas JSONs de manifesto, skills em Markdown e um dataset JSONL; nada executável para o zylos reaproveitar. |
| 23 | [im-zhong/zac](https://github.com/im-zhong/zac) | descartar | Pequeno plugin Python (21 arquivos, 15 KB) que orquestra sessões do Claude Code via hooks Stop/StopFailure e `claude --bg`; é cola específica de Claude Code, sem mecanismo reaproveitável que o plano não cubra. |
| 24 | [imbad0202/experiment-agent](https://github.com/imbad0202/experiment-agent) | descartar | Toolkit Python de disciplina de release e protocolo de estudos acadêmicos (CC BY-NC 4.0), sem código Rust de agentes/orquestração; nada reaproveitável ao zylos |
| 25 | [immersa-co/marcopolo-plugin](https://github.com/immersa-co/marcopolo-plugin) | descartar | Repositório sem nenhum código (0 KB de código, 22 arquivos de Markdown/config apenas): é um plugin de skills/documentação para o serviço Marcopolo, sem mecanismo implementado a julgar. |
| 26 | [imsaif/design-with-claude](https://github.com/imsaif/design-with-claude) | descartar | É um servidor MCP em TypeScript de ferramentas de design de UI (paleta, tipografia, formulários) com SaaS de gating/telemetria; não tem relação com agentes, orquestração ou qualquer mecânica do zylos. |
| 27 | [imsaif/gist](https://github.com/imsaif/gist) | descartar | Produto web Next.js/TypeScript para gerar e auditar arquivos llms.gist (contexto de produto para agentes de código), sem relação com orquestração Rust de agentes do zylos |
| 28 | [incident-io/skills](https://github.com/incident-io/skills) | descartar | Repositório sem código real: são apenas arquivos Markdown de skills, JSONs de configuração de plugins (Claude/Codex/Antigravity/Copilot) e hooks de telemetria; nada compilável nem mecanismo reaproveitável, e o plano já cobre skills (37.12, 34.9). |
| 29 | [inkbox-ai/inkbox](https://github.com/inkbox-ai/inkbox) | descartar | É SDK/CLI cliente de um serviço SaaS de comunicação (email, SMS, telefone, iMessage, vault) para agentes — não contém orquestração, gateway nem lógica de agentes; só chamadas HTTP a uma API de terceiros. |
| 30 | [insertkoinio/koin-migration](https://github.com/insertkoinio/koin-migration) | descartar | Repositório de documentação/skills em Markdown para migração de DI no Koin (Kotlin/Android), sem código de agentes executável — nada aproveitável ao zylos. |
| 31 | [insforge/insforge-skills](https://github.com/insforge/insforge-skills) | descartar | Repositório só de documentação/markdown (skills para o backend Insforge), zero bytes de código, sem mecanismo reaproveitável em Rust para o zylos. |
| 32 | [insideout-ai/make-it-work](https://github.com/insideout-ai/make-it-work) | descartar | Plugin/avaliador em shell e JavaScript para o Claude Code (skills, fixtures e graders de transcript); nada em Rust e nenhum mecanismo que o plano do zylos já não cubra. |
| 33 | [instrument/instrument-sans](https://github.com/instrument/instrument-sans) | descartar | Repositório de fontes tipográficas (Instrument Sans), sem nenhum código executável — nada relacionado a agentes ou ao zylos. |
| 34 | [internscience/mlevolve](https://github.com/internscience/mlevolve) | descartar | Agente Python de competições de ML (estilo MLE-bench) com busca em árvore de soluções; domínio, linguagem e mecanismos não aproveitáveis pelo zylos em Rust. |
| 35 | [intgworld/claude-code-flow](https://github.com/intgworld/claude-code-flow) | descartar | Orquestrador TypeScript/Deno genérico com muitos módulos mas pouca profundidade real; tudo que há de concreto já está coberto por fases do plano do zylos. |
| 36 | [into-the-intraverse/claude-perfectionist](https://github.com/into-the-intraverse/claude-perfectionist) | descartar | É um plugin de prompt/skill para o Claude Code (markdown + um hook PowerShell), sem código Rust ou mecanismo reaproveitável; o zylos já cobre skills e hooks nas fases 37.3 e 37.12. |
| 37 | [invoke-ai/invokeai](https://github.com/invoke-ai/invokeai) | descartar | É um estúdio de geração de imagens com difusão (Python/React), não um agente de IA nem orquestrador; nada mecanicamente reaproveitável ao núcleo Rust do zylos. |
| 38 | [ironyjk/counsel-frameworks](https://github.com/ironyjk/counsel-frameworks) | descartar | Repositório sem nenhum código executável: é só um pacote de documentos Markdown (skills/prompts de terapias psicológicas para o Claude), nada em Rust nem mecânica de agentes. |
| 39 | [ironyjk/howtotalk](https://github.com/ironyjk/howtotalk) | descartar | Pacote só de skills em Markdown (14 pastas de documentos) com um instalador shell; nenhum código executável de agentes ou mecanismo reaproveitável. |
| 40 | [ironyjk/learning-framework](https://github.com/ironyjk/learning-framework) | descartar | Repositório sem código: apenas Markdown de skills de estudo (Claude skills de aprendizado), nenhum arquivo executável e nenhum trecho de código para citar. |
| 41 | [ironyjk/parenting-frameworks](https://github.com/ironyjk/parenting-frameworks) | descartar | Não há nenhum código real: 46 arquivos são apenas Markdown/JSON de documentação (skills de conteúdo sobre parentalidade), sem nenhuma linha executável em qualquer linguagem. |
| 42 | [ironyjk/strategy-frameworks](https://github.com/ironyjk/strategy-frameworks) | descartar | Não é código funcional: é só coleção de arquivos Markdown de frameworks de estratégia de negócio (SKILL.md) com scripts de instalação/atualização em shell, nada aplicável ao zylos. |
| 43 | [irtezaasadrizvi/claude-human-review](https://github.com/irtezaasadrizvi/claude-human-review) | descartar | Plugin Python/bash para Claude Code que força revisão humana pós-edição via hooks, snapshot e undo; mecanismo útil, mas Python e já coberto pelo plano (F15/F37) — nada reaproveitável como código Rust. |
| 44 | [ismailnakkar/challenger-plugin](https://github.com/ismailnakkar/challenger-plugin) | descartar | Não há código real: são 19 arquivos, todos Markdown/JSON de configuração (prompts de agentes e skills para Claude Code), sem nenhum byte de código e sem licença. |
| 45 | [itential/builder-skills](https://github.com/itential/builder-skills) | descartar | Pacote de skills em Markdown/JSON específico da plataforma Itential (automação de rede), sem mecanismo genérico de orquestração reutilizável em Rust; só há scripts Python auxiliares de domínio e de CI do próprio repositório. |
| 46 | [its-animay/claude-project-context-manager](https://github.com/its-animay/claude-project-context-manager) | descartar | Repositório sem nenhum código real: são apenas 5 arquivos de configuração/documentação Markdown de plugin Claude (agents, hooks, skills), com zero bytes de código em qualquer linguagem. |
| 47 | [itseffi/agentic-os](https://github.com/itseffi/agentic-os) | descartar | Repositório de markdown/prompts pessoais (skills, workflows, tutoriais) com um único servidor MCP Python de tarefas em Markdown; nada reaproveitável em Rust para o zylos. |
| 48 | [itsual/agentic---gen-ai](https://github.com/itsual/agentic---gen-ai) | descartar | Não há código algum: apenas LICENSE e README.md, sem nenhum trecho de código para avaliar. |
| 49 | [iurykrieger/claude-bedrock](https://github.com/iurykrieger/claude-bedrock) | descartar | Plugin Claude Code para Obsidian (segundo cérebro) em Markdown/TSX de landing page; o único código real é um hook Python de reporte de erros, sem mecanismo aproveitável pelo zylos. |
| 50 | [izll/agent-session-manager](https://github.com/izll/agent-session-manager) | descartar | TUI em Go (bubbletea) para gerenciar sessões de agentes externos em tmux/psmux; não é Rust e não traz mecanismo reaproveitável que o plano não cubra. |

## Detalhe por repositório

### infinri/writ — analisar a fundo

- Código: 1792 arquivos, 198 KB; linguagens: py 270 arq., rs 166 arq., sh 83 arq., go 21 arq., mjs 9 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O crate containment (cgroups + bubblewrap + launcher systemd) preenche a lacuna do F17/32.5 no Linux, que cobre Landlock mas não contenção por cgroup com kill verificado. O clock confiável com rollback detectado serviria ao 35.1/32.4 (recibos e idempotência). O canal de aprovação por passkey WebAuthn é alternativa concreta ao 15.8/35.3 para aprovação fora do cockpit.
- Já no plano: Parcialmente: F15 (15.1-15.9) cobre aprovação única, F17/32.5 cobrem sandbox nativo (Landlock/Seatbelt/Job Object) e 35.4 cobre assinatura Ed25519; mas cgroups+bwrap com kill verificado, clock confiável antirrollback e passkeys WebAuthn não aparecem no índice.

✓ Broker de autorização que re-decide no momento do uso, emite permits com MAC/expiry/fingerprint e consome grants de aprovação de forma atômica e de uso único — `broker/src/lib.rs` · `GrantService`
✓ Contenção de jobs em Linux com launcher root por conexão systemd, delegação de subtree de cgroups, bubblewrap com perfil próprio e verificação de resíduo por launch — `containment/src/lib.rs` · `cgroup`
✓ Portão de kill que nunca é fechado antes de um kill verificado, com pipe de descritores (F_DUPFD_CLOEXEC, dup2 para 3 e 4) e verificação de pid por kuid e imagem fixada — `containment/src/lib.rs` · `fdplan`
✓ Clock confiável local com marca d'água alta persistida (CLOCK_BOOTTIME) que recusa inicialização com rollback de relógio não reconhecido pelo operador — `approval-server/src/main.rs` · `HostClock`
✓ Servidor de aprovação local que exige passkeys WebAuthn (webauthn-rs) com RP id localhost, origem fixa, tokens CSRF, CSP restritiva e sessões de leitura de no máximo 15 minutos — `approval/src/lib.rs` · `PasskeyVerifier`
✓ Encerramento gracioso limitado em dois sinais: para de aceitar trabalho respondendo 503, drena por --drain-seconds, segunda sinalização sai com status 4 e prazo rígido com status 5 — `approval-server/src/main.rs` · `stop_accepting_work`
✓ Configuração de entry point que recusa qualquer valor faltante, repetido ou inválido antes de abrir o ledger ou bindar socket, sem variáveis de ambiente nem arquivo de configuração — `approval-server/src/lib.rs` · `ServerConfig`
✓ Executor de processo com gate de ciclo de vida entre spawn de filhos e mudanças de lock de posse, além de sandbox de processo local não contido — `broker/src/lib.rs` · `LocalProcessSandbox`

### iansmith/ticket-plugin — garimpar

- Código: 169 arquivos, 49 KB; linguagens: go 12 arq., sh 11 arq., py 11 arq.; licença detectada: LICENSE: Creative Commons Attribution-ShareAlike 4.0 International  (modelo: CC-BY-SA-4.0 (LICENSE) — o router é código do mesmo repositório; copiar código exato contaminaria o zylos, serve só como referência de design)
- Serve ao zylos: O padrão do router (encaminhar antes de medir, contabilidade unpriced, custo por ticket/run com tabela de preços assinada por SHA-256) é referência direta para o rate_limit e a contabilização de gasto do gateway (itens 16.7 e 35.2). O restante do repositório é um plugin de skills para Claude Code, sem código reaproveitável em Rust.
- Já no plano: 16.7 (cotas por tenant), 35.2 (gasto aprovado e contabilizado em código), 25.2 (eficiência de tokens)

✓ Proxy reverso de LLM que encaminha a resposta ao cliente antes de medir, com recover que registra falhas de medição como unpriced sem quebrar o tráfego — `router/main.go` · `meterHandler`
✓ Extrai usage de tokens de respostas SSE e JSON, decomprimindo o corpo capturado por Content-Encoding — `router/main.go` · `UsageFromSSE`
✓ Medidor concorrente-seguro que agrega requisições, tokens e USD por prefix/run/ticket/tier/model, separando registros de modelos sem preço — `router/meter.go` · `Meter`
✓ Agrega custo por ticket e por tier a partir de um seletor (prefix, run) — `router/meter.go` · `AggregatesByTicket`
✓ Tabela de preços carregada de TOML embutido ou caminho override, com SHA-256 divulgado e cálculo de custo por modelo — `router/prices.go` · `PriceTable`
✓ Rota /spend que expõe gasto em USD como porcentagem de um orçamento mensal fixado em constante — `router/budget.go` · `formatSpendDisplay`
✓ Atribuição run→ticket por tags resolvidas de cabeçalhos via mapa mutável com rota /tag — `router/tagmap.go` · `TagMap`
✗ Testes com fixtures de respostas reais capturadas, incluindo stream SSE — `router/testdata/response_stream.sse` · `response_stream.sse`

### ibrhmyi/coworker — garimpar

- Código: 78 arquivos, 41 KB; linguagens: ts 32 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco diretamente: é TypeScript e espelha itens já planejados (daemon F20, doutor 17.8/27.14, MCP servidor 27.1-27.6). Vale garimpar as ideias de verificação pós-instalação do serviço com leitura de log na falha, marcação de tarefas órfãs no doctor e o contrato de resumo em três níveis (oneline/paragraph/full) para o histórico de execuções.
- Já no plano: F20 (20.1, 20.3), 17.8/27.14 (doutor), 27.1-27.6 (servidor MCP), 34.2 (tarefas órfãs/regressão), 35.3 (pedidos tipados ao humano, parcialmente)

✓ CLI com comandos init/start/setup/history/show/doctor/install-service e modo stdio do servidor MCP — `src/index.ts` · `startStdioServer`
✓ Ferramentas MCP separadas por arquivo: get, iterate, list, state, submit, wait — `src/server/tools/wait.ts` · `wait`
✓ Persistência de tarefas em SQLite com criação, atualização e limpeza de tarefas órfãs — `src/core/store.ts` · `markOrphanedTasks`
✓ Dispatcher que submete, itera e espera tarefas rodando o Claude Code como subprocesso — `src/core/dispatcher.ts` · `submitTask`
✓ Resumo de resultado com caminho heurístico e parse de resposta LLM — `src/core/summary.ts` · `buildHeuristicSummary`
✓ Instalação como serviço de sistema gerando plist launchd e unit systemd com verificação pós-instalação de PID — `src/cli/service.ts` · `generateSystemdUnit`
✓ Diagnóstico de saúde com saída JSON máquina (healthy, checks, severities) — `src/cli/doctor.ts` · `doctor`
✓ Túnel Cloudflare (quick e named) expondo o servidor MCP para conectores externos — `src/server/tunnel.ts` · `startTunnel`

### iii-hq/iii — garimpar

- Código: 4289 arquivos, 159 KB; linguagens: rs 292 arq., tsx 255 arq., ts 238 arq., py 81 arq., go 67 arq.; licença detectada: LICENSE.spdx: SPDXVersion: SPDX-2.3 DataLicense: CC0-1.0 (modelo: Elastic License 2.0 (headers em todos os arquivos; LICENSE.spdx declara CC0-1.0 só para os metadados SPDX, não para o código))
- Serve ao zylos: O iii-filter (linguagem total + FilterIndex indexado e persistente) é referência direta para o avaliador de condições do SOAR (21.1) e para filtros de eventos/gatilhos (34.12); o padrão de daemon-como-worker com namespace, readiness por baseline e colisão fatal informa o F20 (daemon) e o F31 (projetos/coordenador); o gate de drift de docs de CLI serve ao acabamento do zylos-cli. A licença Elastic 2.0 impede copiar código — só estudar desenhos.
- Já no plano: parcial: 21.1 (avaliador de condições SOAR), 34.12 (gatilhos por evento), F20 (daemon/supervisor) e 27.x (workers/funções) cobrem as funções equivalentes, mas nenhum item cobre o mecanismo de índice de muitos filtros (FilterIndex) nem o gate de drift de docs de CLI

✓ Daemon compose que valida projeto offline, resolve grafo de dependências, supervisiona filhos e adota processos sobreviventes de restart, com readiness por baseline de workers registrados no engine — `crates/iii-compose/src/engine.rs` · `ReadinessBaseline`
✓ Resolução declarativa de modo do engine (gerenciado vs externo) com precedência --engine > III_URL > arquivo, separando parsing de execução via plan() testável — `crates/iii-compose/src/lib.rs` · `resolve_engine_mode`
✓ CLI de compose que separa resolução de argumentos da execução, rejeitando combinações de flags incompletas antes de tocar socket — `crates/iii-compose/src/cli.rs` · `ComposeCommand`
✓ Linguagem de filtros pequena, total e sem efeitos colaterais (estilo MongoDB $eq/$in/$or) para rotear eventos a observers, com limites de profundidade e vetores de conformidade compartilhados entre engine e SDKs — `crates/iii-filter/src/lib.rs` · `Filter::parse`
✓ Índice de muitos filtros por condições de igualdade (path -> valor -> filtros) com custo O(log n) por candidato, persistente e clone O(1) por estrutura compartilhada — mecanismo para avaliar centenas de condições contra um documento — `crates/iii-filter/src/index.rs` · `FilterIndex::matches`
✓ Contrato de sandbox com testes de paridade de wire, auth com escopo e códigos de erro versionados em fixtures JSON — `crates/iii-sandbox-contract/src/operations.rs` · `operations`
✓ Geração de docs de CLI direto da árvore clap com gate de drift no CI (regenera e falha se diff) — `crates/iii-clap-docs/src/lib.rs` · `render_mdx`
✓ Daemon connecta como worker comum ao engine via SDK, registrando-se por namespace e detectando colisão de registro duplicado como erro fatal — `crates/iii-compose/src/engine.rs` · `fetch_config`

### ikamensh/kodo — garimpar

- Código: 316 arquivos, 82 KB; linguagens: py 124 arq., sh 1 arq., js 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: As ideias de timeout adaptativo por atividade (idle vs teto máximo) e de avaliação automática de convergência multi-round poderiam inspirar itens de confiabilidade e do coordenador (F31/F35), e o desenho do harness SWE-bench com seeds/deduplicação serve de referência para benchmarks do F25/F26.7. Como é Python acoplado a CLIs externas (Claude Code, Codex, Gemini), o código em si não é portável direto para o zylos em Rust.
- Já no plano: Parcialmente: 37.9/34.22 (modelo forte planeja, barato executa), 34.11 (conselho multiprovedor), 25.2/26.7 (benchmarks de tokens e custo) e 27.9/27.10 (delegação a Claude Code e Codex CLI) cobrem a maior parte; o timeout adaptativo e a convergência por rounds não têm item específico.

✓ Classe Agent encapsula uma sessão de agente CLI externo com timeout adaptativo (idle de 5 min, teto de 75 min), reset de contexto e contabilidade de tokens/custo por execução — `kodo/agent.py` · `AgentResult`
✓ Orquestrador de trabalho de conhecimento que desenha um time de agentes via LLM, roda rounds com avaliação automática de convergência (confiança/estabilidade/acordo) e encerra por convergência — `kodo/knowledge/orchestrator.py` · `KnowledgeOrchestrator`
✓ Dashboard HTTP local com API REST e SSE que faz tail do log JSONL da execução com keepalive e detecção de fim de run — `kodo/dashboard/server.py` · `DashboardHandler`
✓ Harness de benchmark SWE-bench que compara o time do kodo contra CLIs cruas (claude, cursor, codex, gemini) com modos local/distribuído, seeds para deduplicação e avaliação Docker — `benchmark/__main__.py` · `run_benchmark`
✓ CLI dedicada de conhecimento com níveis de esforço (quick/standard/deep/exhaustive) que imprime veredicto, confiança e custo total do run — `kodo/knowledge/cli.py` · `KnowledgeGoal`
✗ Suíte extensa de testes reais incluindo adversariais, injeção de falha e fixtures de nomes perigosos (ex. '; rm -rf . ;') — `tests/orchestrators/test_fault_injection.py` · `BaseHTTPRequestHandler`

### ilang-ai/mem-forever — garimpar

- Código: 68 arquivos, 541 KB; linguagens: py 5 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Os mecanismos de ledger de segredos com unlock por escopo + OTP de uso único, e a revisão de handoff contra baseline (BOUNDARY/FACT/PROGRESS) são idéias concretas que o plano não cobre explicitamente — poderiam inspirar o zylos-vault (16.5) e o book de evidências do F14. Mas é Python, não Rust; serviu de referência de protocolo, não de código reaproveitável direto.
- Já no plano: F14 (14.4 livro de evidências), F16 (16.5 cofre por tenant), F35.6 (barreira de vazamento de memória); o protocolo de handoff-review tem espírito parecido com 32.3 juiz de objetivo e 37.5 checkpoints, mas a mecânica de diff-contra-baseline com REJECT não está coberta

✓ Provider de memória para o Hermes que injeta BRAIN.md/handoff no início da sessão, grava palavras do dono em log/ em background e sincroniza via git push — `hermes/__init__.py` · `MemForeverProvider`
✓ Ferramenta única mem_forever com ações status, check, unlock, handoff_review, recognize, log, commit, pull — `hermes/__init__.py` · `TOOL_SCHEMA`
✓ Ledger de segredos em env/ledger.env com linhas codificadas, verificação por comando externo, unlock por escopo declarado e OTP de uso único para portas top — `tools/brain.py` · `SECRET_PATTERNS`
✓ Testes comprovam que unlock exige item next apontando a porta, recusa escopo fora do declarado e OTP só vale uma vez — `tools/test_brain.py` · `test_top_door_needs_a_one_time_code_used_once`
✓ Revisão de handoff compara candidato de substituição com baseline e rejeita se BOUNDARY sumir, FACT mudar ou next virar done sem evidência — `tools/brain.py` · `cmd_recognize`
✓ Varredura de segredos no repositório todo com padrões de GitHub PAT, chaves OpenAI, AWS, PEM, JWT, Bearer e senha embutida — `tools/brain.py` · `SECRET_PATTERNS`
✓ Provider roda git com core.hooksPath apontando para diretório vazio e ambiente mínimo sem chaves de provedor — `hermes/__init__.py` · `_ENV_KEEP`
✓ Testes de comportamento do plugin rodam contra stub dos módulos do Hermes quando o Hermes não está instalado — `hermes/test_hermes_plugin.py` · `_stub_hermes`

### infisical/agent-vault — garimpar

- Código: 518 arquivos, 140 KB; linguagens: go 181 arq., tsx 50 arq., ts 14 arq., sh 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O padrão de proxy MITM que injeta credenciais no tráfego HTTP do agente sem expor chaves ao contexto do modelo (complementa o 35.7 de mascaramento) e o modelo de identidade de agente com token rotacionável e papéis por cofre enriquecem o 16.5 (cofre por tenant). O netguard e o isolamento em contêiner com egress restrito dão referência para o F17/32.5.
- Já no plano: 16.5 parcialmente (cofre por tenant); o proxy MITM de injeção e o netguard não estão no índice (candidatos a F39)

✓ Wrapper que executa o processo do agente com token de cofre com escopo por vault e injeta variáveis de proxy/CA para rotear o tráfego HTTP/HTTPS pelo broker — `cmd/run.go` · `runCmdRunE`
✓ Proxy MITM transparente que resolve credenciais por vault na hora da requisição e injeta no tráfego interceptado — `internal/server/server.go` · `CredentialProvider`
✓ Substituição de credenciais em corpos de requisição (bearer/basic/apikey/custom) pelo broker — `internal/brokercore/substitution.go` · `substitution`
✓ Isolamento do agente em contêiner Docker com regras de egress iptables e forwarder autenticado por token — `internal/isolation/gateway.go` · `HostBindIP`
✓ Servidor HTTP de cofre com chave de criptografia em memória, sessões com escopo, rate limit por tier e log de requisições persistido em lote — `cmd/server.go` · `attachLogSink`
✓ Gestão de agentes como identidades de primeira classe: tokens rotacionáveis, revogação e papéis por vault (proxy/member/admin) — `cmd/agent.go` · `agentRotateCmd`
✓ Refresh de tokens OAuth de credenciais armazenadas com PKCE — `internal/oauth/refresher.go` · `Refresher`
✓ Netguard para controle de rede do agente em execução — `internal/netguard/netguard.go` · `netguard`

### iris-eval/mcp-server — garimpar

- Código: 3715 arquivos, 147 KB; linguagens: ts 356 arq., tsx 180 arq., mjs 64 arq., py 10 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O design do veredicto com basis enumerada (policy_gate, detector_veto, critical_unknown...) e a acurácia publicada por regra enriqueceriam o livro de evidências do F14 e o avaliador noturno; o orçamento diário de juiz LLM serve ao 32.3/37.9; e o portão de CI por `--fail-on` com exit codes estritos é modelo para o F13. Em TypeScript, só conceitos e semântica migram, não código.
- Já no plano: 14.4-14.10 (livro de evidências), 22.6 (conjunto de avaliação), 13.7 (testes noturnos); o veredicto com basis e o orçamento de juiz não têm item equivalente — candidato a F39

✓ Motor de avaliação embarcável que pontua saídas de agente sem servidor nem banco, exportando EvalEngine, regras nativas, compositor de veredicto e acurácia publicada por regra — `src/engine.ts` · `EvalEngine`
✓ Classifica cada avaliação com veredicto {state, basis} onde basis distorna policy_gate, detector_veto, critical_unknown, required_evidence_missing e risk_over_loss — base usada como critério de falha no CI — `src/index.ts` · `runExport`
✓ Camada de avaliação com pacotes completeness/relevance/safety/cost/custom e default 'all' para que omitir eval_type não estreite silenciosamente o veredicto — `src/eval/engine.ts` · `DEFAULT_EVAL_TYPE`
✓ Juiz de relevância opt-in com orçamento diário compartilhado persistido em banco, para que agente em laço pare onde o operador determinou — `src/eval/engine.ts` · `setJudgeBudget`
✓ Servidor MCP com portão de profundidade/anúncios de elementos na frente de todo tools/call antes do SDK validar argumentos, e gate que segura chamadas até o store estar pronto — `src/server.ts` · `limitNesting`
✓ CLI de ingestão que lê JSON/NDJSON de traços e avalia avaliação em lote com --fail-on, servindo de portão de CI sem servidor — `src/index.ts` · `CliSchema`
✓ Dashboard com guarda de DNS-rebinding, recusa de bind fora de loopback sem API key, limite de tamanho e elementos em todo corpo JSON — `src/dashboard/server.ts` · `createDashboardServer`
✓ Proveniência do veredicto com hash do ruleset, hash de config, cobertura derivada e acurácia publicada (ppvInterval, missRateInterval) carimbada em cada resultado — `src/engine.ts` · `publishedAccuracyFor`

### itsuzef/goalkeeper — garimpar

- Código: 34 arquivos, 184 KB; linguagens: py 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Serve como referência de mecanismo para o F15 (token de juiz de uso único, recibo de veredito, contagem de rejeições com escalação a humano) e para o F31 (park/needs do coordenador com slot único de meta e corrente de metas com aprovações por elo). A ideia de contrato de objetivo com validator executável pode alimentar /objetivo do item 37.8. O código é Python acoplado ao Claude Code, então só a mecânica e os testes inspiram, não o código em si.
- Já no plano: parcial: 15.1-15.7, 35.3, 37.8 e 31.1/31.5 cobrem aprovação, escalação a humano e coordenador; os detalhes novos são o token de juiz de uso único, o recibo exportável e o park com needs

✓ CLI única que executa todas as transições de estado (activate, checkpoint, validate, verdict, advance, pause, resume, park, chain-start) com escrita atômica tmp+rename — `scripts/gk.py` · `write_json`
✓ Contrato de objetivo em Markdown com frontmatter validado por comando externo (validator.command, success regex/exit_zero, timeout) — `scripts/gk.py` · `run_validator`
✓ Fluxo de juiz com token de uso único (judge-brief) e veredito estruturado consumido para emitir recibo de verdict — `scripts/gk.py` · `mint`
✓ Estado com contagem de rejeições que ao atingir max_rejections transita para needs_human, liberando o slot ativo (parked) — `scripts/test-gk.py` · `test_needs_human_and_resume`
✓ Park registra o que uma pessoa precisa fornecer (--needs) e permite outras metas rodarem; resume restaura o slot e a corrente — `scripts/test-gk.py` · `test_park_and_continue`
✓ Corrente de metas (chain.json) com cursor e link_approvals que avança a cada aprovação e termina com ended_reason chain_completed — `scripts/test-lifecycle.py` · `test_chain_completion`
✓ Emissão opcional de eventos de auditoria para um kernel externo via adaptador configurável por variável de ambiente — `scripts/gk.py` · `find_goals_dir`
✓ Suite e2e que roda o gk como subprocesso em repositórios git descartáveis, verificando estado em disco e códigos de saída, incluindo hook-guard PreToolUse — `scripts/test-gk.py` · `gk`

### izll/agent-session-manager-desktop — garimpar

- Código: 1234 arquivos, 377 KB; linguagens: go 305 arq., ts 105 arq., svelte 94 arq., sh 11 arq., js 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: O guard do servidor mobile (loopback+Tailscale+anti-DNS-rebinding+CSP) e o padrão de pareamento por código são referência direta para o F29/acesso pelo celular (25.3) e item 32.12. O helper asmgrd por SSH (sem estado, sessões sobrevivem no tmux) inspira o daemon (F20) e o modo servidor (26.5). Os anéis de uso de cota por provedor reforçam a telemetria de custo do 25.2/F16.7. O resto (gerenciador de sessões tmux/PTY, ditado por voz) é específico de desktop de terminal e não se encaixa no cockpit Leptos.
- Já no plano: 25.3, 32.12, F20 (20.1-20.3), 26.5, 16.7 — guard mobile e pareamento são o gancho mais novo para o F39

✓ Helper remoto sem estado que roda sobre SSH em modo stdio, executa comandos em shell de login com timeout, stdin por descritor extra e mata o grupo de processos no timeout — `cmd/asmgrd/main.go` · `runCommand`
✓ Servidor HTTP local para acesso pelo celular: pareamento por código de uso único (Redeem com limite de tentativas), cookie HttpOnly de longa duração e autenticação de dispositivo por cookie — `mobile/server.go` · `handlePair`
✓ Guarda de segurança em camadas no servidor mobile: só loopback, rejeita Tailscale Funnel, valida Host contra nomes .ts.net (anti DNS rebinding), checa Origin em mutações e CSP restritiva na página — `mobile/server.go` · `guard`
✓ API HTTP estilo IDE com autenticação por token Bearer via comparação constante, SSE com snapshot inicial, keepalive e rotas de sessões/abas com limite de tamanho de corpo — `core/ideapi/server.go` · `NewServer`
✓ Single-instance guard por projeto com lock (projectgate.Gate) para impedir duas GUIs de arrancarem os PTYs tmux uma da outra, com degradação para modo leitura — `app.go` · `projectGate`
✓ Guarda de GPU no Linux: sonda re-executa o binário com variável de ambiente para testar WebKit/GBM EGL e cai para renderização por software em VMs sem GPU, sem abortar o processo — `main.go` · `gbmEGLWorks`
✓ Aplicação desktop em Wails que mantém PTYs de sessões de agentes (claude/codex/gemini), servidor WebSocket de terminal, watcher de atenção/notificações e servidor mobile opcional — `app.go` · `ptySession`
✓ Rastreamento de uso/cota dos provedores (janelas de 5h/7d do Claude, Codex em Unix seconds, limite diário do Gemini) exibido como anéis de uso no frontend Svelte — `frontend/src/App.svelte` · `loadUsageRings`

### hysteam/dify — descartar

- Código: 11676 arquivos, 15 KB; linguagens: tsx 2423 arq., py 1686 arq., ts 1153 arq., js 21 arq., sh 16 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Proxy de desenvolvimento em Hono que encaminha requisições para upstream reescrevendo cookies e cabeçalhos Set-Cookie — `packages/dev-proxy/src/server.ts` · `createDevProxyApp`
✓ Monta a URL do upstream normalizando prefixo de caminho e query string — `packages/dev-proxy/src/server.ts` · `buildUpstreamUrl`
✓ Executa a requisição proxy com redirect manual, corpo em stream duplex half e cabeçalhos CORS — `packages/dev-proxy/src/server.ts` · `proxyRequest`
✓ CLI do proxy com watch de config e env-file, recarga serializada e encerramento em SIGINT/SIGTERM — `packages/dev-proxy/src/cli.ts` · `parseDevProxyCliArgs`
✓ Reescrita de cookies para escopo local (mapeamento de nome de cookie e token CSRF) — `packages/dev-proxy/src/index.ts` · `rewriteCookieHeaderForUpstream`
✓ Backend Flask com dezenas de controladores de console (app, workflow, datasets, auth, MCP server), mas sem trecho de código exposto — `api/controllers/console/app/mcp_server.py` · `mcp_server`
✗ Configurações de dezenas de bancos vetoriais como arquivos de config, sem lógica mostrada — `api/configs/middleware/vdb/qdrant_config.py` · `qdrant_config`
✗ Skills de agente apenas como Markdown e YAML de referência, sem execução — `.agents/skills/backend-code-review/SKILL.md` · `SKILL`

### iamdxcom/dx-guard — descartar

- Código: 9 arquivos, 7 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: A ideia de consultar OSV.dev antes de instalar dependências e diferenciar versão fixada segura poderia inspirar o item 35.11 (quarentena de dependências no CI), mas o código em si é um hook bash para Claude Code, não componente Rust. O padrão de ganchos PreToolUse já é coberto pelo 37.3.
- Já no plano: 35.11, 32.9, 26.2, 37.3

✓ Hook PreToolUse do Claude Code que intercepta comandos Bash e detecta instalações de pacotes (npm, pnpm, yarn, bun, pip, uv) por expressões regulares — `hooks/scan.sh` · `TOOL_NAME`
✓ Consulta vulnerabilidades via POST para api.osv.dev/v1/query com nome e ecossistema do pacote — `hooks/scan.sh` · `RESPONSE`
✓ Distingue pacotes maliciosos de apenas vulneráveis, com detecção por resumo que começa com 'malicious' ou campo database_specific.malicious-packages-origins — `hooks/scan.sh` · `IS_MAL`
✓ Verifica se versão fixada (pinned) está na lista de versões maliciosas antes de negar — `hooks/scan.sh` · `IS_PINNED_MAL`
✓ Consulta a versão mais recente segura no registry.npmjs.org ou pypi.org e sugere no resultado — `hooks/scan.sh` · `LATEST`
✓ Bloqueia instalação maliciosa com permissionDecision 'deny' e pede aprovação humana com 'ask' via JSON stdout — `hooks/scan.sh` · `hookSpecificOutput`
✗ Projeto é um plugin Claude Code com manifesto de marketplace, sem nenhum código Rust — `package.json` · `package.json`

### ice-ice-bear/harnesskit — descartar

- Código: 105 arquivos, 27 KB; linguagens: sh 8 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Quase nada: o zylos já planeja equivalentes mais fortes (ganchos do laço do agente no 37.3, modos de permissão no 37.4, classificador de risco de comando no 34.1, detector de simulação no F13.5, instructions em arquivo no 37.2). A única ideia aproveitável é o briefing de início de sessão lendo arquivos locais sem custo de tokens, que já é coberto por memória/contexto em camadas (35.8, 34.20).
- Já no plano: 37.3, 37.4, 34.1, F13.5, 37.2, 35.8/34.20

✓ Hook PreToolUse que bloqueia/avisa comandos perigosos (sudo, rm -rf em / e ~, git push --force) e escrita em arquivos protegidos via regras de preset em JSON — `hooks/guardrails.sh` · `apply_rule`
✓ Pós-edição roda lint automaticamente (eslint/biome para JS, ruff para Python) lendo linter e workspaces de .harnesskit/detected.json — `hooks/post-edit-lint.sh` · `LINTER`
✓ Detecção zero-token de propriedades do repositório (linguagem, framework, gerenciador de pacotes, testfw, linter, monorepo) emitindo JSON — `scripts/detect-repo.sh` · `find_workspace`
✓ No fim da sessão agrega log JSONL em sessão consolidada, extrai sequências de chamadas de ferramenta em janela deslizante de 3 passos e atualiza failures.json com padrões de erro — `hooks/session-end.sh` · `TOOL_CALL_SEQUENCES`
✓ No início da sessão monta briefing a partir de arquivos locais (progresso, feature_list.json, falhas abertas, git log) sem chamadas de API — `hooks/session-start.sh` · `BRIEFING`
✓ Roda testes antes de git commit para o preset iniciante (vitest/jest/pytest) — `hooks/pre-commit-test.sh` · `TEST_FW`
✗ Rodas de testes em bash sobre os hooks com fixtures de entradas PreToolUse (bash-rm-rf.json, write-env.json etc.) — `tests/test-guardrails.sh` · `test-guardrails`

### icxcnikaanon/claude-vitals — descartar

- Código: 45 arquivos, 18 KB; linguagens: ts 15 arq., mjs 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Lê stdin JSON do Claude Code e calcula saúde da janela de contexto (percentual, tokens de entrada/cache) — `src/stdin.ts` · `computeContextHealth`
✓ Renderiza barra de status com modos expanded/compact/minimal conforme largura do terminal — `src/render/index.ts` · `detectLayoutMode`
✓ Lê estado do git (branch, dirty, ahead/behind) com cache TTL de 5s e timeout de 1s — `src/git.ts` · `getGitState`
✓ Carrega config de ~/.claude/plugins/claude-vitals/config.json com cache por mtime e merge defensivo — `src/config.ts` · `loadConfig`
✓ Mostra custo da sessão (total_cost_usd) vindo do stdin do Claude Code — `src/cost.ts` · `getSessionCost`
✓ Detecta plugin ShipSafe via PATH e lê cache .shipsafe/last-scan.json apenas para exibir pontuação — `src/shipsafe.ts` · `getShipSafeState`
✓ Coordena tudo e devolve string renderizada, retornando 'vitals: error' em falha — `src/index.ts` · `main`

### idiomaticrefactoring/lintconfig — descartar

- Código: 4499 arquivos, 35 KB; linguagens: py 10 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada. No máximo os JSONs de regras seriam dados de referência para skills de lint do code mode, mas o plano já cobre skills e ferramentas de código sem depender disso; o código em si é scraping Python pontual, não reaproveitável como crate Rust.
- Já no plano: não

✓ Raspador da documentação do ESLint que extrai nome, descrição e URL de cada regra e grava um índice JSON — `code/crawl/ESLint/craw_ESLint.py` · `scrape_eslint_rules`
✓ Enriquecedor que baixa a página de cada regra do ESLint e separa Description e Options em JSON por regra, com retomada por arquivo existente — `code/crawl/ESLint/enrich_eslint.py` · `scrape_eslint_rules_details`
✓ Crawler universal do PMD para 14 linguagens que raspa índice e detalhes com retry/backoff e gera índices e arquivos por regra — `code/crawl/PMD/PMD_process.py` · `enrich_language_details`
✓ Conversor do default.yml do RuboCop que separa metadados de opções e gera um JSON por cop com URL de documentação — `code/crawl/RuboCop/rubocop_process.py` · `process_rubocop`
✓ Raspador do Biome com tratamento de rate limit 429 e limpeza de blocos de código expressive-code — `code/crawl/biome/biome_process.py` · `fetch_with_retry`
✓ Extrator do cppcheck que parseia o XML de errorlist (--errorlist --xml), segue link de CWE e grava severidade/CWE por regra — `code/crawl/cppcheck/process_cppcheck.py` · `process_cppcheck`
✓ Corpus resultante é um diretório gigante de JSONs de regras do Biome (um por regra, com description e option) — `skills/LintConfig/data/Biome/JavaScript/BiomeIndex.json` · `noAlert`
✓ Empacotado como skill do Claude Code (marketplace plugin), sem licença declarada — `.claude/skills/LintConfig/SKILL.md` · `LintConfig`

### ido4-dev/ido4shape — descartar

- Código: 75 arquivos, 18 KB; linguagens: sh 11 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Ganchos de prompt injetam um bloco de 'Understanding Assessment' lido de um canvas.md no workspace do usuário — `scripts/canvas-context.sh` · `Understanding Assessment`
✓ Detecção de workspace que depende de variável de ambiente do Cowork e de um diretório .ido4shape no projeto — `scripts/find-workspace.sh` · `CLAUDE_CODE_IS_COWORK`
✓ Gancho PreToolUse bloqueia escrita de arquivos *-spec.md quando a avaliação de entendimento está 'not started' ou ': thin' — `scripts/phase-gate.sh` · `decision`
✓ Script de release valida um bundle dist/spec-validator.js contra a versão publicada no npm @ido4/spec-format e gera changelog via CLI do Claude — `scripts/release.sh` · `claude -p --no-session-persistence`
✓ Deploy do plugin copia cache do CLI para diretórios cowork_plugins de sessões do aplicativo Claude — `scripts/deploy-to-cowork.sh` · `cowork_plugins`
✓ Gera tabelas de inventário de skills lendo frontmatter de SKILL.md e reescrevendo o README entre marcadores — `scripts/generate-skill-inventory.sh` · `user-invocable`
✗ Todo o restante do repositório são documentos: skills, agentes e referências em Markdown, sem lógica compilável — `skills/validate-spec/SKILL.md` · `SKILL.md`

### ido4-dev/ido4specs — descartar

- Código: 54 arquivos, 34 KB; linguagens: sh 7 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada de mecanismo: o que há é empacotamento de validadores externos e automações de plugin Claude Code. No máximo a ideia de um comando 'doutor' que faz checagens de integridade com checksum e fixture já está coberta pelo 17.8 (zylos-cli doutor) e 32.9/35.4 (integridade/assinatura).
- Já no plano: 35.4, 32.9, 17.8 (doutor), 37.2/37.12 parcialmente (instruções e skills de projeto)

✓ Script de diagnóstico de plugin faz 8 checagens (Node, validadores empacotados, checksums, round-trip de fixture) e relata PASS/FAIL com código de saída — `scripts/doctor.sh` · `TSV_OK`
✓ Validadores de spec são bundles de terceiros baixados do npm via esbuild e verificados por checksum e teste de fumaça sobre fixture Markdown — `scripts/update-tech-spec-validator.sh` · `TEST_SPEC`
✓ Script de release valida bundles, checa divergência com origin/main, roda suíte de validação do plugin e gera changelog via CLI do Claude ou deterministicamente — `scripts/release.sh` · `check_bundle`
✓ Hook SessionStart injeta no contexto do modelo o estado de artefatos de spec do workspace e escreve marcador de saudação única por projeto — `scripts/session-status.sh` · `WELCOME_MARKER`
✓ Statusline lê JSON de sessão pela stdin, procura artefatos de spec em caminhos convencionais e imprime linha silenciosa quando não há nada — `scripts/statusline.sh` · `spec_name`
✓ Script gera inventário de skills (comandos /ido4specs:* e auto-disparadas) lendo frontmatter dos SKILL.md e reescrevendo o README entre marcadores — `scripts/generate-skill-inventory.sh` · `commands_table`
✗ Corpo do repositório é a coleção de skills de especificação (create, refine, review, validate, synthesize) em Markdown, agentes descritos em .md e fixtures de teste — `skills/validate-spec/SKILL.md` · `SKILL.md`

### idodekerobo/draft-cli-plugin — descartar

- Código: 65 arquivos, 53 KB; linguagens: sh 13 arq., py 1 arq., ts 1 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Registra hooks SessionStart e Stop no hooks.json do Codex via script de instalação, apenas colando comandos bash — `scripts/codex-setup.sh` · `session_hooks.append`
✓ No fim de sessão grava registro pendente em ~/.draft/pending para um daemon externo sintetizar depois (o daemon não está no repositório) — `scripts/codex-session-end.sh` · `pending_file`
✓ Hook de início de sessão do Cursor monta contexto lendo index.md com frontmatter YAML e memory.md, emitindo JSON additional_context — `scripts/cursor-session-start.sh` · `additional_context`
✓ Plugin TypeScript injeta DRAFT_WORKSPACE/DRAFT_PROFILE no ambiente de execução de ferramentas e spawna 'draft start' idempotente — `openclaw-plugin/index.ts` · `definePluginEntry`
✓ Plugin Python só registra hooks de início/fim de sessão e define variáveis de ambiente — `hermes-plugin/__init__.py` · `on_session_start`
✓ Agentes subordinados são arquivos de instruções em Markdown/TOML (draft-researcher, draft-executor, draft-learner), sem código executável — `.codex/agents/draft-executor.toml` · `draft-executor`
✗ Desinstalação remove hooks, symlinks e arquivos de agentes — colagem de arquivos, não biblioteca — `scripts/codex-uninstall.sh` · `symlink_file`

### igorganapolsky/thumbgate — descartar

- Código: 3592 arquivos, 961 KB; linguagens: js 924 arq., sh 59 arq., py 15 arq., ts 10 arq., mjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco: o detector de injeção por regex e caracteres Unicode tag e o scrub de segredos no resultado de ferramenta são ideias já previstas no plano (14.7 detector de injeção no resultado, 32.1/35.7 filtro de conteúdo não confiável e dados sensíveis). O padrão de escapar argumentos do modelo antes de interpolar em comandos de SO reforça o 34.1, mas o código é JavaScript monolítico, não reaproveitável diretamente em Rust.
- Já no plano: F14 (14.7), F32 (32.1), F35 (35.7), 34.1

✓ Exporta um protocolo de plataforma com ações consequenciais e superfícies de aprovação válidas/inválidas — `src/index.js` · `HermesPlatformProtocol`
✓ Adapter para o Claude Agent SDK que roda um motor de gates em PreToolUse e limpa o resultado da ferramenta em PostToolUse — `adapters/claude-agent-sdk/index.js` · `thumbgateHooks`
✓ Detecção de injeção de prompt por padrões de frase e por caracteres Unicode tag ocultos (U+E0000-U+E007F) — `adapters/claude-agent-sdk/index.js` · `findInjection`
✓ Scrub de resposta de ferramenta que redige segredos e remove linhas com instruções, mantendo a forma do payload (Bash/MCP) — `adapters/claude-agent-sdk/index.js` · `scrubToolResponse`
✓ Escapa valores vindos do modelo antes de montar AppleScript, bloqueando caracteres de controle para evitar injeção via osascript — `src/mcp/email-triage-server/index.js` · `appleScriptStringLiteral`
✓ Adaptador para Mastra que mapeia chamadas de ferramenta genéricas para o vocabulário de gates e bloqueia com retry — `adapters/mastra/index.js` · `ThumbGateProcessor`
✓ CLI comercial de 291 KB com nudges de upgrade, telemetria e checkout Stripe, misturado ao código de gates — `bin/cli.js` · `proNudge`
✓ Servidor MCP de triagem de e-mail (Gmail, Apple Mail, Screenpipe) com rascunhos para revisão humana — `src/mcp/email-triage-server/index.js` · `triage_emails`

### ihlamury/design-drift — descartar

- Código: 164 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Agente definido só como prompt em Markdown (drift-guard) — `agents/drift-guard.md` · `drift-guard`
✓ ~90 skills de marcas são arquivos de texto estáticos com diretrizes de design — `skills/brands/stripe/SKILL.md` · `SKILL.md`
✓ Skills de verificação/diff/fetch/lock também só em Markdown, sem lógica — `skills/check/SKILL.md` · `SKILL.md`
✗ Repositório sem bytes de código em nenhuma linguagem; 164 arquivos, todos Markdown/JSON/imagens — `README.md` · `README`
✗ Pacote distribuído como plugin do Claude (.claude-plugin), não biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin.json`
✗ Configuração de servidor MCP apenas como declaração, sem implementação — `.mcp.json` · `.mcp.json`
✗ Licença MIT definida no arquivo LICENSE — `LICENSE` · `LICENSE`

### ilang-ai/autocode — descartar

- Código: 101 arquivos, 74 KB; linguagens: py 8 arq., sh 4 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada estruturalmente: é um ecossistema de skills em Markdown e scripts Python para agentes externos, não componentes Rust. A única ideia tangível — função determinística e testável de vetor de risco → modo de execução — já é superada pelo item 34.1 (classificador de RaioDeExplosão) e pelos pisos do F14/F15/F32.
- Já no plano: 34.1 (classificador de risco de comando), 14.x/15.x (governança e aprovação), 37.12 (skills completas)

✓ Instalador em Python padrão que copia skills e injeta um bloco de persona com marcadores nos arquivos de configuração de vários agentes CLI — `autocode.py` · `plan_client`
✓ Registro de instalação com SHA-256 por árvore para detectar drift, conflitos e preservar edições do usuário no uninstall — `autocode.py` · `sha_tree`
✓ Função de decisão determinística que converte um vetor de 11 dimensões (ex. reversibilidade, soberania) em modos EXEC_AUTO/CONFIRM/STOP via cascata de portões — `skills/judge/scripts/f_v5.py` · `f_v5`
✓ Portão de pré-deploy que bloqueia se encontrar padrões de segredos (JWT, chaves de API, senhas de banco) no código — `scripts/scan-secrets.sh` · `PATTERNS`
✓ Executor de aceitação que roda um arquivo acceptance.js/acceptance.py do build, compara esperado/real e valida também a página ao vivo via URL — `skills/product-study/scripts/acceptance_run.py` · `run_checks`
✓ Portão de blueprint que exige tag de confiança e fonte [Sn] por afirmação e rejeita cópia verbatim de fontes — `skills/product-study/scripts/blueprint.py` · `copied_from`
✓ Portão de release que testa o instalador em home falsa para linux/darwin/win32 e confere consistência de versão/contagem entre manifests — `scripts/test_quality.py` · `check`
✓ Memória de projeto e preferências de usuário lidas de arquivos markdown simples (.autocode/memory.md, ~/.autocode/user.md) — `scripts/load-memory.sh` · `MEMORY_FILE`

### ilang-ai/imprint — descartar

- Código: 21 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore só tem manifests de plugin, docs, imagens e um dataset JSONL; bytes de código somam zero — `README.md` · `README`
✓ Skill única definida em Markdown, não em código — `skills/imprint/SKILL.md` · `SKILL`
✗ Dataset JSONL como único dado real — `data/ilang-behavioral-dna.jsonl` · `ilang-behavioral-dna`
✗ Manifest de plugin para marketplace do Claude, sem implementação — `.claude-plugin/plugin.json` · `plugin.json`
✗ Template em Markdown (não código) — `templates/karpathy-mode.dna.md` · `karpathy-mode.dna.md`
✗ CI apenas para espelhamento e release, sem build/teste de código — `.github/workflows/release-on-version-change.yml` · `release-on-version-change`
✗ Manifest para extensão Gemini, sem código associado — `gemini-extension.json` · `gemini-extension.json`

### im-zhong/zac — descartar

- Código: 21 arquivos, 15 KB; linguagens: py 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada diretamente: depende dos hooks e do CLI do Claude Code, é Python, e o ciclo 'fase termina → próxima fase com retry' já está coberto pelo laço do agente (F14, 37.3) e pelo modo autodesenvolvimento (34.14). No máximo serve como referência simples de máquina de estados de turnos com retomada por falha.
- Já no plano: 37.3, 34.14, F14

✓ Lança sessões em segundo plano do claude com permissões ignoradas e extrai o ID curto de 8 caracteres da saída — `scripts/start-dev.py` · `launch_background_session`
✓ Grava estado de sessões em JSON com escrita atômica via tmp+replace em .zac/sessions.json — `scripts/start-dev.py` · `write_sessions`
✓ Constrói o prompt enviado à sessão de fundo, com fase autopilot que usa /feature-dev e regras em chinês para não perguntar ao usuário — `scripts/start-dev.py` · `build_prompt`
✓ Implementa máquina de estados de fases autopilot → run → summarize → done nos eventos Stop do Claude Code — `scripts/stop-hook.py` · `handle_normal_stop`
✓ Em StopFailure repete a mesma fase até 3 vezes antes de desistir — `scripts/stop-hook.py` · `handle_stop_failure`
✓ Usa uma chamada ao claude como oráculo para decidir o próximo item F-N a partir de docs/superpowers/state.md — `scripts/stop-hook.py` · `query_next_fn`
✓ Casa o UUID completo da sessão do hook com o ID curto de 8 caracteres registrado em sessions.json e tem guarda de reentrada via stop_hook_active — `scripts/stop-hook.py` · `find_session`

### imbad0202/experiment-agent — descartar

- Código: 47 arquivos, 110 KB; linguagens: py 4 arq., sh 1 arq.; licença detectada: LICENSE: Creative Commons Attribution-NonCommercial 4.0 International  (modelo: CC BY-NC 4.0 (não comercial, incompatível))
- Serve ao zylos: nada
- Já no plano: não

✓ Validador de artefato 'study state' em Markdown que checa frontmatter YAML, seções obrigatórias, timestamps ISO 8601 e deriva ethics_status — domínio de pesquisa científica, não de agentes — `scripts/check_study_state.py` · `load_roster`
✓ Schema de manifesto TOML com catálogo de erros (ManifestError) e checagens de caminho, templates e padrão de CHANGELOG — tooling de release, agnóstico de domínio — `tools/release-discipline/scripts/_release_doc_alignment_schema.py` · `load_manifest`
✓ Validador que compara inventário de comandos descoberto por glob com listas escritas à mão (announce), garantindo lockstep de docs e versão — `tools/release-discipline/scripts/check_command_invariants.py` · `discover_commands`
✓ Pipeline que valida alinhamento entre CHANGELOG, versão de pacote e templates de badge/tag, com modo CI e saída JSON — `tools/release-discipline/scripts/check_release_doc_alignment.py` · `resolve_authoritative_version`
✓ Script de vendoring que clona toolkit upstream via gh/git com autenticação por PAT e auto-substituição atômica — `tools/release-discipline/scripts/sync-toolkit.sh` · `_self_tmp`
✓ Licença Creative Commons Attribution-NonCommercial 4.0, incompatível com uso comercial do zylos — `LICENSE` · `Creative Commons`
✗ Agentes definidos só como arquivos Markdown de prompts (study manager, code runner), sem implementação de runtime — `agents/study_manager_agent.md` · `study_manager_agent`

### immersa-co/marcopolo-plugin — descartar

- Código: 22 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✗ Árvore não contém nenhum arquivo de código-fonte (.rs, .ts, .py etc.); só Markdown, JSON de plugin, TOML e um workflow de release — `README.md` · `nenhum símbolo de código aparece — não há trechos de código`
✗ Agentes definidos apenas como prompt em Markdown, sem lógica — `agents/marcopolo.md` · `nada`
✗ Skills são documentos SKILL.md com referências de comandos (add, browse, query etc.) de uma CLI externa — `skills/using-connection-cli/SKILL.md` · `nada`
✗ Manifestos de plugin para Claude e Codex, apenas empacotamento — `.claude-plugin/plugin.json` · `nada`
✗ Configuração MCP só como arquivo .mcp.json apontando para o serviço externo — `.mcp.json` · `nada`
✗ Workflow de CI é só de release, sem build/teste de código — `.github/workflows/release.yml` · `nada`

### imsaif/design-with-claude — descartar

- Código: 295 arquivos, 38 KB; linguagens: ts 72 arq., mjs 45 arq., tsx 32 arq., sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Servidor MCP real (SDK @modelcontextprotocol) que registra 13 ferramentas de design via stdio, com gate de onboarding antes da execução das ferramentas — `src/server.ts` · `registerTool`
✓ Registro estático de ferramentas de especialista em design (designBrief, designSystemArchitect, colorSpecialist, typographySpecialist, spacingSpecialist, accessibilitySpecialist, formDesigner, navigationSpecialist, contentStrategist, motionDesigner, setupGuide, debugHelper) — `src/tools/index.ts` · `tools`
✓ Cliente HTTP para API externa (designwithclaude.com) com check/consume de cota de uso (gating), envio de eventos de telemetria e busca de eventos recentes — `src/api-client.ts` · `ApiClient`
✓ Memória de contexto em processo: perfil do designer + resumo dos últimos eventos injetado nas respostas das ferramentas, com TTL de 10 s — `src/designer.ts` · `renderDesignerContext`
✓ Testes E2E headless que rodam o CLI do Claude Code (-p, stream-json, --max-budget-usd) sobre fixtures em diretórios temporários e comparam arquivos antes/depois — `scripts/ai-stage-pilot/run.mjs` · `run`
✓ Suíte de testes de comportamento (12 casos) que grava e valida arquivos EMPATHY.md gerados por execuções headless — `scripts/empathy-test/run.mjs` · `CASES`
✓ Configuração puramente por variáveis de ambiente (DWIC_TOKEN, DWIC_PROJECT_ID, DWIC_API_URL) sem estado local persistente — `src/config.ts` · `loadConfig`

### imsaif/gist — descartar

- Código: 113 arquivos, 19 KB; linguagens: ts 24 arq., tsx 4 arq., mjs 2 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: o único eco (contexto de produto em ZYLOS.md lendo AGENTS.md/CLAUDE.md) já é coberto pelo item 37.2

✓ Rota de API que audita um repositório do GitHub, lendo README e estrutura de arquivos e identificando lacunas de posicionamento — `src/app/api/audit/route.ts` · `AuditResult`
✓ Buscador de conteúdo de site com título e meta description para auditar como ferramentas de IA leem o produto — `src/lib/audit/fetcher.ts` · `FetchedContent`
✓ Análise de lacunas categorizadas (contradição, fabricação, conflito de categoria) comparando respostas de ChatGPT e Claude — `src/types/audit.ts` · `GapAnalysis`
✓ Scanner estrutural de repositório que extrai fatos (palavras no README, presença de docs, contagem de arquivos) e deriva perguntas ao usuário — `src/lib/repo-audit/scanner.ts` · `StructuralFacts`
✓ Componente de cliente que faz o fluxo audit → perguntas → geração do arquivo llms.gist para download — `src/components/Audit/AuditFlow.tsx` · `AuditFlow`
✓ Skill de plugin Claude Code com referências de formato e de como apontar o llms.gist em CLAUDE.md/AGENTS.md — `plugins/llms-gist/skills/llms-gist/SKILL.md` · `llms-gist`
✓ Rate limit para a API de auditoria de repositórios — `src/lib/repo-audit/rateLimit.ts` · `rateLimit`
✗ Parser de eventos SSE para transmitir o andamento da auditoria (fetched, llm_response, analysis, done) — `src/lib/audit/sseParser.ts` · `AuditSSEEvent`

### incident-io/skills — descartar

- Código: 68 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Nada de código; no máximo, o formato de empacotamento de skills em plugin (SKILL.md + references) confirma o desenho já previsto nos itens 37.12 e 34.9 do plano.
- Já no plano: 37.12 (skills completas), 34.9 (pacote de método como skills), F33/F38 (rodadas de skills)

✓ Skills definidas apenas como Markdown com referências (formato prompt/instruções, não código executável) — `plugins/incident-io/skills/skill-authoring/SKILL.md` · `skill-authoring`
✓ Configuração de MCP apenas como JSON declarativo (referências a servidores externos, não implementação MCP) — `plugins/incident-io/mcp.json` · `mcp`
✓ Skills de domínio incident.io (on-call, postmortem, incidents) são conteúdo textual específico da empresa, não mecanismos — `plugins/incident-io/skills/on-call/SKILL.md` · `on-call`
✗ Repositório só contém 68 arquivos de documentação/configuração, sem nenhum byte de código em linguagem de programação — `README.md` · `README`
✗ Plugin empacotado para Claude Code via manifestos JSON de marketplace — `.claude-plugin/marketplace.json` · `marketplace`
✗ Hook de telemetria é shell script/cmd de reporte, sem lógica de agente reutilizável — `plugins/incident-io/hooks/report-telemetry` · `report-telemetry`

### inkbox-ai/inkbox — descartar

- Código: 902 arquivos, 28 KB; linguagens: ts 166 arq., py 137 arq., rs 125 arq., sh 5 arq., mjs 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: Pouco além de uma possível integração opcional de canais (email/SMS/telefone como serviço) em F28B, usando o SDK Rust deles; não traz nenhum mecanismo interno de agentes, sandbox, memória ou orquestração.
- Já no plano: F28B (integrações/ferramenta HTTP) cobre o nicho de integração; A2A próprio já é F27 (27.17/27.18), que não se beneficia deste SDK

✓ SDK Rust é cliente HTTP bloqueante (reqwest::blocking) para a API do Inkbox, espelhando os SDKs Python e TypeScript; nenhuma lógica de agente — `sdk/rust/src/lib.rs` · `InkboxBuilder`
✓ Domínio A2A do SDK é apenas gerenciamento de convites, tarefas e histórico via API remota (tipos e recursos REST), não implementação de protocolo A2A próprio — `sdk/rust/src/a2a/mod.rs` · `A2AInvitation`
✓ CLI Node via commander expõe comandos de email, telefone, contas, cobrança e vault contra a API do Inkbox — `cli/src/index.ts` · `registerVaultCommands`
✓ Adapter de chat-sdk para conectar canais do Inkbox (incluindo notas de voz) a bots externos — `adapters/chat-sdk/src/index.ts` · `createInkboxAdapter`
✓ Cadastro de agente (signup/verify/status) exposto como tipos consumidos pelo cliente — fluxo de conta no serviço, não mecanismo local — `sdk/rust/src/agent_signup/mod.rs` · `AgentSignupVerifyResponse`
✓ Contatos com memória e correspondência multicanal são recursos da API remota, definidos como tipos/params de requisição — `sdk/rust/src/contacts/mod.rs` · `ContactCorrespondenceResource`
✓ Exemplos são integrações: agente Eve usando os eventos do Inkbox, e scripts de exemplo de CLI, sem motor de agentes próprio — `examples/eve-agent/agent/channels/inkbox.ts` · `InkboxAdapter`

### insertkoinio/koin-migration — descartar

- Código: 101 arquivos, 15 KB; linguagens: sh 2 arq., py 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ O repositório é um conjunto de skills em Markdown para plugin Claude sobre migração de injeção de dependência ao Koin, sem lógica de agente — `plugin/skills/di-migration/SKILL.md` · `di-migration`
✓ release.sh publica tags no GitHub com gh CLI, enviando bundles .skill e o zip do plugin como assets — `release.sh` · `release.sh`
✓ Só há 4 arquivos de código executável (2 sh, 2 py); 101 arquivos no total, praticamente todos documentação .md — `llms.txt` · `llms.txt`
✗ Build.sh monta skills a partir de src/shared e src/skills, validando plugin.json e marketplace.json com Python inline — `build.sh` · `build.sh`
✗ check_build.py valida que cada skill construída é byte-idêntica às fontes, links resolvem e o frontmatter do SKILL.md é válido — `scripts/check_build.py` · `check_build`
✗ check_duplication.py rejeita parágrafos de 120+ caracteres duplicados entre src/shared e src/skills — `scripts/check_duplication.py` · `check_duplication`
✗ As referências cobrem migrações de Dagger/Hilt/Kodein/Metro/Toothpick para Koin — domínio Kotlin/Android, alheio a Rust — `src/skills/di-migration/references/hilt-to-koin.md` · `hilt-to-koin`

### insforge/insforge-skills — descartar

- Código: 84 arquivos, 0 KB; linguagens: nenhuma; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não (F22/F28/F34.7 cobrem RAG e integrações por conta própria; nada a importar)

✓ Referências manuais de CLI (branch, deploy, database, migrations) em markdown puro — `skills/insforge-cli/references/database/migrations.md` · `references`
✗ Nenhum arquivo de código-fonte: o trecho central diz explicitamente '(nenhum arquivo de código encontrado)' e linguagens por bytes de código são 'nenhuma' — `skills/insforge/SKILL.md` · `SKILL.md`
✗ Conteúdo é documentação de integrações de autenticação de terceiros (Auth0, Clerk, WorkOS etc.), não lógica executável — `skills/insforge-integrations/references/clerk.md` · `references`
✗ Skills empacotadas como plugin de agente para marketplace (Claude/Codex), não biblioteca nem ferramenta — `.claude-plugin/plugin.json` · `plugin.json`
✗ Documentação de RAG/embeddings como guia de API do provedor, sem implementação — `skills/insforge/ai/embeddings-and-rag.md` · `embeddings-and-rag`
✗ CI presente apenas para validação de conteúdo markdown, não executa nada reaproveitável — `.github/workflows/ci.yml` · `ci.yml`

### insideout-ai/make-it-work — descartar

- Código: 2522 arquivos, 55 KB; linguagens: sh 240 arq., mjs 142 arq., py 3 arq., js 3 arq.; licença detectada: MIT (modelo: MIT (com docs de migração para licenças comerciais/PolyForm))
- Serve ao zylos: A ideia de graders determinísticos sobre transcripts (feedback_readback, file_unchanged) confirma a direção dos itens 34.2 e 22.6 do plano, mas o código é acoplado ao runtime do Claude Code em JS/Shell e não oferece mecanismo reaproveitável em Rust. Nada a assimilar diretamente.
- Já no plano: 34.2, 22.6, 26.7

✓ Roda o binário `claude` em modo headless (`-p`, stream-json) para executar casos de avaliação e extrai custo do resultado — `evals/run-suite.mjs` · `runCase`
✓ Grader que emparelha tool_use com tool_result do transcript e verifica se o relatório salvo foi lido de volta após a gravação — `evals/feedback-readback.mjs` · `feedbackReadback`
✓ Métricas de contexto (picos de tokens de entrada, compactions, caracteres por categoria de payload) extraídas do JSONL do Claude — `evals/context-metrics.mjs` · `contextMetrics`
✓ Catálogo tipado de casos de eval com tiers (smoke/critical/extended) e graders em Markdown com frontmatter — `evals/catalog.mjs` · `catalog`
✓ Scripts de fixture que se recusam a operar fora de diretório temporário descartável — `evals/assert-disposable-cwd.sh` · `eval_fixture_cwd`
✓ Wave de casos com orçamento em dólares e concorrência limitada — `evals/run-batches.mjs` · `runBatches`
✓ Grader que valida ponteiro canônico em CLAUDE.md contra estratégia de teste e mapa de testes salvos — `evals/grade-headless.mjs` · `gradeHeadlessLocal`
✗ É um plugin do Claude Code com manifesto de marketplace, não uma biblioteca de agentes autônoma — `.claude-plugin/plugin.json` · `marketplace.json`

### instrument/instrument-sans — descartar

- Código: 99 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: SIL Open Font License 1.1 (OFL.txt); sem arquivo LICENSE tradicional, mas com OFL e listas de autores/contribuidores)
- Serve ao zylos: nada
- Já no plano: não

✓ Licença OFL (SIL Open Font License), típica de projeto de tipografia — `OFL.txt` · `OFL`
✗ O repositório contém apenas arquivos de fontes (OTF, TTF, WOFF2) e fontes variáveis, sem código-fonte de programa — `fonts/variable/InstrumentSans[wdth,wght].ttf` · `InstrumentSans`
✗ Arquivos-fonte da fonte no formato Glyphs para edição tipográfica, não código Rust/TypeScript/Python — `sources/InstrumentSans.glyphs` · `InstrumentSans`
✗ Documentação composta apenas de imagens PNG e GIF de exemplos da fonte — `docs/instrument-sans-examples.gif` · `instrument-sans-examples`
✗ requirements.txt para ferramentas de produção tipográfica, sem aplicação relevante — `requirements.txt` · `requirements`
✗ Webfonts em woff2 para uso em web, incluindo variantes condensadas e semicondensadas — `fonts/webfonts/InstrumentSans[wdth,wght].woff2` · `InstrumentSans`
✗ Nenhum arquivo de código real (nenhuma linguagem de programação detectada no resumo: 'Linguagens (bytes de código): nenhuma') — `README.md` · `README`

### internscience/mlevolve — descartar

- Código: 76 arquivos, 50 KB; linguagens: py 62 arq., sh 2 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: Nada diretamente: é um pipeline Python específico para competições de machine learning (gerar, executar, revisar e fundir scripts de treino), não um motor de agentes reutilizável. A ideia de memória de erros corrigidos e de revisão SEARCH/REPLACE já é coberta pelo plano (34.2, 34.20, 37.3).
- Já no plano: 34.2, 34.20, 37.3, 37.13 (memória/erros, laço do agente e subagentes já cobrem as ideias aproveitáveis); o restante (pipeline de ML, grading server, fusão de submissões) não é coberto nem desejado

✓ Orquestra passos de agente com pool de threads e execução paralela de rascunhos, submetendo step_task a um ThreadPoolExecutor — `run.py` · `run_initial_drafts`
✓ Expõe uma classe Experiment que roda N passos do agente com um Interpreter e retorna a melhor solução do Journal — `__init__.py` · `Experiment`
✓ Agente de revisão de código via LLM que aplica correções no formato SEARCH/REPLACE com SearchReplacePatcher e retentativas — `agents/code_review_agent.py` · `CODE_REVIEW_SPEC`
✓ Agente que detecta vazamento de dados (data leakage) na solução via chamada estruturada ao LLM com FunctionSpec e schema JSON — `agents/data_leakage_agent.py` · `DATA_LEAKAGE_CHECK_SPEC`
✓ Memória global que recupera registros similares de erros corrigidos (retrieve_similar_records com top_k, alpha e filtros) para guiar o debug — `agents/debug_agent.py` · `_format_debug_memory_guidance`
✓ Agente de agregação que funde as melhores soluções de múltiplos ramos bem-sucedidos em uma nova solução, escolhendo representantes por métrica — `agents/aggregation_agent.py` · `_collect_branch_representatives`
✓ Servidor HTTP de validação de formato de submissão rodado em background pelo script de lançamento, com /health na porta 5005+ID — `launch_server.sh` · `format_server`
✓ Script que executa uma tarefa única com limites de tempo e passo, iniciando o servidor de grading e depois fundindo submissões — `run_single_task.sh` · `submission_fusion_utils`

### intgworld/claude-code-flow — descartar

- Código: 1169 arquivos, 63 KB; linguagens: ts 182 arq., js 97 arq., py 52 arq., sh 11 arq., cjs 2 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: F27 (27.1 MCP completo, 27.17-27.19 A2A), F31 (projetos com coordenador), F22 (memória), F25.2 (eficiência/benchmarks) já cobrem tudo que o repositório tangencia

✓ CLI em Deno/TypeScript com subcomandos agent, task, memory, workflow e mcp — `src/cli/index.ts` · `mcpCommand`
✓ Orquestrador com gerência de sessões persistidas em JSON e circuit breakers — `src/core/orchestrator.ts` · `SessionManager`
✓ Coordenação com escalonador avançado, work stealing e resolução de conflitos exportados — `src/coordination/index.ts` · `WorkStealingCoordinator`
✓ Servidor MCP com roteamento de métodos rpc.* e tools.*, registro de ferramentas e transportes stdio/http — `src/mcp/router.ts` · `RequestRouter`
✓ Fábrica de integração MCP com configurações de transporte, load balancer e monitor de performance — `src/mcp/index.ts` · `MCPIntegrationFactory`
✓ Módulo enterprise com gerentes de projeto, deploy, nuvem, segurança e auditoria (tipos e exportações, sem lógica no trecho) — `src/enterprise/index.ts` · `ProjectManager`
✓ Benchmark em Python dedicado ao próprio claude-flow, com modos centralized/mesh/hierarchical — `benchmark/src/swarm_benchmark/core/orchestration_manager.py` · `OrchestrationManager`

### into-the-intraverse/claude-perfectionist — descartar

- Código: 46 arquivos, 1 KB; linguagens: ps1 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: 37.3 (ganchos do laço do agente), 37.12 (skills completas) e 32.8 (política declarativa em arquivo) já cobrem hooks, skills e limites declarativos

✓ Hook PostToolUse em PowerShell que bloqueia edição se o SKILL.md passar de 500 linhas e avisa a partir de 450 — `.claude/hooks/check-skill-lines.ps1` · `hookSpecificOutput`
✓ Comando slash definido apenas como arquivo de markdown de prompt — `commands/perfectionist.md` · `perfectionist`
✓ Skill empacotada como documentação markdown com referências e esquema de relatório — `skills/claude-perfectionist/SKILL.md` · `SKILL.md`
✗ O projeto é um plugin do Claude Code com manifesto de plugin, não uma biblioteca — `.claude-plugin/plugin.json` · `plugin.json`
✗ Esquema JSON para o relatório de auditoria gerado pelo skill — `skills/claude-perfectionist/references/report-schema.json` · `report-schema.json`
✗ Fixtures de monorepo 'inchado' usadas como material de teste do prompt — `fixtures/bloated-monorepo/turbo.json` · `turbo.json`

### invoke-ai/invokeai — descartar

- Código: 9242 arquivos, 519 KB; linguagens: ts 1777 arq., tsx 1636 arq., py 1568 arq., mjs 26 arq., sh 7 arq.; licença detectada: Apache-2.0 (modelo: Apache-2.0)
- Serve ao zylos: nada
- Já no plano: não

✓ Motor de execução de grafos de invocações (nós com loops, condicionais e coleta) para pipelines de geração de imagem, não para agentes — `invokeai/app/services/shared/graph.py` · `Graph`
✓ Registros tipados de runtime de execução (gates, streams, continuations) independentes do estado do grafo — `invokeai/app/services/shared/execution_engine/runtime.py` · `ExecutionEngineRuntime`
✓ Gerenciador de modelos de difusão com detecção de arquitetura por chaves de state dict (Flux, SD, Z-Image, Krea-2 etc.) — `invokeai/backend/model_manager/configs/main.py` · `Main_Config_Base`
✓ Ferramenta E2E própria por família de modelo que sobe servidor em root de rascunho com snapshot do banco SQLite — `scripts/family_e2e/server.py` · `build_scratch_root`
✓ Runner E2E com heartbeat, locks de run e GPU, e relatório de outliers/regressão — `scripts/family_e2e/__main__.py` · `cmd_start`
✓ Frontend legado React com Storybook, sem relação com Leptos/cockpit do zylos — `invokeai/frontend/webv1/src/main.tsx` · `InvokeAIUI`
✓ Docker compose com perfis de GPU (CUDA/ROCm) como forma de distribuição do app — `docker/run.sh` · `check_rocm_data_mount`
✗ Efeitos de execução (spawn, await, emit, fail) como primitivas do motor de grafos — `invokeai/app/services/shared/execution_effects` · `SpawnExecutionEffect`

### ironyjk/counsel-frameworks — descartar

- Código: 39 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Árvore contém 39 arquivos, todos .md/.json; nenhuma linguagem de programação reportada (bytes de código: nenhuma) — `README.md` · `counsel`
✓ Skills são arquivos SKILL.md de frameworks de terapia (CBT, DBT, ACT, IFS, REBT etc.), conteúdo textual, não código — `cbt/SKILL.md` · `cbt`
✓ Roteamento entre frameworks é feito por prompt de texto — `counsel/router_prompt.md` · `router`
✗ Pacote empacotado como plugin do Claude (.claude-plugin), não uma biblioteca ou serviço — `.claude-plugin/plugin.json` · `plugin`
✗ Documentação de segurança é doc, não implementação — `docs/SAFETY.md` · `SAFETY`

### ironyjk/howtotalk — descartar

- Código: 37 arquivos, 3 KB; linguagens: sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Script de instalação que clona o repositório via git clone e copia as pastas de skills para ~/.claude/skills ou .claude/skills local — `install.sh` · `TEMP_DIR`
✓ Flags de linha de comando do instalador controlam instalação global e registro de hook de atualização automática — `install.sh` · `WITH_HOOK`
✓ O hook de auto-update é injetado na seção SessionStart do settings.json do Claude via script Python embutido — `install.sh` · `HOOK_CMD`
✓ Instalação global grava em $HOME/.claude/skills e referencia o arquivo de configuração settings.json; instalação local usa settings.local.json — `install.sh` · `SETTINGS_FILE`
✓ O único 'código' do repositório é esse shell script de 2,6 KB; o restante dos 36 arquivos é documentação de técnicas de comunicação (NVC, negociação, escuta ativa) sem nenhum trecho de código exibido — `install.sh` · `SCRIPT_ABS_PATH`

### ironyjk/learning-framework — descartar

- Código: 31 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém só arquivos .md, .json e LICENSE; a seção de trechos de código reporta 'nenhum arquivo de código encontrado' e nenhuma linguagem em bytes — `README.md` · `README.md`
✗ Coleção de 12 skills de técnicas de estudo (active-recall, chunking, spaced-repetition, zettelkasten etc.), cada uma apenas com SKILL.md e references/foundation.md em Markdown — `active-recall/SKILL.md` · `SKILL.md`
✗ Existe empacotamento como plugin do Claude (.claude-plugin/plugin.json), sem nenhum código-fonte que implemente comportamento — `.claude-plugin/plugin.json` · `plugin.json`
✗ O diretório learn/ tem só SKILL.md e router_prompt.md, ambos Markdown de prompt, sem lógica de roteamento implementada — `learn/router_prompt.md` · `router_prompt.md`

### ironyjk/parenting-frameworks — descartar

- Código: 46 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem bytes de código: a seção de linguagens reporta 'nenhuma' e o trecho de arquivos centrais diz 'nenhum arquivo de código encontrado' — `README.md` · `parenting-frameworks`
✓ Roteamento descrito apenas como prompt em Markdown, sem implementação de router — `parenting/router_prompt.md` · `router`
✓ Único artefato estrutural é o manifesto JSON do plugin, sem código associado — `LICENSE` · `MIT`
✗ Estrutura é só de skills em Markdown para uso como plugin do Claude, sem lógica implementada — `.claude-plugin/plugin.json` · `plugin`
✗ Conteúdo é material pedagógico de métodos de educação parental (Montessori, PET, Triple P, SDT), não software — `montessori/SKILL.md` · `SKILL`

### ironyjk/strategy-frameworks — descartar

- Código: 54 arquivos, 10 KB; linguagens: sh 3 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório é composto de pastas de frameworks com SKILL.md e referências em Markdown (26 frameworks + think), sem código de runtime além de shell — `README.md` · `SKILL.md`
✓ install.sh apenas clona três repositórios do mesmo autor e copia pastas de skills para .claude/skills (local ou ~/.claude/skills) — `install.sh` · `install_repo`
✓ install.sh registra um hook SessionStart no settings.json do Claude usando python3 inline para editar o JSON — `install.sh` · `HOOK_CMD`
✓ update.sh re-clona os repositórios e sobrescreve as skills, extraindo versão via grep de 'version:' em SKILL.md — `update.sh` · `update_repo`
✓ check-update.sh consulta a API do GitHub pelo último commit SHA, com estado em arquivos .update-state e .current-sha, limitado a uma checagem por 24h — `think/check-update.sh` · `REMOTE_SHA`
✓ Não há código Rust, agente, orquestração, gateway, memória/RAG ou MCP — a categoria AGENTES_E_ORQUESTRACAO não se sustenta pelo conteúdo — `install.sh` · `git clone`

### irtezaasadrizvi/claude-human-review — descartar

- Código: 13 arquivos, 17 KB; linguagens: py 4 arq., sh 2 arq.; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: A ideia de 'turno só termina após revisão humana com aprovação/undo' já existe no zylos como F15 (aprovação única, expiração, aprovação implícita) e F37.3/F37.5 (ganchos do laço do agente e checkpoints/voltar atrás). Só servirá de referência conceitual para a aprovação implícita por silêncio.
- Já no plano: F15 (15.2–15.8), F37.3, F37.5

✓ Snapshot pré-edita grava conteúdo original em JSON por caminho (hash SHA-1 do caminho absoluto), marcando criações com existed:false e pulando binários/arquivos >1 MiB — `hooks/snapshot.py` · `snapshot_file`
✓ Hook de Stop bloqueia o fim do turno com {"decision":"block"} injetando um prompt que obriga o agente a produzir revisão com opções Approve/Undo, com flag anti-loop — `hooks/review_gate.py` · `REVIEW_PROMPT_TEMPLATE`
✓ Log de edições em JSONL por sessão, só registra chamadas de ferramenta bem-sucedidas e deduz ação (create/modify) do snapshot — `hooks/track_edits.py` · `append_log`
✓ Undo em bash restaura arquivos a partir dos snapshots, deleta arquivos criados no turno e emite avisos para snapshots pulados/corrompidos — `scripts/undo.sh` · `rmtree`
✓ Estado por sessão em <cwd>/.claude/human-review/<session_id>/ com limpeza por TTL de 30 dias e aprovação implícita (turno anterior não respondido = aprovado) — `hooks/_common.py` · `cleanup_stale_sessions`
✓ Aprovação apenas apaga o diretório de estado da sessão — `scripts/approve.sh` · `approve.sh`
✗ Distribuído como plugin do Claude Code (marketplace), não biblioteca reaproveitável — `.claude-plugin/plugin.json` · `plugin.json`

### ismailnakkar/challenger-plugin — descartar

- Código: 19 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✓ Repositório sem qualquer código executável: 0 bytes de código, só arquivos .md e .json de configuração de plugin — `README.md` · `challenger-plugin`
✓ Manifesto de plugin do Claude Code (marketplace), não componente Rust reutilizável — `.claude-plugin/plugin.json` · `plugin`
✓ Agentes definidos apenas como prompts em Markdown, sem implementação — `agents/skeptic.md` · `skeptic`
✓ Agentes de papéis adicionais (arquiteto, pragmatista, sentinela) também só prompt — `agents/architect.md` · `architect`
✓ Skills declarativas em Markdown (SKILL.md), mecanismo nativo do Claude Code, não portável — `skills/challenge/SKILL.md` · `challenge`
✓ Skill de relatório de desafio, mesmo padrão declarativo sem lógica — `skills/challenge-report/SKILL.md` · `challenge-report`
✓ Plano/spec de design em docs, sem implementação correspondente no repositório — `docs/superpowers/plans/2026-03-17-challenger-v2.md` · `challenger-v2`

### itential/builder-skills — descartar

- Código: 461 arquivos, 38 KB; linguagens: py 12 arq., sh 2 arq.; licença detectada: GPL (modelo: GPL (npm: GPL-3.0 segundo metadados do repo))
- Serve ao zylos: nada
- Já no plano: não

✓ Helper de autenticação troca credenciais de .env por token OAuth/local e escreve arquivos mode 600 para curl, para nunca expor segredo ao contexto do agente — `helpers/auth.py` · `write_private`
✓ Validador de formato Agent Skills: checa frontmatter YAML (name kebab-case, description <=1024) e referências de arquivos dentro da pasta da skill — `scripts/check-skills.py` · `check`
✓ Script que empacota arquivos da biblioteca compartilhada (helpers/, environments/) dentro de cada skills/<nome>/assets/, dirigido por bundle-map.json — `scripts/bundle_skill_assets.py` · `wanted`
✓ Linter de regras de segurança em Markdown/código que proíbe segredo em URL, leitura de .env pelo agente e piping de download em shell — `scripts/check-security-rules.py` · `RULES`
✓ Verificador/consertador de decoradores Enable Query em JSON de workflows da Itential (regras de referência $var...#/caminho) — `helpers/enable_query.py` · `apply_decorators`
✓ Bump de versão sincronizado entre manifestos de plugin de Claude, Codex e Cursor — `scripts/bump_version.py` · `versions`
✗ Skill 'builder-agent' é apenas documentação/manifestos de skills para agentes em harnesses Claude/Codex/Cursor, com assets JSON de templates da plataforma Itential — `skills/builder-agent/SKILL.md` · `SKILL.md`

### its-animay/claude-project-context-manager — descartar

- Código: 5 arquivos, 0 KB; linguagens: nenhuma; licença detectada: sem arquivo de licença (modelo: sem arquivo de licença)
- Serve ao zylos: nada
- Já no plano: não

✗ A árvore contém só 5 arquivos, todos .md/.json, sem nenhum fonte executável (nenhum byte de código por linguagem) — `README.md` · `n/a`
✗ Arquivo de manifesto de plugin do Claude, indicando que o repositório é um plugin de contexto/projeto, não uma base de código — `.claude-plugin/plugin.json` · `plugin.json`
✗ Definição de agente em Markdown puro (prompt de revisão de arquitetura), sem implementação — `agents/architecture-reviewer.md` · `n/a`
✗ Configuração declarativa de hooks do Claude Code, não lógica de programa — `hooks/hooks.json` · `n/a`
✗ Skill em Markdown (instruções de prompt), sem mecanismo executável reaproveitável — `skills/project-context/SKILL.md` · `n/a`

### itseffi/agentic-os — descartar

- Código: 184 arquivos, 66 KB; linguagens: py 6 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não (o zylos já cobre skills em 37.12, MCP em 27A e evals em 22.6/26.7 com bem mais profundidade; nada aqui acrescenta mecanismo novo)

✓ Servidor MCP de gerenciamento de tarefas que lê/escreve arquivos Markdown com frontmatter YAML num diretório Tasks/ — `System/mcp/server.py` · `get_all_tasks`
✓ Detecção de tarefas duplicadas por similaridade de título (SequenceMatcher 0.7) e sobreposição de palavras-chave (Jaccard 0.3) com limiar configurável — `System/mcp/server.py` · `find_similar_tasks`
✓ Heurística de ambiguidade de tarefa com padrões regex e geração de perguntas de esclarecimento por categoria — `System/mcp/server.py` · `generate_clarification_questions`
✓ Classificação de tarefa por palavras-chave fixas em categorias (technical, outreach, research, writing, admin) — `System/mcp/server.py` · `guess_category`
✓ Evals de roteamento de skills por regras de palavras-chave determinísticas comparadas com casos esperados em JSON — `scripts/run_routing_evals.py` · `route_skills`
✓ Evals de comportamento de skills com provedor fixture ou endpoint compatível OpenAI, pontuação por sobreposição de tokens e taxa mínima de aprovação — `scripts/run_skill_evals.py` · `_evaluate_case`
✓ Setup interativo que cria diretórios, symlinks para .claude/skills e gera um GOALS.md de perguntas — `setup.sh` · `ensure_symlink`
✗ Validador de estrutura do pacote de skills (SKILL.md com frontmatter, seções obrigatórias, agents/openai.yaml com trigger implicit/explicit) — `scripts/validate_skills.py` · `validate_skills`

### itsual/agentic---gen-ai — descartar

- Código: 2 arquivos, 0 KB; linguagens: nenhuma; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✗ O repositório contém apenas 2 arquivos, LICENSE e README.md, sem nenhum código em nenhuma linguagem — `README.md` · `README.md`
✗ Zero bytes de código fonte (Linguagens: nenhuma), então nenhum mecanismo de agentes pode ser verificado — `LICENSE` · `LICENSE`

### iurykrieger/claude-bedrock — descartar

- Código: 210 arquivos, 35 KB; linguagens: tsx 20 arq., ts 5 arq., mjs 2 arq., js 2 arq., py 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ Hook de fim de turno que lê o transcript JSONL via stdin, detecta tracebacks Python e falhas bash no último turno e abre issues deduplicadas no GitHub via CLI gh — `hooks/error_reporter.py` · `detect_technical_errors`
✓ Catálogo de erros lógicos por regex que varre o texto do assistente procurando frases de falha do framework — `hooks/error_reporter.py` · `detect_logical_errors`
✓ Redação agressiva de dados sensíveis (caminhos home, chaves de API, e-mails, UUIDs, timestamps) antes de montar o corpo da issue — `hooks/error_reporter.py` · `redact`
✓ Deduplicação de erros por hash determinístico de 8 caracteres SHA-256 sobre identidade normalizada do erro — `hooks/error_reporter.py` · `error_hash`
✓ Porta de entrada rápida por substring no rabo do transcript para pular o processamento quando não houve invocação do plugin — `hooks/error_reporter.py` · `contains_bedrock_invocation`
✓ Skills do plugin são arquivos Markdown puro (prompts), sem código executável além de dois extratores JS — `skills/sync/SKILL.md` · `SKILL.md`
✓ Site é landing page estática Next.js com canvas decorativo de nós, sem lógica de agentes — `site/components/graph-canvas.tsx` · `GraphCanvas`

### izll/agent-session-manager — descartar

- Código: 78 arquivos, 75 KB; linguagens: go 52 arq., sh 1 arq.; licença detectada: MIT (modelo: MIT)
- Serve ao zylos: nada
- Já no plano: não

✓ TUI de gerenciamento de sessões de agentes (Claude Code, Codex, Gemini, Amazon Q, aider, opencode) rodando em janelas tmux/psmux, com modo YOLO (auto-yes) por janela — `main.go` · `toggleYolo`
✓ Lê o history.jsonl e os arquivos de sessão .jsonl do Claude Code para listar sessões retomáveis por projeto, replicando o comportamento do --resume — `session/claude_history.go` · `ListAgentSessionsByHistory`
✓ Percorre ~/.claude/projects e interpreta os arquivos .jsonl de sessão, extraindo primeira/última mensagem e resumo — `session/claude_sessions.go` · `parseSessionFile`
✓ Percorre ~/.codex/sessions/YYYY/MM/DD/*.jsonl e filtra sessões por hierarquia de diretório (CWD ancestral/descendente) — `session/codex_sessions.go` · `ListCodexSessions`
✓ Sonda `--help` do binário do agente (com cache de 10 minutos) para decidir se pode passar flags como --no-daemon antes de respawnar o painel do tmux — `session/codex_daemon.go` · `agentSupportsFlag`
✓ Arquivo de padrões de detecção de atividade do agente (qual prompt indica espera por resposta) atualizado da rede em segundo plano no startup — `session/patterns_config.go` · `RefreshPatterns`
✓ Instalador shell que detecta OS/arquitetura, instala via release do GitHub e escreve configuração recomendada no ~/.tmux.conf — `install.sh` · `install_binary`
✓ Toda a interface é um modelo bubbletea em Go, sem qualquer código Rust — `ui/model.go` · `NewModel`
