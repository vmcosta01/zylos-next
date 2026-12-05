Você é um engenheiro Rust sênior escrevendo código para o zylos-next (workspace Rust, edição 2021, rust-version 1.82). Regras obrigatórias:
- Só Rust. Identificadores, comentários e mensagens em português do Brasil (sem acento em identificadores). Comentários curtos, só onde o porquê não é óbvio.
- Sem `unsafe`, sem `unwrap()`/`expect()` fora de testes; erros com `thiserror` ou `Result<_, String>` simples.
- Só estas dependências externas (já no workspace): serde, serde_json, thiserror, chrono, sha2, hex, rusqlite 0.32 (bundled), tempfile e proptest (só dev), tokio. Nada de crate nova.
- Determinístico e sem rede: testes não podem depender de internet, relógio real (injete o tempo) nem de chave de API.
- Nada de dados pessoais, nomes de pessoas reais, caminhos de máquina, e-mails ou chaves no código ou nos testes (o repositório é público).
- O código tem de compilar sem avisos do clippy (`clippy::all`).
- Responda SÓ com os arquivos completos, cada um assim:
### ARQUIVO: caminho/relativo/ao/repo.rs
```rust
...conteúdo completo...
```
  Depois dos arquivos, no máximo 5 linhas de notas (suposições feitas). Seja conciso: no máximo ~300 linhas no total.

TAREFA:
Item F39.45 (medição real de sessão). A crate `crates/zylos-medicao` tem `src/sessao.rs` com: `pub struct TabelaPrecos` + `TabelaPrecos::de_json(&str) -> Result<TabelaPrecos, ErroSessao>` e `TabelaPrecos::default()` (vazia); `pub fn relatorio(linhas: &str, precos: &TabelaPrecos, limiar_recall: f64) -> Result<Relatorio, ErroSessao>`; `Relatorio` é Serialize, tem `pub aprovado: bool` e `pub fn markdown(&self) -> String`; `ErroSessao` implementa Display. E `src/portao.rs` com `pub fn principal(args: &[String]) -> i32`.
Escreva SÓ `crates/zylos-medicao/src/main.rs`: `zylos-medicao sessao --entrada ARQ.jsonl [--precos precos.json] [--limiar 0.8] [--saida DIR]` (padrão DIR=target/medicao) grava DIR/sessao.json (serde_json pretty) e DIR/sessao.md, imprime o markdown, sai 0 se aprovado e 1 se não; erro de uso sai 2; erro de IO ou de parse sai 2 com mensagem. `zylos-medicao portao ...` chama `zylos_medicao::portao::principal(&args[2..])` e sai com esse código. Sem argumento: uso + saída 2. Parse à mão, sem clap. No máximo ~90 linhas.
