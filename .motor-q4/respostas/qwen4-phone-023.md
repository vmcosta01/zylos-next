<!-- modelo: claude-fable-5.2 -->
## 1) O que o código faz de verdadeÉ **inferência + especulação**, não treinamento nem quantização.
- Bloco MTP (multi-token prediction): lê `tok_embd` via `embed_row`/`dequant_row`, normaliza com `rms_scale`, monta buffer concatenado `[e | h]` e chama `quant_rows(&W.a_mid, mat_act_type(&m->mtp_eh), …)` → `Act`, depois `run_mm(&MMJ{...}, 1)`. Empacota com `hc_mix`/`hc_combine` (hyper-connections), roda `layer_attn`/`layer_ffn`, e com `want_logits` faz argmax em `mtp_logits` devolvendo `draft_ids[best]` e `*pmax` (confiança = 1/Σexp).
- Truque útil: salva/restaura `ms->n_past = save` para rodar o head draft numa posição de KV diferente sem corromper o estado principal.
- `state_copy_prefix`, `qsa_copy`, `state_copy_nokv`, `state_copy`: copiam KV (`kc/vc`), estado recorrente (`gdn_state`, `conv_state`, `ple_state`), `tok_hist` — permitindo várias configs de decode a partir do mesmo prefill. `state_copy_nokv` existe explicitamente para "custar poucos MB qualquer que seja o contexto".

## 2) Quantização, calibração, formato, qualidade
**Não existe nada disso aqui.** Há apenas: tipo de peso (`type`/`data` + `dequant_row`) e **quantização dinâmica de ativações** (`quant_rows` → `Act`) imediatamente antes do matmul, com `alpha = 1.0f`. Sem calibração, sem KL, sem holdout, sem Alocação de bits por camada, sem parser de formato de arquivo, sem métrica de qualidade. Velocidade: só timers (`now_sec`, `mtp_prof[0..4]`, `prof_t`, `prof_bytes[P_MISC]`).## 3) CPU vs GPU

Tudo o que aparece é CPU: `memcpy`, SIMD manual com `#ifdef NORD_VSIG` (`vf4`, `vexpf4x`), cópias de estado. Não há kernel launch, streams, buffers pinned, nem cópias assíncronas. Qualquer GPU está escondida atrás de `run_mm`/backend — invisível neste trecho.

## 4) Números concretos
Quase nenhum benchmark. Só: KV e `ik/ikp` a **2 bytes/elemento** (fp16); estados e logits em **4 bytes**; `vf4` = 16 bytes / 4 lanes; pooling de blocos QSA com bloco `m->qsa`; `MAXT`; 5 buckets de profiling. Nenhum t/s, nenhuma métrica.

## 5) Para o zylos
**Copiar:**
- **Padrão `MMJ` + `run_mm`**: um único ponto de dispatch (tipo de peso × tipo de ativação). É o encaixe natural onde o pipeline de quantização 4-bit entra sem tocar no loop do modelo.
- **Separação KV ≠ estado recorrente** e `state_copy_nokv`: ideia valiosíssima em 23,7 GB de RAM — snapshots baratos porram speculation/beam sem estourar memória.
- **Quantizar ativação no matmul** (`quant_rows`): padrão correto para pesos 4-bit.
- **Contador de bytes (`prof_bytes`)**: em SSD+RAM+GPU o gargalo é tráfego de memória/PCIe, não FLOPs. É a métrica que o zylos precisa.
- **`pmax` do draft**: gate por confiança para aceitar/rejeitar tokens.

**Não serve:**
- Zero conteúdo de quantização/melhoria de modelo — para "quantizar e melhorar" o zylos precisa de outra coisa (GPTQ/AWQ estilo, mista por KL).
- `memcpy` integral de KV por config: em laptop isso **dobra** o footprint; usar compartilhamento de prefixo/CoW ou arena.
- Nenhuma política de paginação/offload SSD↔RAM↔GPU nem agendamento que evite travar o desktop — que é exatamente o objetivo do zylos, e aqui está ausente.

— claude-fable-5.2 via GhostCLI · entrada 3011 / saída 2665 tokens
