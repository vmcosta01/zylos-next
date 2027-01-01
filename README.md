# Zylos-Next

Plataforma de agentes em Rust: gateway HTTP (Axum), cockpit web (Leptos), daemon, CLI e app desktop (Tauri), com aprovação humana, egress, livro de evidências, sandbox WASM/Docker e integrações SaaS.

[![CI](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml/badge.svg?branch=master)](https://github.com/vmcosta01/zylos-next/actions/workflows/ci.yml)

> **Versão 1.0 (29/11/2026).** O agente funciona de ponta a ponta: pensa, usa ferramentas de verdade, para para pedir aprovação, sobrevive a uma queda, deixa rastro com custo e pode ser avaliado. Nem tudo está pronto: a tabela abaixo diz o que é estável, o que é beta e o que ainda é experimental. O que mudou está no [CHANGELOG.md](CHANGELOG.md); o plano em curso (2.0), em [docs/PLANO-100.md](docs/PLANO-100.md), com o andamento em [docs/TRACKRECORD.md](docs/TRACKRECORD.md). Toda a documentação, por seção, está em [docs/INDICE.md](docs/INDICE.md).

## O que funciona e o que é experimental

<!-- estado:inicio (gerado de docs/estado.toml) -->
| Área | Estado | Observação | Próximo passo |
|---|---|---|---|
| Laço do agente | 🟢 estável | Ferramentas, limites de passos, tempo e custo, aprovação, plano, subagentes, compactação e modelo reserva | — |
| Execução durável | 🟢 estável | Checkpoint em SQLite a cada passo; testes de caos com kill -9 em 5 pontos sem efeito repetido | — |
| Ao vivo (AG-UI) | 🟢 estável | SSE com todos os tipos de evento, conferido com o cliente oficial do AG-UI | — |
| Ferramentas nativas | 🟢 estável | Arquivos, web, navegador, git/PR, memória, documentos, gráficos, Android | — |
| Execução de código | 🟢 estável | Docker, Podman, WSL, sandbox nativo do sistema ou WASM: sem Docker também executa | — |
| MCP | 🟢 estável | Cliente e servidor, por stdio e HTTP, com OAuth e aprovação de quem usa | — |
| Governança (egress e livro de evidências) | 🟢 estável | Toda chamada passa pelo egress e fica no livro de evidências, gravado em disco | — |
| Aprovação | 🟢 estável | Uma caixa só para o cockpit, a CLI, o Telegram e o app de mesa | — |
| Vários usuários (tenants) | 🟢 estável | Execuções, memória, documentos e cofre separados por tenant; toda rota pede a identidade | — |
| Rastro, custo e avaliação | 🟢 estável | Spans GenAI, OTLP, custos, datasets, A/B e otimizador de prompt | — |
| Rastreador de sites | 🟡 beta | BFS/DFS, robots, sitemap, cache e área logada com senha do cofre; sites que bloqueiam robôs ainda falham | F69 do [plano](docs/PLANO-100.md) |
| Documentos (RAG) | 🟡 beta | Busca híbrida com modelo semântico local e reordenador; uns 6 s por consulta em processador sem AVX-512 (EPYC 7763, 22.9) | 74.11 do [plano](docs/PLANO-100.md) |
| Fluxos visuais | 🟢 estável | Editor, versões, webhook, agenda, importação do langflow | — |
| Projetos e empresa de bots | 🟡 beta | Coordenador, conversas por tarefa, organograma, metas, orçamento e 31 personas; telas novas ainda em teste de uso | F31 do [plano](docs/PLANO-100.md) |
| Canais | 🟡 beta | Telegram, Discord e WhatsApp nativos; os demais por webhook genérico | F25 do [plano](docs/PLANO-100.md) |
| SOAR | 🟢 estável | Playbook é um fluxo com gatilho de incidente, com aprovação e egress | — |
| Evolução dos bots | 🟡 beta | Aprende com as execuções, propõe mudanças e desfaz; medição com modelo real em andamento | F33 do [plano](docs/PLANO-100.md) |
| PRs cuidados pelo zylos | 🟡 beta | Fila em lotes, conflitos, CI e revisão por outro modelo; só junta com o sim de uma pessoa | F37 do [plano](docs/PLANO-100.md) |
| Mods | 🟡 beta | Pacotes wasm com permissão, tela em JSON desenhada pelo cockpit | F41 do [plano](docs/PLANO-100.md) |
| Jurídico | 🟡 beta | Prazos, citações, DJEN, peças e contratos em Word; parte espera conferência com casos reais | F66 do [plano](docs/PLANO-100.md) |
| Sala de reunião | 🟡 beta | Vídeo, ata, legendas e cifra de ponta a ponta; falta uso com várias pessoas | F49 do [plano](docs/PLANO-100.md) |
| Cockpit web | 🟡 beta | Todas as abas ligadas ao gateway; layout de celular e telas de projeto em andamento | F31 do [plano](docs/PLANO-100.md) |
| App desktop | 🟡 beta | O mesmo cockpit com bandeja, notificações, atualização e controle do computador; instalador de macOS sem assinatura | F19 do [plano](docs/PLANO-100.md) |
| Daemon | 🟢 estável | Serviço do sistema que levanta o gateway quando ele cai; F20 toda provada e auditada (evals/audits/f20-audit.md, 2027-01-01) | — |
| Imagem Docker | 🟢 estável | Sobe a API e o cockpit na mesma porta, com os dados num volume | — |
| Provedores locais | 🟢 estável | Ollama, LM Studio e outros achados sozinhos, sem chave | — |
| Agentes de código, ACP e A2A | 🟡 beta | Delega para Claude Code e Codex, ACP nas duas direções e A2A; falta conferir com cada editor | F27 do [plano](docs/PLANO-100.md) |
| Celular | 🟠 experimental | Bots mexem num Android pela rede e aprovação pelo celular; o app próprio ainda não saiu | F29 do [plano](docs/PLANO-100.md) |
| Motor local próprio | 🟠 experimental | Medições e formato prontos; ainda não substitui um provedor | F68 do [plano](docs/PLANO-100.md) |
| Testes de app iOS | ⚪ adiado | Só Android | 29.G3 do [plano](docs/PLANO-100.md) |
<!-- estado:fim -->

Exemplos de uso como biblioteca, que compilam e rodam no CI: [examples/](examples/README.md).

**Comece por aqui:** [primeiro agente em 5 minutos](docs/primeiro-agente.md).

## Novidades

<!-- novidades:inicio (gerado de docs/NOVIDADES.md) -->
- **2026-12-23** Contratos em Word: ler marcas de revisão, comparar duas versões e devolver o arquivo com as alterações marcadas (`zylos contrato`).
- **2026-12-23** Prazo judicial lido da intimação e conferência da peça antes de protocolar.
- **2026-12-22** [Code mode](docs/codigo-modo.md) visível desde a primeira volta em bots com muitas ferramentas.
- **2026-12-19** [Sala de reunião](docs/sala-de-reuniao.md) própria, com ata, legendas e cifra de ponta a ponta.
- **2026-12-15** [Google Workspace](docs/google-workspace.md) pelos servidores MCP oficiais, com um login só e aprovação para tudo que escreve.
- **2026-12-07** [Mods](docs/mods.md): pacotes pequenos em wasm que mudam o comportamento e a tela, com permissão pedida uma a uma.
- **2026-12-06** [Agentes externos](docs/acp.md): um bot delega para Claude Code, Codex e outros, e os editores usam o zylos pelo ACP; entre máquinas, [A2A](docs/a2a.md).
- **2026-12-04** O zylos cuida dos próprios PRs: [fila em lotes](docs/fila-de-prs.md), conflitos e CI, e só junta com o sim de uma pessoa.
- **2026-12-03** O daemon vira serviço do sistema, liga com o computador e levanta o gateway quando ele cai.
- **2026-12-02** Resposta a incidentes (SOAR): o playbook é um fluxo com gatilho de incidente.
<!-- novidades:fim -->

Todas em [docs/NOVIDADES.md](docs/NOVIDADES.md).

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
