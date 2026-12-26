### 2026-12-25 — F57.7: a régua de compactação passa a cobrar a história, não só os códigos

- ✅ 57.7 (segunda versão da régua): `crates/zylos-avaliacao/src/compactacao_fatos.rs` (novo),
  `compactacao_dura.rs` e `examples/21_compactacao_dura.rs`. Rodada com modelo real no PC em
  26/12 (claude-sonnet-5-5, 12 tarefas, 156 perguntas por ponta, nenhuma inválida, plano
  `8f2a485b…`), uma rodada por mudança:

  | Mudança | Certas sem / com | Erros sem aviso sem / com | Decisão da régua |
  | --- | --- | --- | --- |
  | 56.4 (`ZYLOS_DOBRAS`, `ZYLOS_GRAFO_TRABALHO`) | 156 / 155 | 0 / 1 | NÃO LIGA |
  | 44.5 (`ZYLOS_ESTADO_COMPACTO`) | 154 / 156 | 2 / 0 | LIGA |
  | 44.6 (`ZYLOS_LEMBRANCA`) | 153 / 153 | 3 / 3 | LIGA (empate) |

  - Códigos, prosa e negação acertaram tudo. Todos os erros são de mudança: o modelo respondeu o
    valor antigo, sem avisar. A primeira versão da régua não veria nenhum deles.
  - Limite da medida: a diferença é de uma ou duas respostas em 156, com uma rodada por mudança, e
    a pergunta que reprovou a 56.4 também foi errada sem a mudança nas outras duas medições. Isso
    não prova que alguma mudança ajude ou atrapalhe.
  - Nada mudou no que vem de fábrica: a 56.4 continua ligada, contra a decisão da régua, até uma
    medição maior; a 44.5 e a 44.6 continuam desligadas e 🟡, porque cada uma tem outro aceite
    pendente (44.5: não reler arquivos já editados; 44.6: receber a linha certa sem ferramenta).
  - Defeito 1: a régua só perguntava códigos únicos. Agora são 13 perguntas por tarefa: 3 códigos,
    3 fatos em prosa, 4 negações (duas "sim", duas "não") e 3 encontros, dois deles mudados na
    segunda parte dos dados.
  - Defeito 2: erro dado com segurança contava igual a "não sei". Agora cada resposta é certa,
    avisou, erro sem aviso ou sem resposta, e mais erro sem aviso impede ligar.
  - Defeito 3: a ponta "com" só apagava a chave. A 44.5 (`ZYLOS_ESTADO_COMPACTO`) e a 44.6
    (`ZYLOS_LEMBRANCA`) nascem desligadas, então as duas pontas rodariam iguais e o empate diria
    "liga". Agora a ponta "com" grava `1`.
  - Queda do provedor repete a rodada (até duas vezes) e, se persistir, invalida; cada linha vai
    para o disco na hora.
  - O plano (`docs/benchmarks/compactacao-dura/PLANO.md`) mudou antes de qualquer rodada nova: os
    36 de 36 de 12/12 e 18/12 valem só para códigos e para as chaves da 56.4.
  - Prova sem modelo: 15 testes do módulo e o exemplo com as três combinações de chaves; com
    `ZYLOS_LEMBRANCA`, a lembrança entra na conversa só na ponta "com".
