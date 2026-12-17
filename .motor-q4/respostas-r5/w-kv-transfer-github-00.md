<!-- modelo: claude-sonnet-5-5 -->
## 1) Técnicas com números

- **Base comum:** mapeamento ridge fechado por camada de destino, top‑k de camadas‑fonte, remoção/reaplicação de RoPE no K, V mapeado direto (arXiv:2608.03893, Heo et al./NVIDIA). Reimplementações: `alesha-pro/vllm-cross-model-kv`, `spotta85/kvbridge`, `Susmith4710/kvtransfer`, `crzyc0d3r/kv-cache-transfer-lab`.
- `alesha-pro/vllm-cross-model-kv` (Qwen3‑0.6B→1.7B, BF16, 2×RTX 3090 PCIe 3.0): R² K 0.760 / V 0.625; HellaSwag‑1000 retenção 0.940; WikiText‑2 tail‑PPL ratio 1.100; em 32K, TTFT 1645 ms vs 3657 ms de prefill (2.22x), mapper 626 ms (5.8x); qualidade melhora com o comprimento (ratio 1.090 em 1K → 1.0022 em 32K); fit ~15 min; 0 falhas de import (tudo falha *closed* → recompute).
- `spotta85/kvbridge` (1.7B→4B, 28→36 camadas, 500 seq. FineWeb‑Edu×1024): 16K → **290 ms vs 1270 ms**; retenção 83.7% (k=12), 83.4% (k=8), floor‑norm 72.4%, ppl 13.25.
- `Susmith4710/kvtransfer` (DGX Spark, 128 GB unificada): 95.4% (4B→8B) e 86.4% (1.7B→8B); mapper ~2x mais rápido que re‑ler. O paper reporta 73–98% e 2.7–25x (14B→32B @32K: 278 vs 6975 ms) em 8×H100.
- `WHU-XingyuQu/CacheBridge` (arXiv:2609.00891): compact head assignment (1 head‑fonte por head‑destino, affine ridge), calibração por *attention‑readout*, pipeline com double buffering instalando direto em paged KV, e **política online** de transferir vs re‑prefill conforme demanda e memória GPU.
- `drongzzz0/scd-icml` (A800, vLLM V1): Reuse por camada + Patch SwiGLU aprendido; TTFT 1024 tok: 30.27 vs 80.79 ms (2.67x); conversão 1.64x (4.28→2.61 ms); scatter stream‑ordered no lugar de `cudaDeviceSynchronize`, CUDA Graphs com zero hooks.
- `souvikDevloper/kvbridge`: gates de shape/arquitetura/numérico/latência/**logit‑KL** com fallback explícito, artefatos SafeTensors+SHA‑256, estatísticas centradas (Chan/Welford) e planejador: 14B→32B k=8 = 1.073.872.896 parâmetros (4.0005 GiB FP32) + ~0.56 GiB de estatísticas por bloco.
- Métricas de aceite padrão: R² held‑out, cosseno de attention‑output, logit‑KL, acordo de próximo token (`metrics.py` do `Susmith4710/kvtransfer`).

## 2) O que funciona na prática (e o que falhou)

Aviso: esta parte 1 traz só repositórios — não há posts do r/LocalLLaMA/HN no material, então a "opinião de usuários" aqui é medição dos próprios autores.
- **Funciona:** `scd-icml` prova paridade de conversão (64 tensores BF16 idênticos à referência em 4 entradas CMRC); `alesha-pro` prova que falha vira miss visível, nunca decode silencioso em cache quebrado.
- **Falha (importante):** `souvikDevloper/kvbridge` — corrida real em Tesla‑T4 (Qwen3 0.6B→1.7B) completou mas **reprovou os dois quality gates preregistrados** apesar do ganho de velocidade medido; só R²>0.999998 em briquedo synthetic.
- `ravisankarg/cross-model-kv-transfer-guide`: geometria combinada (nº de KV heads e head_dim) **não garante** sucesso — retenção média de 42% a 98% entre pares do paper.
- `scd-icml`: no modo **E** (somando o prefill da fonte) é *mais lento* que o nativo (512 tok: 89.58 vs 52.99 ms; 1024: 116.53 vs 80.79). Só o modo H (cache já pronto) ganha.
- `kvbridge` (spotta85): conteúdo semântico transfré "quase intacto"; **identificadores literais esgarçam** (HR‑2291 vs HR‑2291‑B), e sem contexto alucina.
- `ahmeterturkmennn`: 50 sequências vs 500 do paper, variante sem RoPE incompleta, sem validação downstream — auto‑deklarado não‑fiel.
## 3) O que o zylos deve copiar/combinar
1. **O gate de qualidade do `souvikDevloper`** (logit‑KL + acordos + fallback para recompute) é a única barreira que teria pegado o fracasso em T4. Para o "decompilador" de arquivos de modelo, o mesmo padrão (artefato versionado, SHA‑256, gates, fallback visível) é exatamente a disciplina de abrir/reescrever GGUF sem destruir qualidade.
2. **A política online do `CacheBridge`** encaixa literalmente no roteador que o zylos quer: o roteador escolhe o modelo, o sistema decide transferir ou re‑prefill conforme memória disponível — chave para não travar com 6 GB de VRAM + 23.7 GB de RAM.
3. **Recompute da suffix ≤16 tokens** (`alesha-pro`) para o alvo sempre produzir os próprios logits — barato e remove o modo "cache corrompido passa silencioso".
4. **k=12 no `kvbridge`** como ponto de partida de Pareto (83.7% retenção) — não maximizar k, pois ppl cai e retenção estagna.5. **Fitar offline, rodar barato:** o ganho só existe com cache da fonte já pronto; logo, o drafter/roteador pequeno deve residir residente, e o mapper pré‑compilado em GPU (`scd-icml` CompiledICMLPlan).

## 4) Hype / não serve para este PC

- `CacheBridge` completo (14B→32B, TP4+TP4, 8 GPUs, SGLang) e `lipet2k` (RTX PRO 6000): fora de alcance; além disso `lipet2k` não publica resultados.
- `jasujanish/cache_transfer`: mede cold‑TTFT em H100 via Modal; protocolo próprio, resultados legados explicitamente não comparáveis.
- Briquedos (`ravisankarg`, `crzyc0d3r`, `souvikDevloper` micro/small/medium): servem só para validar a álgebra — R² 0.99999 não é evidência de qualidade.
- Um alvo ~4 bits MoE 35B‑A3B não tem "irmão" local garantido: o par precisa de mesmo tokenizer e mesma geometria KV (`alesha-pro`, `kvbridge`). Sem um pequeno da mesma família carregável junto, o KV‑transfer não se aplica — e o artefato de 4.0005 GiB FP32 do planejador é irrelevante contra o próprio modelo.

— claude-sonnet-5-5 via GhostCLI · entrada 13547 / saída 6133 tokens
