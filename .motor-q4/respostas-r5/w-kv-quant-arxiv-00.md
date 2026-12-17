<!-- modelo: claude-opus-5-5 -->
## 0. Cobertura do material (aviso)
O lote chegou **só com resumos do arXiv** — nada de repo GitHub, r/LocalLLaMA ou HN. E nenhum item mede um MoE 56,8B/3B ativo em ~4 bits, nem o i5‑13420H + RTX 3050 6 GB. Todas as cifras abaixo são de modelos de 1,7B–14B (ou hardware que não é o nosso). Extrapolar é arrisco.

## 1. Técnicas com número medido
- **KIVI** (2402.02750): keys *per‑channel*, values *per‑token*; 2‑bit tuning‑free; **2,6× menos pico de memória** (com pesos), até 4× batch maior.
- **KVQuant** (2401.18079): per‑channel + **pré‑RoPE** + datatype não‑uniforme por sensibilidade de camada + outliers denso‑esparso por vetor: **<0,1 PPL em 3‑bit** (Wikitext‑2/C4, Llama‑2/3, Mistral).
- **QAQ** (2403.04643): K e V têm sensibilidade distinta → quantizadores separados + outlier handling; **até 10× de compressão**. Código: `ClubieDong/KVCacheQuantization`.
- **PolyKV** (2604.24971): K int8/q8_0 + V 3‑bit TurboQuant (FWHT + Lloyd‑Max); **2,91× estável**; Llama‑3‑8B, 15 agentes/4K: 19,8 GB → **0,45 GB (97,7%)**, **+0,57% PPL**, BERTScore F1 0,928; PPL inverte para −0,26% com contexto coerente.
- **WitCert** (2607.28699): medidor runtime de risco por (camada, head, passo); gating leva fp8 raw‑cast de **22,8 → 79,7** no RULER (delta [+0.0,+0.8]); int8 certificado serve **1,88× mais tokens de KV**; sweep de 28 camadas: **0/28** perdem sozinhas.
- **ReST‑KV** (2605.08840): eviction com reconstrução de saída por camada + suavização espaço‑temporal: **+2,58% LongBench, +15,2% RULER, 10,61× menos latência de decode em 128k**.
- **Knowledge Packs** (2604.03270): KV pré‑computado; template errado custa **6–7pp**; certo: **0 divergências em 700 perguntas, até 95% menos tokens**; steering por deltas em values das camadas 33–66%, α ≤ 0,7.
- **Interface‑aware NVM** (2609.05764): metadado do KIVI ≈ **25% do KV**; alternativa guarda 1 escalar por vetor (**~3%**), dequant = lookup de 16 entradas + 1 multiplicação.
- **Imatrix** (2612.13071): em Q4_K_M, imatrix hostil restaura **18–46%** da queda de unlearning vs **0,4%** da quantização honesta.
- **llama.cpp 3–8 bit K‑quant** (2601.14277): protocolo (PPL + throughput prefill/decode + tamanho + tempo de quantização). **Armv9/llama.cpp** (2406.10816): prefill 1,6×, decode **24×**, memória 1/5 (Yitian 710, Qwen‑1.8B).## 2. O que funciona (e o que falha)
Sem testemunho de usuário no material; o que há é o medido pelos autores.
- **Funciona:** KIVI, KVQuant, QAQ, PolyKV, ReST‑KV, Knowledge Packs (com template exato).
- **Falha:** fp8 raw‑cast no RULER (22,8) — WitCert; a agressão só sobrevive por **cancelamento de erro entre camadas**, frágil fora do regime; equivalência de KV cache morre 6–7pp com template (2604.03270); imatrix é vetor de integridade, não detalhe (2612.13071).
- Nenhum runtime local supera vLLM (2511.05502) — o teto existe.

## 3. O que o zylos deve copiar/combinar
- **Base KV:** K per‑channel (KIVI) + pré‑RoPE (KVQuant) + K int8 / V 3‑bit rotacionado (PolyKV). Comprime o cache sem tocar nos pesos — encaixa nos 6 GB.
- **Overhead baixo é prioridade nº 1:** meta de ~3% de metadado e codebook compartilhado, não por‑grupo (2609.05764).
- **Roteador:** implementar o bound determinístico (band‑norm) do WitCert como gating por requisição — decisão em runtime, não média de benchmark.
- **"Decompilador"/reescrever arquivo:** o **imatrix é a alavanca real de qualidade por byte** (2612.13071). Em MoE, gaste bits por expert/camada medida e **grave o imatrix no arquivo** (ele nomeia mas não registra).
- **Rascunho especulativo:** Elastic‑Cache (2510.14973) dá o teste barato de drift no token mais atendido ("quando") e schedule por profundidade ("onde") — copiável como critério de aceitar/rejeitar.
- **Contexto longo:** eviction ReST‑KV + Knowledge Packs para system prompt/template, economizando prefill no i5.
- **Steering** por deltas em values (2604.03270) dá controle ao roteador sem retreinar.

## 4. Hype / fora do nosso PC
- 1M–10M de contexto em A100/8 GPUs (KVQuant) e 192 GB unificados (2511.05502): inalcançáveis.- Pool multi‑agente com 15 leitores (PolyKV): inútil em uso single‑user; pegue só a assimetria K/V.
- NVM on‑chip + crossbar analógico (2609.05764): hardware que não temos (mas copie a lição de metadado).
- 24× de decode (2406.10816) é ARM+int8; copie só vetorização e flags de compilador.
- Falsos positivos por nome: Kivi (Kubernetes), KiVi (quadrupede), Kivy/PDE, coded caching — ignorar.
- Machine‑checking em Lean 4 do WitCert é bonito; o valor prático é o bound determinístico.

— claude-opus-5-5 via GhostCLI · entrada 8316 / saída 6954 tokens
