<!-- rascunho GhostCLI; modelo: gpt-6-astra; repo picoclaw @ bbf6893ca7afad27f1d00a0f5a45982a549c6ed6 2026-08-19 17:17:32 +0800; resumo 145914 chars; gerado em 2026-12-02T11:43:32.241Z; NAO conferido no codigo -->
## 1. Identificação
* O repositório é o **PicoClaw**, um assistente de IA pessoal de código aberto iniciado pela empresa Sipeed `README.md`.
* A versão analisada corresponde ao commit `bbf6893ca7afad27f1d00a0f5a45982a549c6ed6`, datado de 19 de agosto de 2026 `RESUMO DO REPOSITÓRIO`.
* O projeto é distribuído sob a licença MIT `LICENSE`.
* O código-fonte principal é escrito em Go, enquanto a interface web e o launcher utilizam TypeScript e TSX `RESUMO DO REPOSITÓRIO`.

## 2. Propósito e público
* O propósito do sistema é atuar como um assistente de IA pessoal ultra-leve e ultra-eficiente, projetado para operar em hardware de baixo custo (a partir de 10 dólares) e com consumo de memória RAM inferior a 10MB `README.md`.
* O público-alvo abrange desenvolvedores, entusiastas de IoT, usuários de placas SBC (Single Board Computers) e pessoas que buscam executar agentes de IA locais em dispositivos de borda ou ambientes com recursos severamente restritos `README.md`.

## 3. Arquitetura e stack
* O núcleo do sistema é construído em Go 1.25+ `go.mod`.
* O frontend e o launcher web utilizam React 19, Vite, TanStack Router e TailwindCSS, com gerenciamento de pacotes via pnpm `web/frontend/package.json`.
* A arquitetura é altamente modular, organizada em pacotes como `pkg/agent`, `pkg/channels`, `pkg/providers`, `pkg/tools` e `pkg/mcp` `RESUMO DO REPOSITÓRIO`.
* Para persistência e busca de dados, o sistema utiliza SQLite (via `modernc.org/sqlite`) e arquivos JSONL `go.mod`, `pkg/memory/jsonl.go`.
* O launcher web atua como um proxy reverso e gerenciador de processos para o gateway principal do PicoClaw `web/README.md`.

## 4. Funcionalidades principais
* Suporte a múltiplos canais de comunicação, incluindo Telegram, Discord, Slack, WeChat, Matrix, IRC, MQTT e WhatsApp `pkg/channels/`, `docs/channels/`.
* Integração com diversos provedores de LLM, como OpenAI, Anthropic, AWS Bedrock, Azure, Ollama e Xiaomi MiMo `pkg/providers/`, `README.md`.
* Pipeline de visão e processamento de mídia, permitindo o envio de imagens e arquivos com codificação automática para LLMs multimodais `README.md`, `pkg/agent/agent_media.go`.
* Roteamento inteligente de modelos, direcionando consultas simples para modelos mais leves para economizar custos de API `README.md`, `pkg/routing/`.
* Execução de ferramentas locais, incluindo shell, sistema de arquivos, hardware e agendamento de tarefas (cron) `pkg/tools/`.

## 5. Modelo de extensão, integrações e APIs expostas
* Suporte nativo ao Model Context Protocol (MCP) para conectar servidores MCP e estender as capacidades do agente `pkg/mcp/`, `README.md`.
* Sistema de habilidades (Skills) que permite importar, registrar e gerenciar habilidades via ClawHub, GitHub ou workspace local `pkg/skills/`.
* APIs de saúde e prontidão (`/health`, `/ready`, `/reload`) expostas via HTTP, protegidas opcionalmente por Bearer Token `pkg/health/server.go`.
* Sistema de Hooks e auto-evolução do agente para refatoração e melhoria contínua do código e comportamentos `pkg/evolution/`, `docs/architecture/hooks/`.
* API REST e WebSockets no launcher para gerenciamento de configurações, credenciais e proxy do canal Pico `web/README.md`.

