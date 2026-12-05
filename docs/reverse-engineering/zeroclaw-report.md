# zeroclaw: relatório factual de engenharia reversa (lente de repositório)

> Alvo: `github.com/zeroclaw-labs/zeroclaw` (pedido como `zeroclaw-labs/zeroclaw`; `git remote -v` e `Cargo.toml` `repository` conferem, sem redirecionamento nem troca de nome) @ `69e5b2897599093a2c33c95f731f6d4658dc83a6` (commit de 2026-12-01 17:26:45 +0000).
> Clone lido: `C:/Users/<usuario>/espectro-repos/zeroclaw` (clone raso, somente leitura; nenhum código do alvo foi executado).
> Os caminhos abaixo são relativos à raiz do clone. "(só doc)" quer dizer que a afirmação vem de README/doc/comentário e não foi conferida no código que a implementa. `[NÃO-VERIFICADO]` quer dizer que não foi conferida.
> Escopo: só descrição. Não há comparação com nenhum outro sistema.

## 1. Identificação

| item | valor | fonte |
|---|---|---|
| Nome | ZeroClaw (crate/binário `zeroclaw`) | `Cargo.toml` (`[package]`) |
| Descrição declarada | "Zero overhead. Zero compromise. 100% Rust. The fastest, smallest AI assistant." | `Cargo.toml` |
| Versão | 0.9.0 em todo o workspace | `Cargo.toml` (`[workspace.package]`) |
| Edição / toolchain | Rust 2024, `rust-version = "1.96.0"` | `Cargo.toml` |
| Licença | `MIT OR Apache-2.0` (dupla, à escolha) | `Cargo.toml`, `LICENSE-MIT`, `LICENSE-APACHE`, `README.md` |
| Autoria | `authors = ["theonlyhennygod"]`; donos de código padrão `@JordanTheJet @Audacity88` | `Cargo.toml`, `.github/CODEOWNERS` |
| Marca | nome e logo declarados como marcas da ZeroClaw Labs (só doc) | `README.md` |
| Arquivos versionados | 2332; por extensão: 1272 `.rs`, 287 `.md`, 130 `.ts`, 94 `.sh`, 86 `.toml`, 84 `.tsx`, 59 `.json`, 51 `.py` (medido) | `git ls-files` |
| Tamanho Rust | 1.557.304 linhas físicas em `.rs` (medido), incluindo testes inline e 12.340 linhas de `vendor/crossterm-0.29.0`. Maiores blocos: `crates/zeroclaw-runtime` 465.793, `crates/zeroclaw-channels` 236.260, `crates/zeroclaw-providers` 129.753, `crates/zeroclaw-config` 123.118, `crates/zeroclaw-tools` 107.707, `apps/` 130.010, `src/` 65.207 (medido) | `git ls-files '*.rs'` + `wc -l` |
| Maiores arquivos | `crates/zeroclaw-channels/src/orchestrator/mod.rs` 60.683 linhas, `crates/zeroclaw-config/src/schema.rs` 57.201, `crates/zeroclaw-runtime/src/rpc/dispatch.rs` 56.767 (medido) | `wc -l` |
| Linguagens | Rust (núcleo, apps, firmware), TypeScript/TSX (painel `web/`), shell e Python (scripts de dev/CI) | `git ls-files`, `web/package.json` |

## 2. Propósito e público

- Runtime de agente pessoal em um binário Rust: fala com provedores de LLM, recebe mensagens por canais e age por ferramentas, rodando na máquina do usuário com as chaves dele (só doc, `README.md` linha 31).
- Um mesmo agente responde em todos os canais configurados; o roteamento de entrada para um único loop está em `crates/zeroclaw-channels/src/orchestrator/mod.rs` (existência conferida; detalhe do fluxo `[NÃO-VERIFICADO]`).
- Público declarado: quem quer assistente auto-hospedado, com integração a IDE via ACP e a hardware físico (só doc, `README.md`).

## 3. Arquitetura e stack

