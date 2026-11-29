# Zylos-Next

Plataforma de agentes em Rust: gateway HTTP (Axum), cockpit web (Leptos), daemon, CLI e app desktop (Tauri), com aprovação humana, egress, livro de evidências, sandbox WASM/Docker e integrações SaaS.

[![CI](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml)

> **Estado honesto (29/11/2026).** A infraestrutura de segurança, governança e interface está pronta. O motor do agente (pensar → usar ferramenta → observar → repetir) está sendo construído agora, conforme [docs/PLANO.md](docs/PLANO.md). A tabela abaixo diz o que funciona de verdade hoje.

## O que funciona hoje

| Área | Estado | Onde |
|---|---|---|
| Perguntar a um bot (OpenAI, Anthropic, NVIDIA e compatíveis) | Funciona: uma pergunta, uma resposta, com uso de tokens e custo | `crates/zylos-pensar`, `POST /api/v1/bots/:nome/perguntar` |
| Conversas persistidas | Funciona (SQLite) | `apps/zylos-gateway/src/threads_api.rs` |
| Aprovação humana, egress, livro de evidências, sentinel, SOAR | Funciona como biblioteca e API | `crates/zylos-approval`, `zylos-egress`, `zylos-evidence-ledger`, `zylos-sentinel`, `zylos-soar` |
| Integrações Slack, Notion, Linear, Composio, OAuth, cofre | Funciona | `crates/zylos-integrations`, `zylos-vault` |
| Relay VNC/RFB e entrada remota | Funciona, desligada por padrão | `apps/zylos-gateway/src/relay_api.rs`, `remote_input.rs` |
| Sandbox Docker e WASM | Funciona como biblioteca; ainda não exposta como ferramenta de agente | `crates/zylos-sandbox` |
| Agente com ferramentas | Funciona: laço com limites, aprovação, cancelamento; ferramentas embutidas `relogio.agora` e `matematica.calcular` (veja [docs/agente.md](docs/agente.md)) | `crates/zylos-agente`, `POST /api/v1/bots/:nome/executar` |
| Navegador headless | **Simulado** (feature `simulado`); navegador real na fase F2 | `crates/zylos-browser` |
| Busca web | **Só provedor falso** (feature `simulado`); provedores reais na fase F2 | `crates/zylos-search-mcp` |
| `/api/v1/orchestrate` | Parte dos despachos é demonstração e responde com `"simulado": true`; reescrito na fase F6 | `apps/zylos-gateway/src/orchestrate_api.rs` |

## Começar

Pré-requisitos: Rust estável (veja `rust-toolchain.toml`). Docker é opcional (sandbox). No Linux, o app desktop precisa das bibliotecas GTK/WebKit listadas em `.github/workflows/ci.yml`.

```bash
git clone https://github.com/vmcosta01/zylos-next.git
cd zylos-next
cargo build --release -p zylos-gateway

./target/release/zylos-gateway           # escuta em 127.0.0.1:3000
curl http://127.0.0.1:3000/gateway/health
```

Para expor na rede: `ZYLOS_LISTEN=0.0.0.0:3000`. Prioridade de configuração: CLI > variáveis de ambiente > `config.toml` > padrões (veja `apps/zylos-gateway/src/config.rs`).

### Primeiro bot

Um bot é uma pasta em `~/.zylos/bots/<nome>/` (ou `ZYLOS_BOTS_DIR`) com:

```toml
# bot.toml
provedor = "anthropic"          # ou "openai-api", "nvidia", ou um provedor de ~/.zylos/provedores.toml
modelo = "claude-sonnet-5-5"
```

e um `ALMA.md` com a personalidade. As chaves (`ANTHROPIC_API_KEY`, `OPENAI_API_KEY`...) são lidas do `.env` do Hermes.

```bash
curl -X POST http://127.0.0.1:3000/api/v1/bots/meu-bot/perguntar \
  -H 'content-type: application/json' -d '{"pergunta":"Olá"}'
```

Custos aparecem quando `ZYLOS_PRECOS_FILE` aponta para uma tabela de preços (formato em `apps/zylos-gateway/src/precos.rs`).

## Estrutura

| Pasta | Conteúdo |
|---|---|
| `apps/zylos-gateway` | Servidor Axum: todas as rotas `/api/v1/*`, SSE, relay |
| `apps/zylos-cockpit` | Interface web Leptos (WASM) |
| `apps/zylos-cli` | CLI `zylos` |
| `apps/zylos-daemon` | Supervisor local com servidor de saúde |
| `apps/zylos-desktop` | App Tauri |
| `crates/*` | Bibliotecas: pensar (LLM), aprovação, egress, evidências, sandbox, memória, skills, integrações, AG-UI e outras |
| `tests/zylos-e2e` | Testes de ponta a ponta |
| `docs/` | Documentação; `docs/PLANO.md` é o plano em vigor e `docs/historico/` guarda relatórios e handoffs antigos |
| `runbooks/`, `playbooks/` | Procedimentos operacionais |

## Desenvolvimento

```bash
cargo check --workspace --all-targets --exclude zylos-desktop --exclude zylos-desktop-app
cargo test  --workspace --exclude zylos-desktop --exclude zylos-desktop-app
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

Testes que chamam provedores de verdade ficam marcados com `#[ignore]` e rodam com `ZYLOS_TESTE_AO_VIVO=1`.

Veja também [ARCHITECTURE.md](ARCHITECTURE.md), [SECURITY.md](SECURITY.md) e [AGENTS.md](AGENTS.md).

## Licença

MIT OU Apache-2.0 (veja [LICENSE](LICENSE)).
