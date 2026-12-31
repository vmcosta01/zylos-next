# Medições da 68.2 com a placa de vídeo

Duas rodadas no mesmo PC: 23/12/2026 (19h35 às 19h53) e 24/12/2026 (7h13 às 10h38, Brasília).

- **Máquina:** Intel i5-13420H, 23,7 GB de RAM, RTX 3050 Laptop de 6 GB, SSD NVMe.
- **Régua:** llama.cpp b13494, 8 threads. Com placa: `-ngl 99`; o `--n-cpu-moe` diz quantas das 40 camadas deixam os especialistas na CPU. Só CPU: versão sem CUDA, `-ngl 0`.
- **Modelo:** Qwen4-35B-A3B QUASAR-QAT, em Q4_K_M e Q2_K_XL.
- **Proteção:** trava de um processo por vez. Um vigia encerra o teste acima de 5.632 MB de memória da placa (folga de 512 MB) ou a partir de 85 °C.

## Conclusões

1. **O ganho da placa está confirmado.** No mesmo dia e no mesmo PC, a escrita ficou 2,2 a 2,3 vezes mais rápida, e a leitura de 2.048 tokens, 7 a 10 vezes.
2. **Para conversas curtas, o mais rápido foi o Q4_K_M com MTP** (`--n-cpu-moe 38`): 29,6 tokens/s.
3. **Para textos longos, o Q2_K_XL responde antes:** com 16 mil tokens, 48,5 s até a primeira palavra, contra 75,6 s do Q4_K_M.
4. **Em uso contínuo a velocidade cai:** na sessão de 30 minutos, a mediana foi 22,1 tokens/s, contra 27,1 no mesmo teste com pausas.
5. **Estes testes não comparam a qualidade dos dois modelos** (veja "Acertos").

## Placa contra só CPU (24/12, llama-bench, 3 repetições, tokens/s)

| Quant | Modo | Leitura 512 | Leitura 2048 | Escrita | Memória da placa | Temp. máx. | RAM livre mín. |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q4_K_M | só CPU | 30,2 | 30,9 | 9,7 | 0 | 66 °C | 18 MB |
| Q4_K_M | placa, 36 | 112,1 | 220,5 | **22,1** | 4.731 MB | 75 °C | 224 MB |
| Q2_K_XL | só CPU | 42,9 | 34,8 | 10,0 | 0 | 64 °C | 826 MB |
| Q2_K_XL | placa, 32 | 213,2 | 353,3 | **22,5** | 5.027 MB | 76 °C | 679 MB |

A leitura de 512 com placa varia muito entre repetições (desvio de 29 a 31); a de 2.048 é mais confiável. Dados em `velocidade-rodada2.csv`.

## Tarefas em português (24/12, medianas)

São 12 tarefas com até 2 mil tokens de contexto e 3 tarefas com 8 mil e 16 mil, sempre em 3 rodadas.

| Quant | `--n-cpu-moe` | MTP | Contexto | Leitura (tokens/s) | Escrita (tokens/s) | Até a 1ª palavra | Acertos |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Q4_K_M | 36 | não | curto | 46,6 | 24,0 | 1,6 s | 33/36 |
| Q4_K_M | 36 | não | 2 mil | 191,8 | 23,1 | 11,9 s | 33/36 |
| Q4_K_M | 36 | não | 8 mil | 233,0 | 23,2 | 38,6 s | 9/9 |
| Q4_K_M | 36 | não | 16 mil | 238,2 | 22,6 | 75,6 s | 9/9 |
| Q4_K_M | 38 | sim | curto | 40,9 | **29,6** | 1,8 s | 33/36 |
| Q4_K_M | 38 | sim | 2 mil | 173,9 | 27,1 | 13,0 s | 30/36 |
| Q2_K_XL | 32 | não | curto | 66,6 | 22,1 | 1,1 s | 33/36 |
| Q2_K_XL | 32 | não | 2 mil | 314,5 | 21,6 | 7,2 s | 33/36 |
| Q2_K_XL | 32 | não | 8 mil | 372,3 | 22,7 | 24,2 s | 9/9 |
| Q2_K_XL | 32 | não | 16 mil | 371,4 | 21,5 | 48,5 s | 9/9 |
| Q2_K_XL | 34 | sim | curto | 62,3 | 24,8 | 1,2 s | 33/36 |
| Q2_K_XL | 34 | sim | 2 mil | 293,7 | 24,4 | 7,8 s | 30/36 |

Temperatura e memória por teste:

| Teste | Memória da placa | Temp. máx. | RAM livre mín. |
| --- | --- | --- | --- |
| Q4_K_M, curto, sem MTP | 5.123 MB | 79 °C | 1.051 MB |
| Q4_K_M, 2 a 16 mil, sem MTP | 5.081 MB | 80 °C | 383 MB |
| Q4_K_M com MTP | 4.875 MB | 79 °C | 497 MB |
| Q2_K_XL, curto, sem MTP | 5.347 MB | 80 °C | 272 MB |
| Q2_K_XL, 2 mil, sem MTP | 5.299 MB | 85 °C* | 1.555 MB |
| Q2_K_XL, 8 mil, sem MTP | 5.299 MB | 84 °C* | 1.340 MB |
| Q2_K_XL, 16 mil, sem MTP | 5.299 MB | 82 °C | 867 MB |
| Q2_K_XL com MTP | 5.401 MB | 81 °C | 1.341 MB |