### 3.1 Workspace Cargo

`Cargo.toml` declara 45 membros (incluindo fixtures de teste). Crates de produto (`crates/`): `zeroclaw-api` (traits e tipos compartilhados), `-buildinfo`, `-channels`, `-commands`, `-config` (esquema, migração, overrides por ambiente), `-dist`, `-eval`, `-gateway` (HTTP/WS, REST, painel, webhooks), `-hardware`, `-infra` (backends de sessão de canal, debounce, watchdog), `-log` (eventos estruturados, JSONL), `-macros`, `-memory`, `-plugins` (host WASM), `-providers`, `-relay-proto` (protocolo `zeroclaw.relay.v1`), `-rpc-client`, `-rpc-proto` (contrato RPC do daemon), `-runtime` (loop do agente, segurança, SOP, serviço), `-sop-graph`, `-spawn` (wrapper de `tokio::spawn` com atribuição), `-tls` (mTLS e pinning), `-tool-call-parser` (JSON, XML, GLM, MiniMax e outros formatos de chamada). Apps (`apps/`): `zerorelay`, `zerocode`, `tauri`. Mais `xtask`, `tools/fill-translations`. Descrições em cada `Cargo.toml`.

Features padrão do binário: `agent-runtime`, `default-channels`, `acp-bridge`, `gateway`, `observability-prometheus`, `schema-export` (`Cargo.toml` `[features]`). Sem `agent-runtime` sobra o "kernel" (config + providers + memória + chat CLI), segundo o comentário em `Cargo.toml`.

### 3.2 Dependências principais (conferidas nos manifests)

- Tokio 1.50 com features mínimas; reqwest 0.12 com `rustls-tls`; axum 0.8 (`http1`, `ws`, `json`); clap 4.5; serde/serde_json; rusqlite 0.40 `bundled`; `cap-std`/`cap-fs-ext` 4 para leitura de workspace sem seguir symlink (`Cargo.toml`).
- Criptografia: `ring` 0.17, `rustls` 0.23, `hmac`, `sha2`, `chacha20poly1305` 0.11, `zeroize` 1.8 (`Cargo.toml`, `crates/zeroclaw-gateway/Cargo.toml`, `apps/zerocode/Cargo.toml`).
- Plugins: wasmtime / wasmtime-wasi / wasmtime-wasi-http 48.0.10; feature `plugins-wasm-cranelift` (`crates/zeroclaw-plugins/Cargo.toml`).
- Canais: matrix-sdk 0.19 com `e2e-encryption`, whatsapp-rust 0.7.0 (`crates/zeroclaw-channels/Cargo.toml`).
- TUI `zerocode`: ratatui/crossterm (crossterm 0.29 vendorizado e excluído do workspace em `Cargo.toml` `exclude`).
- Painel web: React ^19.3.1, react-router-dom ^7.18.5, Vite ^8.3.6, TypeScript ~5.7.2, Tailwind ^4.0.0, CodeMirror 6 (`web/package.json`).

### 3.3 Interfaces

- CLI `zeroclaw` (`src/main.rs`).
- Binário `zeroclaw-acp-bridge` (feature `acp-bridge`): ponte stdio para o gateway por WebSocket, com token de pareamento (`ZEROCLAW_ACP_BRIDGE_TOKEN`) (`src/bin/zeroclaw-acp-bridge.rs`). Há também um canal ACP servidor (`crates/zeroclaw-channels/src/acp_channel.rs`).
- Gateway HTTP/WebSocket + painel web servido do disco (`gateway.web_dist_dir`, comentário em `Cargo.toml`; `crates/zeroclaw-gateway/`, `web/`).
- `zerocode`: cliente TUI que fala JSON-RPC com o daemon; tem chat, explorador de arquivos, editor, diff, painel de SOP, logs, gerenciador de configuração e enrollment (`apps/zerocode/src/main.rs`, arquivos em `apps/zerocode/src/`).
- Desktop Tauri ("system tray app") com comandos de agente, canais, gateway e pareamento, e ponto de entrada mobile iOS/Android (`apps/tauri/Cargo.toml`, `apps/tauri/src/commands/`, `apps/tauri/src/mobile.rs`).
- Firmware: `firmware/arduino`, `esp32`, `esp32-ui`, `nucleo`, `pico`, `uno-q-bridge`, `zeroclaw-fw-protocol`, `zeroclaw-nucleo` (diretórios conferidos; 773 linhas `.rs` no total, medido).

