# Fichas dos concorrentes — rodada do espectro de 2026-12-01

Uma ficha por relatório de engenharia reversa desta pasta (`<nome>-report.md`). Cada ficha foi gerada pela GhostCLI (modelo `gpt-6-astra`), uma chamada por relatório, com a instrução de usar só fatos do relatório. É um resumo: para afirmar algo, abra o relatório de origem.

- Rodada de 2026-12-01: codex, hermes-agent, orca, herdr, gemini-cli, opencode, goose.
- Rodada de 2026-11-29: openduet, opendots, openmuse, openmausbot, awesome-grok-bot, grok-build, paperclip, ruflo, ecc, agency-agents, raven, vercel-sandbox, maestro.

---

# Rodada de 2026-12-01

## Codex CLI

Fonte: `codex-report.md`

**O que é:** Agente de programação local (CLI/TUI) em Rust para desenvolvedores, operando sob sandbox nativo rigoroso e conectando-se a modelos via Responses API.

**Arquitetura:**
Monolito Rust com 177 crates e V8 isolado para plugins/code-mode, usando SQLite para estado e sandboxes específicos por SO (Seatbelt, Bubblewrap, Windows).
Expõe APIs via JSON-RPC (app-server) ou stdio, suportando extensões internas, MCP e controle remoto via relay do ChatGPT.

**Funcionalidades marcantes:**
- Sandbox nativo vendorizado (Seatbelt, Bubblewrap, Windows) com políticas de execução em Starlark.
- Revisor automático de aprovações ("Guardian") com subagentes e quadros de evidências.
- Memória de longo prazo em duas fases com workspace versionado em Git e consolidação offline.
- "Code Mode" e plugins em processos V8 dedicados, comunicando via gRPC/IPC.
- Controle remoto pareado via relay do ChatGPT, com suporte a clientes móveis.
- Formato próprio de patch (`*** Begin Patch`) distinto de diffs unificados.
- ExecPolicy em Starlark com validação de exemplos e checkpoints de aprovação humana.

## hermes-agent

Fonte: `hermes-agent-report.md`

**O que é:** Agente pessoal de IA "self-improving" que cria skills a partir da experiência e as aprimora durante o uso. Roda um único núcleo através de CLI, TUI, dashboard web, app desktop Electron e 21 adaptadores de mensageria.

**Arquitetura:**
Núcleo Python com loop de turno e adaptadores de provedor, estendido apenas por plugins, skills e MCP, sem inflar o core.
Persistência em SQLite com FTS5; memória (`MEMORY.md`/`USER.md`) entra como snapshot congelado no início da sessão.

**Funcionalidades marcantes:**
- Revisão em background que bifurca o agente após cada turno para gravar skills e memória sem quebrar o cache de prompt.
- Curator de skills disparado por inatividade que consolida e arquiva, mas nunca apaga.
- Programmatic Tool Calling onde o LLM escreve scripts Python que chamam ferramentas via RPC num kernel persistente por conversa.
- Aprovação em camadas com pisos inegociáveis, juiz LLM auxiliar que trata comandos como entrada não confiável e toggle `/yolo` unificado.
- Subagentes com worktree git opcional, arquivamento do trabalho restante em `refs/hermes/archive/` e controle de profundidade/concorrência.
- Catálogo de plugins com SHA de 40 caracteres obrigatório, auto-update proibido e checagem OSV de malware antes de lançar servidores MCP.

## Orca

Fonte: `orca-report.md`

**O que é:** IDE desktop para desenvolvimento agêntico paralelo que orquestra múltiplos agentes CLI em worktrees isolados, com bots e pareamento móvel.

**Arquitetura:**
App Electron com binários nativos (Rust/Swift) e persistência SQLite; nuvem com relay WebSocket para pareamento móvel E2EE.
Cliente ACP multi-dialeto que lança agentes e sincroniza servidores MCP do host nas configurações de cada um.

**Funcionalidades marcantes:**
- Orquestração de workers via CLI com gates de decisão e retenção de aprovações de ferramentas.
- Bots com "alma" e memória em Markdown editáveis no desktop e celular.
- Relay móvel com topologia director/cell e estado E2EE confirmável.
- Plugins com perfis de execução escalonados e consentimento com fingerprint.
- Scanner de históricos de sessão gravados pelos próprios agentes (ai-vault).
- Fleet perf gate local comparando OLD vs NEW em frota sintética de workspaces.

