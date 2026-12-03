<!-- rascunho GhostCLI; modelo: gpt-6-astra; repo zeroclaw @ 69e5b2897599093a2c33c95f731f6d4658dc83a6 2026-12-01 17:26:45 +0000; resumo 148244 chars; gerado em 2026-12-02T11:43:42.180Z; NAO conferido no codigo -->
# Relatório de Engenharia Reversa — ZeroClaw

## 1. Identificação

- **Nome do projeto:** ZeroClaw (`zeroclaw`)
- **Versão:** 0.9.0 (`Cargo.toml`)
- **Edição Rust:** 2024, exigindo rustc >= 1.96.0 (`Cargo.toml`)
- **Licença:** Dupla licença MIT ou Apache 2.0 (`LICENSE-MIT`, `LICENSE-APACHE`, `README.md`)
- **Repositório oficial:** https://github.com/zeroclaw-labs/zeroclaw (`README.md`)
- **Descrição declarada:** "Zero overhead. Zero compromise. 100% Rust. The fastest, smallest AI assistant." (`Cargo.toml`)
- **Arquivos versionados:** 2332 arquivos no total, sendo 1272 em Rust (`.rs`), 287 em Markdown, 130 em TypeScript e 84 em TSX (`RESUMO DO REPOSITÓRIO`)
- **Criador original:** @theonlyhennygod; líder do projeto: @JordanTheJet (`README.md`)
- **Marca registrada:** O nome e logotipo ZeroClaw são marcas da ZeroClaw Labs (`README.md`)

## 2. Propósito e público

O ZeroClaw é um runtime de agente de IA pessoal projetado para ser executado localmente na máquina do usuário, utilizando suas próprias chaves de API e espaço de trabalho (`README.md`). O princípio central é a soberania de dados: o usuário possui o agente, os dados e a máquina onde ele roda (`README.md`).

O sistema atua como um intermediário entre provedores de modelos de linguagem (LLMs) e múltiplos canais de comunicação, permitindo que um único agente responda através de todas as interfaces configuradas simultaneamente (`README.md`). O público-alvo inclui desenvolvedores e usuários avançados que desejam um assistente de IA auto-hospedado, com suporte a hardware físico e integração via IDE (`README.md`).

## 3. Arquitetura e stack

A arquitetura baseia-se em um binário principal escrito em Rust que orquestra vários subsistemas (`README.md`, `Cargo.toml`). O projeto utiliza um workspace Cargo extenso contendo dezenas de crates internos, incluindo `zeroclaw-api`, `zeroclaw-runtime`, `zeroclaw-channels`, `zeroclaw-providers`, `zeroclaw-tools`, `zeroclaw-memory`, `zeroclaw-gateway`, `zeroclaw-plugins` e `zeroclaw-hardware` (`Cargo.toml`).

- **Runtime assíncrono:** Tokio 1.50 com recursos otimizados para tamanho (`Cargo.toml`)
- **Servidor HTTP/Gateway:** Axum 0.8 com suporte a WebSockets e JSON (`Cargo.toml`, `crates/zeroclaw-gateway/Cargo.toml`)
- **Cliente HTTP:** Reqwest 0.12 usando rustls em vez de OpenSSL nativo (`Cargo.toml`)
- **Serialização:** Serde 1.0 e serde_json 1.0 (`Cargo.toml`)
- **Banco de dados/Persistência:** Rusqlite 0.40 com SQLite empacotado (bundled) (`Cargo.toml`, `crates/zeroclaw-memory/Cargo.toml`)
- **Interface de linha de comando (CLI):** Clap 4.5 com derivação de macros (`Cargo.toml`)
- **Interface TUI (zerocode):** Ratatui 0.30 e Crossterm 0.29 (este último com versão vendored em `vendor/crossterm-0.29.0/`) (`apps/zerocode/Cargo.toml`, `Cargo.toml`)
- **Aplicativo Desktop:** Tauri 2.0 com plugins para bandeja do sistema e instância única (`apps/tauri/Cargo.toml`)
- **Painel Web (Dashboard):** React 19.3.1, Vite 8.3.6, TypeScript 5.7.2, Tailwind CSS 4.0.0, CodeMirror 6 e React Router DOM 7.18.5 (`web/package.json`)
- **Criptografia/TLS:** rustls 0.23, tokio-rustls 0.26.4, ring 0.17 e chacha20poly1305 0.11 (`Cargo.toml`, `crates/zeroclaw-config/Cargo.toml`)
- **Comunicação Matriz:** matrix-sdk 0.19 com criptografia ponta-a-ponta (`crates/zeroclaw-channels/Cargo.toml`)
- **WhatsApp:** whatsapp-rust 0.7.0 (`crates/zeroclaw-channels/Cargo.toml`)
- **Firmware/Hardware:** Suporte a ESP32, Raspberry Pi Pico, STM32 Nucleo e Arduino, com crates específicos em `firmware/` (`RESUMO DO REPOSITÓRIO`, `crates/zeroclaw-hardware/Cargo.toml`)
- **Contratos de interface (WIT):** Arquivos `.wit` em `wit/v0/` definem contratos para canais, configuração, memória, ferramentas e sockets (`RESUMO DO REPOSITÓRIO`)

