# Relatório de engenharia reversa por leitura: SeeRay11/OpenFlow
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| :--- | :--- |
| Repo | SeeRay11/OpenFlow |
| Commit e data | `0723cacdcc3c04f4bf3b3c0e147ff2c872daff83` 2026-10-18T11:42:55-07:00 |
| Licença | MIT (`LICENSE:1`) |
| Linguagens | TypeScript (2784 .ts, 632 .tsx) |
| Arquivos versionados | 6638 |

O repositório não é trivial em volume bruto (6638 arquivos), mas o código próprio do OpenFlow é mínimo. O README afirma que todo o código do OpenFlow vive em `packages/flow` e que nenhum pacote upstream foi modificado (`README.md:11-13`). A evidência fornecida não contém nenhum arquivo da pasta `packages/flow`. O que se lê aqui é quase inteiramente o motor upstream `opencode` (pacotes `app`, `cli`, `client`, `codemode`, `console`). O mecanismo de pipeline visual que a rodada esperava encontrar está representado apenas por dois arquivos JSON de exemplo na pasta `.openflow/pipelines/` e pelo script lançador `openflow.ts`. A busca no zylos por `pipeline_definition`, `role_card`, `ipc_protocol` e `tool_runtime` retornou zero ocorrências.

## 2. Propósito e público

O README diz que o OpenFlow é um construtor visual para fluxos de trabalho multiagente de IA, onde o usuário arrasta cartões de papéis num canvas, liga um pipeline (planner → architect → coder), salva e roda com agentes paralelos reais (`README.md:3-5`). O público são desenvolvedores que usam o motor headless do opencode e querem uma interface gráfica para orquestrar múltiplos agentes sem editar manualmente os arquivos de configuração JSON. O código confirma que o lançador unifica o motor (porta 4096) e o canvas (porta 5174) num único comando (`openflow.ts:5-7`), mas a lógica de arrastar cartões e o canvas em si não estão na evidência.

## 3. Arquitetura e stack

A stack é Bun 1.3+ como runtime único (`README.md:20`, `package.json:7`), SolidJS para a aplicação web (`package.json:87-89`), Effect-TS para o servidor HTTP e CLI (`packages/cli/src/commands/handlers/serve.ts:1-13`), Hono para rotas (`package.json:69`), Drizzle ORM para persistência (`package.json:64-65`), Vite para build (`package.json:86`), Zod para validação (`package.json:80`) e Playwright para testes E2E (`package.json:76`).

A arquitetura é um monorepo workspace (`package.json:21`). O OpenFlow atua como uma camada fina sobre o `opencode serve`. O script `openflow.ts` importa `launchPlan` de `./packages/flow/lib/launch` e `healthy` de `./packages/flow/lib/opencode-process` (`openflow.ts:21-22`), gerencia portas, faz spawn dos processos filhos e aguarda o health check do motor antes de abrir o navegador (`openflow.ts:140-215`). Os pipelines são definidos como JSON estático na pasta `.openflow/pipelines/` e convertidos para o formato de configuração de agentes do opencode (`.openflow/generated/orchestrated-build.opencode.json:1-54`).

## 4. Funcionalidades principais

**Lançador unificado e gestão de portas**: O código faz o gerenciamento de duas portas (4096 para o motor, 5174 para o canvas). Se uma porta estiver ocupada por um processo morto, a função `freePort` mata o PID usando `lsof -ti tcp:${port}` no POSIX ou `netstat` + `taskkill` no Windows (`openflow.ts:56-78`). A função `killTree` garante que toda a árvore de processos seja encerrada via `process.kill(-pid, "SIGTERM")` no POSIX (`openflow.ts:85-99`). O loop de espera pelo motor tem timeout de 90 segundos e polling de 500ms (`openflow.ts:73`, `openflow.ts:168`).

**Definição de pipelines em JSON**: O código faz a declaração de nós e arestas. O arquivo `.openflow/pipelines/diamond.json:1-108` define quatro nós (planner, worker-a, worker-b, reviewer) com prompts restritivos ("Answer in ONE sentence. Never call any tool."), permissões granulares (ex: planner tem `read: true`, `write: false`, `bash: false` em `.openflow/pipelines/diamond.json:10-16`) e modelo fixo `opencode/nemotron-3.5-lightning-free`. As arestas formam um grafo direcionado acíclico (DAG) onde o planner alimenta ambos os workers, que convergem para o reviewer (`.openflow/pipelines/diamond.json:78`). O pipeline `feature-build.json` define uma cadeia linear planner → architect → coder (`.openflow/pipelines/feature-build.json:58`).

**Geração de configuração de agentes**: O arquivo `.openflow/generated/orchestrated-build.opencode.json:1-54` mostra como o pipeline é traduzido para o formato nativo do opencode. Cada nó vira uma entrada no objeto `agent` com nome composto (`orchestrated-build-orchestrator-nmtnsikw10`), modo `primary`, prompt injetado e mapa de permissões (`read`, `grep`, `glob`, `edit`, `bash`, `question` com valores `allow` ou `deny`).

