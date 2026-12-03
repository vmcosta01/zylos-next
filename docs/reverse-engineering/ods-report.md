# Relatório de engenharia reversa por leitura: Osmantic/ODS
> Gerado por agente-analisador-espectro (método espectro + GhostCLI), só lendo o clone local raso em 02/12/2026. Nenhum código do repo foi executado.
> Caminhos relativos à raiz do clone. "O README diz" = texto do autor; "o código faz" = lido no fonte. [NÃO-VERIFICADO] = não conferido no código.

## 1. Identificação

| Campo | Valor |
|---|---|
| Repo | Osmantic/ODS |
| Commit | `cc2dd82f73eba9fbf29c0297e2b1f6f6f6280334` (2026-11-29T10:35:29-05:00) |
| Licença | Apache License 2.0 (`LICENSE:1-12`) + menção a "Pixel ODS-only" (`README.md:18`) |
| Linguagens | py 1443 · mjs 890 · sh 775 · json 629 · md 555 · yaml 470 · jsx 345 · js 178 · ps1 122 · bats 32 |
| Arquivos versionados | 6021 (raiz 15, `ods/` 5920, `.github/` 76, `docs/` 1, `.claude/` 9) |

Repo **não** é trivial: 6021 arquivos, produto completo em `ods/` com installers, compose, dashboard, CLI, testes e docs de operador (`README.md:53-55`).

## 2. Propósito e público

- **O README diz**: "Turn your PC, Mac, or Linux box into a private AI server" (`README.md:13`); instalador único que amarra Ollama/llama.cpp, Open WebUI, n8n, ComfyUI e ferramentas de privacidade (`README.md:27-36`).
- **O código faz**: stack Docker Compose (`ods/docker-compose.base.yml:7`) com overlays por GPU (`ods/docker-compose.nvidia.yml`, `ods/docker-compose.apple.yml`), installers por plataforma (`install.sh:16-18`, Windows via PowerShell em `README.md:69-83`), orquestrador de modelos ("Model Switchboard"), bateria de probes de capacidade (`ods/bin/model_profile/probes.py:1-20`), custódia de runtime root-owned (`ods/bin/pixel_provider/runtime_custody.py:1-7`), gestão transacional de providers e settings (`ods/bin/pixel_provider/coordinator.py`, `ods/bin/pixel_settings/coordinator.py`).
- **Público**: donos de homelab/workstation que querem inferência local sem montar uma dezena de serviços na mão (`README.md:152-153`).

## 3. Arquitetura e stack

- **Runtime de inferência**: llama.cpp `llama-server` em container (`ods/docker-compose.base.yml:24-43`) com imagens pinadas por digest (`ods/docker-compose.base.yml:25`, `ods/docker-compose.nvidia.yml:8`); vLLM como backend alternativo (`ods/.env.schema.json:171-202`).
- **Orquestração**: Docker Compose `name: ods` (`ods/docker-compose.base.yml:7`) com `x-logging` YAML anchor (`ods/docker-compose.base.yml:12-16`); overlays `docker-compose.nvidia.yml`, `docker-compose.apple.yml`, `docker-compose.amd.yml` (referenciados em `ods/docker-compose.base.yml:2-4`).
- **Model Router**: container próprio expondo porta 9099 (`ods/docker-compose.base.yml:409-450`), lê `model-state.json` e `endpoints.json` (`ods/docker-compose.base.yml:424-440`).
- **Frontend/UI**: Open WebUI (`ods/docker-compose.base.yml:134-270`), Dashboard API (`ods/docker-compose.base.yml:275-404`), Perplexica, Hermes, ComfyUI, Whisper, Kokoro TTS, TEI embeddings (mencionados em `README.md:27-36`, variáveis em `ods/docker-compose.base.yml:239-248`).
- **Plataformas suportadas**: Linux, macOS Apple Silicon, Windows via WSL2/Docker Desktop (`README.md:155`).
- **Provedores remotos**: SSH tunnel specs (`ods/bin/remote_provider/transport.py:30-198`) e lifecycle `configure/test/enable/disable/remove` (`ods/bin/remote_provider/lifecycle.py:4`).

