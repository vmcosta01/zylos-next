# Medições da 68.2 com a placa de vídeo (parciais)

Medido em 23/12/2026, das 19h35 às 19h53 (Brasília). A rodada parou por causa da agenda do PC e continua em 24/12.

- **Máquina:** Intel i5-13420H, 23,7 GB de RAM, RTX 3050 Laptop de 6 GB, SSD NVMe.
- **Régua:** llama.cpp b13494 (CUDA), 8 threads, `-ngl 99`. O `--n-cpu-moe` diz quantas das 40 camadas deixam os especialistas na CPU.
- **Modelo:** Qwen4-35B-A3B QUASAR-QAT, em Q4_K_M e Q2_K_XL.
- **Proteção:** trava de um processo por vez. Um vigia encerra o teste acima de 5.632 MB de memória da placa (folga de 512 MB) ou a partir de 85 °C.

## Velocidade (llama-bench, 3 repetições, tokens/s)

| Quant | `--n-cpu-moe` | Leitura 512 | Leitura 2048 | Geração | Memória da placa | Temperatura |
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

O Q2_K_XL em 32 ainda ficou dentro da folga; abaixo disso não foi testado. Desvios e RAM livre em `velocidade.csv`.

## Tarefas em português (Q4_K_M, `--n-cpu-moe 36`, sem contexto extra)

As mesmas 12 tarefas de aritmética e classificação, 3 rodadas, mediana:

| | Só CPU (19/12) | Com a placa (23/12) |
| --- | --- | --- |
| Geração (tokens/s) | 10,8 | 24,1 |
| Leitura (tokens/s) | 27,4 | 46,9 |
| Até a 1ª palavra | 2,8 s | 1,6 s |
| Acertos | 30/36 | 33/36 |

Memória da placa até 5.129 MB e temperatura até 82 °C. A diferença de acertos é pequena e não prova melhora.

## Cuidados na leitura

- **O ganho não é todo da placa.** Em 19/12, a configuração `--n-cpu-moe 40` deu 12,5 tokens/s; em 23/12, 21,0. O PC estava em condições diferentes. Para saber o ganho real, falta repetir o teste só na CPU no mesmo dia.
- **Os testes com placa de 19/12 com 32, 28 e 24 não valem como régua:** a memória da placa chegou a 5.991 de 6.144 MB e a geração caiu para 3 a 5 tokens/s.
- **Q4_K_M quase zera a RAM livre** (mínimo de 41 MB). O Q2_K_XL deixou pelo menos 3,9 GB livres.

## Falta medir

1. Só CPU no mesmo dia, para comparar.
2. Tarefas com 2 mil, 8 mil e 16 mil tokens de contexto (a de 2 mil só tinha começado e foi descartada).
3. Tarefas com o Q2_K_XL.
4. Rascunho MTP com a placa.
5. Sessão longa, vigiando a temperatura, que já chegou perto do limite.
