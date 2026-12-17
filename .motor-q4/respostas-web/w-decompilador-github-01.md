<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas com número (só o que o material traz)
- **albertan017/LLM4Decompile (7.369★)**: duas frentes — `-End` (binário→C direto) e `-Ref` (refina pseudocódigo do Ghidra). V1.5 (15B tokens, ctx 4.096): “over 100% improvement” vs. modelo anterior; `6.7b-uo` ≈ **0,219** re-executabilidade média; `9B-v2` (Yi-Coder-9B): **0,6494** re-executabilidade; `22B-V2` supera `6.7B-V1.5` em **+40,1%** (treinado com 2B tokens sobre Ghidra). Dados: `decompile-ghidra-100k` (100k amostras, 25k por nível de otimização; treino ~3,5h numa A100 40G, <US$20, **0,26** re-exec) e `decompile-bench` (2M pares p/ treino, 70k p/ eval). **SK²Decompile**: 2 fases — *Skeleton* (estrutura, `struct-6.7b`) e *Skin* (nomes, `ident-6.7b`). Alvo: Linux x86_64, O0–O3.
- **kiritoAlex/Assembly-Tokenizer-for-LLM4decompile (12★)**: BPE de 4.000 instruções (AnghaBench) fundido ao tokenizer do Llama-7B (32.000) → 33.892; em **1.000.000** de instruções: 12.799.198 → 9.266.896 tokens = **27,60%** a menos; preserva `endbr`/`callq` (o outro parte em `end`/`br`).
- **Lemu777/react-decompile (v1.2.0)**: 5 camadas — L0 *autopilot* (checkpoint, retomada, escrita por passo), L1 ReAct, L2 swarm (DAG + blackboard + gate), L3 REA/LLM4Decompile/Unlimited-SVG (42 ferramentas), L4 anything2rust (baseline comportamental → transpilar → red/blue diff). Tamanhos: 1.3b-v2 2,69 GB; 6.7b-v2 13,48 GB; 9b-v2 17,66 GB; 22b-v2 44,50 GB; 33b 66,69 GB.
- **Paper “carrier effect”** (Juliet v1.3, Ghidra 12.2, Ollama em RTX 4080, qwen2.5-coder:7b/llama3.1:8b/gemma3:12b): nomes e strings alteram o veredicto de explorabilidade **até 1,5/10**, significativo após correção Holm; **maior** em CVEs reais (233 funções PrimeVul) que em Juliet; não atenua do source ao binário e *strip* não remove. O modelo frontier recusa **27%** dos prompts decompilados (**77%** stripped), e a “estabilidade é parcialmente memorização de benchmark”. Compilar CVEs reais p/ objeto: yield ~**6%**.
- **AnvitDevadiga/ree (1★)**: pré-limpeza **estática** de decoys/injeções antes do modelo ler; CLI + MCP. **fdehonor/cleanroom-rebuild**: MCP local de 21 ferramentas, inferência GPU-first com CUDA/eGPU/Intel XPU/DirectML/CPU fallback, app de status sem LLM com polling de 2s.
- **Atenção**: não há **nenhum** número de KLD, PPL, velocidade (t/s) ou RAM neste material.

## 2) O que funciona vs. o que falhou

**Funciona (medido):** o caminho `-Ref` sobre saída do Ghidra (+40,1%), o tokenizer expandido (27,60%, 1M instruções) e a métrica de re-executabilidade (0,6494 / 0,26 / 0,219). **Falhou ou não foi provado:** `nijiinhell` (50 programas pequenos, só Colab, sem números); forks vazios — KingKratus, hyper93-gpt, Taylor-eOS, `BigBroes/LLM4Decompile_ARM`, blend-tea; `alisyyed` (“Omni-Nexus v1.4”) é só tagline; REE tem 1 estrela e badge “0 injection leaks” sem metodologia no material; o próprio paper admite que o braço com CVEs reais não fechou (~6% de yield). Ninguém mediu nada no nosso hardware.

## 3) O que o zylos copia/combinaria
1. **Ghidra primeiro, LLM só refina** (LLM4Decompile `-Ref`, +40,1%): estrutura vem do Ghidra; o 4-bit faz nome/clareza. É o que dá qualidade com peso pequeno.
2. **SK²Decompile como arquitetura do roteador**: *skeleton* e *skin* são dois modelos minúsculos especializados — encaixa literalmente em “roteador de decisão + rascunho especulativo”, e permite validar estrutura antes de gastar tokens em nomes.
3. **Tokenizer/BBPE próprio** (27,60% menos tokens): com ~3B ativos e KV curto, menos tokens = mais contexto e mais t/s no i5-13420H/3050. É o ganho mais barato e mensurado de todo o material.
4. **Aceitar só re-executabilidade** como benchmark interno (recompilar e rodar), no padrão 0.6494/0.26 — não “parece C”.
5. **L0 autopilot do react-decompile** (checkpoint + escrita por passo + retomada) e o padrão multi-backend do cleanroom-rebuild (CUDA→eGPU→DirectML→CPU) é o que evita travar ao derrubar VRAM→RAM→NVMe.
6. **Higiene de prompt**: neutralizar nomes/strings antes de inferir (viés de até 1,5/10); com strip, medir viés e recusa (27%/77%).

## 4) Hype / não serve ao PC
- 22B-V2 (44,50 GB) e 33B (66,69 GB) são inviáveis em 6 GB de VRAM; plausível só 1,3B (2,69 GB) e, no máximo, 6,7B em NVMe com streaming — e o material **não** dá t/s nem RAM, então não prometemos número.
- Swarm multi-agente, anything2rust e Unlimited-SVG: zero medida; é UX, não throughput.
- Windows Sandbox/Hyper-V exige edição Pro/Enterprise/Edu e “fails closed” no Home (cleanroom-rebuild) — overhead pesado num laptop de 6 GB.
- O paper rodou em RTX 4080 com ctx 8192; não extrapolamos para 3050.- Este material **não** cobre quantização ~4-bit de MoE, roteador nem rascunho especulativo (0 números): não serve de base para essas decisões.

— claude-sonnet-5-5 via GhostCLI · entrada 10954 / saída 5448 tokens
