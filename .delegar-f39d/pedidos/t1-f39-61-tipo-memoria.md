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
Item F39.61 (inspirado no memex): toda memória gravada carrega TIPO e CONFIANÇA, e as preferências e decisões voltam primeiro no contexto.

Crie `crates/zylos-evolucao/src/tipo_memoria.rs` com:
- `pub enum TipoMemoria { Preferencia, Decisao, Correcao, Descoberta, Problema, Fato }` (serde rename_all lowercase; `as_str()`, `FromStr` aceitando também sem acento: "preferência", "decisão", "correção").
- `pub struct Classificacao { pub tipo: TipoMemoria, pub confianca: f32 }` (confiança 0.0..=1.0).
- `pub fn classificar(texto: &str) -> Classificacao`: classificador por regras, sem modelo, pt-BR e inglês. Normalize (minúsculas, sem acento). Pistas: preferência ("prefere", "gosta de", "não gosta", "sempre quer", "prefers", "likes", "wants ... always"); decisão ("decidiu", "decidimos", "ficou decidido", "vamos usar", "escolheu", "decided", "we will use", "chose"); correção ("na verdade", "corrigiu", "não é X, é Y", "actually", "correction"); problema ("erro", "falha", "bug", "quebra", "não funciona", "trava", "error", "fails", "broken", "crash"); descoberta ("descobriu", "a causa era", "o motivo era", "resolvido ao", "funciona quando", "turns out", "root cause", "fixed by", "the cause was"). Caso ambíguo problema→descoberta: frase que cita um erro E a causa/correção ("o build falhava porque faltava a feature X", "the crash was caused by Y") é Descoberta, não Problema. Sem pista: Fato com confiança 0.5. Confiança maior quando a pista é forte ou há mais de uma pista do mesmo tipo; menor quando há pistas de tipos diferentes.
- `pub fn prioridade(t: TipoMemoria) -> u8` (menor = vem antes no contexto): Preferencia 0, Decisao 1, Correcao 2, Descoberta 3, Problema 4, Fato 5.
- Testes no próprio arquivo (`#[cfg(test)] mod testes`) com um conjunto fixo de EXATAMENTE 100 frases rotuladas (`const CASOS: &[(&str, TipoMemoria)]`), metade pt-BR e metade inglês, com pelo menos 12 de cada tipo e pelo menos 10 casos ambíguos problema→descoberta. O teste `acerto_minimo` calcula a taxa de acerto e falha se < 0.90, imprimindo as frases erradas. Outros testes: confiança sempre em 0..=1; texto vazio vira Fato; FromStr de ida e volta.
Frases genéricas, sem nomes de pessoas.
