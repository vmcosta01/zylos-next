Você escreve Rust para o projeto zylos (item F66.4 "DJEN por nome de parte ou empresa"). Nomes e comentários em português do Brasil. Crate `zylos-juridico`: serde, serde_json, regex, chrono, sha2 0.10, hex 0.4, thiserror. CLI `apps/zylos-cli`: clap derive, anyhow, reqwest (json, query), tokio, chrono.

## Contexto
`zylos djen` já consulta o Diário de Justiça Eletrônico pela OAB (API pública oficial `https://comunicaapi.pje.jus.br/api/v1/comunicacao`, sem captcha). A mesma API aceita `nomeParte=<nome>` (e `siglaTribunal`, `dataDisponibilizacaoInicio/Fim`, `pagina`, `itensPorPagina=100`). Cada item traz `destinatarios: [{"nome": "...", "polo": "A"|"P"}]`. Mencionada só no texto, a pessoa costuma ser terceira; só conta quando é destinatária. Homônimos: "FULANO LTDA" (empresa) não é a pessoa física "FULANO"; se o alvo é empresa e o nome dela pode ser de gente, o destinatário precisa vir escrito como empresa (com LTDA, S.A., S/A, EIRELI, EPP, ME, CIA, COMPANHIA, COOPERATIVA, BANCO...). Busca por nome toca dados pessoais: só com finalidade declarada, registro de quem pediu e para quê (sem guardar o nome em claro no registro: guarda o SHA-256 do nome normalizado), e nunca para processo em segredo (texto com "segredo de justiça"/"sigilo" fica de fora e é contado).

