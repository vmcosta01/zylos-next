<!-- modelo: claude-fable-5.2 -->
## 1) O que este código faz de verdade

Não é infraestrutura: é o núcleo científico do quantizador.
- **Fim de `quantize_...` (dense)**: faz pad com zeros, calcula `Wr = Wp @ Rᵀ` (rotação hadamard), roda `C.ldlq_words(...)` (trellis/LDLQ com `C.TrellisCode`), reconstrói `Q` em float64 e registra `codes`, `scales`, `seed`, `width`, `bits`, e até `states` para retreino.
- **`quantize_embedding`**: quantiza a tabela de embeddings por bucket do plano (`spec["sizes"]`, `spec["programs"]`), com `seed0=7000`.
- **Métricas de sensibilidade**: `ple_metrics` (M = (PᵀP) ∘ E[ggᵀ] por camada), `layer_error` (erro relativo de saída, ignora posição 0), `output_sensitivity` (Fisher E[g gᵀ] por matriz), `guided_weights` (GuidedQuant com pesos de Fisher por token).
- **`token_weights`**: peso por token de calibração por entropia, `kl:<checkpoint>` ou `digits`/`results`.
- **`apply_gauge` / `gauge_activations` / `massive_channels` / `rotate_model`**: reescritas exatas (sem perda) antes de quantizar.
- **`KVQuant`**: cache KV quantizado *simulado* por hooks.
- **`quantize_row_groups`**, `routed`, `expert_matrices`, `expert_hidden`: MoE (gpt-oss transposto) e validação de grupos.

## 2) Algoritmos, formato, qualidade- **Quantização**: trellis/LDLQ com tabela de níveis de 4096 (12 bits), Lloyd–Max (`N.lloyd_max`, `lloyd_max_levels`), escalas por linha, rotações Hadamard aleatórias (bloqueadas em 128/256/512) — estilo QuIP/#proof-penalization.
- **Alocação de bits**: ponderada por sensibilidade — Fisher/KL por token com `gamma=1.0`, clamp `[floor=0.1, ceiling=100.0]`, média 1.
- **Formato**: códigos int16/uint8 + `scales` fp32 + seed da rotação + tabela; `lamq_export.Exporter` separa pesos do runtime. `text_mix_manifest` grava SHA-256 de cada janela.
- **Qualidade**: KL contra referência em holdout; sem KL puro, usa erro de camada e Fisher.

## 3) CPU vs GPU

- **GPU**: produtos de rotação largos, forward dos hooks de calibração, amostragem de logits (comentário: copiar 2048×248k para CPU custou ~12 s/janela).
- **CPU**: todo o caminho de precisão em `float64` (`.cpu().double()`), export, validação de grupos.

## 4) Números concretos
2048×248k logits; ~12 s/janela; tabela 4096/12 bits; escala 16 bits; grupos 1–8 com bits ∈ {1,2,3,4}; blocos 128/256/512; `seed0=7000`, `seed=1000+i`; clamp 0,1–100; `first_layer=4`, `k=4`.

## 5) Para o zylos

**Copiar**: `apply_gauge` + `massive_channels` (ganho grátis, exato); `output_sensitivity`/`ple_metrics` como *objetivo* de alocação de bits por expert; `token_weights` (KL-weighted calibration com clamp); `KVQuant.bits_per_token = n_kv*(hd*b+16)` — direto para o orçamento de 23,7 GB RAM + 6 GB VRAM; `text_mix_manifest` (reprodutibilidade); invariantes de `quantize_row_groups` (cobrir cada linha exatamente uma vez).

**Não serve**: o trellis/LDLQ + float64 em CPU (lento demais num i5-13420H para re-quantizar dezenas de GB de experts); `rotate_model` (memória de pico incompatível); o caminho de retreino via `states` (precisa de RAM/VRAM que você não tem); assumptions gpt-oss/Apple Silicon.

— claude-fable-5.2 via GhostCLI · entrada 7682 / saída 2594 tokens
