### 2027-01-01 — F83.4: o que falta no contrato não acusa mais a cláusula vizinha (defeito 354)

- 83.4 🟡 O modelo deu a cláusula 1 como neutra e apontou a falta de uma garantia, com a cláusula 1 só como
  lugar da regra nova. O relatório escrevia "Cláusula 1: risco médio" e "Hoje diz", e o comentário do Word
  também não dizia que era uma falta. Agora saem "Falta no contrato: risco médio" e "Onde entra: junto da
  cláusula 1". A falta que troca o texto da cláusula continua mostrada na cláusula.
  - Medido na nuvem, com modelos de verdade, em 12 contratos fictícios novos (41 a 52), que não serviram para
    ajustar a instrução: 3 rodadas cada, com juiz de outro modelo (Fable 5.2). Revisor Sonnet 5.5: 97 de 105
    defeitos achados e resolvidos, 3 de 70 cláusulas válidas acusadas (uma resposta veio sem um campo e ficou
    fora). Revisor Opus 5.6: 101 de 108 e 2 de 72.
  - Sete contratos são rascunho do Opus 5.6 consertado, e cinco (45 e 49 a 52) foram escritos por ele à parte,
    porque o rascunho veio repetido. Por isso o placar do Sonnet pesa mais que o do Opus.
  - O juiz deixou passar acusações. Contando pelo número da cláusula nas respostas, um ponto fora da lista
    "dá para negociar" caiu em cláusula válida em 11 de 72 com o Sonnet e 15 de 70 com o Opus. O que mais se
    repete é pedir redução numa retenção por desistência e limite numa responsabilidade comum.
  - A instrução anterior à #650, nos mesmos contratos e pela mesma conta: 21 de 72 e 16 de 70. Com o Sonnet,
    ela achou 106 de 108 defeitos.
  - O aceite do plano (12 contratos, gabarito separado, 3 rodadas, juiz de outro modelo) foi cumprido; ele
    não fixa um limite de acusações.
  - aceite: repetir no PC o caso do defeito 354.
- Testes de `zylos-minutas` passam, com dois novos. Escrita pelo GPT-6.3 Astra, ajuste pelo Opus 5.6,
  revisão da versão final pelo Fable 5.2; nenhum achado se confirmou no código.
