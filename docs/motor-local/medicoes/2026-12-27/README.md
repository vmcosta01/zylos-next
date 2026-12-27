# Medições da 68.2 em 27/12/2026: conversas no SSD, lotes de leitura, MTP e cache de especialistas

Rodada das 7h às 9h34 (Brasília), no mesmo PC das rodadas anteriores.

- **Máquina:** Intel i5-13420H, 23,7 GB de RAM, RTX 3050 Laptop de 6 GB.
- **Régua:** llama.cpp b13494 com CUDA, Q4_K_M, `-ngl 99 --n-cpu-moe 36 -c 20480 -np 1 --jinja -t 8 --cache-ram 0`, salvo onde indicado.
- **Proteção:** o vigia encerra o servidor a 85 °C, acima de 5.632 MB na placa, acima de 40 GB comprometidos ou com menos de 300 MB de RAM livre por 10 s.

## Conclusões

1. **Guardar conversas no SSD resolve a troca entre várias conversas longas.** Voltar a uma conversa de 16 mil tokens levou de 5 a 9 s, contra 108 a 111 s relendo tudo. Também funciona depois de fechar o servidor, mas a primeira volta leva de 14 a 15 s, acima do critério de 10 s.
2. **Lotes maiores aceleram a leitura.** Com 2048, 64% mais tokens por segundo; com 4096, 106%.
3. **O MTP acelera a escrita curta em cerca de 30%.** Em textos longos também ajudou, e o valor 4 teve a melhor mediana, mas os textos gerados mudaram de uma opção para outra. Falta repetir com o mesmo texto antes de escolher.
4. **O MTP e o lote de 2048 funcionam juntos** com `--n-cpu-moe 38`.

O critério de ganho era 10% na mediana de 3 rodadas. Nada foi mudado no motor que o zylos usa.

## Conversas no SSD (`--cache-disk`, experimental)

Opções: `--cache-ram 1200 --cache-disk PASTA --cache-disk-max-size 20000 --metrics`. Cada conversa tem cerca de 18.700 tokens, começo próprio e um código e uma cor escondidos no meio. As respostas são conferidas contra eles.

| Situação | Tokens do cache | Relidos | Até a 1ª palavra |
| --- | --- | --- | --- |
| Primeira leitura, com o SSD (7 conversas) | 0 | cerca de 18.700 | 113 a 133 s |
| Voltar, 2 conversas, sem o SSD | 0 | 18.806 / 18.830 | 110,6 s / 108,4 s |
| Voltar, 2 conversas, com o SSD | 18.699 | 107 / 131 | **9,1 s / 6,2 s** |
| Voltar, 4 conversas, com o SSD | 18.698 a 18.699 | 96 a 108 | **9,0 / 5,5 / 5,6 / 5,3 s** |
| Primeira volta após reabrir o servidor (3 vezes) | 18.790 a 18.802 | 39 | 14,9 / 14,1 / 14,8 s |
| Segunda volta após reabrir (2 vezes) | 18.801 / 18.834 | 39 / 38 | **4,7 / 5,4 s** |
| Pergunta nova sobre documento lido antes de fechar | 18.680 | 25 | **4,8 s** |

- **Respostas:** as 12 conferíveis com o SSD e as 2 sem ele estavam certas.
- **RAM livre mínima, mesmo cenário de 2 conversas:** 1.083 MB com o SSD e 918 MB sem. Não piorou.
- **Gravar e ler:** gravar levou de 0,5 a 3,1 s por conversa; ler, de 0,7 a 1,7 s.
- **Demora na primeira volta:** ler do SSD levou só 1,6 a 1,7 s dos 14 a 15 s. O primeiro pedido curto após abrir também é lento (cerca de 20 s), então a causa provável é o modelo ainda não estar todo na memória. Um pedido curto de aquecimento deve resolver; isso não foi testado de forma isolada.
- **Espaço:** cada cópia ocupa de 748 a 822 MB. O servidor grava uma cópia nova a cada volta e mantém as antigas: 7 conversas geraram 13 cópias, com 10,1 GB. O limite de tamanho é obrigatório no uso real.
- **Privacidade:** os arquivos guardam o conteúdo das conversas em disco. Antes de adotar, é preciso decidir onde ficam, quem pode ler e quando são apagados.

## Lotes de leitura (16 mil tokens, mesma pergunta, mediana de 3)