## 6. Estado, persistência e memória
* A memória de curto e longo prazo é gerenciada pelo motor "Seahorse", que utiliza SQLite com FTS5 para busca e compactação de contexto `pkg/seahorse/`.
* As sessões e o histórico de conversas são persistidos usando backends JSONL `pkg/session/jsonl_backend.go`, `pkg/memory/jsonl.go`.
* As configurações do aplicativo são armazenadas em `config.json` e as configurações específicas do launcher em `launcher-config.json` `web/README.md`.
* Credenciais e tokens OAuth são gerenciados por um store dedicado com suporte a criptografia e geração de chaves `pkg/credential/`, `pkg/auth/`.

## 7. Segurança, isolamento e permissões
* O painel web do launcher é protegido por autenticação de senha com hash bcrypt, armazenado em SQLite ou JSON `web/README.md`.
* Restrições de rede no launcher através de allowlist de CIDRs e configuração de bypass para localhost `web/README.md`.
* Filtragem de dados sensíveis para evitar vazamento de informações críticas nos prompts `docs/security/sensitive_data_filtering.md`.
* Módulos de isolamento de plataforma para controlar a execução de processos no Linux e Windows `pkg/isolation/`.
* Allowlists de ferramentas e gating de segurança para tarefas agendadas (cron) `pkg/agent/tool_allowlist.go`, `README.md`.

## 8. Observabilidade, testes, CI e maturidade
* O projeto utiliza GitHub Actions para fluxos de CI/CD, incluindo builds, testes noturnos, releases e validação de PRs `.github/workflows/`.
* Testes de integração rodam em ambientes Docker isolados para validar compatibilidade de protocolos e fluxos cruzados `integration/README.md`.
* Ferramenta dedicada de benchmark de memória (`membench`) para avaliar a ingestão e recuperação de dados usando o dataset LOCOMO `cmd/membench/main.go`.
* Linting de código e documentação via `golangci-lint` e scripts personalizados (`make lint-docs`) `.golangci.yaml`, `scripts/lint-docs.sh`.
* Logs estruturados com suporte a arquivos de pânico e buffers de log em memória no launcher `pkg/logger/`, `web/README.md`.

## 9. Limitações e lacunas observadas
* Builds recentes podem consumir entre 10MB e 20MB de RAM devido à rápida integração de PRs, com otimizações de recursos planejadas para o futuro `README.md`.
* O projeto está em desenvolvimento inicial rápido e não é recomendado para implantação em ambientes de produção antes da versão v1.0 `README.md`.
* O suporte a System Tray no macOS requer compilação com CGO habilitado, caindo para modo headless caso contrário `web/README.md`.
* Métricas exatas de cobertura de testes unitários e limites de carga de produção: `[NÃO CONSTA NO RESUMO]`.

## 10. Multiagente, celular/remoto e outras superfícies
* Suporte a multiagente através de ferramentas de delegação, spawn de sub-agentes e roteamento de agentes `pkg/tools/subagent.go`, `pkg/routing/`.
* Superfícies móveis e remotas incluem suporte nativo para Android (via Termux com detecção de SSL) e APKs dedicados `cmd/picoclaw/main.go`, `README.md`.
* Outras superfícies incluem interface de linha de comando (CLI), System Tray para Windows/Linux/macOS e o Pico Protocol (WebSocket) para canais customizados `web/backend/systray.go`, `examples/pico-echo-server/main.go`.
* Interação por voz com suporte a ASR (Reconhecimento Automático de Fala) e TTS (Texto para Fala) `pkg/audio/`.

## Funcionalidades marcantes
* Capacidade de inicialização em menos de 1 segundo e operação com menos de 10MB de RAM em hardwares de 10 dólares (como LicheeRV-Nano) `README.md`.
* Desenvolvimento "AI-bootstrapped", onde 95% do código principal foi gerado por um Agente de IA e refinado por revisão humana `README.md`.
* Inclusão de um servidor de eco do Pico Protocol para facilitar testes de canais WebSocket customizados `examples/pico-echo-server/main.go`.
* Sistema de auto-evolução do agente, capaz de rascunhar, revisar e aplicar melhorias no seu próprio código e habilidades `pkg/evolution/`.
* Suporte extensivo a hardwares exóticos e arquiteturas como RISC-V, MIPS (com patch de ELF e_flags) e LoongArch `Makefile`, `README.md`.
