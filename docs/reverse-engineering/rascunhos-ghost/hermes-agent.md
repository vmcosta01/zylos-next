<!-- rascunho GhostCLI; modelo: gpt-6-astra; gerado em 2026-12-01T21:04:04; NAO conferido no codigo -->
## 1. Identificação (nome, versão, licença, linguagens, tamanho, organização)
- **Nome:** Hermes Agent (`README.md`, `package.json`).
- **Versão:** 1.0.0 (`package.json`) / 0.0.0 (`pyproject.toml`, `apps/desktop/package.json`).
- **Licença:** MIT (`LICENSE`, `README.md`).
- **Linguagens:** Python, TypeScript, JavaScript, Rust, YAML, JSON (Extensões: `.py:13239 .ts:4205 .yaml:3003 .tsx:1656`, `apps/bootstrap-installer/src-tauri/src/lib.rs`).
- **Tamanho:** 28376 arquivos versionados (Resumo).
- **Organização:** Nous Research (`README.md`).

## 2. Propósito e público
- **Propósito:** Agente de IA pessoal e autoaperfeiçoante que cria habilidades a partir da experiência, executa em qualquer infraestrutura (VPS, GPU cluster, serverless) e não fica restrito ao laptop local (`README.md`).
- **Público:** Usuários finais, desenvolvedores e pesquisadores que buscam um agente autônomo, multiplataforma e extensível (`README.md`, `AGENTS.md`).

## 3. Arquitetura e stack (componentes/crates/pacotes e como se ligam; interface: CLI, TUI, desktop, web, IDE)
- **Componentes:** `agent/` (core loop), `hermes_cli/` (CLI/REPL), `persistence/` (SQLite backend), `gateway/` (mensageria), `tui_gateway/`, `web/` (dashboard), `apps/desktop/` (Electron), `apps/bootstrap-installer/` (Tauri), `pm/` (gerenciador de pacotes) (`AGENTS.md`, `package.json`).
- **Stack:** Python 3.14 (core), Node.js/pnpm (web/TUI/desktop), Rust (Tauri installer), SQLite (persistência), Electron (desktop) (`pyproject.toml`, `package.json`, `setup.py`).
- **Interfaces:** CLI (`cli.py`), TUI (`ui-tui/`), Desktop app (`apps/desktop/`), Web dashboard (`web/`), Gateway de Mensageria (`gateway/`, `plugins/platforms/`).

## 4. Funcionalidades principais
- Loop de aprendizado fechado com criação e melhoria autônoma de skills (`README.md`).
- Agendamento via cron com entrega em múltiplas plataformas (`README.md`).
- Execução remota e serverless (Modal, Daytona, Docker, SSH) com hibernação (`README.md`).
- Troca dinâmica de modelos e provedores via comando `hermes model` (`README.md`).
- Integração unificada com "Nous Portal" para modelos e ferramentas (`README.md`).
- Compressão de contexto e busca FTS5 em sessões (`README.md`).

## 5. Modelo de extensão, integrações e APIs expostas (MCP, ACP, A2A, SDKs, plugins, skills, extensões, hooks, provedores de modelo)
- **Plugins:** Catálogo extenso (`plugin-catalog/`, `plugins/`) cobrindo provedores, plataformas, geração de imagem/vídeo e web (`plugins/`).
- **Skills:** Padrão aberto agentskills.io, com skills core e opcionais (`README.md`, `skills/`, `optional-skills/`).
- **MCP:** Suporte a servidores MCP (`optional-mcps/`, `README.md`).
- **ACP:** Adaptador dedicado (`acp_adapter/`).
- **A2A:** Suporte via plataforma (`plugins/platforms/a2a/`).
- **Provedores de Modelo:** OpenAI, Anthropic, OpenRouter, Ollama, Google, Nous, etc. (`plugins/model-providers/`).
- **SDKs:** Plugin SDK para Desktop (`apps/desktop/src/sdk/index.ts`) e TUI Widget SDK (`ui-tui/src/sdk/index.ts`).

