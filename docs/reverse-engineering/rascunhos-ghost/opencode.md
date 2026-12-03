<!-- rascunho GhostCLI; modelo: gpt-6-astra; gerado em 2026-12-01T21:03:40; NAO conferido no codigo -->
## 1. Identificação
- **Nome**: opencode (`README.md`, `package.json`)
- **Versão**: 2.4.3 (`package.json`, `packages/cli/package.json`)
- **Licença**: MIT (`LICENSE`)
- **Linguagens**: TypeScript (`.ts`, `.tsx`), Rust (`.rs`), Markdown (`.md`, `.mdx`), CSS (`.css`), entre outras (Extensões listadas na raiz)
- **Tamanho**: 15748 arquivos versionados (Resumo)
- **Organização**: anomalyco (`README.md`, `packages/client/package.json`), sst-dev (`sdks/vscode/package.json`)

## 2. Propósito e público
- **Propósito**: "The open source AI coding agent" (`README.md`); "AI-powered development tool" (`package.json`).
- **Público**: Desenvolvedores de software que buscam um assistente de codificação baseado em IA com acesso a shell, arquivos e web (`SECURITY.md`).

## 3. Arquitetura e stack
- **Componentes**:
  - `packages/schema`: contratos de wire e storage (`CONTRIBUTING.md`).
  - `packages/core`: comportamento de domínio e persistência (`CONTRIBUTING.md`).
  - `packages/protocol`: definições de API pública (`CONTRIBUTING.md`).
  - `packages/server`: servidor HTTP e composição de runtime (`CONTRIBUTING.md`).
  - `packages/client`: clientes TypeScript gerados (`CONTRIBUTING.md`).
  - `packages/cli` e `packages/cli-rs`: entrypoint CLI, lifecycle de serviço e crates Rust (`CONTRIBUTING.md`, `packages/cli-rs/Cargo.toml`).
  - `packages/ai`: abstração para LLMs, geração de imagens, áudio e embeddings (`packages/ai/src/index.ts`).
  - `packages/codemode`: execução de código confinada via `psychoscript` (`packages/codemode/package.json`).
- **Interface**:
  - **CLI/TUI**: Interface de terminal usando `@opentui/core` e `solid-js` (`packages/tui/package.json`).
  - **Desktop**: Aplicativo Electron (`packages/desktop/package.json`).
  - **Web**: Interface web compartilhada (`packages/app/package.json`) e site de documentação (`services/site/package.json`).
  - **IDE**: Extensão para VS Code (`sdks/vscode/package.json`).
- **Stack**: Bun (`package.json`), Effect (`packages/util/package.json`), Rust/Tokio (`packages/cli-rs/Cargo.toml`), SolidJS (`packages/app/package.json`), Vite (`packages/app/package.json`), SQLite/Drizzle (`packages/core/package.json`), Cloudflare Workers (`services/site/package.json`).

## 4. Funcionalidades principais
- Agentes embutidos: `build` (acesso total) e `plan` (leitura, pede permissão para bash) (`README.md`).
- Subagente `@general` para buscas complexas (`README.md`).
- Suporte a múltiplos provedores de IA (Anthropic, OpenAI, AWS Bedrock, Google, Azure, etc.) (`packages/ai/src/providers/index.ts`).
- Execução de shell, operações de arquivo e acesso à web (`SECURITY.md`).
- Renderização de LaTeX (`packages/latex`) e Mermaid (`packages/merman`).
- PTY persistente (`packages/process-daemon/Cargo.toml`).
- Gravação e replay de tráfego HTTP/WebSocket (`packages/http-recorder/src/index.ts`).

## 5. Modelo de extensão, integrações e APIs expostas
- **MCP (Model Context Protocol)**: Suporte a servidores MCP externos e configuração via CLI (`SECURITY.md`, `packages/cli/src/index.ts`, `packages/plugins/figma/index.ts`).
- **ACP (Agent Client Protocol)**: Integração via `@agentclientprotocol/sdk` (`packages/cli/package.json`).
- **SDKs**: `@opencode/sdk` (`packages/sdk`), `@opencode/client` (`packages/client`).
- **Plugins**: API de plugins (`packages/plugin`), plugins GUI embutidos (`packages/gui-plugins/src/main.ts`), plugin Figma (`packages/plugins/figma/index.ts`), plugin de browser (`packages/plugin-browser`).
- **Skills**: Sistema de skills carregadas de arquivos Markdown (`packages/plugins/figma/index.ts`, `.opencode/skills/`).
- **Hooks**: Husky para git hooks (`.husky/`).
- **Provedores de modelo**: Dezenas de provedores integrados nativamente (`packages/ai/src/providers/index.ts`).

