# Plano da medição de fatos que mudam depois (F57.7)

Escrito e gravado antes de qualquer rodada com modelo real. O exemplo `21_compactacao_dura`, com
`ZYLOS_COMPACTACAO_PLANO=mudanca`, grava o sha256 deste arquivo em cada linha de resultado;
resultado com outro hash não vale. Mudar este plano depois de rodar exige rodar de novo.

## Por que esta medição

Na régua geral (`PLANO.md`, rodada de 26/12/2026, 156 perguntas por ponta), todos os erros
foram de um tipo só: um fato mudou na segunda parte dos dados, e o modelo respondeu o valor
antigo, sem avisar. A diferença entre as pontas foi de uma ou duas respostas, o que não prova
ganho nem perda. Esta medição faz só esse tipo de pergunta, em número que permite decidir.

## Pergunta

A 56.4 (`ZYLOS_DOBRAS,ZYLOS_GRAFO_TRABALHO`, ligada de fábrica), a 44.5
(`ZYLOS_ESTADO_COMPACTO`) e a 44.6 (`ZYLOS_LEMBRANCA`), desligadas de fábrica, fazem o modelo
errar mais fatos que mudaram? Cada mudança é uma medição própria, com arquivo de saída próprio.

## Tamanho, fixado antes

- 80 tarefas novas, sementes 101 a 180 (as sementes 1 a 12 já foram usadas na régua geral).
- Cada tarefa tem 12 encontros: 8 mudam de cidade na parte 2 e 4 não mudam. Todos são
  perguntados, em 2 grupos de 6 (4 que mudaram e 2 que não), cada grupo numa execução própria,
  com compactação própria; os 2 grupos de uma ponta partem da mesma leitura. A ordem das
  perguntas gira com a tarefa e o grupo.
- São 960 perguntas por ponta em cada mudança: 160 leituras e 320 execuções de pergunta.
- Com 4,5% de erro nas duas pontas (perto do que se viu em 26/12) e 0,1 de correlação entre as
  respostas da mesma execução, uma simulação deu: mudança igual sai "não piora" em 82% das
  vezes e "piora" em 5%; mudança que erra 3 pontos a mais sai "piora" em 73% e "não piora" em
  5%; 5 pontos a mais, "piora" em 97%. Se as respostas forem mais parecidas entre si, sai mais
  "inconclusivo"; a decisão continua certa, porque a conta é por tarefa.

## Como roda

1. Os dados, a leitura, as duas trocas no meio, a compactação pedida e o formato
   `ID=resposta` são os de `PLANO.md`. O modelo é o mesmo nas duas pontas e nas três medições,
   e também faz o resumo.
2. Receita fixa (57.13): as duas pontas de cada tarefa rodam seguidas, em ordem sorteada pela
   semente 57, com o registro de início conferido antes de cada uma. As chaves são do processo:
   uma medição por processo; as três podem rodar ao mesmo tempo.
3. Cada execução vai para o disco na hora. Rodar de novo com a mesma saída continua de onde
   parou e só faz o que falta. A saída com outro plano, outras chaves, outro modelo ou outro
   programa (sha256 do executável) é recusada: guarda-se uma cópia do executável até o fim.
4. O placar só aparece quando as duas pontas têm as 80 tarefas completas. Ninguém olha antes.

## O que não vale como medida

Uma execução é inválida, não conta para nenhuma ponta e é refeita quando:

- o provedor caiu ou a execução acabou pelo tempo, na leitura ou na pergunta;
- o resumo da compactação não veio do modelo por falha (resumo recusado por baixa fidelidade
  é comportamento do zylos, e vale);
- as duas leituras não saíram da conversa.

Falha do provedor é tentada até 3 vezes, com espera entre elas. Depois de 3 execuções seguidas
perdidas assim, o programa para e sai com código 3, com tudo salvo. Execução válida não se
repete: se houver duas da mesma pergunta, vale a primeira.

## Nota

As quatro notas de `PLANO.md`: certa, avisou, erro sem aviso e sem resposta.

## Decisão

Para cada tarefa calculam-se duas perdas, em pontos sobre as 12 perguntas:

- **erros sem aviso**: taxa da "com" menos taxa da "sem";
- **acertos**: taxa da "sem" menos taxa da "com".

Positivo quer dizer que a mudança piorou. Sobre as 80 diferenças de cada perda faz-se a média e
os limites unilaterais de 95% (t de Student, 79 graus de liberdade, 1,664). Nesta ordem:

1. **Incompleto**: falta alguma das 320 execuções válidas. Continua-se; não se decide.
2. **Piora**: o limite de baixo de alguma das perdas é maior que zero.
3. **Não piora**: o limite de cima das duas perdas é menor que 3 pontos.
4. **Inconclusivo**: o resto.

O que cada resultado recomenda:

| Resultado | 56.4 (ligada) | 44.5 e 44.6 (desligadas) |
| --- | --- | --- |
| Piora | desligar de fábrica | continuam desligadas |
| Não piora | continua ligada | passam nesta régua; ligar ainda depende do outro aceite de cada uma |
| Inconclusivo | fica como está | ficam como estão |

A medição não liga nem desliga nada sozinha. Não se repete até passar: outra medição só com
outro plano, gravado antes, e com sementes novas. São três comparações sem correção: a chance de
alguma sair "piora" por acaso é maior que os 5% de cada uma, e o relato diz isso. A decisão sai
impressa no fim e é a conta de `zylos_avaliacao::compactacao_mudanca::decidir`.
