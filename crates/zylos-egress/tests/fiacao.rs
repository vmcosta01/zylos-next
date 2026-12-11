//! Teste de fiação: garante que todo arquivo-fonte que faz rede externa
//! passa por `recibo::registrar` / `recibo::antes_de_enviar`, salvo
//! exceções registradas em `crates/zylos-egress/saidas-sem-recibo.txt`.
//!
//! O CI falha se:
//!  - aparecer uma chamada de rede nova sem recibo;
//!  - a lista contiver um caminho que não existe mais;
//!  - a lista contiver um caminho que já tem recibo (a lista só encolhe).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const MARCADORES_REDE: &[&str] = &[
    "reqwest::Client",
    "reqwest::get(",
    "reqwest::blocking",
    "ureq::",
    "hyper::Client",
    "TcpStream::connect",
    "tokio_tungstenite::connect",
    "UdpSocket::bind",
];

const MARCADORES_RECIBO: &[&str] = &["recibo::registrar", "recibo::antes_de_enviar"];

const PASTAS_EXCLUIDAS: &[&str] = &["target", "tests", "examples", "benches", "node_modules"];

fn raiz_workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn lista_excecoes() -> (PathBuf, BTreeSet<String>) {
    let caminho = raiz_workspace().join("crates/zylos-egress/saidas-sem-recibo.txt");
    let mut set = BTreeSet::new();
    if let Ok(texto) = fs::read_to_string(&caminho) {
        for linha in texto.lines() {
            let limpa = linha.split('#').next().unwrap_or("").trim();
            if !limpa.is_empty() {
                set.insert(limpa.replace('\\', "/"));
            }
        }
    }
    (caminho, set)
}

fn deve_pular(rel: &Path) -> bool {
    rel.components().any(|c| match c.as_os_str().to_str() {
        Some(s) => PASTAS_EXCLUIDAS.contains(&s),
        None => false,
    })
}

fn coletar_fontes() -> Vec<PathBuf> {
    let raiz = raiz_workspace();
    let mut fontes = Vec::new();
    for glob in ["crates", "apps"] {
        let base = raiz.join(glob);
        if !base.exists() {
            continue;
        }
        let subdirs: Vec<_> = fs::read_dir(&base)
            .into_iter()
            .flatten()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().is_dir())
            .collect();
        for sub in subdirs {
            let src = sub.path().join("src");
            if !src.exists() {
                continue;
            }
            percorrer(&src, &raiz, &mut fontes);
        }
    }
    fontes
}

fn percorrer(dir: &Path, raiz: &Path, saida: &mut Vec<PathBuf>) {
    let entradas = match fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return,
    };
    for entrada in entradas.flatten() {
        let caminho = entrada.path();
        if caminho.is_dir() {
            if let Some(nome) = caminho.file_name().and_then(|n| n.to_str()) {
                if PASTAS_EXCLUIDAS.contains(&nome) {
                    continue;
                }
            }
            percorrer(&caminho, raiz, saida);
        } else if caminho.extension().and_then(|e| e.to_str()) == Some("rs") {
            if let Ok(rel) = caminho.strip_prefix(raiz) {
                if !deve_pular(rel) {
                    saida.push(caminho.clone());
                }
            }
        }
    }
}

fn caminho_relativo(p: &Path) -> String {
    let raiz = raiz_workspace();
    p.strip_prefix(&raiz)
        .unwrap_or(p)
        .to_string_lossy()
        .replace('\\', "/")
}

fn contem_algum(texto: &str, marcadores: &[&str]) -> bool {
    marcadores.iter().any(|m| texto.contains(m))
}

fn classificar(p: &Path) -> (bool, bool) {
    let texto =
        fs::read_to_string(p).unwrap_or_else(|e| panic!("não consegui ler {}: {e}", p.display()));
    (
        contem_algum(&texto, MARCADORES_REDE),
        contem_algum(&texto, MARCADORES_RECIBO),
    )
}

#[test]
fn fiação_sem_chamada_de_rede_nova_sem_recibo() {
    let fontes = coletar_fontes();
    let (caminho_lista, excecoes) = lista_excecoes();

    let mut violacoes: Vec<String> = Vec::new();

    // 1) Arquivos que fazem rede mas não têm recibo.
    for fonte in &fontes {
        let (faz_rede, tem_recibo) = classificar(fonte);
        if !faz_rede {
            continue;
        }
        if tem_recibo {
            continue;
        }
        let rel = caminho_relativo(fonte);
        if !excecoes.contains(&rel) {
            violacoes.push(format!(
                "- {rel}: faz chamada de rede e nao passa pelo recibo. \
                 Envolva o envio em `zylos_egress::recibo::registrar` \
                 (ou, se o envio nao leva dados da pessoa, justifique e \
                 acrescente o caminho em `crates/zylos-egress/saidas-sem-recibo.txt`)."
            ));
        }
    }

    // 2) Exceções que apontam para caminho inexistente.
    let existentes: BTreeSet<String> = fontes.iter().map(|p| caminho_relativo(p)).collect();
    for exc in &excecoes {
        if !existentes.contains(exc) {
            violacoes.push(format!(
                "- lista de excecoes contem caminho que nao existe mais: {exc} (remova da lista)"
            ));
        }
    }

    // 3) Exceções que já têm recibo (a lista só encolhe).
    for fonte in &fontes {
        let (faz_rede, tem_recibo) = classificar(fonte);
        if !faz_rede {
            continue;
        }
        if !tem_recibo {
            continue;
        }
        let rel = caminho_relativo(fonte);
        if excecoes.contains(&rel) {
            violacoes.push(format!(
                "- lista de excecoes contem caminho que ja tem recibo: {rel} (remova da lista)"
            ));
        }
    }

    assert!(
        violacoes.is_empty(),
        "fiacao violada em {} ponto(s). Atualize o arquivo `{}` conforme abaixo:\n{}",
        violacoes.len(),
        caminho_lista.display(),
        violacoes.join("\n")
    );
}

/// Imprime a lista atualizada de exceções para regenerar manualmente o
/// arquivo `crates/zylos-egress/saidas-sem-recibo.txt`.
#[test]
#[ignore]
fn gerar_lista_atual_de_excecoes() {
    let fontes = coletar_fontes();
    let mut sem_recibo: Vec<String> = Vec::new();
    for fonte in fontes {
        let (faz_rede, tem_recibo) = classificar(&fonte);
        if faz_rede && !tem_recibo {
            sem_recibo.push(caminho_relativo(&fonte));
        }
    }
    sem_recibo.sort();
    println!("# Gerado em testes/fiacao.rs (cargo test --test fiacao -- --ignored)");
    println!("# Um caminho relativo por linha, barras '/', '#' comenta.");
    for c in sem_recibo {
        println!("{c}");
    }
}