## 4. Funcionalidades principais

- **Model Switchboard**: sequência `stage → verify_identity → verify_completion` (`ods/bin/model_switchboard/reconciler.py:5-11, 21, 55-141`); adapter por família de runtime (`ContainerLlamaAdapter`, `NativeLlamaAdapter` em `ods/bin/model_switchboard/adapters.py:68-208`); state versionado com `seq`/`routeSeq`, history limitado a 10, gravação atômica com `fsync` (`ods/bin/model_switchboard/state.py:1-18, 356-407`).
- **Router transport**: probe do modelo via `docker exec` no container `model-router` (`ods/bin/model_switchboard/router_transport.py:1-11, 124-161`), limite 64 KiB de request e 2 MiB de resposta (`ods/bin/model_switchboard/router_transport.py:25-26`), recusa redirects (`ods/bin/model_switchboard/router_transport.py:52-54`).
- **Hardware detection → tier**: banco `ods/config/gpu-database.json:7-310` com `known_gpus` (RTX PRO 6000, Strix Halo, RX 7900 XTX, Grace Blackwell GB200 etc.) e banda em `known_gpu_bandwidth` (`ods/config/gpu-database.json:312-408`); classes em `ods/config/hardware-classes.json:3-245` mapeando `min_vram_mb` + vendor + memory_type para `tier` (NV_ULTRA, T4, T3, T2, T1, T0, SH_LARGE, Apple T3/T2, cpu_fallback) e overlays compose (`ods/config/hardware-classes.json:13-17, 43-47`).
- **Model profile probes**: bateria P1 (answer), P2 (tool call), P3 (tool round-trip), P4 (streamed tool), P5 (thinking), P6 (vision), P8 (speed) (`ods/bin/model_profile/probes.py:1-20, 77, 214-450`); store em `data/model-profiles.json` com chave por `ggufSha256 + projectorSha256 + buildInfo + backend + templateSha256 + hostId` (`ods/bin/model_profile/store.py:1-11, 28-31, 50-70`).
- **Pixel provider runtime custody**: qualificação root-owned lendo `/etc/ods/pixel-provider-runtime.json`, validando árvore inteira de `runtimeRoot` e `sourceRoot`, launcher exato, sem ACL surpresa em Darwin (`ods/bin/pixel_provider/runtime_custody.py:1-7, 23-53, 116-146, 149-199`).
- **Provider session por turno**: gateway FastAPI/uvicorn efêmero em `127.0.0.1:0` com token `ods_route_<hex>` (`ods/bin/pixel_provider/runtime_session.py:74-118`); handoff para provider secundário com validação de `contextTokens`/`maxOutputTokens`/`supportsTools`/`supportsVision`/`reasoning` (`ods/bin/pixel_provider/runtime_session.py:38-57`).
- **Credential vault**: `ProviderStore` com flock, CAS por `revision`, arquivos `.key` com modo `0o600` e `O_NOFOLLOW` (`ods/bin/pixel_provider/store.py:1-5, 149-176, 224-286`); `CredentialStore.save_public` grava `key-<hex>.key` antes do commit (`ods/bin/pixel_provider/vault.py:71-136`).
- **Settings coordinator**: transações `apply/recover` com `journal` em `transition.json`, restart do gateway via `bridge.gateway_service.restart` (`ods/bin/pixel_settings/coordinator.py:194-227, 250-319`).
- **Remote provider lifecycle**: ações `configure/test/enable/disable/remove`, segredos em campos dedicados (`apiKey`, `sshPrivateKey`, `tlsCaPem` etc.), nunca em env público (`ods/bin/remote_provider/lifecycle.py:39-49, 84-91, 195-222`); specs SSH com `BatchMode=yes`, `StrictHostKeyChecking=yes`, `IdentitiesOnly=yes`, `ForwardAgent=no` (`ods/bin/remote_provider/transport.py:76-113`).

