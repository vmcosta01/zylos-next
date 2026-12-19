<!-- modelo: claude-opus-5-5 -->
## 1. Técnicas com número medido

- **Bits mistos por camada** — Acro748/…NVFP4-MXFP8-Basalt: experts NVFP4, MXFP8 só nas bordas 0–3 e 36–39, Q8_0 nas dense, int8 no head. KLD 0,1271 / 91,34% top‑1 (bordas MXFP8) vs 0,1292 / 91,31% (NVFP4 uniforme), mesma suíte (417 conversas, 205.459 linhas). 5,25 bpw médio nos 32,21 B de experts; bytes batem em 0,0006%.
- **PLE/engram como arquivo avulso** — banyohavlusu23/Qwen4-35B-A3B-PLE-Q8_0-GGUF: 21,76 GB; Q8_0 tem "~6% menos KLD que IQ4_NL" (11,5 GB).
- **Streaming da tabela em vez de residir** — Acro748: tabela de n‑gramas (~21,76 GB, ~metade do pack) lida com `ple-io direct` + cache de 4 MiB, nunca em VRAM; pico de geração ~14,8/16 GiB numa GPU de 16 GiB.
- **Offload de experts** — banyohavlusu23 (Fable 5): 8 GB VRAM → `Q4_K_M --n-cpu-moe 99`; 16 GB → `Q3_K_M --n-cpu-moe 8`; `-ot per_layer_token_embd=CPU`.
- **Spec decode nativo** — Acro748 (MTP oficial + DFlash2); CreeJee: `--drafter dflash --spec 4 --checkpoint-pool-mib 512`; IQ3_S já vem com DFlash2 + MTP 1207 + mmproj.
- **Stack de LoRAs corretivas** — Baguvics: adapter 44 MB (12,6%/13,9% de leaks; sem fix 45,6%/48,7%) + head rank‑11 de 5,5 MB → 3,9% no main set; head isolado 18/144 → 3/144, p=0,0001.
- **Destilação barata** — banyohavlusu23: LoRA r=32, 400 trajetórias, max_seq=4096, routers MoE congelados, alvo attention+GatedDeltaNet+shared_expert, merge FP32.
- **Corte de tokens** — ukisai Swift: "54,2% de redução mediana de thinking tokens" (citado por CreeJee).
- **Verificação por seção** — CreeJee: 20/20 PASS, cos do head_i8 0,998548; MXFP8 0,999965–0,999985; IQ3_S min_cos 0,999943. GSQ‑RCO: 3,25 bpw (29,08 GiB) e 3,50 bpw (30,01 GiB).
## 2. O que funciona e o que falha

- **Funciona (medido):** LoRA langleak em llama.cpp ≥13015, sem patch, quant Unsloth UD‑IQ4_XS, texto, thinking off (Baguvics).
- **Não testado:** LM Studio, Ollama, vLLM, MLX, outras quants, imagens, PEFT (Baguvics). Adapter não carrega em LM Studio/Ollama/Strata → exige merge. Custos do par: código em outra língua ainda quebra, nomes coreanos podem ser respellados, "vários pontos percentuais mais lento", 1 em 540 resposta em loop (japonês).
- **Sinal fraco:** loss em 50 steps — DeepSeek 1,0468→0,9951; Kimi 0,8353→0,4218; **Claude Opus 5.5 0,4617→0,4843 (piorou)** (banyohavlusu23).
- **Confunfo declarado:** tokenizers diferem do repo Heretic → comparações cross‑repo não são limpas (Acro748). O langleak‑bench é do próprio autor do fix, com aviso de conflito de interesse (Baguvics).

## 3. O que o zylos deve copiar/combinar

- **Espepinha + tabela separada:** exportar com `--no-ple` e um `--ple` único reusável (banyohavlusu23) — um download serve todos os seus variantes.- **Bits mistos** (Acro748) é a única técnica do lote com KLD/top‑1 *por região*; é onde se prova "melhor que todas" com métrica.
- **Streaming da PLE** com cache de linhas pequeno (Acro748) é o que faz SSD+RAM+GPU conviverem sem estourar; somar `--n-cpu-moe` como controle fino (banyohavlusu23).
- **Spec decode embutido no arquivo** (MTP + DFlash2, Acro748/CreeJee) e `--spec 4`.
- **Merge single‑pass FP32 a partir de BF16 puro** (CreeJee) para empilhar langleak + multilingual num pack só.
- **Proveniência verificável** como "decompilador": SHA256SUMS.txt (Acro748), `verification/*.json` com cos por seção (CreeJee), e o padrão "220 tensors tocados em F16, resto byte‑a‑byte do backbone" (banyohavlusu23) — é assim que round‑trip de arquivo se prova.
- **Congelar routers MoE** (banyohavlusu23) para o roteador externo não brigar com o interno; `--jinja` + `<tool_call>` nativo para acoplar agente (banyohavlusu23). Nenhum material deste lote mede decompilação de binários.

## 4. Hype / não serve ao PC

- **sm_120/Blackwell:** todo o lote Basalt é `sm_120` (CreeJee) — NVFP4 e MXFP8 não servem numa RTX 3050 Laptop.
- **Packs grandes demais:** MXFP8 57,63 GiB pede 48 GB+ VRAM/multi‑GPU; NVFP4‑Q8PLE pede 24–32 GB VRAM + 64 GB RAM (CreeJee). Com 23,7 GB de RAM, o PLE Q8_0 de 21,76 GB (banyohavlusu23) sozinho consome tudo → usar IQ4_NL 10,73–11,5 GB (CreeJee/Acro748).
- GSQ‑RCO a 29,08–30,01 GiB também passa da sua RAM.
- A linha "8 GB laptop → 48 GB+ RAM" (banyohavlusu23) não vale para você.
- 54,2% de thinking‑tokens é alegação de README, sem t/s medido (CreeJee).
- Distilações de 400 trajetórias/50 steps sem benchmark publicado: aposta, não ganho (banyohavlusu23).

— claude-opus-5-5 via GhostCLI · entrada 18276 / saída 8130 tokens
