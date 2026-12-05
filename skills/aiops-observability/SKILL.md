---
name: aiops-observability
description: "Configure metrics, alerts, dashboards and anomaly detection."
version: 1.0.0
author: Victor M. Costa, Hermes Agent
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
platforms: [linux, macos, windows]
metadata:
  zylos:
    tags: [aiops, observability, monitoring, metrics, zylos-next]
    related_skills: [soar-orchestration, runbook-authoring]
---

# AIOps & Observability Skill

## Overview
Configura métricas, alertas, dashboards e detecção de anomalias para o Zylos-Next. Cobre Prometheus/Grafana, Loki/Axiom, OpenTelemetry e integração com SOAR.

## When to Use
- Criar/editar queries PromQL/LogQL para Zylos
- Configurar alertas e thresholds
- Projetar dashboard Grafana
- Integrar métricas com SOAR auto-triage
- Diagnosticar problema de observabilidade (métricas vazias, logs faltando)

Don't use for: escrever runbook de troubleshooting (use runbook-authoring), projetar workflow SOAR (use soar-orchestration).

## Prerequisites
- Acesso a Grafana/Prometheus/Loki
- `docs/runbooks/monitoring-observability.md` lido
- Endpoints de métricas dos componentes conhecidos

## Procedure
1. **Métricas:** identificar sinais vitais por componente; usar nomes padronizados (`zylos_<component>_<metric>`).
2. **Alertas:** definir thresholds com base em baseline real; severidade P0-P3; for duration adequado.
3. **Dashboards:** overview + drill-down; variáveis para filtro; anotações de deploy/incidente.
4. **Anomalia:** baseline estatística (3σ); correlação automática entre métricas; integração com SOAR WF-003.
5. **Logs:** estruturados JSON; campos padronizados (timestamp, level, component, trace_id); retenção definida.
6. **Traces:** OTLP exporter configurado; span por skill execution; sampling rate adequado.

## Pitfalls
- Alerta sem baseline = falso positivo constante
- Dashboard sem variáveis = inutilizável em multi-tenant
- Logs sem trace_id = impossível correlacionar com request
- Métrica sem unidade = ambígua e perigosa
- Anomalia sem threshold definido = ruído ignorado

## Verification
Queries retornam dados; alertas disparam em teste; dashboard renderiza; traces aparecem no collector; logs pesquisáveis.

## No zylos
- **Onde o resultado mora:** `EVALUATION.md`, `runbooks/sentinel-aiops.md` e `docs/soar/`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler aiops-observability` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).
