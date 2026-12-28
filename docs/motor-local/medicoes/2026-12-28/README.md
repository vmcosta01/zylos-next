# Medições da 68.2 em 28/12/2026: llama.cpp b13723 contra b13494

Este documento tem duas rodadas. A da tarde está [no fim](#rodada-da-tarde-ssd-mtp-em-texto-longo-e-cache-de-especialistas).

Rodada das 9h00 às 9h22 (Brasília), no mesmo PC das rodadas anteriores. A janela começava às 7h, mas o PC estava ocupado pelo teste noturno até as 8h59. Por isso só couberam os dois casos de texto curto.

- **Máquina:** Intel i5-13420H, 23,7 GB de RAM, RTX 3050 Laptop de 6 GB.
- **Modelo:** Qwen4-35B-A3B QUASAR, Q4_K_M, nas duas versões, com CUDA 12.4.
- **Argumentos comuns:** `-ngl 99 -c 20480 -np 1 --jinja -t 8 --cache-ram 0 --spec-type draft-mtp --spec-draft-n-ubatch 512`.
- **Pedido:** o mesmo texto em todas as rodadas de um caso, com temperatura 0, sem reaproveitar a leitura anterior. Cada rodada começou com a placa a 62 °C ou menos.
- **Proteção:** o vigia encerra o servidor a 85 °C, acima de 5.632 MB na placa, acima de 40 GB comprometidos ou com menos de 300 MB de RAM livre por 10 s.

## Conclusão

**Não há motivo para trocar de versão agora.** O critério era ganho de 10% na mediana, sem piorar respostas, memória nem calor. Na escrita, a b13723 ficou 5% acima em um caso e 2% abaixo no outro, e usou cerca de 90 MB a mais da placa nos dois.

## Resultados (mediana de 3 rodadas)

| Caso | Versão | Leitura (tokens/s) | Escrita (tokens/s) | Até a 1ª palavra | Placa | Temperatura máxima | RAM livre mínima |
| --- | --- | --- | --- | --- | --- | --- | --- |
| 1. MTP 3, `--n-cpu-moe 36` | b13494 | 23,6 | 21,5 | 7,2 s | 5.501 MB | 75 °C | 843 MB |
| 1. MTP 3, `--n-cpu-moe 36` | b13723 | 26,7 | 22,6 | 6,4 s | 5.589 MB | 75 °C | 987 MB |
| 2. MTP 4, `--n-cpu-moe 38` | b13494 | 44,6 | 20,5 | 3,9 s | 4.651 MB | 74 °C | 919 MB |
| 2. MTP 4, `--n-cpu-moe 38` | b13723 | 42,9 | 20,2 | 4,0 s | 4.737 MB | 74 °C | 1.040 MB |

Placa, temperatura e RAM valem para o servidor inteiro, da abertura ao fechamento.

- **Ordem:** no caso 1 a b13494 rodou primeiro; no caso 2, a b13723. A ordem inversa de cada caso não foi repetida.
- **Leitura:** o pedido tem só 170 tokens, e a leitura ainda acelerava de uma rodada para outra. A diferença de 13% no caso 1 não se repetiu no caso 2 e não serve de conclusão. Falta medir com texto longo.
- **Os casos 1 e 2 não se comparam entre si.** Mudaram o número de camadas no processador e o modo de raciocínio.

## Respostas

- **Caso 2:** as duas versões escreveram exatamente o mesmo texto, de 210 tokens, com todos os 11 dados pedidos, em todas as rodadas.
- **Caso 1: não conferível.** O modelo gastou o limite de 500 tokens raciocinando e não chegou à resposta. O tamanho do raciocínio e a taxa de acerto do MTP foram iguais nas duas versões (319 de 539). A velocidade é comparável; a resposta, não. No caso 2 o raciocínio foi desligado.

## Memória da placa

Com MTP 4 e `--n-cpu-moe 36`, a b13723 chegou a 5.639 MB, 7 MB acima do limite, e foi encerrada pelo vigia. O caso 2 foi então refeito com 38 nas duas versões. A b13494 não foi testada com MTP 4 e 36 nesta rodada; em 27/12 ela ficou em 5.577 MB.

## Rodadas descartadas

A primeira rodada do caso 1 e as duas primeiras do caso 2 são aquecimento e não entram na mediana. Mesmo depois disso, a escrita do caso 1 ainda subia a cada rodada (de 19,6 a 22,3 na b13494 e de 21,1 a 23,8 na b13723), o que aumenta a incerteza desse caso.

## O que não foi medido na comparação de versões

- 16 mil tokens com MTP 3, lote de 2048 e `--n-cpu-moe 38`.
- Q2_K_XL com cache de especialistas de 2.000 MiB.
- Partida com conversas no SSD e pedido de aquecimento.

Os dois últimos itens foram medidos à tarde, só na b13494. O MTP com 16 mil tokens também, mas com o lote padrão.

## Arquivos

- `tarefas.jsonl`: cada rodada, incluindo o aquecimento e a tentativa encerrada (`c2-mtp4-b13723-ncpumoe36`).
- `recursos.csv`: RAM, placa, temperatura e frequência só durante os pedidos, por isso alguns valores diferem da tabela.

## Rodada da tarde: SSD, MTP em texto longo e cache de especialistas

Das 15h30 às 16h24 (Brasília), só com a b13494. O aplicativo zylos ficou aberto o tempo todo. Mesmas proteções da manhã; nenhum servidor foi cortado.

### Conclusões da tarde

1. **O aquecimento com "oi" não cumpre o critério de 10 s.** A mediana ficou em 10,5 s com ele e 11,6 s sem. O próprio aquecimento leva de 7 a 8 s.
2. **O MTP 3 deixou a escrita mais lenta no texto de 16 mil tokens:** 11% e 13% abaixo, nas duas ordens. Pelo critério de ganho de 10%, não vale para esse caso.
3. **No Q2_K_XL, o cache de 2.000 MiB é o menor que passa do critério:** 26% acima do de 1.000. O de 3.000 ganhou mais 12% e só foi testado com contexto de 8 mil.

### Conversa no SSD depois de reabrir

Q4_K_M, `--n-cpu-moe 36 -c 20480 -t 8 --cache-ram 1200 --cache-disk PASTA --cache-disk-max-size 20000 --metrics`. Uma conversa de 18.703 tokens foi lida uma vez (163,1 s até a 1ª palavra) e o servidor foi fechado normalmente. Depois, 8 reaberturas, cada uma com uma pergunta. O aquecimento é o pedido "oi" com 1 token de saída.

| Reabertura | Aquecimento | Tokens do cache | Relidos | Até a 1ª palavra | RAM livre mínima |
| --- | --- | --- | --- | --- | --- |
| 1 | sim (8,3 s) | 18.699 | 110 | 22,1 s | 224 MB |
| 2 | não | 18.805 | 39 | 13,7 s | 1.559 MB |
| 3 | sim (7,0 s) | 18.840 | 39 | 9,6 s | 609 MB |
| 4 | não | 18.875 | 39 | 11,6 s | 924 MB |
| 5 | não | 18.910 | 39 | 11,6 s | 1.257 MB |
| 6 | sim (6,9 s) | 18.945 | 39 | 9,8 s | 191 MB |
| 7 | não | 18.980 | 39 | 11,3 s | 1.554 MB |
| 8 | sim (8,4 s) | 19.015 | 39 | 11,2 s | 1.554 MB |

- **A reabertura 1 não é igual às outras:** foi a primeira volta à conversa e releu 110 tokens. Sem ela, a mediana com aquecimento seria 9,8 s, ainda com uma das três acima de 10 s.
- **Ler do SSD não é o gargalo:** levou de 0,51 a 1,27 s. A causa do resto da espera não foi isolada.
- **Respostas:** as 8 estavam certas. A pergunta foi a mesma nas 8, então a resposta já aparecia na conversa a partir da segunda.
- **RAM:** as duas leituras abaixo de 300 MB duraram uma amostra cada, enquanto o modelo abria.
- **Espaço:** cada fechamento gravou uma cópia nova, de 750 a 820 MB. No fim eram 9 cópias, com 7,3 GB.
- **Contadores `prompt_cache_disk_*`:** estão em `tarde-conversas-ssd.jsonl`, lidos logo após cada resposta. A gravação acontece ao fechar, por isso o contador de gravações aparece zerado.

### MTP com 16 mil tokens

Q4_K_M, `--n-cpu-moe 36 -c 20480 -t 8 --cache-ram 0 --reasoning off`, lote padrão. Pedido de 18.021 tokens, 256 tokens de saída, temperatura 0. Antes de medir, um pedido curto e uma rodada longa, ambos descartados. Mediana de 3 rodadas.

| Ordem | Opção | Escrita (tokens/s) | Leitura (tokens/s) | Até a 1ª palavra | Placa | Temperatura máxima |
| --- | --- | --- | --- | --- | --- | --- |
| 1ª | sem MTP | 14,8 (14,6 a 15,2) | 210,9 | 85,5 s | 4.891 MB | 71 °C |
| 2ª | MTP 3 | 13,3 (13,2 a 13,8) | 206,2 | 87,4 s | 5.521 MB | 72 °C |
| 3ª | MTP 3 | 14,5 (13,9 a 14,9) | 217,0 | 83,1 s | 5.521 MB | 72 °C |
| 4ª | sem MTP | 16,7 (15,7 a 17,1) | 219,6 | 82,1 s | 4.891 MB | 73 °C |

- **Aceitação do MTP:** 118 de 410 tokens propostos (29%). No pedido curto de aquecimento foram 129 de 288 (45%).
- **Diferença para 27/12:** naquele dia o MTP ajudou em textos longos, com outro pedido e respostas de 112 a 160 tokens; no MTP 4, a aceitação foi de 59%. O ganho depende do texto.
- **O texto não foi igual entre as opções**, embora tenha sido idêntico entre as rodadas de cada uma. Todas as respostas pararam no limite de 256 tokens.

### Cache de especialistas no Q2_K_XL

`--n-cpu-moe 40 -c 8192 -t 8 --cache-ram 0 --load-mode mmap`, texto curto, mesma pergunta, mediana de 3 rodadas depois de 2 descartadas. O contexto foi reduzido de 20 mil para 8 mil porque, em 27/12, o cache de 3.000 não coube na placa.

| `--moe-cache-mib` | Escrita (tokens/s) | Sobre o anterior | Leitura (tokens/s) | Placa | RAM livre mínima |
| --- | --- | --- | --- | --- | --- |
| 0 | 21,8 | | 80,1 | 2.465 MB | 3.530 MB |
| 1000 | 21,2 | -3% | 88,9 | 3.481 MB | 2.988 MB |
| 2000 | **26,7** | **+26%** | 97,0 | 4.483 MB | 3.215 MB |
| 3000 | 30,0 | +12% | 107,3 | 5.483 MB | 3.278 MB |

- **Onde fica o cache:** na placa, e não na RAM, segundo a ajuda do programa e o uso medido.
- **Se encheu:** não dá para dizer. O programa reserva o espaço todo ao abrir e não informa quanto foi usado.
- **Ordem:** 1000, 2000, 3000 e, por último, 0. Não foi repetida.
- **Respostas:** todas trouxeram os 11 dados pedidos, com textos diferentes entre os tamanhos (de 197 a 234 tokens).

### Arquivos da tarde

- `tarde-conversas-ssd.jsonl`: a leitura inicial, os aquecimentos e as 8 voltas, com os contadores do disco.
- `tarde-tarefas.jsonl`: MTP (`l-` e, na ordem inversa, `lr-`) e cache de especialistas (`q-`), com as rodadas descartadas.
- `tarde-recursos.csv`: picos por servidor, da abertura ao fechamento.