## 4. Funcionalidades principais

- **Canais**: 33 features `channel-*` no manifest raiz (medido), entre elas Discord, Telegram, Matrix, Slack, Signal, e-mail, webhook, MQTT, AMQP, Nostr, Bluesky, Lark/Feishu, DingTalk, QQ, WeCom, WeChat, LINE, iMessage, Mattermost, Nextcloud, Reddit, Twitter, Notion, git, filesystem, voice-call, WhatsApp Cloud; WhatsApp Web é feature à parte (`Cargo.toml`, `crates/zeroclaw-channels/src/`). Padrão enxuto: acp-server, webhook, email, telegram, discord, filesystem (`Cargo.toml` `default-channels`). README fala em "30+" (só doc).
- **Provedores**: módulos para Anthropic, OpenAI, Azure OpenAI, Bedrock, Gemini, GLM, Ollama, OpenRouter, Copilot, Telnyx, endpoint compatível, e provedores que encapsulam CLIs (`acp_cli`, `grok_cli`, `kilocli`, `antigravity_cli`, `openai_codex`, `opencode_session`); também `router.rs`, `reliable.rs`, `pricing.rs`, `tts.rs`, `transcription.rs` (`crates/zeroclaw-providers/src/`). "~20 outros" é número do README (só doc).
- **Ferramentas**: shell, arquivo, busca, navegador, HTTP, web search/fetch, e-mail, Jira, Notion, LinkedIn, Composio, Google Workspace, Microsoft 365, geração de imagem, hardware, memória, cron, e ferramentas que delegam a agentes de código externos (`claude_code.rs`, `codex_cli.rs`, `opencode_cli.rs`) (`crates/zeroclaw-tools/src/`).
- **MCP cliente** com transportes stdio, SSE e HTTP, recursos e prompts (`crates/zeroclaw-tools/src/mcp_transport.rs`, `mcp_resource.rs`, `mcp_prompt.rs`).
- **A2A**: superfície de entrada com cartão-catálogo `/.well-known/agents-card.json` e cartões por alias, JSON-RPC (`crates/zeroclaw-gateway/src/a2a.rs`); cliente de saída como ferramentas `a2a_*` (`crates/zeroclaw-tools/src/a2a_client.rs`). A feature `a2a` é compilada por padrão, mas o servidor fica desligado (`[a2a.server] enabled = false`) (`crates/zeroclaw-gateway/Cargo.toml`).
- **Motor SOP**: engine, executor, gatilhos, aprovação (broker, ledger, timeout), store SQLite e auditoria em `crates/zeroclaw-runtime/src/sop/`. Gatilhos MQTT, webhook (`/sop/*`), cron e `Peripheral`; o próprio código diz que o gatilho `Peripheral` é "definido e casado, mas nenhum listener de periférico o alimenta" (`crates/zeroclaw-runtime/src/sop/types.rs` linhas 146-170). `crates/zeroclaw-sop-graph` só tem os tipos de projeção do grafo (`crates/zeroclaw-sop-graph/src/lib.rs`).
- **Serviço do SO**: systemd e launchd em Linux/macOS; no Windows usa Agendador de Tarefas via `schtasks` (`crates/zeroclaw-runtime/src/service/mod.rs` linhas 1857, 1917, 1964).
- **Subagentes** com contexto herdado por alias (`crates/zeroclaw-runtime/src/subagent/mod.rs`), cron, rotinas, heartbeat e hooks (`command_logger`, `webhook_audit`) (`crates/zeroclaw-runtime/src/{cron,routines,heartbeat,hooks}`).

