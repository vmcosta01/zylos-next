<!-- rascunho GhostCLI; modelo: gpt-6-astra; gerado em 2026-12-01T21:04:11; NAO conferido no codigo -->
## 1. Identificação (nome, versão, licença, linguagens, tamanho, organização)

- **Nome**: Codex CLI (`@openai/codex` no npm, `codex-monorepo` internamente).
- **Versão**: `0.0.0-dev` no pacote npm (`codex-cli/package.json`); o binário Rust resolve a versão em tempo de execução via commit Git ou manifesto de pacote (`codex-rs/build-info/src/lib.rs`).
- **Licença**: Apache License 2.0 (`LICENSE`, `README.md`). Contribuidores assinam um CLA individual baseado no ASF CLA v2.2 (`docs/CLA.md`).
- **Linguagens**: Predominantemente Rust (6262 arquivos `.rs`), seguido por TypeScript (832 `.ts`), JSON (389 `.json`), Bazel (226 `.bazel`), TOML (205 `.toml`), Python (205 `.py`), SQL (81 `.sql`), e C (7 `.c`) na árvore de contagem de extensões.
- **Tamanho**: 10669 arquivos versionados. O workspace Cargo contém mais de 100 crates listados como membros (`codex-rs/Cargo.toml`).
- **Organização**: OpenAI (`README.md`, repositório `github.com/openai/codex`).

## 2. Propósito e público

Codex CLI é um agente de codificação da OpenAI que executa localmente no computador do usuário (`README.md`). Destina-se a desenvolvedores que utilizam macOS 12+, Ubuntu 20.04+/Debian 10+ ou Windows 11 via WSL2, com no mínimo 4 GB de RAM (`docs/install.md`). Pode ser usado com planos ChatGPT (Plus, Pro, Business, Edu, Enterprise) ou chaves de API (`README.md`). Existe também uma variante baseada em nuvem chamada "Codex Web" acessível em `chatgpt.com/codex` (`README.md`). A OpenAI mantém um fundo de US$ 1 milhão para projetos open source que usem o Codex CLI, com subsídios de até US$ 25.000 em créditos de API (`docs/open-source-fund.md`).

## 3. Arquitetura e stack (componentes/crates/pacotes e como se ligam; interface: CLI, TUI, desktop, web, IDE)

O projeto é um monorepo gerenciado por pnpm (`package.json`) e Bazel (`BUILD.bazel`, `MODULE.bazel`), com o núcleo escrito em Rust organizado como um workspace Cargo (`codex-rs/Cargo.toml`).

**Componentes principais e interfaces:**
- **CLI / TUI**: O binário principal `codex` é definido no crate `codex-cli` (`codex-rs/cli/Cargo.toml`). A interface de terminal interativa (TUI) reside no crate `codex-tui`, que possui 2968 arquivos e usa `ratatui` e `crossterm` (`codex-rs/ansi-escape/src/lib.rs`, `codex-rs/cli/Cargo.toml`).
- **App Server**: Um servidor de aplicação central (`codex-app-server`) expõe binários como `codex-app-server` e `exec-server` (`codex-rs/app-server/Cargo.toml`). Comunica-se via stdio, Unix Domain Sockets (UDS) ou WebSockets com compressão Zstd (`codex-rs/app-server-transport/src/lib.rs`, `codex-rs/app-server/src/main.rs`).
- **Daemon**: Gerenciamento de ciclo de vida do app-server em background (`codex-rs/app-server-daemon/src/lib.rs`).
- **Code Mode**: Um runtime isolado baseado em V8 (Deno core ICU data) para execução de código via gRPC/WebSockets (`codex-rs/code-mode-runtime/Cargo.toml`, `codex-rs/code-mode-host/Cargo.toml`).
- **Protocolo**: Comunicação JSON-RPC definida em `codex-app-server-protocol`, com geração de schemas TypeScript e JSON (`codex-rs/app-server-protocol/src/lib.rs`).
- **IDE / Desktop / Web**: Integração com VS Code, Cursor e Windsurf (`README.md`). Aplicativo desktop acionado via `codex app` (`README.md`). Suporte a WebRTC para tempo real (`codex-rs/realtime-webrtc/`) e interface web via chatgpt.com (`README.md`).

