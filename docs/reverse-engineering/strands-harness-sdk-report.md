# Relatório de engenharia reversa por leitura: strands-agents/harness-sdk
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
| Repo | `strands-agents/harness-sdk` |
| Commit | `69a42850b0a5427690fb643a05b87964cf1e2103` (2026-12-01T16:23:36-08:00) |
| Licença | Apache-2.0 (`Cargo.toml:11`, badge no `README.md:23`) |
| Linguagens | TypeScript (1497), Python (1031), Rust (600), Markdown (424), MDX (383), YAML (186), JSON (109), Astro (101) |
| Arquivos versionados | 4804 |

O repositório não é trivial. É um monorepo denso com três SDKs completos (Python, TypeScript, Rust), três harnesses montados, CLI, servidor MCP e site de documentação. A rodada esperava a versão Rust (`strands-rs`) como referência de API para comparar no item F34.25.2. O código confirma integralmente a expectativa: o workspace Rust existe em `Cargo.toml:3` com os membros `strands-rs/strands`, `strands-rs/strands-macros` e `harness-rs/strands-harness`.

## 2. Propósito e público

O README diz que é "A model-driven approach to building AI agents in just a few lines of code" (`README.md:54`). O código faz exatamente isso: fornece um laço de agente onde o modelo pede ferramentas, o SDK executa e devolve o resultado até o modelo responder (`strands-rs/strands/src/lib.rs:3-5`). O público são desenvolvedores construindo agentes de IA que querem controle total sobre o loop, provedores de modelo, ferramentas, memória e sessões, sem depender de control plane hospedado (`README.md:54`). O harness é a camada de conveniência que monta tudo com padrões otimizados via uma única chamada `create_harness()` (`harness-rs/strands-harness/src/lib.rs:3`).

## 3. Arquitetura e stack

Monorepo poliglota gerenciado por npm workspaces (`package.json:8-10`) e Cargo workspace (`Cargo.toml:1-3`).

**Stack Rust:**
- Async runtime: `tokio` 1.50 (`Cargo.toml:25`)
- Serialização: `serde`, `serde_json`, `schemars` 1 para geração de schema JSON de ferramentas (`Cargo.toml:34-36`)
- HTTP: `reqwest` 0.13 com rustls (`Cargo.toml:56`)
- AWS: `aws-sdk-bedrockruntime`, `aws-sdk-bedrockagentcore`, `aws-config` 1.x (`Cargo.toml:44-50`)
- MCP: `rmcp` 3.9 (`Cargo.toml:58`)
- Telemetria: `opentelemetry` 0.33, `tracing` (`Cargo.toml:65-71`)
- Autorização: `cedar-policy` 4.14.0 travado exato (`Cargo.toml:75`), `dogwood-ops` 1.2 (`Cargo.toml:79`)
- Sandbox Python: `monty` 1.5.0, `monty-pool` 1.5.0 travados exatos (`Cargo.toml:82-84`)
- Macros procedurais: `syn` 3, `quote`, `darling` (`Cargo.toml:87-90`)
- Builder pattern: `bon` 3 (`Cargo.toml:41`)
- MSRV: Rust 1.96 (`Cargo.toml:10`), toolchain CI 1.100.0 (`rust-toolchain.toml:6`)
- Lints rigorosos: `unsafe_code = "forbid"`, `unwrap_used = "deny"`, `panic = "deny"` (`Cargo.toml:96-108`)

A arquitetura separa o SDK puro (`strands-rs/strands`) da montagem opinada (`harness-rs/strands-harness`). O SDK expõe traits (`Model`, `Tool`, `Sandbox`, `Storage`, `MemoryStore`, `Plugin`, `InterventionHandler`) e o harness compõe instâncias padrão.

## 4. Funcionalidades principais

