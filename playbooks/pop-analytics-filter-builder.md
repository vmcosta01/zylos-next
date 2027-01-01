# POP — Construir Filtros de Analytics (Procedimento Operacional Padrão)

**Versão:** 2.2
**Data:** 2026-12-15
**Playbook Relacionado:** [`pb-analytics-preset-reports.md`](./pb-analytics-preset-reports.md)
**Runbook Relacionado:** `runbooks/rb-zylos-observabilidade.md` (não há runbook dedicado de analytics; o documento de retenção é [`pop-analytics-retention-policy.md`](./pop-analytics-retention-policy.md))
**Público:** A pessoa dona do zylos (que não programa) e o próprio agente zylos que executa o procedimento
**Tempo Estimado:** 10-15 minutos

## Objetivo

Este POP padroniza a montagem de filtros reproduzíveis sobre os eventos de execução do analytics (agente, skill, sucesso, latência, custo, timestamp) para consultar, exportar e montar visões no painel **Analytics** do cockpit.

## Pré-Condições

Antes de começar, confira cada item. Se algum não passar, resolva antes de continuar.

- [ ] O gateway está de pé: rode `curl -s http://127.0.0.1:3000/api/v1/health` e veja `ok` na resposta.
- [ ] Você consegue consultar as rotas `/api/v1/analytics/*` (com o gateway local sem segredo de login, as rotas comuns atendem pelo loopback; com `ZYLOS_AUTH_SECRET` configurado, use `Authorization: Bearer <seu token>`).
- [ ] Existe ao menos um evento gravado: rode `curl -s "http://127.0.0.1:3000/api/v1/analytics/summary"` e confira que `count` é maior que 0. Se for 0, não há o que filtrar ainda (o analytics gravou nada desde a última retenção).
- [ ] Este POP cobre apenas o componente `crates/zylos-analytics`. Não misture com retenção (use `playbooks/pop-analytics-retention-policy.md`).

## Procedimento

### Passo 1: Descobrir agentes e skills disponíveis (2 minutos)

```bash
curl -s "http://127.0.0.1:3000/api/v1/analytics/dimensions"
```

**Output esperado:** um JSON com as listas de agentes e skills conhecidos, por exemplo `{"agents":["atlas"],"skills":["pdf-extract"]}`. Use exatamente esses nomes nos filtros dos passos seguintes.

**Se falhar:** confira que o gateway está no ar (pré-condição 1). Se a rota devolve lista vazia, não há eventos ainda: o resto do POP não se aplica agora.

### Passo 2: Montar o filtro e conferir o resumo (3 minutos)

Os filtros vão na query string de todas as rotas `/api/v1/analytics/*` (o `filter_from_params` em `apps/zylos-gateway/src/analytics_api.rs` monta o filtro):

| Parâmetro | Tipo | Significado |
|---|---|---|
| `since` | epoch em segundos | início inclusivo |
| `until` | epoch em segundos | fim exclusivo |
| `agents` | lista `a,b` | OU entre agentes |
| `skills` | lista `a,b` | OU entre skills |
| `success` | `true`/`false` | só sucessos / só falhas |
| `min_latency_ms` / `max_latency_ms` | número | faixa de latência (inclusiva) |
| `dim.<chave>=<valor>` | texto | dimensão custom, ex.: `dim.channel=slack` |

Filtros diferentes se combinam com **E**. Exemplo de recorte dos últimos 7 dias só de falhas da skill `pdf-extract`:

```bash
SINCE=$(( $(date +%s) - 7*86400 ))
curl -s "http://127.0.0.1:3000/api/v1/analytics/summary?since=$SINCE&skills=pdf-extract&success=false"
```

**Output esperado:** um JSON com `count`, taxa de sucesso, latência e custo do recorte, além de `meta.description` (por exemplo, `desde 2026-12-08 00:00 UTC · skills [pdf-extract] ·...`). Confira que a descrição é exatamente o recorte que você quer.

**Se falhar:** um filtro inválido (como `success=talvez` ou `dim.a'b=x`) devolve HTTP 400 com a mensagem do problema. Corrija o parâmetro e repita.

### Passo 3: Aplicar o filtro às visões (3 minutos)

```bash
curl -s "http://127.0.0.1:3000/api/v1/analytics/timeseries?since=$SINCE&skills=pdf-extract&granularity=hourly"
curl -s "http://127.0.0.1:3000/api/v1/analytics/breakdown?since=$SINCE&by=agent&skills=pdf-extract"
curl -s "http://127.0.0.1:3000/api/v1/analytics/heatmap?since=$SINCE&agents=atlas"
```

**Output esperado:** cada rota devolve JSON com os dados do mesmo recorte: série temporal por bucket (`hourly|daily|weekly|monthly`), agregação por agente ou skill, e a matriz 7×24 (dia da semana × hora UTC) do heatmap.

**Se falhar:** valor de `granularity` ou `by` fora da lista aceita devolve HTTP 400. Use só os valores da tabela acima.

### Passo 4: Exportar o recorte (2 minutos)

