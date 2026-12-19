<!-- modelo: claude-opus-5-5 -->
**Aviso sobre o material:** este "parte 3 de 3" não contém GitHub, r/LocalLLaMA nem Hacker News — só resumos do arXiv, e cerca de metade são artigos de física fora do tema (LHCb 1411.4413 e 2511.16564, GWTC‑4.0/5.0, DUNE 2408.12725, Euclid 2405.13491, ATLAS 0901.0512). Também não há nenhum número de tokens/s, RAM ou footprint de quantização 4‑bit de MoE. Isso limita as respostas (1) e (2).

## (1) Técnicas com números (todos dos resumos arXiv)

- **YouZhi‑LLM** (2606.05868): transição **GQA→MLA adaptativa por camada**, com tamanho de `FreqFold` por camada; reduz a degradação de PPL **em até 35%** vs. baseline uniforme; YouZhi‑7B: **+12,3%** no benchmark financeiro médio e **2,69×** de concorrência máxima; YouZhi‑14B: **+7,0%** e **2,43×**.
- **Highlight‑Then‑Summarize (H2S)** (2609.31382): "comprimir antes de raciocinar" com recompensa de processo; H2S‑14B com orçamento 128K entrada/4K saída faz **32,60** de média, **+10,17 pontos** sobre Qwen3.8‑27B, e mantém **97,1%** do desempenho de 16K com só 4K de saída. Dataset: 6.647 exemplos, contexto médio 43,9K tokens.- **ContextPipe** (2609.00749): montagem de contexto estilo banco de dados (Plan/Bind/Optimize/Execute/Feedback + `EXPLAIN ANALYZE`); em SWE‑bench Pro (subconjunto Qutebrowser): **−31%** de tokens, **−23%** de chamadas LLM, **−9%** de tempo de resposta — **mas com menor KV cache‑hit ratio**.
- **Oracle Agent Memory** (2607.13157): memória externalizada em banco; **93,8%** no LongMemEval e **~10,7× menos tokens** vs. histórico plano.
- **MemTrace** (2606.17328): 13 configurações de memória, 4 paradigmas; o gargalo é **uso de evidência, não recuperação** — a evidência era recuperável **10×** mais often do que ausente.
- **Roteamento por pergunta de clarificação**: Qulac (1907.06554, 198 tópicos TREC, 762 facets) — **uma** boa pergunta dá **>170%** de melhoria em P@1. "Knowing but Not Showing" (2605.25284): modelos reconhecem ambiguidade mas quase sempre respondem direto; contexto recuperado **piora** a propensão de perguntar.
- **M3‑Agent** (2508.09736, github.com/bytedance-seed/m3-agent): **+6,7% / +7,7% / +5,3%** em M3‑Bench‑robot/web e VideoMME‑long vs. o melhor agente com prompting.

## (2) O que funciona na prática segundo usuários

**Não há dados de usuários neste arquivo** — nenhuma percepção de latência, OOM, travamento ou trashing de SSD. O único "RELATO DE FALHA" disponível é dos próprios autores: ContextPipe mediu **queda de KV cache‑hit** (2609.00749) e MemTrace mostrou que **acurácia agregada esconde falhas** diferentes por idade do fato e tipo de pergunta (2606.17328). Nada aqui valida nada em hardware de consumidor.

## (3) O que o zylos deveria copiar/combinar

1. **H2S como pré‑passe obrigatório** (2609.31382): com ~3B ativos, cada token processado é caro; resumir primeiro com evidência marcada protege qualidade e corta entrada. É a alavanca com o maior número a favor no material.
2. **ContextPipe determinístico, mas com KV cache travado** (2609.00749): copie o `EXPLAIN ANALYZE` e o otimizador cache‑aware — num PC de 6 GB de VRAM o prefix cache é sua única "memória rápida" — mas **rejeite a parte que reduziu KV hits**, que é justamente o que nos derrubaria.
3. **Compressão de KV por camada, seletiva** (2606.05868): a lição do "adaptativo por camada" é que compressão uniforme degrada; aplique só onde há redundância e preserve as camadas que alimentam os experts mais roteados.
4. **Memória externa local** (Oracle 2607.13157): SQLite/duckdb em NVMe em vez de contexto longo; **10,7× menos tokens** é exatamente o que libera RAM para mapear pesos do MoE.
5. **Roteador com permissão de perguntar** (1907.06554): 170% de P@1 com uma pergunta justifica um gate de ambiguidade antes de escolher experts — mas "Knowing but Not Showing" avisa que o modelo não fará isso sozinho; a política precisa estar no código do zylos.
6. **Avaliação estilo MemTrace** (2606.17328): unidade = ponto de conhecimento, não linha de pergunta; meça "uso de evidência" separadamente.
## (4) Hype / não serve para o i5‑13420H + 6 GB
- **Concorrência 2,69×/2,43× e vLLM‑Ascend** (2606.05868): números de datacenter em NPU Huawei; irrelevantes para batch=1 em laptop.
- **Melon/Marto multimodal** (2402.07742, +90% com imagens): exige visão; fora do escopo.
- **A²RD vídeo longo** (2605.06924) e **M3‑Agent** (2508.09736): agentes multimodais multimodais/RL, peso e VRAM incompatíveis.
- **MRMMIA** (2605.27825): só importa se o zylos persistir memórias de usuário no SSD.
- **Os papers de física**: ruído do coletor; sinalize o erro na raspagem.
- **Falta crítica**: nenhum material cobre 4‑bit de MoE 56,8 B, streaming NVMe↔RAM↔VRAM, nem taxa de aceite de rascunho especulativo. Sem as partes 1 e 2 (ou benchmarks próprios), o objetivo "~4 bits melhor que todas" fica **sem métrica de referência**.

— claude-opus-5-5 via GhostCLI · entrada 7115 / saída 3612 tokens
