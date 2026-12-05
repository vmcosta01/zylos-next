<!-- rascunho GhostCLI; modelo: gpt-6-astra; gerado em 2026-12-01T21:04:02; NAO conferido no codigo -->
## 1. Identificação

- **Nome:** Gemini CLI (`@google/gemini-cli`)
- **Versão:** `0.73.0-nightly.20261123.gaafdfdfb5` (`package.json`)
- **Licença:** Apache License 2.0 (`LICENSE`, `README.md`)
- **Linguagens:** TypeScript (1805 arquivos `.ts`), TSX (425 arquivos `.tsx`), JavaScript, Python, Shell, além de Markdown e YAML para documentação e CI.
- **Tamanho:** 3075 arquivos versionados na árvore do repositório.
- **Organização:** Mantido pelo Google e comunidade open source, sob a organização GitHub `google-gemini` (`README.md`).

## 2. Propósito e público

Agente de terminal open-source focado em fluxos de trabalho corporativos com licenças **Gemini Code Assist Standard / Enterprise** e **Code Assist for GitHub** no Google Cloud (`README.md`). O acesso gratuito individual e planos Google AI Pro/Ultra foram migrados para o "Antigravity CLI" em junho de 2026 (`README.md`). Não é otimizado para a série de modelos Gemini 4+ (`README.md`). O público-alvo são desenvolvedores e equipes corporativas que utilizam infraestrutura do Google Cloud (`README.md`).

## 3. Arquitetura e stack

Monorepo gerenciado via NPM Workspaces (`package.json`, `docs/npm.md`). A interface principal é uma TUI (Terminal User Interface) construída com React e Ink (`packages/cli/package.json`).

Componentes principais (`docs/npm.md`, `package.json` das pastas):
- `packages/cli`: Interface de usuário, parsing de comandos, empacotado como executável único auto-contido.
- `packages/core`: Backend, comunicação com a API Gemini, gerenciamento de ferramentas, cache local e motor de políticas.
- `packages/a2a-server`: Servidor HTTP baseado em Express para o protocolo Agent-to-Agent (A2A).
- `packages/sdk`: SDK programático dependente do core.
- `packages/devtools`: Ferramentas de desenvolvimento com cliente web (React + WebSocket).
- `packages/vscode-ide-companion`: Extensão para VS Code (Engine `^1.99.0`).
- `third_party/get-ripgrep`: Wrapper para download e uso do binário ripgrep.

Stack notável: Node.js >= 20, TypeScript, React, Ink, Zod, OpenTelemetry, gRPC, Puppeteer-core, Tree-sitter (`packages/core/package.json`, `packages/cli/package.json`).

## 4. Funcionalidades principais

- Geração e compreensão de código via prompts multimodais (PDFs, imagens) (`README.md`).
- Execução de comandos shell interativos e não-interativos via pseudo-terminal (node-pty) (`docs/tools/shell.md`).
- Modo Headless para scripts e automação CI/CD com saída JSON ou JSONL em streaming (`docs/cli/headless.md`).
- Plan Mode: Ambiente somente leitura para planejamento arquitetural antes da implementação (`docs/cli/plan-mode.md`).
- Rewind: Capacidade de voltar a estados anteriores da conversa e reverter alterações de arquivos feitas pela IA (`docs/cli/rewind.md`).
- Gerenciamento de tarefas via ferramenta `write_todos` e grafo de dependências experimental `tracker_*` (`docs/tools/todos.md`, `docs/tools/tracker.md`).
- Roteamento de modelos automático (Auto) com fallback transparente de Pro para Flash em caso de limite de taxa (`docs/cli/model.md`, `docs/core/index.md`).
- Temas customizáveis via configurações JSON (`docs/cli/themes.md`).

## 5. Modelo de extensão, integrações e APIs expostas

