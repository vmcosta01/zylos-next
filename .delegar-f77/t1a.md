Você escreve código Rust para o projeto zylos-next (workspace Rust, edição 2021, comentários e nomes em português, `[lints] workspace = true` que exige doc em todo item público, sem `unwrap()` fora de testes).

TAREFA T1 (item 77.1 do plano): criar o crate novo `crates/zylos-decisor`, núcleo de um "decisor": um modelo que não escreve texto, só escolhe entre opções fixas e devolve a probabilidade de cada uma. Neste passo, só os tipos e a trait, sem rede.

Dependências disponíveis: serde (derive), serde_json, async-trait. Sem thiserror (enum de erro manual com Display).
Arquivo a criar (SÓ ESTE, sem módulo de testes; os testes vêm em outro pedido): `crates/zylos-decisor/src/lib.rs` com `//!` explicando o crate e:
   - `enum Ponto { Roteador, Juiz, Injecao, TriagemMensagens, TriagemPrs, RiscoComando }` (Serialize/Deserialize em snake_case, Copy, Eq, Hash) com `fn rotulo(&self) -> &'static str` e `fn pode_mandar(&self) -> bool` que é `false` para Juiz, Injecao e RiscoComando (segurança: o decisor nunca decide sozinho ali, só soma opinião) e `true` para os outros.
   - `struct Opcao { id: String, descricao: String }`.
   - `struct Caso { id: String, ponto: Ponto, estado: String, opcoes: Vec<Opcao> }` com `fn validar(&self) -> Result<(), ErroDecisor>`: pelo menos 2 opções, ids não vazios e sem repetir, estado com no máximo 8000 caracteres (const `LIMITE_ESTADO`).
   - `struct Distribuicao(Vec<(String, f64)>)` com `fn nova(pares, opcoes: &[Opcao]) -> Result<Self, ErroDecisor>` que: rejeita NaN, infinito, negativo; rejeita id que não está nas opções; opção ausente vale 0; soma 0 é erro; normaliza para somar 1; guarda na ordem das opções. Métodos `escolha(&self) -> &str` (maior probabilidade, empate fica com a primeira), `prob(&self, id) -> f64`, `pares(&self) -> &[(String, f64)]`.
   - `enum ErroDecisor { CasoInvalido(String), RespostaInvalida(String), Indisponivel(String) }` com Display e std::error::Error.
   - `#[async_trait] pub trait Decisor: Send + Sync { fn nome(&self) -> &str; async fn decidir(&self, caso: &Caso) -> Result<Distribuicao, ErroDecisor>; }`
   - `enum Modo { Desligado, Sombra }` com `fn de_texto(&str) -> Option<Modo>` aceitando "desligado"/"off"/"0" e "sombra" (sem diferenciar maiúsculas) e `Default` = Desligado. Não existe modo "manda" ainda: trocar uma regra só depois do portão (77.4).

FORMATO DA RESPOSTA (obrigatório): para cada arquivo, uma linha `=== ARQUIVO caminho ===` e depois o conteúdo inteiro com CADA linha começando por "¦ " e cada espaço de recuo no começo da linha trocado por "·" (ex.: "¦ ····let x = 1;"). Linhas vazias viram só "¦". Nada de texto fora disso.
