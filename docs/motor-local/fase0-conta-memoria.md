# Fase 0 do plano do Qwen4: a conta de memória (23/12/2026)

**Fonte:** `config.json` oficial de `Qwen/Qwen4-35B-A3B` no Hugging Face (Apache-2.0). Total oficial: 56.823.261.808 parâmetros (BF16).

## O que o config confirma

- **40 camadas:** 30 de atenção linear (Gated DeltaNet) e 10 de atenção cheia. A atenção cheia aparece a cada 4 camadas (`full_attention_interval: 4`).
- **256 especialistas por camada:** 8 por token, mais 1 compartilhado. Cada especialista tem 512 de largura interna.
- **Dimensão oculta:** 2048. **Vocabulário:** 248.320.
- **Atenção cheia:** 16 cabeças de consulta, 2 de chave/valor, dimensão 256, portão de saída sigmoid e RoPE parcial de 25%. Indexador esparso com orçamento de 2048 e compressão 4.
- **Atenção linear:** 16 cabeças de chave e 32 de valor, ambas de dimensão 128, com convolução de tamanho 4. O estado é guardado em float32.
- **Tabela de n-gramas (PLE/Engram):** só na camada 2 (`ple_layer_ids: [2]`), n-grama 3, 8 cabeças por n-grama, dimensão 2048, base de 10 milhões de entradas, dividida em 128 partes.
- **Rascunho MTP:** 1 camada de atenção cheia.
- **Hyper-connections:** 4 fluxos, posto baixo 256.
- **Visão:** o modelo traz visão (27 camadas). O motor de texto pode ignorá-la.

## Parâmetros por parte (texto, sem a tabela)

| Parte | Bilhões |
| --- | --- |
| Especialistas (40 × 256) | 32,21 |
| Atenção linear (30 camadas) | 1,01 |
| Embeddings / lm_head | 0,51 / 0,51 |
| Atenção cheia (10 camadas) | 0,27 |
| Especialista compartilhado | 0,13 |
| Roteador | 0,02 |
| **Soma** | **34,66** |

O resto dos 56,82 B (~22,2 B) é a tabela de n-gramas (~20,5 B pelas fontes), a visão e a camada MTP.

## Conta em bytes

- **Corpo em 4 bits** (Q4_K, ~4,5 bits por peso): ~19,5 GB. Com partes sensíveis em mais bits (~4,85 bits por peso), ~21,0 GB. O Q4_K_M do QUASAR, medido no PC, tem 21,5 GB: **cabe na meta de 22 GB em disco**.
- **Especialistas sozinhos:** ~18,1 GB em 4 bits. São 93% do corpo, e é neles que a compressão por parte rende.
- **Ativos por token:** ~2,95 B. A ~4,5 bits, cada token lê ~1,66 GB de pesos se nada estiver em cache. Isso explica os ~10 tokens/s medidos na CPU, limitados pela banda da RAM.
- **Cache de conversa (KV):** só as 10 camadas de atenção cheia guardam, 20 KiB por token em BF16 (~10 KiB em q8_0). São 320 MiB para 16 mil tokens e cerca de 5 GiB para 256 mil.
- **Estado recorrente:** 30 camadas × 2 MiB = **60 MiB**, fixo, qualquer que seja o tamanho da conversa. É isso que precisa ser salvo e restaurado no rascunho.
- **Tabela de n-gramas:** 11,5 GB em IQ4_NL, lida do SSD.

## Orçamento no PC do projeto (23,7 GB de RAM, 6 GB de placa)

| Onde | O que fica | Quanto |
| --- | --- | --- |
| RAM | Windows e programas | ~5 GB livres |
| RAM | conversa, estado recorrente e cache da tabela | ~2 GB |
| RAM | corpo: atenção, embeddings, compartilhado e especialistas mais usados | até ~16,7 GB |
| SSD | especialistas pouco usados (~4,8 GB do corpo) e a tabela (11,5 GB) | lidos sob demanda |
| Placa (quando liberada) | atenção e especialistas mais usados | até ~5,5 GB |

A medição da 68.2 confirma a conta: com o Q4_K_M, a RAM livre chegou a zero e o SSD foi lido a 3–4 GB/s, mas a geração ficou em 6 a 10 tokens/s. O custo exato da parte do corpo lida do SSD é medido na Fase 3 (critério 2 do plano).
