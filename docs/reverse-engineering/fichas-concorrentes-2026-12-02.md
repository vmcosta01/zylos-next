# Fichas dos concorrentes — rodada do espectro de 2026-12-02

Uma ficha por relatório de engenharia reversa desta rodada (`<nome>-report.md`). Cada ficha foi gerada pela GhostCLI (modelo `gpt-6-astra`), uma chamada por relatório, com a instrução de usar só fatos do relatório. É um resumo: para afirmar algo, abra o relatório de origem.

- Rodada de 2026-12-02: openhuman, openclaw, crewai, nanoclaw, picoclaw, zeroclaw, trustclaw, dioxus, hermes-mobile, elephant-goldfish-model, openbot.
- O rerun-build/rerun foi analisado em outra sessão (`rerun-build-report.md`) e não está nesta rodada.

---

## OpenHuman

Fonte: `openhuman-report.md`

**O que é:** Um harness open-source de agentes em Rust focado em performance, oferecendo aplicativo desktop e biblioteca embutível.

**Arquitetura:**
Cadeia de crates estratificada validada por CI, onde camadas superiores dependem apenas das inferiores sem reexportações em bloco.
Shell desktop Tauri 2 com frontend React e núcleo Tokio interno, expondo API JSON-RPC 2.0 local.

**Funcionalidades marcantes:**
- Gate único de aprovação persistido para ferramentas com efeitos externos, operando em modo supervisionado por padrão.
- Carregamento de módulos nativos validados por digest SHA-256 fixado por plataforma.
- Busca de ferramentas plugável com fallback BM25 e suporte a ranker remoto.
- Navegador automatizado baseado em referências de acessibilidade com bloqueio obrigatório antes de pagamentos.
- Sandbox de execução em duas etapas (admissão de plano e execução) com múltiplos backends.
- Bearer token RPC mantido fora do ambiente do processo para evitar vazamentos.

## OpenClaw

Fonte: `openclaw-report.md`

**O que é:** Gateway de IA multicanal open-source que roda localmente no computador do usuário e se integra aos seus aplicativos de mensagem.

**Arquitetura:**
Núcleo em TypeScript com servidor HTTP e WebSocket multiplexado e runtime de agente, usando SQLite ou Postgres para persistência.
Workspace pnpm com pacotes internos, crates Rust para transporte e aplicativos nativos para iOS, Android, macOS e Linux.

**Funcionalidades marcantes:**
- Suporte a 28 canais de mensagem como plugins, incluindo A2A, Matrix e Signal.
- Autoridade de turno congelada por requisição derivada de escopos de operador.
- Sandbox de ferramentas plugável com backends Docker, Podman e SSH.
- Dispositivos conectados como nós do agente para chat, voz e automação.
- Esquemas de estado SQL versionados com busca vetorial e texto completo.
- Exposição nativa de servidores MCP e protocolo Agent-to-Agent.

## CrewAI

Fonte: `crewai-report.md`

**O que é:** Framework Python para orquestrar agentes de IA autônomos com papéis definidos e fluxos de trabalho estruturados.

**Arquitetura:**
Workspace Python modular (hatchling/uv) que separa núcleo, CLI, ferramentas e memória em pacotes isolados.
Modelo dual de composição: "Crews" (agentes em processos sequenciais ou hierárquicos) e "Flows" (DSL com decoradores e persistência).

**Funcionalidades marcantes:**
- Memória unificada com análise por LLM e score composto de semântica, recência e importância.
- Protocolo A2A nativo para delegação de tarefas, autenticação e descoberta de agent cards.
- DSL de Flows com combinadores lógicos, feedback humano assíncrono e persistência SQLite.
- Sistema de Skills com cache global, frontmatter YAML e distribuição via CLI.
- Scaffolding que gera instruções nativas para agentes de codificação (AGENTS.md, CLAUDE.md).
- Quarentena de dependências de três dias e fixação de versões por motivos de supply-chain.
- Checkpoints de execução com operações de diff, resume e poda via CLI.

## NanoClaw

Fonte: `nanoclaw-report.md`

**O que é:** Assistente pessoal de IA que executa agentes em containers Linux isolados, focado em ser leve, seguro e personalizável pelo próprio usuário.

