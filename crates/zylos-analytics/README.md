# zylos-analytics

Analytics de uso (agentes/skills): armazenamento SQLite, agregações temporais, filtros, export CSV/PDF, feedback loop de auto-melhoria, retenção e relatórios preset (Fase 11.10)

Crate responsável por coletar, armazenar e analisar eventos de execução (`agente`, `skill`, `sucesso`, `latência`, `custo`, `timestamp`).

## O que tem dentro

- `aggregations`: Agregações temporais (T11.10.1): hourly / daily / weekly / monthly, breakdowns por agente/skill, heatmap dia-da-semana × hora e resumo.
- `event`: Modelo de evento de analytics.
- `export`: Export CSV/PDF (T11.10.4).
- `feedback`: Feedback loop de auto-melhoria (T11.10.5).
- `filter`: Filtros avançados (T11.10.3): período, agente, skill, sucesso, latência, dimensões customizadas e predicado arbitrário em Rust.
- `pdf`: Writer PDF 1.4 mínimo, sem dependências (T11.10.4).
- `reports`: Relatórios preset (T11.10.7)
- `retention`: Política de retenção configurável (T11.10.6).
- `store`: Armazenamento SQLite de eventos de analytics.
- `synthetic`: Gerador determinístico de dados sintéticos (testes, demo e benchmark T11.10.8).

## Testar

```sh
cargo test -p zylos-analytics
```

## Documentos

- [POP — Construir Filtros de Analytics (Procedimento Operacional Padrão)](../../playbooks/pop-analytics-filter-builder.md)
- [PB: Analytics Dashboard e Relatórios Preset](../../playbooks/pb-analytics-preset-reports.md)
- [POP — Política de Retenção de Analytics (Procedimento Operacional Padrão)](../../playbooks/pop-analytics-retention-policy.md)
- [Runbook: Observabilidade do Zylos-Next — Saúde, Métricas, Logs e Evidências](../../runbooks/rb-zylos-observabilidade.md)
