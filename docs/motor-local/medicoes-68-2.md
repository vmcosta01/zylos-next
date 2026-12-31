# Medições da 68.2: a régua (llama.cpp) no PC do projeto

Data: 19/12/2026. O llama.cpp é só a **régua**: o número que o motor próprio do zylos terá de bater na mesma máquina, com o mesmo modelo e as mesmas tarefas (decisão do Victor, 19/12). Nada do código dele entra no nosso motor.

- **Máquina:** Intel i5-13420H (8 núcleos/12 threads), 23,7 GB de RAM DDR5-5200, RTX 3050 Laptop 6 GB, SSD NVMe.
- **Motor:** llama.cpp build b13494 (CPU x64).
- **Modelo:** Qwen4-35B-A3B QUASAR-QAT (Apache-2.0), revisão 894b53b5, em dois quants:
  - Q2_K_XL: arquivo principal de 14,0 GB;
  - Q4_K_M: arquivo principal de 21,5 GB.
  - Os dois usam a mesma tabela de n-gramas (IQ4_NL, 11,5 GB), lida do SSD.
- **Bancada:** `zylos-bancada` com o corpus dourado (36 tarefas em português), 3 rodadas + 1 de aquecimento descartada. Nos contextos de 8 mil e 16 mil tokens rodaram 3 tarefas por rodada.

## Só CPU

| | Q2_K_XL | Q4_K_M |
| --- | --- | --- |
| Geração, teste puro (tokens/s) | 10,3 | 9,4 |
| Geração na bancada: 0 / 2k / 8k / 16k (tokens/s) | 10,4 / 10,0 / 9,8 / 9,4 | 10,8 / 10,0 / 7,0 / 6,0 |
| Leitura do contexto (tokens/s, 512 / 2048 tokens) | 46 / 33 | 31 |
| Tempo até a 1ª palavra: 0 / 2k / 8k / 16k | 3 s / 68 s / 4,9 min / 10 min | 2,8 s / 73 s / 5,3 min / 12 min |
| Acertos: 0 / 2k / 8k / 16k | 33/36, 30/36, 9/9, 9/9 | 30/36, 33/36, 9/9, 9/9 |
| Pico de RAM do processo | 14,1 GB | 16,8 GB |

- **Maior gargalo na CPU:** ler o contexto. Com conversa longa, o modelo leva minutos para começar a responder.
- **Memória:** a RAM livre chegou a zero, e o sistema passou a ler partes do modelo do SSD, com picos de 3 a 4 GB/s. Não travou. Havia outras tarefas leves rodando ao mesmo tempo.
- **Qualidade:** Q2 e Q4 empatam nessas tarefas; a diferença fica dentro da variação.
- **Rascunho MTP embutido** (`--spec-type draft-mtp`): aceita 86% dos tokens propostos (o cartão do modelo diz 83%). Na CPU, porém, deixou a geração **mais lenta**, 7,5 contra 10,8 tokens/s, porque conferir os rascunhos custa mais do que economiza.

## Placa de vídeo

Medido em 23/12 (rodada 1) e 24/12 (rodada 2), sempre pela trava de GPU (um processo por vez, folga de 512 MB na placa, parada em 85 °C). Relatório completo, com CSVs, em `docs/motor-local/medicoes/2026-12-24/` (PR #520).

| | Q4_K_M | Q2_K_XL |
| --- | --- | --- |
| Geração só na CPU, mesmo dia (tokens/s) | 9,7 | 10,0 |
| Geração com a placa (tokens/s) | 22,1 (`--n-cpu-moe 36`) | 22,5 (`--n-cpu-moe 32`) |
| Tarefas curtas com a placa, sem → com MTP (tokens/s) | 24,0 → 29,6 | 22,1 → 24,8 |
| Até a 1ª palavra com 16 mil tokens de contexto | 75,6 s | 48,5 s |

- **A placa dobra a geração** no mesmo dia e nas mesmas condições. Com a placa, o MTP passa a ajudar (na CPU ele atrapalhava).
- **Calor:** 84 °C na sessão de 30 min, sem corte. O Q2 com contexto longo e sem pausa chegou a 85 °C e a trava parou o teste; com pausas até 62 °C, rodou.
- **Queda no meio da sessão longa:** de 24 para 20 tokens/s, junto com a CPU baixando a frequência. Causa não investigada.
- **Memória:** a RAM livre fica perto de zero (mínimo de 18 MB). Quase toda é cópia do arquivo mapeado, que o Windows pode descartar; a memória comprometida ficou longe do limite. Nas tarefas, o servidor rodou com `--cache-ram 0` e teto de RAM.
- **Qualidade não comparada:** as falhas foram respostas cortadas no limite de 64 tokens do teste. Comparar Q4 e Q2 com respostas maiores fica para a próxima rodada.
- **Para o nosso motor (Fase 3):** a régua a bater é 22 tokens/s com a placa e 10 na CPU; o tempo até a 1ª palavra em contexto longo é o maior gargalo.