**Laço do agente e builder**
O que faz: constrói e executa o agente com modelo, prompt, ferramentas e limites.
Onde: `strands-rs/strands/src/lib.rs:29-34` (exemplo no doc), `harness-rs/strands-harness/src/agent.rs:225-361` (`HarnessAgentOptions`).
Como funciona: `Agent::builder()` aceita modelo, system prompt e tools. O harness usa `bon::Builder` para gerar `HarnessAgentOptions` com defaults (`harness-rs/strands-harness/src/defaults.rs:7-37`), resolvendo modelo, ferramentas embutidas, memória e sessões antes de chamar o SDK.

**Macros `#[tool]` e `#[tools]`**
O que faz: transforma funções async em ferramentas registráveis com schema JSON automático.
Onde: `strands-rs/strands-macros/src/lib.rs:83-86` (`#[tool]`), `strands-rs/strands-macros/src/lib.rs:108` (`#[tools]`).
Como funciona: extrai nome, descrição (do doc comment), parâmetros (com `Option<T>` virando opcional no schema), valida input contra o schema gerado via `schemars` antes da chamada e mapeia o retorno para `ToolResultBlock` (`strands-rs/strands-macros/src/lib.rs:15-48`).

**Ferramentas embutidas do harness**
O que faz: shell, read, write, edit, web_fetch, web_search, programmatic_tool_caller, subagent.
Onde: `harness-rs/strands-harness/src/config.rs:34-63` (`BuiltinToolName`), `harness-rs/strands-harness/src/factory.rs:64-96` (`BuiltinToolFactory`).
Como funciona: cada ferramenta tem um construtor na factory. O `programmatic_tool_caller` roda código Python escrito pelo modelo num interpretador Monty isolado (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:1-39`), expondo as outras ferramentas como funções async.

**Programmatic Tool Caller (Monty)**
O que faz: permite ao modelo orquestrar múltiplas ferramentas via código Python em um turno.
Onde: `harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:212-319`.
Como funciona: o código roda em VM Monty com limites de tempo (60s VM, 900s wall-clock), memória (256 MiB) e suspensões (1000) (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:138-142`). Pode rodar em subprocesso worker (`monty-runtime` 1.5.0) para isolamento de crash ou in-process com aviso (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:144-159`). Chamadas internas passam pelo pipeline completo de hooks e intervenções (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:21`).

**Intervenções e HITL**
O que faz: portões de aprovação humana ou política Cedar antes de executar ferramentas.
Onde: `harness-rs/strands-harness/src/interventions.rs:1-193`.
Como funciona: presets `"ask"` (HITL direto), `"smart"` (classificador LLM de risco), caminho `.cedar` (política Cedar) ou string de linguagem natural (prompt pro classificador). Dois handlers não podem ter o mesmo nome (`harness-rs/strands-harness/src/interventions.rs:160`).

**Memória baseada em arquivos**
O que faz: persistência de fatos extraídos em markdown, buscados antes de cada turno do usuário.
Onde: `harness-rs/strands-harness/src/memory.rs:1-103`.
Como funciona: `FileMemoryStore` escreve em `./.agent/memory` (`harness-rs/strands-harness/src/defaults.rs:37`). Extração roda em background via `ModelExtractor`. Subagentes recebem view read-only (`harness-rs/strands-harness/src/memory.rs:100`).

**Sessões e persistência**
O que faz: snapshots da conversa em arquivo.
Onde: `harness-rs/strands-harness/src/agent.rs:50-92` (`SessionOption`), `harness-rs/strands-harness/src/defaults.rs:31`.
Como funciona: IDs sanitizados para `[a-z0-9_-]` (`harness-rs/strands-harness/src/agent.rs:438-450`), arquivos em `./.agent/sessions` com layout compatível entre SDKs Python, TS e Rust (`strands-rs/strands/src/lib.rs:114-126`).

**Telemetria OpenTelemetry**
O que faz: exportação de spans e métricas.
Onde: `harness-rs/strands-harness/src/telemetry.rs:1-143`.
Como funciona: ativada apenas se `OTEL_TRACES_EXPORTER` estiver setado (`otlp` ou `console`). Instala subscriber global uma vez por processo se nenhum existir; se já existir, avisa e não sobrescreve (`harness-rs/strands-harness/src/telemetry.rs:62`).