## 5. Modelo de extensão, integrações e APIs expostas

- **Plugins WASM (Component Model)**: contratos em `wit/v0/` (`channel`, `config`, `dispatch`, `inbound`, `logging`, `memory`, `plugin-info`, `secrets`, `sockets`, `state`, `tool`, `types`, `websocket`), política de versão em `wit/VERSIONING.md`. Host com limites, egress, segredos, estado e websocket por componente (`crates/zeroclaw-plugins/src/component_*.rs`, `egress.rs`).
- **Assinatura de plugin Ed25519** com modos `Strict`, `Permissive` e `Disabled`; o padrão é `Disabled` (`crates/zeroclaw-plugins/src/signature.rs`).
- Comentário do manifest: as distribuições padrão levam o host WASM, mas o agente não carrega plugin instalado até o operador habilitar o sistema de plugins (`Cargo.toml`, `[package.metadata.zeroclaw]`) (comentário; caminho de execução `[NÃO-VERIFICADO]`).
- **Extensão interna**: novo canal em `crates/zeroclaw-channels/`, provedor em `crates/zeroclaw-providers/`, ferramenta em `crates/zeroclaw-tools/` (só doc, `README.md` linha 153 em diante).
- **Contrato RPC do daemon** separado do runtime (`crates/zeroclaw-rpc-proto`), consumido por `zerocode` e `crates/zeroclaw-rpc-client`.
- **Exportação de JSON Schema** da configuração via `schemars` (feature `schema-export`, `Cargo.toml`).
- **Skills de repositório para assistentes de IA** em `.claude/skills/` (ex.: `github-pr-review-session`, `wit-breaking-change-check`, `squash-merge`).

## 6. Estado, persistência e memória

- **Config**: TOML único, `schema_version` atual 4 (`crates/zeroclaw-config/src/migration.rs` linha 11). Local padrão `~/.zeroclaw/config.toml` (só doc; resolução em `resolve_runtime_dirs` `[NÃO-VERIFICADO]`).
- **Segredos na config**: folhas sensíveis cifradas com ChaCha20-Poly1305 (prefixo `enc2:`), chave em `.secret_key` ao lado do `config.toml`; texto claro se `secrets.encrypt = false` (`crates/zeroclaw-config/src/migration.rs` linhas 1532-1536, `crates/zeroclaw-config/src/schema.rs` linha 973).
- **Overrides por ambiente**: gramática `ZEROCLAW_<caminho>` com separador `__`, em allowlist exata do esquema (`crates/zeroclaw-config/src/env_overrides.rs`).
- **Memória**: backends SQLite (tabelas + FTS5/BM25 + `embedding_cache`, `crates/zeroclaw-memory/src/sqlite.rs` linhas 174-263), PostgreSQL (feature `memory-postgres`), Qdrant, Markdown, `lucid` (sobre SQLite), `none`; mais grafo de conhecimento (inclusive em PG), decaimento, deduplicação, consolidação, rerank, redação e detecção de ameaça (`crates/zeroclaw-memory/src/`).
- **Fila de sessão do gateway** em SQLite (`crates/zeroclaw-gateway/Cargo.toml` linhas 78-79); backends de sessão de canal em SQLite (`crates/zeroclaw-infra/Cargo.toml`).
- **Logs** estruturados persistidos em JSONL (`crates/zeroclaw-log/Cargo.toml`, `crates/zeroclaw-log/src/event.rs`).

## 7. Segurança, isolamento e supply-chain