## 4. Funcionalidades principais

- **Execução de comandos e patching**: Capacidade de aplicar patches em arquivos usando tree-sitter e diffs unificados (`codex-rs/apply-patch/src/lib.rs`). Execução de comandos shell com políticas estritas (`codex-rs/execpolicy/`, `codex-rs/shell-command/`).
- **Autenticação e Login**: Suporte a login via ChatGPT, chaves de API e autenticação AWS SigV4 para Bedrock (`codex-rs/login/`, `codex-rs/aws-auth/src/lib.rs`).
- **Gerenciamento de Threads e Histórico**: Armazenamento de threads e histórico de mensagens em banco de dados SQLite com migrações dedicadas (`codex-rs/thread-store/`, `codex-rs/state/migrations/`, `codex-rs/state/thread_history_migrations/`).
- **Pesquisa e Sistema de Arquivos**: Busca de arquivos e monitoramento de alterações no sistema de arquivos (`codex-rs/file-search/`, `codex-rs/file-watcher/`).
- **Suporte a Voz e Áudio**: Host de voz e processamento de áudio (`codex-rs/voice-host/`, `codex-rs/utils/audio/`).
- **Geração de Imagens e Busca Web**: Extensões nativas para geração de imagens e busca na web (`codex-rs/ext/image-generation/`, `codex-rs/ext/web-search/`).
- **Quadro de Mensagens (Message Board)**: Sistema de comunicação entre agentes (`codex-rs/message-board/`, `codex-rs/agent-message-board-host/src/lib.rs`).

## 5. Modelo de extensão, integrações e APIs expostas (MCP, ACP, A2A, SDKs, plugins, skills, extensões, hooks, provedores de modelo)

- **MCP (Model Context Protocol)**: Implementação robusta de cliente e servidor MCP (`codex-rs/codex-mcp/`, `codex-rs/rmcp-client/`, `codex-rs/ext/mcp/`, `codex-rs/message-board-mcp/`). Usa o crate `rmcp` com recursos de schema e macros (`codex-rs/app-server-protocol/Cargo.toml`). Há testes de conformidade MCP (`scripts/mcp_conformance/`).
- **SDKs**: SDKs oficiais para Python (`sdk/python/`, `sdk/python-runtime/`) e TypeScript (`sdk/typescript/`).
- **Plugins e Skills**: Sistema de plugins com verificação de arquivo, host de plugin e API de extensão (`codex-rs/plugin-archive-verification/`, `codex-rs/plugin-host/`, `codex-rs/ext/extension-api/`). Skills são carregadas dinamicamente (`codex-rs/skills/`, `codex-rs/ext/skills/`).
- **Hooks**: Ciclo de vida configurável via `requirements.toml` ou `config.toml`, permitindo hooks gerenciados (`docs/config.md`). Definições de schema em `codex-rs/hooks/schema/`.
- **Provedores de Modelo**: Abstração para múltiplos provedores, incluindo integração nativa com Ollama (`codex-rs/ollama/`), LM Studio (`codex-rs/lmstudio/`) e AWS Bedrock (`codex-rs/aws-auth/`).
- **Extensões (Guardian, Roles, Goals)**: Módulos de revisão de segurança (`ext/guardian-v2/`, `ext/guardian-v3/`), papéis de agente (`agent-roles/`) e definição de objetivos (`ext/goal/`).

## 6. Estado, persistência e memória (sessões, histórico, memória de longo prazo)

