# Relatório de engenharia reversa por leitura: deeplethe/sandstorm

> Gerado por agente-avaliador-repo (lente REPO_ANALYSIS_PROTOCOL), só lendo o clone local. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O doc diz" = texto do repo (não confiável); "o código faz" = lido no fonte.
> [NÃO-VERIFICADO] = não conferido no código.
> Verificação 02/12 (espectro + GhostCLI, juiz≠gerador): 156 afirmações centrais conferidas contra o código do repo e do zylos; 4 edições aplicadas (4 correções de conteúdo, 0 marcadas [NÃO-VERIFICADO], 0 sobre o estado do zylos); 1 propostas do verificador descartadas por filtro mecânico.

## 1. Identificação

| Campo | Valor (com âncora) |
|---|---|
| Repo | github.com/deeplethe/sandstorm (`Cargo.toml:11` repository) |
| Commit | `6b34362dbe45aae31c066ca7a950f4613e67217a`, de 20/11/2026 (2026-11-21T01:27:04+08:00). Clone raso: true | [corrigido 02/12]
| Versão | `0.6.0` (`Cargo.toml:8`); README cita "v0.6 is the current release" (`README.md:128`) |
| Licença | Apache-2.0 (`LICENSE:1-3`; `Cargo.toml:10`) |
| Coordenadas | workspace Rust com um único crate membro `crates/sandstorm-core` (`Cargo.toml:3-5`). Binário `sandstormd` (`crates/sandstorm-core/src/main.rs:17`) |
| Linguagens | Rust (núcleo, master, node, backends), TypeScript/TSX (console web, SDKs), Python (agentes de guest, SDK, recipes), Shell (fleet, install, scripts de kernel), Markdown/JSON/JSONL (bench results, docs) |
| Arquivos versionados | 679 (contagem do cabeçalho) |

Medição de tamanho (apenas os números do cabeçalho, sem medição de linhas):

| Ext. | Arquivos |
|---|---|
| .rs | 43 |
| .py | 37 |
| .ts / .tsx | 32 / 22 |
| .sh | 28 |
| .md | 36 |
| .json / .jsonl | 74 / 72 |
| .gz | 263 |
| .yml | 10 |
| .toml | 5 |
| .svg / .webp | 7 / 2 |

Diretórios principais: `bench/fleet` 442, `web/console` 52, `crates/sandstorm-core` 44, `bench/baremetal` 36, `sdk/typescript` 13, `docs/adr` 12, `.github/workflows` 10, `scripts/dev` 8, `sdk/mcp` 8, `sdk/python` 6, `recipes/e2b-codeinterpreter` 5, `rootfs-init` 6.

## 2. Propósito e público

- **O código faz:** orquestrador de sandboxes "oversold on purpose" (`crates/sandstorm-core/src/main.rs:19`). [corrigido 02/12] Uma máquina hospeda muito mais sandboxes do que conseguiria manter acordados, promovendo-as sob demanda quando chega tráfego. Quatro tiers de ciclo de vida: `Hot`, `Frozen`, `Snapshot`, `Detached` (`crates/sandstorm-core/src/tier.rs:27-36`). Dois backends de execução: gVisor (`runsc`, default) e Firecracker (`crates/sandstorm-core/src/node/runtime.rs:69-73`). [corrigido 02/12]
- O README diz "One machine, thousands of sandboxes" (`README.md:26`).
- **Público:** operadores de plataformas de agentes de IA, code interpreters e ambientes efêmeros. Há superfície compatível com a API do E2B (`crates/sandstorm-core/src/master/mod.rs:9`, `crates/sandstorm-core/src/main.rs:195-209`) e SDKs em `sdk/typescript`, `sdk/python`, `sdk/mcp` [NÃO-VERIFICADO o conteúdo dos SDKs].

## 3. Arquitetura e stack

Binário único `sandstormd` com dois modos acoplados (`crates/sandstorm-core/src/main.rs:28-29`): `--master` (plano de controle) e `--node` (agente de sandboxes). [corrigido 02/12] Podem rodar no mesmo processo para deploy single-machine (`crates/sandstorm-core/src/main.rs:17-24`, `crates/sandstorm-core/src/main.rs:17-24`).