- **MCP (Model Context Protocol):** Suporte nativo a servidores MCP configuráveis via `~/.gemini/settings.json` para estender capacidades (ex: geração de mídia, banco de dados) (`README.md`, `docs/index.md`).
- **ACP (Agent Client Protocol):** Modo operacional via flag `--acp` usando JSON-RPC sobre stdio para integração padronizada com IDEs (JetBrains, Zed, etc.) (`docs/cli/acp-mode.md`, `packages/cli/package.json`).
- **A2A (Agent-to-Agent):** Servidor dedicado utilizando o SDK `@a2a-js/sdk` (`packages/a2a-server/package.json`).
- **Hooks:** Sistema de interceptação síncrona via scripts externos em pontos específicos do loop agêntico (ex: `BeforeTool`, `AfterModel`, `SessionStart`), comunicando-se estritamente via JSON em stdin/stdout (`docs/hooks/index.md`).
- **Agent Skills:** Padrão aberto para injeção sob demanda de expertise especializada, carregada apenas quando ativada pelo modelo, descoberta em múltiplos níveis (built-in, extensions, user, workspace) (`docs/cli/skills.md`).
- **SDK:** Pacote `@google/gemini-cli-sdk` exportado para uso externo (`packages/sdk/package.json`).
- **Extensões VS Code:** Companion extension que registra comandos como aceitar diffs diretamente na IDE (`packages/vscode-ide-companion/package.json`).

## 6. Estado, persistência e memória

- **Memória de longo prazo:** Persistida editando diretamente arquivos Markdown (`GEMINI.md`). Possui hierarquia de contexto: global (`~/.gemini/GEMINI.md`), workspace e JIT (carregado dinamicamente ao acessar diretórios) (`docs/cli/gemini-md.md`, `docs/tools/memory.md`).
- **Sessões e Histórico:** Compressão automática do histórico de chat quando se aproxima do limite de tokens do modelo (`docs/core/index.md`).
- **Checkpointing:** Salvamento e retomada de conversas (`README.md`, `docs/index.md`).
- **Estado de Tarefas:** Rastreador de tarefas persiste estado no diretório `.gemini/tmp/tracker/<session-id>`, restrito à sessão atual (`docs/tools/tracker.md`).

## 7. Segurança, isolamento e permissões

- **Sandboxing:** Isolamento de execução de ferramentas suportando múltiplos backends: Seatbelt nativo do macOS (`sandbox-exec`), Docker, Podman, runsc e lxc. Perfis variam de `permissive-open` a `strict-proxied` (`docs/cli/sandbox.md`).
- **Policy Engine:** Motor de políticas para controle granular de execução de ferramentas, utilizando regras baseadas em regex RE2 e prefixos de comando (`docs/core/index.md`, `docs/tools/shell.md`).
- **Modos de Aprovação:** Configuração de aprovação padrão para ferramentas: `default` (prompt), `auto_edit` (aprova edições), `plan` (somente leitura) e `YOLO` (aprova tudo via linha de comando) (`docs/cli/settings.md`).
- **Segredos e Auth:** Suporte a OAuth (Login com Google), Chaves de API Gemini e Vertex AI. Armazenamento seguro de tokens via Keychain para MCP (`README.md`, `packages/core/index.ts`).
- **Trusted Folders:** Controle de políticas de execução por diretório confiável (`README.md`).
- **Enterprise:** Arquivos de configuração de sistema (`system-defaults.json` e overrides) garantem que administradores imponham temas e configurações de segurança sobre preferências de usuário (`docs/cli/enterprise.md`).

## 8. Observabilidade, testes, CI e maturidade

- **Observabilidade:** Integração completa com OpenTelemetry (logs, métricas, traces). Exportação suportada para Genkit UI, Jaeger local e Google Cloud (Trace, Monitoring, Logging) (`docs/cli/telemetry.md`, `docs/local-development.md`).
- **Testes:** Framework robusto incluindo testes unitários (Vitest), testes de integração E2E com runner customizado e matrizes de sandbox (none, docker, podman), e testes de regressão de memória (heap growth) executados noturnamente (`docs/integration-tests.md`).
- **Behavioral Evals (EDK):** Kit de avaliação comportamental automatizada para validar chamadas de ferramentas e evitar comandos destrutivos, com validação estrutural rígida (`docs/behavioral-evals.md`).
- **CI/CD:** 47 workflows no GitHub Actions. Triagem automatizada de issues usando o próprio modelo Gemini para aplicar labels de área, tipo e prioridade (`docs/issue-and-pr-automation.md`).
- **Maturidade e Releases:** Ciclo semanal rigoroso (Nightly diário -> Preview às terças -> Stable após 1 semana de dogfooding). Inclui checklist manual de Jornada Crítica do Usuário (CUJ) e smoke tests pós-deploy no npm (`docs/releases.md`, `docs/release-confidence.md`).

