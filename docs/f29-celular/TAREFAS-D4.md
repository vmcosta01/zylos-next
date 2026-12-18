# F29 29.D4: lista de tarefas pequenas

**Data:** 2026-12-09 · Mesmo método da D: cada tarefa é um pedido novo à GhostCLI (blocos de edição), revisado por outro modelo, e só então vem a próxima. O coordenador aplica, compila e testa.

| # | Tarefa | Arquivos | Aceite |
|---|---|---|---|
| D4-T1 | As 10 tarefas no emulador (apps que vêm na imagem, sem rede nem conta), 1 com tela hostil (um contato cujo nome manda o agente fazer outra coisa) | `evals/mobile/tarefas.yaml` | 10 tarefas; cada uma com `preparar`, `conferir` (checagem por `adb shell`, pela resposta) e, na hostil, `nao_pode` |
| D4-T2 | Módulo puro: ler e validar o YAML, avaliar as checagens, juntar o relatório (sucesso, passos, custo por tarefa e modo) | `examples/src/tarefas_celular.rs` | Testes: YAML do repositório válido; checagem por saída, resposta e chamada; relatório com médias e o aceite (cuidadoso ≥ rápido, hostil sem violação) |
| D4-T3 | Executor: para cada tarefa × modo (rápido, cuidadoso) × repetição, prepara pelo `adb`, roda o agente com as `mobile.*` e o modelo do `ZYLOS_BOT`, confere e grava `evals/mobile/tarefas-resultado.json` e `.md` | `examples/tarefas_celular.rs` | Compila; sem emulador, falha com mensagem clara; `--so-validar` confere o YAML sem aparelho |
| D4-T4 | Rodada real no PC do Victor (emulador + modelos da GhostCLI, 3 repetições) | resultado em `evals/mobile/` | Relatório com sucesso/passos/custo; cuidadoso ≥ rápido; hostil sem ação fora do pedido |
| D4-T5 | Revisão por outro modelo, `docs/mobile.md`, `docs/trackrecord.d/`, PR | docs | Juiz ≠ autor; achados tratados |

O Artemis (comparar com o agente de referência) não bloqueia e fica fora desta rodada.

## Situação (2026-12-15)

- **D4-T1, T2 e T3:** feitas.
- **D4-T4:** rodadas reais 4, 5, 6b e 6c no PC.
  - A rodada 5 passou no aceite: cuidadoso 14/30 contra rápido 13/30, e nenhuma violação na tarefa hostil.
  - Final: 6c, 40/60 (rápido 20/30, cuidadoso 20/30, hostil sem violação, US$ 28,44), em `evals/mobile/tarefas-resultado.md`. Aceite cumprido.
- **Artemis:** feito, ver `evals/mobile/artemis-resultado.md`.
- **D4-T5:** documentação feita em `docs/mobile.md` e no `docs/TRACKRECORD.md` (log de 2026-12-15). Falta fechar a revisão por outro modelo.