| `-b` / `-ub` | `--n-cpu-moe` | Leitura (tokens/s) | Até a 1ª palavra | Escrita (tokens/s) | Placa | Temperatura máxima |
| --- | --- | --- | --- | --- | --- | --- |
| 512 | 36 | 202,6 | 88,9 s | 10,6 | 4.891 MB | 82 °C |
| 2048 | 36 | **332,6** | **54,2 s** | 11,6 | 5.193 MB | 83 °C |
| 4096 | 38 | **417,7** | **43,2 s** | 10,9 | 4.957 MB | 84 °C |

- O lote de 4096 com `--n-cpu-moe 36` foi cortado ao abrir, com 5.761 MB na placa.
- As três rodadas foram seguidas, sem pausa. A primeira de cada servidor foi a mais lenta.
- As 9 respostas estavam certas, com textos um pouco diferentes entre os lotes.

## MTP (`--spec-type draft-mtp --spec-draft-n-ubatch 512`)

Curto: dois resumos de menos de 100 tokens, 4 rodadas cada, com a primeira descartada. Longo: 16 mil tokens, 3 rodadas. Uma pausa para esfriar separa os blocos.

| Opção | Escrita curta | Escrita longa, mediana (mín. a máx.) | Leitura longa | Placa |
| --- | --- | --- | --- | --- |
| Sem MTP | 24,1 | 13,5 (13,0 a 13,8) | 214,3 | 4.939 MB |
| `--spec-draft-n-max 2` | 32,7 | 14,0 (12,4 a 17,1) | 211,0 | 5.575 MB |
| `--spec-draft-n-max 3` | 31,2 | 16,7 (13,5 a 17,0) | 212,5 | 5.575 MB |
| `--spec-draft-n-max 4` | 31,5 | 21,7 (18,5 a 21,9) | 218,2 | 5.577 MB |
| 3, com `-bs` | 32,3 | 19,8 (15,7 a 24,9) | 217,8 | 5.577 MB |
| 3, com lote 2048 e `--n-cpu-moe 38` | 32,9 | 14,6 (14,1 a 14,9) | **354,9** | 4.955 MB |

Valores em tokens/s. Cuidados:

- **O texto não foi igual entre as opções.** As respostas longas têm de 112 a 160 tokens. O ganho do MTP depende do texto, então a comparação longa é só um indício.
- **A placa fica quase no limite** com `--n-cpu-moe 36`: sobram cerca de 55 MB até o corte de 5.632 MB.
- **O lote de 2048 com MTP** passou do limite com 36 camadas no processador (5.679 MB) e coube com 38.
- As 54 respostas usadas na tabela estavam certas, e as 12 descartadas também.

## Cache de especialistas (Q2_K_XL, `--n-cpu-moe 40 --load-mode mmap`)

| `--moe-cache-mib` | Escrita curta (tokens/s) | Leitura curta (tokens/s) | Placa |
| --- | --- | --- | --- |
| 0 | 22,1 | 63,3 | 2.817 MB |
| 1000 | 21,3 | 66,7 | 3.845 MB |
| 2000 | **25,5** | 73,7 | 4.839 MB |
| 3000 | não abriu: 5.745 MB na placa, acima do limite | | |

Com 2000, a escrita ficou 15% acima de não usar o cache. Só foram medidos textos curtos.

## Dois agentes com memória comprimida (`-np 2 -c 40960 -ctk q8_0 -ctv q8_0`)

- Coube na placa: 5.059 MB no máximo.
- Com 8 mil tokens por agente, a primeira palavra saiu em 108,6 e 117,7 s na primeira pergunta e em 2,3 s na segunda. A vazão somada foi de 17,4 tokens/s.
- **Fatos raros: 14 de 14.** Na primeira passada, as duas últimas perguntas foram cortadas a 85 °C; a segunda metade foi refeita e acertou tudo.
- Não houve comparação, no mesmo dia, com a memória sem compressão.

## O que não foi medido

- llama.cpp b13723 e Strata: não foram baixados.
- SSD, lote maior e MTP ligados ao mesmo tempo.
- Qualidade em textos longos além de achar um dado e fazer uma conta simples.

## Arquivos

- `conversas-ssd.jsonl`: cada pedido, com os contadores do cache em disco. O servidor `d-reabre1200` é a primeira reabertura; `d-reabre2` e `d-reabre3`, as repetições.
- `tarefas.jsonl`: lotes (`u-`), MTP (`s-`), cache de especialistas (`e-`) e fatos raros (`k-`), incluindo as tentativas cortadas.
- `dois-agentes.jsonl`: cenário E.
- `recursos.csv`: RAM, placa, temperatura e frequência por passo.

Os picos de memória dos servidores cortados ao abrir e a vazão somada dos dois agentes vêm dos registros do vigia e da bancada, que não foram publicados.
