<!-- rascunho GhostCLI; modelo: gpt-6-astra; gerado em 2026-12-01T21:04:00; NAO conferido no codigo -->
## 1. Identificação (nome, versão, licença, linguagens, tamanho, organização)
- **Nome**: `herdr` (`Cargo.toml`)
- **Versão**: `0.9.5` (`Cargo.toml`, `docs/next/CHANGELOG.md`)
- **Licença**: Apache-2.0 (`LICENSE`, `README.md`, `Cargo.toml`)
- **Linguagens**: Rust (`.rs`), Zig (`.zig`), Markdown (`.md`, `.mdx`), TOML (`.toml`), C/C++ (`.c`, `.cpp`, `.h`), Python (`.py`), Nix (`.nix`), entre outras (`Extensões`)
- **Tamanho**: 3113 arquivos versionados (`Resumo`)
- **Organização**: `herdrdev` (`README.md`, `Cargo.toml`)

## 2. Propósito e público
- **Propósito**: Runtime e gerenciador de workspaces de terminal para agentes de codificação de IA. Mantém processos rodando em background, organiza painéis e detecta o estado dos agentes (`README.md`, `docs/next/website/src/content/docs/index.mdx`).
- **Público**: Desenvolvedores e engenheiros de software que utilizam agentes de codificação (como Claude Code, Codex, Cursor) e mantenedores de agentes (`README.md`, `AGENTS.md`).

## 3. Arquitetura e stack (componentes/crates/pacotes e como se ligam; interface: CLI, TUI, desktop, web, IDE)
- **Stack**: Rust com `tokio`, `ratatui`, `crossterm`, `portable-pty` (vendored) e `ghostty-vt` (binding para `libghostty-vt` vendored) (`Cargo.toml`, `crates/ghostty-vt/Cargo.toml`, `vendor/portable-pty/Cargo.toml`).
- **Componentes**: Binário principal (`src/main.rs`), crate interna `ghostty-vt` (`crates/ghostty-vt/`), e dependências vendored como `portable-pty` e `libghostty-vt` (`vendor/`).
- **Arquitetura**: Cliente-servidor. O servidor roda em background gerenciando PTYs e processos; o cliente é uma TUI que conecta via socket local (Unix socket ou Windows named pipe) (`docs/next/website/src/content/docs/concepts.mdx`, `AGENTS.md`).
- **Interface**: CLI (`src/cli/`), TUI (com suporte a mouse e teclado), e API via Socket local. Não possui interface web, desktop (Electron) ou IDE nativa (`README.md`, `docs/next/website/src/content/docs/quick-start.mdx`).

## 4. Funcionalidades principais
- **Persistência de sessão**: Desanexar (detach) sem parar o trabalho; o servidor mantém os terminais rodando e restaura o layout após reinícios (`README.md`, `docs/next/website/src/content/docs/session-state.mdx`).
- **Detecção de estado de agentes**: Classifica painéis como `working`, `blocked`, `idle` ou `done` através de leitura de tela (manifestos) ou integrações (`docs/next/website/src/content/docs/agents.mdx`).
- **Múltiplas máquinas**: Mantém trabalho local e máquinas SSH salvas na mesma janela com reconexões independentes (`README.md`).
- **TUI Mouse-first**: Clique, arrasto de divisores e menus de contexto, com atalhos de teclado opcionais estilo tmux (`prefix+c`, etc.) (`docs/next/website/src/content/docs/quick-start.mdx`, `docs/next/website/src/content/docs/keyboard.mdx`).
- **Workspaces e Abas**: Organização hierárquica de projetos e layouts (`docs/next/website/src/content/docs/concepts.mdx`).

## 5. Modelo de extensão, integrações e APIs expostas (MCP, ACP, A2A, SDKs, plugins, skills, extensões, hooks, provedores de modelo)
- **Plugins**: Pacotes executáveis com manifesto `herdr-plugin.toml` que declaram ações, eventos, painéis e link handlers. Não há SDK restrito; usam a CLI ou Socket API (`docs/next/website/src/content/docs/plugins.mdx`).
- **Integrações de Agentes**: Comandos `herdr integration install <agent>` instalam hooks para detectar estado ou restaurar sessões de agentes como Claude, Codex, Pi, Cursor, etc. (`docs/next/website/src/content/docs/integrations.mdx`).
- **Agent Skill**: Arquivo `skills/herdr/SKILL.md` que ensina agentes de IA a controlar o Herdr via CLI quando a variável `HERDR_ENV=1` está presente (`docs/next/website/src/content/docs/agent-skill.mdx`).
- **API Socket**: API local via socket com schema JSON para controle de workspaces, painéis, agentes e subscrição de eventos (`docs/next/website/src/content/docs/socket-api.mdx`).
- **Extensões Pi**: Diretório `.pi/extensions/` com provedores de autocomplete (ex: `github-issues-autocomplete`) (`.pi/extensions/github-issues-autocomplete/index.ts`).
- **MCP, ACP, A2A, Provedores de modelo**: [NÃO CONSTA NO RESUMO]

