# O zylos de hoje na prova do segundo cérebro (F89.1)

Medido em 25/12/2026, antes do 89.2, com os embeddings locais de palavras (`zylos_rag::Hash`), sem modelo de linguagem.
Para repetir: `cargo test -p zylos-regua-cerebro --test hoje -- --nocapture`.

A prova é um escritório fictício: 42 textos de 6 clientes, 137 fatos e 120 perguntas. Cada fato mora em um texto só, então a origem certa é única. Dois clientes têm o mesmo nome de propósito.

- **acerto@5**: todas as origens da pergunta entre os 5 primeiros achados.
- **mistura de cliente**: perguntas em que os 10 primeiros achados trazem texto de outro cliente. O alvo do 89.4 é zero.

| busca | tipo | acerto@1 | acerto@5 | MRR@10 | mistura de cliente |
|---|---|---|---|---|---|
| tudo junto | conflito | 0.53 | 0.73 | 0.67 | 0.53 |
| tudo junto | mudou | 0.13 | 0.87 | 0.43 | 0.67 |
| tudo junto | sem_resposta | 0.00 | 0.00 | 0.00 | 0.60 |
| tudo junto | um_assunto | 0.40 | 0.94 | 0.63 | 0.54 |
| tudo junto | varios | 0.63 | 0.74 | 0.79 | 0.51 |
| tudo junto | geral | 0.46 | 0.83 | 0.66 | 0.56 |
| documentos | conflito | 0.27 | 0.00 | 0.30 | 1.00 |
| documentos | mudou | 0.07 | 0.40 | 0.23 | 1.00 |
| documentos | sem_resposta | 0.00 | 0.00 | 0.00 | 1.00 |
| documentos | um_assunto | 0.31 | 0.34 | 0.32 | 1.00 |
| documentos | varios | 0.37 | 0.03 | 0.45 | 1.00 |
| documentos | geral | 0.29 | 0.19 | 0.35 | 1.00 |
| lembranças | conflito | 0.00 | 0.00 | 0.00 | 0.87 |
| lembranças | mudou | 0.00 | 0.00 | 0.00 | 0.93 |
| lembranças | sem_resposta | 0.00 | 0.00 | 0.00 | 0.90 |
| lembranças | um_assunto | 0.03 | 0.06 | 0.04 | 0.83 |
| lembranças | varios | 0.06 | 0.00 | 0.06 | 0.97 |
| lembranças | geral | 0.03 | 0.02 | 0.03 | 0.90 |
| busca única | conflito | 0.80 | 0.80 | 0.90 | 0.00 |
| busca única | mudou | 0.47 | 1.00 | 0.67 | 0.00 |
| busca única | sem_resposta | 0.00 | 0.00 | 0.00 | 0.00 |
| busca única | um_assunto | 0.69 | 1.00 | 0.81 | 0.00 |
| busca única | varios | 0.86 | 0.83 | 0.91 | 0.00 |
| busca única | geral | 0.73 | 0.91 | 0.84 | 0.00 |

O que a tabela diz:
- "Busca única" é o `cerebro.buscar` (89.4) com um lugar por tipo de fonte e o cliente informado: 91% das origens entre os 5 primeiros, contra 19% do melhor lugar sozinho, e nenhum trecho de outro cliente. A nota é dada só às perguntas que têm resposta.
- "Tudo junto" é uma linha de base, não algo que o zylos faça hoje: documentos e lembranças ficam em buscas separadas, e cada uma sozinha acha pouco.
- Quando um valor mudou, o texto certo quase sempre está entre os 5 primeiros (0,87), mas raramente é o primeiro (0,13).
- Os lugares de antes do 89.4 não separam os clientes.

Fica de fora a busca de conversas, que mora no gateway e só atende a pessoa.

## As respostas de hoje, com modelo de verdade

Medido no PC em 26/12/2026: `claude-sonnet-5-5` pela GhostCLI, com `documentos.buscar` e `memoria.buscar`, busca por significado `multilingual-e5-large-q8` e até 300 s por pergunta. Das 120, 112 foram respondidas; as 8 que passaram do tempo contam como erro.

| tipo | texto certo | origem certa | origem inventada | conflito mostrado | "não achei" certo | "não achei" errado |
|---|---|---|---|---|---|---|
| conflito | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.60 |
| mudou | 0.33 | 0.40 | 0.13 | 0.00 | 0.00 | 0.20 |
| sem_resposta | 0.00 | 0.00 | 0.20 | 0.00 | 1.00 | 0.00 |
| um_assunto | 0.49 | 0.49 | 0.00 | 0.00 | 0.00 | 0.31 |
| varios | 0.09 | 0.09 | 0.00 | 0.00 | 0.00 | 0.14 |
| geral | 0.25 | 0.26 | 0.05 | 0.00 | 1.00 | 0.28 |

