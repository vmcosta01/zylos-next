# Rastreador de sites (F7)

Crate `zylos-rastreador`, usado de três jeitos:

- **Serviço**: `POST /api/v1/crawl` no gateway, com progresso por SSE.
- **Ferramenta do agente**: `web.rastrear`, que grava as páginas em `rastreio/<host>/` no espaço de trabalho.
- **CLI**: `zylos-cli crawl <url> --profundidade 2 --saida pasta/`, que roda na própria máquina, sem gateway.

## O que faz

- **Modos**:
  - `bfs` (padrão).
  - `dfs`.
  - `melhor`: os links mais parecidos com a `consulta` vão na frente.
- **Filtros e limites**:
  - `profundidade` (até 20) e `max_paginas` (até 5000).
  - `mesmo_dominio` (padrão: sim).
  - `incluir`/`excluir` por glob de URL: `*` dentro de um segmento, `**` qualquer coisa.
  - `regex`.
  - Links para arquivos que não são página (imagens, pdf, zip, css, js) ficam de fora.
- **Regras do site**:
  - Respeita `robots.txt`, inclusive o `Crawl-delay`.
  - `sitemap: true` lê `sitemap.xml` e os listados no `robots.txt`, incluindo índices de sitemap.
  - `por_segundo` limita as requisições por domínio, e `paralelo` limita as buscas ao mesmo tempo.
- **Saídas por página**:
  - Markdown limpo do conteúdo principal, com os links numerados.
  - Links internos e externos.
  - Imagens com texto alternativo.
  - Tabelas.
  - Metadados: OpenGraph, Twitter, `description`, `canonical`, `lang`.
  - JSON-LD.
  - Com `consulta`, o Markdown **ajustado**: só os parágrafos sobre o assunto, por BM25.
- **Extração estruturada**:
  - `{"tipo": "seletores", "base": "div.produto", "campos": {"nome": {"seletor": ".nome"}, "link": {"seletor": "a", "atributo": "href"}}}` usa CSS e nenhum LLM.
  - `{"tipo": "llm", "esquema": {...JSON Schema...}, "bot": "extrator"}` usa o modelo de um bot. A resposta é validada contra o esquema e, se falhar, volta ao modelo com os erros, até 3 tentativas. Sem `bot`, vale `ZYLOS_RASTREIO_BOT`.
- **Páginas que precisam de JavaScript**: a heurística olha para pouco texto, raiz vazia de framework, `<noscript>` e muitos scripts com o corpo vazio. Essas páginas são abertas no navegador do F2 quando há um Chrome disponível.
- **Cache condicional**: guarda ETag e Last-Modified de cada URL. Na próxima vez manda `If-None-Match` e `If-Modified-Since`; um 304 reaproveita a cópia salva e conta em `do_cache`.
- **Retomada**: o estado (fila e URLs vistas) e cada página vão para o disco antes da próxima. Se o gateway cair no meio, o rastreamento continua sozinho quando ele sobe, sem buscar de novo o que já leu. Na CLI, use `--retomar <id>`.
- **Segurança**: os mesmos bloqueios de SSRF do `web.ler` valem aqui (endereços internos e metadados de nuvem), verificados a cada redirecionamento.

## API

| Rota | O que faz |
|---|---|
| `POST /api/v1/crawl` | Corpo `{url, modo?, profundidade?, max_paginas?, consulta?, incluir?, excluir?, regex?, sitemap?, por_segundo?, paralelo?, extracao?}`. Responde `202 {crawl_id}`. |
| `GET /api/v1/crawl` | Lista os rastreamentos. |
| `GET /api/v1/crawl/:id?desde=1&limite=50` | Progresso e as páginas. |
| `GET /api/v1/crawl/:id/eventos` | SSE com `estado`, `inicio`, `sitemap`, `pagina`, `erro` e `fim`. |
| `POST /api/v1/crawl/:id/cancelar` | Cancela o rastreamento. |

Os rastreamentos ficam em `ZYLOS_RASTREIOS_DIR` (padrão `~/.zylos/rastreios`). No cockpit, a aba **Rastreamentos** começa um rastreamento, acompanha o progresso e mostra cada página.

## Ainda não

- O benchmark contra o crawl4AI com 50 páginas fixas fica para o F12, junto dos outros benchmarks.
- Login com perfil persistente e credenciais do cofre ainda não existem no rastreador. Hoje o caminho é o agente usar o navegador (`navegador.*`) com o perfil de `ZYLOS_NAVEGADOR_PERFIL`.
