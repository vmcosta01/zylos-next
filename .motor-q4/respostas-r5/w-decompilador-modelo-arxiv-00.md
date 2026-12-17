<!-- modelo: claude-sonnet-5-5 -->
# Nota de honestidade primeiro

O material que você me passou **não contém nada sobre quantização 4-bit, MoE, offload SSD+RAM+VRAM, speculative decoding nem GGUF/llama.cpp**. É um dump de resumos do arXiv onde a busca por "decompilador-modelo/surgery" pegou majoritariamente **falsos positivos**: cirurgias matemáticas e cirurgias médicas (`An introduction to algebraic surgery`, math/0008071; `Naturality of Heegaard Floer…`, 1509.01511; `Smooth Yamabe invariant and surgery`, 0804.1418; `Analysis of Executional and Procedural Errors in Dry-lab Robotic Surgery`, 2106.11962). **Não há nenhum repositório GitHub, nenhum post do r/LocalLLaMA e nenhum Hacker News** no corpus. Onde eu não puder afirmar, digo que não há dado.

## (1) Ideias concretas do corpus, com números

- **CATP-LLM (2411.16313v3)** — planejamento de ferramentas *consciente de custo*: uma "tool planning language" para planos multi-ramo não sequenciais + RL offline consciente de custo. Mede: **melhora média de 1,5%–93,9% em qualidade de plano, superando GPT-4 mesmo com backbone Llama2-7B**; introduce o dataset **OpenCATP com 11.100 amostras**.- **Small LLMs Are Weak Tool Learners (2401.07324v3)** — decompõe agente em **planner / caller / summarizer**, cada um um LLM pequeno, com treinamento em dois estágios (fine-tune no dataset completo → fine-tunes específicos por sub-tarefa). *O resumo fornecido não traz números.*
- **ToFu (2610.13651v1)** — fronteira de confiança LLM-orquestrador-ferramenta; deriva checagens semânticas dos metadados das tools + corpus de sanitizadores guiado por CWE, gerando harnesses de fuzzing e oráculos semânticos. Mede: **3405 tools em 273 servidores MCP; bugs verificados em 343 tools em 118 servidores**.
- **YouZhi (2606.05868v1)** — transição **GQA→MLA adaptativa por camada** (tamanho FreqFold por camada) para comprimir KV-cache minimizando degradação de PPL. Mede: **até 35% menos degradação de PPL vs. baseline uniforme**; YouZhi-7B **+12,3%** de score e **2,69×** de concorrência; 14B **+7,0%** e **2,43×**.- **VeriEdit-Bench (2610.04381v1)** — avaliação determinística de edições: **1.740 casos** compilados de **153 SVGs**, com masks exatas de edição e quatro eixos (fidelidade, preservação, localização, magnitude); avaliando **onze editores**, o melhor fica longe do crédito total e **ranking inverte entre operações**.- **DFVEdit (2506.20967v2)** — edição de vídeo zero-shot sem alterar atenção nem fine-tuning, operando sobre latentes limpos: **≥20× speed-up e 85% de redução de memória** (domínio: Video DiTs, como Claude Sonnet 5.5X/Wan2.1).

## (2) O que funciona na prática segundo usuários
**Não há como responder.** O corpus não tem nenhuma fonte de usuário (Reddit/HN/issues). Só há claims de autores de paper, todos autoinseridos. Qualquer "relato de usuário" aqui seria inventado.

## (3) O que o zylos deveria copiar/combinar
1. **Roteador multi-LLM pequeno em vez de um único modelo grande** — a decomposição planner/caller/summarizer (2401.07324v3) é exatamente a arquitetura que você descreveu, e o paper existe para habilitar modelos pequenos. Combine com CATP-LLM: seu roteador deve **custear** cada rota (decompilador vs. rascunho especulativo vs. offload para RAM) — o plano "gratuito em qualidade e caro em RAM/VRAM" é o erro que o 2411.16313v3 afirma corrigir.
2. **Compressão heterogênea por camada** — a lição transferível do YouZhi é *não* aplicar tamanho de compressão uniforme: "layer-adaptive … maximizing KV-cache compression while minimizing perplexity degradation", com **até 35%** menos degradação (2606.05868v1). Isso é o análogo conceitual correto de um 4-bit *não uniforme* nos 56,8 B do Qwen4-35B-A3B.
3. **Benchmark determinístico para o "decompilador"** — copiar o design do VeriEdit-Bench (2610.04381v1): alvo exato conhecido + mask do que mudou + eixos de fidelidade/preservação/localização. Para um decompilador isso vira **round-trip verificável** (binário→pseudo-código→binário) com score, em vez de "parece plausível". E o achado de que **ranking inverte entre operações** é um alerta direto: teste decompilação e reescrita separadamente.
4. **Sanitização de argumentos** — o ToFu mostra que **343 tools em 118 servidores** não impõem a semântica documentada. Para o zylos, executar comandos gerados por um modelo de 4-bit local exige validação/limitação de argumentos antes de tocar disco ou subprocessos (2610.13651v1).

## (4) Hype / não serve para este PC

- **VocêZhi mede concorrência (2,69×/2,43×) em NPUs Ascend com vLLM-Ascend** — é throughput multi-usuário; irrelevante para um laptop de usuário único.
- **DFVEdit (20×/85%)** é vídeo-difusão; o número não transfele para LLM.
- **FreeMask (2409.20500v1)** e o restante de edição de vídeo: fora de escopo.
- **Tensor surgery (1606.04085)** — limite superior de rank de tensores via operação tipo cirurgia; elegantíssimo, **zero aplicabilidade** a quantização de MoE.
**Falta crítica:** nada no corpus dá KLD, PPL ou tokens/s de um MoE quantizado, nem orçamento de RAM/VRAM. Recolha material específico (llama.cpp/GGUF offload, MoE expert offload, EAGLE/speculative decoding) antes de decidir a estratégia de 4 bits.

— claude-sonnet-5-5 via GhostCLI · entrada 4745 / saída 3232 tokens
