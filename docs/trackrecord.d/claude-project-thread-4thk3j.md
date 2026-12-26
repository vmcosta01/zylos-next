### 2026-12-25 — F57.7: a régua de compactação passa a cobrar a história, não só os códigos

- 🟡 57.7 (segunda versão da régua): `crates/zylos-avaliacao/src/compactacao_fatos.rs` (novo),
  `compactacao_dura.rs` e `examples/21_compactacao_dura.rs`. aceite: rodar com modelo real no PC,
  com o plano novo, para a 56.4 (chaves padrão), a 44.5 e a 44.6.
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
