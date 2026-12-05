<!-- rascunho GhostCLI; modelo: gpt-6-astra; gerado em 2026-12-01T21:03:46; NAO conferido no codigo -->
## 1. Identificação
- **Nome:** goose / Open Intelligence Kit (oi-kit) (`README.md`)
- **Versão:** 1.61.0 (`Cargo.toml`, `ui/desktop/package.json`)
- **Licença:** Apache-2.0 (`LICENSE`, `Cargo.toml`)
- **Linguagens:** Rust (principal), TypeScript, JavaScript, Python, Kotlin (`Extensões`, `crates/oi-kit-bindings/Cargo.toml`)
- **Tamanho:** 2628 arquivos versionados (`RESUMO DO REPOSITÓRIO`)
- **Organização:** Agentic AI Foundation (AAIF) na Linux Foundation (`README.md`, `Cargo.toml`)

## 2. Propósito e público
- **Propósito:** Agente de IA de propósito geral focado em codificação, pesquisa, escrita, automação e análise de dados. Também atua como framework (oi-kit) que fornece componentes reutilizáveis em Rust para a construção de agentes personalizados (`README.md`).
- **Público:** Desenvolvedores, engenheiros de software, pesquisadores e usuários finais que buscam automação local ou assistida por IA (`README.md`, `CONTRIBUTING.md`).

## 3. Arquitetura e stack
- **Stack:** Rust para o core runtime e agentes; TypeScript/Electron/React para a interface desktop; Node.js/Docusaurus para documentação; Python/Kotlin para bindings (`AGENTS.md`, `README.md`, `documentation/package.json`).
- **Componentes:** O workspace `crates/*` contém o agente principal (`goose`), o framework de construção (`oi-kit`), provedores de modelo (`oi-kit-providers`, `oi-kit-provider-types`), gerenciamento de contexto (`oi-kit-context-management`), inferência local (`oi-kit-local-inference`) e extensões MCP (`goose-mcp`) (`README.md`, `Cargo.toml`).
- **Interfaces:** CLI (`crates/goose-cli/`), aplicativo desktop nativo para macOS, Linux e Windows (`ui/desktop/package.json`), e backend via Agent Client Protocol (ACP) (`README.md`). A interface TUI baseada em texto está deprecated (`AGENTS.md`).

## 4. Funcionalidades principais
- Execução de modelos LLM locais in-process (sem necessidade de Ollama ou servidor separado) (`README.md`, `crates/oi-kit-local-inference/Cargo.toml`).
- Conexão nativa com mais de 85 provedores de modelo (Anthropic, OpenAI, Gemini, OpenRouter, AWS Bedrock, etc.) (`README.md`, `crates/oi-kit-providers/src/lib.rs`).
- Integração profunda com MCP (Model Context Protocol) para ferramentas e dados (`README.md`).
- State machine com operações de aprovação de ferramentas, compactação de contexto e gerenciamento de sessão (`README.md`, `crates/oi-kit-agent/src/lib.rs`, `crates/oi-kit-context-management/src/lib.rs`).
- Execução cross-platform (nativo, servidor, WebAssembly) (`README.md`).

## 5. Modelo de extensão, integrações e APIs expostas
- **MCP:** Suporte nativo a extensões MCP, com o diretório interno de servidores sendo descontinuado em favor do MCP Registry oficial (`README.md`, `AGENTS.md`, `crates/goose-mcp/src/lib.rs`).
- **ACP:** Agent Client Protocol exposto via subprocesso (`goose acp`) ou HTTP, permitindo que aplicações terceiras usem o goose como backend (`README.md`, `crates/goose-acp-types/`, `ui/goose-acp-client/`).
- **A2A:** [NÃO CONSTA NO RESUMO]
- **SDKs/Bindings:** Bindings para Python e Kotlin via UniFFI, expondo provedores e compactação de contexto (`crates/oi-kit-bindings/Cargo.toml`). Cliente ACP em TypeScript (`ui/goose-acp-client/package.json`).
- **Plugins/Skills/Hooks:** Módulos internos para `plugins`, `skills`, `hooks` e `slash_commands` (`crates/goose/src/lib.rs`).
- **Provedores:** Suporte a provedores LLM customizados via arquivos JSON declarativos (`CONTRIBUTING.md`, `crates/oi-kit-providers/src/lib.rs`).