| Camada | Módulo | Peças-chave (âncora) |
|---|---|---|
| CLI | `src/main.rs` | `Cli` (`crates/sandstorm-core/src/main.rs:21`), subcomandos `Serve`, `NodeToken`, `Nodes`, `Preflight` (`crates/sandstorm-core/src/main.rs:27-39`) |
| Master | `src/master/` | `serve` (`crates/sandstorm-core/src/master/mod.rs:54`), `router` (`crates/sandstorm-core/src/master/api.rs:411`), `demotion_loop` (`crates/sandstorm-core/src/master/demote.rs:13`), `e2b`, `front`, `series`, `metrics` |
| State | `src/state.rs` | `Store` SQLite (`crates/sandstorm-core/src/state.rs:189`), schema `nodes`, `sandboxes`, `snapshots`, `templates`, `e2b_sandboxes`, `node_pools`, `node_tokens`, `template_pulls`, `settings` (`crates/sandstorm-core/src/state.rs:241-346`) |
| Node | `src/node/` | `serve`/`serve_listen` (`crates/sandstorm-core/src/node/mod.rs:434`, `crates/sandstorm-core/src/node/mod.rs:28`), `Runtime` (`crates/sandstorm-core/src/node/runtime.rs:372`), `Gateway` (`crates/sandstorm-core/src/node/gateway.rs:125`), `Wakeups` (`crates/sandstorm-core/src/node/wake.rs:106`) |
| Backends | `src/node/backend.rs`, `firecracker.rs` | trait `Backend` (`crates/sandstorm-core/src/node/backend.rs:36`), `Runsc` (`crates/sandstorm-core/src/node/backend.rs:126`), `Firecracker` (`crates/sandstorm-core/src/node/firecracker.rs:86`) |
| Tier / Idle | `src/tier.rs` | `Tier` enum (`crates/sandstorm-core/src/tier.rs:27`), `IdlePolicy` default 30s/5min/1h (`crates/sandstorm-core/src/tier.rs:119-127`) |
| Protocolo | `src/proto.rs` | `PollRequest`/`PollResponse` (`crates/sandstorm-core/src/proto.rs:109`, `:381`), `Command` enum (`crates/sandstorm-core/src/proto.rs:396`), `RegisterRequest` (`crates/sandstorm-core/src/proto.rs:30`) |
| TLS / Identidade | `src/tls.rs`, `src/identity.rs`, `src/auth.rs` | mTLS entre master e node, CA própria, pinning de fingerprint no token de registro (`crates/sandstorm-core/src/node/mod.rs:676-716`) |
| Proxy / Gateway | `src/proxy.rs`, `src/node/gateway.rs` | reverse-proxy HTTP por sandbox, wake-on-traffic (`crates/sandstorm-core/src/node/gateway.rs:383`) |

Stack (`Cargo.toml:14-28`): tokio 1 (full), axum 0.7, axum-server 0.8 com tls-rustls, rustls 0.23, clap 4 (derive/env), reqwest 0.12 (rustls-tls), rcgen 0.13, serde/serde_json, tracing, parking_lot, anyhow, thiserror. SQLite via rusqlite (uso em `crates/sandstorm-core/src/state.rs:16`).

### Fluxo de dados (criação até o tier)

1. `POST /v1/sandboxes` em `crates/sandstorm-core/src/master/api.rs:465` grava desired state em SQLite.
2. Node em poll (`/v1/node/poll`, `crates/sandstorm-core/src/master/api.rs:2670`) recebe `Command::Create` (`crates/sandstorm-core/src/proto.rs:403`).
3. `Runtime::create` (`crates/sandstorm-core/src/node/runtime.rs:692`) prepara bundle, network namespace, e chama `engine.boot` ou `engine.restore` (warm/tag).
4. `demotion_loop` a cada 5s (`crates/sandstorm-core/src/master/demote.rs:14`) varre `idle_candidates` e desce um tier por sweep (`crates/sandstorm-core/src/master/demote.rs:32-44`).
5. Gateway HTTP do node (`crates/sandstorm-core/src/node/gateway.rs:131-142`) recebe request, detecta sandbox frio via connection-refused, acorda via `Wakeups::wake` (`crates/sandstorm-core/src/node/wake.rs:452`) e reencaminha.