## 6. Estado, persistência e memória (sessões, histórico, memória de longo prazo)
- **Persistência:** Backend SQLite (`persistence/sqlite/`) com módulos para authority, conversation, gateway e housekeeping (`persistence/`).
- **Memória:** Memória persistente com "nudges" periódicos, modelagem de usuário dialética (Honcho) e busca FTS5 em sessões (`README.md`).
- **Sessões:** Histórico de conversas, compressão de contexto (`/compress`), resgate e retenção de sessão (`session_rescue.py`, `session_retention.py`).

## 7. Segurança, isolamento e permissões (sandbox, aprovação de comandos, rede, segredos)
- **Isolamento:** O limite de segurança é o SO. Suporta isolamento via terminal backend (Docker, SSH, sandbox) e "whole-process wrapping" (NVIDIA OpenShell, Docker) (`SECURITY.md`).
- **Aprovação:** Portão de aprovação de comandos e allowlists (`SECURITY.md`, `README.md`).
- **Segredos:** Filtragem de ambiente para subprocessos, `.env` para segredos, credenciais não tocam o filesystem do sandbox (`SECURITY.md`).
- **Rede:** Políticas de rede L7 egress via OpenShell (`SECURITY.md`).

## 8. Observabilidade, testes, CI e maturidade
- **Testes:** Mais de 9685 arquivos em `tests/` e 59 em `tests-js/`, incluindo evals, e2e, conformance e testes de persistência (`tests/`, `tests-js/`).
- **CI:** 49 workflows no `.github/workflows/`, scripts de "code health" rigorosos (`scripts/code_health/`, `.github/`).
- **Observabilidade:** Logs, telemetria opt-in, profiler "perf-live" no desktop (`AGENTS.md`, `apps/desktop/src/debug/index.ts`).
- **Maturidade:** Alto volume de código (28k arquivos), suporte a múltiplas plataformas e migração de ferramentas (`README.md`).

## 9. Limitações e lacunas observadas
- **Python:** Exige exatamente Python 3.14 para novas instalações, com suporte legado temporário para <3.14 (`pyproject.toml`).
- **Windows:** Falsos positivos de antivírus com o binário `uv.exe` empacotado (`README.md`).
- **Distribuição:** PyPI/Homebrew não são mais suportados; distribuição restrita a instalador shell, Docker ou Nix (`setup.py`).
- **Memória:** Novos provedores de memória não são aceitos no repositório principal, devendo ser plugins externos (`CONTRIBUTING.md`).

## 10. Multiagente, celular/remoto e outras superfícies (subagentes, orquestração, acesso remoto, app móvel)
- **Multiagente:** Subagentes isolados para trabalho paralelo e delegação (`README.md`, `agent/subagents/`).
- **Celular/Remoto:** App para Android/Termux via repositório APT assinado (`README.md`). Acesso remoto via SSH, Modal, Daytona (`README.md`).
- **Outras superfícies:** Gateway de mensageria (Telegram, WhatsApp, Signal, Discord, Slack, etc.) (`plugins/platforms/`), Desktop (Electron), Web Dashboard (`README.md`).

## Funcionalidades marcantes
- Loop de aprendizado autônomo que cria e melhora skills durante o uso (`README.md`).
- Execução serverless com hibernação (Modal/Daytona) custando quase zero quando ocioso (`README.md`).
- TUI e Desktop com SDKs de plugins e widgets completos (`ui-tui/src/sdk/index.ts`, `apps/desktop/src/sdk/index.ts`).
- Migração assistida de concorrentes (OpenClaw, Claude Code) importando memórias, skills e chaves (`README.md`).
- Gerenciador de pacotes próprio (PM) e sistema de "code health" rigoroso (`pm/`, `scripts/code_health/`).