**Redução de eventos de sessão (upstream)**: O arquivo `packages/app/src/context/server-session-v2-reducer.ts:14-417` implementa um reducer imutável que processa dezenas de tipos de eventos SSE do motor (`session.input.admitted`, `session.step.started`, `session.tool.called`, `session.compaction.ended`, etc.) e atualiza o estado de mensagens da UI. Isso pertence ao opencode, não ao OpenFlow.

**Runtime CodeMode isolado (upstream)**: O arquivo `packages/codemode/src/interpreter/runtime.ts:108` transpila TypeScript para JavaScript via compilador TS, parseia com Acorn e executa num interpretador customizado com sandbox de valores (`SandboxDate`, `SandboxPromise`, etc. em `packages/codemode/src/tool-runtime.ts:13-20`). Isso é infraestrutura de ferramentas do opencode.

**Serviço Daemon e autenticação (upstream)**: O arquivo `packages/cli/src/services/daemon.ts:44-56` gera senhas aleatórias de 32 bytes, salva com permissão `0o600` e registra o servidor num arquivo `server.json` com PID e versão para health check (`packages/cli/src/services/daemon.ts:164-186`).

## 5. Modelo de extensão / integrações / APIs expostas

O motor expõe uma API HTTP (Hono) protegida por senha Basic Auth (`packages/app/src/utils/server-protocol.ts:6-11`). O contrato da API define grupos como `server.agent`, `server.session`, `server.message`, `server.model`, `server.permission`, `server.skill` (`packages/client/src/contract.ts:19-38`). O OpenFlow não expõe API própria; ele consome a API do opencode e traduz seus pipelines JSON para configurações de agentes que o motor carrega na inicialização. O README menciona integração MCP (Model Context Protocol) e skills, mas o mecanismo de importação/exportação de pipelines não está na evidência [NÃO-VERIFICADO].

## 6. Estado, persistência, memória

O estado do canvas (posições dos nós, conexões) presumivelmente é serializado nos arquivos JSON da pasta `.openflow/pipelines/` [NÃO-VERIFICADO]. O motor opencode usa SQLite via Drizzle ORM (`@effect/sql-sqlite-bun` em `package.json:36`). O daemon persiste seu registro em `<Global.Path.state>/server.json` e a senha em `<Global.Path.state>/password` (`packages/cli/src/services/daemon.ts:39-41`). O frontend mantém estado de sessão em stores SolidJS com reducers puros (`packages/app/src/context/global-sync/event-reducer.ts:37-64`) e filas de refresh assíncronas (`packages/app/src/context/global-sync/queue.ts:8-87`). Não há mecanismo de memória compartilhada entre os agentes do pipeline além do fluxo de texto via prompts e outputs intermediários [NÃO-VERIFICADO].

## 7. Segurança

O código aplica isolamento de permissões por papel no nível de configuração do agente. No arquivo `.openflow/generated/orchestrated-build.opencode.json:8-15`, o orquestrador e o arquiteto recebem `edit: deny` e `bash: deny`, enquanto o coder recebe `edit: allow` e `bash: allow`. O revisor também é restrito à leitura. O daemon gera credenciais criptograficamente seguras (`randomBytes(32)` em `packages/cli/src/services/daemon.ts:50`) e grava arquivos com modo `0o600` (`packages/cli/src/services/daemon.ts:53`, `packages/cli/src/services/daemon.ts:171`). O runtime CodeMode bloqueia acesso a membros perigosos como `__proto__`, `constructor` e `prototype` (`packages/codemode/src/tool-runtime.ts:152-154`), valida profundidade máxima de dados (32 níveis, `packages/codemode/src/tool-runtime.ts:122`) e sanitiza caminhos de sistema em mensagens de erro (`packages/codemode/src/interpreter/runtime.ts:151-152`).

## 8. Build, testes, CI

O build usa Vite (`package.json:86`) e Turborepo para typecheck (`package.json:23`). O script de teste na raiz é intencionalmente desativado: `"test": "echo 'do not run tests from root' && exit 1"` (`package.json:23`). A evidência inclui utilitários de teste E2E robustos baseados em Playwright, como um transporte SSE mockado que intercepta `window.fetch` para injetar eventos sintéticos (`packages/app/e2e/utils/sse-transport.ts:58-317`) e sondas de performance de timeline que medem layout shifts, long tasks e estabilidade visual durante streaming (`packages/app/e2e/performance/timeline/session-timeline-stream-probe.ts:65-450`). Estes testes pertencem ao upstream opencode. O lint usa oxlint (`package.json:23`).

## 9. Pontos de atenção e riscos