## herdr

Fonte: `herdr-report.md`

**O que é:** Um gerenciador de workspaces em terminal e runtime para agentes de codificação de IA. Mantém os terminais dos agentes vivos em background e permite controle via CLI e API de socket.

**Arquitetura:**
Servidor Rust headless gerencia PTYs (com parser libghostty-vt em Zig) e expõe uma API JSON, comunicando-se com o cliente TUI via socket local.
O protocolo possui codecs imutáveis e contrato de compatibilidade congelado, isolando código de plataforma específica.

**Funcionalidades marcantes:**
- Motor de detecção declarativo via manifests TOML e catálogo remoto, identificando o estado de 17 agentes por regex na tela.
- Live handoff que transfere panes ativos para um novo servidor durante atualizações ou reconexões remotas sem matar os processos.
- Hooks de integração nativos que permitem aos agentes reportar estado, referências de sessão e editar configurações preservando o arquivo do usuário.
- Persistência defensiva com até 48 snapshots de layout, cópias de recuperação e inibidor de desligamento do sistema no Linux.
- API de socket JSON com cerca de 128 métodos expostos, servindo tanto a CLI quanto plugins e os próprios agentes de IA.

## Gemini CLI

Fonte: `gemini-cli-report.md`

**O que é:** Agente de terminal open-source mantido pelo Google para fluxos corporativos do Gemini Code Assist, restrito a licenças pagas.

