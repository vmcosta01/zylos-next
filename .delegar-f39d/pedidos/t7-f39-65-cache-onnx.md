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
Item F39.65 (inspirado no cognee-rs): menos falha intermitente na instalação do RAG local (ONNX). O cache do CI (actions/cache) às vezes restaura a pasta dos modelos como "esqueleto": pastas e arquivos existem, mas vazios ou truncados; aí o build/teste falha de forma intermitente.

Contexto do código atual em `crates/zylos-rag/src/embeddings_onnx.rs`: existe `pub struct ArquivoModelo { pub nome: &'static str, pub remoto, pub sha256, pub bytes: u64 }` (cada arquivo do modelo) e `pub struct Especificacao { pub id: &'static str, pub onnx: ArquivoModelo, pub tokenizador: ArquivoModelo, .. }`, constantes `E5_LARGE`, `E5_SMALL`, `pub fn especificacao_do_ambiente(ambiente: &dyn Fn(&str)->Option<String>) -> Especificacao`, `pub fn pasta_modelos(ambiente: &dyn Fn(&str)->Option<String>) -> PathBuf`. O reranker jina fica em outro módulo; trate a lista de arquivos de forma genérica: `&[(&str /*nome*/, u64 /*bytes*/)]`.
Escreva `crates/zylos-rag/src/cache_modelos.rs` (eu adiciono `pub mod cache_modelos;` ao lib.rs):
- `pub enum EstadoCache { Ausente /*pasta não existe ou vazia*/, Esqueleto { faltando: Vec<String>, vazios: Vec<String>, truncados: Vec<(String, u64, u64)> }, Completo }`.
- `pub fn diagnosticar(pasta: &Path, arquivos: &[(&str, u64)]) -> EstadoCache` (só metadados, não lê o conteúdo). Arquivo com tamanho maior que o esperado também é truncado/errado.
- `pub fn limpar_esqueleto(pasta: &Path, arquivos: &[(&str, u64)]) -> std::io::Result<Vec<String>>`: apaga só os arquivos listados que estão vazios ou com tamanho errado, e arquivos temporários de download que sobraram (`*.parcial`, `*.tmp`, `*.part`) na pasta; nunca apaga nada fora da pasta nem arquivos não listados; devolve os apagados. Assim o download seguinte recomeça limpo em vez de falhar.
- `pub fn conferir_para_ci(pasta: &Path, arquivos: &[(&str, u64)]) -> Result<(), String>`: Ok se Completo; Err com mensagem clara listando o que falta se Ausente ou Esqueleto ("cache de modelos restaurado como esqueleto: ...; apague a chave do cache ou rode o download").
Escreva também o teste de integração `crates/zylos-rag/tests/cache_modelos.rs`: semeia em tempfile um cache esqueleto (pasta + arquivo vazio + arquivo truncado + `x.onnx.parcial` + um arquivo alheio `leia-me.txt`) com tamanhos esperados pequenos (ex.: 10 e 20 bytes), confere que diagnosticar dá Esqueleto com as listas certas, que conferir_para_ci falha, que limpar_esqueleto apaga só o vazio, o truncado e o .parcial (leia-me.txt fica), e que depois de escrever os arquivos com o tamanho certo vira Completo. Mais um teste `#[test] fn cache_do_ci_completo()` que só roda de verdade se a variável `ZYLOS_CONFERIR_CACHE_MODELOS=1` estiver definida (senão retorna cedo): usa `especificacao_do_ambiente` e `pasta_modelos` com `std::env::var` e chama `conferir_para_ci` com o onnx e o tokenizador, falhando com a mensagem.