## 5. Modelo de extensão / integrações / APIs expostas

- **Extensões de serviço**: `extensions/services/*/compose.yaml` citados em `ods/docker-compose.base.yml:2` (llama-server, open-webui, dashboard-api, model-router, comfyui, whisper, hermes).
- **LiteLLM** como gateway de alias estável `ods/current` (`ods/config/generated-config-contracts.json:176-184, 226-239`).
- **OpenAI-compatible API** em `llama-server:8080/v1` (`ods/docker-compose.base.yml:42-43`, `ods/bin/model_switchboard/router_transport.py:27`).
- **AG-UI / Pixel**: mencionado no README (`README.md:32`); no código aparece como "Pixel access mode" e "Portal" (`README.md:93-94`, `ods/bin/pixel_gateway_service.py:29-32`).
- **n8n, Perplexica, Hermes**: integrados via compose e `.env` (`ods/docker-compose.base.yml:328, 298-351`; `ods/config/generated-config-contracts.json:298-410`).

## 6. Estado, persistência, memória

- **`model-state.json`**: schema `ods.model-state.v1` (`ods/config/model-state.schema.v1.json:1-119`); gravação atômica com `tempfile` + `os.fsync` + `os.replace` (`ods/bin/model_switchboard/state.py:356-407`).
- **`data/model-profiles.json`**: cache de probes por chave de hardware+build (`ods/bin/model_profile/store.py:1-11, 184-223`).
- **Provider store**: `provider-config.json` com `revision` monotônico, lock file `.provider-config.lock` (`ods/bin/pixel_provider/store.py:27-28, 149-176`).
- **Settings**: `pixel-settings.json` sob `<data_dir>/pixel-providers/` (`ods/bin/pixel_settings/coordinator.py:58-86`).
- **Transições**: `transition.json`, `model-before.json`, `model-route-completed.json`, `verified.json`, `provider-verified.json` (`ods/bin/pixel_model_coordinator.py:35-36, 362`; `ods/bin/pixel_provider/coordinator.py:62, 215-218`).
- **Routing receipts**: `data/remote-provider/routing-state.json` (`ods/config/generated-config-contracts.json:267-296`).

## 7. Segurança

- **Container hardening**: `security_opt: no-new-privileges:true` em todos os serviços (`ods/docker-compose.base.yml:119-120, 139-140, 290-291, 417-420`); `cap_drop: ALL`, `read_only: true` no model-router (`ods/docker-compose.base.yml:419-421`).
- **Custody root-owned**: checagem de `st_uid == 0`, `st_nlink == 1`, sem bits `0o022`, sem symlinks externos, ACL em Darwin (`ods/bin/pixel_provider/runtime_custody.py:68-113, 129-146`).
- **Arquivos privados**: modo `0o600`, `O_NOFOLLOW | O_NONBLOCK`, `fstat` antes/depois da leitura, retry em sharing violation do Windows (`ods/bin/pixel_provider/store.py:95-99, 122-147`; `ods/bin/model_switchboard/state.py:379-406`).
- **Probes de rede**: recusa redirects, bearer tokens redigidos em evidências (`ods/bin/model_switchboard/router_transport.py:52-54`; `ods/bin/model_profile/probes.py:71-74, 102-106`).
- **Limites rígidos**: 64 KiB request/2 MiB resposta no router (`ods/bin/model_switchboard/router_transport.py:25-26`); 256 KiB config, 8 MiB plan (`ods/bin/pixel_provider/coordinator.py:32`).
- **Seatbelt/sandbox-exec** em macOS (`ods/bin/pixel_provider/runtime_custody.py:258-261`); systemd `ProtectSystem/ProtectHome/NoNewPrivileges` (`ods/bin/pixel_gateway_service.py:102-104`).
- **Segredos**: campos dedicados em `lifecycle.secrets`, nunca em env pública (`ods/bin/remote_provider/lifecycle.py:84-91, 200-222`).

