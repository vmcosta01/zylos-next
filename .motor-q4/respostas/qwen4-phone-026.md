<!-- modelo: claude-opus-5-5 -->
**1) O que este código faz**
É *speculative drafting*, não inferência do modelo inteiro. Vtable de 3 funções (`observe/draft/reset` + `self`):

- `drafter_ngram(maxng, ngmin)`: `ng_observe` é no‑op; `ng_draft` varre `j` de `len-n-1` até 0, `memcmp` de `n` ints, e no primeiro match copia `ctx[j+n..len-1]`. Sem índice/hash.
- `drafter_mtp(m, max_ctx, chain, pth, pskip)`: cabeça MTP que consome as hidden rows do alvo (linha `p-1` pareia com token `p`). `mt_observe` grava rows num **anel circular** (`hrow`/`hrows`, `MTP_RING` 2048); `mt_catchup` avança o KV da cabeça em blocos de `NORD_MAXT` via `mtp_forward`; `mt_draft` semeia se `pm >= pskip` e estende até `chain`/`K`, parando se `pm < pth`. `mt_reset` restaura do snapshot `ms0`; `drafter_mtp_save/restore` serializam o KV + a row `h_out` (system prompt cacheado em serve mode).
- `drafter_chain(a,b)`: usa `b` só se `a` devolver 0 tokens.

**2) Quantização / calibração / bits / formato / KL: não existe**
Zero. Nenhuma escala, bit‑a‑loca, calibração, escrita de arquivo, KL, holdout ou perplexity. Só `getenv("NORD_PTH_ADAPT")` parseado com `%f:%f:%f`.

**3) CPU vs GPU**
Nenhum device neste arquivo: só `memcpy`/`memcmp`/`malloc` e chamadas opaque (`mtp_forward`, `state_copy*`). `ng_draft` é 100% CPU. A cabeça roda onde o backend de `Model` decidir — mas as rows são fp32 (`*4`), logo o anel mora na host.

**4) Números concretos**
`MTP_RING` 2048; comentário "32 KB a row" ⇒ `HE = hc*n_embd` = 8192 floats (ex. 4096×2), anel ≤ ~64 MB; chunk `NORD_MAXT`; `n*4` e `HE*4`; `mtp_prof[9]` (tempo de catch‑up em `[5]`, de chain em `[6]`, contadores `[7]`,`[8]`); `d->t_draft`, `d->n_calls`.

**5) zylos: copiar e não copiar**
*Copiar*: vtable → trait Rust; o anel de hidden rows (desacopla RAM do tamanho de contexto); **threshold de probabilidade + EMA da taxa de aceite** (`ema += rate*(r-ema)`; se `ema < ema_lo`, troca `pth` por `a_pth`) — é auto‑sintonia barata; catch‑up + snapshot de KV; n‑gram como fallback grátis.
*Adaptar*: num alvo 35B‑A3B em SSD, verificar K tokens custa ~1 streaming de pesos ⇒ K grande (8–16) e `pth` baixo valem mais que no padrão; seu EMA deve tender a *mais* draft, não a menos.
*Não serve*: nada de quantização (seu problema real não é tocado aqui); exige que o Qwen4 já tenha cabeça MTP — sem ela, seria EAGLE treinado (ausente); tudo síncrono/bloqueante; o chain não funde sugestões (n‑gram na posição 0 + cabeça continuando); busca n‑gram O(len·n); `malloc` sem checagem e fp32 fixo — o port em Rust resolve de graça.

— claude-opus-5-5 via GhostCLI · entrada 3408 / saída 4268 tokens
