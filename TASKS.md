# Quadro de tarefas do zylos-next

Este arquivo só aponta. Ele não repete status, para não envelhecer sozinho.

| Pergunta | Onde está a resposta |
|---|---|
| O que já foi feito, testado e aceito? | [docs/TRACKRECORD.md](docs/TRACKRECORD.md): uma linha por item, com status, PR e prova |
| O que entrou nos PRs que ainda não estão no master? | [docs/trackrecord.d/](docs/trackrecord.d/README.md): um arquivo por PR |
| O que falta fazer e em que ordem? | [docs/PLANO-100.md](docs/PLANO-100.md): as fases com itens numerados |
| Que runbook, playbook, POP, POT ou SOAR explica um item? | [docs/deriva/documentos-por-item.txt](docs/deriva/documentos-por-item.txt) |
| O que cada fase entregou e deixou aberto? | [docs/handoffs/](docs/handoffs/) |

O que confere isto no CI: `cargo xtask trackrecord` (as linhas e o resumo do TRACKRECORD) e
`cargo xtask documentos` (cada item com código tem documento). O quadro antigo, parado em 2026-12-01, está
em [docs/historico/TASKS-2026-12-01.md](docs/historico/TASKS-2026-12-01.md).
