# Runbook: memória e medição (F39, grupo D)

Pacotes: `crates/zylos-fatos`, `crates/zylos-medicao`, `crates/zylos-memgym`. Explicação completa em `docs/memoria-e-medicao.md`.

## zylos-fatos (grafo de fatos e perfil)

- Conferir: `cargo test -p zylos-fatos` (inclui 4 conexões concorrentes no grafo e a avaliação do perfil com 20 conversas sintéticas).
- Banco SQLite em modo WAL. Se travar ("database is locked") com muitos processos, o `busy_timeout` é de 5 s; aumente a espera do chamador antes de mexer no banco.
- Corrompeu: apague o arquivo `.grafo.db` do bot; ele volta vazio (o histórico de fatos daquele bot se perde, os fatos da F52 em `.json` continuam).

## zylos-medicao (custo de sessão e portão de desempenho)

- Custo de sessão: `cargo run -p zylos-medicao -- sessao --entrada ARQ.jsonl [--precos precos.json]`. Só usa o `usage` do provedor; modelo sem preço aparece como "sem preço".
- Portão: `cargo run -p zylos-medicao -- portao julgar --atual A.json --baseline B.json`. Falha sem baseline da mesma classe de máquina, com amostra instável ou com regressão acima de 5%. Para refazer a baseline, rode os benchmarks na própria máquina e grave o JSON novo.

## zylos-memgym (ginásio de memória)

- `cargo run -p zylos-memgym -- sweep` grava `target/memgym/sweep-summary.json`. Sem rede nem modelo.
- Candidato reprovado pelos guardrails (poda o que não devia, quebra a paridade ou gasta mais de 1,5x os tokens) fica fora; empate mantém o padrão.

## Ver também

- [Runbook: memória, fatos, perfil, notas, sincronização (zylos)](rb-zylos-memoria-do-bot.md)
- [Runbook: Observabilidade do Zylos-Next — Saúde, Métricas, Logs e Evidências](rb-zylos-observabilidade.md)