## 4. Funcionalidades principais

- **Multicanal:** Roteamento de mensagens de mais de 30 canais (Discord, Telegram, Matrix, Email, Slack, WhatsApp, Signal, Nostr, MQTT, AMQP, webhooks, CLI, etc.) para um único loop de agente (`README.md`, `crates/zeroclaw-channels/Cargo.toml`)
- **Agnosticismo de Provedor:** Suporte a Anthropic, OpenAI, Ollama e aproximadamente 20 outros provedores, com cadeias de fallback e roteamento (`README.md`, `crates/zeroclaw-providers/Cargo.toml`)
- **Motor SOP (Standard Operating Procedures):** Procedimentos operacionais padrão acionados por eventos (MQTT, webhook, cron, periféricos) com portões de aprovação e execuções retomáveis (`README.md`, `crates/zeroclaw-sop-graph/Cargo.toml`)
- **Gateway e Dashboard:** Servidor HTTP/WebSocket expondo uma API REST e um painel web para chat, navegação de memória, edição de configuração, gerenciamento de cron e inspeção de ferramentas (`README.md`, `crates/zeroclaw-gateway/Cargo.toml`, `web/package.json`)
- **Integração ACP (Agent Client Protocol):** Comunicação com IDEs/editores via JSON-RPC 2.0 sobre stdio, implementada no binário `zeroclaw-acp-bridge` (`README.md`, `Cargo.toml`, `src/bin/zeroclaw-acp-bridge.rs`)
- **Capacidade de Hardware:** Controle de GPIO, I2C, SPI e USB em dispositivos físicos via trait `Peripheral` (`README.md`, `crates/zeroclaw-hardware/Cargo.toml`)
- **Gerenciador de Configuração TUI:** Aplicativo interativo de terminal chamado `zerocode` para gerenciar configurações (`apps/zerocode/Cargo.toml`)
- **Relay Cego:** Binário independente `zerorelay` que tunela tráfego mTLS interno sem descriptografá-lo, atuando como encaminhador cego (`apps/zerorelay/Cargo.toml`)
- **Instalação como Serviço:** Comandos `zeroclaw service install` e `start` para registrar o agente como serviço systemd, launchctl ou Windows Service (`README.md`)
- **Sistema de Plugins WASM:** Hospedagem de plugins compilados para WebAssembly usando o backend Cranelift (`Cargo.toml`, `crates/zeroclaw-plugins/Cargo.toml`)

## 5. Modelo de extensão, integrações e APIs expostas

O modelo de extensão é altamente estruturado e baseado em traits e contratos WIT:

- **Plugins WASM:** Definidos por arquivos `.wit` na pasta `wit/v0/` (ex: `channel.wit`, `tool.wit`, `memory.wit`, `websocket.wit`), permitindo a criação de canais, ferramentas e backends de memória externos (`RESUMO DO REPOSITÓRIO`, `wit/v0/`)
- **Crates de Extensão Interna:** Novos canais são adicionados em `crates/zeroclaw-channels/`, provedores em `crates/zeroclaw-providers/`, ferramentas em `crates/zeroclaw-tools/` e hardware em `crates/zeroclaw-hardware/` (`README.md`)
- **API Gateway:** Exposição de endpoints HTTP e WebSocket via Axum, com suporte a exportação de esquema JSON (JSON Schema/Schemars) nas rotas OPTIONS (`crates/zeroclaw-gateway/Cargo.toml`)
- **Protocolo A2A (Agent-to-Agent):** Superfície de descoberta habilitada por padrão via feature `a2a`, expondo cartões de catálogo e agentes (`crates/zeroclaw-gateway/Cargo.toml`)
- **Servidores MCP:** Suporte a servidores de protocolo de contexto de modelo personalizados listados como ferramentas (`README.md`)
- **Exportação de Esquema:** Geração de esquemas de configuração via `schemars` (`Cargo.toml`, `crates/zeroclaw-config/Cargo.toml`)
- **Skills de Repositório:** Fluxos de trabalho guiados para assistentes de IA definidos em `.claude/skills/` (`RESUMO DO REPOSITÓRIO`, `AGENTS.md`)

## 6. Estado, persistência e memória

- **Configuração Principal:** Um único arquivo TOML localizado em `~/.zeroclaw/config.toml` (versão de esquema atual: 4) (`README.md`)
- **Memória e Embeddings:** Gerenciados pelo crate `zeroclaw-memory`, utilizando SQLite (via `rusqlite` com recurso `bundled`) como backend padrão, com suporte opcional a PostgreSQL via feature `memory-postgres` (`crates/zeroclaw-memory/Cargo.toml`)
- **Criptografia de Segredos:** Quando `secrets.encrypt = true` (padrão), os valores no arquivo de configuração são criptografados usando ChaCha20Poly1305 com uma chave armazenada em `~/.zeroclaw/.secret_key` (`CONTRIBUTING.md`, `crates/zeroclaw-config/Cargo.toml`)
- **Sobrescrita por Variáveis de Ambiente:** A partir da versão V0.8.0, variáveis de ambiente seguem uma gramática de espelhamento de esquema estrita (`ZEROCLAW_caminho__com__underscores_duplos`), substituindo fallbacks legados genéricos (`CONTRIBUTING.md`, `docker-compose.yml`)
- **Fila de Sessão do Gateway:** Persistida em SQLite (`crates/zeroclaw-gateway/Cargo.toml`)
- **Infraestrutura de Canal:** Backends de sessão, debouncing e watchdog de travamento gerenciados pelo crate `zeroclaw-infra` com persistência SQLite (`crates/zeroclaw-infra/Cargo.toml`)
- **Política de Fonte Única da Verdade:** Instruções arquiteturais proíbem a duplicação de estado, exigindo que qualquer novo campo aponte para uma fonte canônica explícita (`AGENTS.md`)

## 7. Segurança, isolamento e permissões

A segurança é tratada como prioridade máxima, com defesa em profundidade (`SECURITY.md`):

- **Níveis de Autonomia:** `ReadOnly` (apenas leitura), `Supervised` (padrão, exige aprovação para operações de risco médio e bloqueia alto risco) e `Full` (acesso total dentro do sandbox) (`README.md`, `SECURITY.md`)
- **Isolamento de Workspace:** Todas as operações de arquivo são confinadas ao diretório de workspace, com bloqueio de travessia de caminho (sequências `..` e caminhos absolutos rejeitados) (`SECURITY.md`)
- **Sandboxes de Sistema Operacional:** Suporte a Landlock, Bubblewrap, Seatbelt e Docker para isolamento a nível de SO (`README.md`)
- **Recibos Criptográficos de Ferramentas:** Assinaturas criptográficas aplicadas a cada ação executada por ferramentas (`README.md`)
- **Segurança de Contêiner:** Imagens Docker seguem o CIS Docker Benchmark, rodando como usuário não-root (UID 65534) em imagens base distroless (`gcr.io/distroless/cc-debian13:nonroot`), sem shell ou gerenciador de pacotes, com suporte a sistema de arquivos somente leitura (`SECURITY.md`, `Dockerfile`)
- **Limites de Taxa e Custo:** Limitação de ações por hora e teto de custo diário para chamadas de API de LLM (`SECURITY.md`)
- **Proteção de Caminhos:** Lista de caminhos proibidos por padrão (ex: `/etc`, `/root`, `~/.ssh`) (`SECURITY.md`)
- **Varredura de Secrets no Pre-commit:** Hook `.githooks/pre-commit` executa `gitleaks protect --staged --redact` se instalado (`CONTRIBUTING.md`)
- **Admissão no Relay:** Handshake Ed25519 e fingerprinting de chave pública para admissão no servidor relay (`apps/zerorelay/Cargo.toml`)
- **Limpeza de Memória:** Uso do crate `zeroize` para limpar chaves privadas e tokens de acesso da memória quando descartados (`apps/zerocode/Cargo.toml`, `crates/zeroclaw-gateway/Cargo.toml`, `Cargo.toml`)
- **Política de Divulgação:** Vulnerabilidades devem ser reportadas via email para `security@zeroclaw.dev` ou GitHub Security Advisories, com prazo de correção de até 2 semanas para problemas críticos (`SECURITY.md`)