- **Autonomia**: `ReadOnly`, `Supervised` (padrão), `Full` (`crates/zeroclaw-config/src/autonomy.rs` linhas 19-27).
- **Sandbox de SO**: backends `Auto` (padrão), Landlock, Firejail, Bubblewrap, Docker, `sandbox-exec`/Seatbelt (`crates/zeroclaw-config/src/schema.rs` linha 21088; implementações em `crates/zeroclaw-runtime/src/security/{landlock,firejail,bubblewrap,docker,seatbelt,detect}.rs`). O README cita só quatro (só doc).
- **Caminhos proibidos padrão**: em Unix `/etc`, `/root`, `/home`, `/usr`, `/bin`, `/sbin`, `/lib`, `/opt`, `/boot`, `/dev`, `/proc`, `/sys`, `/var`, `/tmp`, `~/.ssh`, `~/.gnupg`, `~/.aws`, `~/.config`; lista própria no Windows (`crates/zeroclaw-config/src/policy.rs` linhas 485-525).
- **Limites**: `max_actions_per_hour` padrão 20 e `max_cost_per_day_cents` padrão 500 (`crates/zeroclaw-config/src/schema.rs` linhas 15815-15911).
- **Recibos de ferramenta**: HMAC-SHA256 com chave efêmera de 256 bits por sessão, "nunca exposta ao LLM", com finalidade declarada de detectar alucinação de execução (`crates/zeroclaw-runtime/src/agent/tool_receipts.rs`). São opt-in: `ToolReceiptsConfig.enabled` tem padrão `false` (`crates/zeroclaw-config/src/schema.rs` linhas 7164-7165), o que contradiz o "on every action" do `README.md` linha 80.
- **Outras camadas no runtime**: defesa contra prompt injection (`security/prompt_guard.rs`), detecção de vazamento de credencial em saída (`security/leak_detector.rs`), parada de emergência com OTP (`security/estop.rs`, `otp.rs`), WebAuthn/FIDO2 (`security/webauthn.rs`), ledger de certificados emitidos (`security/cert_ledger.rs`), conteúdo externo não confiável de SOP (`security/external_content.rs`), "Verifiable Intent" (`crates/zeroclaw-runtime/src/verifiable_intent/`). Todos em `crates/zeroclaw-runtime/src/`; profundidade de uso `[NÃO-VERIFICADO]`.
- **Relay**: `zerorelay` encaminha o mTLS interno cliente-daemon como texto cifrado, sem terminá-lo. Exceções opt-in e desligadas por padrão: `--frontdoor` (enrollment por navegador, terminado no relay, vê código de pareamento e certificado) e `[dashboard]` (encaminha HTTP em claro dos painéis); ambos emitem aviso no startup (`apps/zerorelay/src/main.rs` linhas 1-17). Ed25519 aparece no relay e no protocolo (`apps/zerorelay/src/lib.rs`, `crates/zeroclaw-relay-proto/src/lib.rs`); teste `apps/zerorelay/tests/relay_blind_forward.rs`.
- **Contêiner**: estágio `release` sobre `gcr.io/distroless/cc-debian13:nonroot` fixado por digest, `USER 65534:65534`, healthcheck pelo próprio binário (`zeroclaw status --format=exit-code`) (`Dockerfile` linhas 13, 302 em diante; `docker-compose.yml` linha 75).
- **Supply-chain**: hook `.githooks/pre-commit` roda `gitleaks protect --staged --redact` se instalado; `deny.toml`; workflows de SBOM, CodeQL, Trivy, `cargo audit` e `npm audit` diários (`.github/workflows/ci-sbom.yml`, `codeql.yml`, `trivy-scheduled.yml`, `daily-audit.yml`, `daily-npm-audit.yml`).
- **Política**: correções só na linha de release mais recente, sem backport; relato por GitHub private vulnerability reporting/Security Advisories; prazos 48 h / 1 semana / 2 semanas para crítico (só doc, `SECURITY.md`). "129 testes" de segurança é número do `SECURITY.md` (só doc).

## 8. Observabilidade, testes, CI e maturidade

