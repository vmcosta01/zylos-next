### 2026-12-27 — F57.7: medição maior, só com fatos que mudam depois

- ✅ 57.7 (medição de mudança): `crates/zylos-avaliacao/src/compactacao_mudanca.rs` (novo),
  `examples/21_compactacao_dura.rs` com `ZYLOS_COMPACTACAO_PLANO=mudanca` e o plano
  `docs/benchmarks/compactacao-dura/PLANO-MUDANCA.md`, gravado antes de rodar (hash `c8c01708…`).
  Rodada com modelo real no PC em 27/12 (claude-sonnet-5-5, 80 tarefas e 960 perguntas por ponta
  em cada mudança, 320 execuções, nenhuma inválida):

  | Mudança | Certas sem / com | Erros sem aviso sem / com | Perda em erros sem aviso, em pontos (95%) | Perda em acertos (95%) | Decisão |
  | --- | --- | --- | --- | --- | --- |
  | 56.4 (`ZYLOS_DOBRAS`, `ZYLOS_GRAFO_TRABALHO`) | 945 / 956 | 15 / 3 | −1,25 (−2,07 a −0,43) | −1,15 (−1,88 a −0,42) | não piora |
  | 44.5 (`ZYLOS_ESTADO_COMPACTO`) | 948 / 949 | 12 / 10 | −0,21 (−1,13 a +0,71) | −0,10 (−1,04 a +0,83) | não piora |
  | 44.6 (`ZYLOS_LEMBRANCA`) | 947 / 937 | 13 / 23 | +1,04 (−0,20 a +2,28) | +1,04 (−0,20 a +2,28) | não piora |

  - Perda positiva quer dizer que a mudança piorou. Cada limite é unilateral de 95%.
  - 56.4: os dois limites ficam do lado da melhora. O plano só testava piora, então o ganho é um
    achado, não uma decisão. Continua ligada de fábrica; esta medição vale no lugar da rodada de
    26/12 (156 / 155), que a reprovou por um erro.
  - 44.5: igual nas duas pontas. Com a prova de não reler arquivos editados (10 de 10, roteiro
    próprio), cumpre os dois aceites.
  - 44.6: passa porque a perda, se existir, é menor que 3 pontos; não prova que ficou igual. Foram
    10 erros a mais e nenhum ganho medido.
  - A medição continua de onde parou, recusa saída de outra medição ou de outro executável e para
    sozinha, com tudo salvo, quando o provedor falha em 3 execuções seguidas. Falha do provedor
    não conta como erro do modelo.
  - Os dados da régua geral não mudaram (teste com o hash dos textos das 12 tarefas).
- ✅ 44.5: ligada de fábrica, porque cumpriu os dois aceites; `ZYLOS_ESTADO_COMPACTO=0` desliga.
  A medição não provou ganho nas respostas; o ganho visto foi não reler arquivo já editado.
- 🟡 44.6: continua desligada de fábrica (`ZYLOS_LEMBRANCA=1` liga).