- **Banco de Dados SQLite**: O estado é persistido localmente via SQLite. O diretório `codex-rs/state/` contém 64 arquivos de migração geral, além de migrações específicas para `goals`, `logs`, `memory`, `queue` e `thread_history` (`codex-rs/state/migrations/`, `codex-rs/state/goals_migrations/`, etc.).
- **Memória de Longo Prazo**: Crates dedicados à leitura e escrita de memórias (`codex-rs/memories/read/`, `codex-rs/memories/write/`, `codex-rs/ext/memories/`).
- **Histórico de Threads**: Gerenciado pelo `codex-thread-store` (89 arquivos) e projeções de histórico no protocolo (`codex-rs/app-server-protocol/src/lib.rs`).
- **Identidade de Agente**: Identidade durável criptográfica (Ed25519, Curve25519) armazenada para registrar tarefas de agentes em execuções subsequentes, separando o ID de tarefa efêmero da chave de identidade persistente (`codex-rs/agent-identity/src/lib.rs`).
- **Armazenamento de Anexos**: Interface neutra para persistir e resolver metadados de anexos (imagens, áudio) associados a threads (`codex-rs/attachment-store/src/lib.rs`).

## 7. Segurança, isolamento e permissões (sandbox, aprovação de comandos, rede, segredos)

- **Sandboxing**: Isolamento rigoroso multiplataforma. No Linux, utiliza Bubblewrap (bwrap) compilado a partir do código-fonte incluído em `codex-rs/vendor/bubblewrap/` (`codex-rs/bwrap/src/main.rs`). No Windows, há um serviço de sandbox dedicado (`codex-rs/windows-sandbox-rs/`, `codex-rs/windows-sandbox-service/`). O crate `codex-sandboxing` unifica as abstrações.
- **Políticas de Execução (ExecPolicy)**: Regras estritas para aprovação de comandos (`codex-rs/execpolicy/`, `codex-rs/execpolicy-rules/`). Documentação aponta para limites de segurança e aprovações (`docs/sandbox.md`, `SECURITY.md`).
- **Segredos e Credenciais**: Armazenamento seguro via keyring do sistema (`codex-rs/keyring-store/`). Strings sensíveis são redigidas automaticamente nos logs e estruturas de depuração usando `codex-utils-redacted-string` e implementações manuais de `Debug` (ex: credenciais AWS em `codex-rs/aws-auth/src/lib.rs`).
- **Rede e Proxy**: Políticas de rede tipificadas (`codex-rs/network-policy-types/`) e proxy de rede (`codex-rs/network-proxy/`). Autenticação de WebSocket (`codex-rs/websocket-auth/`).
- **Hardening de Processo**: Crate específico para endurecimento de processos (`codex-rs/process-hardening/`).
- **Divulgação de Vulnerabilidades**: Gerenciado via Bugcrowd (`SECURITY.md`).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade**: Integração completa com OpenTelemetry (`codex-rs/otel/`, `codex-rs/otel-trace-websocket/`). Telemetria e analytics detalhados rastreando uso de tokens, caminhos críticos de turnos, eventos de compaction e revisões do Guardian (`codex-rs/analytics/src/lib.rs`). Logs controlados pela variável `RUST_LOG` e gravação opcional em diretórios locais (`docs/install.md`).
- **Testes**: Infraestrutura massiva. 1875 arquivos de snapshot (`.snap`), uso extensivo de `insta`, `pretty_assertions`, `wiremock` para mocks HTTP, e testes unitários/integração embutidos nos crates (ex: `codex-rs/tui/tests/`, `codex-rs/apply-patch/tests/`). Ferramenta `cargo-nextest` para execução (`docs/install.md`).
- **CI/CD**: GitHub Actions altamente estruturado com 31 workflows e 129 arquivos no diretório `.github/`. Inclui ações personalizadas para assinatura de código (macOS e Windows via AKV PKCS11), build com Bazel e Cargo, e publicação via DotSlash (`.github/actions/`).
- **Maturidade**: Projeto de nível empresarial com 10669 arquivos. Não aceita contribuições externas de código (Pull Requests), apenas relatos de bugs e discussões em issues (`docs/contributing.md`). Utiliza Bazel para builds distribuídos (RBE) e Nix (`flake.nix`).

## 9. Limitações e lacunas observadas