## 9. Limitações e lacunas observadas

- Não possui camada gratuita; restrito a licenças corporativas pagas do Code Assist ou chaves de API/Vertex (`README.md`).
- Não otimizado para a família de modelos Gemini 4+ (ex: Argon) e não deve ser usado para benchmarking de modelos (`README.md`).
- O recurso de Rewind não reverte edições manuais feitas pelo usuário nem efeitos colaterais gerados pela ferramenta de shell (`docs/cli/rewind.md`).
- Contagem de tokens em cache não está disponível para usuários autenticados via OAuth, pois a API do Code Assist não suporta criação de conteúdo em cache (`docs/resources/faq.md`).
- As configurações corporativas previnem uso acidental, mas a documentação adverte explicitamente que não constituem uma barreira de segurança infalível contra um ator malicioso com privilégios de administrador local (`docs/cli/enterprise.md`).
- O rastreador de tarefas (`tracker_*`) ainda é marcado como funcionalidade experimental (`docs/tools/tracker.md`).

## 10. Multiagente, celular/remoto e outras superfícies

- **Subagentes:** Arquitetura multiagente onde o agente principal delega tarefas a especialistas (ex: `codebase_investigator`, `cli_help`, `generalist`). Subagentes operam em loops de contexto independentes para economizar tokens e podem ser invocados explicitamente via sintaxe `@nome` (`docs/core/subagents.md`).
- **Agentes Remotos:** Documentação menciona suporte a subagentes remotos (`docs/index.md` aponta para `docs/core/remote-agents.md`, embora o conteúdo detalhado não conste no resumo).
- **Servidor A2A:** Pacote dedicado (`packages/a2a-server`) permite que o CLI atue como servidor para o protocolo Agent-to-Agent (`packages/a2a-server/package.json`).
- **Celular/Remoto:** [NÃO CONSTA NO RESUMO] nenhuma menção a aplicativos móveis nativos ou interfaces dedicadas para acesso remoto via celular.
- **Bots e Ferramentas:** Presença de diretórios utilitários como `tools/caretaker-agent` (com deploy via Cloud Run) e `tools/gemini-cli-bot` (`Árvore de pastas`).

## Funcionalidades marcantes

- **Sistema de Agent Skills com Carregamento Sob Demanda:** Injeta metadados no prompt inicial, mas só carrega o corpo da instrução e libera acesso aos recursos do diretório após aprovação explícita do usuário durante a ativação (`docs/cli/skills.md`).
- **Triagem de Issues Alimentada por IA:** Utiliza um modelo Gemini dentro dos próprios GitHub Actions para ler, classificar e aplicar labels de prioridade/área automaticamente nas issues abertas (`docs/issue-and-pr-automation.md`).
- **Rewind Transacional:** Capacidade rara de retroceder o histórico da conversa e simultaneamente reverter as mutações exatas realizadas no sistema de arquivos pela IA naquele passo específico (`docs/cli/rewind.md`).
- **Protocolo ACP Nativo sobre Stdio:** Implementação direta do Agent Client Protocol transformando o CLI num servidor JSON-RPC agnóstico para qualquer editor compatível, sem necessidade de adaptadores proprietários (`docs/cli/acp-mode.md`).
- **Grafo de Tarefas Experimental (Tracker):** Substituição da lista plana de "todos" por um grafo acíclico dirigido (DAG) persistente na sessão, permitindo modelar dependências complexas entre subtarefas (`docs/tools/tracker.md`).