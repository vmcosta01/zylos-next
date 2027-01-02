# zylos-evolucao

F33, trilha A: o zylos aprende sozinho, com registro, limite de gasto e volta atrás.

| Módulo | Tarefa | O que faz |
|---|---|---|
| `conhecimento` | 33.1 | Repositório git em `~/.zylos/conhecimento/` com as camadas `bruto/`, `wiki/`, `memoria/`, `skills/`, `ensaios/` e `arquivo/`. Cada mudança é um commit com metadados (`zylos: {json}`). Não existe apagar; arquivar é mover. `desfazer` e `desfazer_automaticas` usam `git revert`. |
| `autonomia` | 33.8 | Nível 0 (observa), 1 (sozinho, com resumo diário), 2 (pede) e o piso (cofre, políticas, orçamentos e apagar: nunca). |
| `orcamento` | 33.8 | Teto diário de US$ 0,30 por reserva: reserva o máximo da chamada, confirma o real. Ao bater o teto, recusa e avisa uma vez. |
| `curador` | 33.3 | Contadores `usos` (chamada) e `vistas` (leitura). Só mexe nas skills que a evolução escreveu. 14 dias sem uso: parada; 30 dias sem uso e sem vista: arquivada. Roda ocioso (2 h) e no máximo a cada 7 dias. |
| `revisor` | 33.2, 33.3 | Depois de cada execução: grava o rastro bruto; se a pessoa corrigiu, disse preferência ou a execução usou 3+ ferramentas com sucesso, chama o modelo do bot uma vez (dentro do teto) e grava memórias e, se houver, uma skill nova (nunca sobrescreve). |
| `memoria` | 33.2 | `memoria/<tenant>/memorias.md`, recusa o que parece segredo, e o trecho que entra no fim da mensagem de sistema da próxima execução. |
| `pesquisador` | 33.6 | Pauta do que o bot não soube (o revisor anota); com o zylos ocioso, busca na web, resume com o conteúdo de fora num marcador com nonce (32.1) e grava em `wiki/pesquisa/`. Falha volta com recuo até 4 h e desiste depois de 5 (32.7). |
| `portao` | 33.4 (34.18) | Laço de melhoria com portão: um módulo por vez numa superfície declarada, alvo com suporte ≥ 2, teto de edições decrescente (cosseno), teto de tokens, crítico contra regra de benchmark, juiz diferente do proponente, pass^k, zero regressão no conhecido e no `heldout`, ganho acima da banda de ruído, parada depois de 3 rodadas sem ganho, auditoria de impacto. Os casos herméticos da 34.2 entram pelo trait `Avaliador`. |
| `proponente` | F36, 115.3 | Pede variações da skill a um modelo e as mede com o modelo do bot. Caso com `ensaio` usa as ferramentas de mentira de [`zylos-ensaio`](../zylos-ensaio/README.md), e a nota sai do que o bot fez. |
| `ensaios_da_falha` | 115.4 | Uma falha corrigida pela pessoa vira até três ensaios, sem dado pessoal e só com o que o bot ainda erra. Cada um é uma proposta; aprovado, fica em `ensaios/<skill>/`. |
| `resumo` | 33.7 | Resumo diário do que mudou sozinho, do que foi aprovado e desfeito, propostas pendentes e gasto. |
| `evolucao` | — | A porta única: `Evolucao::propor(acao, mudanca)` decide, grava, registra no livro de evidências (F14) ou guarda proposta. |

O estado que muda a todo instante (orçamento, contadores, propostas) e o `heldout` do portão
ficam em `~/.zylos/evolucao/`, fora da área gravável do conhecimento.

Precisa do `git` instalado. As chamadas ao `git` são síncronas; num runtime assíncrono, use
`spawn_blocking`.

Testes: `cargo test -p zylos-evolucao` (usa git de verdade numa pasta temporária).