**Detecção de Shell (PowerShell vs sh)**
O que faz: descobre qual shell o sandbox usa.
Onde: `harness-rs/strands-harness/src/sandbox.rs:1-71`.
Como funciona: executa `echo "${PSEdition}"` com timeout de 30s. Se sair "Desktop" ou "Core", é PowerShell; senão, sh. Resultado cacheado por instância de sandbox via `Weak` pointer (`harness-rs/strands-harness/src/sandbox.rs:22-44`).

## 5. Modelo de extensão / integrações / APIs expostas

Traits centrais do SDK (`strands-rs/strands/src/lib.rs:76-108`):
- `Model`: provedores de LLM (Bedrock, Anthropic, OpenAI, Mantle)
- `Tool` / `FunctionTool`: ferramentas customizadas
- `Sandbox`: execução isolada de comandos e acesso a arquivos
- `Storage`: backend de persistência (`InMemoryStorage`, `LocalFileStorage`)
- `MemoryStore`: backends de memória de longo prazo
- `Plugin`: injeção de contexto antes de turnos
- `InterventionHandler`: portões de aprovação
- `Middleware`: interceptação de chamadas de modelo e execução de ferramentas
- `ConversationManager`: estratégias de redução de janela de contexto

MCP: clientes via stdio, streamable HTTP e SSE (`strands-rs/strands/src/lib.rs:66`).
Cedar/Dogwood: autorização por política formal (`strands-rs/strands/src/lib.rs:68-69`).
Compatibilidade wire: JSON idêntico entre SDKs Python, TS e Rust; blocos desconhecidos viram `UnknownBlock` (`strands-rs/strands/src/lib.rs:114-126`).

## 6. Estado, persistência, memória

Estado conversacional: gerenciado por `ConversationManager` com estratégias `SlidingWindow` e `Summarizing` (`strands-rs/strands/src/lib.rs:90-91`).
Sessões: `SessionManager` salva snapshots em `./.agent/sessions/<id>` (`harness-rs/strands-harness/src/defaults.rs:31`). Layout compartilhado entre linguagens.
Memória longo prazo: `FileMemoryStore` em `./.agent/memory`, extração assíncrona via modelo auxiliar, injeção antes de cada turno do usuário (`harness-rs/strands-harness/src/memory.rs:1-8`).
State store: `StateStore` para estado JSON compartilhado com ferramentas e provedores (`strands-rs/strands/src/lib.rs:103`).

## 7. Segurança

- `unsafe_code = "forbid"` no workspace inteiro (`Cargo.toml:96`).
- Cedar Policy 4.14.0 para autorização determinística de chamadas de ferramentas (`Cargo.toml:75`, `harness-rs/strands-harness/src/interventions.rs:133-141`).
- Dogwood para políticas temporais sobre chamadas anteriores (`strands-rs/strands/src/lib.rs:69`).
- Sandbox: trait `Sandbox` isola execução de comandos e sistema de arquivos; erros tipados para permissão, path não encontrado, timeout e abort (`strands-rs/strands/src/error.rs:61-75`).
- Monty VM: bytecode sem operações de host (sem fs, rede, env, processo); limites de memória e tempo impostos pela VM (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:8-11`). Worker subprocesso previne crash do host (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:15-18`).
- Intervenções herdadas por subagentes: delegados não burlam políticas do pai (`harness-rs/strands-harness/src/agent.rs:308-309`).
- Cancelamento cooperativo via `CancelHandle`/`CancelSignal` (`strands-rs/strands/src/lib.rs:104`).
- `cargo-deny` configurado: yanked crates negados, licenças permitidas explicitadas, advisories ignorados documentados com justificativa (`deny.toml:1-61`).

## 8. Build, testes, CI

