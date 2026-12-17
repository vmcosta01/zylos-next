<!-- modelo: claude-fable-5.2 -->
## 1) O que o código faz de verdade
- `encode(W, imp)` é **só um encoder**: recebe pesos de experts `(E,R,C)` + mapa de importância, permuta colunas (`perm_for`), chama `vq_multi` (módulo externo `vq`) para obter codebooks e escala ótima, escolhe livro+código por grupo, faz um refit de escala, e devolve `What` (dequantizado) + `blob` (bytes empacotados).
- Não há conversão de checkpoint, I/O de SSD, mmap, nem avaliação. A calibração que gera `imp`/`s_opt` vive fora deste arquivo.
## 2) Algoritmos- **VQ vetorial** `d=2`, grupo `G=64` (=32 pares), `nc=16` entradas por livro, `NB=16` livros: 4 bits por par → **2 bits/peso**, + 4 bits de "qual livro" por grupo (meta) + 4 bits de nível de escala (`k∈[0,15]`, escala = `D(k+1)`), escala por linha em fp16.
- **Erro**: MSE ponderado por importância `(Ig*(Wg-cand)**2).sum(-1)` — minimiza distorção relevante para a saída, não MSE cego.
- **Otimização**: 2 passadas — busca exaustiva de livro (`for b in range(NB)`) → refit LS do escala (`num/den` com `Ig`) → busca de novo.
- **Formato**: `books` (512 B, int8) + por linha `d16(2B) | meta(1B/grupo) | cbytes(16B/grupo)` = `2 + 17·ng` bytes.
- **Bits efetivos**: ~2,2–2,4 b/peso. **Não é 4 bits.**
- **Qualidade**: nenhuma métrica no arquivo — sem KL, sem holdout, sem perplexidade, sem verificação de round-trip.
- **Velocidade**: `E/16 × 2 × 16` iterações Python; cada uma aloca `err` de shape `(Eb,R,ng,32,16)` em fp32 (o próprio comentário admite que é faminto de memória).

## 3) CPU vs GPU

Tudo roda em `dev` (GPU), inclusive o empacotamento; só `blob.cpu().numpy()` sai. Não há fallback CPU explícito, sem multi-processo, sem streaming de SSD. Em laptop de 23,7 GB isso vira swap/OOM.

## 4) Números concretos`d=2, k1=4, G=64, nc=16`; `NB=NE=16`; clamp int8 ±127; escala fp16; chunk de 16 experts; 32 pares/grupo; books 512 B; ε = 1e-12 / 1e-30.

## 5) Para o zylos

**Copiar:** (a) a permutação de emparelhamento de colunas — custo zero e melhora o par do VQ; (b) **importância ponderada no erro** (é o ganho real frente a RTN); (c) a alternância busca→LS-refit do escala; (d) chunking por expert para limitar pico de RAM; (e) a divisão centroid int8 global + escala fp16 por linha + meta 4-bit.

**Não servir:** a taxa de 2 bits (não bate com a meta de ~4 — seria preciso `NE` maior ou 8 bits/pair); `books` replicado por expert (deveria ser blob único compartilhado); a ausência total de métrica de aceitação — sem KL/perplexidade em holdout, "quantizar e melhorar" fica não-verificável; o loop Python de 16 books com `err` grande; e a ausência de mmap/prefetch de SSD, que é exatamente o problema central do zylos.

— claude-fable-5.2 via GhostCLI · entrada 1683 / saída 4923 tokens
