<!-- modelo: claude-fable-5.2 -->
## 1. O que este código faz de verdade
É **otimização combinatória, não quantização**. `make_row_groups()` ordena as linhas de cada matriz por `importance` (desc), corta em **≤8 grupos** com fronteiras em múltiplos de 64 linhas (incluindo as do antigo corte de 12,5%), e gera 3 `WidthOption` por grupo (bits−1, bits, bits+1) com `loss = fsum(importance) × distortion[bits]`. `_nondominated()` poda opções dominadas; `_solve()` resolve uma **mochila de escolha múltipla exata** (DP float64 em buckets de bytes inteiros, divididos pelo GCD, backpointer `uint8`); `allocate()` resolve, pergunta o tamanho real ao serializador (`artifact_size`) e, se estourar, reserva o overhead e resolve de novo (reserva monotônica; nunca devolve plano acima do budget — `BudgetError`). `load_row_plan()` valida e hasheia um plano JSON; `fixed_split_widths()` recria o baseline antigo para A/B.

## 2. Quantização, calibração, formato, qualidade, velocidade
Não há kernel, codebook, trellis real nem calibração. O custo vem de `compiler_artifact.row_group_payload_bytes`: codes empacotados + escala fp32 + row‑map `uint32` + **tabela trellis fp32 separada por grupo**. Formato de arquivo: apenas um plano JSON `"rowgroup-plan-1"` com `sha256`. Qualidade: **nenhuma medida** — sem KL, sem holdout; `predicted_loss` é explicitamente proxy ("no claim about generated answers"). Velocidade: DP numpy O(grupos×opções×buckets), sub‑segundo; o gargalo real é medir `importance` e `distortion_by_bits`, que o chamador fornece.

## 3. CPU vs GPU
100% CPU (numpy, math, json, hashlib). GPU só entra indiretamente, em quem gera importance/distortion com dataset de calibração.

## 4. Números concretos
`base_bits ∈ {2,3}` → larguras 1–4; só ±1 bit por grupo; ≤8 grupos/matrizes; fronteiras em 64; 5 cortes `i*n//8` + espelhados; ≤254 opções (`uint8`); `solves`; `size_scope ∈ {tensor_payload, serialized_artifact}`; DP float64 + `pick` uint8.

## 5. O que o zylos copia / não serve
**Copiar:** (a) o loss aditivo `importance×D(bits)` — torna o problema separável e resolúvel *exato*, em vez de varredura heurística por tensor; (b) precificar com o serializador real + loop de reserva: numa RTX 3050 de 6 GB, escala + row‑map + trellis por grupo comem orçamento; (c) validação estrita com `sha256` e cobertura de 100% das linhas — indispensável para reconstruir o mapa linha→bits ao paginar grupos do NVMe sem estado; (d) manter o split de 12,5% como controle A/B; (e) fail‑closed (`BudgetError`) e honestidade nas `qualification`.
**Não serve:** base 2/3 com ±1 bit não alcança o alvo (~4 bits, misto 4/5/6/8); assume matriz densa — nada de MoE (importance de expert precisa ser ponderada por frequência de routing, senão experts raros ganham precisão cara) nem de embeddings/`lm_head` (ficam em `fixed_bytes`); `room = (budget−min)/unit` explode se o GCD for 1 (`pick` = grupos×buckets bytes → impossível em 23,7 GB com orçamento de GB) — é preciso coarse-grain, o que quebra a garantia de "não exceder o budget em bytes"; e a parte difícil (importance comparável entre matrizes) não está aqui: **otimizar exatamente um loss errado é pior que o baseline grosseiro**.

— claude-fable-5.2 via GhostCLI · entrada 4479 / saída 3658 tokens