- Workspace Cargo com resolver 3, edition 2024 (`Cargo.toml:1-2`).
- Versões stampadas via script Python no release (`.github/scripts/stamp-rust-versions.py`, citado em `Cargo.toml:6-7`).
- Testes unitários inline (`#[cfg(test)] mod tests`) em quase todos os módulos lidos (ex: `interventions.rs:197-325` [NÃO-VERIFICADO], `harness-rs/strands-harness/src/sandbox.rs:73-158`, `telemetry.rs:146-287` [NÃO-VERIFICADO]).
- Testes de conformidade cruzada: specs do harness-ts verificadas byte a byte contra fixtures JSON e reescritas em Rust (`harness-rs/docs/PARITY.md:1-33`).
- Testes UI de macro via `trybuild` (`Cargo.toml:93`).
- Doctests compilam o README (`strands-rs/strands/src/lib.rs:155-157`).
- Clippy rigoroso: `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `dbg_macro` todos deny fora de testes (`Cargo.toml:101-108`, relaxado em `clippy.toml:1-4`).
- CI GitHub Actions (pasta `.github` com 97 arquivos).

## 9. Pontos de atenção e riscos

- **Licença**: Apache-2.0. Permissiva, permite uso comercial e modificação. Não é AGPL, então copiar código é legalmente permitido, mas a complexidade e acoplamento tornam isso impraticável.
- **Developer Preview**: o SDK Rust é 0.x; API pode quebrar a qualquer minor release (`strands-rs/strands/src/lib.rs:7`). MSRV sobe apenas em minors (`strands-rs/strands/src/lib.rs:131-132`).
- **Dependências pesadas**: AWS SDK, Cedar, Monty, OpenTelemetry. Adotar trechos exige puxar essa árvore.
- **Monty worker**: requer binário externo `monty-runtime` 1.5.0 exato. Sem ele, cai para in-process sem isolamento de crash e sem teto de memória total (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:21`).
- **Configuração portátil incompleta**: module references (carregar tools/plugins de arquivos TS/Python) parseiam mas falham em runtime no Rust (`harness-rs/docs/DIVERGENCES.md:11`).
- **Estado global**: telemetria instala subscriber global uma vez; conflito se o host já tiver tracing configurado (`harness-rs/strands-harness/src/telemetry.rs:7-13`).
- **Divergências intencionais**: listadas em `harness-rs/docs/DIVERGENCES.md:1-42` (ex: tratamento de `$` no edit, fallback de modelo, nomes renomeados para evitar clash com prelude).

## 10. Escopo da leitura

**Lido integralmente:**
- `README.md`
- `Cargo.toml` (raiz), `package.json`, `pyproject.toml`, `rust-toolchain.toml`, `clippy.toml`, `deny.toml`
- `strands-rs/strands/src/lib.rs`, `strands-rs/strands/src/error.rs`
- `strands-rs/strands-macros/src/lib.rs`
- `harness-rs/strands-harness/src/lib.rs`, `agent.rs`, `factory.rs`, `config.rs`, `defaults.rs`, `interventions.rs`, `sandbox.rs`, `memory.rs`, `telemetry.rs`
- `harness-rs/strands-harness/src/tools/mod.rs`, `tools/programmatic_tool_caller.rs`, `tools/programmatic_tool_caller/worker.rs`
- `harness-rs/strands-harness/src/plugins/mod.rs`
- `harness-rs/docs/PARITY.md`, `harness-rs/docs/DIVERGENCES.md`

**Ficou de fora:**
- Implementações dos providers de modelo (Bedrock, Anthropic, OpenAI) dentro de `strands-rs/strands/src/models/`
- Implementação do laço do agente (`strands-rs/strands/src/agent/`)
- Hooks, middleware, context manager, conversation manager, session manager, storage, plugins do SDK base
- Código TypeScript (`strands-ts/`, `harness-ts/`) e Python (`strands-py/`, `harness-py/`)
- CLI (`strands-cli/`), MCP server (`strands-mcp/`), site (`site/`)
- Workflows GitHub Actions (`.github/`)