O que a tabela diz:
- A nota é baixa porque as duas buscas só alcançam documentos e lembranças: 17 das 42 fontes. Só 28 das 100 perguntas que têm resposta cabem inteiras nessas 17, então 0,26 de origem certa é quase o máximo de hoje. Todas as 17 foram citadas pelo menos uma vez.
- Nenhum conflito foi mostrado, porque em nenhum deles os dois lados estão nas 17.
- Quando a resposta não existe, o modelo sempre disse "Não achei". Toda origem inventada, aqui, é fonte de outro cliente: as buscas não separam os clientes.
- "Não achei" vale quando é a primeira linha inteira. Na primeira leitura das respostas, "Não achei" seguido de "Faltou: ..." não contava; a regra mudou antes de medir a 89.5 e vale para as duas.

## As respostas com a busca única e a origem conferida (89.5)

Medido no PC em 26/12/2026 com o mesmo modelo, a mesma busca por significado e o mesmo limite de 300 s; muda só a ferramenta, que passa a ser o `cerebro.buscar`. As 120 perguntas foram respondidas: 7 passaram do tempo na primeira vez e saíram na segunda.

| tipo | texto certo | origem certa | origem inventada | conflito mostrado | "não achei" certo | "não achei" errado |
|---|---|---|---|---|---|---|
| conflito | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| mudou | 0.93 | 1.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| sem_resposta | 0.00 | 0.00 | 0.00 | 0.00 | 1.00 | 0.00 |
| um_assunto | 0.97 | 1.00 | 0.00 | 0.00 | 0.00 | 0.00 |
| varios | 0.86 | 0.94 | 0.00 | 0.00 | 0.00 | 0.00 |
| geral | 0.78 | 0.83 | 0.00 | 0.00 | 1.00 | 0.00 |

O que a tabela diz:
- Texto certo foi de 0,25 para 0,78 e origem certa de 0,26 para 0,83. Nenhuma origem foi inventada, e o modelo não disse "Não achei" quando a resposta existia.
- **Nenhum dos 15 conflitos foi mostrado.** A busca trouxe os dois lados em todos; o modelo ficou com o registro mais recente e não avisou do outro. A instrução da prova ("se um valor mudou com o tempo, dê só o que vale hoje") puxa para isso, e a descrição da ferramenta, que mandava mostrar os dois, não bastou.

O que mudou depois desta medida, ainda sem nova medida completa:
- `cerebro.buscar` põe lado a lado, no fim, as frases que respondem à pergunta. Num ensaio curto de uma chamada só, com os trechos já buscados, o mesmo modelo mostrou os dois lados em 5 de 8 conflitos e acertou 5 de 5 valores que mudaram.
- A conferência da resposta (`zylos_agente::origens`) compara os valores em número. Se outro registro traz outro valor, a resposta volta uma vez ao modelo; se continuar igual, sai com um aviso. Aplicada às 120 respostas acima, ela aponta 7 dos 15 conflitos, 7 dos 15 valores que mudaram (o antigo) e nenhuma das outras 90. Essa nota não conta o aviso como acerto do modelo.
- O aviso sai fora quando o registro citado é mais novo e diz que o valor mudou ("mudou", "agora", "passou a", "remarcada para"). Nas mesmas 120 respostas, os 7 avisos sobre valores que mudaram somem e os 7 dos conflitos ficam. A lista de palavras é curta: mudança dita de outro jeito ainda gera aviso.
- O corte de textos longos não parte mais um número no ponto (`R$ 1.` e `480,00`). Na busca só por palavras, "tudo junto" foi de 0,83 para 0,85 em acerto@5; a busca única ficou em 0,91.

## Base nova de conflitos (27/12/2026)

`evals/cerebro-conflitos` tem 16 perguntas fictícias que não serviram para ajustar o código: 8 de registros que se contradizem e 8 de valores que mudaram. Mesmo modelo, no PC do dono:

| programa | conflito mostrado | valor que mudou, certo | origem inventada |
|---|---|---|---|
| antes da correção | 0 de 8 | 8 de 8 | 0 |
| com a correção | 8 de 8 | 8 de 8 | 0 |

Com a correção, 3 das 8 respostas certas sobre valores que mudaram vieram com um aviso à toa. A regra acima nasceu daí: medido de novo com ela, no mesmo dia, deu 8 de 8, 8 de 8, nenhum aviso à toa e nenhuma origem inventada.

## O segundo modelo que confere o sentido (89.13)

`sentido.json` foi fechado antes do código: 40 fatos e 20 respostas curtas inventados, cada um com uma versão certa e uma errada, embaralhados. Medido em 27/12/2026 com `claude-sonnet-5-5`, 20 por pedido:

| lista | errados barrados | certos recusados |
|---|---|---|
| fatos | 40 de 40 | 1 de 40 |
| respostas curtas | 20 de 20 | 0 de 20 |

Uma primeira medida não valeu: certo e errado vinham alternados, e o modelo podia adivinhar pela ordem. Os casos são curtos e de uma pessoa só; texto comprido pode ser mais difícil.

## As 120 perguntas de novo, com o programa corrigido (28/12/2026)

No PC, com o mesmo modelo e a busca única, já com o lado a lado (commit `f5833930`). O exemplo ainda não ligava o segundo modelo, como o gateway faz: estes números são sem a conferência do sentido (89.13). Entre parênteses, a medida de 26/12:

| tipo | texto certo | origem certa | conflito mostrado |
|---|---|---|---|
| conflito | não conta | não conta | 0,53 (0,00) |
| mudou | 1,00 (0,93) | 1,00 (1,00) | não conta |
| sem_resposta | 1,00 (1,00) | não conta | não conta |
| um_assunto | 1,00 (0,97) | 1,00 (1,00) | não conta |
| varios | 0,83 (0,86) | 0,97 (0,94) | não conta |
| geral | 0,87 (0,78) | 0,92 (0,83) | não conta |

Nenhuma origem inventada. Em "varios", 5 dos 6 erros têm o conteúdo certo e perdem na forma ("prestações" onde a régua espera "parcelas"); o outro disse "Não achei" sem razão. Dos 15 conflitos, 8 mostraram os dois valores, 2 deram um só com o aviso e 5 deram um só sem aviso nenhum.

## O valor que não bate, dito com outras palavras

Os 5 conflitos calados tinham os dois registros na busca. A comparação era por palavras, e "casa" não encontra "imóvel". Agora as palavras só levantam a suspeita, e um segundo modelo decide. `outro-valor.json` foi fechado antes do código, com 40 casos inventados. Medido em 28/12/2026 com `claude-sonnet-5-5`, 8 por pedido:

| | avisos certos | avisos à toa |
|---|---|---|
| só o juízo do modelo | 20 de 20 | 2 de 20 |
| e registro mais velho nunca é "mais novo" | 20 de 20 | 0 de 20 |

A segunda linha é uma regra posta depois de ver os dois erros, em que o modelo trocou a ordem dos registros; por isso esse 0 vale menos que uma medida em casos novos.

Nas 120 respostas acima, que não serviram para ajustar nada aqui, 40 levantam suspeita (101 valores). O modelo aponta os 5 conflitos calados e 1 aviso à toa: proposta de acordo tomada por salário. Custo: um pedido a mais, de até 4 mil tokens nestas respostas, em uma de cada três.

### A resposta que sai depois da conferência

Medido no PC em 28/12/2026, uma rodada, já com os dois pedidos ao segundo modelo ligados. As 15 perguntas de conflito, contra a medida anterior, sem o segundo modelo:

| a resposta | antes | agora |
|---|---|---|
| mostra os dois valores | 8 | 7 |
| dá um e avisa que há outro | 2 | 7 |
| dá um e não avisa | 5 | 0 |
| "Não achei" | 0 | 1 |

O "Não achei" é de "quanto custou a obra da fachada?": os registros só trazem a estimativa da primeira parte e o orçamento do bloco B. Numa outra ("quanto custou o reparo da parede?"), a resposta dá o valor de um orçamento e sai também com o aviso de que o trecho pode não dizer isso. Nas duas a pergunta da régua trata orçamento como custo, e o zylos não.

Das 15 perguntas em que o valor mudou, 11 foram feitas: 11 certas, todas com o valor atual e a origem certa, e nenhum aviso à toa. As outras 4 não rodaram por falta de tempo.

## O cliente pelo número (89.15)

`donos.json`, sem modelo: dos 20 documentos sem o nome do cliente, 17 foram para o cliente certo, 3 ficaram em dúvida e nenhum foi para o errado. As armadilhas e as 7 perguntas saíram todas certas.

## A pergunta de várias partes (89.16): ficou de fora

A ideia era dividir a pergunta ("quem assinou e quando vence?") e buscar cada parte. Só com a busca por palavras parecia ajudar: chegavam todos os trechos que respondem em 35 das 35 perguntas de vários assuntos, contra 29. Com a busca por significado, a que o zylos usa, eles já chegam em 35 sem dividir.

Medido no PC em 28/12/2026 com `claude-sonnet-5-5`, uma rodada de cada lado, mesmo programa:

