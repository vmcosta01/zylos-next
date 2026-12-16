Você escreve Rust para o projeto zylos (itens F66.12 e F66.13, autos do processo). Nomes e comentários em português do Brasil. Crate `zylos-juridico`: serde, serde_json, regex, chrono, sha2 0.10, hex 0.4, thiserror, std. CLI `apps/zylos-cli`: clap derive, anyhow, serde_json.

## F66.12 — hash de prova e fonte que mudou
Arquivo NOVO `crates/zylos-juridico/src/hashes.rs` (inteiro):
```rust
pub fn sha256_hex(bytes: &[u8]) -> String;
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct HashPeca { pub id: String, pub paginas: (usize, usize), pub sha256: String }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct HashesAutos { pub arquivo_sha256: String, pub paginas: usize, pub pecas: Vec<HashPeca>, pub quando: String }
/// SHA-256 do PDF inteiro (bytes) e de cada peça (o texto das páginas da peça unido por "\u{c}", em UTF-8).
pub fn hashes_dos_autos(pdf: &[u8], paginas: &[String], pecas: &[crate::autos::Peca], quando: &str) -> HashesAutos;
#[derive(Debug, Clone, PartialEq, Eq, Serialize)] pub struct Diferenca { pub arquivo_mudou: bool, pub pecas_mudadas: Vec<String>, pub pecas_novas: Vec<String>, pub pecas_sumidas: Vec<String> }
pub fn comparar(antes: &HashesAutos, agora: &HashesAutos) -> Diferenca;
/// Fontes consultadas (página da lei, decisão, documento) e quem dependia delas.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)] pub struct Fontes { #[serde(default)] pub fontes: Vec<FonteConsultada> }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)] pub struct FonteConsultada { pub id: String, pub onde: String, pub sha256: String, pub quando: String, #[serde(default)] pub dependentes: Vec<String> }
impl Fontes {
  /// Registra (ou atualiza, se o conteúdo é o mesmo) a fonte e acrescenta o dependente (sem repetir). Se a fonte já existe com outro hash, NÃO troca: devolve Err com a mensagem de que mudou (use `reabrir`).
  pub fn registrar(&mut self, id: &str, onde: &str, conteudo: &[u8], dependente: &str, quando: &str) -> Result<(), String>;
  /// Confere o conteúdo atual de cada fonte (id → bytes; ausente = não conferida). Devolve as fontes que mudaram com os dependentes a reabrir.
  pub fn mudaram(&self, atual: &std::collections::HashMap<String, Vec<u8>>) -> Vec<(String, Vec<String>)>;
  /// Aceita o conteúdo novo de uma fonte que mudou: troca o hash e devolve os dependentes, que o chamador marca como reabertos.
  pub fn reabrir(&mut self, id: &str, conteudo: &[u8], quando: &str) -> Option<Vec<String>>;
}
```
Testes: hash estável; mudar o texto de uma página muda só a peça dela; comparar acha mudada/nova/sumida; registrar 2× o mesmo conteúdo junta dependentes; conteúdo diferente = Err; mudaram + reabrir.

