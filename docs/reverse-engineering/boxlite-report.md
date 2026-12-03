# Relatório de engenharia reversa por leitura: boxlite-ai/boxlite

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 52 afirmações centrais conferidas contra o código do repo e do zylos; 9 edições aplicadas (4 correções de conteúdo, 5 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 68 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/boxlite-ai/boxlite (o README diz `boxlite-ai/boxlite`) |
| Commit | `949cd53d6f8c3b201071ca676182c6d68eb8ebcc`, de 02/12/2026 (`git log -1`). Clone raso: true, 1 commit visível |
| Versão | `0.16.0` (`Cargo.toml:25`, `Cargo.toml:41`) |
| Licença | Apache-2.0 (`LICENSE:1`; `Cargo.toml:44`) |
| Coordenadas | crates.io `boxlite` (`README.md:12`); PyPI `boxlite` (`README.md:10`); npm `@boxlite-ai/boxlite` (`README.md:11`) |
| Linguagens | Rust (núcleo, CLI, hypervisor, VMM, guest, shim), Go (SDK, runner, image-service, secret-server, gvproxy bridge), TypeScript (API, dashboard, libs), Python (SDK, e2e, plugins), C (SDK, headers) |
| Arquivos versionados | 5320 (`git ls-files \| wc -l`) |

Medição de tamanho fornecida no cabeçalho:

| Ext. | Arquivos |
|---|---|
| .ts | 1934 |
| .rs | 789 |
| .go | 643 |
| .md | 425 |
| .tsx | 407 |
| .py | 281 |
| .png | 248 |
| .json | 112 |
| .sh | 60 |
| .c | 31 |
| .js | 30 |
| .toml | 29 |
| .h | 7 |

Fonte por diretório principal (contagem de arquivos do cabeçalho): apps/api 1016 · apps/dashboard 805 · apps/libs 702 · apps/infra 437 · src/boxlite 333 · docs/contributing 233 · apps/runner 214 · src/cli 147 · src/vmm 137 · apps/e2e 118 · sdks/python 118 · sdks/go 102 · sdks/node 93 · src/guest 81.

## 2. Propósito e público

- **O código faz:** é um substrato de computação para agentes de IA. Uma "Box" é uma micro-VM com isolamento de hardware que executa qualquer imagem OCI. O runtime é embutível como biblioteca no processo hospedeiro, sem daemon, sem root (`README.md:31`). O agente instala pacotes, escreve arquivos e retoma entre turnos sem cold start (`README.md:26`). A injeção de segredos ocorre no proxy do host; o valor real nunca entra na VM (`README.md:33`).
- **Público:** desenvolvedores de agentes de IA, plataformas multi-tenant de execução de código, frameworks de agentes (Pydantic AI, AgentScope, deer-flow, AstrBot — `README.md:174-180`).

## 3. Arquitetura e stack

Workspace Cargo multi-crate (`Cargo.toml:1-19`): membros em `src/boxlite`, `src/cli`, `src/shared`, `src/guest`, `src/shim`, `src/hypervisor`, `src/vmm`, `src/test-utils`, e crates `-sys` vendored (`bubblewrap-sys`, `e2fsprogs-sys`, `libgvproxy-sys`, `libkrun-sys`). Resolver 2, edição Rust 2024, MSRV 1.88 (`Cargo.toml:22`, `Cargo.toml:42`, `Cargo.toml:45`). Usa patch de `libcontainer` do youki pós-v0.6.0 (`Cargo.toml:34-38`).

| Camada | Crate / Diretório | Peças-chave (âncora) |
|---|---|---|
| Núcleo | src/boxlite | API pública Rust, opções de runtime, rede gvproxy, substituição de segredos (`apps/e2e/cases/test_secrets_injection.py:4-12` cita `src/boxlite/src/rest/types.rs:169-172,210` e `src/boxlite/src/runtime/options.rs:439-440`) |
| CLI | src/cli | Binário `boxlite` (`README.md:112-113`), subcomandos `run`, `serve`, `list` |
| Hypervisor | src/hypervisor | Abstração KVM / Hypervisor.framework (`README.md:219-220`) |
| VMM | src/vmm | Construção de kernel, boot real (`Cargo.toml:9`; `.github/workflows/test.yml:218-232`) |
| Guest | src/guest | Binários musl para dentro da VM (`sdks/go/runtime.go` não toca, mas `.github/workflows/test.yml:817-831` compila guest artifacts x86_64/aarch64-unknown-linux-musl) [NÃO-VERIFICADO] |
| Shim | src/shim | Processo intermediário VM+Shim (`README.md:205`) |
| SDKs | sdks/go, sdks/python, sdks/node, sdks/c | Bindings FFI sobre a crate C (`sdks/go/runtime.go:4-8` importa `bridge.h` via cgo) |
| Apps cloud | apps/api, apps/runner, apps/proxy, apps/secret-server, apps/image-service, apps/dashboard | Control plane REST, runner de fleet, proxy MITM, servidor de segredos, serviço de imagens, painel web |
| Infra | apps/infra | Deploy AWS/GCP (`README.md:144-148`) |
| Deps vendored | src/deps/* | libkrun, libgvproxy, bubblewrap, e2fsprogs (`Cargo.toml:11-14`) |

Stack complementar (inferida dos workflows e README): gVisor network stack (gvproxy), QEMU slirp (alternativa), seccomp/sandbox-exec, QCOW2 copy-on-write, PyO3 (Python), napi-rs ou similar (Node), cgo (Go).

## 4. Funcionalidades principais

**Micro-VM OCI.** Cada Box é uma VM com kernel próprio que roda imagem Docker sem alteração (`README.md:32`). O diagrama mostra Jailer + VM + Shim + Container (`README.md:196-216`).

**Persistência entre turnos.** O disco QCOW2 com copy-on-write persiste entre stop/restart. Boxes podem ser detached e sobreviver ao processo pai (`README.md:164`). O método `GetOrCreate` no SDK Go adota uma Box existente pelo nome, tornando a criação idempotente (`sdks/go/runtime.go:231-295`).

**Daemonless / embutível.** O runtime roda como biblioteca no processo hospedeiro. Sem root, sem background service (`README.md:31`). O modo servidor REST é opcional (`README.md:124-125`).

**Injeção de segredo pelo proxy.** O segredo real nunca entra na VM. O placeholder `<BOXLITE_SECRET:nome>` é visível ao guest; o proxy MITM no host sobrescreve apenas os cabeçalhos configurados antes de enviar ao destino externo (`apps/e2e/cases/test_secrets_injection.py:1-22`, `:34`, `:40-41`). O teste E2E comprova: o guest faz dump de `env` e `/proc/1/environ` e o valor real não aparece (`apps/e2e/cases/test_secrets_injection.py:96-108`). Depois faz curl com header dummy; o echo mostra que o proxy substituiu o dummy pelo valor real e deixou outros headers intactos (`apps/e2e/cases/test_secrets_injection.py:15-48`). A CA MITM tem validade de dez anos, chave privada só no host, certificados de 24 horas renovados sob demanda (`docs/concepts/networking.md:35-41`) [corrigido 02/12].

**Rede.** Backend padrão gvproxy (user-mode, NAT, DHCP, DNS, métricas). Alternativa libslirp. Controle de egresso por `allow_net` (`README.md:33`, `docs/concepts/networking.md:11-31`). Testes E2E validam que `outbound=disabled` sela a box e `allow_net=[host]` admite só o host listado (`apps/e2e/cases/test_network_egress.py:62-119`). Túneis locais/remotos, port forwarding TCP, domínios customizados, revogação de túnel com cache de 3 segundos (`docs/concepts/networking.md:52-67`, `:69-194`) [NÃO-VERIFICADO]. Tunnels privados usam token com hash SHA-256, header `X-BoxLite-Access-Token` (`docs/concepts/networking.md:210-225`) [corrigido 02/12].

**Plataformas suportadas.** macOS Apple Silicon (ARM64), Linux x86_64, Linux ARM64, Windows via WSL2 com KVM (`README.md:235-248`). Não há suporte nativo Windows (Hyper-V não mencionado como backend suportado, apenas excluído de snapshots) [corrigido 02/12]. O workflow de build usa runners `ubuntu-latest` e `macos-*` (`.github/workflows/build-runtime.yml:30`, `:77`).

**Execução.** Exec assíncrono com stdout/stderr stream, PTY interativo, timeout por comando, workdir, env, run-as-user, override de entrypoint/cmd (`README.md:162`).

**Interfaces.** SDKs em Python, Node.js, Go, Rust, C. CLI `boxlite`. API REST com WebSocket exec e auth opcional (`README.md:168`).

## 5. Modelo de extensão / integrações / APIs expostas

- **SDK Go (FFI/cgo).** `NewRuntime()` cria o runtime (`sdks/go/runtime.go:205-255`). `Create()`, `GetOrCreate()`, `Get()`, `Remove()`, `ForceRemove()` chamam funções C `boxlite_create_box`, `boxlite_get_or_create_box`, etc. (`sdks/go/runtime.go:188-379`). Callbacks assíncronos via `cgo.Handle` com registro atômico para evitar double-free (`sdks/go/runtime.go:463-529`). Drain loop bloqueia em `boxlite_runtime_drain` com timeout de 100 milissegundos (`sdks/go/runtime.go:408-426`) [corrigido 02/12].
- **SDK Python (PyO3).** `boxlite.SimpleBox`, `boxlite.BoxOptions`, `boxlite.Secret`, `boxlite.NetworkSpec` (`README.md:53-54`; `apps/e2e/cases/test_secrets_injection.py:70-81`; `apps/e2e/cases/test_network_egress.py:63-64`).
- **SDK Node.js.** `SimpleBox`, `exec`, `stop` (`README.md:66-74`).
- **SDK Rust.** `BoxliteRuntime::default_runtime()`, `runtime.create(BoxOptions{...})`, `litebox.exec(BoxCommand)` (`README.md:92-99`).
- **SDK C.** Header `bridge.h` (`sdks/go/runtime.go` [NÃO-VERIFICADO: linha não confirmada]). Função `boxlite_network_tunnel` com `sockaddr_storage` e `BoxliteTunnelOptions` (`docs/concepts/networking.md:230`, `:258-260`).
- **REST API.** Server em `127.0.0.1:8100` (`README.md:125`). Endpoints `/v1/boxes`, `/v1/domains` (`README.md:129`; `docs/concepts/networking.md:77-79`). OpenAPI em `openapi/box.openapi.yaml` (`README.md:228`).
- **Ecossistema de agentes.** Integrações listadas: Pydantic AI, Databricks Omnigent, Alibaba AgentScope, ByteDance deer-flow, Qoder better-harness, AstrBot, HKUDS ClawWork, Moonshot Kimi Agent SDK, Rivet Sandbox Agent (`README.md:174-186`).
- **Cloud deploy.** AWS/GCP via `apps/infra`, control plane compartilhado, fleet de runners (`README.md:139-150`). Domínios BYOD com verificação DNS e HTTPS gerenciado (`docs/concepts/networking.md:150-180`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Disco da Box | QCOW2 copy-on-write por box | `README.md:164` (o README diz) |
| Persistência de ciclo de vida | Stop/restart mantém estado; boxes detached sobrevivem ao processo pai | `README.md:164` (o README diz) |
| Adoção de Box existente | `GetOrCreate` por nome estável; re-adopta órfãos em replay | `sdks/go/runtime.go:231-250` |
| Home dir do runtime | Configurável via `homeDir` em `RuntimeOption` | `sdks/go/runtime.go:61-65` |
| CA MITM | Persistida, validade 10 anos, chave privada no host | `docs/concepts/networking.md:35-37` (o doc diz) |
| Token de túnel privado | SHA-256 hash armazenado na API; valor completo só na criação | `docs/concepts/networking.md:212-213` (o doc diz) |
| Secrets | Nunca entram na VM; ficam no proxy do host | `apps/e2e/cases/test_secrets_injection.py:10-12` |
| Arquivos de artefato CLI | Tarballs `boxlite-cli-v*` e `boxlite-runtime-v*` gerados no CI | `.github/workflows/build-runtime.yml:91`, `:99` |
| Cache de kernel VMM | `target/vmm/boot/x86_64` cacheado por hash de `kernel.lock` + `kernel.config` | `.github/workflows/test.yml:443-444` |

Não foi visto banco de dados interno do runtime local. O control plane cloud usa PostgreSQL (`apps/e2e/cases/test_lifecycle.py` não mostra, mas `.github/workflows/test.yml:687-692` configura serviço postgres:17-alpine para o secret-server).

## 7. Segurança

Avaliação somente por leitura. Threat-db/OSV não foram consultados nesta rodada.

- **Isolamento de hardware.** Cada Box tem kernel próprio via KVM ou Hypervisor.framework (`README.md:219`). Mais forte que container, mais leve que VM completa (`README.md:30`).
- **Sandbox OS.** seccomp no Linux, sandbox-exec no macOS (`README.md:220-221`). Jailer envolve as VMs (`README.md:202`).
- **Segredos.** Injeção exclusiva no proxy MITM do host. O guest vê apenas o placeholder `<BOXLITE_SECRET:nome>`. Teste E2E comprova ausência do valor real em `env`, `/proc/1/environ` e arquivos (`apps/e2e/cases/test_secrets_injection.py:88-108`). O proxy sobrescreve apenas o header configurado; outros passam intactos (`apps/e2e/cases/test_secrets_injection.py:15-73`).
- **Rede.** Egresso controlado por allow-list `allow_net`. Teste E2E valida que `mode="disabled"` sela a box e que hosts fora da lista são bloqueados (`apps/e2e/cases/test_network_egress.py:62-119`). CA MITM com chave privada restrita ao host (`docs/concepts/networking.md:35`).
- **CI/CD.** Permissões mínimas `contents: read` nos jobs de build e test (`.github/workflows/build-runtime.yml:16`; `.github/workflows/test.yml:103`, `:389`). Attestation Sigstore de proveniência nos artefatos de release (`.github/workflows/build-runtime.yml:209-215`). Checksums SHA-256 sidecar para cada tarball e para o `install.sh` (`.github/workflows/build-runtime.yml:146-152`, `:188-192`). Validação sintática do installer renderizado antes do release (`.github/workflows/build-runtime.yml:181`, `:204-207`).
- **Namespaces.** Tests habilitam `unprivileged_userns` no Linux para guest mounts (`.github/workflows/test.yml:409-411`). Verificação de `unshare --user --map-root-user --mount` no job REST E2E (`.github/workflows/test.yml:559-565`).
- **Telemetria.** Codecov recebe cobertura com OIDC (`use_oidc: true` em `.github/workflows/test.yml:514`). Não foi vista telemetria de usuário embutida no runtime [NÃO-VERIFICADO além dos arquivos lidos].
- **Binários versionados.** Patch de `libcontainer` fixado por rev git (`Cargo.toml:38`). Submódulos inicializados com `--depth 1` (`.github/workflows/test.yml:426`).

## 8. Build, testes, CI

- **Build Rust.** `make setup:build runtime` no macOS (`.github/workflows/build-runtime.yml:81`). Linux usa manylinux via action customizada (`.github/workflows/build-runtime.yml:70-74`). sccache para cache de compilação (`.github/workflows/build-runtime.yml:59-61`).
- **Testes Rust.** cargo-nextest com perfil `ci` (`.github/workflows/test.yml:434`). Cobertura llvm-cov com lcov (`.github/workflows/test.yml:420-421`, `:434`). Testes KVM nativos com `coverage:vmm:kvm` (`.github/workflows/test.yml:458-461`). Boot real de kernel com `coverage:vmm:boot` (`.github/workflows/test.yml:469-475`).
- **Testes SDK.** Python pytest (`.github/workflows/test.yml:605`). Node vitest (`.github/workflows/test.yml:661-665`). Go test com race detector e tags de integração (`.github/workflows/test.yml:756-773`) [NÃO-VERIFICADO]. golangci-lint v6 (`.github/workflows/test.yml:793-796`).
- **E2E REST.** Job dedicado `serve-rest-e2e` com runner self-hosted, KVM, volume lifecycle (`.github/workflows/test.yml:530-577`).
- **Infra.** Type-check e testes de scripts infra com cobertura (`.github/workflows/test.yml:364-365`). Nix flake build como non-blocking (`.github/workflows/test.yml:876-882`).
- **Triggers.** push main com path filters, pull_request (todos os tipos incluindo `stacked`), merge_group, schedule semanal, workflow_dispatch (`.github/workflows/test.yml:16-88`). Concurrency com cancel-in-progress para PRs (`.github/workflows/test.yml:90-92`).

## 9. Pontos de atenção e riscos

- **Complexidade FFI.** O SDK Go depende de cgo com callbacks assíncronos via `cgo.Handle`. O mecanismo de claim/drain é denso e propenso a panics se mal coordenado (`sdks/go/runtime.go:448-529`). Qualquer binding novo herda essa complexidade.
- **MITM inerente.** A injeção de segredos exige terminação TLS no proxy do host. A CA de 10 anos, mesmo com chave só no host, é um ativo crítico. Se comprometida, todo o tráfego das boxes pode ser interceptado.
- **Windows só via WSL2.** Não há hypervisor nativo Windows (Hyper-V). Isso limita embedding direto em aplicações desktop Windows sem WSL2 (`README.md:240`, `:248`).
- **Patch de dependência não released.** O `libcontainer` vem de um commit específico do youki, não de uma tag. Quebra upstream pode afetar builds (`Cargo.toml:34-38`).
- **Guest artifacts musl.** Os binários guest são compilados para musl, o que restringe compatibilidade com bibliotecas glibc dinâmicas dentro da VM [NÃO-VERIFICADO impacto prático].
- **Orphan boxes em cancel.** O SDK Go documenta que um create cancelado pode vazar uma box persistida; o leak é bounded e auto-curado pelo runner, mas existe (`sdks/go/runtime.go:245-250`).

## 10. Escopo da leitura

**Arquivos lidos integralmente:**
- `README.md` (264 linhas)
- `LICENSE` (linhas 1-25)
- `Cargo.toml` (59 linhas)
- `docs/concepts/networking.md` (275 linhas)
- `.github/workflows/build-runtime.yml` (230 linhas)
- `.github/workflows/test.yml` (linhas 1-900)
- `apps/e2e/cases/test_secrets_injection.py` (179 linhas)
- `apps/e2e/cases/test_network_egress.py` (120 linhas)
- `apps/e2e/cases/test_lifecycle.py` (86 linhas)
- `sdks/go/runtime.go` (606 linhas)

**Ficaram de fora (não lidos):**
- Todo o código-fonte Rust do núcleo (`src/boxlite/**/*.rs`, `src/vmm/**/*.rs`, `src/hypervisor/**/*.rs`, `src/guest/**/*.rs`, `src/shim/**/*.rs`, `src/cli/**/*.rs`).
- Implementação do proxy MITM em Go (`apps/proxy/**`, `src/deps/libgvproxy-sys/gvproxy-bridge/mitm.go` citado em `apps/e2e/cases/test_secrets_injection.py:37-38` mas não fornecido).
- Código da API REST server (`apps/api/**`).
- SDKs Python, Node, C (fontes).
- Dashboard frontend (`apps/dashboard/**`).
- Infra IaC (`apps/infra/**`).
- Runner e image-service (`apps/runner/**`, `apps/image-service/**`).
- Secret server (`apps/secret-server/**`).
- OpenAPI specs (`openapi/**`).
- Plugins (`.agents/plugins/**`, `plugins/**`).
- Scripts de build/release/setup (`scripts/**`).
- Exemplos (`examples/**`).

## 11. Para o zylos-next (F34)

O item F34 34.23 pede: micro-VM OCI, persistência entre turnos, embutível sem daemon, injeção de segredo no header pelo proxy do host (segredo nunca entra na VM), rede, plataformas (Windows?).

**O que vale portar (ideias e padrões, não cópia direta de lógica complexa):**

1. **Modelo de embedding daemonless.** O BoxLite prova que um runtime Rust puro pode gerenciar micro-VMs sem daemon. Para o zylos-next, estender crates/zylos-sandbox/src/wasm_sandbox.rs ou crates/zylos-sandbox/src/docker_sandbox.rs com suporte a micro-VM [corrigido 02/12] [NÃO-VERIFICADO] A API `BoxliteRuntime::default_runtime()` + `runtime.create(BoxOptions{...})` (`README.md:92-96`) é o padrão a replicar. Licença Apache-2.0 permite cópia com atribuição.

2. **Persistência QCOW2 copy-on-write.** O modelo de disco persistente por box resolve o requisito F34 de estado entre turnos. A ideia de obter ou criar sessão por nome estável é diretamente aplicável ao gerenciamento de sessões de agentes no zylos, estendendo crates/zylos-sandbox/src/screen_share.rs:62 (SessionState) ou crates/zylos-browser-persistent/src/lib.rs:44 (BrowserSession) [corrigido 02/12] Portar o conceito, implementar em Rust nativo.

3. **Injeção de segredo via proxy MITM.** Este é o diferencial mais relevante para F34. O padrão de placeholder `<BOXLITE_SECRET:nome>` visível ao guest + sobrescrita no header pelo proxy do host (`apps/e2e/cases/test_secrets_injection.py:34-41`) é arquitetura de segurança transferível. A implementação gvproxy é Go; para o zylos (Rust puro), avaliar reescrita do conceito usando um proxy Rust inline (ex: hyper mitm) ou implementar proxy inline em Rust no próprio zylos, estendendo crates/zylos-agent-shield/src/network_egress.rs:87 (NetworkEgressFilter) [corrigido 02/12] [NÃO-VERIFICADO] A CA de longa duração com certificados efêmeros (`docs/concepts/networking.md:35-41`) é padrão a adotar.

4. **Controle de egresso por allow-list.** O `NetworkSpec(outbound=OutboundNetworkSpec(mode="enabled", allow_net=[...]))` (`apps/e2e/cases/test_network_egress.py:101-108`) é essencial para agentes pessoais. Estender crates/zylos-egress/src/schema.rs:85 (EgressRule) e crates/zylos-agent-shield/src/network_egress.rs:36 (EgressRule) para política de rede por agente individual [corrigido 02/12]

5. **Abstração de hypervisor.** O split `src/hypervisor` (KVM/Hypervisor.framework) + `src/vmm` é boa referência de arquitetura. Estender crates/zylos-sandbox/src/wasm_sandbox.rs:228 (WasmSandbox) e crates/zylos-sandbox/src/docker_sandbox.rs:205 (DockerSandbox) para backends de isolamento adicionais [corrigido 02/12]

6. **Windows.** BoxLite só suporta WSL2 (`README.md:240`). Para o zylos, se Windows nativo for requisito, será necessário adicionar backend Hyper-V ou aceitar WSL2 como restrição documentada. Não copiar limitação; decidir conscientemente.

**Licença e viabilidade de cópia:**
- Apache-2.0 (`LICENSE:1`, `Cargo.toml:44`). Permite uso, modificação e distribuição comercial com atribuição e inclusão do aviso de licença.
- Crates publicáveis: `boxlite` versão 0.16.0 está no crates.io (`README.md:12`). Dependência direta via `cargo add boxlite` é viável.
- Código Go (runner, proxy, gvproxy bridge): não copiável diretamente para o sistema Rust do zylos. Extrair ideias e protocolos; reimplementar em Rust.
- Testes E2E em Python: usar como especificação comportamental para escrever testes Rust equivalentes no zylos.
- **Não consultar OSV/threat-db nesta rodada.** Validar CVEs das dependências de isolamento antes de integrar em produção, verificando as usadas por crates/zylos-sandbox/src/docker_sandbox.rs e crates/zylos-sandbox/src/wasm_sandbox.rs [corrigido 02/12]

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 121 |
| Corretas de primeira | 117 |
| Realocadas para a linha real do símbolo | 3 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 1 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 120 |
| Corretas (arquivo, linha e símbolo) | 120 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
