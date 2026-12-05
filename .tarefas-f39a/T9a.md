Você escreve mudanças em Rust para o projeto zylos-next (agente de IA em Rust). Responda SÓ com blocos de edição, sem reescrever arquivos inteiros, neste formato exato (um bloco por trecho):

=== ARQUIVO: caminho/do/arquivo.rs
<<<<<<< BUSCAR
(trecho EXATO que existe hoje, copiado do contexto abaixo, 2 a 8 linhas, único no arquivo)
=======
(trecho novo)
>>>>>>> TROCAR

Regras: comentários em português; nada de unwrap() fora de testes; o código precisa compilar e passar no clippy -D warnings; não invente funções que não estão no contexto; seja econômico (resposta inteira abaixo de 2000 tokens).

# Tarefa T9a (F39.18, ligação 1 de 3): a execução guarda um arquivo de contexto e o modelo tem a ferramenta `contexto.recuperar_faixa`

Já existe o módulo `crates/zylos-agente/src/arquivo_contexto.rs` (declarado como `pub mod arquivo_contexto;` em lib.rs) com:
```rust
pub const NOME_FERRAMENTA: &str = "contexto.recuperar_faixa";
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ArquivoContexto { pub itens: Vec<Arquivado>, #[serde(default)] pub pedidos_no_turno: u32, #[serde(default)] pub caracteres_no_turno: usize }
impl ArquivoContexto {
    pub fn arquivar(&mut self, id_chamada: &str, ferramenta: &str, texto: &str, motivo: &str) -> String; // devolve a chave
    pub fn marcador(a: &Arquivado) -> String;
    pub fn novo_turno(&mut self);
}
pub fn executar(arquivo: &mut ArquivoContexto, args: &serde_json::Value) -> Result<String, String>;
// argumentos: {chave: string (obrigatório), de: integer>=1, ate: integer>=1, termo: string}
```

Faça 4 mudanças:

1. `crates/zylos-agente/src/tipos.rs`, struct `Execucao`: novo campo depois de `ultima_chamada_modelo`:
   `#[serde(default, skip_serializing_if = "crate::arquivo_contexto::ArquivoContexto::vazio")] pub arquivo_contexto: crate::arquivo_contexto::ArquivoContexto,` — e em `arquivo_contexto.rs` acrescente `impl ArquivoContexto { pub fn vazio(&self) -> bool { self.itens.is_empty() } }` (bloco novo no fim do arquivo, antes de `#[cfg(test)]`; use como âncora a linha `#[cfg(test)]` daquele arquivo).
   Trecho atual de tipos.rs:
```rust
    /// Quando o modelo respondeu pela última vez (F37.6: compactação ociosa).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ultima_chamada_modelo: Option<DateTime<Utc>>,
}
```
2. `crates/zylos-agente/src/lib.rs`, em `Execucao::nova` (struct literal):
```rust
            voltas_condicao: 0,
            ultima_chamada_modelo: None,
        }
    }
```
   acrescente `arquivo_contexto: Default::default(),`.
3. `crates/zylos-ferramentas/src/embutidas/internas.rs`: nova constante `pub const CONTEXTO_RECUPERAR_FAIXA: &str = "contexto.recuperar_faixa";` (com doc: "F39.18: lê de volta uma faixa do conteúdo que a compactação tirou da conversa."), incluída em `interna()`; novo construtor `pub fn contexto_recuperar_faixa() -> Self` no mesmo estilo dos outros (Efeito::Leitura), descrição: "Lê de volta, por chave, uma faixa de linhas (de, ate) ou as linhas com um termo, do conteúdo que a compactação tirou da conversa (aparece como [arquivado chave=...]). Limite de 4 pedidos e 12 mil caracteres por passo." Esquema: `{"type":"object","properties":{"chave":{"type":"string","pattern":"^a[0-9a-f]{16}$"},"de":{"type":"integer","minimum":1},"ate":{"type":"integer","minimum":1},"termo":{"type":"string","minLength":1,"maxLength":200}},"required":["chave"],"additionalProperties":false}`. Em `embutidas/mod.rs` exporte a constante no `pub use internas::{...}` e registre `Arc::new(Interna::contexto_recuperar_faixa())` em `todas()` depois de `plano_apresentar`. Em `crates/zylos-ferramentas/src/lib.rs` a linha 20 hoje é `    interna, DELEGAR, PERGUNTA, PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER,` (dentro de um `pub use embutidas::{...}`): acrescente `CONTEXTO_RECUPERAR_FAIXA`.
   Trechos atuais:
```rust
// internas.rs
/// Modo plano (37.4): o agente mostra o plano e espera a pessoa aprovar antes de mexer.
pub const PLANO_APRESENTAR: &str = "plano.apresentar";

/// O laço do agente trata esta ferramenta por dentro?
pub fn interna(nome: &str) -> bool {
    matches!(
        nome,
        PLANO_ESCREVER | PLANO_ATUALIZAR | PLANO_APRESENTAR | DELEGAR
    )
}
...
    pub fn delegar() -> Self {
        Self::delegar_para(&[])
    }
// embutidas/mod.rs
pub use internas::{interna, Interna, DELEGAR, PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER};
...
        Arc::new(Interna::plano_apresentar()),
        Arc::new(Interna::delegar()),
```
4. `crates/zylos-agente/src/lib.rs`, no laço que trata as ferramentas internas antes de rodar as outras (trecho atual abaixo), trate a nova ferramenta como o plano: valida e executa sobre `e.arquivo_contexto`:
```rust
        for c in &chamadas {
            if c.nome == zylos_ferramentas::PLANO_ESCREVER
                || c.nome == zylos_ferramentas::PLANO_ATUALIZAR
            {
                let r = match self.ferramentas.validar(&c.nome, &c.argumentos) {
                    Err(err) => Err(err),
                    Ok(()) => plano::aplicar(&mut e.plano, &c.nome, &c.argumentos)
                        .map(Saida::texto)
                        .map_err(ErroFerramenta::falhou),
                };
                plano_mudou |= r.is_ok();
                prontos.insert(c.id.clone(), r);
            } else if c.nome == zylos_ferramentas::PLANO_APRESENTAR && !prontos.contains_key(&c.id)
```
   Novo ramo `else if c.nome == zylos_ferramentas::CONTEXTO_RECUPERAR_FAIXA && !prontos.contains_key(&c.id) { let r = match self.ferramentas.validar(&c.nome, &c.argumentos) { Err(err) => Err(err), Ok(()) => arquivo_contexto::executar(&mut e.arquivo_contexto, &c.argumentos).map(Saida::texto).map_err(ErroFerramenta::falhou) }; prontos.insert(c.id.clone(), r); }`.
   E o limite é por passo: no laço principal, logo antes de `self.compactar_pedido(e).await;` (trecho atual: `            self.aconselhar_se_travado(e).await;\n            self.compactar_pedido(e).await;`), chame `e.arquivo_contexto.novo_turno();`.

Inclua também um teste em `arquivo_contexto.rs` (bloco novo dentro de `mod testes`, âncora: a primeira linha `    use super::*;` do módulo de testes) que confere que uma Execucao serializada sem itens não tem a chave `arquivo_contexto` — NÃO: Execucao não está acessível aí; em vez disso teste só `vazio()` (true no default, false depois de arquivar).
