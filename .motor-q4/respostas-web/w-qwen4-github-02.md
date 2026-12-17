<!-- modelo: claude-fable-5.2 -->
## 1) Técnicas concretas e números medidos

- **Cache dinâmico de especialistas**: `--cpu-moe` + `--moe-cache-mib 20480` faz o decode Q8_0 sustentado ir de **52 t/s** (split estático `-ncmoe 20`) para **133–148 t/s (2,5×)** — ibockowsky/qwen4-llama-bench.
- **Streaming de especialistas do SSD com overlap**: QVex (Ry682/QVex) mantém os densos na RAM, especialistas em cache LRU e "a GPU calcula os especialistas em cache enquanto os faltantes carregam do SSD": **8,5–12 tok/s, 0,34–0,40 J/tok** num MacBook Air 16 GB.
- **KV quantizado com row lists**: patch `4912669` do alchemistkiv/qwen4-3090-lab entrega as ~2.300 linhas escolhidas pelo indexador ao kernel de flash-attention → KLD **0.0116 vs 0.0117** do caminho stock, decode **+28% a 32K**, **−750 MiB** de VRAM. Com `--kv-offload-sparse`: ~4,5 GB a 512K e 9 GB a 1M.
- **K/V em RAM pinned + prefix caching**: Luke458/qwen4-35b-exl3-rdna4 serve 256k com atenção em host pinned (2 GiB) + tabela n-gram de 38 GiB page-cached (testado com 62 GB de RAM); prefill ~3.000–3.200 tok/s em 137k, **4.430 tok/s** num prompt de 7k (2× mais rápido após o patch de kernel `0014`).
- **Speculative decoding**: MTP-3 **208 tok/s** offline vs **124,8–136,9** plain (Luke458); aceitação MTP **63,0–65,9%** (ibockowsky); DFlash2 com **91–92%** de aceitação e **243 tok/s a 1M** (alchemistkiv).
- **Qualidade do 4-bit**: perfil `512k-iq4xs-vision` do alchemistkiv mede **KLD 0.0354** vs UD-Q4_K_XL com KV F16.
- **Motor próprio vence llama.cpp**: Scream-P100 mede **155,7 vs 42 tok/s** de escrita e **1.889 vs 554** de leitura nas mesmas duas P100.

## 2) O que funciona na prática (e o que falhou)

- **Funciona**: yoga-ai (francescobianco) roda Qwen4 a **17 tok/s (20–22 com MTP)**, prefill **200 tok/s**, **10/10** no agente, com layout K-quants gerado localmente de Q8_0 + imatrix (`scripts/retype.py`) e a tabela n-gram de 11,5 GB só via mmap do SSD.- **Falha**: kernels IQ são **lentos** no Xe-LPG (11 vs 17 tok/s no mesmo modelo, yoga-ai). DFlash2 em prosa cai para **75–85 tok/s** "porque o rascunho erra prosa" (alchemistkiv). `ubatch-size 4096` e `spec-draft-p-min 0.5` cortam **40–50%** e derramam para *Shared GPU Memory* no Windows (ibockowsky) — exatamente o travamento a evitar. E UD-Q4_K_XL faz **10/32** em código isolado vs **32/32** do Q8_0 (ibockowsky).
## 3) O que o zylos deve copiar/combinar

1. **Precisão híbrida**: densos/atenção em bits altos, só os 256 especialistas em ~4 bits — único arranjo em que o código não desaba (ibockowsky: 32/32 vs 10/32).
2. **Cache de especialistas quentes nos 6 GB + prefetch NVMe** do passo anterior (ibockowsky + QVex): é a origem dos 2,5× e permite usar RAM+SSD+GPU ao mesmo tempo.
3. **Reduzir bytes lidos por token**: meta ~1,6 GB/tok vs ~2,3 do yoga-ai (roadmap do repo) — num i5-13420H com DDR5 banda é o teto.
4. **MTP exato com rollback** ao rejeitar (QVex) + DFlash2 **só para código** (91–92% de aceitação), desligado em prosa (alchemistkiv).
5. **Roteador por faixa de tarefa**, baseado nos tracks do arielfikru/qwen4-quant-duel: sem LiveCodeBench os quants baixos vencem; sem GPQA o Gemma vence quase tudo → código pede bits altos, conhecimento pede bits baixos. E, como no ibockowsky (`--models-max 1`), o roteador nunca pode carregar dois modelos em 6 GB.
6. **Governor térmico** (Eco 70/Balanced 80/Max 95, QVex) + `system-tune.sh` do yoga-ai: laptop 3050 estrangula.
7. **"Decompilador"**: nada no material cobre reescrever arquivos/binários. O mais próximo é o retype local de Q8_0+imatrix (yoga-ai) e ler pesos no formato GGUF direto com kernels próprios (QVex). Tratar como pesquisa própria, não cópia.

## 4) Hype ou o que não serve aqui

- **SGLang/vLLM em 2× DGX Spark** (KV 4,23M tokens, 786–836 tok/s a c=22, ~58 GB de disco por nó): escala inatingível.
- **Contexto 512K/1M**: 9 GB de KV offload não cabem em 23,7 GB junto do modelo; mirar 64K, como o yoga-ai.
- **1–2 bits**: perde para o Gemma 4 12B Q4_K_M (−2,4 a −5,2 pontos, IC 95% exclui zero); Strata Compact perde 10,6 (quant-duel).- **Looped adapter**: −46…−49% em thinking tokens mas ~1,8× mais lento em matemática e −24% tok/s a T=2 (freetoken_rtx2080).- **NVFP4 W4A4, CUTLASS, kernels sm75** (freetoken): exigem hardware/datacenter; fica só a ideia de experts-only 4-bit + PLE em FP8.
- **Abliterated/Unbound** (slugger2333, Luke6allo 2.92 bpw): o material não mede qualidade.

— claude-fable-5.2 via GhostCLI · entrada 18332 / saída 6809 tokens
