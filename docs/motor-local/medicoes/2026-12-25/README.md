# Segunda pergunta, retomada e agentes simultâneos no Qwen4

Medido em 25/12/2026, das 7h22 às 8h52 (Brasília), no mesmo PC de [24/12](../2026-12-24/README.md).

- **Régua:** Qwen4-35B-A3B QUASAR-QAT Q4_K_M, llama.cpp b13494 com CUDA, `-ngl 99 --n-cpu-moe 36 -t 8`. Com um agente, `-c 20480`; com dois, `-c 40960 -np 2`. `--cache-ram 0`, salvo onde indicado.
- **Bancada:** `zylos-bancada` do commit `166839a66`. Os contextos de "8 mil" e "16 mil" deram 8.983 e 17.991 tokens de entrada.
- **Uma medida por caso**, exceto no teste de núcleos, com três.

## Conclusões

1. **Continuar a mesma conversa quase não relê nada:** 29 tokens com o raciocínio reenviado (A) e cerca de 110 sem ele (B).
2. **Alternar entre duas conversas diferentes relê tudo.** O resultado "relê só o fim" que a bancada imprime no cenário C não vale para esse caso (veja abaixo).
3. **Salvar e restaurar evita a releitura** depois de reiniciar o servidor: 149 tokens relidos de 18 mil.
4. **Dois agentes ao mesmo tempo funcionam**, cada um relendo 29 tokens, a cerca de 10 a 11 tokens/s por agente. A placa chega a 5.465 MB, perto do teto de 5.632.
5. **`-t 8` continua a melhor escolha** entre 8, 6 e 5 threads.

**As velocidades de hoje não se comparam com as de 24/12.** A RAM do servidor foi limitada a entre 9,5 e 11,4 GB, conforme a memória livre do momento, contra cerca de 13,8 GB nas últimas rodadas de 24/12, e a escrita caiu de cerca de 23 para 7 a 14 tokens/s. A falta de RAM é a causa provável, não comprovada. A contagem de tokens relidos não depende disso.

## Quanto a 2ª pergunta relê

| Cenário | Contexto | Relidos | Do cache | Até a 1ª palavra |
| --- | --- | --- | --- | --- |
| A, com o raciocínio | 8 mil | 29 | 9.147 | 2,3 s |
| A, com o raciocínio | 16 mil | 29 | 18.173 | 2,2 s |
| B, sem o raciocínio | 8 mil | 113 | 8.979 | 3,5 s |
| B, sem o raciocínio | 16 mil | 109 | 17.987 | 3,6 s |
| C da bancada, X / Y | 8 mil | 668 / 491 | 8.467 / 8.619 | 19,9 / 18,8 s |
| C da bancada, X / Y | 16 mil | 661 / 492 | 17.475 / 17.620 | 19,4 / 21,1 s |
| **C com conversas diferentes, X / Y** | 8 mil | **9.432 / 9.428** | **0 / 0** | 82,3 / 82,0 s (leitura) |
| D, restaurar após reiniciar | 16 mil | 149 | 17.987 | 26,3 s |

Na 1ª pergunta, a primeira palavra levou de 67 a 99 s com 8 mil tokens e de 105 a 112 s com 16 mil.

### Defeito no cenário C da bancada

As conversas X e Y têm o mesmo texto e só mudam no fim ("Conversa X", "Conversa Y"). O servidor aproveita esse começo comum, e a troca de conversa parece barata. O "C com conversas diferentes" muda o texto desde a primeira linha. Foi feito com um programa à parte, que mede o tempo de leitura, e não a chegada da primeira palavra.

O mesmo começo comum existe entre os cenários A e B e entre os contextos de 8 e 16 mil. Por isso, a memória da vaga foi limpa antes de cada passo.

### `--cache-ram 512`

Com conversas diferentes de 8 mil tokens, **só uma das duas foi reaproveitada**: X releu 9.432 e Y releu 99. O log mostra conversas de 484 e 548 MiB: não cabem duas em 512 MiB, e a maior nem coube. Para duas conversas desse tamanho, seria preciso pouco mais de 1 GB, o que não foi testado.

### Retomar depois de reiniciar

A conversa salva de 16 mil tokens ocupou 731 MB no disco. A primeira palavra demorou 26,3 s, mesmo relendo só 149 tokens. O servidor tinha acabado de abrir, e o modelo provavelmente ainda estava sendo lido do disco. Reler tudo levou 111,6 s na mesma conversa.

## Dois agentes ao mesmo tempo (2ª pergunta)

| Modo | Contexto | Relidos, cada | Escrita, agente 1 / 2 | Total da bancada | Placa | RAM livre mín. |
| --- | --- | --- | --- | --- | --- | --- |
| `-np 2` | 8 mil | 29 | 11,1 / 11,1 | 14,7 | 5.465 MB | 807 MB |
| `-np 2` | 16 mil | 29 | 9,8 / 10,0 | 13,5 | 5.465 MB | 1.082 MB |
| `-np 2 --kv-unified` | 8 mil | 29 | 10,2 / 11,5 | 12,7 | 5.465 MB | 1.060 MB |
| `-np 2 --kv-unified` | 16 mil | 29 | 10,8 / 9,9 | 14,1 | 5.465 MB | 1.178 MB |

Velocidades em tokens/s. O total da bancada divide os tokens escritos pelo tempo inteiro da rodada, com a leitura incluída; por isso é menor que a soma dos dois.

- **`--kv-unified` ficou ligado** (`kv_unified = 'true'` no log). O termo `kv_rows` não aparece no log desta versão.
- Com ele, na 1ª pergunta um agente aproveitou o começo já lido pelo outro e leu só 27 tokens. Isso depende de os dois terem o mesmo texto inicial, como acontece na bancada. A escrita não mostrou ganho claro.
- **Na 1ª pergunta a espera é longa:** sem `--kv-unified`, 138 e 151 s com 8 mil tokens, 148 e 208 s com 16 mil. Enquanto o outro lia, um agente caiu para 2,0 tokens/s.

## Núcleos (cenário A, 8 mil, mediana de 3)

| Threads | Leitura (8.983 tokens) | Escrita (165 tokens) |
| --- | --- | --- |
| 8 | 179,2 | **11,0** |
| 6 | 177,6 | 8,7 |
| 5 | 179,3 | 8,2 |

Valores da 1ª pergunta, em tokens/s. Com 8 threads a escrita foi 26% mais rápida que com 6; a leitura não mudou. Vale repetir com mais RAM livre.

## O que não foi feito

- **4 agentes:** pulado pela regra combinada, porque a RAM livre ficou abaixo de 2 GB com 2 agentes.
- **Sem tempo:** `-t 4`, `-t 4 -tb 8`, KV em `q8_0`, terceira conversa parada, `-ub 2048` e `4096`, e Q2_K_XL com `--moe-cache-mib`. A opção `--moe-cache-mib` existe nesta versão, assim como `--slot-save-path`, `--cache-ram`, `--load-mode` e `--kv-unified`.

## Proteção

Nenhum corte. Máximos com o servidor ativo: 80 °C, 5.465 MB na placa, 31,3 GB de memória comprometida. A menor RAM livre foi 705 MB. Com o servidor desligado, a leitura da placa marcou 6.031 MB por um instante em duas ocasiões; a causa não foi investigada.

## Arquivos

- `segunda-pergunta.jsonl`: cada passo, com a configuração do servidor.
- `resumo-bancada.md`: o que a bancada imprimiu.
- `recursos.csv`: RAM, placa e temperatura por passo.
- `velocidade-servidor.csv`: leitura e escrita de cada pedido, pelo log do servidor.
