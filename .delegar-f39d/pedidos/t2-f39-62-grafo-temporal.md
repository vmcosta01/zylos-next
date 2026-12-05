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
Item F39.62 (inspirado no memex): grafo de fatos bitemporal em SQLite. Perguntas "o que era verdade em tal momento" têm resposta; fatos antigos saem do contexto sozinhos.

A crate `crates/zylos-fatos` já existe (Cargo.toml com rusqlite, serde, serde_json, chrono, thiserror; dev: tempfile) e o `lib.rs` declara `pub mod grafo;`. Escreva `crates/zylos-fatos/src/grafo.rs`:
- `pub struct Fato { pub id: i64, pub sujeito: String, pub predicado: String, pub objeto: String, pub escopo: Option<Escopo>, pub valido_desde: DateTime<Utc>, pub valido_ate: Option<DateTime<Utc>>, pub gravado_em: DateTime<Utc>, pub origem: Option<String> }` e `pub struct Escopo { pub arquivo: String, pub commit: String }` (serde).
- `pub struct Grafo { conn: rusqlite::Connection }` com `abrir(caminho: &Path)` e `em_memoria()`. Use WAL e `busy_timeout` de 5 s. Esquema criado na abertura (`CREATE TABLE IF NOT EXISTS fato (...)`, índices em (sujeito,predicado) e (escopo_arquivo)).
- `afirmar(&mut self, sujeito, predicado, objeto, escopo: Option<&Escopo>, quando: DateTime<Utc>, origem: Option<&str>) -> Result<i64>`: IDEMPOTENTE — se o mesmo triplo (sujeito,predicado,objeto, mesmo escopo) já está ativo (valido_ate NULL), devolve o id existente sem duplicar. Se existe outro objeto ativo para o mesmo (sujeito,predicado,escopo), fecha o antigo com valido_ate = quando (predicado funcional, um valor por vez) e insere o novo. Tudo numa transação IMMEDIATE.
- `retratar(&mut self, sujeito, predicado, quando) -> Result<usize>`: fecha os ativos.
- `ativos(&self, sujeito: Option<&str>) -> Result<Vec<Fato>>` e `em(&self, as_of: DateTime<Utc>, sujeito: Option<&str>) -> Result<Vec<Fato>>`: fatos válidos naquele instante (valido_desde <= as_of e (valido_ate NULL ou valido_ate > as_of)).
- `expirar_escopo(&mut self, arquivo: &str, commit_atual: &str, quando) -> Result<usize>`: fecha todo fato ativo com escopo naquele arquivo e commit diferente do atual (o arquivo mudou, o fato pode ter ficado velho).
- `para_contexto(&self, limite: usize) -> Result<Vec<Fato>>`: só os ativos, mais novos primeiro.
- Datas guardadas como texto RFC 3339 com milissegundos (ordenáveis). Erro: `#[derive(thiserror::Error)] pub enum ErroGrafo`.
- Testes: as_of antes/depois de uma troca de valor; inserção idempotente (afirmar 3x = 1 linha); expiração por escopo só atinge o arquivo certo com commit diferente; teste de concorrência com arquivo temporário: 4 threads, cada uma com sua própria conexão `Grafo::abrir` no mesmo arquivo, afirmando o mesmo triplo 25 vezes e triplos próprios — no fim há exatamente 1 linha ativa do triplo comum e nenhum erro de banco ocupado.
