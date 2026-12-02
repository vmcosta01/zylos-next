# zylos-evolucao

F33, trilha A: o zylos aprende sozinho, com registro, limite de gasto e volta atrás.

| Módulo | Tarefa | O que faz |
|---|---|---|
| `conhecimento` | 33.1 | Repositório git em `~/.zylos/conhecimento/` com as camadas `bruto/`, `wiki/`, `memoria/`, `skills/` e `arquivo/`. Cada mudança é um commit com metadados (`zylos: {json}`). Não existe apagar; arquivar é mover. `desfazer` e `desfazer_automaticas` usam `git revert`. |
| `autonomia` | 33.8 | Nível 0 (observa), 1 (sozinho, com resumo diário), 2 (pede) e o piso (cofre, políticas, orçamentos e apagar: nunca). |
| `orcamento` | 33.8 | Teto diário de US$ 0,30 por reserva: reserva o máximo da chamada, confirma o real. Ao bater o teto, recusa e avisa uma vez. |
| `curador` | 33.3 | Contadores `usos` (chamada) e `vistas` (leitura). Só mexe nas skills que a evolução escreveu. 14 dias sem uso: parada; 30 dias sem uso e sem vista: arquivada. Roda ocioso (2 h) e no máximo a cada 7 dias. |
| `resumo` | 33.7 | Resumo diário do que mudou sozinho, do que foi aprovado e desfeito, propostas pendentes e gasto. |
| `evolucao` | — | A porta única: `Evolucao::propor(acao, mudanca)` decide, grava, registra no livro de evidências (F14) ou guarda proposta. |

O estado que muda a todo instante (orçamento, contadores, propostas) e o `heldout` do portão
ficam em `~/.zylos/evolucao/`, fora da área gravável do conhecimento.

Precisa do `git` instalado. As chamadas ao `git` são síncronas; num runtime assíncrono, use
`spawn_blocking`.

Testes: `cargo test -p zylos-evolucao` (usa git de verdade numa pasta temporária).