## 6. Estado, persistência e memória
- **Estado e Sessões:** State machine que retoma fluxos a partir de estado de conversação persistido (`README.md`, `crates/oi-kit-agent/src/lib.rs`).
- **Persistência:** Recurso de compactação de conversas (`compaction`) para lidar com limites de janela de contexto (`crates/oi-kit-context-management/src/lib.rs`).
- **Memória de longo prazo:** Extensão MCP embutida `memory-server` e a feature `chat-recall` (`crates/goose-mcp/Cargo.toml`, `crates/goose/Cargo.toml`).

## 7. Segurança, isolamento e permissões
- **Sandbox/Isolamento:** O projeto alerta para riscos de injeção de prompt e recomenda execução em VM ou container (Docker/Kubernetes) com privilégios limitados (`SECURITY.md`).
- **Aprovação:** Sistema de `tool_approval` e `action_required_manager` para exigir confirmação humana antes de ações sensíveis (`crates/oi-kit-agent/src/lib.rs`, `crates/oi-kit-provider-types/src/lib.rs`).
- **Rede e Segredos:** Suporte a TLS (rustls/native-tls), integração com `system-keyring` para armazenamento seguro e um `oidc-proxy` para fluxos de autenticação (`crates/goose/Cargo.toml`, `oidc-proxy/package.json`).

## 8. Observabilidade, testes, CI e maturidade
- **Observabilidade:** Suporte a OpenTelemetry (`otel`), telemetria via PostHog, `tracing` e logs de requisição (`crates/goose/Cargo.toml`, `crates/goose/src/lib.rs`).
- **Testes:** Testes unitários/integração em Rust (`cargo test`), Playwright para testes E2E na UI desktop (`AGENTS.md`, `ui/desktop/package.json`), e drivers de conformidade MCP (`crates/goose-cli/Cargo.toml`).
- **CI/Release:** GitHub Actions para CI, `release-plz.toml` para automação de releases e `deny.toml` para auditoria de dependências (`Árvore`, `AGENTS.md`).
- **Maturidade:** Projeto da Linux Foundation com mais de 55k estrelas no GitHub, 600+ contribuidores e ecossistema ativo (`README.md`, `documentation/src/pages/index.tsx`).

## 9. Limitações e lacunas observadas
- O framework `oi-kit` está oficialmente em estágio alpha (`README.md`).
- O diretório próprio de servidores MCP do projeto foi descontinuado e está em processo de migração para o registro oficial (`AGENTS.md`).
- A interface TUI (text) está marcada como deprecated (`AGENTS.md`).
- As traduções do menu nativo do Electron estão incompletas (apenas Chinês Simplificado está preenchido, o restante volta para o inglês) (`ui/desktop/src/main.ts`).

## 10. Multiagente, celular/remoto e outras superfícies
- **Subagentes/Orquestração:** Suporte a `subagent` e padrões de orquestração no loop do agente (`crates/oi-kit-agent/src/lib.rs`, `documentation/blog/2025-07-21-orchestrating-subagents/`).
- **Acesso Remoto:** O crate `goose-roaming` implementa transporte P2P baseado em `iroh`, permitindo expor e controlar o agente remotamente via `ConnectionCard` e `TrustBook` sem necessidade de abrir portas (`crates/goose-roaming/src/lib.rs`).
- **Celular:** A documentação menciona iniciativas de "goose mobile terminal" e "goose mobile apps" (`documentation/blog/2025-12-19-goose-mobile-terminal/`, `documentation/blog/2026-01-20-goose-mobile-apps/`).
- **Outras superfícies:** Bot de suporte para Discord integrado com o ecossistema (`services/ask-ai-bot/package.json`).

## Funcionalidades marcantes
- **Inferência local in-process:** Capacidade de carregar e rodar modelos LLM diretamente no processo (via Candle, llama.cpp ou MLX) sem depender de servidores externos como Ollama (`crates/oi-kit-local-inference/Cargo.toml`, `README.md`).
- **Transporte P2P Remoto:** O módulo `goose-roaming` usa a rede iroh para permitir que qualquer cliente ACP conecte e dirija o agente local através de relays, sem expor portas na rede local (`crates/goose-roaming/src/lib.rs`).
- **Backend via ACP:** Arquitetura que permite usar o binário do goose como um subprocesso "headless" para alimentar aplicações desktop ou web customizadas através do Agent Client Protocol (`README.md`).
- **Bindings UniFFI:** Exposição do core em Rust para Python e Kotlin, permitindo que desenvolvedores criem agentes customizados usando a engine do goose em suas linguagens de preferência (`crates/oi-kit-bindings/Cargo.toml`).
- **Extensões MCP Nativas:** Inclusão de servidores MCP embutidos no binário, como `computer-controller` (para manipulação de documentos e UI) e `autovisualiser` (`crates/goose-mcp/Cargo.toml`).