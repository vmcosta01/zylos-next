//! `cargo xtask manifesto [--base]`: manifesto SHA-256 dos arquivos críticos e ações do GitHub
//! presas por SHA nos workflows que rodam no PC (F58.7).
//!
//! Arquivo crítico (Cargo.lock, workflows, deny.toml, quarentena.toml, aneis.toml, AGENTS.md,
//! CODEOWNERS, guardas de autoproteção dos ganchos) que muda sem o manifesto mudar junto deixa o
//! CI vermelho: a mudança fica visível no diff do manifesto e precisa ser explicada no bloco
//! "o que olhar" do PR (F58.3). Workflow com job `self-hosted` (o PC, que recebe chaves) só pode
//! usar ação presa por SHA de 40 dígitos. Rascunho do GPTAstra (GhostCLI), reescrito.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use anyhow::{bail, Context, Result};
use sha2::{Digest, Sha256};

const ARQUIVO: &str = ".github/manifesto.sha256";
const WORKFLOWS: &str = ".github/workflows";

const CABECALHO: &str = "\
# Manifesto SHA-256 dos arquivos críticos (F58.7), conferido por `cargo xtask manifesto` no CI.
# Mudou um arquivo daqui de propósito? Rode `cargo xtask manifesto --base` e explique a mudança
# no bloco \"o que olhar\" do PR (F58.3). Finais de linha CRLF contam como LF.
";

/// Arquivos críticos fixos; além deles, todo `.yml` direto de `.github/workflows/`.
const CRITICOS: &[&str] = &[
    "Cargo.lock",
    "deny.toml",
    "quarentena.toml",
    "aneis.toml",
    "AGENTS.md",
    ".github/CODEOWNERS",
    "crates/zylos-agente/src/ganchos.rs",
    "crates/zylos-ganchos/src/aprovacoes.rs",
];

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let base = crate::chave(&mut args, "--base");
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let atual = calcular(&raiz)?;
    let caminho = raiz.join(ARQUIVO);

    let mut problemas = Vec::new();
    if base {
        let linhas: String = atual.iter().map(|(c, s)| format!("{s}  {c}\n")).collect();
        fs::write(&caminho, format!("{CABECALHO}{linhas}"))
            .with_context(|| format!("gravar {ARQUIVO}"))?;
        println!("manifesto: regravado ({} arquivos)", atual.len());
    } else {
        let texto = fs::read_to_string(&caminho)
            .with_context(|| format!("ler {ARQUIVO} (crie com `cargo xtask manifesto --base`)"))?;
        problemas.extend(comparar(&ler(&texto)?, &atual));
    }
    for (nome, yml) in workflows(&raiz)? {
        problemas.extend(acoes_soltas(&nome, &yml));
    }
    if problemas.is_empty() {
        println!("manifesto: ok ({} arquivos críticos)", atual.len());
        return Ok(());
    }
    for p in &problemas {
        eprintln!("- {p}");
    }
    bail!(
        "{} problema(s) no manifesto dos arquivos críticos (F58.7). Mudança de propósito: rode \
         `cargo xtask manifesto --base` e explique no bloco \"o que olhar\" do PR.",
        problemas.len()
    )
}

/// Os `.yml` diretos de `.github/workflows/`, por nome, com o texto.
fn workflows(raiz: &Path) -> Result<Vec<(String, String)>> {
    let pasta = raiz.join(WORKFLOWS);
    let mut nomes = Vec::new();
    for e in fs::read_dir(&pasta).with_context(|| format!("ler {WORKFLOWS}"))? {
        let e = e?;
        let nome = e.file_name().to_string_lossy().into_owned();
        if nome.ends_with(".yml") && e.file_type()?.is_file() {
            nomes.push(format!("{WORKFLOWS}/{nome}"));
        }
    }
    nomes.sort();
    nomes
        .into_iter()
        .map(|n| {
            let t = fs::read_to_string(raiz.join(&n)).with_context(|| format!("ler {n}"))?;
            Ok((n, t))
        })
        .collect()
}

/// Caminho relativo → SHA-256 (hex) de cada arquivo crítico, com CRLF lido como LF.
pub(crate) fn calcular(raiz: &Path) -> Result<BTreeMap<String, String>> {
    let mut mapa = BTreeMap::new();
    for c in CRITICOS {
        let bytes =
            fs::read(raiz.join(c)).with_context(|| format!("arquivo crítico sumiu: {c}"))?;
        mapa.insert(c.to_string(), sha256_hex(&bytes));
    }
    for (nome, texto) in workflows(raiz)? {
        mapa.insert(nome, sha256_hex(texto.as_bytes()));
    }
    Ok(mapa)
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    let mut resto = bytes;
    // CRLF → LF sem copiar o arquivo: pula o '\r' que vem antes de '\n'.
    while let Some(i) = resto.windows(2).position(|w| w == b"\r\n") {
        h.update(&resto[..i]);
        resto = &resto[i + 1..];
    }
    h.update(resto);
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub(crate) fn ler(texto: &str) -> Result<BTreeMap<String, String>> {
    let mut mapa = BTreeMap::new();
    for (i, linha) in texto.lines().enumerate() {
        let linha = linha.trim_end();
        if linha.trim().is_empty() || linha.starts_with('#') {
            continue;
        }
        let Some((sha, caminho)) = linha.split_once("  ") else {
            bail!("{ARQUIVO}:{}: linha mal formada", i + 1);
        };
        if sha.len() != 64
            || !sha
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            bail!(
                "{ARQUIVO}:{}: o SHA-256 precisa de 64 dígitos hex minúsculos",
                i + 1
            );
        }
        mapa.insert(caminho.to_string(), sha.to_string());
    }
    Ok(mapa)
}

