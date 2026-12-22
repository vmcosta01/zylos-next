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

Pendente. A ordem é subir a placa aos poucos, sempre pela trava de GPU, começando com todos os experts na CPU (`--n-cpu-moe`) e parando em 85 °C ou no primeiro sinal de instabilidade. Os números entram aqui quando saírem.