## 4. Funcionalidades principais

**Quatro tiers e como são implementados** (`crates/sandstorm-core/src/tier.rs:27-86`, `crates/sandstorm-core/src/node/runtime.rs:1-13`):

| Tier | O que é | Mecanismo no código | Retomada medida |
|---|---|---|---|
| Hot | rodando, servindo | cgroup próprio, processos vivos | — |
| Frozen | pausado, CPU zero, memória retida | `cgroup.freeze=1` (`crates/sandstorm-core/src/tier.rs:30`) | 8-11 ms (bm runsc), 100/165/78 ms (gVisor/FC-KVM/FC-PVM, `README.md:78`) |
| Snapshot | checkpoint em disco local, RAM liberada | `runsc checkpoint` (`crates/sandstorm-core/src/node/backend.rs:301`) ou Firecracker `PUT /snapshot/create` (`crates/sandstorm-core/src/node/firecracker.rs:546-555`); camada writable fica no nó (`crates/sandstorm-core/src/tier.rs:178-180`) | 84 ms (bm runsc), 130-720 ms conforme tamanho (`README.md:79-80`) |
| Detached | só o volume persiste | `tar+zstd` da layer para `volume_root/_archive/layer.tar.zst` (`crates/sandstorm-core/src/node/runtime.rs:874-880`); cold start ao voltar | 1.7-2.8 s (`README.md:11`, `crates/sandstorm-core/src/node/runtime.rs:9`) |

**Firecracker como backend opcional** (`crates/sandstorm-core/src/node/firecracker.rs:1-31`):
- Requer `/dev/kvm`, work dir em XFS/btrfs para reflink (`crates/sandstorm-core/src/node/firecracker.rs:113-133`).
- Diff snapshots encadeados (`mem.0`, `mem.1`..`mem.k`) até `MAX_CHAIN=8` (`crates/sandstorm-core/src/node/firecracker.rs:72`).
- Tracking de writes via soft-dirty do kernel (`/proc/<pid>/clear_refs`, `crates/sandstorm-core/src/node/firecracker.rs:796-799`), não via KVM dirty log (`crates/sandstorm-core/src/node/firecracker.rs:685-688`).
- Guest agent em `rootfs-init/sandstorm-agent.py` na porta 8888 (`crates/sandstorm-core/src/node/firecracker.rs:592`) para `exec`.
- Detecção de host PVM via `/sys/module/kvm_pvm` (`crates/sandstorm-core/src/node/firecracker.rs:637-639`) para desligar console serial e ganhar ~150 ms de boot.

**Wake-on-traffic no node, não no master** (`crates/sandstorm-core/src/node/wake.rs:1-28`, RFC §15.5):
- Gateway escuta em `gateway_port` alocado pelo master, valida header `x-sandstorm-sandbox-token` (`crates/sandstorm-core/src/node/gateway.rs:66-79`, `crates/sandstorm-core/src/master/api.rs:3259`).
- Connection-refused = sandbox frio → wake local → forward (`crates/sandstorm-core/src/node/gateway.rs:426-466`).
- Budget de wake de 2 s, `max_waiting = 2 * CPUs` (`crates/sandstorm-core/src/node/wake.rs:62`, `:185`).
- `evict_one` coloca o sandbox menos demandado em Snapshot para abrir RAM para o wake (`crates/sandstorm-core/src/node/mod.rs:400-432`, `crates/sandstorm-core/src/node/mod.rs:400`).

**Reclaim de memória** (`crates/sandstorm-core/src/node/reclaim.rs:1-19`, `crates/sandstorm-core/src/node/host.rs:56-70`):
- Frozen reclaim: escreve `memory.reclaim` no cgroup, páginas vão para zswap/zram; 376 MiB → 113 MiB em 1.3 s, thaw em 310 ms (`crates/sandstorm-core/src/node/host.rs:12-14`, `crates/sandstorm-core/src/node/runtime.rs:256-300`).
- Hot reclaim estilo Senpai/TMO: a cada 6 s por sandbox quente, step dobra enquanto não há stall, reseta em `STALL_BUDGET_US=6000` (`crates/sandstorm-core/src/node/reclaim.rs:28-45`, `:59-90`).
- Bootstrap de compressed swap: liga zswap sobre swap-disco ou cria `/dev/zramN` se não houver swap (`crates/sandstorm-core/src/node/host.rs:96-132`).

