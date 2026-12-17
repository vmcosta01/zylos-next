<!-- modelo: gpt-6-astra -->
¦ //! Corpus dourado do `zylos-bancada`: tarefas em português, uma por linha (JSONL).
¦ //! Cada tarefa traz um verificador automático; não há juiz por modelo aqui.
¦
¦ use std::collections::HashSet;
¦
¦ use serde::{Deserialize, Serialize};
¦
¦ /// Verificador automático aplicado à resposta de uma tarefa.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]
¦ #[serde(tag = "tipo", rename_all = "snake_case")]
¦ pub enum Verificador {
¦ ····/// Todos os termos devem aparecer, sem diferenciar maiúsculas.
¦ ····Contem { termos: Vec<String> },
¦ ····/// Nenhum termo pode aparecer, sem diferenciar maiúsculas.
¦ ····NaoContem { termos: Vec<String> },
¦ ····/// A resposta deve casar com a expressão regular.
¦ ····Regex { padrao: String },
¦ ····/// Último número da resposta dentro da tolerância (aceita "3,5").
¦ ····Numero { valor: f64, tolerancia: f64 },
¦ ····/// Objeto JSON com todos os campos pedidos.
¦ ····Json { campos: Vec<String> },
¦ ····/// Letra A-Z isolada ou texto após "Resposta:" deve igualar `certa`.
¦ ····Escolha { certa: String },
¦ }
¦
¦ /// Uma tarefa do corpus dourado.
¦ #[derive(Debug, Clone, Serialize, Deserialize)]¦ pub struct Tarefa {
¦ ····pub id: String,
¦ ····pub categoria: String,
¦ ····pub sistema: Option<String>,
¦ ····pub pedido: String,
¦ ····#[serde(default = "padrao_max")]
¦ ····pub max_tokens: u32,
¦ ····pub verificador: Verificador,
¦ }
¦
¦ /// Limite de tokens usado quando o campo não vem no JSONL.
¦ fn padrao_max() -> u32 {
¦ ····512
¦ }
¦
¦ /// Lê um corpus JSONL, ignorando linhas vazias e comentários que começam com `//`.
¦ pub fn ler_corpus(texto: &str) -> Result<Vec<Tarefa>, String> {
¦ ····let mut tarefas: Vec<Tarefa> = Vec::new();
¦ ····let mut vistos = HashSet::new();
¦ ····for (indice, bruta) in texto.lines().enumerate() {
¦ ······let numero = indice + 1;
¦ ······let linha = bruta.trim();
¦ ······if linha.is_empty() || linha.starts_with("//") {
¦ ········continue;
¦ ······}
¦ ······let tarefa: Tarefa =
¦ ········serde_json::from_str(linha).map_err(|erro| format!("linha {numero}: {erro}"))?;
¦ ······if !vistos.insert(tarefa.id.clone()) {
¦ ········return Err(format!("linha {numero}: id repetido '{}'", tarefa.id));
¦ ······}
¦ ······tarefas.push(tarefa);
¦ ····}
¦ ····Ok(tarefas)
¦ }

— gpt-6-astra via GhostCLI · entrada 1207 / saída 1831 tokens