\* O pico é da etapa seguinte da mesma execução, que foi cortada por calor. As medidas da tabela terminaram antes, sem passar de 84 °C (2 mil) e 82 °C (8 mil).

Cada resposta está em `tarefas-rodada2.csv`.

### Acertos

Todas as falhas da rodada 2 são respostas cortadas no limite de 64 tokens da bancada, com o modelo ainda raciocinando. Nenhuma resposta completa veio errada. Por isso, a queda para 30/36 com MTP em 2 mil tokens (uma tarefa a mais cortada, nas 3 rodadas) não mostra perda de qualidade. Para comparar qualidade, é preciso aumentar esse limite e usar mais tarefas.

### Rascunho MTP

Usado com `--spec-type draft-mtp --spec-draft-n-max 3`.

| Quant | Palpites aceitos | Ganho, curto | Ganho, 2 mil |
| --- | --- | --- | --- |
| Q4_K_M | 66% | +23% | +17% |
| Q2_K_XL | 68% | +12% | +13% |

O MTP ocupa mais memória da placa. Não coube em 36 (Q4_K_M, 5.657 MB) nem em 32 (Q2_K_XL, 5.757 MB), e por isso rodou em 38 e 34.

## Sessão longa (30 min seguidos, sem pausas)

Q4_K_M com MTP, `--n-cpu-moe 38`, 8 voltas das 12 tarefas com 2 mil tokens de contexto. Não houve corte.

| | Valor |
| --- | --- |
| Escrita, mediana | 22,1 tokens/s (de 19,8 a 24,2 por volta) |
| Até a 1ª palavra, mediana | 14,5 s |
| Temperatura máxima | 84 °C |
| Memória da placa | 4.839 MB |
| RAM livre mínima | 535 MB |

Nas voltas 3 a 6, a escrita caiu de cerca de 24 para 20 tokens/s. No mesmo período, o processador passou de cerca de 2,6 para 1,8 GHz. A causa da queda de frequência não foi investigada. Em `sessao-longa.csv` há uma leitura a cada 30 s.

## Cuidados na leitura

- **RAM livre baixa.** O llama.cpp mapeia o arquivo do modelo na memória, e o Windows vai ocupando a RAM com ele. Essas páginas podem ser descartadas, mas o PC fica sem folga e a velocidade pode ter caído por isso.
- **Ajustes de memória só na rodada 2.** Nas tarefas, o cache de conversas do servidor foi desligado (`--cache-ram 0`). Em todas, menos nas curtas do Q2_K_XL sem MTP, a RAM do servidor também foi limitada, para sobrar cerca de 1,5 GB no início.
- **Calor.** Sem pausas, o Q2_K_XL chegou a 85 °C com 8 mil tokens e foi cortado. Os testes de 8 mil, 16 mil e MTP, e as tarefas do Q4_K_M, tiveram pausa até a placa voltar a 62 °C antes de cada rodada. Em uso contínuo com textos longos, o corte pode voltar a acontecer.
- **Aquecimento.** Nos testes de 16 mil não houve rodada de aquecimento, para encurtar o tempo sob carga.
- **Medições de 19/12.** As com placa em 32, 28 e 24 não valem como régua: a memória da placa chegou a 5.991 de 6.144 MB e a escrita caiu para 3 a 5 tokens/s.

## Rodada 1 (23/12): quantas camadas cabem na placa

| Quant | `--n-cpu-moe` | Leitura 512 | Leitura 2048 | Escrita | Memória da placa | Temperatura |
| --- | --- | --- | --- | --- | --- | --- |
| Q4_K_M | 40 | 95,6 | 200,5 | 21,0 | 2.963 MB | 75 °C |
| Q4_K_M | 38 | 113,5 | 199,1 | 21,9 | 3.823 MB | 76 °C |
| Q4_K_M | 36 | 106,7 | 224,5 | **22,3** | 4.731 MB | 76 °C |
| Q4_K_M | 34 | – | – | – | 5.701 MB, cortado pelo vigia | 69 °C |
| Q2_K_XL | 40 | 295,5 | 334,4 | 21,0 | 2.665 MB | 76 °C |
| Q2_K_XL | 38 | 325,4 | 367,2 | 21,7 | 3.273 MB | 78 °C |
| Q2_K_XL | 36 | 335,6 | 374,2 | 21,9 | 3.829 MB | 79 °C |
| Q2_K_XL | 34 | 346,4 | 387,6 | 22,5 | 4.417 MB | 79 °C |
| Q2_K_XL | 32 | 366,1 | 406,8 | **23,1** | 5.027 MB | 80 °C |

Abaixo de 32, o Q2_K_XL não foi testado. Dados em `velocidade.csv` e, nas tarefas curtas do Q4_K_M desse dia, em `tarefas-Q4_K_M-ncpumoe36.csv`.

## Falta medir

1. Qualidade, com limite de resposta maior e mais tarefas.
2. MTP com 8 mil e 16 mil tokens de contexto.
3. Tarefas só na CPU no mesmo dia (na rodada 2, só o llama-bench rodou na CPU).
4. Por que o processador baixa a frequência na sessão longa.
