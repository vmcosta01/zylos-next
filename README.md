# Zylos-Next

Plataforma de agentes em Rust: gateway HTTP (Axum), cockpit web (Leptos), daemon, CLI e app desktop (Tauri), com aprovação humana, egress, livro de evidências, sandbox WASM/Docker e integrações SaaS.

[![CI](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml)

> **Versão 1.0 (29/11/2026).** O agente funciona de ponta a ponta: pensa, usa ferramentas de verdade, para para pedir aprovação, sobrevive a uma queda, deixa rastro com custo e pode ser avaliado. O que mudou está no [CHANGELOG.md](CHANGELOG.md); o plano seguido, em [docs/PLANO.md](docs/PLANO.md).

**Comece por aqui:** [primeiro agente em 5 minutos](docs/primeiro-agente.md).

## O que o Zylos faz

| Área | O que tem | Docs |
|---|---|---|
| Agente | Laço com ferramentas, limites de passos, tempo e custo, aprovação humana, perguntas e formulários, plano, subagentes em paralelo, compactação com resumo, modelo reserva quando o provedor cai | [agente.md](docs/agente.md) |
| Execução durável | Checkpoint em SQLite a cada passo, volta depois de uma queda sem repetir efeitos, bifurcar de qualquer passo | [agente.md](docs/agente.md) |
| Ferramentas | Arquivos, web (busca e leitura), navegador real, código em Docker sem rede, git e PR, memória, documentos, gráficos, MCP (cliente e servidor), Slack/Notion/Linear, Android | [ferramentas.md](docs/ferramentas.md) |
| Ao vivo | AG-UI por SSE (compatível com o CopilotKit), cockpit com texto, ferramentas, aprovação, tabelas e gráficos | [agente.md](docs/agente.md) |
| Rastro, custo e avaliação | Spans GenAI do OpenTelemetry, OTLP, custo por bot, modelo e ferramenta, datasets e experimentos A/B | [agente.md](docs/agente.md) |
| Rastreador de sites | BFS/DFS/melhor primeiro, robots, sitemap, cache, retomada, extração por CSS ou LLM | [rastreador.md](docs/rastreador.md) |
| Documentos (RAG) | Busca híbrida BM25 + vetores, PDF/DOCX/HTML, embeddings locais ou remotos | [documentos.md](docs/documentos.md) |
| Fluxos visuais | Editor de blocos, versões, webhook, agenda, importação do langflow | [fluxos.md](docs/fluxos.md) |
| Empresa de bots | Organograma, metas, quadro de tarefas, orçamento mensal, 31 personas, votação e debate | [empresa.md](docs/empresa.md) |
| Canais | Telegram com aprovação por botão, webhook para outros serviços | [canais.md](docs/canais.md) |
| Testes de app | Android pelo `adb`, explorado pelo agente ou repetido por fluxos YAML na CI | [mobile.md](docs/mobile.md) |
| Segurança | Só esta máquina por padrão, JWT, espaço de trabalho preso, SSRF bloqueado, conteúdo externo marcado, egress, livro de evidências | [seguranca.md](docs/seguranca.md) |

Números medidos (extração de texto contra o crawl4AI, laço contra o LangGraph) em [docs/benchmarks/](docs/benchmarks/README.md).

## Instalar

| Jeito | Como |
|---|---|
| Cargo | `cargo install --path apps/zylos-gateway --locked` e `cargo install --path apps/zylos-cli --locked` |
| Docker | `docker compose up zylos-gateway`, ou a imagem `ghcr.io/vmcosta01/zylos-next/zylos-gateway` de cada release |
| Kubernetes | `helm install zylos helm/zylos-gateway` |
| Windows | O instalador do app desktop (com o gateway embutido) sai em cada release |

O gateway escuta em `127.0.0.1:3000` e só aceita pedidos desta máquina. Para expor na rede: `ZYLOS_LISTEN=0.0.0.0:3000`, `ZYLOS_AUTH_SECRET` e um proxy com TLS (veja [seguranca.md](docs/seguranca.md)). Prioridade de configuração: CLI > variáveis de ambiente > `config.toml` > padrões.

### Primeiro bot

Um bot é uma pasta em `~/.zylos/bots/<nome>/` (ou `ZYLOS_BOTS_DIR`) com um `bot.toml` e um `ALMA.md`:

```toml
provedor = "anthropic"          # ou "openai-api", "nvidia", ou um de ~/.zylos/provedores.toml
modelo = "escolha-um-modelo"

[ferramentas]
permitidas = ["web.*", "arquivos.*", "grafico.*"]
```

```bash
export ANTHROPIC_API_KEY=...
curl -X POST http://127.0.0.1:3000/api/v1/bots/meu-bot/executar \
  -H 'content-type: application/json' -d '{"tarefa":"Resuma as notícias de hoje sobre Rust"}'
curl -N http://127.0.0.1:3000/api/v1/execucoes/<execucao_id>/eventos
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
| `tests/zylos-e2e` | Testes de ponta a ponta (as jornadas da 1.0 estão em `src/jornadas.rs`) |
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
