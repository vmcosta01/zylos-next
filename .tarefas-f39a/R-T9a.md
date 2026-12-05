Você é revisor de código Rust do projeto zylos-next (agente de IA em Rust). Um OUTRO modelo escreveu a mudança (diff) abaixo a partir da especificação abaixo. Revise em duas etapas, nesta ordem:

1. Conformidade com a especificação: liste cada requisito da especificação e diga se o código cumpre (SIM/NÃO/PARCIAL), citando a função. Requisito faltando ou diferente é problema.
2. Qualidade: bugs (off-by-one, pânico possível, overflow, fatias de string em byte que não é limite de char, laços infinitos, divisão por zero), testes que não testam o que dizem, código que não compila com rustc estável ou que falha no `cargo clippy -- -D warnings`, desempenho ruim óbvio.

Formato da resposta:
- Primeira linha exatamente: `VEREDITO: APROVADO` ou `VEREDITO: CORRIGIR`.
- Depois a lista de conformidade (curta).
- Depois os problemas, numerados, cada um com: gravidade (alta/média/baixa), onde (função), o que está errado, e a correção exata (trecho de código substituto).
Não reescreva o arquivo inteiro. Não invente problemas: se estiver bom, aprove.

## Especificação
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

## Resultado: compila; cargo test -p zylos-agente --lib: 193 passaram. (O rascunho veio com linhas perdidas no transporte e um construtor com campos inventados; o coordenador montou a mudança seguindo a intenção do rascunho e o padrão Perfil::novo dos vizinhos.)