**Admission e backpressure** (`crates/sandstorm-core/src/node/mod.rs:129-146`, `crates/sandstorm-core/src/master/api.rs:134-188`):
- Nó recusa create/wake quando `free_mib < 512` ou `psi_some_avg10 > 8.0` (`crates/sandstorm-core/src/node/mod.rs:165-231`).
- `Starting` reserva memória prometida enquanto heap enche (`crates/sandstorm-core/src/node/starting.rs:44-107`).
- Master tem os mesmos limites em `Admission::refuse` (`crates/sandstorm-core/src/master/api.rs:159-187`).

**Fork a partir de tag** (`crates/sandstorm-core/src/proto.rs:464-470`):
- `Command::Branch` faz checkpoint nomeado; `Command::Create` com `from_tag` restaura a mesma imagem para N filhos (`crates/sandstorm-core/src/node/runtime.rs:38-47`); 5 filhos de 14 MiB em 226 ms (`crates/sandstorm-core/src/proto.rs:415-416`).

**Egress por sandbox** (`crates/sandstorm-core/src/proto.rs:316-365`): regras allow/deny CIDR + flag `internet`, máx 64 entradas, instaladas no namespace pelo node.

**E2B front door** (`crates/sandstorm-core/src/state.rs:336`, `crates/sandstorm-core/src/state.rs:336`): bind separado, domínio próprio, certificados wildcard, tabela `e2b_sandboxes` (`crates/sandstorm-core/src/state.rs:336-358`).

## 5. Modelo de extensão / integrações / APIs expostas

- **HTTP API do master** (`crates/sandstorm-core/src/master/api.rs:411-508`):
  - Abertas: `/healthz`, `/v1/node/register`, `/install.sh`, `/ca.pem`, `/sandstormd`, `/console`.
  - Node control (mTLS + bearer): `/v1/node/poll`, `/v1/node/traffic`, `/v1/node/result`.
  - Guardadas (bearer): `/v1/nodes`, `/v1/node-tokens`, `/v1/node-bootstrap`, `/v1/node/revoke/:id`, `/v1/nodes/:id/backend`, `/v1/sandboxes` (GET/POST), `/v1/sandboxes/:id` (GET/DELETE), `/v1/sandboxes/:id/{touch,retry,tier,egress,exec,branch,eval,ping}`, `/v1/snapshots*`, `/v1/templates*`, `/v1/egress`, `/metrics`, `/v1/console/*`.
  - Header de acesso por sandbox: `x-sandstorm-sandbox-token` (`crates/sandstorm-core/src/master/api.rs:834`).
- **Protocolo master↔node** (`crates/sandstorm-core/src/proto.rs`):
  - Pull: node faz `POST /v1/node/poll` com `PollRequest` (`:109`) e recebe `PollResponse.commands` (`:381`).
  - Listen: master conecta no node, `SyncRequest`/`SyncResponse` (`:81`, `:94`), mesmo formato lógico.
  - `Command` enum (`:396`): `Create`, `PullTemplate`, `SetEgress`, `SetTier`, `Destroy`, `Branch`, `DropTag`, `Exec`, `SetBackend`.
  - Resultados de `Exec`/`Branch` voltam em `/v1/node/result` (`:514-527`).
- **Gateway por sandbox**: um listener HTTP no host do node por sandbox exposto, token validado, porta interna via header `x-sandstorm-port` (`crates/sandstorm-core/src/node/gateway.rs:326`, `:383-407`).
- **MCP / SDKs**: diretórios `sdk/mcp`, `sdk/typescript`, `sdk/python` existem [NÃO-VERIFICADO o conteúdo]; README diz "Everything the console does is in the HTTP API" (`README.md:124`).
- **Switch de backend em runtime**: master manda `SetBackend`, node reescreve `backend_file` e sai com `RESTART_EXIT=75` para o systemd reiniciar (`crates/sandstorm-core/src/node/switch.rs:166-219`).
- **Plugins de terceiros**: não vistos [NÃO-VERIFICADO além dos módulos lidos].