pub(crate) fn comparar(
    esperado: &BTreeMap<String, String>,
    atual: &BTreeMap<String, String>,
) -> Vec<String> {
    let mut msgs: Vec<String> = esperado
        .iter()
        .filter_map(|(c, s)| match atual.get(c) {
            Some(a) if a == s => None,
            Some(_) => Some(format!("`{c}` mudou sem atualizar o manifesto")),
            None => Some(format!("`{c}` está no manifesto mas não existe mais")),
        })
        .collect();
    msgs.extend(
        atual
            .keys()
            .filter(|c| !esperado.contains_key(*c))
            .map(|c| format!("`{c}` é novo e não está no manifesto")),
    );
    msgs.sort();
    msgs
}

fn preso_por_sha(valor: &str) -> bool {
    let referencia = valor.split_whitespace().next().unwrap_or("");
    referencia.rsplit_once('@').is_some_and(|(acao, sha)| {
        !acao.is_empty() && sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit())
    })
}

/// Em workflow com job no PC (`self-hosted`), toda ação de fora precisa estar presa por SHA.
pub(crate) fn acoes_soltas(nome: &str, yml: &str) -> Vec<String> {
    if !yml.contains("self-hosted") {
        return Vec::new();
    }
    yml.lines()
        .enumerate()
        .filter_map(|(i, linha)| {
            let l = linha.trim();
            let l = l.strip_prefix("- ").map_or(l, str::trim_start);
            let valor = l.strip_prefix("uses:")?.trim().trim_matches(['"', '\'']);
            // Imagem docker só passa presa por digest; ação local (./) é do próprio repositório.
            let preso = match valor.strip_prefix("docker://") {
                Some(img) => img
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .contains("@sha256:"),
                None => valor.starts_with("./") || preso_por_sha(valor),
            };
            (!preso).then(|| {
                format!(
                    "`{nome}`:{}: `{valor}` não está preso por SHA (jobs do PC recebem chaves)",
                    i + 1
                )
            })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn arvore() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        for c in CRITICOS {
            let p = d.path().join(c);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, format!("conteudo de {c}\n")).unwrap();
        }
        fs::create_dir_all(d.path().join(WORKFLOWS)).unwrap();
        fs::write(d.path().join(WORKFLOWS).join("ci.yml"), "on: push\n").unwrap();
        d
    }

    #[test]
    fn mudar_um_byte_aparece() {
        let d = arvore();
        let antes = calcular(d.path()).unwrap();
        assert_eq!(antes.len(), CRITICOS.len() + 1);
        assert!(comparar(&antes, &antes).is_empty());
        fs::write(d.path().join("deny.toml"), "outro\n").unwrap();
        let depois = calcular(d.path()).unwrap();
        assert_eq!(
            comparar(&antes, &depois),
            vec!["`deny.toml` mudou sem atualizar o manifesto"]
        );
    }

    #[test]
    fn crlf_e_lf_dao_o_mesmo_hash() {
        assert_eq!(sha256_hex(b"a\r\nb\r\n"), sha256_hex(b"a\nb\n"));
        assert_ne!(sha256_hex(b"a\rb"), sha256_hex(b"a\nb"));
    }

    #[test]
    fn workflow_novo_e_arquivo_sumido() {
        let d = arvore();
        let antes = calcular(d.path()).unwrap();
        fs::write(d.path().join(WORKFLOWS).join("novo.yml"), "x").unwrap();
        let depois = calcular(d.path()).unwrap();
        assert_eq!(
            comparar(&antes, &depois),
            vec!["`.github/workflows/novo.yml` é novo e não está no manifesto"]
        );
        assert!(comparar(&depois, &antes)[0].contains("não existe mais"));
        fs::remove_file(d.path().join("aneis.toml")).unwrap();
        let erro = calcular(d.path()).unwrap_err().to_string();
        assert!(erro.contains("arquivo crítico sumiu: aneis.toml"), "{erro}");
    }

    #[test]
    fn ler_ida_e_volta_e_linha_ruim() {
        let d = arvore();
        let mapa = calcular(d.path()).unwrap();
        let texto: String = mapa.iter().map(|(c, s)| format!("{s}  {c}\n")).collect();
        assert_eq!(ler(&format!("{CABECALHO}\n{texto}")).unwrap(), mapa);
        let erro = ler("# x\nabc123  Cargo.lock\n").unwrap_err().to_string();
        assert!(erro.contains(":2:"), "{erro}");
    }

    #[test]
    fn acoes_soltas_so_nos_workflows_do_pc() {
        let sha = "0123456789abcdef0123456789abcdef01234567";
        let pc = format!(
            "jobs:\n  a:\n    runs-on: [self-hosted, Windows]\n    steps:\n      - uses: actions/checkout@v4\n      - uses: actions/upload-artifact@{sha} # v4.6.2\n      - uses: ./acao\n      -   uses: \"x/y@main\"\n"
        );
        let v = acoes_soltas("w.yml", &pc);
        assert_eq!(v.len(), 2, "{v:?}");
        assert!(v[0].starts_with("`w.yml`:5:"));
        assert!(v[1].contains("x/y@main"));
        assert!(acoes_soltas("w.yml", "runs-on: ubuntu-latest\n- uses: a/b@v4\n").is_empty());
        assert!(acoes_soltas("w.yml", &format!("self-hosted\nuses: @{sha}\n")).len() == 1);
        let docker = "self-hosted\n- uses: docker://alpine:3\n- uses: docker://alpine@sha256:abc\n";
        let v = acoes_soltas("w.yml", docker);
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(v[0].contains("alpine:3"));
    }
}