## 8. Build, testes, CI

- **Installers**: `install.sh` delega para `ods/install.sh` (`install.sh:16-18`); fases Linux em `installers/phases/` (`ods/config/generated-config-contracts.json:24-26, 306-311`); Windows em `installers/windows/*.ps1` (`ods/config/generated-config-contracts.json:31-33`); macOS em `installers/macos/` (`ods/config/generated-config-contracts.json:27-29, 315-319`).
- **Contratos gerados**: `ods/config/generated-config-contracts.json:1-413` lista writers por plataforma e invariantes (ex.: `local-routes-to-llama-server`, `switchboard-exposes-stable-alias`).
- **Testes funcionais**: `scripts/ods-test-functional.sh` executado dentro do `dashboard-api` (`ods/docker-compose.base.yml:353-356`).
- **BATS**: 32 arquivos `.bats` na árvore (contagem em `[origem] digest`).
- **CI**: `.github/` tem 76 arquivos; canais de release em `ods/docs/RELEASE_CHANNELS.md` (`README.md:20, 48-51`).

## 9. Pontos de atenção e riscos

- **Licença**: Apache 2.0 confirmada (`LICENSE:1-12`); menção a "Pixel ODS-only" adicional (`README.md:18`), [NÃO-VERIFICADO] o que esse adendo restringe. Não é AGPL, então cópia de trechos é permitida sob os termos Apache.
- **Superfície de ataque**: o coordenador root-owned lê e valida árvores inteiras (`ods/bin/pixel_provider/runtime_custody.py:116-146`); qualquer bypass de custody é crítico.
- **Dependência de llama.cpp pinned**: digests específicos (`ods/docker-compose.base.yml:25`, `ods/docker-compose.nvidia.yml:8`) exigem atualização manual coordenada com os overlays.
- **Windows/WSL**: install script PowerShell baixa ZIP do `main` sem assinatura (`README.md:69-83`); canal "verified installer preview" ainda não qualificado (`README.md:39-43`).
- **Complexidade transacional**: `journal` com fases `acquiring/invoking/restarting/releasing` e múltiplos `AccessError` (`ods/bin/pixel_settings/coordinator.py:117-139`); recovery exige estado exato.
- **GPU database maintenance**: `gpu-database.json` cita `llmfit` como fonte (`ods/config/gpu-database.json:3-6`); números desatualizados afetam tier recommendation.

## 10. Escopo da leitura

**Lido**: `LICENSE`, `README.md`, `ods/bin/model_switchboard/{reconciler,router_transport,state,adapters}.py`, `ods/bin/pixel_provider/{coordinator,runtime_session,runtime_custody,handoff_worker,store,vault}.py`, `ods/bin/pixel_access_protocol.py`, `ods/bin/pixel_access_reconcile.py`, `ods/bin/pixel_gateway_service.py`, `ods/bin/model_profile/{probes,store}.py`, `ods/bin/remote_provider/{reconciler,lifecycle,transport}.py`, `ods/bin/pixel_settings/{coordinator,store}.py`, `ods/bin/pixel_model_coordinator.py`, `ods/config/{gpu-database,hardware-classes,model-state.schema.v1,generated-config-contracts}.json`, `ods/docker-compose.{base,nvidia,apple}.yml`, `install.sh`, `ods/.env.schema.json`.

**Fora do escopo**: installers de plataforma (`installers/phases/*.sh`, `installers/macos/*.sh`, `installers/windows/*.ps1`), `extensions/services/*/` (comfyui, whisper, hermes, n8n, open-webui, dashboard-api, model-router internos), `.github/workflows/`, `docs/`, `scripts/`, CLI (`bin/ods-host-agent.py`), testes BATS.

## 11. Para o zylos-next (F34)