## 6. Estado, persistência, memória

| O quê | Onde | Âncora |
|---|---|---|
| Estado desejado (master) | `<state_db>` SQLite, default `/var/lib/sandstorm/state.db` | `crates/sandstorm-core/src/main.rs:77-80`, `crates/sandstorm-core/src/state.rs:211-220` |
| Histórico do console | `series.db` ao lado do state | `crates/sandstorm-core/src/master/mod.rs:107` |
| Journal | WAL + synchronous NORMAL | `crates/sandstorm-core/src/state.rs:230-232` |
| PKI (CA, certs, api-token) | `<pki_dir>`, default `/var/lib/sandstorm/pki` | `crates/sandstorm-core/src/main.rs:83-86` |
| API token | `<pki_dir>/api-token`, 0600, gerado no primeiro run | `crates/sandstorm-core/src/main.rs:701-720` |
| Pairing code do node | `<pki_dir>/node/pairing-code` | `crates/sandstorm-core/src/main.rs:96` |
| Bundles (por sandbox) | `<work_dir>/bundles/<id>/config.json`, `net-index`, `gateway-port`, `token` | `crates/sandstorm-core/src/node/runtime.rs:749-769` |
| Camadas writable | `<work_dir>/layers/<id>/upper` (runsc) ou `disk/rootfs.ext4` (FC) | `crates/sandstorm-core/src/node/backend.rs:278-280`, `crates/sandstorm-core/src/node/firecracker.rs:139-141` |
| Imagens de snapshot | `<work_dir>/snapshots/<id>/` com `checkpoint.img`, `pages*.img` ou `vmstate`+`mem.N` | `crates/sandstorm-core/src/node/backend.rs` [NÃO-VERIFICADO: linha não confirmada], `crates/sandstorm-core/src/node/firecracker.rs:14-20` |
| Tags de fork | `<work_dir>/tags/<tag>` | `crates/sandstorm-core/src/node/runtime.rs:883-899` |
| Archive detached | `<volume_root>/<id>/_archive/layer.tar.zst` | `crates/sandstorm-core/src/node/runtime.rs:874-880` |
| Templates | `<work_dir>/templates/<name>/rootfs` ou `rootfs.ext4` | `crates/sandstorm-core/src/node/backend.rs:270-272`, `crates/sandstorm-core/src/node/firecracker.rs:356-358` |
| Decisão de compressão | `<work_dir>/compress-snapshots` (memo `on`/`off`) | `crates/sandstorm-core/src/node/host.rs:342-374` |
| Port claims (single-host) | `/run/sandstorm/gateway-ports/<pid>` | `crates/sandstorm-core/src/main.rs:351-398` |
| Memória em runtime | `Wakeups.seen/used/demand/in_flight/fresh/evicted/arrivals` (tudo em `Mutex<HashMap>`, `crates/sandstorm-core/src/node/wake.rs` [NÃO-VERIFICADO: linha não confirmada]); `Starting` para memória prometida (`crates/sandstorm-core/src/node/starting.rs:44`) |

Não há banco vetorial nem fila externa: tudo é SQLite + filesystem + estado em memória do processo.

## 7. Segurança

Avaliação só pelo que foi lido; **threat-db/OSV não foram consultados nesta rodada**.

