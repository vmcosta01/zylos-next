---
name: aiops-observability
description: "Vigiar o próprio zylos: medidas, alertas, registros, causa e aviso."
version: 2.0.0
author: Victor M. Costa, Hermes Agent
origem: hermes-agent/skills/software-development (portada para o zylos em 2026-12-01)
license: MIT
platforms: [linux, macos, windows]
metadata:
  zylos:
    tags: [aiops, observability, monitoring, metrics, zylos-next]
    related_skills: [soar-orchestration, runbook-builder]
---

# Vigiar o próprio zylos

## Visão geral
O zylos roda no computador de uma pessoa: não há Grafana, Prometheus, Loki nem plantão. Quem mede é o Sentinel, quem acha a causa e avisa é o
agente em `apps/zylos-gateway/src/aiops.rs`, e quem reinicia um gateway travado é o daemon.

## Quando usar
- Criar ou ajustar regra de alerta do Sentinel.
- Ensinar ao agente uma causa nova.
- Descobrir por que o zylos ficou lento, parou ou avisou demais.

Para playbook SOAR, use `soar-orchestration`; para runbook, `runbook-builder`.

## Procedimento
1. **Leia** `runbooks/sentinel-aiops.md` (o que existe) e `runbooks/rb-sentinel-threshold-tuning.md` (limites).
2. **Olhe o que já há** antes de medir coisa nova: `GET /health/detalhada`, `GET /api/v1/sentinel/metrics`, `<dados>/avisos-do-sistema.jsonl`, `zylos-cli doutor`.
3. **Regra nova:** um limite tirado do uso normal, severidade e intervalo entre avisos. De fábrica, regra só avisa.
4. **Causa nova:** uma linha em `PADROES`, com o trecho do erro, a causa e o que fazer em português simples, e se reiniciar ajuda. O teste usa o texto de um erro real.
5. **Registro:** use `tracing::warn!` ou `error!` no que a pessoa precisa saber. Chave e texto de conversa não entram.
6. **Conserto:** só reiniciar, e com o sim da pessoa.

## Erros comuns
- Alertar sobre o que passa sozinho (internet, limite de uso, memória por um instante): a pessoa para de ler os avisos.
- Tratar rotina que nunca rodou como falha: numa instalação nova todas estão assim.
- Medida sem fonte valendo zero: ela deve ficar ausente.

## No zylos
- **Onde o resultado mora:** `EVALUATION.md`, `runbooks/sentinel-aiops.md` e `docs/soar/`.
- **Como o bot carrega:** `skills.listar` mostra o nome e a descrição; `skills.ler aiops-observability` traz estas instruções. A pasta `skills/` do repositório é lida sem reiniciar.
- **Índice e links:** todo documento novo entra em [docs/INDICE.md](../../docs/INDICE.md) (`cargo xtask indice`) e passa pela checagem de links (`cargo xtask links`, também rodada por `cargo test -p xtask`).
- **Manifesto:** [docs/CONCEITOS-DESENVOLVIMENTO-IA.md](../../docs/CONCEITOS-DESENVOLVIMENTO-IA.md) e a tabela de gatilhos em [AGENTS.md](../../AGENTS.md).

## Conferência
`cargo test -p zylos-sentinel`, `cargo test -p zylos-gateway --lib aiops` e `cargo test -p zylos-gateway --test soar_api` passam. Com o zylos ligado, provoque o problema e confira o aviso.
