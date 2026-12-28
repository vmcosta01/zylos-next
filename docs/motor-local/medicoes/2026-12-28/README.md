# Medições da 68.2 em 28/12/2026: llama.cpp b13723 contra b13494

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

## O que não foi medido

- 16 mil tokens com MTP 3, lote de 2048 e `--n-cpu-moe 38`.
- Q2_K_XL com cache de especialistas de 2.000 MiB.
- Partida com conversas no SSD e pedido de aquecimento.

## Arquivos

- `tarefas.jsonl`: cada rodada, incluindo o aquecimento e a tentativa encerrada (`c2-mtp4-b13723-ncpumoe36`).
- `recursos.csv`: RAM, placa, temperatura e frequência só durante os pedidos, por isso alguns valores diferem da tabela.
