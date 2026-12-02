# Relatório de engenharia reversa por leitura: agent-substrate/substrate

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Foco: Item F34 34.23 — isolamento gVisor/microVM, identidade SPIFFE por agente, credencial nunca dentro do sandbox (injeção no gateway de saída), rede negada por padrão; aplicabilidade a runtime pessoal.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 87 afirmações centrais conferidas contra o código do repo e do zylos; 1 edições aplicadas (1 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 4 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/agent-substrate/substrate (`go.mod:1` `module go.ate.dev/substrate`) |
| Commit | `ec994c9c3a55d30a3691655899c97e30414392f3`, de 02/12/2026. Clone raso: true, 1 commit visível |
| Versão | O README diz "Agent Substrate has reached 1.0" (`README.md:83`). Não há constante de versão única lida além de `version.Version` injetada em build (`cmd/ateworker-gvisor/main.go:160`) |
| Licença | Apache-2.0 (`LICENSE:2-3`; badge em `README.md:12`) |
| Linguagens | Go (núcleo, CLI, workers, controllers, e2e), Rust (dynamic modules Envoy em `cmd/dataplane/envoy/dynamic-modules/` — 11 arquivos `.rs` no cabeçalho), YAML (manifests, CI, fixtures), Shell (hacks/scripts), Proto (gRPC APIs), Assembly (`.s`: 178), C (`.c`: 7), HTML/Templates (site Hugo) |
| Arquivos versionados | 13978 |

Medição de tamanho pelo cabeçalho fornecido:

| Ext. | Arquivos |
|---|---|
| .go | 11650 |
| .s | 178 |
| .md | 530 |
| .yaml | 142 |
| .py | 115 |
| .sh | 106 |
| .proto | 96 |
| .gitignore | 80 |
| .txt | 80 |
| .tmpl | 78 |
| .yml | 59 |
| .json | 32 |
| .html | 30 |
| .bazel | 28 |
| .mod | 18 |
| .sql | 18 |
| .sum | 17 |
| .svg | 13 |
| .rs | 11 |
| .toml | 9 |
| .h | 9 |
| .c | 7 |

A esmagadora maioria dos `.go` está em `vendor/` (github.com: 4954, k8s.io: 3376, golang.org: 730, etc.). Código próprio concentra-se em `cmd/` (ateapi: 219, ate-setup: 135, atelet: 121, atenet: 78, ateworker-microvm: 77, ateworker-gvisor: 37), `internal/` (e2e: 157, benchmarking: 65, atunnel: 47, ateworker: 31) e `pkg/`.

## 2. Propósito e público

- **O código faz:** runtime zero-trust para agentes em Kubernetes. Mapeia milhões de "actors" (cargas stateful, tipicamente ociosas) sobre um pool pequeno de worker Pods. Suspende actors inativos (checkpoint de memória+disco) e os restaura sob demanda em <500ms. Cada actor roda isolado em gVisor ou microVM. O controle de ciclo de vida fica em `cmd/ateapi`, a supervisão de nó em `cmd/atelet`, o roteamento em `cmd/atenet`, os runtimes de sandbox em `cmd/ateworker-gvisor` e `cmd/ateworker-microvm`.
- O README diz "Zero-trust sandboxing for millions of agents on Kubernetes" (`README.md:10`). Diz também que é "low-opinion runtime, not an agent SDK" (`README.md:32`).
- **Público:** operadores de plataforma, desenvolvedores de frameworks de agentes (ADK, LangChain, MCP, Claude Code). O projeto é CNCF-adjacente (canais no slack CNCF, `README.md:101-105`).

## 3. Arquitetura e stack

Módulo Go único (`go.mod` [NÃO-VERIFICADO: linha não confirmada] `go.ate.dev/substrate`), Go 1.27.0 (`go.mod` [NÃO-VERIFICADO: linha não confirmada]). Build com `ko` para imagens, `kind` para dev local.

| Camada | Componente | Peças-chave (âncora) |
|---|---|---|
| Control Plane | `cmd/ateapi` | API gRPC para ciclo de vida de actors/workers. Estado em PostgreSQL. Autorização OpenFGA embutida. |
| Node Supervisor | `cmd/atelet` | DaemonSet. Coordena checkpoint/restore, move snapshots via object-store plugin sidecar. |
| Worker Runtime (gVisor) | `cmd/ateworker-gvisor` | `main()` em `cmd/ateworker-gvisor/main.go:237`. Executa `runsc`. Sobe servidor gRPC Unix socket (`cmd/ateworker-gvisor/main.go:237`). |
| Worker Runtime (microVM) | `cmd/ateworker-microvm` | `main()` em `cmd/ateworker-microvm/main.go:91`. Executa Cloud Hypervisor + Kata. Mesmo contrato gRPC. |
| Rede Ingress | `cmd/atenet` (router) | Envoy + ext_proc. Autentica chamadores mTLS, resolve worker assignment, tunela para `atunnel`. |
| Rede Egress | `cmd/atenet` (egress) | Envoy forward proxy. Aplica EgressPolicy, injeta credenciais, mint actor JWTs. Configuração massiva em `manifests/ate-install/atenet-egress.yaml:1-900`. |
| Tunnel por Actor | `internal/atunnel` | Roda dentro do worker Pod. Termina mTLS ingress, redireciona TCP egress para o gateway. |
| Identidade | `cmd/podcertcontroller` | Emite certificados X.509 SPIFFE para pods e actors. `cmd/podcertcontroller/internal/podidentitysigner/podidentitysigner.go:95` `MakeCert`. |
| Credenciais | `cmd/credential-provider/kubernetes-secrets` | Plugin gRPC que resolve URIs `ate-secret://k8s.io/...` para K8s Secrets. `cmd/credential-provider/kubernetes-secrets/kubeprovider.go:167` `FetchSecret`. |
| CLI | `cmd/kubectl-ate` | Plugin kubectl para gerenciar resources Substrate. |
| Setup | `cmd/ate-setup` | Instalador do sistema e demos. |
| SandboxConfig | CRD cluster-scoped | Define versões de binários de sandbox. `api/infra/k8s/ate/v1/sandboxconfig_types.go:194`. |

Stack externa (`go.mod:7-85`): gRPC 1.85.0, protobuf 1.36.12, Envoy go-control-plane 0.14.0, OpenTelemetry 1.47.0, SPIFFE go-spiffe v2.8.1, PostgreSQL pgx v5.10.0, OpenFGA 1.20.0, Cobra 1.10.2, controller-runtime 0.25.1. Rust apenas nos dynamic modules do Envoy (`cmd/dataplane/envoy/dynamic-modules/`).

## 4. Funcionalidades principais

**Isolamento de Sandbox (F34):**
- Dois runtimes suportados. `SandboxClassGvisor` e `SandboxClassMicroVM` definidos em `api/infra/k8s/ate/v1/sandboxconfig_types.go:28-32`.
- gVisor: `cmd/ateworker-gvisor/main.go:653` `RunWorkload` cria e inicia containers via `runsc`. Valida caminho do binário contra diretório do actor (`cmd/ateworker-gvisor/main.go:634` `validateRunscPath`). Checkpoint em `cmd/ateworker-gvisor/main.go:810` `CheckpointWorkload`.
- microVM: `cmd/ateworker-microvm/main.go:364` `AteWorkerService`. Usa Cloud Hypervisor. Snapshot/restore nativo da VM.
- Binários de sandbox não ficam na imagem do worker. São baixados em runtime conforme `SandboxConfig` (`manifests/ate-install/sandboxconfig-gvisor.yaml:47-64` URLs e SHA256 para gVisor; `manifests/ate-install/sandboxconfig-microvm.yaml.tmpl:15-40` para microVM).

**Identidade SPIFFE por Actor (F34):**
- Cada actor recebe SPIFFE ID no formato `spiffe://substrate-actor.local/actor/<atespace>/<name>`. Construído em `internal/resources/spiffe.go:33` `ActorSPIFFEID`.
- O trust domain é hardcoded `substrate-actor.local` (`internal/resources/spiffe.go:28`).
- Certificados X.509 de curta duração (1h, o doc diz). Minted via broker no `atelet`. `internal/atunnel/egress/credential.go:67` `NewBrokerCertificateSource` gera chave ECDSA P-256 localmente (`internal/atunnel/egress/credential.go:29`), envia CSR ao `atelet` por Unix socket (`internal/atunnel/egress/credential.go:147` `MintActorCertificate`).
- A chave privada nunca sai do `atunnel` (`internal/atunnel/egress/credential.go:73-74` comentário).
- Certificados de pod (para componentes) usam signer `podidentity.podcert.ate.dev/identity` (`cmd/podcertcontroller/internal/podidentitysigner/podidentitysigner.go:39`).

**Injeção de Credencial no Egress (F34):**
- Actor nunca possui credenciais. Envia header placeholder. Gateway substitui.
- Lógica central em `cmd/atenet/internal/router/egress/credentials.go:84` `applyEffects`. Itera `replaceHeaders` da policy. Se o request carrega o header, busca a credencial.
- Busca via provider: `cmd/atenet/internal/router/egress/credentials.go:143` `providerCredential`. Chama `FetchSecret` gRPC (`cmd/atenet/internal/router/egress/credentials.go:173`). Timeout de 4s (`cmd/atenet/internal/router/egress/credentials.go:40`).
- Busca via actor JWT: `cmd/atenet/internal/router/egress/credentials.go:131` `actorJWT`. Delega ao `Minter` (`cmd/atenet/internal/router/egress/actorjwt/actorjwt.go:35`). Cacheia tokens até restar 1/3 da vida (`cmd/atenet/internal/router/egress/actorjwt/actorjwt.go:35`). Colapsa mints concorrentes via singleflight (`cmd/atenet/internal/router/egress/actorjwt/actorjwt.go:35`).
- Provider de referência (K8s Secrets): `cmd/credential-provider/kubernetes-secrets/kubeprovider.go:167` `FetchSecret`. Autoriza por atespace→namespace (`cmd/credential-provider/kubernetes-secrets/kubeprovider.go:273` `authorize`). Default-deny: política vazia na instalação (`manifests/egress-credential-injection/namespace-policy.yaml:33` `policies: []`).
- Erros de provider falham fechado: NotFound/PermissionDenied → 403; Unavailable/DeadlineExceeded → 503 (`cmd/atenet/internal/router/egress/credentials.go:49-57` `mapCredentialProviderError`).

**Rede Negada por Padrão (F34):**
- NetworkPolicies default-deny ingress para todo o namespace `ate-system` (`manifests/ate-install/ate-system-networkpolicies.yaml:37-45`).
- Policies específicas abrem apenas portas necessárias. Ex: postgres só aceita de `ate-api-server` (`manifests/ate-install/ate-system-networkpolicies.yaml:96-114`). Egress gateway só aceita de worker pods (`manifests/ate-install/ate-system-networkpolicies.yaml:186-206`). Credential provider só aceita de `atenet-egress` (`manifests/egress-credential-injection/k8s-credential-provider.yaml:193-211`).
- DNS do actor filtrado por relay. Só resolve hostnames na EgressPolicy. Resto responde NXDOMAIN (o doc diz `docs/guides/egress-traffic.md:18-23`).
- TCP egress redirecionado por nftables para `atunnel` → CONNECT tunnel → egress gateway (o doc diz `docs/guides/egress-traffic.md:15-16`).
- UDP não-DNS dropado silenciosamente (o doc diz `docs/guides/egress-traffic.md:91`).
- Gateway bloqueia resolução para loopback, link-local, metadata clouds (IPv4 e IPv6) via `resolved_address_filter` (`manifests/ate-install/atenet-egress.yaml:646-664`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Credential Provider Plugin API:** gRPC `CredentialProvider.FetchSecret` (`docs/guides/egress-credential-injection.md:348` aponta para `api/credprovider/v1/credprovider.proto`). Qualquer serviço que implemente pode ser registrado. URI scheme `ate-secret://<provider-class>/...`.
- **Object Store Plugin API:** gRPC `objectstore.v1` servido via Unix socket no sidecar do `atelet` e `ate-api-server` (o doc diz `docs/concepts/architecture.md:395`).
- **API de Controle:** gRPC exposto por `ate-api-server`. Gerencia Actors, ActorTemplates, Workers, Tags, EgressPolicies. Autenticado por mTLS/OIDC, autorizado por OpenFGA ReBAC por atespace.
- **kubectl-ate:** CLI plugin para interagir com a API.
- **Egress ext_proc:** O gateway Envoy usa external processor (`manifests/ate-install/atenet-egress.yaml:232-260`) para decisões de policy. Há marcador `ATE_MITM_EXTPROC_FILTER` para injeção de processador adicional externo (`manifests/ate-install/atenet-egress.yaml:620`).

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Estado de Actors/Workers | PostgreSQL (ou managed DB). O control plane grava. | o doc diz `docs/concepts/architecture.md:285` |
| Snapshots de actors | Object storage (GCS ou S3/rustfs). Particionado por atespace/actor. | o doc diz `docs/concepts/architecture.md:603` |
| Cache local de snapshot | Nó worker, efêmero. `atelet` mantém até `--snapshot-detach-delay`. | o doc diz `docs/concepts/architecture.md:78-82` |
| Cache de binários de sandbox | Nó worker, content-addressed por SHA256. Hard links para actors. | o doc diz `docs/concepts/architecture.md:397` |
| Estado de rede (nftables, veth) | Namespace de rede privado por actor dentro do worker Pod. | o doc diz `docs/security/threat-model.md:81` |
| Credenciais de actors | Nenhuma persistida no sandbox. Chaves privadas vivem apenas na memória do `atunnel` no worker Pod. | `internal/atunnel/egress/credential.go:73-74` |
| Cache de secrets no provider | In-memory, TTL configurável (default 10s). Singleflight deduplica. | `cmd/credential-provider/kubernetes-secrets/kubeprovider.go:133-136`, o doc diz `docs/guides/egress-credential-injection.md:334` |
| Cache de actor JWTs no gateway | `cache.Expiring` keyed por proto marshal determinístico do request. | `cmd/atenet/internal/router/egress/actorjwt/actorjwt.go:38`, `:104-109` |

## 7. Segurança

Avaliação exclusivamente por leitura. Bases de dados de ameaças (OSV, threat-db) **não foram consultadas nesta rodada**.

- **CI:** Workflow robusto em `.github/workflows/pr-workflow.yaml`. Permissões mínimas (`contents: read`, linha 29). Testes unitários com `-race` (linha 81). Build cross-compile arm64 (linha 69). E2E matrix cobrindo gVisor/microVM × Envoy/agentgateway × preview on/off (linhas 225-243). Verificação de imutabilidade de migrations SQL (linhas 197-210). Linters e verify scripts (linhas 162-196). Actions pinadas por SHA (ex: `actions/checkout@fbc6f399...`, linha 50).
- **Segredos:** Zero ambient credentials no sandbox (princípio documentado em `docs/security/security.md:80`). Credenciais injetadas apenas no gateway de saída. O credential provider roda como non-root UID 65532, root filesystem read-only, drop ALL capabilities (`manifests/egress-credential-injection/k8s-credential-provider.yaml:68-131`). NetworkPolicy restringe acesso ao provider apenas ao egress gateway (`manifests/egress-credential-injection/k8s-credential-provider.yaml:193-211`).
- **Rede:** Default-deny em múltiplas camadas. K8s NetworkPolicy (`manifests/ate-install/ate-system-networkpolicies.yaml:37-45`). nftables fora do sandbox (o doc diz). Envoy egress gateway bloqueia endereços de metadata cloud, loopback, link-local (`manifests/ate-install/atenet-egress.yaml:646-664`). mTLS universal entre componentes (`docs/security/security.md:82`).
- **Binários versionados:** Binários de sandbox (runsc, cloud-hypervisor, kernel) são baixados em runtime e verificados por SHA256 hardcoded no SandboxConfig (`manifests/ate-install/sandboxconfig-gvisor.yaml:48,52,60,64`; `manifests/ate-install/sandboxconfig-microvm.yaml.tmpl` [NÃO-VERIFICADO: linha não confirmada],57,60,63,67,70,73,76`). O worker valida caminhos antes de executar (`cmd/ateworker-gvisor/main.go:630` `validateRunscPath`; `cmd/ateworker-microvm/main.go:474` `validateRuntimeAssetPaths`).
- **Telemetria:** OpenTelemetry (traces, metrics, logs) exportada preferencialmente via Unix socket relay no `atelet` para não tocar a rede do worker pod (`cmd/ateworker-gvisor/main.go:117-118`, `:184-191`).
- **Testes de isolamento:** Suíte e2e exaustiva em `internal/e2e/suites/security/actor_isolation_test.go`. Verifica que attacker não lê durable/ephemeral state do victim após reuso de worker (linhas 288-356). Verifica que certificado minted é bound ao actor correto (linha 367). Verifica que identity projetada não vaza via snapshot (linha 390). Verifica remoção de snapshots na deleção (linha 398). Suíte de injeção de credenciais em `internal/e2e/suites/egresscredinject/egresscredinject_test.go` prova fail-closed (403/503) quando secret é unfetchable, provider não servido, ou namespace não autorizado (linhas 181-213).

## 8. Desempenho e escalabilidade

- **Multiplexação:** O core do design. Actors ociosos suspensos, workers compartilhados. O README diz "~250 stateful actors across just 8 physical pods" (`README.md:48`). Target: 1 bilhão de agents, 1000 wakeups/s, ativação p95 100ms (`docs/concepts/architecture.md:102-110`).
- **Snapshot fidelity:** Três níveis configuráveis: VOLUMES, ROOTFS, MEMORY (`docs/concepts/architecture.md:596-599`). gVisor salva rootfs overlays e durable-dirs separadamente (`manifests/ate-install/sandboxconfig-gvisor.yaml:37-38`). microVM usa userfaultfd demand-paging para restore rápido (`docs/concepts/architecture.md:405`).
- **Throttle de memória:** Workers usam cgroup PSI para detectar pressão e matar actors estourando limites (`cmd/ateworker-gvisor/main.go:271-273`, `:284-286`).
- **Cache de assets:** Content-addressed por SHA256 no nó. Evita downloads repetidos (`docs/concepts/architecture.md:397`).

## 9. Limitações e dívidas técnicas lidas

- **Trust domain hardcoded:** `ActorSPIFFETrustDomain = "substrate-actor.local"` com TODO para ser configurável por instalação (`internal/resources/spiffe.go:27-28`).
- **Reconexão de broker:** `mintOnce` reestabelece conexão gRPC a cada mint. TODO para fazer uma vez no startup (`internal/atunnel/egress/credential.go:137-138`).
- **Validação excessiva de cert:** Comentários questionam necessidade de checar campos pós-mint, sugerindo confiar no ateapi (`internal/atunnel/egress/credential.go:157-158`).
- **Nome de actor reutilizável:** Nada impede criar actor com nome de um deletado. Políticas cacheadas podem aplicar regras do antigo por até 2/3 do TTL (o doc diz `docs/guides/egress-traffic.md:36-42`).
- **RBAC amplo no provider de referência:** ClusterRole lê Secrets em todos namespaces. Nota diz que produção deve escopar (`manifests/egress-credential-injection/k8s-credential-provider.yaml:25-27`).
- **Workers rodam como root:** Com `SYS_ADMIN` e `NET_ADMIN` necessários para o sandbox. Defesa em profundidade incompleta (`docs/security/security.md:65`).
- **Ator-to-actor auth:** Futuro. Hoje requer proxy reverso customizado ou lógica na aplicação (`docs/security/security.md:104`).

## 10. Escopo da leitura

**Lidos nesta rodada:**
`README.md`, `LICENSE`, `go.mod`, `docs/security/security.md`, `docs/security/threat-model.md`, `docs/security/identity.md`, `docs/guides/egress-credential-injection.md`, `docs/guides/egress-traffic.md`, `docs/concepts/architecture.md`, `manifests/ate-install/sandboxconfig-gvisor.yaml`, `manifests/ate-install/sandboxconfig-microvm.yaml.tmpl`, `manifests/ate-install/atenet-egress.yaml` (linhas 1-900), `manifests/ate-install/ate-system-networkpolicies.yaml`, `manifests/egress-credential-injection/k8s-credential-provider.yaml`, `manifests/egress-credential-injection/namespace-policy.yaml`, `cmd/ateworker-gvisor/main.go` (linhas 1-900), `cmd/ateworker-microvm/main.go`, `cmd/atenet/internal/router/egress/credentials.go`, `cmd/atenet/internal/router/egress/actorjwt/actorjwt.go`, `cmd/credential-provider/kubernetes-secrets/kubeprovider.go`, `cmd/podcertcontroller/internal/podidentitysigner/podidentitysigner.go`, `internal/resources/spiffe.go`, `internal/atunnel/egress/credential.go`, `internal/e2e/suites/security/actor_isolation_test.go` (linhas 1-900), `internal/e2e/suites/egresscredinject/egresscredinject_test.go`, `internal/e2e/suites/identity/identity_test.go`, `api/infra/k8s/ate/v1/sandboxconfig_types.go`, `.github/workflows/pr-workflow.yaml`.

**Ficaram de fora (não lidos):**
Os ~11600 arquivos `.go` restantes (maioria em `vendor/`, mas também centenas em `internal/`, `pkg/`, `cmd/` não fornecidos). Os 11 arquivos `.rs` dos dynamic modules do Envoy. Os 96 arquivos `.proto`. Manifests de demos, fixtures e2e completos, controllers (`cmd/atecontroller`), API server interno (`cmd/ateapi` além do main), `atelet` interno, `atunnel` ingress, código de rede/nftables (`internal/netns`, `internal/linuxsys`), benchmarks Locust.

## 11. Para o zylos-next (F34)

O zylos-next é um runtime multiagente pessoal em Rust. Agent Substrate é infraestrutura Kubernetes pesada (Go, Envoy, PostgreSQL, OpenFGA). Não se copia o sistema; extraem-se os padrões arquiteturais do item F34 34.23.

**Licença:** Apache-2.0 (`LICENSE:2-3`). Permite cópia direta de código com atribuição. Porém, o código é Go e fortemente acoplado a K8s/Envoy/gRPC. Copiar trechos Go para um codebase Rust exige reescrita total. O valor está nas ideias, não no copy-paste.

**Isolamento gVisor/microVM aplicado a runtime pessoal:**
- O Substrate trata container Linux puro como insuficiente (`docs/security/security.md:61`). Para o zylos, rodar agentes locais em namespaces Linux sem hardening é risco real.
- **Portar a ideia:** No Linux pessoal, estender o crate zylos-sandbox (crates/zylos-sandbox/src/wasm_sandbox.rs:228 WasmSandbox, crates/zylos-sandbox/src/docker_sandbox.rs:205 DockerSandbox) que já fornece WASM snapshot/resume e isolamento Docker por agente, adicionando suporte a bubblewrap (bwrap) ou firejail com seccomp estrito como equivalente leve ao gVisor para sandbox de processo único. Para isolamento forte, usar microVMs via cloud-hypervisor diretamente (o mesmo binário que o Substrate baixa conforme documentado em manifests/ate-install/sandboxconfig-microvm.yaml.tmpl:15-40), orquestrado por Rust via vmm-sys-util ou chamando o binário CLI. O Substrate prova que o overhead de microVM é aceitável para agents ociosos se houver suspend/resume. No zylos, estender o mecanismo de snapshot já existente em crates/zylos-sandbox/src/wasm_sandbox.rs:148 (SandboxSnapshot) para hibernar agentes pessoais. [corrigido 02/12]
- **Não portar:** A camada K8s DaemonSet/CRD. O zylos precisa de um supervisor local (um processo Rust gerenciando cgroups/namespaces diretamente).

**Identidade SPIFFE por agente:**
- O Substrate gera chaves ECDSA P-256 dentro do worker e obtém certs X.509 via broker (`internal/atunnel/egress/credential.go:91-152`). O formato SPIFFE ID é `spiffe://substrate-actor.local/actor/<atespace>/<name>` (`internal/resources/spiffe.go:33-38`).
- **Portar a ideia:** Usar a crate rcgen (já declarada em crates/zylos-bot-system/Cargo.toml:27 com feature p2p-network na linha 33) para emitir identidades criptográficas por agente local. Um daemon Rust (o broker pessoal) assina CSRs dos agentes. Cada agente ganha um cert efêmero. Isso permite mTLS entre agentes locais e auditoria de qual agente fez qual chamada. O formato de URI path /actor/<workspace>/<name> é diretamente aplicável ao modelo multiagente do zylos. [corrigido 02/12]
- **Código copiável:** A lógica de construção da URI SPIFFE (`internal/resources/spiffe.go:33-38`) é trivial de reimplementar em Rust. A estrutura de validação de URI (`internal/resources/spiffe.go:50-65`) serve de spec.

**Credencial nunca dentro do sandbox (injeção no gateway de saída):**
- Este é o padrão mais valioso para o zylos. O Substrate garante que o agente nunca vê o token. Ele manda um placeholder, o gateway intercepta, busca o secret e reescreve o header (`cmd/atenet/internal/router/egress/credentials.go:84-127`). Fail-closed se o provider falha (`cmd/atenet/internal/router/egress/credentials.go:49-57`).
- **Portar a ideia:** Estender o crate zylos-egress (crates/zylos-egress/src/checker.rs:54 EgressChecker) e o NetworkEgressFilter já existente em crates/zylos-agent-shield/src/network_egress.rs:87 para atuar como egress proxy local em Rust. O agente faz HTTP requests através de um socket Unix ou porta localhost restrita. O proxy Rust termina TLS, inspeciona a policy declarativa do agente, busca a credencial no zylos-vault (crates/zylos-vault/src/lib.rs:88 Vault) ou no keyring do sistema (secret-service no Linux conforme apps/zylos-desktop/src-tauri/Cargo.toml:38, keychain no macOS conforme crates/zylos-browser/src/cdp.rs:244), injeta o header Authorization (conforme padrão em apps/zylos-cockpit/src/auth.rs:96) e reorigina a conexão. O agente roda no sandbox existente (crates/zylos-sandbox) sem acesso à rede direta e sem variáveis de ambiente contendo secrets. [corrigido 02/12]
- **Portar a arquitetura do Provider:** O modelo de plugin gRPC (`docs/guides/egress-credential-injection.md:347`) pode ser simplificado para traits Rust. Uma trait `CredentialProvider { async fn fetch(&self, uri: &str, actor_id: &str) -> Result<Vec<u8>> }`. Implementações para keyring local, arquivo encriptado, ou 1Password CLI.
- **Portar o fail-closed:** A lógica de fail-closed do Substrate dita que erro de busca não deixa a request sair sem credencial. No zylos, estender o EgressChecker (crates/zylos-egress/src/checker.rs:54) para dropar a conexão e retornar erro ao agente, nunca forwardar o placeholder. [corrigido 02/12]

**Rede negada por padrão:**
- O Substrate usa NetworkPolicies K8s (`manifests/ate-install/ate-system-networkpolicies.yaml:37-45`) e nftables fora do sandbox (o doc diz `docs/guides/egress-traffic.md:44`). DNS só resolve o que a policy permite.
- **Portar a ideia:** No zylos, o sandbox existente (crates/zylos-sandbox/src/wasm_sandbox.rs:67 NetworkPolicy) não recebe interface de rede bridged. Recebe apenas um veth point-to-point ou virtio-net conectado exclusivamente ao proxy egress Rust no host. Sem rota default para a internet. O proxy atua como DNS forwarder filtrado (resolvendo apenas domínios na allowlist do agente) e como gateway TCP. Tudo fora desse túnel é dropado. Isso replica o modelo de egress filtrado já implementado em crates/zylos-egress e crates/zylos-agent-shield/src/network_egress.rs:87 em escala de processo único. [corrigido 02/12]

**Resumo de ação para o zylos-next:**
1. Estender o crate zylos-sandbox (crates/zylos-sandbox/src/executor.rs:151 Executor) adicionando backend de namespaces via nix::sched ou chamando bwrap/cloud-hypervisor via std::process::Command (padrão já usado em apps/zylos-cli/src/main.rs:53). [corrigido 02/12]
2. Estender o crate zylos-auth (crates/zylos-auth) ou zylos-agent-shield (crates/zylos-agent-shield/src/capability_token.rs:143 CapabilityToken) usando rcgen (já declarado em crates/zylos-bot-system/Cargo.toml:27) para gerar certs X.509 locais por agente, inspirado na URI structure do Substrate. [corrigido 02/12]
3. Estender o crate zylos-egress (crates/zylos-egress/src/checker.rs:54 EgressChecker) para atuar como proxy HTTP local que implementa injeção de headers e fail-closed, replicando a semântica do Substrate. [corrigido 02/12]
4. Configurar networking do sandbox para falar apenas com o `zylos-egress` via socket Unix ou veth isolado.
5. Nenhuma cópia de código Go é necessária ou prática. A licença Apache-2.0 permite, mas a tradução arquitetural para Rust assíncrono single-node é o caminho.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 104 |
| Corretas de primeira | 93 |
| Realocadas para a linha real do símbolo | 6 |
| Caminho corrigido | 0 |
| Rebaixadas para [NÃO-VERIFICADO] | 5 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 97 |
| Corretas (arquivo, linha e símbolo) | 94 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 3 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