## 8. Observabilidade, testes, CI e maturidade

- **CI/CD Extensivo:** Mais de 32 workflows no GitHub Actions (`.github/workflows/`), cobrindo análise de código, geração de SBOM, auditorias diárias (`cargo audit`, `npm audit`), varreduras CodeQL e Trivy, publicação no AUR (Arch), Scoop (Windows) e crates.io (`RESUMO DO REPOSITÓRIO`)
- **Testes Automatizados:** Estrutura massiva de testes dividida em `tests/architecture/`, `tests/component/`, `tests/integration/`, `tests/live/`, `tests/system/` e `tests/support/` (`RESUMO DO REPOSITÓRIO`). Mecanismos de segurança possuem 129 testes automatizados dedicados (`SECURITY.md`)
- **Fuzzing:** Alvos de fuzzing usando `libfuzzer-sys` para validação de comandos, parsing de configuração, respostas de provedores, parâmetros de ferramentas e payloads de webhook (`fuzz/Cargo.toml`)
- **Avaliação de Agente (Evals):** Harness de avaliação determinística (`zeroclaw-eval`) que reproduz fixtures de trace de LLM através do loop real do agente, com casos de teste de regressão em `evals/regression/` (`crates/zeroclaw-eval/Cargo.toml`, `RESUMO DO REPOSITÓRIO`)
- **Observabilidade:** Exportador Prometheus disponível via feature `observability-prometheus` (`crates/zeroclaw-gateway/Cargo.toml`), além de um pipeline de logs unificado emitindo eventos estruturados em JSONL (`crates/zeroclaw-log/Cargo.toml`)
- **Infraestrutura de CI:** Patrocinada pela Blacksmith (`README.md`)
- **Qualidade de Código:** Linting estrito via Clippy com regras personalizadas (ex: negação de `allow_attributes` sem justificativa em múltiplos crates), formatação via `rustfmt` e gates de qualidade de documentação (`AGENTS.md`, `crates/zeroclaw-api/Cargo.toml`)
- **Suporte a Versões:** Apenas a linha de lançamento menor mais recente recebe correções de segurança; não há manutenção de versões anteriores (`SECURITY.md`)

## 9. Limitações e lacunas observadas

- **Ausência de Backport de Segurança:** Versões menores anteriores não recebem correções de segurança retroativas, forçando os usuários a atualizarem constantemente para a versão mais recente (`SECURITY.md`)
- **Depreciação de Variáveis de Ambiente Legadas:** A remoção de variáveis de ambiente genéricas na V0.8.0 (como `ANTHROPIC_API_KEY` ou `PROVIDER`) pode quebrar fluxos de trabalho antigos que não foram migrados para a nova gramática de espelhamento de esquema (`CONTRIBUTING.md`)
- **Complexidade de Build:** O processo de build envolve compilação cruzada complexa, stubbing de workspaces durante o prefetch de dependências no Docker e requer um compilador C++ (`g++`) devido às gramáticas tree-sitter usadas pelo highlighter de sintaxe do zerocode (`Dockerfile`)
- **Documentação Traduzida:** Catálogos de documentação traduzida vivem em um submódulo git (`docs/book/po`), exigindo clonagem recursiva específica para trabalhar com as traduções (`README.md`)
- **Healthcheck em Contêiner Distroless:** Devido à ausência de shell nas imagens distroless, o healthcheck padrão depende da execução direta do binário `zeroclaw status --format=exit-code` em vez de comandos utilitários como `curl` (`docker-compose.yml`, `SECURITY.md`)
- [NÃO CONSTA NO RESUMO] informações sobre limites exatos de carga/concorrência suportados pelo gateway em produção.