**Arquitetura:**
Host único em Node.js com banco SQLite central que roteia mensagens para containers Docker.
Os containers rodam um agent-runner em Bun, comunicando-se com o host via dois bancos SQLite por sessão (inbound e outbound).

**Funcionalidades marcantes:**
- Execução de agentes isolados em containers Docker com opção de bloqueio total de rede externa.
- Extensão do sistema via "skills" que aplicam alterações determinísticas e idempotentes no código-fonte.
- Memória do agente em arquivos Markdown gerenciados pelo runner, sem leitura direta pelo host.
- Gateway de credenciais obrigatório com fluxo de aprovação humana para ações privilegiadas.
- Proteção contra ataques de symlink originados do container usando a flag O_NOFOLLOW.
- Instalação e diagnóstico de falhas assistidos por Claude Code em modo de apenas leitura.

## PicoClaw

Fonte: `picoclaw-report.md`

**O que é:** Assistente pessoal de IA ultraleve voltado para hardware de borda, operando como gateway para canais de chat e provedores de LLM.

**Arquitetura:**
Backend em Go com painel web embutido, integrando 21 canais de comunicação e 42 provedores de LLM.
Isolamento multiplataforma de subprocessos e roteamento de modelos baseado em classificador de complexidade local.

**Funcionalidades marcantes:**
- Auto-evolução de skills com geração por LLM, revisão e aplicação com backup.
- Hooks internos ou externos via JSON-RPC para interceptar, modificar ou abortar interações.
- Motor de contexto Seahorse em SQLite com busca FTS5 e resumos hierárquicos.
- Cadeia de fallback de modelos com cooldown e limitador de taxa por provedor.
- Builds nativos para arquiteturas de baixo custo como RISC-V, LoongArch e MIPS LE.
- Filtro automático de dados sensíveis antes do envio ao LLM.

## ZeroClaw

Fonte: `zeroclaw-report.md`

**O que é:** Um runtime de agente pessoal em Rust que unifica múltiplos canais de comunicação para executar ações via LLMs e ferramentas na máquina do usuário.

**Arquitetura:**
Binário modular em Rust (Tokio, axum) com crates independentes para provedores, canais, memória e plugins WASM.
Gateway HTTP/WebSocket, painel web em React, cliente TUI (zerocode) e relay mTLS para acesso remoto seguro.

**Funcionalidades marcantes:**
- Suporte nativo a dezenas de canais (Discord, Telegram, Slack, WhatsApp, Matrix) e provedores de LLM.
- Motor SOP (Standard Operating Procedure) com gatilhos, fluxo de aprovação, auditoria e persistência SQLite.
- Sistema de plugins em WASM (Component Model) com controle de egress, segredos e assinatura Ed25519.
- Múltiplos backends de sandbox de sistema operacional (Landlock, Firejail, Bubblewrap, Docker, Seatbelt).
- Relay cego mTLS que permite o acesso remoto a daemons atrás de NAT sem expor o tráfego interno.
- Recibos HMAC opt-in para detectar e prevenir execuções de ferramentas alucinadas pelo modelo.
- Firmware dedicado para controle de hardware físico (Arduino, ESP32, Pico, Nucleo).

## TrustClaw

Fonte: `trustclaw-report.md`

**O que é:** Assistente pessoal de IA 24/7 que interage via web ou Telegram, armazena memória de longo prazo e executa tarefas agendadas usando integrações da Composio.

**Arquitetura:**
Aplicação única em Next.js 15 e React 19 com tRPC 11, usando Prisma 7, Postgres com pgvector e Redis opcional.
Agente baseado no Vercel AI SDK v6, roteado para modelos Anthropic via AI Gateway e sandbox remoto.

**Funcionalidades marcantes:**
- Gestão de contexto em três camadas: poda de resultados, memory flush e compactação por sumarização.
- Cron serverless com claim atômico e fencing para execução segura de tarefas agendadas.
- Memória vetorial por instância com pgvector, injeção automática no prompt e busca por similaridade.
- Bot Telegram com dedupe via Redis e preempção que aborta a geração anterior.
- CLI de deploy idempotente que provisiona Vercel, Neon, Redis e configura segredos.
- Defesas textuais no prompt do sistema contra injeção de prompt em conteúdo externo.

