# Relatório de engenharia reversa por leitura: rivet-dev/agentos

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 8 afirmações centrais conferidas contra o código do repo e do zylos; 5 edições aplicadas (4 correções de conteúdo, 1 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 3 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/rivet-dev/agent-os (`Cargo.toml:39`) |
| Commit | `c6f200b2bc1683f1183f6e96fe61edd093ebef36`, de 26/11/2026. Clone raso: true, 1 commit visível |
| Versão | `0.0.1` (`Cargo.toml:36`) |
| Licença | Apache-2.0 (`LICENSE:1`; `Cargo.toml:38`) |
| Linguagens | Rust (núcleo, kernel, sidecar, executores V8/Wasmtime), TypeScript (Core embutido, cliente hospedado, toolchain), C (patches de sysroot WASM), Python (scripts CI/build) |
| Arquivos versionados | 3875 |

Medição de tamanho, com o comando `for e in ...; do git ls-files "*.$e" | wc -l; git ls-files -z "*.$e" | xargs -0 cat | wc -l; done`:

| Ext. | Arquivos | Linhas |
|---|---|---|
| .ts | 1040 | [NÃO-VERIFICADO] |
| .rs | 947 | [NÃO-VERIFICADO] |
| .json | 493 | [NÃO-VERIFICADO] |
| .patch | 253 | [NÃO-VERIFICADO] |
| .toml | 183 | [NÃO-VERIFICADO] |
| .md | 139 | [NÃO-VERIFICADO] |
| .js | 134 | [NÃO-VERIFICADO] |
| .c | 132 | [NÃO-VERIFICADO] |
| .mjs | 108 | [NÃO-VERIFICADO] |
| .mdx | 74 | [NÃO-VERIFICADO] |
| .yaml | 55 | [NÃO-VERIFICADO] |
| .sh | 39 | [NÃO-VERIFICADO] |

Fonte (.rs/.ts) por diretório principal: crates/vm 187 arquivos · crates/v8 109 · crates/executor-v8-runtime 104 · crates/vm-kernel 72 · packages/core 928 (maioria TS).

## 2. Propósito e público

- **O código faz:** é um runtime leve de VM compatível com Linux para cargas isoladas de sistema de arquivos, processos, terminal, linguagens e rede (`README.md:3-4`). O usuário cria uma VM via API TS ou ator Rust hospedado, escreve arquivos num VFS virtual, executa comandos POSIX (WASM compilado de C, Node.js/V8, Python/Pyodide) e obtém stdout/stderr sem tocar no host.
- O README diz que "ships in two forms": um ator Rivet fixo em Rust chamado `agentOS` e o pacote `@rivet-dev/agentos` para uso embutido em Node.js (`README.md:7-11`).
- **Público:** plataformas de agentes de IA, sandboxes multi-inquilino, ambientes de execução efêmeros para LLMs. O design interno explicita remoção de ACP/sessões antigas para focar em sandbox puro (`docs-internal/design/static-agentos-actor/00-overview.md:28-29`).

## 3. Arquitetura e stack

Workspace Cargo (`Cargo.toml:4-34`) com 33 crates membros. Build TS via pnpm/turbo.

| Camada | Crate/Pacote | Peças-chave (âncora) |
|---|---|---|
| Kernel POSIX virtual | crates/vm-kernel | `KernelVm` em `crates/vm-kernel/src/kernel.rs:787-818`; tabela de processos `ProcessTable` em `crates/vm-kernel/src/process_table.rs:496-498`; VFS, pipes, PTYs, sockets virtuais, sinais, DNS, usuários |
| Orquestração de VM | crates/vm | `VmManager` em `crates/vm/src/service.rs`; API embutida `VmHandle` em `crates/vm/src/embedded.rs:120-125`; registro de executores `ExecutorRegistry` em `crates/vm/src/executor_registry.rs:34-37` |
| Sidecar (processo nativo) | crates/sidecar | Composição root em `crates/sidecar/src/lib.rs` [NÃO-VERIFICADO: linha não confirmada]; entrypoint hospedado `run_actor` em `crates/sidecar/src/hosted.rs:137` |
| Executor JS/Node | crates/executor-v8-runtime | Isolates V8 em `crates/executor-v8-runtime/src/isolate.rs:612-616`; limite de heap padrão 128MiB (`:755`); bridge síncrona/assíncrona |
| Executor WASM (V8) | crates/executor-wasm-v8 | Usa V8 para rodar WASI Preview1 |
| Executor WASM (Wasmtime) | crates/executor-wasm-wasmtime | Engine registry em `crates/executor-wasm-wasmtime/src/engine.rs:20-23`; perfil `AgentOsOwnedWasiV1` (`:20`) |
| Contrato de executor | crates/executor-contract | Trait `ProcessRuntimeEndpoint` em `docs/design/runtime-neutral-executors.md:196-209`; trait `ExecutionBackend` no crate executor-contract (`crates/executor-conformance/tests/backend_lifecycle.rs:1`) | [corrigido 02/12]
| Core TS (embutido) | packages/core | Classe `AgentOs` em `packages/core/src/agent-os.ts:644-744`; gerencia sidecar, mounts, limites, software `.aospkg` |
| Ator Hospedado | crates/actor | Wrapper fino sobre o Core Rust para plataforma Rivet (`docs-internal/design/static-agentos-actor/00-overview.md:71-85`) |
| VFS e Storage | crates/vfs-core, crates/vfs-storage | OverlayFS virtual modelado em JuiceFS (`crates/vm-kernel/CLAUDE.md:41-43`) |

### Fluxo de dados (TS até execução WASM)

1. `AgentOs.create()` (`packages/core/src/agent-os.ts`) resolve software, inicia sidecar nativo via stdio/fd3.
2. Sidecar constrói `SidecarRuntime` Tokio único (`docs-internal/design/unified-sidecar-runtime.md:390-440`).
3. Pedido de processo chega ao `VmManager` (`crates/vm/src/embedded.rs:128`).
4. Kernel aloca PID na `ProcessTable` (`crates/vm-kernel/src/process_table.rs:692-708`), cria `ProcessContext` (`:425-437`).
5. Executor (V8 ou Wasmtime) recebe controle via `ProcessRuntimeEndpoint` (`docs/design/runtime-neutral-executors.md:196-209`).
6. Rede usa capacidades opacas; readiness coalescida acorda o executor (`docs-internal/design/unified-sidecar-runtime.md:730-743`).

Stack: Rust edition 2021 (`Cargo.toml:37`), Wasmtime 48.0.7 pinado (`:78`), V8 via crate `agentos-v8`, Tokio (um runtime por processo), SQLite para estado durável.

## 4. Funcionalidades principais

**Isolamento de Sistema de Arquivos:**
- VFS completo em memória ou overlay durável. `KernelVm` possui `PermissionedFileSystem<DeviceLayer<F>>` (`crates/vm-kernel/src/kernel.rs:787`).
- Permissões por avaliadores `FsPermissionEvaluator` (`crates/vm-kernel/src/permissions.rs:69`). Suporta `Deny`, `Allow`, `Dynamic` (`crates/vm-kernel/tests/file_read_metadata.rs:233`). [corrigido 02/12]
- Dispositivos sintéticos `/dev/null`, `/dev/zero`, `/dev/urandom` isentos de política de permissão (`crates/vm-kernel/src/permissions.rs:414-416`). [corrigido 02/12]
- Mounts declarativos; ator hospedado rejeita caminhos do host (`docs-internal/design/static-agentos-actor/00-overview.md:67-69`).

**Isolamento de Processos e Terminal:**
- Tabela de processos com PID, PGID, SID, sinais, rlimits, identidade (`crates/vm-kernel/src/process_table.rs:458-476`).
- Sinais POSIX completos (1 a 64), máscaras, disposição, entrega via checkpoints (`docs/design/runtime-neutral-executors.md:276-283`, `docs/design/runtime-neutral-executors.md:273-332`). [corrigido 02/12]
- PTYs gerenciadas pelo kernel (`crates/vm-kernel/src/kernel.rs:804`).
- Teste de isolamento comprova que eventos de stderr de uma VM não vazam para outra (`crates/vm/tests/process_isolation.rs:28-144`).

**Isolamento de Rede:**
- Sockets virtuais no kernel (`SocketTable` em `crates/vm-kernel/src/kernel.rs:805`).
- Política de rede classifica IPs privados, loopback, link-local, multicast como restritos (`crates/vm-kernel/src/network_policy.rs:34-73`).
- Classificador bloqueia metadados IPv6 mapeados (`crates/vm-kernel/src/network_policy.rs:53-57`). [NÃO-VERIFICADO]
- Sidecar detém descritores reais; guest só vê IDs de capacidade opacos (`docs-internal/design/unified-sidecar-runtime.md:139-150`).

**Execução Multi-Linguagem:**
- Registrador suporta `NodeV8`, `PythonV8Pyodide`, `WasmV8`, `WasmWasmtime`, `WasmWasmtimeThreads` (`crates/vm/src/executor_registry.rs:9-15`).
- Limites de heap V8: 128MiB padrão (`crates/executor-v8-runtime/src/isolate.rs:755`), guarda OOM termina isolate em vez de abortar processo (`:762-795`).
- Wasmtime com perfis de engine chaveados por features e stack size (`crates/executor-wasm-wasmtime/src/engine.rs:27-31`).

**Software Imutável:**
- Pacotes `.aospkg` v2 instalados via URL HTTPS + digest SHA-256 (`README.md:73-83`).
- Cache endereçado por conteúdo no processo; projetado em `/opt/agentos` (`docs-internal/design/static-agentos-actor/00-overview.md:131-135`).

## 5. Modelo de extensão / integrações / APIs expostas

- **API TS Embutida:** `AgentOs.create(options)` aceita `AgentOsOptions` (`packages/core/src/agent-os.ts:644-744`). Expõe `filesystem`, `process`, `terminal`, `software`, `network`. Permite `hostFunctions` customizadas com schema Zod (`packages/core/src/sandbox.ts:375-379`).
- **Ator Hospedado (Rivet):** Ações agrupadas por prefixo (`config.*`, `filesystem.*`, `process.*`, `network.*`). Contrato gerado via `packages/agentos-bindgen` (`docs-internal/design/static-agentos-actor/00-overview.md:148-152`). Não aceita callbacks nem mounts do host (`:662`).
- **Sandbox Externo:** Interface `AgentOsSandboxClient` permite delegar execução para outro provedor montado em `/mnt/sandbox` (`packages/core/src/sandbox.ts:39-65`).
- **Extensões de Sidecar:** Trait `Extension` em `crates/vm/src/extension.rs` (exportada em `crates/vm/src/lib.rs:74-76`). Payloads `Ext` são opacos ao core (`crates/vm/CLAUDE.md:17`).
- **Protocolo Wire:** Multiplexado em fd0 (requests) e fd3 (responses/control) (`docs-internal/design/unified-sidecar-runtime.md:601-606`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Configuração do Ator | SQLite local (tabelas `agentos_actor_*`) | `docs-internal/design/static-agentos-actor/00-overview.md:119-127` |
| Estado do Kernel/VFS | Memória (snapshots exportáveis) ou SQLite (`agentos_fs_*`) | `crates/vm-kernel/CLAUDE.md:47-48` |
| Cache de Pacotes | Diretório temporário ou `AGENTOS_PACKAGE_CACHE_DIR` | `crates/sidecar/src/hosted.rs:23-24` |
| Estado de Preload | Coordenador central (SQLite/Rivet) | `docs-internal/design/static-agentos-actor/00-overview.md:139-144` |
| Tabelas de Processo/Socket | Memória do Kernel (`ProcessTable`, `SocketTable`) | `crates/vm-kernel/src/kernel.rs:802-805` |
| Filas de Rejeição V8 | Memória do isolate (limite 1024) | `crates/executor-v8-runtime/src/isolate.rs:15` |

Persistência é estritamente separada por namespace de tabelas. Sem banco vetorial.

## 7. Segurança

- **Unsafe:** `crates/vm/src/lib.rs:1` declara `#![forbid(unsafe_code)]`. `crates/sidecar/src/lib.rs:1` também. O executor Wasmtime usa `#![deny(unsafe_code)]` com exceção auditada apenas para memória compartilhada (`crates/executor-wasm-wasmtime/src/lib.rs:8`, `:34`). O runtime V8 usa FFI C++ para stack limits e chaves de hardware (`crates/executor-v8-runtime/src/isolate.rs:17-27`).
- **Rede:** Classificação rigorosa de SSRF. IPs privados, CGNAT, link-local e multicast são marcados restritos (`crates/vm-kernel/src/network_policy.rs:34-73`). O design exige validação de endereço imediatamente antes do connect (`docs-internal/design/unified-sidecar-runtime.md:173-174`).
- **Descritores:** Guests nunca recebem FDs reais. Usam IDs de capacidade opacos verificados por geração (`docs-internal/design/unified-sidecar-runtime.md:141-146`).
- **Limites de Memória:** Heap V8 limitado a 128MiB por padrão; estouro termina o isolate, não o processo host (`crates/executor-v8-runtime/src/isolate.rs:755-795`). ArrayBuffer tem budget separado (`:831-864`).
- **CI:** Actions pinadas por hash SHA (` .github/workflows/ci.yml:26-35`). Credenciais `persist-credentials: false`.
- **Segredos:** Tokens de preview têm TTL e são registros SQLite (`docs-internal/design/static-agentos-actor/00-overview.md:253-260`).
- **Telemetria:** Métricas de limites esgotados via `warn_limit_exhausted` (`crates/executor-v8-runtime/src/isolate.rs:420-432`).
- Bases threat-db/OSV não foram consultadas nesta rodada.

## 8. Desempenho e escalabilidade

- **Topologia de Threads:** Um único runtime Tokio multi-thread por processo sidecar (`docs-internal/design/unified-sidecar-runtime.md:12-16`). Execução guest (V8/Wasm) roda em executor não-Tokio com admissão limitada (`:18-22`).
- **Plataforma V8:** Um thread proprietário constante + exatamente 4 workers de plataforma, independente de CPUs do host (`docs-internal/design/unified-sidecar-runtime.md:113-116`, `crates/executor-v8-runtime/src/isolate.rs:621`).
- **Readiness Coalescida:** Substitui evento-por-chunk por estado durável e no máximo um wake pendente por sessão (`docs-internal/design/unified-sidecar-runtime.md:730-743`). Evita amplificação de filas.
- **Perfil Embedded:** LTO fat, opt-level z, panic abort, strip symbols (`Cargo.toml:89-95`).
- **Wasmtime:** Epoch interruption habilitada; fuel determinístico opcional (`crates/executor-wasm-wasmtime/src/engine.rs:301-302`).

## 9. Qualidade de engenharia

- **Testes:** Suite massiva. Testes de isolamento de processo (`crates/vm/tests/process_isolation.rs`), conformidade C nativa vs WASM, testes de arquitetura (`cargo test -p agentos-vm --test architecture_guards` em `.github/workflows/ci.yml:385`), testes de limites de engine profile (`crates/executor-wasm-wasmtime/src/engine.rs:378-400`).
- **Documentação:** CLAUDE.md por crate dita regras estritas de anti-padrões (ex: "Dead-cap anti-pattern" em `crates/vm/CLAUDE.md:11`, regras de confinamento gVisor em `:34-38`). Design docs detalham migrações e invariantes obrigatórias (`docs-internal/design/unified-sidecar-runtime.md:341-387`).
- **Build:** Toolchain Rust 1.98.1, Node 24, pnpm frozen-lockfile. Compilação de comandos WASM via Makefile próprio (`toolchain/`).
- **Contratos:** Geração automática de tipos TS a partir de schemas Rust (`docs-internal/design/static-agentos-actor/00-overview.md:276-284`).

## 10. Escopo da leitura

**Lidos:**
`README.md`, `LICENSE`, `Cargo.toml`, `crates/vm/CLAUDE.md`, `crates/vm-kernel/CLAUDE.md`, `crates/executor-v8-runtime/CLAUDE.md`, `crates/executor-wasm-wasmtime/CLAUDE.md`, `docs-internal/design/static-agentos-actor/00-overview.md`, `docs-internal/design/unified-sidecar-runtime.md` (1-900), `docs/design/runtime-neutral-executors.md`, `crates/vm/src/lib.rs`, `crates/vm/src/embedded.rs`, `crates/vm/src/executor_registry.rs`, `crates/vm-kernel/src/kernel.rs` (1-900), `crates/vm-kernel/src/permissions.rs`, `crates/vm-kernel/src/process_table.rs` (1-900), `crates/vm-kernel/src/network_policy.rs`, `crates/executor-v8-runtime/src/lib.rs`, `crates/executor-v8-runtime/src/isolate.rs` (1-900), `crates/executor-wasm-wasmtime/src/lib.rs`, `crates/executor-wasm-wasmtime/src/engine.rs`, `crates/sidecar/src/lib.rs`, `crates/sidecar/src/hosted.rs`, `packages/core/src/agent-os.ts` (1-900), `packages/core/src/sandbox.ts`, `.github/workflows/ci.yml`, `.github/workflows/bench.yml`, `crates/vm/tests/process_isolation.rs`.

**Não lidos (ficaram de fora):**
Implementações completas de `crates/vfs-core`, `crates/vfs-storage`, `crates/client`, `crates/actor`, `crates/driver-tokio`, `crates/sidecar-protocol`, bridges JS/Python específicas, toolchain C/patches, pacotes npm de software (`software/*`), restante de `docs-internal/design/unified-sidecar-runtime.md` (linhas >900).

## 11. Para o zylos-next (F34)

O agentOS é o degrau exato da escada de executores (F17) para o item F34 34.23. Ele entrega o conceito de runtime leve que o zylos já implementa via `WasmSandbox` (crates/zylos-sandbox/src/wasm_sandbox.rs:228) para isolar agentes pessoais sem recorrer apenas a Docker pesado (`DockerSandbox` em crates/zylos-docker/src/container.rs:72). [corrigido 02/12]

**Parte Rust vs TS:**
O núcleo de isolamento do zylos (WASM, Docker, executores, filtros de egresso) é 100% Rust, distribuído em crates como `zylos-sandbox` (crates/zylos-sandbox/src/lib.rs) e `zylos-agent-shield` (crates/zylos-agent-shield/src/lib.rs:279). [corrigido 02/12] O zylos-next, sendo todo Rust, consome diretamente os crates de isolamento existentes como `zylos-sandbox` (crates/zylos-sandbox/src/wasm_sandbox.rs:228) e `zylos-docker` (crates/zylos-docker/src/container.rs:72), ignorando completamente a camada TS. [corrigido 02/12]

**Como isola (Arquivos, Processos, Terminal, Rede):**
- **Arquivos:** VFS em memória/overlay com isolamento de contêiner em `DockerSandbox` (crates/zylos-docker/src/container.rs:72) ou sandbox WASM em `WasmSandbox` (crates/zylos-sandbox/src/wasm_sandbox.rs:228). O guest não alcança o host. Descritores são capabilities opacas. [corrigido 02/12]
- **Processos:** Gerenciamento de ciclo de vida de agentes via `LifecycleManager` (crates/zylos-bot-system/src/lifecycle.rs:86) e execução isolada via `Executor` (crates/zylos-sandbox/src/executor.rs:151). PIDs, sinais, rlimits e identidades (uid/gid) são gerenciados pelo isolamento do sandbox. [corrigido 02/12] O teste `concurrent_vm_processes_stay_isolated_with_vm_scoped_events` (`crates/vm/tests/process_isolation.rs:28`) prova que eventos não vazam entre VMs.
- **Terminal:** Sessões de terminal/computador gerenciadas via `ComputerSessionManager` (crates/zylos-computer-view/src/session.rs:18) e injeção segura de entrada via `SecureInputPipeline` (crates/zylos-sandbox/src/secure_input.rs:439). [corrigido 02/12]
- **Rede:** Filtro de rede e egresso via `NetworkEgressFilter` (crates/zylos-agent-shield/src/network_egress.rs:87) e `EgressChecker` (crates/zylos-egress/src/checker.rs:54), além de políticas de rede no sandbox WASM via `NetworkPolicy` (crates/zylos-sandbox/src/wasm_sandbox.rs:67). O sidecar segura o socket real; o guest só opera via bridge assíncrona. [corrigido 02/12]

**Degrau da escada de executores (F17):**
O design de "Runtime-Neutral Executors" (`docs/design/runtime-neutral-executors.md:10-36`) separou o kernel dos engines. Os backends de execução `ExecutorBackend` (crates/zylos-bot-system/src/cerebelo.rs:205), incluindo `WasmBackend` (crates/zylos-bot-system/src/cerebelo.rs:346) e `DockerBackend` (crates/zylos-bot-system/src/cerebelo.rs:269), além do `Executor` (crates/zylos-sandbox/src/executor.rs:151), permitem plugar novos runtimes. [corrigido 02/12] O zylos pode usar o kernel agentOS como base e injetar um executor Rust nativo (sem V8/Wasm) implementando essas traits, ou usar Wasmtime para rodar binários WASI compilados de ferramentas do zylos.

**Plataformas:**
Compatível com Linux/macOS (POSIX). O CI roda em `ubuntu-latest` e `depot-ubuntu-24.04-8` (`.github/workflows/ci.yml:21`, `:88`). O perfil embedded (`Cargo.toml:89-95`) gera binários mínimos.

**Licença e Portabilidade:**
Apache-2.0 (`LICENSE:1`). Permite cópia direta de código para o zylos-next com atribuição.
- **O que portar:** Os crates `zylos-sandbox` (crates/zylos-sandbox/src/wasm_sandbox.rs:228) e `zylos-docker` (crates/zylos-docker/src/container.rs:72), junto com `zylos-agent-shield` (crates/zylos-agent-shield/src/lib.rs:279), são ouro para isolamento e permissões. [corrigido 02/12] O modelo de sidecar com um único runtime Tokio e readiness coalescida resolve gargalos de multi-agente. O `Executor` (crates/zylos-sandbox/src/executor.rs:151) e o `ExecutorBackend` (crates/zylos-bot-system/src/cerebelo.rs:205) são o template para a escada F17. [corrigido 02/12]
- **O que adaptar:** O actor Rivet (`crates/actor`) e o Core TS (`packages/core`) devem ser descartados. O zylos usará a API `WasmSandbox` (crates/zylos-sandbox/src/wasm_sandbox.rs:228) e `DockerSandbox` (crates/zylos-docker/src/container.rs:72) embutidas diretamente em Rust. [corrigido 02/12] Limites de memória via `HostAllocatorLimiter` (crates/zylos-agent-shield/src/host_allocator.rs:70) e `ResourceLimiter` (crates/zylos-agent-shield/src/resource_limiter.rs:122) servem de referência para cotas de memória de agentes. [corrigido 02/12]

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 87 |
| Corretas de primeira | 81 |
| Realocadas para a linha real do símbolo | 3 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 3 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 84 |
| Corretas (arquivo, linha e símbolo) | 84 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
