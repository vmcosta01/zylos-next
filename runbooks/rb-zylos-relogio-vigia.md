# RB-zylos-relogio-vigia: Vigia de travamento e testes com semente (F62.1 e F62.4)

**Versão:** 1.0
**Data:** 2026-12-15
**Fase:** F62 — itens 62.1 (testes reprodutíveis) e 62.4 (vigia de travamento)
**Componentes:** `crates/zylos-relogio` (`lib.rs`, `semente.rs`, `vigia.rs`), `apps/zylos-gateway` (`saude.rs`), `apps/zylos-daemon` (`main.rs`, `GET /estado`)
**Plano:** [PLANO-100 §F62](../docs/PLANO-100.md) · **Status:** [TRACKRECORD](../docs/TRACKRECORD.md)

---

## 1. O que é

- **Vigia de travamento (62.4).** Gateway e daemon têm uma tarefa que acorda a cada 250 ms. Se ela
  acorda mais de 1 s atrasada, o laço ficou bloqueado (código síncrono pesado, trava segurada,
  disco lento dentro de função assíncrona). O atraso é medido no relógio que **não anda com o PC
  dormindo**: notebook fechado não conta como travamento; o tempo dormido aparece à parte.
- **Testes com semente (62.1).** Testes com sorteio usam `zylos_relogio::semente::para_cada`; na falha
  ele imprime a semente para repetir exatamente o mesmo caso.

## 2. Onde ver

| Processo | Onde | Campos |
|---|---|---|
| Gateway | `GET /api/v1/health/detalhada` (admin) | `vigia: {voltas, travamentos, pior_atraso_ms, dormido_s}` |
| Daemon | `GET http://127.0.0.1:<porta>/estado` ou `zylos-daemon estado --json` | `vigia: {...}` (mesmos campos) |
| Log | linha `laço principal ficou travado (vigia F62.4)` | `processo`, `atraso_ms` |

## 3. Quando `travamentos` sobe

1. Veja no log a hora das linhas `laço principal ficou travado` e o `atraso_ms`.
2. Procure, no mesmo minuto, o que rodava: execução de bot, backup, indexação do RAG, chamada a
   provedor. Um atraso de vários segundos quase sempre é trabalho síncrono dentro de `async`
   (leitura grande de arquivo, SQLite sem `spawn_blocking`, compressão).
3. `pior_atraso_ms` acima de 10 000 com `dormido_s` subindo junto pode ser o PC voltando do sono em
   sistema sem relógio de sono (fora de Linux, macOS e Windows): nesse caso não é defeito.
4. Corrija movendo o trabalho pesado para `tokio::task::spawn_blocking` e abra item no TRACKRECORD.

## 4. Teste instável

1. Pegue a linha `falhou com ZYLOS_SEED=<n>` do log do CI.
2. Rode `ZYLOS_SEED=<n> ITERATIONS=1 cargo test -p <pacote> <teste>` até reproduzir.
3. Só depois corrija. Nunca aumente repetições nem ponha `#[ignore]` para esconder a falha
   (regra 6 do [TESTING.md](../TESTING.md)).