## F66.13 — índice dos autos com página e linha
Arquivo NOVO `crates/zylos-juridico/src/indice_autos.rs` (inteiro):
```rust
#[derive(Debug, Clone, PartialEq, Eq, Serialize)] pub struct Entrada { pub peca: String, pub tipo: &'static str, pub titulo: Option<String>, pub pagina: usize, pub linhas: usize, /* as 3 primeiras linhas não vazias da página, aparadas, até 120 caracteres cada */ pub abertura: Vec<String> }
/// Uma entrada por página, dizendo a que peça pertence (páginas fora de peça: peca "-" e tipo "outro").
pub fn indice(pecas: &[crate::autos::Peca], paginas: &[String]) -> Vec<Entrada>;
#[derive(Debug, Clone, PartialEq, Eq, Serialize)] pub struct Local { pub pagina: usize, pub linha: usize, pub peca: String, pub texto: String }
/// Onde o trecho aparece (comparação sem acento, sem caixa e com espaços compactados, dentro de cada linha e também atravessando para a linha seguinte). Página e linha contam de 1.
pub fn achar(pecas: &[crate::autos::Peca], paginas: &[String], trecho: &str) -> Vec<Local>;
```
`crate::autos::Peca` = { id: String, tipo: &'static str, titulo: Option<String>, pagina_inicio: usize, pagina_fim: usize, numero: u64 } (páginas de 1). `crate::normas::sem_acento(&str) -> String` existe. Testes curtos.

## CLI — edições em `apps/zylos-cli/src/autos.rs` (arquivo atual abaixo) e lib.rs, em JSONL
- `ArgsAutos` ganha: `/// Grava os SHA-256 do PDF e de cada peça ao lado do PDF (<arquivo>.hashes.json); se já existe, compara e diz o que mudou` `#[arg(long)] pub hashes: bool,`; `/// Mostra o índice página a página` `#[arg(long)] pub indice: bool,`; `/// Acha um trecho e diz página, linha e peça` `#[arg(long)] pub achar: Option<String>,`.
- `Saida` ganha `#[serde(skip_serializing_if = "Option::is_none")] hashes: Option<HashesAutos>`, `#[serde(skip_serializing_if = "Option::is_none")] diferenca: Option<Diferenca>`, `#[serde(skip_serializing_if = "Vec::is_empty")] indice: Vec<Entrada>`, `#[serde(skip_serializing_if = "Vec::is_empty")] achados: Vec<Local>`.
- Com `--hashes`: calcula (quando = agora em RFC 3339 via chrono::Utc), se `<arquivo>.hashes.json` existe lê e `comparar`; grava o novo só se não existia (o primeiro registro é a prova; mudança não sobrescreve: imprime "⚠️ os autos mudaram desde o registro: …" e sai com código 1 via retorno `Ok(1)` — mude `rodar` para devolver `Result<i32>`, e em main.rs a linha `Commands::Autos(a) => autos::rodar(a, cli.format == "json")?,` vira `Commands::Autos(a) => std::process::exit(autos::rodar(a, cli.format == "json")?),`).
- Texto: imprime o SHA-256 do arquivo (16 primeiros) e de cada peça, as entradas do índice (`  pág. N  <peça>  <primeira linha>`) e os achados (`  pág. N, linha L (<peça>): <texto>`).
- lib.rs: `pub mod hashes;` depois de `pub mod extrair;` e `pub mod indice_autos;` depois de `pub mod exner;`.

PROTOCOLO DE RESPOSTA (obrigatório): hashes.rs, depois uma linha só "=====INDICE=====" e indice_autos.rs (ambos com cada linha começando com "¦ " e cada espaço de indentação inicial escrito como "·"); depois uma linha só "=====EDICOES=====" e as edições, uma por linha em JSONL {"arquivo":"...","antes":"<trecho exato atual e único>","depois":"<novo>"}. Nada além disso.

## apps/zylos-cli/src/autos.rs (atual)
//! `zylos autos`: separa o PDF de um processo em peças, classifica as remissões internas e lê
//! os sinais de revisão do PDF (F64.4). O texto vem do `pdftotext` (poppler), página por
//! página; a análise está em `zylos_juridico::{autos, prova}`. Nada sai da máquina.

use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::{bail, Context, Result};
use clap::Args;
use serde::Serialize;
use zylos_juridico::autos::{self, Confianca, Peca, Remissao, Sistema};
use zylos_juridico::prova::{self, Revisao};

#[derive(Args)]
pub struct ArgsAutos {
    /// O PDF dos autos
    pub arquivo: PathBuf,
}

#[derive(Serialize)]
struct Saida {
    sistema: Sistema,
    paginas: usize,
    pecas: Vec<Peca>,
    remissoes: Vec<Remissao>,
    revisao: Revisao,
}

/// O texto de cada página (o `pdftotext` separa as páginas com form feed).
fn paginas(arquivo: &Path) -> Result<Vec<String>> {
    let saida = Command::new("pdftotext")
        .args(["-layout", "-enc", "UTF-8"])
        .arg(arquivo)
        .arg("-")
        .output()
        .context("não achei o pdftotext: instale o poppler")?;
    if !saida.status.success() {
        bail!(
            "o pdftotext falhou: {}",
            String::from_utf8_lossy(&saida.stderr).trim()
        );
    }
    let texto = String::from_utf8_lossy(&saida.stdout);
    let mut v: Vec<String> = texto.split('\u{c}').map(str::to_string).collect();
    // O form feed final deixa uma "página" vazia no fim.
    if v.last().is_some_and(|p| p.trim().is_empty()) {
        v.pop();
    }
    Ok(v)
}

pub fn rodar(a: ArgsAutos, json: bool) -> Result<()> {
    let bytes =
        std::fs::read(&a.arquivo).with_context(|| format!("lendo {}", a.arquivo.display()))?;
    let pags = paginas(&a.arquivo)?;
    let (sistema, pecas) = autos::pecas(&pags);
    let remissoes = autos::remissoes(&pecas, &pags);
    let s = Saida {
        sistema,
        paginas: pags.len(),
        pecas,
        remissoes,
        revisao: prova::forense_revisao(&bytes),
    };
    if json {
        println!("{}", serde_json::to_string(&s)?);
        return Ok(());
    }
    println!(
        "Autos: {:?}, {} páginas, {} peças",
        s.sistema,
        s.paginas,
        s.pecas.len()
    );
    if s.sistema == Sistema::Desconhecido {
        println!(
            "  Não reconheci PJe nem eproc: sem rodapé `Num. ... - Pág.` nem página de separação."
        );
    }
    for p in &s.pecas {
        println!(
            "  {:<14} págs. {:>4}-{:<4} {:<9} {}",
            p.id,
            p.pagina_inicio,
            p.pagina_fim,
            p.tipo,
            p.titulo.as_deref().unwrap_or("")
        );
    }
    let conta = |c: Confianca| s.remissoes.iter().filter(|r| r.confianca == c).count();
    println!(
        "Remissões: {} internas · {} ambíguas · {} quebradas",
        conta(Confianca::Interna),
        conta(Confianca::Ambigua),
        conta(Confianca::Quebrada)
    );
    for r in s
        .remissoes
        .iter()
        .filter(|r| r.confianca == Confianca::Quebrada)
    {
        println!("  quebrada: \"{}\" em {}", r.citado, r.origem);
    }
    println!("PDF: {}", s.revisao.veredito);
    if !s.revisao.acoes_perigosas.is_empty() {
        println!(
            "  ⚠️  ações que rodam ao abrir: {}",
            s.revisao.acoes_perigosas.join(", ")
        );
    }
    Ok(())
}
## main.rs (linha)
544:        Commands::Autos(a) => autos::rodar(a, cli.format == "json")?,
## lib.rs
33:pub mod ato;
34:pub mod audiencia;
35:pub mod autos;
36:pub mod calendario;
37:pub mod caso;
38:pub mod cnj;
39:pub mod datajud;
40:pub mod djen;
41:pub mod exner;
42:pub mod extrair;
43:pub mod normas;
44:pub mod prova;
45:pub mod verificar;
46:pub mod voz;