- **mTLS no plano de controle**: master emite certs via CA própria, node valida CA fingerprint que vem junto do registration token (`crates/sandstorm-core/src/node/mod.rs:676-716`); master identifica node pelo SHA-256 do cert apresentado, não pelo id no body (`crates/sandstorm-core/src/state.rs:358-363`, `:741-766`).
- **Bearer token da API**: gerado em 0600 no primeiro run, obrigatório por padrão; `--api-open` só para single-node descartável porque sandbox no loopback pode alcançar o master (`crates/sandstorm-core/src/main.rs:172-184`, `:418-423`).
- **Token por sandbox** (`x-sandstorm-sandbox-token`): 128-bit, checado no gateway do node (`crates/sandstorm-core/src/node/gateway.rs:587-600`) e em rotas sensíveis do master (`crates/sandstorm-core/src/master/api.rs:846-875`); comparação constant-time em `auth::secrets_match` [NÃO-VERIFICADO o detalhe da função].
- **Registro one-shot**: `node_tokens` com `consumed_at` e TTL (`crates/sandstorm-core/src/state.rs:304-310`, `crates/sandstorm-core/src/state.rs:287`).
- **Revogação**: `revoke_node` marca `revoked=1` e master deixa de aceitar cert (`crates/sandstorm-core/src/state.rs:771-777`, `:615-632`).
- **Egress por sandbox**: default fechado (`crates/sandstorm-core/src/proto.rs:316-338`); regra explícita necessária para internet/allow.
- **Transporte inseguro**: `--insecure-transport` desliga TLS e exigência de cert, loga aviso alto (`crates/sandstorm-core/src/master/mod.rs:146-153`).
- **Secrets em trânsito**: `--insecure-transport` explícito sobre expor registration tokens, API token e comandos de sandbox em claro (`crates/sandstorm-core/src/main.rs:186-193`).
- **Isolamento de sandbox**: cgroup próprio (`/sys/fs/cgroup/sandstorm/<id>`, `crates/sandstorm-core/src/node/runtime.rs` [NÃO-VERIFICADO: linha não confirmada]), network namespace próprio com `/30`, veth+tap, regras iptables instaladas em `net::install_rules` (`crates/sandstorm-core/src/node/mod.rs:478`).
- **Binários versionados**: `cargo build --release -p sandstorm-core` (`README.md:110`); binário servido pelo próprio master em `/sandstormd` (`crates/sandstorm-core/src/master/api.rs:426`).
- **CI**: badge `github/actions/workflow/status/deeplethe/sandstorm/ci.yml` (`README.md:16`); `.github/workflows` tem 10 arquivos (contagem do cabeçalho), conteúdo [NÃO-VERIFICADO].
- **Telemetria**: não vista no núcleo lido. Master expõe `/metrics` Prometheus (`crates/sandstorm-core/src/master/api.rs:490`, `:534-544`); não há envio para fora [NÃO-VERIFICADO em `web/console` e SDKs].

## 8. Build, deploy, operação

- Build: `cargo build --release -p sandstorm-core` + `npm --prefix web/console ci && npm run build` (`README.md:109-110`). Console HTML é `include_str!` do `OUT_DIR` (`crates/sandstorm-core/src/master/api.rs:559-564`).
- Single-machine: `sudo ./target/release/sandstormd serve --master --node` (`README.md:111`); master e node compartilham PKI e token (`crates/sandstorm-core/src/main.rs:520-548`).
- Fleet: `scripts/fleet.sh up/seed/verify` (`README.md:119-122`); instalador baixa `/install.sh` do master com `@MASTER@` substituído pelo Host do pedido (`crates/sandstorm-core/src/master/api.rs:883-897`).
- Systemd: unit em `packaging/systemd/` (contagem do cabeçalho, conteúdo [NÃO-VERIFICADO]); `Restart=on-failure` esperado para o exit `75` do switch de backend (`crates/sandstorm-core/src/node/switch.rs:35`).
- Preflight: `sandstormd preflight --backend runsc|firecracker` valida `/dev/kvm`, kernel guest, reflink, binário (`crates/sandstorm-core/src/main.rs:331-345`, `crates/sandstorm-core/src/node/runtime.rs:114-144`).
- Pool de netns pré-criados: `--netns-pool` default `4 * GiB` clampado 32-256 (`crates/sandstorm-core/src/node/host.rs:194-206`).
- Raise RLIMIT_NOFILE no start (`crates/sandstorm-core/src/main.rs:678-699`).
- Parâmetros de idle configuráveis: `--idle-frozen-secs` (30), `--idle-snapshot-secs` (300), `--idle-detached-secs` (3600) (`crates/sandstorm-core/src/main.rs:155-160`).

## 9. Pontos de atenção / riscos

