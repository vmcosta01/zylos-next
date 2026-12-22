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

use zylos_juridico::hashes::{comparar, hashes_dos_autos, Diferenca, HashesAutos};
use zylos_juridico::indice_autos;
use zylos_juridico::indice_autos::{Entrada, Local};

#[derive(Args)]
pub struct ArgsAutos {
    /// O PDF dos autos
    pub arquivo: PathBuf,
    /// Grava os SHA-256 do PDF e de cada peça em `<arquivo>.hashes.json`; se já existe, compara e diz o que mudou
    #[arg(long)]
    pub hashes: bool,
    /// Mostra o índice página a página
    #[arg(long)]
    pub indice: bool,
    /// Acha um trecho e diz página, linha e peça
    #[arg(long)]
    pub achar: Option<String>,
}
#[derive(Serialize)]
struct Saida {
    sistema: Sistema,
    paginas: usize,
    pecas: Vec<Peca>,
    remissoes: Vec<Remissao>,
    revisao: Revisao,
    #[serde(skip_serializing_if = "Option::is_none")]
    hashes: Option<HashesAutos>,
    #[serde(skip_serializing_if = "Option::is_none")]
    diferenca: Option<Diferenca>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    indice: Vec<Entrada>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    achados: Vec<Local>,
}
/// Roda e devolve o código de saída (1 quando os autos mudaram desde o registro).
pub fn rodar(a: ArgsAutos, json: bool) -> Result<i32> {
    let bytes = std::fs::read(&a.arquivo)
        .with_context(|| format!("não li o PDF {}", a.arquivo.display()))?;
    let pags = paginas(&a.arquivo)?;
    // O texto tem de ser do mesmo PDF cujos bytes viram prova: trocado no meio, para.
    if std::fs::read(&a.arquivo).ok().as_deref() != Some(bytes.as_slice()) {
        bail!("o PDF mudou durante a leitura; rode de novo");
    }
    let (sistema, pecas) = autos::pecas(&pags);
    let remissoes = autos::remissoes(&pecas, &pags);
    let revisao = prova::forense_revisao(&bytes);
    let mut hashes = None;
    let mut diferenca = None;
    let mut mudou = false;
    if a.hashes {
        let quando = chrono::Utc::now().to_rfc3339();
        let novos = hashes_dos_autos(&bytes, &pags, &pecas, &quando);
        let mut nome = a.arquivo.as_os_str().to_os_string();
        nome.push(".hashes.json");
        let caminho = PathBuf::from(nome);
        let texto =
            serde_json::to_string_pretty(&novos).context("falha ao serializar os hashes")?;
        // create_new: o primeiro registro é a prova e nunca é sobrescrito, nem em corrida.
        let novo = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&caminho);
        if let Ok(mut f) = novo {
            std::io::Write::write_all(&mut f, texto.as_bytes())
                .with_context(|| format!("não gravei {}", caminho.display()))?;
        } else {
            let antes = std::fs::read_to_string(&caminho)
                .with_context(|| format!("não li {}", caminho.display()))?;
            let antes: HashesAutos =
                serde_json::from_str(&antes).context("registro de hashes inválido")?;
            diferenca = Some(comparar(&antes, &novos));
            mudou = diferenca.as_ref().is_some_and(|d| !d.nenhuma());
        }
        hashes = Some(novos);
    }
    let indice = if a.indice {
        indice_autos::indice(&pecas, &pags)
    } else {
        Vec::new()
    };
    let mut achados = Vec::new();
    if let Some(t) = &a.achar {
        achados = indice_autos::achar(&pecas, &pags, t);
    }
    let s = Saida {
        sistema,
        paginas: pags.len(),
        pecas,
        remissoes,
        revisao,
        hashes,
        diferenca,
        indice,
        achados,
    };
    if json {
        let t = serde_json::to_string(&s).context("falha ao serializar a saída")?;
        println!("{t}");
        return Ok(i32::from(mudou));
    }
    imprimir(&s);
    if let Some(h) = &s.hashes {
        println!(
            "SHA-256 do PDF: {}",
            h.arquivo_sha256.chars().take(16).collect::<String>()
        );
        for p in &h.pecas {
            println!(
                "  {}  {}",
                p.id,
                p.sha256.chars().take(16).collect::<String>()
            );
        }
    }
    if let Some(d) = &s.diferenca {
        if mudou {
            let arq = if d.arquivo_mudou { "sim" } else { "não" };
            println!("⚠️ os autos mudaram desde o registro: arquivo {arq}; mudadas [{}]; novas [{}]; sumidas [{}]", d.pecas_mudadas.join(", "), d.pecas_novas.join(", "), d.pecas_sumidas.join(", "));
        }
    }
    for e in &s.indice {
        println!(
            "  pág. {}  {}  {}",
            e.pagina,
            e.peca,
            e.abertura.first().map_or("", |x| x.as_str())
        );
    }
    if a.achar.is_some() {
        if s.achados.is_empty() {
            println!("  trecho não encontrado");
        }
        for l in &s.achados {
            println!(
                "  pág. {}, linha {} ({}): {}",
                l.pagina, l.linha, l.peca, l.texto
            );
        }
    }
    Ok(i32::from(mudou))
}

/// O texto de cada página (o `pdftotext` separa as páginas com form feed).
fn paginas(arquivo: &Path) -> Result<Vec<String>> {
    // Nome começando com "-" seria lido como opção do pdftotext.
    let arquivo = if arquivo.is_relative() {
        Path::new(".").join(arquivo)
    } else {
        arquivo.to_path_buf()
    };
    let saida = Command::new("pdftotext")
        .args(["-layout", "-enc", "UTF-8"])
        .arg(&arquivo)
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

/// O resumo de sempre: peças, remissões e sinais do PDF.
fn imprimir(s: &Saida) {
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
}
