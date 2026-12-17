<!-- modelo: gpt-6-astra -->
¦ //! Comando de linha da bancada: medir, resumir, comparar e planejar.
¦
¦ use std::env;
¦ use std::fs;¦ use std::io::Write;
¦ use std::path::PathBuf;
¦ use std::time::Duration;
¦
¦ use clap::{Parser, Subcommand};
¦ use zylos_bancada::corpus::Tarefa;
¦ use zylos_bancada::medicao::{Alvo, Medida};
¦ use zylos_bancada::planejador::{Maquina, Modelo, Pedido, planejar};
¦ use zylos_bancada::relatorio::{comparar, resumir};¦
¦ #[derive(Parser)]
¦ #[command(name = "zylos-bancada", version, about = "Bancada de medição do zylos")]
¦ struct Cli {
¦ ····#[command(subcommand)]¦ ····comando: Comando,
¦ }
¦
¦ #[derive(Subcommand)]
¦ enum Comando {
¦ ····/// Mede alvos contra o corpus e grava cada medida em JSONL¦ ····Medir {
¦ ········#[arg(long)]
¦ ········endereco: String,
¦ ········#[arg(long)]
¦ ········modelo: String,
¦ ········/// Nome da variável de ambiente com a chave (nunca a chave em si)
¦ ········#[arg(long)]
¦ ········chave_env: Option<String>,
¦ ········#[arg(long)]
¦ ········corpus: PathBuf,
¦ ········#[arg(long, default_value = "0,2000,8000")]
¦ ········enchimentos: String,
¦ ········#[arg(long, default_value_t = 3)]
¦ ········rodadas: u32,
¦ ········#[arg(long, default_value_t = 1)]
¦ ········aquecimento: u32,
¦ ········#[arg(long)]
¦ ········categorias: Option<String>,
¦ ········#[arg(long)]
¦ ········limite: Option<usize>,
¦ ········#[arg(long)]
¦ ········saida: PathBuf,
¦ ····},
¦ ····/// Resume um arquivo JSONL em markdown
¦ ····Resumir {
¦ ········#[arg(long)]¦ ········entrada: PathBuf,
¦ ····},
¦ ····/// Compara dois arquivos JSONL
¦ ····Comparar {
¦ ········#[arg(long)]¦ ········a: PathBuf,
¦ ········#[arg(long)]¦ ········b: PathBuf,
¦ ····},
¦ ····/// Planeja camadas e cabeças de KV a partir de JSON
¦ ····Planejar {
¦ ········#[arg(long)]
¦ ········modelo_json: PathBuf,
¦ ········#[arg(long)]
¦ ········maquina_json: PathBuf,
¦ ········#[arg(long)]
¦ ········contexto: usize,
¦ ········#[arg(long, default_value_t = 16)]¦ ········bits_kv: u32,
¦ ····},
¦ }
¦
¦ /// Converte texto JSONL (uma Medida por linha) em lista.
¦ fn ler_medidas(texto: &str) -> Result<Vec<Medida>, String> {
¦ ····let mut medidas = Vec::new();
¦ ····for (n, linha) in texto.lines().enumerate() {
¦ ········let linha = linha.trim();
¦ ········if linha.is_empty() {
¦ ············continue;
¦ ········}
¦ ········let medida: Medida =
¦ ············serde_json::from_str(linha).map_err(|e| format!("linha {}: {e}", n + 1))?;
¦ ········medidas.push(medida);
¦ ····}
¦ ····Ok(medidas)¦ }
¦
¦ /// Converte "0, 2000, 8000" em lista de números; aceita lista vazia como erro.
¦ fn lista_usize(texto: &str) -> Result<Vec<usize>, String> {
¦ ····let mut saida = Vec::new();
¦ ····for parte in texto.split(',') {
¦ ········let parte = parte.trim();
¦ ········if parte.is_empty() {
¦ ············continue;
¦ ········}
¦ ········let n: usize = parte.parse().map_err(|_| format!("número inválido: {parte}"))?;
¦ ········saida.push(n);
¦ ····}
¦ ····if saida.is_empty() {
¦ ········return Err("lista vazia".to_string());
¦ ····}
¦ ····Ok(saida)
¦ }

— gpt-6-astra via GhostCLI · entrada 1027 / saída 2655 tokens