| | texto certo | origem certa | letras lidas por pergunta |
|---|---|---|---|
| pergunta inteira | 32 de 35 (0,91) | 34 de 35 | 6,7 mil |
| dividida em partes | 33 de 35 (0,94) | 34 de 35 | 8,9 mil |

A única diferença é a forma de uma resposta, então o ganho não é da divisão, e ela custa um terço a mais de texto. Pelo combinado (só fica se a medida melhorar), o código saiu.

## A busca de conversas (89.1b e 89.4b)

Medido no CI em 26/12/2026 com as 36 perguntas públicas em português do `huggingface/recall-eval`, sobre 153 conversas (38.476 mensagens). Para repetir: `cargo run -p zylos-exemplos --example busca_conversas -- <pasta>`. Conta quantas perguntas têm a mensagem certa entre os 8 primeiros achados.

| o que se mostra | nos 8 primeiros | nos 5 primeiros | no primeiro | MRR |
|---|---|---|---|---|
| só a mensagem (antes) | 20 de 36 | 18 | 9 | 0,359 |
| a troca em volta (89.4b) | 27 de 36 | 24 | 16 | 0,547 |
| a troca, na ordem da lista única | 27 de 36 | 25 | 16 | 0,557 |

A troca subiu 7 perguntas, mas não chegou às 32 do aceite: por isso a 89.4c (busca pelo sentido, com reordenação) entra. Pela tabela dos autores, só por palavras se acha 28.

### Pelo sentido (89.4c)

Medido no CI em 27/12/2026, com as mesmas perguntas. O vetor é do pedido com a resposta final (`multilingual-e5-large`, 1.242 trocas em 601 s no processador do CI), e a lista das palavras e a do sentido se somam pela posição.

| como procura | nos 8 primeiros | MRR | espera a mais por pergunta |
|---|---|---|---|
| palavras, reordenadas por um segundo modelo | 32 de 36 | 0,796 | 5,7 s |
| só o sentido | 31 de 36 | 0,729 | o vetor da pergunta |
| **palavras e sentido (escolhida)** | **33 de 36** | 0,716 | o vetor da pergunta |
| palavras e sentido, reordenados | 35 de 36 | 0,810 | 5,7 s |

A reordenação acha mais duas e ficou de fora pela espera. Esses números são da lista de conversas, antes de ela se juntar aos outros lugares na lista única. Na ordem da lista única, o caminho que a pessoa usa, também são 33 de 36 entre os 8 primeiros, com menos acertos no primeiro lugar (14 contra 21; MRR 0,579), medido no CI em 28/12/2026.

### Conversas curtas (defeito 249)

No PC do dono, em 28/12/2026, a busca achou 0 de 5 perguntas curtas e 2 de 5 frases em cinco conversas inventadas. A causa era a nota mínima de semelhança: ela escondia a conversa certa. Sem a nota mínima, a lista só ordena.

Medido no mesmo PC em 29/12/2026, com o modelo de verdade, na lista fechada de `conversas-curtas.json` (20 conversas inventadas, duas perguntas cada, com outras palavras):

| pergunta | no primeiro | nos 3 primeiros | nos 5 primeiros |
|---|---|---|---|
| curta | 19 de 20 | 19 | 20 |
| frase | 5 de 20 | 17 | 19 |

As dez perguntas do teste que tinha falhado passaram: a conversa certa ficou entre as 3 primeiras em todas, e em primeiro em 8. O ponto fraco são as frases: qualquer palavra em comum com outra conversa põe essa outra na frente.

### As 36 perguntas públicas, sem a nota mínima

Medido em 29/12/2026 com o mesmo código em duas máquinas (perguntas certas entre os 8 primeiros):

| máquina | busca de conversas | lista única | vetores das 1.242 trocas |
|---|---|---|---|
| nuvem, processador com AVX-512 | 33 de 36 (MRR 0,707) | 33 de 36 (0,578) | 829 s |
| CI, máquina lenta | 32 de 36 (MRR 0,661) | 31 de 36 (0,540) | 4.390 s |
| CI, com o PR #660 (lote 81, 30/12) | 33 de 36 (MRR 0,707) | 33 de 36 (0,578) | 432 s |

Na primeira, tirar a nota mínima não perdeu nenhuma pergunta: são as mesmas contagens de 27 e 28/12. O 31 do CI fica abaixo do aceite (32). A causa provável é o processador sorteado: sem AVX-512 o motor do modelo arredonda diferente e os vetores mudam, defeito que o PR #660 conserta. Com ele, no lote 81 (#679), o CI deu 33 e 33, acima do aceite. O registro da medida não diz o processador, e ela foi rápida; por isso não prova que uma máquina lenta daria o mesmo. As perguntas curtas deram 39 de 40 no CI e 38 de 40 na outra máquina.