## 6. Estado, persistência e memória
- **Sessões e histórico**: Modelos de `Session`, `SessionMessage`, `SessionInbox` (`packages/schema/src/index.ts`).
- **Persistência**: SQLite via Drizzle ORM (`packages/core/package.json`, `packages/desktop/package.json`), Cloudflare D1 para serviços de update (`services/update/src/index.ts`).
- **Memória de longo prazo**: [NÃO CONSTA NO RESUMO]

## 7. Segurança, isolamento e permissões
- **Sandbox**: **Não há sandbox**. O sistema de permissões é apenas um recurso de UX para confirmação de ações, não oferece isolamento de segurança (`SECURITY.md`). Recomenda-se Docker ou VM para isolamento real (`SECURITY.md`).
- **Aprovação de comandos**: O agente `plan` nega edições e pede permissão para comandos bash (`README.md`).
- **Rede**: Server mode é opt-in e protegido por HTTP Basic Auth (`OPENCODE_SERVER_PASSWORD`) (`SECURITY.md`).
- **Segredos**: Redação de argumentos sensíveis no CLI (`packages/cli/src/index.ts`), `.gitleaksignore` (Raiz).
- **Fora do escopo**: Comportamento de LLMs, servidores MCP externos e arquivos de configuração maliciosos (`SECURITY.md`).

## 8. Observabilidade, testes, CI e maturidade
- **Observabilidade**: OpenTelemetry (`@effect/opentelemetry`, `@opentelemetry/*` em `packages/util/package.json`).
- **Testes**: Unitários, e2e com Playwright, testes de componentes, testes de paridade entre JS e Rust (`packages/app/package.json`, `packages/cli-rs/package.json`).
- **CI**: GitHub Actions (`.github/workflows/`), workflow de release (`README.md`).
- **Maturidade**: Versão 2.x, branch padrão `dev` (`AGENTS.md`), uso de Cloudflare Workers para infraestrutura de backend (`services/*`). Não usa Changesets (`AGENTS.md`).

## 9. Limitações e lacunas observadas
- Falta de sandbox de segurança nativa para o agente (`SECURITY.md`).
- Relatórios de segurança gerados por IA são banidos automaticamente (`SECURITY.md`).
- Branch padrão é `dev` em vez de `main` (`AGENTS.md`).
- [NÃO CONSTA NO RESUMO] para outras limitações de produto.

## 10. Multiagente, celular/remoto e outras superfícies
- **Multiagente**: Agentes `build` e `plan`, orquestração interna com subagente `@general` (`README.md`).
- **Celular/remoto**: [NÃO CONSTA NO RESUMO] (Apenas menção a "opencode-mobile" como exemplo de nome que terceiros não devem usar sem aviso de isenção de responsabilidade `README.md`).
- **Acesso remoto**: Server mode (`SECURITY.md`), cliente de túnel (`@opentunnel/client` em `packages/cli/package.json`).
- **Outras superfícies**: Desktop app (macOS, Windows, Linux) (`README.md`), extensão VS Code (`sdks/vscode/package.json`), services no Cloudflare (`services/legacy`, `services/update`).

## Funcionalidades marcantes
- TUI construída com SolidJS renderizado via Rust (`opentui` em `packages/cli-rs/Cargo.toml`).
- Sistema de "codemode" para execução confinada de código usando a VM `psychoscript` (`packages/codemode/package.json`).
- Testes de paridade profunda entre a implementação Rust e JS (`packages/cli-rs/package.json`).
- Gravação e replay determinístico de tráfego HTTP/WebSocket com cassetes para testes (`packages/http-recorder/src/index.ts`).
- Uso intensivo da biblioteca `Effect` para tipagem, injeção de dependência e resiliência em todo o core (`packages/core/package.json`, `packages/util/package.json`).
- Suporte massivo e nativo a dezenas de provedores de IA e protocolos (MCP, ACP) sem depender de gateways externos (`packages/ai/src/providers/index.ts`, `packages/cli/package.json`).