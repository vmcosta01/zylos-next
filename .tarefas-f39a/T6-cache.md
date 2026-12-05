Você escreve código Rust (edição 2021) para o projeto zylos-next, um agente de IA em Rust. Regras:
- Responda com UM bloco ```rust contendo o arquivo COMPLETO pedido, pronto para compilar, e depois no máximo 10 linhas de notas.
- Comentários e nomes em português (sem acentos em identificadores; acentos ok em comentários e strings).
- Só use as dependências listadas na tarefa e a std. Nada de unwrap() fora de testes; sem unsafe.
- Inclua `#[cfg(test)] mod testes` com testes de unidade que cubram o critério de aceite.
- Funções puras, sem rede, sem relógio global (receba o tempo por parâmetro quando precisar).
- Texto só ASCII/UTF-8 comum: sem caracteres invisíveis nem letras de outros alfabetos parecidas.
- Código passa em `cargo clippy -- -D warnings` (sem variáveis sem uso, sem clone desnecessário).

Tipos existentes (crate zylos_pensar::conversa), não redefina, importe com `use zylos_pensar::conversa::{Mensagem, Parte, ChamadaFerramenta};`:
```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Parte {
    Texto { texto: String },
    Imagem { mime: String, base64: String },
    Raciocinio { texto: String, assinatura: Option<String>, cifrado: Option<String> },
}
impl Parte { pub fn texto(t: impl Into<String>) -> Self }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChamadaFerramenta { pub id: String, pub nome: String, pub argumentos: serde_json::Value }
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "papel", rename_all = "snake_case")]
pub enum Mensagem {
    Usuario { partes: Vec<Parte> },
    Assistente { partes: Vec<Parte>, chamadas: Vec<ChamadaFerramenta> },
    ResultadoFerramenta { id_chamada: String, partes: Vec<Parte>, erro: bool },
}
impl Mensagem { pub fn usuario(t: impl Into<String>) -> Self }
```
O laço estima tokens como caracteres / 4.

# Tarefa T6 (F39.19): arquivo `crates/zylos-agente/src/cache_prefixo.rs`

Contexto: o provedor (Anthropic, OpenAI) dá desconto em tokens de entrada lidos do cache de prompt, que vale para o PREFIXO idêntico da conversa. Quando o agente edita mensagens antigas (poda, compactação), o prefixo muda a partir da primeira mensagem editada e o cache daí em diante se perde. Queremos: (1) saber, a cada chamada, quantas mensagens do começo são iguais às da chamada anterior (prefixo estável) e onde foi a primeira edição; (2) medir no rastro a taxa de acerto de cache; (3) decidir se vale reescrever o histórico agora (break-even: custo de perder o cache vs. economia por turno das mensagens a menos).

Dependências permitidas: serde (Serialize, Deserialize), serde_json, sha2 (`use sha2::{Digest, Sha256};`).

Especificação:
- `pub fn impressao(m: &Mensagem) -> String`: sha256 hex (16 primeiros) de `serde_json::to_string(m)` (ou "" se falhar).
- `#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)] pub struct EstadoCache { pub impressoes: Vec<String>, pub sistema: String /* impressao do sistema */, pub chamadas: u64, pub entrada_total: u64, pub cache_lido_total: u64, pub cache_escrito_total: u64 }`.
- `#[derive(Debug, Clone, PartialEq, Serialize)] pub struct Comparacao { pub prefixo_estavel: usize, pub primeira_edicao: Option<usize>, pub sistema_mudou: bool, pub mensagens: usize }`.
- `impl EstadoCache`:
  - `pub fn comparar(&self, sistema: &str, mensagens: &[Mensagem]) -> Comparacao`: prefixo_estavel = quantas mensagens iniciais têm a mesma impressão da chamada anterior (0 se o sistema mudou); primeira_edicao = Some(i) se alguma mensagem i < impressoes.len() mudou (a primeira); None se só cresceu.
  - `pub fn registrar_chamada(&mut self, sistema: &str, mensagens: &[Mensagem], entrada: u64, cache_lido: u64, cache_escrito: u64)`: guarda as novas impressões e soma os totais.
  - `pub fn taxa_acerto(&self) -> f64`: cache_lido_total / (entrada_total + cache_lido_total + cache_escrito_total); 0.0 sem dados. (Na Anthropic `entrada` NÃO inclui os tokens lidos do cache.)
- `#[derive(Debug, Clone, Copy, PartialEq, Serialize)] pub struct Precos { pub entrada: f64, pub cache_lido: f64, pub cache_escrito: f64 }` (USD por milhão de tokens) com `pub const ANTHROPIC_PADRAO: Precos` = entrada 3.0, cache_lido 0.3, cache_escrito 3.75.
- `pub fn vale_reescrever(tokens_prefixo_perdido: u64, tokens_poupados_por_turno: u64, turnos_restantes_estimados: u64, p: &Precos) -> (bool, f64)`: custo extra de reescrever = tokens_prefixo_perdido * (cache_escrito - cache_lido) / 1e6 (o que era lido barato precisa ser escrito de novo); economia = tokens_poupados_por_turno * cache_lido * turnos_restantes / 1e6 + tokens_poupados_por_turno * (cache_escrito) / 1e6 (o turno da reescrita já não paga esses tokens). Devolve (economia >= custo, economia - custo).
- `pub fn primeira_editavel_sem_perder(estado: &EstadoCache, mensagens: usize, margem: usize) -> usize`: índice a partir do qual editar não perde o prefixo cacheado da última chamada: `estado.impressoes.len().saturating_sub(margem).min(mensagens)`. (A compactação usa para preferir editar depois desse ponto.)

Critério de aceite (testes): só acrescentar mensagens → primeira_edicao None e prefixo_estavel = tamanho anterior; editar a mensagem 2 de 6 → primeira_edicao Some(2), prefixo 2; trocar o sistema → prefixo 0 e sistema_mudou; taxa_acerto com números conhecidos; vale_reescrever: prefixo grande + poucos turnos = false, muitos turnos = true; serde ida e volta.

IMPORTANTE: a resposta inteira precisa caber em 2400 tokens: código enxuto, poucos comentários, testes curtos (um por critério).
