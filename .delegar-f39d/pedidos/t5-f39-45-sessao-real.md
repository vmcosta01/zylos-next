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
  Depois dos arquivos, no máximo 5 linhas de notas (suposições feitas). Seja conciso: no máximo ~450 linhas no total.

TAREFA:
Item F39.45 (inspirado no codixing): números reais de tokens e custo em sessão completa, não estimativas, comparando um agente "puro" (vanilla) com o zylos na mesma tarefa, e recall por fronteira de palavra (identificador não pontua por substring).

Crie a crate `crates/zylos-medicao` (eu registro no workspace; Cargo.toml com version/edition/rust-version/license `.workspace = true`, deps serde, serde_json, thiserror; lints.workspace = true; `[[bin]] name = "zylos-medicao" path = "src/main.rs"`). O `lib.rs` é meu e declara `pub mod sessao; pub mod recall; pub mod estatistica; pub mod portao;` — escreva SÓ `src/sessao.rs` e `src/recall.rs` (outro colega faz estatistica.rs e portao.rs; não os use).
recall.rs:
- `pub fn contem_palavra(texto: &str, termo: &str) -> bool`: casamento por fronteira de palavra, sensível a identificador: caracteres de palavra são alfanuméricos Unicode e '_' ; "log" NÃO casa "login" nem "log_in" nem "dialog", casa "log." e "(log)". Termos com '::' ou '.' (ex.: "Grafo::abrir", "mod.rs") casam como sequência literal com fronteira nas pontas.
- `pub fn recall(resposta: &str, esperados: &[String]) -> (usize, usize)` (achados, total) e `pub fn taxa`.
sessao.rs:
- Formato de entrada: JSONL, uma linha por chamada ao modelo: `{"braco":"vanilla"|"zylos","tarefa":"id","modelo":"nome","tokens_entrada":u64,"tokens_saida":u64,"tokens_cache_lidos":u64(opcional, padrão 0),"custo_usd":f64(opcional)}`, mais linhas `{"braco":..,"tarefa":..,"resposta_final":"texto","esperados":["id1",..]}`. Esses números vêm do campo `usage` que o provedor devolveu (não estimar).
- `pub struct TabelaPrecos` (modelo -> preço por milhão de tokens de entrada, saída e cache lido), carregada de JSON; custo = custo_usd quando veio do provedor, senão calculado pela tabela; modelo sem preço => custo None e o relatório diz "sem preço" (nunca inventa).
- `pub fn relatorio(linhas: &str, precos: &TabelaPrecos, limiar_recall: f64) -> Result<Relatorio, ErroSessao>`: por tarefa e no total: tokens de cada braço, redução percentual de tokens do zylos vs vanilla, custo de cada braço, recall de cada braço pela fronteira de palavra. Linha JSON inválida = erro com o número da linha. Tarefa que só tem um braço fica de fora e é listada em `incompletas`. `Relatorio.aprovado` = recall do zylos >= limiar em todas as tarefas completas. Inclua `pub fn markdown(&self) -> String` com tabela e a frase fixa "Medido em sessão completa a partir do usage devolvido pelo provedor; tarefas incompletas ficam de fora."
Escreva também `src/main.rs`: `zylos-medicao sessao --entrada ARQ.jsonl [--precos precos.json] [--limiar 0.8] [--saida DIR]` grava `DIR/sessao.json` e `DIR/sessao.md`, sai com código 1 se não aprovado; e `zylos-medicao portao ...` apenas chama `zylos_medicao::portao::principal(&args[2..])` (que devolve `i32`, código de saída) — não implemente o portão.
Testes: fronteira de palavra (os casos acima); relatório com 2 tarefas sintéticas; custo None sem preço; erro com número da linha; tarefa incompleta fica de fora.