- **runsc wedged** trava o estado do nó: `runsc list` bloqueia se qualquer sandbox está frozen, por isso `observe` lê cgroups direto em vez de chamar runsc (`crates/sandstorm-core/src/node/runtime.rs:498-514`). Todas as chamadas runsc têm timeout (`RUNSC_TIMEOUT=20s`, `RUNSC_SNAPSHOT_TIMEOUT=120s`, `crates/sandstorm-core/src/node/backend.rs:18-22`).
- **Fingerprint de pool**: `runsc`/kernel diferentes quebram restore entre nós; master move o nó para `<pool>#<fp8>` quando fingerprint muda (`crates/sandstorm-core/src/state.rs:511-582`).
- **PVM**: serial console custa 150+ ms de boot; desligado por default em PVM, volta com `--fc-serial-console` (`crates/sandstorm-core/src/node/firecracker.rs:630-639`, `crates/sandstorm-core/src/main.rs:131-135`).
- **Troca de backend** exige nó vazio: qualquer bundle/warm seed impede o switch (`crates/sandstorm-core/src/node/switch.rs:87-96`).
- **Sandbox em `Detached`** depende do volume (JuiceFS ou local); archive falho preserva source e não substitui archive válido (`crates/sandstorm-core/src/node/detach_tests.rs` [NÃO-VERIFICADO: linha não confirmada]).
- **Warm image** pode ficar órfã quando pacote do host muda por baixo; `binds_changed_at` detecta via mtime e `drop_warm_image` descarta imagens que mataram o sandbox em `WARM_SURVIVAL=30s` (`crates/sandstorm-core/src/node/runtime.rs:314-365`).

## 10. O que foi lido e o que ficou de fora

**Lido (com numeração):**
`README.md`, `LICENSE`, `Cargo.toml`, `crates/sandstorm-core/src/main.rs`, `crates/sandstorm-core/src/lib.rs`, `crates/sandstorm-core/src/tier.rs`, `crates/sandstorm-core/src/state.rs` (1-900), `crates/sandstorm-core/src/node/mod.rs` (1-900), `crates/sandstorm-core/src/node/backend.rs`, `crates/sandstorm-core/src/node/firecracker.rs` (1-900), `crates/sandstorm-core/src/node/runtime.rs` (1-900), `crates/sandstorm-core/src/node/wake.rs` (1-900), `crates/sandstorm-core/src/node/reclaim.rs`, `crates/sandstorm-core/src/node/switch.rs`, `crates/sandstorm-core/src/node/host.rs`, `crates/sandstorm-core/src/node/gateway.rs` (1-900), `crates/sandstorm-core/src/node/starting.rs`, `crates/sandstorm-core/src/node/detach_tests.rs`, `crates/sandstorm-core/src/master/mod.rs`, `crates/sandstorm-core/src/master/api.rs` (1-900), `crates/sandstorm-core/src/master/demote.rs`, `crates/sandstorm-core/src/proto.rs`.

**Fora (presentes no cabeçalho, não abertos):**
`crates/sandstorm-core/src/audit.rs`, `auth.rs`, `identity.rs`, `proxy.rs`, `tag.rs`, `tls.rs`; `master/e2b.rs`, `front.rs`, `metrics.rs`, `series.rs`, `drive.rs`, `demote.rs` (testes aprofundados); `node/agent.rs`, `bundle.rs`, `images.rs`, `net.rs`, `tags.rs`, `firecracker.rs` (900-1805), `runtime.rs` (900-2788), `wake.rs` (900-984), `gateway.rs` (900-1029), `state.rs` (900-1969), `api.rs` (900-3955); todo o `bench/fleet` (442 arquivos de resultados), `bench/baremetal`, `web/console` (52), `sdk/typescript` (13), `sdk/python` (6), `sdk/mcp` (8), `docs/adr` (12), `docs/API.md`, `docs/OPTIMIZATIONS.md`, `docs/SECURITY.md`, `recipes/e2b-codeinterpreter` (5), `rootfs-init/sandstorm-agent.py`, `rootfs-init/sandstorm-init.sh`, `scripts/fleet.sh`, `scripts/build-guest-kernel.sh`, `scripts/install-guest-kernel.sh`, `packaging/install.sh`, `packaging/systemd/`, `.github/workflows/*` (10), `Cargo.lock`, `rust-toolchain.toml`, `Dockerfile`.

## 11. Para o zylos-next (F34)

O foco F34 34.23 pede "muitos sandboxes por máquina, níveis quente → congelado → instantâneo em disco, tempos de retomada, tecnologia, API". O sandstorm é praticamente uma referência direta desse item.

