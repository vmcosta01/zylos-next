# Changelog

Formato baseado em [Keep a Changelog](https://keepachangelog.com/pt-BR/1.1.0/); versões no
[SemVer](https://semver.org/lang/pt-BR/).

## [Não lançado]

Ainda sem versão nova. O que entrou desde a 1.0.0, com data, está em [docs/NOVIDADES.md](docs/NOVIDADES.md); item por item, em
[docs/TRACKRECORD.md](docs/TRACKRECORD.md).

## [1.0.0] - 2026-11-29

A primeira versão em que o agente funciona de ponta a ponta: pensa, usa ferramentas de
verdade, para para pedir aprovação, sobrevive a uma queda, deixa rastro com custo e pode ser
avaliado. O plano seguido foi o [docs/PLANO.md](docs/PLANO.md) (fases F0 a F12).

### Motor do agente (F1, F4, F6)
- Laço pensar → ferramenta → observar com limites de passos, tempo ativo e custo; detecção
  de repetição; corte de resultado grande; compactação do contexto (com resumo por modelo
  barato em `[modelos] resumo`); chamadas de leitura em paralelo; repetição de 429/5xx.
- Línguas OpenAI e Anthropic (com `cache_control`), provedores extras em `provedores.toml` e
  `[modelos] reserva`: quando o provedor cai, a volta segue no próximo modelo.
- Execução durável em SQLite: checkpoint por passo, restauração na subida, efeitos nunca
  repetidos sozinhos, `bifurcar` a partir de qualquer passo.
- Plano da execução (`plano.*`), subagentes de verdade (`agente.delegar`, em paralelo, com
  orçamento dividido) e orquestrador/DAG com nós de agente, ferramenta e condição.

### Ferramentas (F2, F6, F10, F11)
- Contrato com efeito declarado (leitura, rede, escrita local, escrita externa, irreversível)
  que decide a aprovação; validação por JSON Schema; aprovação por equivalência.
- Arquivos presos ao espaço de trabalho, web (`web.ler`, `web.buscar` com SearXNG, Brave,
  Tavily e Exa), código em Docker sem rede, navegador real por CDP, memória por bot,
  `humano.perguntar` (também como formulário), skills, integrações Slack/Notion/Linear.
- Cliente MCP (stdio e HTTP) e o gateway como servidor MCP.
- Modo programador e agente de código: `git.*`, `testes.rodar`, `codigo.mapa`,
  `arquivos.editar_varios`, `git.enviar`, `github.abrir_pr`.
- Documentos com busca híbrida (BM25 + vetores, RRF), memória por significado.
- Interface gerada: `grafico.criar` (Vega-Lite) e `interface.tabela`.
- Testes de app Android: `mobile.*` e fluxos YAML sem modelo (`zylos-cli mobile`, JUnit).
- Referência completa em [docs/ferramentas.md](docs/ferramentas.md), gerada do registro.

### Gateway e protocolos (F1 a F11)
- `POST /bots/:nome/executar`, `/execucoes` (listar, ver, cancelar, decidir, responder,
  bifurcar), AG-UI por SSE com replay (`/execucoes/:id/eventos`, `/agui/:bot/run`).
- Rastro com atributos GenAI do OpenTelemetry, exportação OTLP, `/custos`.
- Avaliações: datasets, critérios (exato, contém, regex, JSON Schema, juiz) e experimentos A/B.
- Rastreador de sites (`/crawl`, `web.rastrear`, `zylos-cli crawl`): BFS/DFS/melhor primeiro,
  robots, sitemap, cache condicional, retomada, extração por CSS ou LLM.
- Fluxos visuais (`/fluxos`) com versões, webhook, agenda cron e importação do langflow.
- Empresa de bots (`/empresas`): organograma, metas, quadro de tarefas, orçamento mensal,
  pulso por cron, 31 personas, votação e debate.
- Canais: Telegram (aprovação por botão) e webhook genérico com segredo.

### Cockpit
- O agente ao vivo no chat (texto, ferramentas, aprovação, perguntas, formulários, tabelas e
  gráficos), abas Execuções, Avaliações, Rastreamentos, Fluxos (editor visual), Empresas e
  Documentos; pt-BR e inglês.
- PWA: as execuções e os rastros já abertos continuam legíveis sem rede.

### Qualidade e lançamento (F0, F12)
- Simulações marcadas (feature `simulado`), CI com `-D warnings`, README honesto.
- 11 jornadas de ponta a ponta pela API HTTP (`tests/zylos-e2e/src/jornadas.rs`).
- Referência das ferramentas em `docs/ferramentas.md`, gerada do registro e conferida por teste.
- Empacotamento: workflow de release (binários, instalador Windows, imagem no GHCR, Helm).
- Benchmarks reproduzíveis em [docs/benchmarks/](docs/benchmarks/README.md): extração de
  texto contra o crawl4AI e laço do agente contra o LangGraph.
- O gateway liga `TCP_NODELAY`: cada evento do stream esperava cerca de 40 ms pelo ACK
  atrasado do TCP (achado no benchmark do laço do agente).
- Guias: [primeiro agente em 5 minutos](docs/primeiro-agente.md),
  [segurança para operadores](docs/seguranca.md).

### Ficou para depois
- Renderização no servidor (SSR) do cockpit: hoje ele é um app WASM no navegador.
- iOS nos testes de app móvel; clientes nativos de Discord, WhatsApp e Feishu (hoje pelo webhook).
- Otimizador de prompt e minerador de skills sobre rastros; sessões com login no rastreador.

## [0.1.0]

Base anterior ao plano: gateway, cockpit, daemon, CLI, app desktop, aprovação humana,
egress, livro de evidências, sentinel, SOAR, integrações e relay remoto.
