<!-- modelo: claude-fable-5.2 -->
## 1) O que o código realmente faz

É **só o caminho de leitura** (mais um quantizador de ativações). Nada além disso.

- `dequant_row(int type, const void*, float*, n)`: switch sobre `GT_*`, descompacta **uma linha/vetor** já em float32. Formatos: `F32, F16, BF16, Q8_0, Q4_0, Q4_1, IQ4_NL, IQ2_XXS, IQ2_XS, IQ3_XXS, IQ3_S`.
- `fp16_to_f32` / `f32_to_fp16`: conversor fp16↔fp32; em x86 é **software** (o comentário cita F16C, mas não há intrínseco), com desempate *round-to-nearest-even* explícito (`rem == half && (hm & 1)`).- `act_quant(type, x, K, ActBuf*)`: quantiza **ativações** em `ACT_F32 / ACT_Q8 / ACT_Q8B64 / ACT_Q8K`.
- Tabela externa: `kvalues_iq4nl`, `iq2xxs_grid`, `iq2xs_grid`, `iq3xxs_grid`, `iq3s_grid`, `ksigns_iq2xs`, `kmask_iq2xs`.

## 2) O que NÃO está aqui (resposta direta)

**Não há** quantizador de pesos (não existe caminho de compressão), **não há** calibração, importance matrix, KL, holdout, alocação de bits por tensor, nem parser de arquivo (nenhum header GGUF — quem chama já entrega `type` + ponteiro). Não há threads, prefetch, SIMD nem checagem de bounds: `n/32` trunca silenciosamente e `K` tem de ser múltiplo exato.

## 3) CPU vs GPU

Tudo é CPU-escalário puro. O `d` e o campo de soma (`sum*d`) de `ACT_Q8/Q8B64` existem justamente para o *dot-product* pular a descompactação elemento a elemento — isso é a semente de um kernel GPU. `IQ3_S`/`IQ2_*` com grid+sign-mask são caros e *branchy*; em laptop Alder Lake (4P+4E) espere poucos GB/s nesses formatos.

## 4) Números concretos

Bytes por bloco → bpw: `Q8_0` 32/34B ≈ 8,5; `Q4_0` e `IQ4_NL` 32/18B

⚠️ resposta CORTADA no teto de max_tokens; aumente max_tokens se precisar do resto.

— claude-fable-5.2 via GhostCLI · entrada 3975 / saída 3000 tokens