- **CI**: 31 workflows `.yml` (medido) em `.github/workflows/`, incluindo publicação AUR, Scoop, crates.io, Docker, release manual, testes Windows e multiplataforma, rotuladores de PR por risco e tamanho.
- **Testes**: `tests/` dividido em `architecture`, `component`, `integration`, `live`, `system`, `manual`, `support`, mais e2e de plugin/canal na raiz (`tests/`); `tests/system/multi_agent_e2e.rs` existe. Rust no diretório: 29.081 linhas (medido).
- **Fuzz**: 5 alvos libFuzzer (comando, parse de config, resposta de provedor, parâmetros de ferramenta, payload de webhook) (`fuzz/fuzz_targets/`).
- **Eval**: `zeroclaw-eval` faz replay determinístico de traces de LLM pelo loop real ("Phase 0") (`crates/zeroclaw-eval/Cargo.toml`); 8 fixtures em `evals/regression/` (medido).
- **Observabilidade**: Prometheus por feature `observability-prometheus` (`Cargo.toml`, `crates/zeroclaw-gateway/Cargo.toml`); log unificado com macro `record!` (`crates/zeroclaw-log/Cargo.toml`).
- **Disciplina de código**: `clippy.toml` proíbe `tokio::spawn` cru no caminho do daemon (exceções registradas em `apps/zerocode/src/main.rs` e `apps/zerorelay/src/main.rs`); `rustfmt.toml`, `taplo.toml`.
- **Maturidade**: versão 0.x; comentário "Workspace crates are publish = false during microkernel transition" (`Cargo.toml`); CI patrocinada pela Blacksmith (só doc, `README.md`).

## 9. Limitações e lacunas observadas

- Gatilho SOP `Peripheral` sem listener (`crates/zeroclaw-runtime/src/sop/types.rs` linha 168).
- Recibos de ferramenta e verificação de assinatura de plugin vêm desligados por padrão (`schema.rs` linha 7165; `crates/zeroclaw-plugins/src/signature.rs`), apesar do texto do README sobre recibos.
- Arquivos monolíticos muito grandes (60 mil linhas no orquestrador de canais, 57 mil no esquema de config, 56 mil no dispatch RPC) (medido).
- Hardware: o código concreto é GPIO via firmware Arduino/Nucleo/RPi e serial (`crates/zeroclaw-hardware/src/peripherals/`); I2C/SPI só aparecem em comentário de transporte e no assistente de datasheet (`crates/zeroclaw-hardware/src/transport.rs` linha 8, `datasheet.rs`) (medido: 3 ocorrências).
- Android: binário padrão exclui recursos para `target_os="android"`; o arquivo Android é experimental e fora dos assets de release (comentários em `Cargo.toml`; `dev/test-termux-release.sh`).
- Plugins sem host em ARM32 (Cranelift sem backend) (`Cargo.toml` `dist_target_exclusions`).
- Build do contêiner exige `g++` para gramáticas tree-sitter do realçador do `zerocode` (`Dockerfile` linhas 63-64).
- Traduções da doc em submódulo `docs/book/po` (`.gitmodules`); não incluído no clone raso.
- Não medido: concorrência/carga do gateway, cobertura de testes, comportamento em runtime (nada foi executado).

## 10. Lentes executadas e skips