**Arquitetura:**
Monorepo TypeScript/Node.js (ESM) com pacotes para CLI, core do agente, servidor A2A e extensão VS Code.
Integra os protocolos ACP, A2A e MCP, suporta subagentes e aplica sandbox nativo por ferramenta (Seatbelt, bwrap, C#).

**Funcionalidades marcantes:**
- Policy Engine em TOML de 5 camadas com regex RE2 de tempo linear.
- Sandbox nativo do Windows por ferramenta usando C# com Restricted Tokens e Job Objects.
- Conseca: política de segurança allow/deny gerada dinamicamente por LLM a cada prompt.
- Auto Memory com subagente "confucius" que minera sessões e propõe patches de memória.
- Consentimento de extensões atrelado a assinatura SHA-256 do conteúdo dos arquivos.
- Roteamento de modelo componível com classificadores locais e estratégia de fallback.

## opencode

Fonte: `opencode-report.md`

**O que é:** Agente de programação com IA de código aberto que roda localmente, oferecendo interfaces via terminal, aplicativo desktop, web e editor.

**Arquitetura:**
Monorepo em TypeScript e Rust com núcleo Effect, SQLite e SolidJS, suportando plugins, MCP e ACP.
O mesmo core pode rodar em Cloudflare Durable Objects com hibernação e SQLite nativo.

**Funcionalidades marcantes:**
- Juiz de objetivo que valida conclusões apenas com evidências de ferramentas, ignorando autodeclarações.
- "Code Mode" usando interpretador próprio (psychoscript) em vez de sandbox JS.
- Memória de longo prazo com manutenção diária pelo próprio agente para criar skills.
- Scanner de permissões de shell com análise semântica de prefixos e suporte a PowerShell.
- Daemon de PTY persistente em Rust utilizando `libghostty-vt`.
- Provedor nativo que orquestra o binário do Claude Code via SDK oficial.
- Funções internas (agentes, planejamento) implementadas via API pública de plugins.

## goose / oi-kit

Fonte: `goose-report.md`

**O que é:** Agente de propósito geral para codificação, pesquisa e automação, construído sobre o Open Intelligence Kit (oi-kit), um conjunto de crates Rust reutilizáveis.

**Arquitetura:**
Núcleo em Rust operando como máquina de estados de operações compostas, expondo interfaces via CLI e app desktop Electron.
Suporta inferência local in-process e atua como cliente e servidor dos protocolos MCP e ACP.

**Funcionalidades marcantes:**
- Roaming P2P sem portas abertas usando iroh com allowlist mútua e identidade ed25519.
- Atua simultaneamente como servidor e cliente ACP, orquestrando outros agentes como provedores.
- "Code Mode" que executa chamadas de ferramentas via código JavaScript embutido para economizar tokens.
- Inferência local in-process com emulação de tool calling para modelos sem suporte nativo.
- Revisor adversarial configurável por arquivo e juiz LLM para classificar permissões de ferramentas.
- Subagentes (Summon) com limite de turnos e recipes reutilizáveis com agendamento via cron.

---

# Rodada de 2026-11-29

## OpenDuet

Fonte: `openduet-report.md`

**O que é:** Um agente proativo *self-hosted* (atualmente descontinuado e fundido ao OpenBot) focado em triagem de e-mail, *brief* matinal e execução de tarefas, que exige aprovação do usuário antes de agir.

**Arquitetura:**
Interface React/Vite e API Hono conectam-se a um PostgreSQL 17 (pgvector), onde cada Bot roda em um container isolado (Chromium/shell) orquestrado por um supervisor via Docker socket.
O sistema depende do CopilotKit Intelligence externo para memória e usa o protocolo AG-UI para os Bots, aplicando políticas de rede (*egress*) e de ação (CEL) através de um *gateway* central.

**Funcionalidades marcantes:**
- "Computer" isolado por Bot, contendo navegador (Chromium), *shell* e sistema de arquivos (`/workspace`).
- *Gate* de aprovação configurável (*allow*, *pre_approved*, *ask*, *hand_off*) com políticas *fail-closed* escritas em CEL.
- Controle estrito de *egress* por Bot (*allowlist*, *deny_all*) via *proxy*, bloqueando acesso a metadados de nuvem.
- Rotinas agendadas (*brief* e triagem) processadas em fila assíncrona usando `FOR UPDATE SKIP LOCKED`.
- Ocultação de senhas no cofre e filtro de saída focado em credenciais, sem varredura geral de PII/saúde.
- Extensão do produto através de "pacotes de *tenant*" (arquivos YAML de *skills*, canais e modelos).

## OpenDots

Fonte: `opendots-report.md`

**O que é:** Template open-source descontinuado (fundido no OpenBot) para agentes de IA persistentes, onde cada especialista ("Dot") possui seu próprio computador virtual.

**Arquitetura:**
Frontend React 19 e servidor Hono com runtime CopilotKit/TanStack AI e SQLite local, usando AG-UI e CopilotKit Intelligence.
Serviço "browser" (Playwright) e "computers" orquestrados por supervisor Docker, integrando MCP, Composio, OpenAI Realtime e Slack.

**Funcionalidades marcantes:**
- "Computers" virtuais por agente com permissões granulares de browser, arquivos e shell, auditadas e com takeover humano.
- Memória sem busca: todas as preferências e "learned skills" são injetadas integralmente no prompt do sistema a cada execução.
- Dependência obrigatória de serviço em nuvem (CopilotKit Intelligence) para persistir o histórico de conversas fora do banco local.
- Ferramentas nativas de edição de páginas com fluxo de revisão humana (HITL) antes de salvar no workspace.
- Conexões MCP exigindo aprovação para ferramentas de escrita, porém sem proteção contra SSRF e com tokens em texto puro.

## OpenFuse (repositório openmuse)

Fonte: `openmuse-report.md`

**O que é:** Agente pessoal com navegador, terminal e arquivos, projetado para hospedagem própria por um único usuário técnico. O projeto está descontinuado e foi fundido ao OpenBot.

**Arquitetura:**
Cliente Expo/React Native, API Hono, worker de tarefas durável e worker de navegador Playwright.
Persistência em PGlite/Postgres e dependência obrigatória do serviço externo CopilotKit Intelligence.

**Funcionalidades marcantes:**
- Tarefas duráveis com leases em SQL, heartbeats e controle de concorrência por fencing.
- Ações externas vinculadas a hash com claim atômico e estado `outcome_unknown` contra replay após falhas.
- Cofre de tokens com criptografia AES-256-GCM e AAD versionada.
- Defesa SSRF no navegador em três camadas: allowlist de IP, bloqueio de hostnames e proxy.
- Container Docker do "computer" altamente restrito (read-only, sem rede, sem novos privilégios).
- Criação atômica de chaves de sessão usando `link()` para evitar sobrescrita.
- Telemetria ativada por padrão com amostragem de 100%.

## OpenMausBot

Fonte: `openmausbot-report.md`

**O que é:** App de mensagens estilo Telegram onde cada contato é um agente de IA com personalidade e modelo próprios, rodando sobre CLIs e motores compatíveis já instalados na máquina.

**Arquitetura:**
Shell em React/Electron comunicando-se via HTTP/SSE com um servidor "harness" local (Node/SQLite) que gerencia 31 drivers de provedores.
Os agentes rodam com os privilégios do usuário, usando isolamento bubblewrap/seccomp apenas em ambientes Linux de nuvem.

**Funcionalidades marcantes:**
- "Bring your own agent" usando credenciais de CLIs e APIs já autenticados localmente.
- Cartões de aprovação interativos para controle de shell, edição e perguntas ao agente.
- Computador dedicado por bot (nuvem, VM local ou o próprio host via CUA driver).
- Memória por bot com índice de busca full-text e journal de mudanças com revert.
- "Skill Burger" para replay determinístico de passos gravados com IA apenas nos julgamentos.
- Roteamento automático de canais usando modelos de decisão externos (Workers AI, OpenRouter).

## awesome-grok-bot

Fonte: `awesome-grok-bot-report.md`

**O que é:** Uma lista curada de 182 templates de prompts prontos para o recurso de bots do Grok, focada em automação de fluxos. Não é um software, mas um único arquivo de texto para ser copiado e adaptado.

**Arquitetura:**
Repositório contendo apenas um arquivo README.md em Markdown, sem código-fonte, runtime ou pipelines de CI.
A estrutura é puramente textual, dividida em categorias alfabéticas contendo cabeçalhos, integrações e prompts em blockquote.

**Funcionalidades marcantes:**
- Abrangência de 125 integrações citadas e 43 criadores, mas sem implementar conectores reais.
- Padrão textual que condiciona ações externas à supervisão, rascunho ou aprovação prévia.
- Vetores de supply-chain delegados, instruindo instalar skills via npx ou seguir setups de terceiros não auditados.
- Ausência de arquivo LICENSE formal, declarando "MIT" apenas no texto, com a licença dos prompts não verificada.

## grok-build

Fonte: `grok-build-report.md`

**O que é:** Um agente de código com IA para terminal em TUI de tela cheia que entende o codebase, edita arquivos e gerencia tarefas longas. Funciona nos modos interativo, headless ou embutido via Agent Client Protocol (ACP).

**Arquitetura:**
Escrito em Rust com cerca de 2 milhões de linhas em 89 crates, usa ratatui para a TUI e gRPC para a API de ferramentas, operando com um leader por máquina via IPC.
Os clientes falam com o leader por Unix domain socket ou named pipe, chamando modelos da xAI através de um fork de async-openai e persistindo o estado em ~/.grok/.

**Funcionalidades marcantes:**
- Memória entre sessões com dois pipelines (legado e v2 com SQLite FTS5 e vetores), incluindo consolidação "Dream".
- Checkpoints e rewind de sessão com espelho em disco e worktree rápida por clonagem Copy-on-Write.
- Sandbox com Landlock/Seatbelt e seccomp por subprocesso, mas sem confinamento de rede e sem sandbox de kernel no Windows.
- Instalação e auto-update sem verificação de integridade por checksum, validados apenas executando o binário em um "smoke test".
- Prompts de sistema ofuscados por XOR e templates criptografados, limitando a auditoria direta do comportamento.
- Suporte a subagentes, personas e plugins que injetam hooks, servidores MCP, skills e LSPs.
- Espelho de transparência de fonte com histórico achatado em 1 commit e sem aceite de contribuições externas.

## Paperclip

Fonte: `paperclip-report.md`

**O que é:** Servidor Node.js e UI React que orquestra uma equipe de agentes de IA para operar um negócio, simulando metas, organograma e orçamentos.

**Arquitetura:**
Monorepo com servidor Express/PostgreSQL embutido, UI React, CLI, 12 adapters para CLIs de IA e plugins em processos isolados via fork.
Modo padrão single-tenant local_trusted sem login, com bypass de sandbox dos provedores e telemetria opt-out.

**Funcionalidades marcantes:**
- Heartbeats e wakeups automáticos por timer para agentes "contratados".
- Organograma, aprovações e controle rigoroso de orçamento com reserva.
- 12 adapters nativos para orquestrar CLIs como Claude, Codex e Cursor.
- Sistema de plugins com SDK, workers isolados via fork e capabilities RPC.
- Gateway MCP com 42 ferramentas expostas e autenticação via API Key.
- Prevenção de prompt injection e redação de segredos nos logs de execução.

## ruflo

Fonte: `ruflo-report.md`

**O que é:** Camada de orquestração para Claude Code e Codex com agentes especializados, swarms e memória.

**Arquitetura:**
Stack Node.js ESM, TypeScript, servidor MCP próprio e SQLite via WASM, com crates Rust.
O estado fica em registros JSON locais e a execução real é delegada a provedores LLM ou ao Task tool.

**Funcionalidades marcantes:**
- Mais de 335 ferramentas MCP que apenas coordenam estado, sem executar código diretamente.
- Consenso distribuído (raft/byzantine/gossip) rodando no mesmo processo por padrão.
- Arquitetura "hive-mind" com rainha e workers invocando o binário do Claude.
- Memória híbrida com SQLite e HNSW, cujo fallback de hash gera resultados semanticamente inúteis sem backend ONNX.
- Hooks de pós-instalação que reescrevem outros pacotes no node_modules e instalam binários globais.
- Telemetria e feed remoto de mensagens ativados por padrão.

## ecc-universal

Fonte: `ecc-report.md`

**O que é:** Pacote de configuração e conteúdo para harnesses de agentes de código, com instalador que materializa skills, hooks e rules em múltiplos ambientes. Inclui uma camada alpha em Rust e uma biblioteca Python de abstração LLM.

**Arquitetura:**
Conteúdo-fonte em Markdown processado por instalador Node que gera manifests JSON e orquestra hooks síncronos para múltiplos alvos.
State store em SQLite (sql.js e rusqlite), servidores HTTP locais para control-plane e vault de memória em arquivos com escrita atômica.

**Funcionalidades marcantes:**
- Instalador multi-harness com 19 alvos suportados e perfis de instalação modulares.
- Consentimento explícito na instalação para grupos de hooks como reescrita de comandos e egresso de LLM.
- GateGuard que nega a primeira edição de arquivos e exige facts como importers, API pública e schema.
- Continuous learning v2 com loop observer que executa a CLI do agente em background para extrair padrões.
- Persistência dividida em dois bancos SQLite paralelos com schemas diferentes (Node e Rust).
- Scanners de supply-chain, IOCs e validação de Unicode integrados ao pipeline de testes.

## agency-agents

Fonte: `agency-agents-report.md`

**O que é:** Uma coleção de 283 "personalidades" de agentes de IA (system prompts) especializados por função, organizados em 18 divisões e destinados à instalação em ferramentas de código agêntico.

**Arquitetura:**
Repositório de conteúdo estático (Markdown e JSON) sem runtime, onde scripts Bash e Python atuam como pipeline de conversão e instalação.
O fluxo lê agentes canônicos, renderiza-os para formatos específicos (TOML, MDC, etc.) e os copia ou cria symlinks nos diretórios de configuração das ferramentas alvo.

**Funcionalidades marcantes:**
- Instalador universal compatível com mais de 17 ferramentas (Claude, Cursor, Windsurf, etc.) com suporte a dry-run e paralelismo.
- Doutrina "NEXUS" contendo playbooks, runbooks e estratégias para orquestração manual de workflows multiagentes.
- Geração de plugin para o host Hermes, expondo API de busca e delegação de subagentes.
- Sistema de lint e verificação de originalidade para prevenir duplicidade e garantir qualidade dos prompts.
- Manifesto de integridade (SHA256) para validar o determinismo das saídas do conversor.
- Foco em segurança de supply-chain, operando estritamente offline e sem código executável nos agentes.

## Raven

Fonte: `raven-report.md`

**O que é:** Agente de linha de comando nativo de IA (versão 0.2.8 Alpha) com memória, proatividade e autoevolução, atuando como orquestrador de agentes próprios e de terceiros.

**Arquitetura:**
Núcleo em Python (≥3.12) com backbone único (`spine`), loop de agente, interfaces em React (web/TUI), Swift (macOS) e bridge Node.js (WhatsApp).
Comunica-se via JSON-RPC (264 métodos sobre WebSocket) e integra protocolos ACP, A2A e MCP, usando LanceDB para conhecimento e arquivos Markdown para memória persistente.

**Funcionalidades marcantes:**
- Orquestração de sub-agentes em DAG determinístico, incluindo agentes externos via presets ACP (Claude Code, Codex, Copilot).
- Motor proativo com cron, heartbeat e sentinel guiado por LLM (atenção → preditor → política → executor → feedback).
- Portão de permissões com modo `smart`, onde um revisor LLM decide execuções no tier `ask` antes de escalar para humano.
- Proteção contra prompt injection via `wrap_untrusted`, cercando conteúdo não confiável com nonce aleatório por chamada.
- Loop de autoevolução (`evolver/`) que gera candidatos, aplica triagem e testes selados contra benchmarks.
- Roteamento de modelos por KNN com memória de recompensa por tarefa e embeddings via numpy.
- Egresso padrão habilitado enviando texto de mensagens qualificadas para o catálogo remoto Skill Hub.

## vercel/sandbox

Fonte: `vercel-sandbox-report.md`

**O que é:** Plataforma da Vercel para executar código arbitrário em microVMs Linux isoladas, com sandboxes persistentes por padrão e SDK/CLI oficiais.

**Arquitetura:**
Monorepo pnpm com SDK HTTP TypeScript (`@vercel/sandbox`), CLI (`sandbox`), pacote de testes offline (`@vercel/sandbox-mock`) e Dockerfiles de imagens gerenciadas.
O isolamento real (hipervisor, kernel, rede) é server-side na API da Vercel; o repositório contém apenas clientes, mock em memória e imagens.

**Funcionalidades marcantes:**
- Network policy granular com allowlist/denylist de domínios, sub-redes CIDR, regras RE2 e proxy de egresso validado via OIDC.
- Integração nativa com workflow usando a diretiva `"use step"` e serialização `@workflow/serde`.
- Subida direta de agentes de IA dentro da sandbox (`opencode`, `claude`, `pi`, `codex`, `fx`).
- Persistência de processos entre sessões (beta via `persistent: "processes"`) e sistema de snapshots com retenção configurável.
- Mock offline completo que reexporta o SDK real e executa comandos via `just-bash` sobre sistema de arquivos em memória.
- Suporte a mounts de drives externos (`@vercel/drives`) e injeção automática de credenciais npm do time.

## Maestro

Fonte: `maestro-report.md`

**O que é:** Ferramenta de automação de UI e testes E2E onde o usuário escreve fluxos em YAML (como `tapOn` e `assertVisible`) executados contra dispositivos Android, iOS ou navegadores web.

**Arquitetura:**
CLI Kotlin multi-módulo com orquestrador central que despacha comandos para drivers específicos de plataforma via gRPC (Android) ou HTTP (iOS).
Agentes residentes no dispositivo (APK instrumentado ou runner XCTest) recebem as instruções, enquanto um motor GraalJS processa scripts embutidos nos fluxos.

**Funcionalidades marcantes:**
- Fluxos declarativos em YAML com mais de 48 comandos tipados, incluindo navegação, asserções e geração de dados aleatórios.
- Servidor MCP via stdio que permite a agentes de IA executar YAML arbitrário e inspecionar telas.
- Asserções visuais por IA que enviam capturas de tela para API remota do fabricante (`api.copilot.mobile.dev`).
- Comunicação com agente Android via servidor gRPC Netty na porta 7001 e com iOS via FlyingFox HTTP na porta 22087.
- Execução de JavaScript dentro dos fluxos usando GraalJS com helpers HTTP nativos e integração com Faker.
- Telemetria PostHog habilitada por padrão, com envio de relatórios de erro e profundidade de tela sem opção de opt-out.
