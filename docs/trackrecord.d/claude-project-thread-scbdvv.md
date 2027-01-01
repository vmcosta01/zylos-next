### 2027-01-01 — 19.F2: o teste do app instalado no Windows em menos de 60 minutos

Nenhum cenário saiu: os 12 passaram em x64 e ARM64 nas três medições. Todas começaram sem cache.

| Rodada | x64 | ARM64 |
|---|---|---|
| Antes (execução 53034649193 no x64, 53031757916 no ARM64) | 119 min | 111 min |
| Sem LTO e com 16 unidades (53080268597) | 57 min | 64 min |
| Painel junto com o gateway, uma vez só (53092819315) | 62 min, em máquina mais lenta | 56 min |
| Otimização 1 e zlib na 1.0.1 (53099496495) | 45 min | 50 min |

A máquina que o GitHub sorteia varia: a mesma compilação, sem mudar nada, já levou de 53 a 79 min.
O produto (`release.yml`) não muda. A rodada completa de domingo usa a otimização inteira.