## 11. Para o zylos-next (F34): o que construir, como (em Rust) e por quê; o que o zylos já tem na área; veredito final

**O que a rodada esperava:** Referência de API Rust do `strands-rs` para comparar no item 34.2 (rastro→teste de regressão) e avaliar adoção de padrões de agent loop, tools e interventions.

**O que o código confirma:** O `strands-rs` é um SDK de agentes completo e robusto, com macros procedurais para tools, laço async, interventions (HITL/Cedar), memória, sessões e telemetria. Não é um demo trivial.

**O que o zylos já tem:**
- Laço do agente (pensar → usar ferramenta → observar → repetir): `crates/zylos-agente` cobre o core do `strands::Agent`.
- Ferramentas e registro: `crates/zylos-ferramentas` implementa o contrato `Ferramenta` (crates/zylos-ferramentas/src/lib.rs:275), perfil, efeito e validação JSON via `Registro` (crates/zylos-ferramentas/src/lib.rs:306), equivalente aos conceitos de tool e registry. [corrigido 02/12]
- Aprovação HITL: `crates/zylos-approval` cobre os intervention handlers ("ask").
- Memória: `crates/zylos-memory-system` (ContextGraph em crates/zylos-memory-system/src/context_graph.rs:22, grafo SQLite WAL + petgraph) e `crates/zylos-memory-sync` (MemoryStore em crates/zylos-memory-sync/src/lib.rs:212) vão além do armazenamento em arquivo simples do Strands. [corrigido 02/12]
- Sessão longa: `crates/zylos-task-durability` (leases SQL) e `crates/zylos-channels` cobrem persistência.
- Segurança/Auditoria: `crates/zylos-agent-shield`, `crates/zylos-audit-log`, `crates/zylos-evidence-ledger` e `crates/zylos-proof` fornecem rastreabilidade determinística que o Strands delega ao Cedar/OpenTelemetry.
- Multiagente: `crates/zylos-swarm-orchestrator`, `crates/zylos-bot-system`, `crates/zylos-a2m` cobrem o `subagent` tool e vão para orquestração de swarm.
- Sandbox: `crates/zylos-sandbox` (WASM wasmtime + Docker) e `crates/zylos-docker` substituem o `Sandbox` trait do Strands.
- Telemetria/Rastros: `crates/zylos-analytics` e `crates/zylos-cerebelo` (shadow-git, audit chain SHA-256).
- Busca por termos específicos do zylos na evidência (`AgentLoop`, `ToolExecutor`, `ModelProvider`, `InterventionHook`, `SandboxPolicy`, `TelemetrySpan`, `ProgrammaticToolCaller`, `HarnessFactory`, `CedarAuthorization`) retornou SEM OCORRÊNCIAS no mapa zylos, confirmando que a nomenclatura e arquitetura são próprias, embora os conceitos se sobreponham. O zylos usa `MemoryStore` (`apps/zylos-gateway/src/main.rs:20,145`) e `ComputerSessionManager` (`apps/zylos-gateway/src/computer_view_api.rs:33-39`), mas com contratos diferentes.

