# O alarme de piora no Qwen4 de verdade

Itens 81.2, 81.3 e 81.5. Até aqui os limites do alarme eram os do nvguard, nunca conferidos no nosso modelo.

## Como foi medido

Qwen4-35B-A3B QUASAR, llama.cpp b13494, na nuvem, só no processador. As 20 primeiras perguntas de `dourado-pt.jsonl`, 24 palavras por resposta, 2 rodadas de velocidade. Tudo se compara com a primeira captura do Q4_K_M.

## Resultado

Os três números do meio são a mediana das 20 perguntas. "Destoaram" conta as que se separaram antes da 8ª palavra, passaram de 0,1 de KL média ou ficaram com menos de 80% das palavras em comum.

| O que mudou | KL média | Em comum | Maior diferença | Destoaram | Regra antiga | Regra nova |
| --- | ---: | ---: | ---: | ---: | --- | --- |
| Nada, só reabrir | 0 | 1,00 | 0 | 0 | passa | passa |
| Leitura em blocos de 16 | 0,0061 | 0,93 | 2,7 | 2 | **reprova à toa** | passa com aviso |
| Memória da conversa em 8 bits | 0,0072 | 0,92 | 2,5 | 3 | **reprova à toa** | passa com aviso |
| Leitura em blocos de 48 (conferência) | 0,0061 | 0,93 | 2,2 | 2 | reprovaria | passa com aviso |
| Pesos a 3 bits, IQ3_S (conferência) | 0,0365 | 0,81 | 6,0 | 9 | reprovaria | reprova |
| Pesos a 2 bits, Q2_K_XL | 0,0379 | 0,75 | 7,7 | 20 | reprova | reprova |

- **O defeito era julgar pergunta por pergunta.** Ler a mesma pergunta em blocos menores é a mesma conta, só com outro arredondamento, e mesmo assim a KL da primeira palavra chegou a 0,67 numa pergunta (limite antigo: 0,01).
- **A regra nova julga o conjunto.** Reprova com mediana acima de 0,02 de KL, abaixo de 0,85 em comum ou acima de 5 de diferença, ou com mais de um quarto das perguntas destoando (pelo menos 3). Uma pergunta sozinha ainda reprova por número inválido, repetição, sobra de outra conversa ou diferença acima de 8.
- **As três medianas foram fixadas antes das duas medidas de conferência.** A conta das que destoam veio depois do bloco de 48 e antes dos 3 bits, para pegar uma piora forte em menos da metade das perguntas.

## Conversa limpa (81.3)

Nas nove capturas, as 20 perguntas repetidas, logo em seguida e depois de todas as outras, deram a mesma resposta.

## Rascunho do próprio modelo (81.5)

Com até 3 propostas, 73% foram aproveitadas. Entre duas capturas equivalentes, a fração varia 8,0 pontos por pergunta; o valor provisório, do Google, era 4,5. Com 20 perguntas, a regra reprova quedas acima de 5,4 pontos.

**O ganho de velocidade não ficou medido.** O modelo não cabe nos 16 GB da nuvem e a velocidade do Q4 variou até 21% entre capturas sem rascunho. O rascunho ficou 34% mais rápido que a primeira captura; outra, feita com a máquina ocupada, ficou 5% mais lenta que o bloco de 16. Isso se decide no PC.

## O que isto não diz

- Um modelo só, perguntas curtas e respostas de 24 palavras. Não mede conversas longas.
- "Piora" aqui é distância do Q4_K_M, não resposta errada.
- Vale para o llama.cpp; no nosso motor é preciso medir de novo.
- O limite de velocidade (7%) só serve numa máquina em que o modelo cabe.
