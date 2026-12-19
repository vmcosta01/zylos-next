<!-- modelo: claude-fable-5.2 -->
# Cartões (parte 2/3) — o que serve ao zylos num PC com 6 GB VRAM / 23,7 GB RAM

## 1) Técnicas e ideias concretas, com números citados

**GSQ‑RCO (CreeJee/Swift‑…‑GSQ‑RCO‑GGUF).** bpw calibrado por criticidade de expert: `IQ2_S` 2,75 bpw, `Q2_K_XL` 3,00 bpw (Q2 + Q4_K/IQ3_S nos críticos), `IQ3_XXS` 3,25, `IQ3_S` 3,50. Shard 1 de 13,19–16,02 GiB + PLE `IQ4_NL` 10,73 GiB = **23,91–26,75 GiB** (README). O repo publica `verification/fidelity_report.json`: cos de peso nos 130 tensors trunk média **0,999977** / mín **0,999943**; `output.weight` 0,999984; delta em 223.789 linhas ativas cos médio **0,999490**.
**Split de PLE.** `UD‑Q8_K_XL` (36,63 GiB) + PLE `Q8_0` 20,27 GiB "stays in host RAM rather than GPU VRAM" (CreeJee UD‑GGUF). Mesmo repo: `-ngl 99 -c 65536 -fa on --cache-type-k q8_0 --cache-type-v q8_0`.

**Merge único.** 190 módulos trunk (130 tensors GGUF) + `output.weight` puxados em BF16 puro, delta FP32 (Baguvics scale 1.0; LPFchan r=37, 0.80), quantizado **uma vez** para Q8_0 — "eliminating 2-bit/3-bit double-quantization drift" (GSQ‑RCO).
**LPFchan Multilingual‑Fix LoRA.** 17,67 MiB, rank‑37, só `output.weight`, resolvido por Ridge em activations (sem treino). v3.0: vazamento de inglês em alemão **30,2% → 11,9%** das respostas (2,82 → 0,64 por 1k palavras); latinos 26,7% → 0/14; PPL alemão **−0,84%**. AUROC dos detectores 0,9999–1,0000.

**Lemmy45 (oQ8e‑mtp).** A/B cego em 11 prompts alemães: **0 de 33** respostas com vazamento, vs **7** do base e **6** do Ungarbled‑v2. Autor chama: "A hint, not proof".
**Josyhf v2.0.** RTX 5060 Laptop 8 GB + 64 GB RAM, 32k ctx: mesmo pass rate de `mistral-small3.2:24b` e **~40% mais rápido no total**.

**Steering (Cudecnik).** Vetores em layers 4–39, refusal por projeção 12–29. Custo: **1,4–3,3% do decode**. Verbosity: medianas 160 vs 6.182 tokens; dose −0,015 encurta 1.569 → 769 caracteres; **±0,03 já quebra a geração (loops)**. Refusal: 25/25 recusas sem vetor → 1/25 com.
**Extras citados:** `netprojects` ("SSD-backed n-gram lookup"), `DFlash2 + 1207 MTP + PLE SSD offload`, MTP em `blk.40`, Strata `v3`, Basalt `sm_120` CUDA (NVFP4/MXFP8) — cartão de listagem inicial.

## 2) Funcionando vs falhando (relato de usuários/repositórios)Funciona: LoRA só no `output.weight` dá ganho multilíngue grande e barato (LPFchan); merge em Q8_0 preserva fidelidade (fidelity_report); KV q8_0 + flash‑attn (CreeJee).

Falhou: merge sobre grade oQe de 8 bit — "the 8-bit rounding error is about as large as the delta, so **only part of that adapter survives**" (Lemmy45). Steering: só `verbosity` confirmado em 50 held‑out por eixo; "a system prompt … raises the rubric score roughly an **order of magnitude more** than the vector". OOM: pedir o ctx máximo (1.048.576) mata o load em 8 GB "even with 64 GB of system RAM" (Josyhf).
## 3) O que o zylos deve copiar/combinar

- **Dois shards + PLE separada**: shard 1 em VRAM, PLE via mmap de NVMe/RAM. É a única alavanca que encaixa em 6 GB.
- **bpw heterogêneo tipo GSQ‑RCO**: mesmos bytes, menos degradação que quant uniforme; calibrar por criticidade de expert (MoE A3B).
- **Merge single‑pass + relatório de fidelidade obrigatório** — é exatamente a saída verificável que o "decompilador" do zylos deve emitir (SHA‑256 por shard + cos por tensor).
- **Rascunho especulativo**: MTP nativo em `blk.40` (Já "1207") **ou** n‑gram lookup de SSD (netprojects) — o Material não mede tok/s, então o zylos deve medir os dois.
- **Roteador de decisão**: usar steering como camada leve (1,4–3,3% de custo, arquivo separado, dose=numérico, scale 0 desliga) — combinado com prompt, não no lugar.
- **Fix multilíngue sempre presente**: o LoRA de 17 MiB é quase grátis e o `blk.40` do MTP compartilha `output.weight` (LPFchan) — cuidado de não perder o rascunho ao mergear.
## 4) Hype / inviável no nosso PC
- **Basalt `sm_120`**: é Blackwell; a 3050 Laptop é Ampere. Não serve.
- **`UD‑Q4_K_XL` e acima**: 33,87–56,90 GiB; as tabelas pedem 16–48 GB de VRAM.
- **PLE `Q8_0` (20,27 GiB) e oQ8e (~58 GB)**: os próprios cartões pedem "64 GB+ RAM hosts". Nós temos 23,7 GB.- **MLX/Splash/oQ8e‑mtp**: Apple Silicon.
- **Steering como controle fino**: hype — 4 de 5 eixos sem efeito confirmado (Cudecnik).
- **Nenhuma fonte mede velocidade num 6 GB VRAM.** Todo número de tok/s do material é de 8 GB+ e RAM 64 GB+.

— claude-fable-5.2 via GhostCLI · entrada 17721 / saída 4861 tokens
