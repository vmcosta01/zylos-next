# Zylos-Next

Plataforma de agentes em Rust: gateway HTTP (Axum), cockpit web (Leptos), daemon, CLI e app desktop (Tauri), com aprovação humana, egress, livro de evidências, sandbox WASM/Docker e integrações SaaS.

[![CI](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml)

> **Versão 1.0 (29/11/2026).** O agente funciona de ponta a ponta: pensa, usa ferramentas de verdade, para para pedir aprovação, sobrevive a uma queda, deixa rastro com custo e pode ser avaliado. Nem tudo está pronto: a tabela abaixo diz o que é estável, o que é beta e o que ainda é experimental. O que mudou está no [CHANGELOG.md](CHANGELOG.md); o plano em curso (2.0), em [docs/PLANO-100.md](docs/PLANO-100.md), com o andamento em [docs/TRACKRECORD.md](docs/TRACKRECORD.md). Toda a documentação, por seção, está em [docs/INDICE.md](docs/INDICE.md).

## O que funciona e o que é experimental

<!-- estado:inicio (gerado de docs/estado.toml) -->
| Área | Estado | Observação | Próximo passo |
|---|---|---|---|
| Laço do agente | 🟢 estável | Ferramentas, limites de passos/tempo/custo, aprovação, plano, subagentes, compactação, modelo reserva | — |
| Execução durável | 🟢 estável | Checkpoint em SQLite a cada passo; testes de caos com kill -9 em 5 pontos sem efeito repetido | — |
| Ao vivo (AG-UI) | 🟡 beta | SSE com todos os tipos de evento; nunca testado com o cliente CopilotKit oficial | F25 do [plano](docs/PLANO-100.md) |
| Ferramentas nativas | 🟢 estável | Arquivos, web, navegador, git/PR, memória, documentos, gráficos, Android | — |
| Execução de código | 🟡 beta | Só com Docker; sem Docker (Windows comum) não executa código | F17 do [plano](docs/PLANO-100.md) |
| MCP | 🟡 beta | Cliente stdio e HTTP completo; servidor só por HTTP e só com ferramentas sem aprovação | F27 do [plano](docs/PLANO-100.md) |
| Governança (egress e livro de evidências) | 🟠 experimental | Os crates existem, mas o laço do agente não passa pelo egress e o livro fica em memória | F14 do [plano](docs/PLANO-100.md) |
| Aprovação | 🟡 beta | Funciona no cockpit, na CLI e no Telegram; três tipos de pedido diferentes no código | F15 do [plano](docs/PLANO-100.md) |
| Vários usuários (tenants) | 🟠 experimental | Login por JWT existe, mas execuções não são isoladas por tenant | F16 do [plano](docs/PLANO-100.md) |
| Rastro, custo e avaliação | 🟡 beta | Spans GenAI, OTLP, custos, datasets e A/B; sem otimizador de prompt | F25 do [plano](docs/PLANO-100.md) |
| Rastreador de sites | 🟡 beta | BFS/DFS, robots, sitemap, cache; sem login, sem XPath; benchmark em corpus sintético | F25 do [plano](docs/PLANO-100.md) |
| Documentos (RAG) | 🟡 beta | Busca híbrida; embeddings locais são por trigramas, não semânticos | F22 do [plano](docs/PLANO-100.md) |
| Fluxos visuais | 🟢 estável | Editor, versões, webhook, agenda, importação do langflow | — |
| Empresa de bots | 🟡 beta | Organograma, metas, orçamento, 31 personas | F25 do [plano](docs/PLANO-100.md) |
| Canais | 🟡 beta | Telegram nativo; os demais só por webhook genérico | F25 do [plano](docs/PLANO-100.md) |
| SOAR | 🟠 experimental | Condições não avaliadas, webhook descartado, painel com dados inventados | F21 do [plano](docs/PLANO-100.md) |
| Cockpit web | 🟡 beta | 41 abas; algumas são casca (Skills, Personalidades, SOAR) | F23 do [plano](docs/PLANO-100.md) |
| App desktop | 🟠 experimental | Protótipo separado do cockpit, sem bandeja nem atualização | F19 do [plano](docs/PLANO-100.md) |
| Daemon | 🟠 experimental | Não supervisiona nada ainda | F20 do [plano](docs/PLANO-100.md) |
| Imagem Docker | 🟡 beta | Sobe a API; ainda não serve o cockpit | F18 do [plano](docs/PLANO-100.md) |
| Provedores locais | 🟡 beta | Ollama e LM Studio só em localhost e exigindo uma chave qualquer | F28 do [plano](docs/PLANO-100.md) |
| Agentes de código, ACP e A2A | ⚪ adiado | Não existe delegação a Claude Code/Codex, nem ACP, nem A2A | F27 do [plano](docs/PLANO-100.md) |
| Testes de app iOS | ⚪ adiado | Só Android | F25 do [plano](docs/PLANO-100.md) |
<!-- estado:fim -->

Exemplos de uso como biblioteca, que compilam e rodam no CI: [examples/](examples/README.md).

**Comece por aqui:** [primeiro agente em 5 minutos](docs/primeiro-agente.md).

## O que o Zylos faz

| Área | O que tem | Docs |
|---|---|---|
| Agente | Laço com ferramentas, limites de passos, tempo e custo, aprovação humana, perguntas e formulários, plano, subagentes em paralelo, compactação com resumo, modelo reserva quando o provedor cai | [agente.md](docs/agente.md) |
| Execução durável | Checkpoint em SQLite a cada passo, volta depois de uma queda sem repetir efeitos, bifurcar de qualquer passo | [agente.md](docs/agente.md) |
| Ferramentas | Arquivos, web (busca e leitura), navegador real, código em Docker sem rede (sem Docker ainda não executa: F17), git e PR, memória, documentos, gráficos, MCP (cliente e servidor), Slack/Notion/Linear, Android | [ferramentas.md](docs/ferramentas.md) |
| Ao vivo | AG-UI por SSE (compatível com o CopilotKit), cockpit com texto, ferramentas, aprovação, tabelas e gráficos | [agente.md](docs/agente.md) |
| Rastro, custo e avaliação | Spans GenAI do OpenTelemetry, OTLP, custo por bot, modelo e ferramenta, datasets e experimentos A/B | [agente.md](docs/agente.md) |
| Rastreador de sites | BFS/DFS/melhor primeiro, robots, sitemap, cache, retomada, extração por CSS ou LLM | [rastreador.md](docs/rastreador.md) |
| Documentos (RAG) | Busca híbrida BM25 + vetores, PDF/DOCX/HTML, embeddings locais ou remotos | [documentos.md](docs/documentos.md) |
| Fluxos visuais | Editor de blocos, versões, webhook, agenda, importação do langflow | [fluxos.md](docs/fluxos.md) |
| Empresa de bots | Organograma, metas, quadro de tarefas, orçamento mensal, 50 personas, votação e debate | [empresa.md](docs/empresa.md) |
| Canais | Telegram com aprovação por botão, webhook para outros serviços | [canais.md](docs/canais.md) |
| Testes de app | Android pelo `adb`, explorado pelo agente ou repetido por fluxos YAML na CI | [mobile.md](docs/mobile.md) |
| Segurança | Só esta máquina por padrão, JWT, espaço de trabalho preso, SSRF bloqueado, conteúdo externo marcado (egress e livro de evidências no laço chegam no F14) | [seguranca.md](docs/seguranca.md) |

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
provedor = "anthropic"          # ou "openai-api", "openrouter", ou um de ~/.zylos/provedores.toml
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