Licença MIT (`LICENSE:1-11`), permitindo uso comercial e modificação, com copyright compartilhado entre o upstream opencode (2025) e contribuidores OpenFlow (2026). Risco principal: o código real do editor visual (pasta `packages/flow`) não foi fornecido na evidência, impossibilitando validar a complexidade do canvas, a execução paralela real dos agentes e o mecanismo de passagem de contexto entre nós do DAG. O README promete "real parallel agents" (`README.md:12`), mas os JSONs mostram apenas definições estáticas; a orquestração dinâmica depende de código não verificado. Outro risco é a dependência total do motor opencode: se o upstream quebrar a API de agentes ou o formato de configuração, o OpenFlow quebra junto. O uso de `bun` como runtime exclusivo limita a portabilidade para ambientes Node.js padrão.

## 10. Escopo da leitura

Lido: `LICENSE`, `README.md`, `package.json`, `openflow.ts`, `.openflow/pipelines/diamond.json`, `.openflow/pipelines/feature-build.json`, `.openflow/generated/orchestrated-build.opencode.json`, e amostras significativas do upstream opencode (`packages/app/src/context/server-session-v2-reducer.ts`, `packages/app/src/context/global-sync/event-reducer.ts`, `packages/app/src/context/global-sync/queue.ts`, `packages/app/src/context/prompt-state.ts`, `packages/app/src/components/prompt-input/build-request-parts.ts`, `packages/app/src/components/prompt-input/contracts.ts`, `packages/app/src/pages/session/composer/session-composer-state.ts`, `packages/app/src/pages/session/composer/session-request-tree.ts`, `packages/app/src/pages/session/timeline/model.ts`, `packages/app/src/pages/session/timeline/row-reconciliation.ts`, `packages/app/src/utils/server-protocol.ts`, `packages/app/src/utils/server-scope.ts`, `packages/app/src/utils/runtime-adapters.ts`, `packages/app/src/utils/agent.ts`, `packages/client/src/contract.ts`, `packages/client/src/generated/types.ts`, `packages/cli/src/commands/handlers/serve.ts`, `packages/cli/src/services/daemon.ts`, `packages/cli/src/framework/runtime.ts`, `packages/codemode/src/interpreter/runtime.ts`, `packages/codemode/src/tool-runtime.ts`, `packages/codemode/src/tool-schema.ts`, `packages/app/e2e/utils/sse-transport.ts`, `packages/app/e2e/performance/timeline/session-timeline-stream-probe.ts`, `packages/console/core/migrations/20260420184535_aromatic_molten_man/migration.sql`).

Ficou de fora: Todo o conteúdo da pasta `packages/flow` (o coração do OpenFlow), o restante dos 6638 arquivos do monorepo opencode, configurações de CI/CD (`.github/`), scripts de build e patches.

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

O que a rodada esperava: Fork do opencode com editor visual de pipeline de papéis; rodada disse já coberto (Fluxos F8).
A evidência confirma a avaliação da rodada. O conceito central do OpenFlow é definir pipelines multiagente como grafos (nós com papéis/prompts/permissões e arestas de dependência) em arquivos JSON declarativos (`.openflow/pipelines/diamond.json:1-108`, `.openflow/pipelines/feature-build.json:1-108` [NÃO-VERIFICADO]) e traduzi-los para configurações de agentes executáveis (`.openflow/generated/orchestrated-build.opencode.json:1-54`).

O que o zylos já tem:
O crate `crates/zylos-fluxos` já implementa exatamente este mecanismo: "Um [`Fluxo`] é um grafo de blocos ([`No`]) ligados por [`Aresta`]s. Ele é texto versionável (JSON ou TOML), é validado ([`validar`]) e vira o DAG que o orquestrador do gateway executa ([`para_dag`])." Além disso, `crates/zylos-bot-system` fornece o `DAGExecutor` para execução topológica de workflows, `crates/zylos-swarm-orchestrator` provê decomposição de tarefas e agendamento topológico com balanceamento de carga, e `crates/zylos-empresa` modela cargos, chefes e planejamento hierárquico. O isolamento de permissões por papel visto no OpenFlow já é coberto por `crates/zylos-ferramentas` (perfis e efeitos) e `crates/zylos-approval` (gates HITL).

O que construir: Nada. O editor visual (canvas drag-and-drop) é uma preocupação de frontend web que não se aplica à arquitetura de crates Rust do zylos. A representação de dados (DAG em JSON/TOML) e a execução orquestrada já são nativas no `zylos-fluxos` e `zylos-bot-system`. A única ideia potencialmente extraível seria o padrão de "papéis pré-configurados com restrições estritas de ferramentas por prompt" (visto em `.openflow/pipelines/diamond.json:9-16`), mas isso já é trivialmente expressável via `bot.toml` e políticas de aprovação no zylos.

Veredito final em uma linha: JÁ COBERTO (item 34.3 coordenação multiagente e Fluxos F8), pois o zylos-fluxos e o zylos-swarm-orchestrator já implementam a definição, validação e execução topológica de pipelines multiagente em Rust, tornando o mecanismo do OpenFlow redundante para o backend.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 56 |
| Corretas de primeira | 54 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 1 |
| Problemas restantes após o conserto | 1 |
