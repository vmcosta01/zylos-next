<!-- modelo: claude-fable-5.2 -->
## 1) O que este código faz de verdade
É **loader puro**, nada mais. `model_load*` percorre as camadas e resolve pesos de GGUF:

- **Tronco comum**: `load_f32`/`make_mat` para `attn_q_norm`, `attn_k_norm`; bloco PLE (`ple_key/value`, `ple_norm_conv`, `ple_conv1d`) só na camada `ple_layer`; MoE com `make_mat_router` (`ffn_gate_inp`) + shared expert (`sh_gate/sh_up/sh_down`).
- **QSA** (atenção esparsa Qwen4): carrega `indexer.q_proj/k_proj` + norms em **f32**, com fallback denso via `getenv("NORD_DENSE")`.
- **Dois caminhos de peritos**: NVQ (`have_nvq`) usa `nvq_mat()` e **deixa o dado frio mapeado no arquivo** ("read from flash on use"), copiando para a arena só os peritos marcados por `nvq_hot_mask(il,E,hot)`; sem NVQ, copia **tudo** com `arena_alloc` + `make_mat_at(ts->type, data + e*per, …)`.
- `have_xg`: segundo GGUF sobrescreve tensors por tipo (`xg_kind`).
- `gguf_release()` no fim para "drop the file pages".
- `model_load_mtp`: anexa 1 camada extra (índice `n_layer`), tensors `nextn.*`, peritos MTP requantizados opcionais (`--mtp-experts`, `REQ_L0/REQ_L1`) e **cabeça de rascunho com vocabulário reduzido** (`m->draft_ids`).## 2) Quantização, calibração, métrica

**Não existe aqui.** Nenhum algoritmo de quantização, nenhuma calibração, nenhuma alocação de bits, nenhum KL/holdout/perplexity. Os tipos vêm prontos do arquivo (`gt_name`, `mat_act_type`, "nvq2"). Só há uma **invariante**: todos os peritos da camada devem ter o mesmo tipo de ativação, senão `exit(1)`. A medição de qualidade estaria em `tools/requant` (citado, ausente) ou na parte 1.

## 3) CPU vs GPU

100% deste trecho é **CPU/host**: I/O, arena, `memcpy`. Não há chamada CUDA. O caminho frio ("read from flash") e o NVQ são *pré-requisitos* de execução em GPU/NVMe, mas a política de paginação é decidida no host. O split da arena em `huge` + `normal` sugere hugepages de CPU.

## 4) Números concretosIndexer f32 ≈ **5 MB/camada**; `uint8_t hot[1024]` ⇒ **E ≤ 1024** peritos; log de progresso a cada 10 camadas (`il % 10 == 9`); `per = nbytes/E` (3 tensores: gate/up/down); vocabulário lido como `int32` (`ftell/4`) e alinhado com `n &= ~3L`; nomes de tensor em `char n[96]`; arena impressa em **GB**.

## 5) Para o zylos

**Copiar:** (a) o padrão **frio-em-mmap / quente-em-arena** — é exatamente SSD+RAM e casa com ~3B ativos de 56,8B; (b) a máscara quente por camada como estrutura de estatística de roteamento; (c) a invariante de tipo de ativação compartilhada (validar no load, não em runtime); (d) a cabeça de rascunho com vocabulário reduzido; (e) log de camadas com tempo.

**Não copiar:** (a) o caminho que copia todos os peritos na arena — 56,8 B @4 bits ≈ 28 GB+ contra 23,7 GB de RAM, é o jeito de OOM/travar; em NVMe-first, isso nunca deve ser o default; (b) `exit(1)` — sistema que "não pode travar" precisa degradar, não abortar; (c) QSA/PLE/MTP/`NORD_DENSE` são acoplados ao nome das tensores do Qwen4 — vira peso morto se o modelo mudar.

**Aviso:** é só a parte 2/2 e é infraestrutura; **não há nada sobre quantizar ou melhorar o modelo aqui**. Parte 1 + `tools/requant` são onde está o interesse real.

— claude-fable-5.2 via GhostCLI · entrada 4023 / saída 2798 tokens