## Dioxus

Fonte: `dioxus-report.md`

**O que é:** Framework de UI multiplataforma para Rust focado em construir aplicações web, desktop e mobile com uma única base de código e estado reativo.

**Arquitetura:**
Workspace modular centrado em um VirtualDOM que gera mutações aplicadas por renderizadores específicos de cada plataforma.
Suporta WebAssembly para web, webview para desktop, renderização nativa via Blitz e LiveView por WebSocket.

**Funcionalidades marcantes:**
- Hot-patch de código Rust em tempo de execução através de jump tables globais.
- Gerenciamento de estado reativo baseado em signals e stores com suporte a geração.
- Server functions fullstack com macros de verbos HTTP e extratores exclusivos do servidor.
- Macro de assets que emite símbolos em seções do linker para otimização via CLI.
- Manifesto unificado para declarar permissões e extensões nativas para iOS e Android.
- Renderizador nativo experimental com backends gráficos intercambiáveis (Vello, Skia).
- Integração FFI nativa através de macros para plugins em Kotlin e Swift.

## Hermes Mobile

Fonte: `hermes-mobile-report.md`

**O que é:** Aplicativo Android nativo que funciona como painel de controle móvel para gerenciar o Hermes AI Agent.

**Arquitetura:**
Desenvolvido em Kotlin com Room para persistência local, utilizando Retrofit e OkHttp para requisições REST.
Comunicação em tempo real via gateway WebSocket JSON-RPC 2.0 com contrato tipado e política de reconexão inteligente.

**Funcionalidades marcantes:**
- Chat com streaming, histórico local, aprovações, controle de subagentes e suporte a anexos de imagem.
- Gestão abrangente do agente incluindo skills, plugins, cron jobs, modelos, logs, memória e projetos.
- Suporte a conectividade avançada com túnel SSH, mTLS por origem e login nativo seguro via PKCE.
- Integração profunda ao sistema Android como assistente digital, alvo de compartilhamento e tile de Configurações Rápidas.
- Build reproduzível e pipeline de release com separação de privilégios, sem dependências de telemetria de terceiros.

## Elephant-Goldfish Model

Fonte: `elephant-goldfish-model-report.md`

**O que é:** Um plugin de prompts para assistentes de IA focado em desenvolvimento orientado a especificações, usando contextos isolados para reduzir alucinações.

**Arquitetura:**
Núcleo agnóstico baseado em Markdown com skills, personas e padrões compartilhados.
Camada de adaptação fina por hospedeiro contendo apenas manifestos e permissões.

**Funcionalidades marcantes:**
- Revisão estruturada em cinco estágios com divisão semântica do documento e fase de compreensão sem contexto extra.
- Suporte unificado para onze famílias de hospedeiros de IA sem duplicação do texto base das habilidades.
- Controle de permissões restritivo por hospedeiro para evitar bypass de regras de segurança e leitura de arquivos sensíveis.
- Verificação de integração que exige traces reais das ferramentas do subagente em vez de resumos gerados pelo agente pai.
- Bootstrap automatizado de contratos README em enxame com limite de workers e portão de aprovação humana.
- Empacotamento de lançamentos com proveniência in-toto e arquivos ZIP reprodutíveis.

## OpenBot

Fonte: `openbot-report.md`

**O que é:** Espaço de trabalho modular e auto-hospedável para colaboradores de IA (AI coworkers).

**Arquitetura:**
Frontend web (React/Vite), desktop (Tauri 2), mobile (Expo/React Native) e extensão de navegador
Backend externo via Docker com PostgreSQL 17 (pgvector) e armazenamento de objetos versionado

**Funcionalidades marcantes:**
- Contrato AG-UI unificado para 15 frameworks de agentes
- Security floor assinado Ed25519 com anti-replay
- Contrato de API como fonte única (OpenAPI + AsyncAPI) gerando clientes para todas as plataformas
- Recorder de navegador via CDP com mascaramento de segredos
- Desktop que instala e opera backend Docker/Podman automaticamente
- Integração nativa com 1Password
- Computadores próprios para bots com visualização e controle remoto