**O que construir / adotar como ideia:**
1. **Macros procedurais para ferramentas (`#[tool]`)**: O zylos poderia implementar uma macro similar ao `strands-macros` (`strands-rs/strands-macros/src/lib.rs:15-86`) que derive automaticamente o schema JSON e o wrapper `Ferramenta` a partir de uma função async com doc comments. Isso reduziria boilerplate no `crates/zylos-ferramentas`. Como: criar `crates/zylos-ferramentas-macros` usando `syn` 3 e `schemars` 1. Por quê: ergonomia e prevenção de drift entre schema e implementação.
2. **Classificador LLM de risco para aprovação ("smart")**: O preset `"smart"` do Strands (`harness-rs/strands-harness/src/interventions.rs:118-123`) usa um LLM barato para classificar risco antes de pedir aprovação humana. O `crates/zylos-approval` poderia ganhar um modo "smart" similar, usando o `crates/zylos-model-config` para rotear para um modelo barato. Como: adicionar `SmartApproval` que chama modelo auxiliar e cruza com políticas do `crates/zylos-router`. Por quê: reduz fadiga de aprovação humana.
3. **Programmatic Tool Caller (orquestração via código)**: A ideia de expor ferramentas como funções async num sandbox de script (Monty no Strands) para o modelo encadear chamadas num único turno (`harness-rs/strands-harness/src/tools/programmatic_tool_caller.rs:67-83`). O zylos poderia fazer isso expondo skills via WASI no `crates/zylos-sandbox` (wasmtime), permitindo ao modelo gerar scripts WASM que chamam skills. Como: nova skill built-in no `crates/zylos-skills` que recebe código WASM/WAT, roda no wasmtime com limites de memória/tempo e injeta as skills permitidas como imports. Por quê: reduz turnos e custo de token em tarefas compostas.
4. **Paridade de sessão cross-SDK**: O Strands garante que o JSON serializado é idêntico entre Python, TS e Rust (`strands-rs/strands/src/lib.rs:114-126`). Se o zylos precisar interoperar com outros harnesses, adotar um schema de snapshot estável versionado (`SNAPSHOT_SCHEMA_VERSION` em `strands-rs/strands/src/lib.rs:294`) no `crates/zylos-task-durability` seria útil.

**Veredito final por item F34:**

- **34.2 (rastro→teste de regressão)**: SÓ IDEIA. O padrão de conformidade cruzada do Strands (`harness-rs/docs/PARITY.md:1-33`) inspira o `crates/zylos-cerebelo` (test-ratchet), mas a implementação do zylos via shadow-git e witness anti-regressão (`crates/zylos-learn`) já é mais determinística que o laço de LLM do Strands.
- **34.3 (coordenação multiagente)**: JÁ COBERTO. `crates/zylos-swarm-orchestrator` e `crates/zylos-a2m` superam o `subagent` tool básico do Strands.
- **34.4 (portão diferencial)**: SÓ IDEIA. As interventions do Strands (Cedar/HITL/smart) inspiram camadas de filtro, mas o zylos já tem `crates/zylos-approval` e `crates/zylos-router` com coleira.
- **34.9 (pacote de método)**: SÓ IDEIA. A macro `#[tool]` do Strands é referência direta para empacotar métodos como skills com schema automático.
- **34.10 (resiliência de turno)**: JÁ COBERTO. `crates/zylos-task-durability` com leases e heartbeat supera o retry strategy do Strands.
- **34.18 (laço de melhoria do harness)**: SÓ IDEIA. O `programmatic_tool_caller` mostra como o modelo pode reescrever sua própria orquestração de ferramentas.
- **34.20 (memória em três camadas)**: JÁ COBERTO. `crates/zylos-memory-system` (ContextGraph 4 escopos) é mais rico que o `FileMemoryStore` plano do Strands.
- **34.22 (forte planeja/barato executa)**: SÓ IDEIA. O uso de `aux_model` para extração de memória e classificação de risco (`harness-rs/strands-harness/src/memory.rs:80-84`) confirma o padrão que o zylos deve aplicar via `crates/zylos-model-config`.

**Veredito geral em uma linha:** SÓ IDEIA, porque o zylos já possui a infraestrutura arquitetural equivalente ou superior em Rust nativo (laço, tools, approval, memory, sandbox, swarm), mas deve portar os padrões ergonômicos de macros `#[tool]`, classificação de risco "smart" e orquestração via código sandboxed (WASM em vez de Monty) para reduzir atrito de desenvolvimento e turnos de modelo.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 91 |
| Corretas de primeira | 88 |
| Caminho completado (sufixo único no clone) | 1 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 2 |
| Problemas restantes após o conserto | 2 |
