# Primeiro agente em 5 minutos

Este guia sobe o gateway, cria um bot que usa ferramentas e acompanha a execução ao vivo.
Precisa de Rust estável e de uma chave de um provedor (Anthropic, OpenAI, OpenRouter ou qualquer
serviço no formato OpenAI, como Ollama ou LM Studio).

## 1. Subir o gateway (1 minuto)

```bash
git clone https://github.com/vmcosta01/zylos-next.git && cd zylos-next
cargo install --path apps/zylos-gateway --locked
cargo install --path apps/zylos-cli --locked
zylos-gateway            # escuta em 127.0.0.1:3000
```

Em outro terminal: `curl http://127.0.0.1:3000/gateway/health`.

Sem Rust, use Docker: `docker compose up zylos-gateway` (veja [DEPLOYMENT.md](DEPLOYMENT.md)).

## 2. Dar a chave (30 segundos)

O Zylos procura a chave no ambiente ou no `.env` da pasta do Hermes (`HERMES_HOME`):

```bash
export ANTHROPIC_API_KEY=...     # ou OPENAI_API_KEY, OPENROUTER_API_KEY
```

Para um modelo local não precisa de chave nem de arquivo: as fichas `ollama`
(`http://localhost:11434/v1`), `lmstudio`, `vllm`, `llamacpp`, `jan` e `localai` já vêm de
fábrica, sem chave. Use `provedor = "ollama"` no bot. Para um Ollama em outro computador da
casa, deixe o assistente achar e gravar a ficha:

```bash
zylos-cli provedores descobrir --rede --adicionar
```

Detalhes (rede interna, modelos sem chamada de ferramentas, fichas de nuvem) em
[provedores-locais.md](provedores-locais.md).

## 3. Criar o bot (1 minuto)

Um bot é uma pasta em `~/.zylos/bots/<nome>/` com `bot.toml` e `ALMA.md`:

```bash
mkdir -p ~/.zylos/bots/pesquisador
cat > ~/.zylos/bots/pesquisador/bot.toml <<'TOML'
provedor = "anthropic"            # ou "openai-api", "openrouter", "ollama"
modelo = "escolha-um-modelo"      # o nome do modelo no provedor

[ferramentas]
permitidas = ["web.*", "arquivos.*", "matematica.*", "grafico.*", "plano.*"]

[limites]
max_passos = 30
max_custo_usd = 0.50
TOML
echo "Você pesquisa na web, cita as fontes e responde em português." > ~/.zylos/bots/pesquisador/ALMA.md
```

`zylos-cli provedores modelos anthropic` lista os modelos que a chave enxerga. A busca web usa
um SearXNG em `ZYLOS_SEARXNG_URL` (padrão `http://127.0.0.1:8888`, com o formato `json`
ligado) e, se houver, `BRAVE_API_KEY`, `TAVILY_API_KEY` ou `EXA_API_KEY`.

## 4. Pedir uma tarefa (1 minuto)

```bash
curl -s -X POST http://127.0.0.1:3000/api/v1/bots/pesquisador/executar \
  -H 'content-type: application/json' \
  -d '{"tarefa": "Compare o preço médio do litro de gasolina em três capitais e faça um gráfico."}'
# {"execucao_id": "…"}
```

Acompanhe ao vivo (é o mesmo stream que o cockpit usa, no protocolo AG-UI):

```bash
curl -N http://127.0.0.1:3000/api/v1/execucoes/<execucao_id>/eventos
```

Ou veja o resultado e o rastro:

```bash
curl -s http://127.0.0.1:3000/api/v1/execucoes/<execucao_id>          # resposta, passos e custo
curl -s http://127.0.0.1:3000/api/v1/execucoes/<execucao_id>/rastro   # spans no padrão OpenTelemetry
zylos-cli custo --desde 7d
```

## 5. Abrir o cockpit (1 minuto)

```bash
cargo install trunk && cd apps/zylos-cockpit && trunk serve --port 8080
```

Abra `http://127.0.0.1:8080`. A aba **Execuções** mostra o pensamento, as ferramentas, os
pedidos de aprovação e os gráficos ao vivo, e o rastro e o custo de cada execução. Os rastros
já abertos continuam legíveis sem rede (o cockpit é um PWA).

## O que chegou há pouco

<!-- novidades:inicio (gerado de docs/NOVIDADES.md) -->
- **2026-12-23** Contratos em Word: ler marcas de revisão, comparar duas versões e devolver o arquivo com as alterações marcadas (`zylos contrato`).
- **2026-12-23** Prazo judicial lido da intimação e conferência da peça antes de protocolar.
- **2026-12-22** [Code mode](codigo-modo.md) visível desde a primeira volta em bots com muitas ferramentas.
- **2026-12-19** [Sala de reunião](sala-de-reuniao.md) própria, com ata, legendas e cifra de ponta a ponta.
- **2026-12-15** [Google Workspace](google-workspace.md) pelos servidores MCP oficiais, com um login só e aprovação para tudo que escreve.
- **2026-12-07** [Mods](mods.md): pacotes pequenos em wasm que mudam o comportamento e a tela, com permissão pedida uma a uma.
- **2026-12-06** [Agentes externos](acp.md): um bot delega para Claude Code, Codex e outros, e os editores usam o zylos pelo ACP; entre máquinas, [A2A](a2a.md).
- **2026-12-04** O zylos cuida dos próprios PRs: [fila em lotes](fila-de-prs.md), conflitos e CI, e só junta com o sim de uma pessoa.
- **2026-12-03** O daemon vira serviço do sistema, liga com o computador e levanta o gateway quando ele cai.
- **2026-12-02** Resposta a incidentes (SOAR): o playbook é um fluxo com gatilho de incidente.
<!-- novidades:fim -->

## Próximos passos

- Aprovação humana e limites: [agente.md](agente.md).
- Todas as ferramentas: [ferramentas.md](ferramentas.md).
- Documentos e memória por significado: [documentos.md](documentos.md).
- Rastrear sites: [rastreador.md](rastreador.md). Fluxos visuais: [fluxos.md](fluxos.md).
- Equipes de bots: [empresa.md](empresa.md). Telegram e webhooks: [canais.md](canais.md).
- Testes de app Android: [mobile.md](mobile.md).
- Antes de expor o gateway na rede: [seguranca.md](seguranca.md).