## Parte A — arquivo NOVO `crates/zylos-juridico/src/djen_parte.rs` (inteiro)
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)] #[serde(rename_all = "snake_case")] pub enum TipoAlvo { Pessoa, Empresa }
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)] pub struct Destinatario { #[serde(default)] pub nome: String, #[serde(default)] pub polo: Option<String> }
/// Nome para comparar: sem acento, maiúsculo, só letras/dígitos separados por um espaço.
pub fn normal(nome: &str) -> String;
/// O nome tem forma de empresa (palavras inteiras; "S.A." só com pontuação, "DE SA" é sobrenome).
pub fn parece_empresa(nome: &str) -> bool;
/// O destinatário é o alvo? Pessoa: nome normalizado igual e o destinatário NÃO parece empresa. Empresa: o nome normalizado sem as palavras de forma societária (LTDA, ME, EPP, EIRELI, SA, CIA, COMPANHIA, LIMITADA) é igual ao do alvo sem elas, e, se o alvo sem a forma societária tem 2 a 4 palavras só de letras (pode ser nome de gente), o destinatário precisa parecer empresa.
pub fn eh_alvo(alvo: &str, tipo: TipoAlvo, destinatario: &str) -> bool;
#[derive(Debug, Clone, Serialize)] pub struct ProcessoDaParte { pub numero: String, pub tribunal: Option<String>, pub orgao: Option<String>, pub classe: Option<String>, pub polo: Option<String>, pub publicacoes: usize, pub ultima: Option<String>, pub link: Option<String> }
#[derive(Debug, Clone, Default, Serialize)] pub struct Agrupado { pub processos: Vec<ProcessoDaParte>, pub publicacoes: usize, pub descartadas_homonimo: usize, pub descartadas_sigilo: usize }
/// Agrupa por número do processo (numeroprocessocommascara ou numero_processo) os itens em que o alvo é destinatário; mais recentes primeiro. Link só se for https num host que termina em ".jus.br".
pub fn agrupar(itens: &[ItemParte], alvo: &str, tipo: TipoAlvo) -> Agrupado;
/// Item da API com os destinatários (o resto como em crate::djen::Comunicacao).
#[derive(Debug, Clone, Default, Deserialize, Serialize)] pub struct ItemParte { #[serde(flatten)] pub comunicacao: crate::djen::Comunicacao, #[serde(default)] pub destinatarios: Vec<Destinatario> }
#[derive(Debug, Clone, Default, Deserialize)] pub struct RespostaParte { #[serde(default)] pub count: u64, #[serde(default)] pub items: Vec<ItemParte> }
#[derive(Debug, Clone, Serialize, Deserialize)] pub struct Registro { pub quando: String, pub quem: String, pub finalidade: String, pub tipo: TipoAlvo, pub alvo_sha256: String, pub processos: usize }
/// Monta o registro (alvo só como SHA-256 hex de `normal(alvo)`). Erros: finalidade com menos de 10 letras, quem vazio.
pub fn registro(quem: &str, finalidade: &str, alvo: &str, tipo: TipoAlvo, processos: usize, quando: chrono::DateTime<chrono::Utc>) -> Result<Registro, String>;
/// Relatório em Markdown: cabeçalho com alvo e finalidade, uma linha por processo, e as contagens de descartadas.
pub fn relatorio(alvo: &str, a: &Agrupado) -> String;
```
`crate::djen::Comunicacao` tem os campos (todos Option, serde com rename): id u64, data_disponibilizacao, sigla_tribunal (siglaTribunal), tipo_comunicacao, nome_orgao (nomeOrgao), texto, numero_processo, numeroprocessocommascara, link, nome_classe (nomeClasse), tipo_documento. Para sigilo use `zylos_egress`? NÃO (sem dependência): regex própria sobre `texto` sem acento: "segredo de justica" ou "sigilo".
Testes: pessoa × "FULANO DE TAL LTDA" descartado; empresa "Fulano de Tal Ltda" × destinatário "FULANO DE TAL" descartado e × "FULANO DE TAL - LTDA" aceito; "DE SA" não parece empresa; agrupar junta 2 publicações do mesmo processo; item com segredo é descartado; link http ou de outro host vira None; registro sem finalidade = erro e não contém o nome.

## Parte B — CLI: arquivo NOVO `apps/zylos-cli/src/djen_parte.rs` (inteiro) + edições em main.rs
```rust
#[derive(clap::Args)] pub struct ArgsDjenParte {
  /// Nome da parte ou razão social, como aparece no processo
  pub nome: String,
  #[arg(long, value_enum, default_value = "pessoa")] pub tipo: TipoCli, // Pessoa | Empresa → TipoAlvo
  /// Para que é a busca (obrigatório: fica no registro)
  #[arg(long)] pub finalidade: String,
  /// Quem pediu (padrão: variável USER/USERNAME)
  #[arg(long)] pub quem: Option<String>,
  /// Sigla do tribunal (ex.: TJSP); sem ela, todos
  #[arg(long)] pub tribunal: Option<String>,
  /// Dias para trás (padrão 30, no máximo 365)
  #[arg(long, default_value_t = 30)] pub dias: u32,
  /// Pasta do estado (o registro vai em `<estado>/buscas-por-nome.jsonl`)
  #[arg(long, env = "ZYLOS_DJEN_ESTADO")] pub estado: Option<std::path::PathBuf>,
}
pub async fn rodar(a: ArgsDjenParte, json: bool) -> anyhow::Result<i32>;
```
Consulta em páginas de 100 até 20 páginas (se a 20ª vier cheia, avisa "resultado cortado"); 429 espera 60 s uma vez (como o djen); erro de rede = sai 1 e diz "erro de consulta (não é 'sem resultados')". Pasta padrão: `dirs`? NÃO: use `std::env::var("HOME").or(USERPROFILE)` + `.zylos/djen`. Grava o registro (append, uma linha JSON) ANTES de imprimir o resultado; se não conseguir gravar o registro, não mostra o resultado e sai 1. Imprime `relatorio` (ou JSON do Agrupado). User-Agent "zylos-djen". Sai 0.
main.rs (edições JSONL): `mod djen_parte;` depois de `mod djen;`; variante `/// Busca no DJEN por nome de parte ou empresa (com finalidade e registro)` `DjenParte(djen_parte::ArgsDjenParte),` logo depois de `Processo(processo::ArgsProcesso),`; em `precisa_gateway` acrescente `| Commands::DjenParte(_)` depois de `| Commands::Processo(_)`; no match: `Commands::DjenParte(a) => std::process::exit(djen_parte::rodar(a, cli.format == "json").await?),` depois da linha do Processo. `crates/zylos-juridico/src/lib.rs`: `pub mod djen_parte;` depois de `pub mod djen;`.

Linhas atuais de main.rs que servem de âncora (únicas):
`mod djen;` / `    Processo(processo::ArgsProcesso),` / `            | Commands::Processo(_)` / `        Commands::Processo(a) => std::process::exit(processo::rodar(a).await?),` ; lib.rs: `pub mod djen;`.

PROTOCOLO DE RESPOSTA (obrigatório): o arquivo `crates/zylos-juridico/src/djen_parte.rs`, depois uma linha só com "=====CLI=====" e o arquivo `apps/zylos-cli/src/djen_parte.rs`; em ambos cada linha começa com "¦ " e cada espaço de indentação inicial vira "·". Depois uma linha só com "=====EDICOES=====" e as edições, uma por linha em JSONL {"arquivo":"...","antes":"...","depois":"..."}. Nada além disso.