## 10. Multiagente, celular/remoto e outras superfícies

- **Multiagente:** Testes de sistema incluem cenários end-to-end multiagente (`tests/system/multi_agent_e2e.rs`). O protocolo A2A (Agent-to-Agent) fornece uma superfície de descoberta com cartões de catálogo e agentes por alias (`crates/zeroclaw-gateway/Cargo.toml`)
- **Celular/Remoto:** Acesso remoto facilitado pelo aplicativo relay (`zerorelay`), que cria túneis mTLS cegos para conectar clientes externos ao daemon sem expor o tráfego interno (`apps/zerorelay/Cargo.toml`). O aplicativo desktop Tauri também suporta pareamento (`apps/tauri/src/commands/pairing.rs`)
- **Superfície Mobile/Termux:** Scripts de teste específicos para releases no Termux (`dev/test-termux-release.sh`), indicando suporte ao ecossistema Android via target `target_os="android"` (`Cargo.toml`)
- **Hardware Embarcado/IoT:** Firmwares dedicados para ESP32, Raspberry Pi Pico, STM32 Nucleo e Arduino, além de protocolos customizados (`firmware/zeroclaw-fw-protocol/`), permitindo que o agente interaja diretamente com o mundo físico via barramentos I2C/SPI/USB (`RESUMO DO REPOSITÓRIO`, `crates/zeroclaw-hardware/Cargo.toml`)
- **Kubernetes e FreeBSD:** Manifests de deploy para Kubernetes (`deploy-k8s/`) e scripts de configuração para FreeBSD Jails (`dist/freebsd/`) (`RESUMO DO REPOSITÓRIO`)
- **NixOS:** Suporte completo via Nix flakes (`flake.nix`, `nix/module.nix`) (`RESUMO DO REPOSITÓRIO`)

## Funcionalidades marcantes

- **Ecossistema Híbrido Físico-Digital:** A capacidade de unificar conversas de mais de 30 plataformas de mensagens com controle direto de hardware físico (GPIO, I2C, SPI) através de firmwares customizados em microcontroladores (ESP32, Pico) dentro de um único loop de agente (`README.md`, `crates/zeroclaw-hardware/Cargo.toml`, `firmware/`)
- **Arquitetura de Relay Cego mTLS:** O design do `zerorelay` permite o encaminhamento de tráfego criptografado entre clientes e o daemon sem que o próprio relay tenha capacidade de descriptografar os dados, garantindo privacidade mesmo em nós intermediários não confiáveis (`apps/zerorelay/Cargo.toml`)
- **Defesa em Profundidade Nativa:** Combinação incomum de sandboxing de SO (Landlock/Bubblewrap/Seatbelt), recibos criptográficos para cada chamada de ferramenta, limpeza de memória com `zeroize` e imagens Docker distroless executadas como UID 65534 (`SECURITY.md`, `README.md`, `Cargo.toml`)
- **Extensibilidade via Contratos WIT e WASM:** Uso de WebAssembly Interface Types (WIT) para definir contratos rigorosos de plugins, permitindo que canais, ferramentas e módulos de memória sejam carregados dinamicamente via runtime WASM Cranelift isolado (`wit/v0/`, `Cargo.toml`)
- **Gestão de Configuração Interativa em Terminal (TUI):** Inclusão de um aplicativo dedicado (`zerocode`) construído com Ratatui para gerenciar configurações complexas diretamente no terminal, com destaque de sintaxe para múltiplas linguagens (`apps/zerocode/Cargo.toml`)