## 6. Estado, persistência e memória (sessões, histórico, memória de longo prazo)
- **Sessões**: Namespaces persistentes (`session.json`), suportando sessões nomeadas via `herdr session attach <name>` (`docs/next/website/src/content/docs/concepts.mdx`).
- **Snapshot Restore**: Salva layout, cwd e foco. Processos originais não sobrevivem a restarts do servidor, mas o layout é recriado (`docs/next/website/src/content/docs/session-state.mdx`).
- **Histórico de tela**: "Pane screen history" permite replays recentes da tela do terminal (`docs/next/website/src/content/docs/windows-beta.mdx`).
- **Snapshots de layout**: Mantém até 48 snapshots em `session-snapshots/` para recuperação (`docs/next/website/src/content/docs/session-state.mdx`).
- **Memória de longo prazo**: [NÃO CONSTA NO RESUMO]

## 7. Segurança, isolamento e permissões (sandbox, aprovação de comandos, rede, segredos)
- **Sandbox**: Não há sandbox para plugins. Eles rodam com as permissões do usuário e têm acesso total à CLI (`docs/next/website/src/content/docs/plugins.mdx`).
- **Aprovação de comandos**: `herdr plugin install` mostra preview do código e comandos antes da confirmação interativa (`docs/next/website/src/content/docs/plugins.mdx`).
- **Rede/Segredos SSH**: O Herdr não armazena senhas ou chaves privadas SSH, apenas perfis de conexão (`docs/next/website/src/content/docs/cli-reference.mdx`).
- **Permissões Windows**: Servidores elevados exigem clientes administradores por padrão, configurável via `[server] allow_unelevated_clients = true` (`docs/next/CHANGELOG.md`, `docs/next/website/src/content/docs/windows-beta.mdx`).
- **Segurança de Agentes**: O skill file exige `HERDR_ENV=1` para evitar que agentes fora do Herdr controlem a sessão (`docs/next/website/src/content/docs/agent-skill.mdx`).

## 8. Observabilidade, testes, CI e maturidade
- **Testes**: `just test` (unitários), `just check` (formatação e manutenção), `just bench-render-scale` e `just bench-release-smoke` para benchmarks de performance (`README.md`, `AGENTS.md`).
- **CI**: 11 workflows em `.github/workflows/` (`Árvore`).
- **Observabilidade**: Usa `tracing` e `tracing-subscriber` para logs (`Cargo.toml`).
- **Maturidade**: Versão 0.9.5, com documentação versionada (0.5.11 até 0.9.5), changelog detalhado e política de contribuição estrita contra spam de agentes (`docs/next/CHANGELOG.md`, `CONTRIBUTING.md`, `docs/versions/README.md`).

## 9. Limitações e lacunas observadas
- **Processos efêmeros**: Processos originais dentro dos painéis não sobrevivem a restarts do servidor; apenas o layout e sessões de agentes com integração nativa são restaurados (`README.md`, `docs/next/website/src/content/docs/session-state.mdx`).
- **Windows**: Suporte a plugins ainda em "preview", uso de ConPTY em vez do modelo Unix PTY, e algumas dependências de plataforma (`docs/next/website/src/content/docs/windows-beta.mdx`).
- **Política de Contribuição**: Não aceita pull requests não solicitados, fechando-os automaticamente para evitar spam de agentes de IA não controlados (`CONTRIBUTING.md`).
- **Agentes não suportados**: Agentes sem integração ou detecção de tela aparecem apenas como terminais simples, sem classificação de estado (`docs/next/website/src/content/docs/agents.mdx`).

## 10. Multiagente, celular/remoto e outras superfícies (subagentes, orquestração, acesso remoto, app móvel)
- **Multiagente/Orquestração**: Agentes podem criar painéis, ler outputs, esperar por outros agentes (`agent wait`) e enviar prompts via CLI/Socket API (`README.md`, `docs/next/website/src/content/docs/agent-skill.mdx`).
- **Celular**: Não há app móvel nativo. Funciona via SSH em clientes de terminal no celular (ex: moshi no iPhone), adaptando a TUI para telas estreitas (`docs/next/website/src/content/docs/how-to-work.mdx`).
- **Acesso Remoto**: `herdr --remote <host>` para anexar a servidores remotos via SSH mantendo a UI local, ou rodar `herdr` diretamente dentro do SSH (`docs/next/website/src/content/docs/how-to-work.mdx`).
- **App Desktop/Web/IDE**: [NÃO CONSTA NO RESUMO]

## Funcionalidades marcantes
- **Detecção de estado por "screen detection"**: Lê o buffer do terminal e usa manifestos de evidência para classificar o estado de agentes (`working`, `blocked`, `idle`) sem exigir que o agente exponha uma API (`AGENTS.md`, `docs/next/website/src/content/docs/agents.mdx`).
- **TUI Mouse-first com arrasto**: Interface de terminal que permite clicar, arrastar divisores e usar menus de contexto, mantendo compatibilidade com prefixos de teclado (`docs/next/website/src/content/docs/concepts.mdx`).
- **Skill file para agentes (`SKILL.md`)**: Ensina agentes de IA a operarem o próprio multiplexador via variável de ambiente `HERDR_ENV=1` (`docs/next/website/src/content/docs/agent-skill.mdx`).
- **Recusa estrita de PRs de IA**: Política em `CONTRIBUTING.md` que fecha automaticamente pull requests não solicitados para mitigar spam gerado por LLMs (`CONTRIBUTING.md`).
- **Separação de Estado e Runtime**: Arquitetura que isola `AppState` (dados puros testáveis) de `PaneRuntime` e PTYs, com renderização pura (`AGENTS.md`).