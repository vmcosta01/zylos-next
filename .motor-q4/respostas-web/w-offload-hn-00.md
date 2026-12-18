<!-- modelo: claude-fable-5.2 -->
## Aviso sobre a fonte

O `offload__hn.json` traz **25 itens, apenas metadados** (título, URL, pontos, data) — não há corpo de comentários, tabelas de benchmark, KLD nem PPL. Os únicos números que existem no material são os que estão dentro dos próprios títulos. Todo o resto abaixo é sinalização de atenção (pontos no HN), não medição.

## 1) Técnicas que aparecem (com a numeração disponível)

- **PowerInfer** — `SJTU-IPADS/PowerInfer`, "High-Speed Large Language Model Serving on PCs with Consumer-Grade GPUs", **417 pontos** (2023-12-20): é o item mais respeitado do corpus. GPU consumidora + CPU para o que não cabe. Nenhum tok/s no material.
- **PowerInfer-2** — `powerinfer.ai/v2` / arXiv 2406.06282, **1 ponto**: versão smartphone.
- **LLM in a Flash** — arXiv 2312.11514, aparece **4x** (252, 18, 12 pontos + tweet de 15): a referência canônica para inferência com memória limitada, incluindo "rodar de SSD". O material só traz título/links — nenhum número.- **KTransformers** — `kvcache-ai/ktransformers`: "236B Model and 1M Context on Local Machines" (**20 pontos**) e "671B DeepSeek-R1 on a Single Machine — **286 tokens/s de prefill**" (**14 pontos**). Este é o **único número de throughput de todo o corpus**. Phoronix (0.7): amplia AVX-512 para AMD EPYC.
- **runNburn** — `coderredlab/runNburn`, **11 pontos**: "295B MoE de um GGUF de 98 GB em desktop de 64 GB de RAM".
- **HotPin** — Ask HN, **14 pontos, sem URL**: "lossless 120B MoE em 24 GB RAM (CPU, 50 loc)". Sem repositório, nada verificável.
- **Ask HN: Why no inference directly from flash/SSD?** (1 ponto) e **edge inference** (7 pontos): só perguntas, sem respostas no material.

## 2) O que funciona na prática / o que falhou

Não existe no material **nenhum relato de usuário, falha ou medição**. O que se pode dizer é a ordem de atenção: PowerInfer (417) > LLM in a Flash (252) > TrnRT (54) > KTransformers (20/14) > HotPin (14) > runNburn (11) > Ask HNs (7/1/1). Cuidado com dois artefatos de coleta: **duplicatas** (LLM in a Flash 4x, PowerInfer/PowerInfer-2 várias vezes) inflando consenso, e as três entradas mais fracas justamente **sem link** — logo, nada documenta fracasso.
## 3) O que o zylos deve copiar/combinar

- **Partição hot/cold no estilo PowerInfer**, adaptada a MoE: com ~3 B ativos de 56,8 B, guardar atenção + KV cache + experts "quentes" nos 6 GB da RTX 3050, o pool frio de experts nos 23,7 GB de RAM e a cauda em mmap do NVMe (a ideia de streaming de GGUF do **runNburn**, a tese do **LLM in a Flash**). É a única combinação que usa SSD+RAM+GPU **sem disputar a mesma memória**.
- **Separar prefill e decode** como faz o KTransformers: o único dado duro do corpus (286 t/s de prefill) indica que o gargalo publicitado é o prefill — e prefill é compute-bound, portanto é onde a 3050 deve ficar; decode é memory-bound e tolera RAM/NVMe.
- **Degraus explícitos VRAM → RAM → NVMe** com política de prefetch previsível: o roteador e o rascunho especulativo precisam viver **100% em VRAM/RAM** para nunca serem eles a acionar o SSD.
- **Sobre "~4 bits melhor que todas as existentes": o material não menciona quantização, KLD, PPL nem Qwen4-35B-A3B em nenhum ponto.** O zylos teria que construir o próprio harness de avaliação; não há base neste corpus para alegar superioridade. Roteador, rascunho e "decompilador" também não aparecem.

## 4) Hype / não serve para o i5-13420H

- **PowerInfer-2** (celular), **TrnRT** (AWS Trainium), **KTransformers 0.7 AVX-512/EPYC**: caminhos de servidor/mobile, não de laptop. (Que um i5-13420H não aproveite AVX-512 é conhecimento externo — não está no material.)
- **295B / 671B** (runNburn, KTransformers): prova de conceito impressionante, fora da nossa faixa de 56,8 B totais.
- **Ruído de coleta**: `maxlit/powerindex`, MeshGPT, 3Blue1Brown "Visualizing Attention", "You could have invented transformers from memory" — nada a ver com offload.
- **Pontos de HN como evidência de qualidade**: atenção ≠ medição. Qualquer claim de "melhor que todas" precisa vir de números que este corpus simplesmente não contém.

— claude-fable-5.2 via GhostCLI · entrada 2225 / saída 4525 tokens
