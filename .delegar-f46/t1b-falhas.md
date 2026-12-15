Tarefa: escrever funções novas para o arquivo `crates/zylos-pensar/src/falhas.rs` de um projeto Rust (edição 2021, comentários e nomes em português do Brasil, sem acentos nos identificadores).

Contexto: quando um provedor de IA (OpenAI, Anthropic etc.) recusa um pedido, o código monta `ErroProvedor::Recusou { status, trecho, espera_s }`, onde `trecho` é o corpo da resposta de erro. Hoje faz `cortar(&sem_chave(&texto, chave))`: tira a chave exata e corta em 300 caracteres. Falta: (1) tirar também outros segredos que o provedor ecoe (outra chave, senha, URL com senha); (2) guardar o identificador do pedido (cabeçalho `x-request-id` ou `request-id`) para a pessoa poder reclamar ao suporte, mas só se for seguro.

Já existem e você DEVE usar (não reescreva):
- `crate::chaves::Segredo` com `fn expor(&self) -> &str` e `fn vazio(&self) -> bool`.
- `crate::linguas::sem_chave(texto: &str, chave: &Segredo) -> String` (troca a chave por "***"; não troca chaves com menos de 8 caracteres, `crate::linguas::MIN_CHAVE_MASCARADA` = 8).
- `crate::linguas::cortar(texto: &str) -> String` (corta em 300 caracteres e põe "…").
- `zylos_egress::varredura::{mascarar, Segredos}`: `Segredos::novo()`; `mascarar(texto, &segredos) -> (String, BTreeSet<Tipo>)` troca chaves de API conhecidas (sk-..., ghp_..., AIza...), senhas anunciadas e URLs com senha por "[segredo removido]".
- `reqwest::header::HeaderMap`.

Escreva exatamente:

1. `pub fn trecho_seguro(texto: &str, chave: &Segredo) -> String`
   Ordem: `sem_chave`, depois `mascarar` com `Segredos::novo()`, depois `cortar`. Doc comment curto.

2. `pub fn id_pedido(cab: &HeaderMap, chave: &Segredo) -> Option<String>`
   Lê `x-request-id`, se não houver `request-id`. Aceita só se: o valor é texto ASCII; tem de 1 a 128 bytes; todos os caracteres são ASCII alfanuméricos, `-` ou `_`; e, quando a chave tem 8 caracteres ou mais, o valor não contém a chave e a chave não contém o valor (um id que é pedaço da chave também vaza). Senão `None`.

3. `pub fn trecho_com_pedido(texto: &str, chave: &Segredo, cab: &HeaderMap) -> String`
   `trecho_seguro(texto, chave)` e, se `id_pedido` der `Some(id)`, acrescenta ` (pedido {id})` no fim.

4. Um bloco de testes `#[cfg(test)] mod testes_46_1 { use super::*; ... }` com:
   - corpo de erro que repete a chave do bot (chave montada com `format!("sk-teste-{}", "0123456789abcdefghij")`) e também contém outra chave montada em tempo de execução com `format!("sk-ant-api03-{}", "A".repeat(28))` e uma URL com senha montada com `format!("postgres://ana:{}@db/x", "s3nha")` (NÃO escreva nenhuma chave ou URL com senha literal no código: monte sempre com format!): nenhuma das três aparece no resultado;
   - corpo de 5000 caracteres vira no máximo 301 caracteres;
   - id válido "req_01ABcd-9" é aceito e aparece em `trecho_com_pedido`;
   - ids recusados: vazio, 129 caracteres, com espaço, com "/" , com "é", um id igual à chave, um id que é pedaço da chave (ex.: os 20 primeiros caracteres dela);
   - `x-request-id` tem prioridade sobre `request-id`.
   Para criar a chave nos testes use `Segredo::de_fora("...")` (existe).
   Para cabeçalhos: `let mut cab = HeaderMap::new(); cab.insert("x-request-id", HeaderValue::from_static("req_01ABcd-9"));` (importe `reqwest::header::HeaderValue`). Para valores com "é" use `HeaderValue::from_bytes("ré".as_bytes()).unwrap()`.

Entregue só os `use` novos no topo + as 3 funções + o módulo de testes, nessa ordem.
FORMATO DA RESPOSTA (obrigatório, a resposta passa por um canal que perde espaços no começo da linha e linhas curtas):
- Responda SÓ com código Rust, sem explicação e sem cercas ```.
- Comece CADA linha com "¦ " (barra quebrada e um espaço), inclusive linhas vazias ("¦ ").
- Troque cada espaço de recuo no começo da linha por "·" (ponto do meio). Ex.: "¦ ····let x = 1;".
- Não deixe nenhuma linha de fora, nem as que só fecham bloco ("}", "});").