## Diff
```diff
diff --git a/crates/zylos-agente/src/arquivo_contexto.rs b/crates/zylos-agente/src/arquivo_contexto.rs
index e404928..c9d8d09 100644
--- a/crates/zylos-agente/src/arquivo_contexto.rs
+++ b/crates/zylos-agente/src/arquivo_contexto.rs
@@ -249,10 +249,25 @@ pub fn executar(arquivo: &mut ArquivoContexto, args: &serde_json::Value) -> Resu
     arquivo.recuperar(chave_val, de, ate)
 }
 
+impl ArquivoContexto {
+    /// Devolve `true` quando não há itens arquivados (usado para omitir na serialização).
+    pub fn vazio(&self) -> bool {
+        self.itens.is_empty()
+    }
+}
+
 #[cfg(test)]
 mod testes {
     use super::*;
 
+    #[test]
+    fn vazio_reflete_presenca_de_itens() {
+        let mut ac = ArquivoContexto::default();
+        assert!(ac.vazio());
+        ac.arquivar("c1", "ferramenta", "texto", "motivo");
+        assert!(!ac.vazio());
+    }
+
     fn texto_com_linhas(n: usize) -> String {
         (1..=n)
             .map(|i| format!("linha {}", i))
diff --git a/crates/zylos-agente/src/lib.rs b/crates/zylos-agente/src/lib.rs
index 0c81d76..128f02a 100644
--- a/crates/zylos-agente/src/lib.rs
+++ b/crates/zylos-agente/src/lib.rs
@@ -12,26 +12,26 @@
 
 pub mod agui;
 pub mod ajudantes;
+pub mod arquivo_contexto;
 pub mod avaliacao;
 pub mod barreira_memoria;
-pub mod arquivo_contexto;
 pub mod cache_pedidos;
 pub mod cerebro;
 pub mod condicao;
 pub mod conselheiro;
 pub mod contexto;
-pub mod estimador;
-pub mod fidelidade;
-pub mod minificar;
 pub mod coordenacao;
 pub mod duravel;
 pub mod efeitos;
+pub mod estimador;
 pub mod ferramentas_texto;
+pub mod fidelidade;
 pub mod formato;
 pub mod ganchos;
 pub mod governanca;
 pub mod instrucoes;
 pub mod mascara_provedor;
+pub mod minificar;
 pub mod modos;
 pub mod objetivo;
 mod plano;
@@ -317,6 +317,7 @@ impl Execucao {
             condicao_termino: None,
             voltas_condicao: 0,
             ultima_chamada_modelo: None,
+            arquivo_contexto: Default::default(),
         }
     }
 
@@ -1708,6 +1709,8 @@ impl Agente {
             }
             self.aplicar_orientacoes(e);
             self.aconselhar_se_travado(e).await;
+            // F39.18: o limite de contexto.recuperar_faixa vale por passo.
+            e.arquivo_contexto.novo_turno();
             self.compactar_pedido(e).await;
             self.compactar_ocioso(e).await;
             self.compactar_se_preciso(e).await;
@@ -2330,6 +2333,16 @@ impl Agente {
                 };
                 plano_mudou |= r.is_ok();
                 prontos.insert(c.id.clone(), r);
+            } else if c.nome == zylos_ferramentas::CONTEXTO_RECUPERAR_FAIXA
+                && !prontos.contains_key(&c.id)
+            {
+                let r = match self.ferramentas.validar(&c.nome, &c.argumentos) {
+                    Err(err) => Err(err),
+                    Ok(()) => arquivo_contexto::executar(&mut e.arquivo_contexto, &c.argumentos)
+                        .map(Saida::texto)
+                        .map_err(ErroFerramenta::falhou),
+                };
+                prontos.insert(c.id.clone(), r);
             } else if c.nome == zylos_ferramentas::PLANO_APRESENTAR && !prontos.contains_key(&c.id)
             {
                 let r = self.ferramentas.validar(&c.nome, &c.argumentos).map(|()| {
diff --git a/crates/zylos-agente/src/tipos.rs b/crates/zylos-agente/src/tipos.rs
index d5e6a90..fee3264 100644
--- a/crates/zylos-agente/src/tipos.rs
+++ b/crates/zylos-agente/src/tipos.rs
@@ -411,6 +411,12 @@ pub struct Execucao {
     /// Quando o modelo respondeu pela última vez (F37.6: compactação ociosa).
     #[serde(default, skip_serializing_if = "Option::is_none")]
     pub ultima_chamada_modelo: Option<DateTime<Utc>>,
+    /// F39.18: conteúdo arquivado pela compactação, recuperável por ferramenta.
+    #[serde(
+        default,
+        skip_serializing_if = "crate::arquivo_contexto::ArquivoContexto::vazio"
+    )]
+    pub arquivo_contexto: crate::arquivo_contexto::ArquivoContexto,
 }
 
 /// O que a pessoa escolheu no chat: outro modelo (`"provedor/modelo"`) e o nível de
diff --git a/crates/zylos-ferramentas/src/embutidas/internas.rs b/crates/zylos-ferramentas/src/embutidas/internas.rs
index 3b576c0..11b7077 100644
--- a/crates/zylos-ferramentas/src/embutidas/internas.rs
+++ b/crates/zylos-ferramentas/src/embutidas/internas.rs
@@ -14,12 +14,14 @@ pub const PLANO_ATUALIZAR: &str = "plano.atualizar";
 pub const DELEGAR: &str = "agente.delegar";
 /// Modo plano (37.4): o agente mostra o plano e espera a pessoa aprovar antes de mexer.
 pub const PLANO_APRESENTAR: &str = "plano.apresentar";
+/// F39.18: lê de volta uma faixa do conteúdo que a compactação tirou da conversa.
+pub const CONTEXTO_RECUPERAR_FAIXA: &str = "contexto.recuperar_faixa";
 
 /// O laço do agente trata esta ferramenta por dentro?
 pub fn interna(nome: &str) -> bool {
     matches!(
         nome,
-        PLANO_ESCREVER | PLANO_ATUALIZAR | PLANO_APRESENTAR | DELEGAR
+        PLANO_ESCREVER | PLANO_ATUALIZAR | PLANO_APRESENTAR | DELEGAR | CONTEXTO_RECUPERAR_FAIXA
     )
 }
 
@@ -102,6 +104,28 @@ impl Interna {
         Self::delegar_para(&[])
     }
 
+    /// F39.18: recupera uma faixa do arquivo de contexto da execução.
+    pub fn contexto_recuperar_faixa() -> Self {
+        Interna {
+            perfil: Perfil::novo(
+                CONTEXTO_RECUPERAR_FAIXA,
+                "Lê de volta, por chave, uma faixa de linhas (de, ate) ou as linhas com um termo, do conteúdo que a compactação tirou da conversa (aparece como [arquivado chave=...]). Limite de 4 pedidos e 12 mil caracteres por passo.",
+                json!({
+                    "type": "object",
+                    "properties": {
+                        "chave": {"type": "string", "pattern": "^a[0-9a-f]{16}$"},
+                        "de": {"type": "integer", "minimum": 1},
+                        "ate": {"type": "integer", "minimum": 1},
+                        "termo": {"type": "string", "minLength": 1, "maxLength": 200}
+                    },
+                    "required": ["chave"],
+                    "additionalProperties": false
+                }),
+                Efeito::Leitura,
+            ),
+        }
+    }
+
     /// `agente.delegar` com os bots que existem nesta instalação: o esquema só aceita esses
     /// nomes em `perfil` e a descrição os lista, para o modelo não inventar um (B14). Lista
     /// vazia = qualquer nome (o registro de referência e quem não sabe os bots).
diff --git a/crates/zylos-ferramentas/src/embutidas/mod.rs b/crates/zylos-ferramentas/src/embutidas/mod.rs
index 84b2b30..3dddaeb 100644
--- a/crates/zylos-ferramentas/src/embutidas/mod.rs
+++ b/crates/zylos-ferramentas/src/embutidas/mod.rs
@@ -8,7 +8,10 @@ mod relogio;
 use std::sync::Arc;
 
 pub use humano::{opcoes_do_cartao, rotulos, segue_sem_esperar, Perguntar, PERGUNTA};
-pub use internas::{interna, Interna, DELEGAR, PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER};
+pub use internas::{
+    interna, Interna, CONTEXTO_RECUPERAR_FAIXA, DELEGAR, PLANO_APRESENTAR, PLANO_ATUALIZAR,
+    PLANO_ESCREVER,
+};
 pub use matematica::{avaliar, Calculadora};
 pub use relogio::Relogio;
 
@@ -23,6 +26,7 @@ pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
         Arc::new(Interna::plano_escrever()),
         Arc::new(Interna::plano_atualizar()),
         Arc::new(Interna::plano_apresentar()),
+        Arc::new(Interna::contexto_recuperar_faixa()),
         Arc::new(Interna::delegar()),
     ]
 }
diff --git a/crates/zylos-ferramentas/src/lib.rs b/crates/zylos-ferramentas/src/lib.rs
index 8373d69..619e673 100644
--- a/crates/zylos-ferramentas/src/lib.rs
+++ b/crates/zylos-ferramentas/src/lib.rs
@@ -17,7 +17,8 @@ pub mod grafo;
 pub mod idempotencia;
 pub mod lsp;
 pub use embutidas::{
-    interna, DELEGAR, PERGUNTA, PLANO_APRESENTAR, PLANO_ATUALIZAR, PLANO_ESCREVER,
+    interna, CONTEXTO_RECUPERAR_FAIXA, DELEGAR, PERGUNTA, PLANO_APRESENTAR, PLANO_ATUALIZAR,
+    PLANO_ESCREVER,
 };
 #[cfg(feature = "memoria")]
 pub mod documentos;
```