```bash
curl -s "http://127.0.0.1:3000/api/v1/analytics/export?kind=events&format=csv&since=$SINCE&skills=pdf-extract"
```

**Output esperado:** um CSV (RFC 4180) com linhas de metadata no topo começadas por `#` (título, filtro, gerado em, total de linhas) e depois os dados. `kind` aceita `events|timeseries|breakdown`.

**Se falhar:** `kind` ou `format` inválidos devolvem HTTP 400. Corrija e repita.

### Passo 5: Usar o recorte nos relatórios prontos (2 minutos)

```bash
curl -s "http://127.0.0.1:3000/api/v1/analytics/reports"
curl -s "http://127.0.0.1:3000/api/v1/analytics/reports/weekly_bot_performance?format=json"
```

**Output esperado:** a lista de presets (`weekly_bot_performance`, `monthly_cost_analysis`, `skill_evolution_summary`) e o relatório gerado em `json`, `csv` ou `pdf`.

**Se falhar:** id de preset inexistente devolve erro HTTP. Use um id da lista do primeiro comando.

## Validação Pós-Execução

- [ ] `meta.description` de cada consulta corresponde ao recorte desejado.
- [ ] `summary.count` é maior que 0 (senão o painel mostra estado *Empty*).
- [ ] Filtro propositalmente inválido (ex.: `success=talvez`) devolve HTTP 400 — confere que a validação está ativa.
- [ ] O CSV exportado abre na planilha com as linhas `#` de metadata no topo e nenhuma célula executável (células iniciadas por `= + - @` recebem prefixo `'` automaticamente).
- [ ] Nenhum comando do procedimento alterou dados: este POP é só de consulta (o `POST /analytics/events` de ingestão fica fora dele).

## Rollback

**Quando acionar:** se depois de montar um recorte ou export o filtro estiver errado (período, agente ou skill trocado) e os dados forem usados em decisão (por exemplo, propor uma evolução de skill com base nisso).

Passos:

1. Refaça a consulta com o filtro corrigido (Passo 2) e confira o `meta.description` novo.
2. Regenere o export ou o relatório com o recorte certo (Passos 4 e 5) e descarte a versão anterior.
3. Nada no banco é alterado por este POP: não há o que reverter no SQLite. O rollback é só substituir o artefato (CSV, PDF, visão) pelo regenerado.

Validação pós-rollback: rode a consulta do Passo 2 e confira que `meta.description` e `summary.count` batem com o recorte corrigido.

**Notificação:** anote no seu registro de uso o motivo da correção, para o caso de o mesmo filtro errado se repetir.

## Quando NÃO Usar Este POP

- Configurar ou aplicar a política de retenção do analytics → use [`pop-analytics-retention-policy.md`](./pop-analytics-retention-policy.md).
- Depurar falha de execução com replay determinístico dos eventos → use o crate `crates/zylos-regressao` (casos herméticos), não filtros de analytics.
- Ingerir eventos manualmente no banco (`POST /api/v1/analytics/events`) → isso é operação de escrita, fora do escopo deste POP de consulta.
- Procedimento transversal a vários componentes (gateway, sandbox, cofre juntos) → escreva um SOP em `playbooks/sop-*.md` (não existe ainda um SOP para analytics).

## Componentes

- `crates/zylos-analytics` — o crate inteiro (eventos, filtros, agregações, export, relatórios).
- `crates/zylos-analytics/src/filter.rs` — o `Filter`, `validate_dim_key`, `describe`, `rollup_compatible`.
- `crates/zylos-analytics/src/aggregations.rs` — `summary`, `aggregate`, `breakdown`, `heatmap` e `aggregate_with_predicate`.
- `crates/zylos-analytics/src/export.rs` — export CSV/PDF com metadata.
- `crates/zylos-analytics/src/reports.rs` — os três presets de relatório.
- `apps/zylos-gateway/src/analytics_api.rs` — as rotas `/api/v1/analytics/*` e o `AnalyticsHandle` (`ZYLOS_ANALYTICS_DB`, `ZYLOS_ANALYTICS_RETENTION_DAYS`).

## Desempenho (medido)

- Filtros só de **período/agente/skill** usam o rollup horário (`rollup_hourly`): agente+skill+7d em **3,3 ms** com 1,02 M eventos [medido, `cargo run --release -p zylos-analytics --example analytics_bench`].
- Filtros com **`success`, latência ou `dim.*`** obrigam varredura dos eventos brutos: `dim.channel=slack` em 30d levou **3328 ms**; latência > 5000 ms, **685 ms** [medido, mesmo benchmark]. Para ficar rápido, estreite o período (`since`) ou combine com agente/skill.

## Referências

- `apps/zylos-gateway/src/analytics_api.rs` — tabela completa de rotas e parâmetros.
- `crates/zylos-analytics/src/filter.rs` — semântica exata de cada campo do filtro.
- `crates/zylos-analytics/src/reports.rs` — presets e formatos de saída.
- [`pop-analytics-retention-policy.md`](./pop-analytics-retention-policy.md) — o procedimento de retenção citado pelo código (`crates/zylos-analytics/src/retention.rs`).

## Ver também