**O que construir (Rust)**:
- **Item 34.17b, hardware→modelo local**: estender `zylos-model-config` (crates/zylos-model-config/src/schema.rs:13) com (a) database JSON de GPUs/APUs (vendor, architecture, memory_mb, memory_type unified/discrete, bandwidth_gbps), (b) classificador por regras estendendo `TierStrategy` (crates/zylos-model-config/src/schema.rs:13) e usando `target_platform` (apps/zylos-gateway/src/notification_router.rs:20) retornando `Tier` (NV_ULTRA/T4/T3/T2/T1/T0/SH_LARGE/SH_COMPACT/Apple_T3_T2/cpu_fallback), (c) bateria de probes OpenAI-compatible (`/v1/chat/completions`) para validar `chat`, `tools`, `vision`, gravando perfil em SQLite (pattern de `sqlx` em apps/zylos-gateway/src/auditoria.rs:71) com chave por hash do modelo + build + host_id. [corrigido 02/12]
- **Como**: usar `sysinfo` (apps/zylos-desktop/e2e/src/processos.rs:7) ou leitura direta de `/sys/class/drm/card*/device/` para detectar GPU, parse do JSON de database (serde), estender `TierStrategy` (crates/zylos-model-config/src/schema.rs:13) similar ao Python (`ods/bin/model_switchboard/adapters.py:30-55`) mas em async/tokio; proofs via `reqwest` (apps/zylos-cli/Cargo.toml:20) com limites rígidos e sem redirect. [corrigido 02/12]
- **Por quê**: hoje `zylos-model-config` (crates/zylos-model-config/src/schema.rs:13) faz seleção por `TierStrategy` e `zylos-pensar` (crates/zylos-pensar/src/bots.rs:273) escolhe provedor sem conhecer o hardware real; falta o laço fechado "detecta GPU → recomenda tier → valida com probe → cacheia". [corrigido 02/12]

**O que o zylos já tem na área**:
- `crates/zylos-model-config`: "Multi-Model Selector para Zylos Cockpit v2, configuração de modelos por bot com tier strategy, reasoning effort e herança global→bot→conversation" (cita tier, mas não detection).
- `crates/zylos-pensar`: "Na hora de pensar, o zylos acha a ficha do provedor, lê a chave no arquivo de chaves do Hermes e fala a língua do provedor. Provedor local (Ollama, LM Studio...) pode vir sem chave." (resolve provider, não hardware→tier).
- `crates/zylos-vlm-ocr`: sidecar de visão, consome capacidade mas não a mede.
- Nenhum crate atual lê `gpu-database.json`-like nem roda probes de capacidade; buscas `GpuDatabase`, `HardwareProbe`, `ModelSwitchboard` no mapa zylos deram **SEM OCORRÊNCIAS**.

**Veredito final**: **ADOTAR (item 34.17b)**, o ODS tem o laço hardware→tier→probe→state mais completo já visto em instalador local; portar a database (`ods/config/gpu-database.json:7-408`) e as classes (`ods/config/hardware-classes.json:3-245`) como seed do `zylos-hardware-profile`, e a bateria P1-P8 (`ods/bin/model_profile/probes.py:214-450`) como probes em Rust, amarrando o resultado ao `zylos-model-config` para escolha automática de modelo local. Motivo: cobre exatamente o gap do 34.17b, é Apache 2.0 (cópia permitida) e complementa `zylos-pensar` com a camada física que hoje falta.

## 12. Verificação das âncoras

Checagem mecânica no clone e no zylos (arquivo existe, linha existe, símbolo citado na frase aparece a até 3 linhas da âncora), sem executar código.

| Medida | Valor |
|---|---|
| Âncoras no relatório | 72 |
| Corretas de primeira | 71 |
| Caminho completado (sufixo único no clone) | 0 |
| Realocadas para a linha real do símbolo | 1 |
| Rebaixadas para [NÃO-VERIFICADO] | 0 |
| Problemas restantes após o conserto | 0 |
