<!-- modelo: claude-fable-5.2 -->
## 1) O que o código faz
- **`quantize_stage(i, L, Lr, stage, scaled)`**: para cada estágio (bloco de submódulos: q/k/v, o_proj, gate/up, down_proj), instala `forward_pre_hook`, roda `run_layer` sobre os chunks de calibração com `Stop()` para capturar `X`, acumula `H = XᵀX/n_tok` no modelo quantizado e `D = (X−X̃)ᵀX̃` no modelo de referência, depois chama `best_word(...)`.
- **`best_word`**: envolve `word(p, target, H, seed, trellis, in_seed, out_rot, G)` — arredondamento otimizado contra a métrica H; com `--seeds` testa sementes Hadamard (`seed + 7919*t`) e fica a de menor erro `E H Eᵀ`.
- **`cross_target`/`cross_maps`/`cross_cv`/`cross_rounded`**: termo cruzado e validação.
- **`quantize_embedding`** (embed/head/PLE), **`quantize_row_groups`** + `row_plan`, **`layer_args`/`layer0_inputs`**, `remember_capture`/`EXPORT`/`CODES` (artefatos).
## 2) Algoritmos

- **Alvo**: `W* = W(I + (H+λI)⁻¹Dᵀ)ᵀ`, λ = `args.lam · mean(diag H)`; `stream_cancel` adiciona `Fit` (regressão do erro do fluxo sobre a entrada da matriz).
- **Calibração**: chunks de texto, dois forwards (ref e quantizado), `n_tok` normaliza, `guided` dá peso por token (`wq`).
- **Alocação de bits**: por grupo de linhas (`row_plan`, `groups = rows

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-fable-5.2 via GhostCLI · entrada 7166 / saída 3000 tokens