- **Contribuição Externa Bloqueada**: O projeto explicitamente não aceita Pull Requests externos, limitando a colaboração direta de código pela comunidade (`docs/contributing.md`).
- **Requisitos de Sistema**: Não suporta nativamente o Windows tradicional; exige WSL2 para usuários Windows. Requer no mínimo 4 GB de RAM (`docs/install.md`).
- **Dependências Pesadas**: A compilação a partir do código-fonte exige a instalação de Rust, Node.js (>=24.22.1), pnpm, just, dotslash e cargo-nextest, além de compilar o motor V8 e o OpenSSL do zero para targets musl (`docs/install.md`, `package.json`, `codex-rs/app-server-transport/Cargo.toml`).
- **Documentação Externa**: Muitas documentações cruciais (configuração avançada, políticas de execução, skills, autenticação) não estão no repositório, sendo apenas links para `developers.openai.com` (`docs/config.md`, `docs/execpolicy.md`, `docs/skills.md`).
- **Limitações de Sandbox**: O bwrap só funciona no Linux; se as dependências de cabeçalho `libcap` não estiverem presentes, o build falha (`codex-rs/bwrap/src/main.rs`).

## 10. Multiagente, celular/remoto e outras superfícies (subagentes, orquestração, acesso remoto, app móvel)

- **Multiagente (MAv2)**: Suporte explícito a topologia pai/filho para agentes gerados por threads através do `AgentGraphStore` (`codex-rs/agent-graph-store/src/lib.rs`). Comunicação entre agentes via `InterAgentCommunication` e quadro de mensagens (`codex-rs/agent-message-board-host/src/lib.rs`, `codex-rs/message-board/`). Papéis de agentes configuráveis (`codex-rs/agent-roles/`).
- **Acesso Remoto**: Clientes remotos para o app-server via WebSocket (`codex-rs/app-server-remote-client/`), tunelamento TCP (`codex-rs/tcp-tunnel/`) e controle remoto habilitável via flags e sockets UDS (`codex-rs/app-server-daemon/src/lib.rs`, `codex-rs/app-server-transport/src/lib.rs`).
- **Nuvem**: Integração profunda com o backend da OpenAI para tarefas em nuvem (`codex-rs/cloud-tasks/`, `codex-rs/cloud-client/` usando gRPC/Tonic).
- **Celular/Móvel**: [NÃO CONSTA NO RESUMO].
- **Desktop**: Aplicativo desktop invocado via `codex app` (`README.md`).

## Funcionalidades marcantes (lista curta do que o projeto tem de diferente ou difícil de copiar)

- **Arquitetura Monolítica Modular em Rust com +100 Crates**: Separação extrema de responsabilidades (ex: `ansi-escape`, `arg0`, `async-utils`) mantendo alta coesão via workspace Cargo.
- **Sistema de Dispatch via `argv[0]` e `argv[1]`**: O mesmo binário atua como CLI, servidor, aplicador de patches ou sandbox dependendo de como é invocado ou nomeado via symlink (`codex-rs/arg0/src/lib.rs`).
- **Runtime V8 Embutido (Code Mode)**: Capacidade de executar código JavaScript/TypeScript em um sandbox V8 isolado dentro do próprio processo Rust, comunicando-se via gRPC (`codex-rs/code-mode-runtime/Cargo.toml`).
- **Bubblewrap Vendored e Compilado Estáticamente**: Inclusão do código-fonte do sandbox Linux (bubblewrap) diretamente no repositório para garantir comportamento idêntico independente da distribuição (`codex-rs/vendor/bubblewrap/`, `codex-rs/bwrap/`).
- **Identidade Criptográfica Persistente de Agente**: Uso de Ed25519 e JWTs para que agentes mantenham identidades verificáveis entre sessões efêmeras (`codex-rs/agent-identity/src/lib.rs`).
- **Ecossistema de Extensões "Guardian"**: Múltiplas versões (v2, v3) de sistemas de revisão e aprovação de segurança integrados nativamente ao fluxo do agente (`codex-rs/ext/guardian-v2/`, `codex-rs/ext/guardian-v3/`).