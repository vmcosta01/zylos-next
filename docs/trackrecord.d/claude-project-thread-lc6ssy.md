### 2026-12-31 — F98: só aceitar melhora provada (itens 98.1 a 98.5)

Método lido no código do fast-anything (EL4CTEO, MIT ou Apache-2.0) e escrito de novo em Rust. Testado na nuvem com programas pequenos; nenhuma noite com modelo de verdade rodou ainda com as peças novas.

- 🟡 98.1 ganho provado em rodadas sorteadas (`crates/zylos-medicao/src/prova.rs`, `crates/zylos-evolucao/src/experimento/comparar.rs`, `crates/zylos-evolucao/src/experimento/banca.rs`): 7 rodadas, com extensão até 21. Em 4.000 comparações simuladas sem ganho nenhum, no máximo 8 passaram. O alvo `docs/experimentos/exemplo-rag-e5.toml` mede um texto curto e compila fora da nota. aceite: uma noite no PC com o alvo `rag-e5`, com uma mudança sem efeito recusada.
- 🟡 98.2 mesmo resultado (`crates/zylos-medicao/src/resultado.rs`, `crates/zylos-evolucao/src/experimento/resultado.rs`): linhas da saída, arquivos e bancos SQLite. Alvo sem nada a conferir tem de dizer por quê. aceite: uma mudança rápida e errada é desfeita no PC.
- 🟡 98.3 encerrar tudo (`crates/zylos-processos/src/arvore.rs`, `crates/zylos-evolucao/src/experimento/medir.rs`): o neto do comando morre no estouro; pico de memória medido. No Windows, só compilado. aceite: nenhum processo sobra no Windows depois de um estouro.
- 🟡 98.4 confirmar o vencedor (`crates/zylos-evolucao/src/experimento/banca.rs`, `apps/zylos-cli/src/experimento.rs`): um ganho que some na medida do fim não vira PR. aceite: uma noite real com a confirmação no relatório da manhã.
- 🟡 98.5 menor ganho que dá para provar (`crates/zylos-medicao/src/prova.rs`, `crates/zylos-evolucao/src/experimento/banca.rs`): calibragem com o mesmo código nas duas pastas; medição que depende da pasta ou varia demais para a noite. aceite: o número no relatório de uma noite no PC.
- ⬜ 98.6 a 98.10: nos próximos PRs.