**O que vale portar (tudo Rust, encaixa no runtime multiagente):**

- **Modelo de tiers e idle policy**: estender `ContainerStatus` (crates/zylos-docker/src/container.rs:21) ou `SandboxType` (crates/zylos-sandbox/src/screen_share.rs:55) com variantes equivalentes a `Hot/Snapshot`; `Frozen` e `Detached` não existem no zylos. Adaptar `IdlePolicy` ao modelo existente. [corrigido 02/12]
- **Frozen via cgroup v2 freezer**: escrever `1` em `cgroup.freeze` do cgroup do agente (`crates/sandstorm-core/src/tier.rs:30`, `crates/sandstorm-core/src/node/runtime.rs:647-651`). Barato, resume em <10 ms.
- **Snapshot com runsc checkpoint/restore** ou, se o zylos usar microVM, o esquema Firecracker com diff + soft-dirty (`crates/sandstorm-core/src/node/firecracker.rs:516-582`, `:781-799`). **Não é CRIU**: gVisor tem o próprio statefile `gVisorSF` (`crates/sandstorm-core/src/node/backend.rs:337-357`), e Firecracker usa `vmstate`+`mem.N`.
- **Hot reclaim estilo Senpai** (`crates/sandstorm-core/src/node/reclaim.rs`): loop a cada 6 s por sandbox, step que dobra enquanto `memory.pressure some total` não estoura budget. Útil para agentes que seguram caches frios.
- **Compressed swap bootstrap** (`crates/sandstorm-core/src/node/host.rs:226-322`): ligar zswap ou criar zram no start, com `pin_in_zswap` quando há disco atrás. Dá densidade real sem patch de kernel.
- **Gateway wake-on-traffic** (`crates/sandstorm-core/src/node/gateway.rs`, `crates/sandstorm-core/src/node/wake.rs`): o próprio nó promove o sandbox quando chega request, sem round-trip ao master. Essencial para p99 de 2 s em vez de timeout.
- **Admission por PSI e free_mib** no nó (`crates/sandstorm-core/src/node/mod.rs:165-231`): nó recusa create/wake quando pressão passa do teto, evitando o "cabe mais um" que derruba SSH.
- **Observability sem subprocesso**: `observe()` lê cgroups e bundles em vez de chamar `runsc list` (`crates/sandstorm-core/src/node/runtime.rs:498-567`). Lição: ferramenta de lista do runtime bloqueia com frozen.
- **API REST em axum + mTLS + bearer por sandbox** (`crates/sandstorm-core/src/master/api.rs`): modelo de duas camadas (token do plano + token do sandbox) que serve bem para expor agents do zylos.

**O que não se aplica direto:**

- Backend Firecracker completo é pesado se o zylos for só agentes em processo; o tier `Frozen` via cgroup já cobre a maioria dos casos sem KVM.
- `Detached` com tar+zstd em volume compartilhado só faz sentido se o zylos tiver storage distribuído; sem isso, manter `Snapshot` como piso frio.
- Superfície E2B-compatível é específica do domínio deles; não portar sem necessidade.

**Licença e cópia:**

- Apache-2.0 (`LICENSE`, `Cargo.toml:10`): **sim, pode copiar código** para o zylos-next com atribuição e preservação do aviso de copyright/nota de NOTICE. O repositório tem arquivo `NOTICE` (contagem do cabeçalho), que precisa ser carregado junto.
- Não há cláusula copyleft; código Apache pode ser relicenciado dentro do zylos se necessário, desde que o NOTICE e os avisos originais sejam mantidos nos arquivos derivados.

## 12. Verificação das âncoras

Checagem mecânica no clone (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no rascunho (GhostCLI) | 161 |
| Corretas de primeira | 137 |
| Realocadas para a linha real do símbolo | 15 |
| Caminho corrigido | 4 |
| Rebaixadas para [NÃO-VERIFICADO] | 5 |
| Problemas restantes após o conserto | 0 |

### Rechecagem das âncoras em 02/12 (depois da verificação)

| Medida | Valor |
|---|---|
| Âncoras no relatório | 157 |
| Corretas (arquivo, linha e símbolo) | 156 |
| Caminho completado | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes | 0 |
