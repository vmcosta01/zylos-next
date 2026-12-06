<!-- gerado por: cargo run -p zylos-evolucao --example bench_modos --release (2026-12-04) -->
# 36.8 — paralelo × sequencial (20 skills sintéticas)

| tipo | skills | modo | resolvidas | aceitos | placares | tempo médio (ms) |
|---|---|---|---|---|---|---|
| Lisa | 10 | paralelo | 10 | 10 | 40 | 50.6 |
| Lisa | 10 | sequencial | 10 | 10 | 40 | 100.9 |
| Rugosa | 6 | paralelo | 6 | 6 | 24 | 50.5 |
| Rugosa | 6 | sequencial | 6 | 12 | 24 | 101.0 |
| Ruidosa | 4 | paralelo | 0 | 0 | 16 | 50.4 |
| Ruidosa | 4 | sequencial | 0 | 0 | 16 | 100.1 |

- O sequencial resolve além do paralelo em 6 skills (meta ≥ 5): meta cumprida.
- O paralelo é 50% mais rápido nas 16 skills que os dois resolvem (meta ≥ 40%): meta cumprida.

Cenário sintético e determinístico (avaliador simulado, 2 ms por chamada): mostra o comportamento dos dois modos com o mesmo sub-teto, não a qualidade com modelos reais. A rodada com skills e modelos reais fica para o runner do PC.