- **Lente executada**: só a de repositório (leitura estática com Read/Grep/`git ls-files`/`git grep`/`wc`/`sed`/`head`). Nenhum código, build, teste ou script do alvo foi executado. REA (binário/runtime) e mimic (tráfego) não executadas: fora do escopo pedido e exigiriam rodar o alvo.
- **Delegação**: leitura feita diretamente pelo coordenador, sem subagentes, por exigência do brief.
- **Bloqueio de leitura**: a leitura de `crates/zeroclaw-runtime/src/security/secrets.rs` por Bash foi negada pela denylist local; a descrição da cifra de segredos veio de `migration.rs` e `schema.rs`.
- **Ponto de partida**: rascunho GhostCLI `docs/reverse-engineering/rascunhos-ghost/zeroclaw.md` (zylos-next), não conferido. Das ~70 afirmações dele, **17 foram corrigidas ou removidas**. Exemplos:
  1. "Recibos criptográficos em cada ação": são HMAC-SHA256 opt-in (`enabled` padrão `false`), com chave efêmera por sessão (`tool_receipts.rs`, `schema.rs` linha 7165).
  2. "Windows Service" na instalação como serviço: no Windows o código usa `schtasks` (`service/mod.rs`).
  3. "`security@zeroclaw.dev`": não existe no `SECURITY.md`; o canal é GitHub private reporting/Advisories. Removido.
  4. "Motor SOP em `crates/zeroclaw-sop-graph`": esse crate só tem tipos de projeção; o motor está em `crates/zeroclaw-runtime/src/sop/`. Também acrescentado que o gatilho `Peripheral` não tem listener.
  5. "A2A habilitado por padrão": a feature compila por padrão, mas o servidor fica `enabled = false`.
  6. "`zerocode` = gerenciador de configuração": é cliente TUI JSON-RPC completo (chat, editor, explorador, SOP, logs).
  7. Sandboxes: faltava Firejail e o modo `Auto`. "Mais de 32 workflows" virou 31 `.yml` (medido). Criador/líder citados ao README vinham de `Cargo.toml` `authors` e `.github/CODEOWNERS`. Memória: faltavam Qdrant, Markdown, lucid e FTS5. Relay cego: faltavam as exceções `--frontdoor`/`[dashboard]`. "129 testes", "30+ canais" e "~20 provedores" marcados como (só doc). Seis citações à fonte inexistente "RESUMO DO REPOSITÓRIO" foram trocadas por arquivos reais ou por medição.
- Acrescentado o que o rascunho não tinha: assinatura de plugin Ed25519 com padrão `Disabled`, lista completa de caminhos proibidos, limites padrão (20 ações/h, 500 centavos/dia), camadas `prompt_guard`/`leak_detector`/`estop`/WebAuthn/Verifiable Intent, cliente MCP com 3 transportes, ferramentas que delegam a CLIs de código, provedores que encapsulam CLIs, LOC por crate.

## Funcionalidades marcantes

- **Relay cego mTLS para daemons atrás de NAT**: rendezvous público por `node_id` opaco, encaminhando o mTLS interno como texto cifrado; caminhos terminados no relay só por opt-in e com aviso (`apps/zerorelay/src/main.rs`, `crates/zeroclaw-relay-proto/`).
- **Motor SOP com aprovação e auditoria**: gatilhos MQTT/webhook/cron, broker e ledger de aprovação com timeout, store SQLite e grafo exportado como JSON Schema para o TUI (`crates/zeroclaw-runtime/src/sop/`, `crates/zeroclaw-sop-graph/src/lib.rs`).
- **Plugins WASM por WIT** cobrindo canal, ferramenta, memória, segredos, sockets e websocket, com egress controlado e assinatura Ed25519 opcional (`wit/v0/`, `crates/zeroclaw-plugins/src/`).
- **Recibos HMAC de execução de ferramenta** para detectar chamada alucinada, com chave efêmera fora do alcance do modelo (opt-in) (`crates/zeroclaw-runtime/src/agent/tool_receipts.rs`).
- **Seis backends de sandbox de SO** com autodetecção (`crates/zeroclaw-runtime/src/security/detect.rs`, `crates/zeroclaw-config/src/schema.rs`).
- **A2A servidor e cliente** sobre o axum existente, sem dependência de protobuf (`crates/zeroclaw-gateway/src/a2a.rs`, `crates/zeroclaw-tools/src/a2a_client.rs`).
- **Hardware físico** com firmware próprio (Arduino, ESP32, Pico, Nucleo, Uno Q) e ferramentas de flash/capacidades de GPIO (`firmware/`, `crates/zeroclaw-hardware/src/peripherals/`).
- **Eval por replay determinístico** de traces de LLM no loop real, com fixtures de regressão (`crates/zeroclaw-eval/`, `evals/regression/`).
