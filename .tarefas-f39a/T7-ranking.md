Você escreve código Rust (edição 2021) para o projeto zylos-next, um agente de IA em Rust. Regras:
- Responda com UM bloco ```rust contendo o arquivo COMPLETO pedido, pronto para compilar, e depois no máximo 10 linhas de notas.
- Comentários e nomes em português (sem acentos em identificadores; acentos ok em comentários e strings).
- Só use as dependências listadas na tarefa e a std. Nada de unwrap() fora de testes; sem unsafe.
- Inclua `#[cfg(test)] mod testes` com testes de unidade que cubram o critério de aceite.
- Funções puras, sem rede, sem relógio global (receba o tempo por parâmetro quando precisar).
- Texto só ASCII/UTF-8 comum: sem caracteres invisíveis nem letras de outros alfabetos parecidas.
- Código passa em `cargo clippy -- -D warnings` (sem variáveis sem uso, sem clone desnecessário).

# Tarefa T7 (F39.72): arquivo `crates/zylos-grafo-codigo/src/ranking.rs`

Contexto: o crate `zylos-grafo-codigo` já monta um grafo de símbolos (funções, structs...) com arestas de chamada/uso, com arquivo e linha. Falta ranquear quais símbolos são mais relevantes para uma pergunta, para alimentar o contexto do agente com o arquivo e a linha certos (inspirado no cxpak: PageRank + sinais). Também falta uma chave de cache por arquivo para reconstruir só o que mudou.

Tipos existentes no crate (use `use crate::{GrafoCodigo, SimboloNodo, ArestaEvidencia, TipoAresta, TipoSimbolo, Confianca};`, NÃO redefina):
```rust
pub enum TipoSimbolo { Funcao, Metodo, Struct, Enum, Trait, Tipo, Classe, Interface, Modulo, Constante, Macro } // Copy, Eq, Serialize
pub enum TipoAresta { Chama, UsaTipo, Implementa } // Copy, Eq, Hash
pub enum Confianca { Alta, Media, Baixa } // Copy, Eq
pub struct SimboloNodo { pub id: usize, pub nome: String, pub tipo: TipoSimbolo, pub arquivo: String, pub linha: usize, pub linha_fim: usize, pub dono: Option<String> }
pub struct ArestaEvidencia { pub de: usize, pub para: Vec<usize>, pub nome_alvo: String, pub tipo: TipoAresta, pub arquivo: String, pub linha: usize, pub trecho: String, pub confianca: Confianca }
pub struct GrafoCodigo { pub simbolos: Vec<SimboloNodo>, pub arestas: Vec<ArestaEvidencia>, pub arquivos_lidos: usize, pub arquivos_pulados: Vec<(String, String)> }
// `id` de SimboloNodo == índice em `simbolos`. `de`/`para` são ids. Construtor de teste: GrafoCodigo::de_textos(&[(String /*caminho*/, String /*código*/)]) -> GrafoCodigo
```
Dependências permitidas: serde (Serialize), sha2 NÃO está disponível: para hash use `std::hash::{Hash, Hasher}` com `std::collections::hash_map::DefaultHasher` NÃO (não é estável entre versões) — implemente FNV-1a 64 bits à mão.

Especificação:
- `pub fn pagerank(g: &GrafoCodigo, amortecimento: f64, iteracoes: usize) -> Vec<f64>`: PageRank clássico sobre arestas de→para (cada `para` recebe; peso da aresta: Alta 1.0, Media 0.6, Baixa 0.3); nós sem saída distribuem igualmente; soma ≈ 1; grafo vazio = vec![].
- `#[derive(Debug, Clone, PartialEq, Serialize)] pub struct SimboloRanqueado { pub id: usize, pub nome: String, pub arquivo: String, pub linha: usize, pub linha_fim: usize, pub nota: f64, pub motivos: Vec<&'static str> }`.
- `pub fn termos_da_pergunta(pergunta: &str) -> Vec<String>`: separa em identificadores (alfanum e '_'), minúsculas, 3+ chars; também quebra snake_case e CamelCase em partes (ex.: "compactarAte" → "compactarate","compactar","ate"; descarte partes < 3).
- `pub fn ranquear(g: &GrafoCodigo, pergunta: &str, arquivos_recentes: &[String], limite: usize) -> Vec<SimboloRanqueado>`: nota = 0.45 * casamento_nome (1.0 se nome inteiro em minúsculas é termo; 0.6 se alguma parte do nome é termo; 0 senão; motivo "nome") + 0.15 * casamento_arquivo (algum termo aparece no caminho do arquivo; motivo "arquivo") + 0.25 * pagerank_normalizado (pr / max pr; motivo "central" se > 0.5) + 0.15 * recente (arquivo em arquivos_recentes; motivo "recente") + vizinhança: símbolos que chamam ou são chamados por um símbolo com casamento_nome 1.0 ganham +0.1 (motivo "vizinho"). Só devolve nota > 0; ordena por nota desc, empate por arquivo e linha; corta em `limite`.
- Cache: `pub const VERSAO_EXTRATOR: u32 = 1;` `pub fn fnv1a(bytes: &[u8]) -> u64`; `pub fn chave_cache(caminho_relativo: &str, tamanho: u64, mtime_seg: i64, conteudo_hash: Option<u64>) -> String` = hex de fnv1a sobre "{VERSAO_EXTRATOR}|{caminho com '\\' trocado por '/'}|{tamanho}|{mtime}|{hash ou '-'}". O caminho é sempre relativo (cache portável entre clones).

Critério de aceite (testes com GrafoCodigo::de_textos de 3-4 arquivos Rust pequenos, ex. `fn a() { b(); c(); } fn b() { c(); } fn c() {}`): pagerank soma ≈ 1 e o mais chamado tem a maior nota; pergunta "onde c é chamado" ranqueia `c` primeiro; vizinho aparece com motivo "vizinho"; arquivo recente sobe; limite corta; chave_cache muda com tamanho/mtime/versão e é igual com '\\' e '/'; termos_da_pergunta quebra CamelCase e snake_case.

IMPORTANTE: a resposta inteira precisa caber em 2400 tokens: código enxuto, poucos comentários, testes curtos (um por critério).
