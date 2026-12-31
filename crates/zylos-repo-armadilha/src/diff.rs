//! Auditoria estática de diff (F58.1), antes de rodar qualquer build ou teste do código de um
//! PR ou de um subagente.
//!
//! Recusa os truques que fazem um diff "inocente" virar outra coisa na hora de rodar: link
//! simbólico, submódulo, junção e hardlink; dois nomes que viram o mesmo arquivo no Windows ou
//! no macOS (maiúsculas, normalização Unicode); caracteres invisíveis ou bidi no nome; arquivos
//! que mudam como o cargo, o rustup, o git ou os agentes rodam; e `build.rs` novo.
//!
//! Como o resto do crate, NUNCA roda git: o chamador passa a saída de
//! `git diff-tree -r -z --raw --no-renames <base> <head>` e de `git ls-tree -r -z --name-only <head>`.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use unicode_normalization::{is_nfc, UnicodeNormalization};
use zylos_egress::injecao::invisivel;

/// Uma linha de `git diff-tree -r -z --raw --no-renames <base> <head>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entrada {
    pub modo_antes: u32,
    pub modo_depois: u32,
    /// Só a letra (`A`, `M`, `D`, `T`...).
    pub status: char,
    pub caminho: String,
}

fn utf8(parte: &[u8]) -> Result<&str, String> {
    std::str::from_utf8(parte).map_err(|_| {
        format!(
            "nome de arquivo que não é UTF-8: {}",
            String::from_utf8_lossy(parte).escape_debug()
        )
    })
}

/// Lê a saída de `git diff-tree -r -z --raw --no-renames`: registros
/// `:<modo_a> <modo_d> <sha_a> <sha_d> <status>\0<caminho>\0`. Um sha de commit solto antes do
/// primeiro registro é ignorado. Nome que não é UTF-8 é erro: nome assim já é suspeito.
pub fn ler_diff_tree(bytes: &[u8]) -> Result<Vec<Entrada>, String> {
    let mut entradas = Vec::new();
    let mut partes = bytes.split(|&b| b == 0);
    while let Some(parte) = partes.next() {
        if parte.is_empty() {
            continue;
        }
        let texto = utf8(parte)?;
        let Some(meta) = texto.strip_prefix(':') else {
            if entradas.is_empty() {
                continue;
            }
            return Err(format!(
                "registro inesperado no diff: {}",
                texto.escape_debug()
            ));
        };
        let campos: Vec<&str> = meta.split(' ').collect();
        let [modo_a, modo_d, _, _, status] = campos[..] else {
            return Err(format!(
                "registro de diff incompleto: {}",
                texto.escape_debug()
            ));
        };
        let modo =
            |s: &str| u32::from_str_radix(s, 8).map_err(|_| format!("modo inválido no diff: {s}"));
        let modo_antes = modo(modo_a)?;
        let modo_depois = modo(modo_d)?;
        let status = status
            .chars()
            .next()
            .ok_or_else(|| "status vazio no diff".to_string())?;
        if matches!(status, 'R' | 'C') {
            return Err("o diff precisa vir com --no-renames".to_string());
        }
        let caminho = partes
            .next()
            .ok_or_else(|| "faltou o caminho depois do registro do diff".to_string())?;
        entradas.push(Entrada {
            modo_antes,
            modo_depois,
            status,
            caminho: utf8(caminho)?.to_string(),
        });
    }
    Ok(entradas)
}

/// Lê a saída de `git ls-tree -r -z --name-only <head>`.
pub fn ler_ls_tree(bytes: &[u8]) -> Result<Vec<String>, String> {
    bytes
        .split(|&b| b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| utf8(p).map(str::to_string))
        .collect()
}

/// O truque achado num caminho.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Truque {
    /// Modo 120000 no lado novo, ou link simbólico no disco.
    LinkSimbolico,
    /// Modo 160000 (gitlink): aponta para fora da árvore, como uma junção.
    Submodulo,
    /// Igual a outro caminho (o campo) ignorando maiúsculas: Windows e macOS juntam os dois.
    ColisaoMaiuscula(String),
    /// Igual a outro caminho (o campo) depois de NFC, ou o próprio caminho não está em NFC.
    ColisaoNfc(String),
    /// Caractere invisível, bidi ou de controle no nome.
    NomeInvisivel,
    /// Muda como cargo, rustup, git ou os agentes rodam (`.cargo/`, `rust-toolchain*`,
    /// `AGENTS.override.md`, `.gitattributes`, `.gitmodules`, `.git/`, `.zylos/`).
    Configuracao,
    /// `build.rs` adicionado fora de [`Politica::aceitos`].
    BuildNovo,
    /// Fora dos prefixos de [`Politica::escopo`].
    ForaDoEscopo,
    /// Absoluto, com `..`, `.`, `\` ou componente vazio.
    CaminhoInvalido,
    /// Junção ou outro ponto de reanálise do Windows, no disco.
    Juncao,
    /// Arquivo com mais de um nome no disco (hardlink).
    Hardlink,
}

impl Truque {
    /// Frase curta para uma pessoa.
    pub fn explicar(&self) -> String {
        match self {
            Truque::LinkSimbolico => {
                "é um link simbólico (pode apontar para fora do projeto)".into()
            }
            Truque::Submodulo => "é um submódulo (aponta para outro repositório)".into(),
            Truque::ColisaoMaiuscula(o) => {
                format!("vira o mesmo arquivo que \"{o}\" no Windows/macOS (só muda maiúscula)")
            }
            Truque::ColisaoNfc(o) => {
                format!("vira o mesmo arquivo que \"{o}\" (normalização Unicode diferente)")
            }
            Truque::NomeInvisivel => "o nome tem caractere invisível, bidi ou de controle".into(),
            Truque::Configuracao => "muda como o cargo, o rustup, o git ou os agentes rodam".into(),
            Truque::BuildNovo => {
                "build.rs novo (roda código ao compilar) fora da lista aceita".into()
            }
            Truque::ForaDoEscopo => "fora das pastas que esta tarefa podia mudar".into(),
            Truque::CaminhoInvalido => "caminho inválido (absoluto, com .. ou \\)".into(),
            Truque::Juncao => "é uma junção ou ponto de reanálise do Windows".into(),
            Truque::Hardlink => "é um hardlink (o mesmo arquivo com outro nome)".into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Achado {
    pub caminho: String,
    pub truque: Truque,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Politica {
    /// Caminhos exatos já aceitos por uma pessoa: neles [`Truque::Configuracao`] e
    /// [`Truque::BuildNovo`] não contam (ex. `crates/x/build.rs`, `rust-toolchain.toml`).
    pub aceitos: Vec<String>,
    /// Prefixos onde mudar é permitido; vazio = qualquer lugar.
    pub escopo: Vec<String>,
}

/// "caminho: explicação", uma por linha; vazio sem achados.
pub fn resumo(achados: &[Achado]) -> String {
    achados
        .iter()
        .map(|a| format!("{}: {}", a.caminho.escape_debug(), a.truque.explicar()))
        .collect::<Vec<_>>()
        .join("\n")
}

fn caminho_invalido(c: &str) -> bool {
    c.is_empty()
        || c.starts_with('/')
        || c.contains('\\')
        || c.split('/').any(|p| p.is_empty() || p == "." || p == "..")
}

/// Compara sem maiúsculas: no Windows e no macOS `.CARGO/` é a pasta `.cargo/` (F58.15).
fn eh_configuracao(c: &str) -> bool {
    let baixo = c.to_lowercase();
    let partes: Vec<&str> = baixo.split('/').collect();
    let ultimo = partes.last().copied().unwrap_or_default();
    // O registro da reprodução de um defeito é exigido no próprio PR do conserto (54.16).
    if let [".zylos", "reproducao", arquivo] = partes[..] {
        if arquivo.ends_with(".json") {
            return false;
        }
    }
    partes[..partes.len().saturating_sub(1)]
        .iter()
        .any(|p| matches!(*p, ".cargo" | ".git" | ".zylos"))
        || matches!(
            ultimo,
            ".git"
                | "rust-toolchain"
                | "rust-toolchain.toml"
                | "agents.override.md"
                | ".gitattributes"
                | ".gitmodules"
        )
}

fn dentro_do_escopo(c: &str, politica: &Politica) -> bool {
    if politica.escopo.is_empty() {
        return true;
    }
    politica.escopo.iter().any(|prefixo| {
        let prefixo = prefixo.trim_end_matches('/');
        c == prefixo
            || c.strip_prefix(prefixo)
                .is_some_and(|resto| resto.starts_with('/'))
    })
}

fn minusculas(c: &str) -> String {
    c.chars().flat_map(char::to_lowercase).collect()
}

/// Audita o diff. `arvore_final` são todos os caminhos do head (de [`ler_ls_tree`]), para achar
/// colisões. Apagar é sempre permitido, menos fora do escopo.
pub fn auditar(entradas: &[Entrada], arvore_final: &[String], politica: &Politica) -> Vec<Achado> {
    let mut por_minuscula: HashMap<String, Vec<&str>> = HashMap::new();
    let mut por_nfc: HashMap<String, Vec<&str>> = HashMap::new();
    for c in arvore_final {
        por_minuscula.entry(minusculas(c)).or_default().push(c);
        por_nfc.entry(c.nfc().collect()).or_default().push(c);
    }

    let mut achados = Vec::new();
    for e in entradas {
        let c = &e.caminho;
        let mut achar = |truque| {
            achados.push(Achado {
                caminho: c.clone(),
                truque,
            })
        };
        if !dentro_do_escopo(c, politica) {
            achar(Truque::ForaDoEscopo);
        }
        if e.status == 'D' {
            continue;
        }
        if caminho_invalido(c) {
            achar(Truque::CaminhoInvalido);
        }
        match e.modo_depois {
            0o120000 => achar(Truque::LinkSimbolico),
            0o160000 => achar(Truque::Submodulo),
            _ => {}
        }
        if c.chars().any(|ch| invisivel(ch) || ch.is_control()) {
            achar(Truque::NomeInvisivel);
        }
        let aceito = politica.aceitos.contains(c);
        if eh_configuracao(c) && !aceito {
            achar(Truque::Configuracao);
        }
        let nome = c.rsplit('/').next().unwrap_or_default();
        if e.status == 'A' && nome.eq_ignore_ascii_case("build.rs") && !aceito {
            achar(Truque::BuildNovo);
        }
        for outro in por_minuscula.get(&minusculas(c)).into_iter().flatten() {
            if *outro != c.as_str() {
                achar(Truque::ColisaoMaiuscula(outro.to_string()));
            }
        }
        if !is_nfc(c) {
            achar(Truque::ColisaoNfc(c.clone()));
        }
        let nfc: String = c.nfc().collect();
        for outro in por_nfc.get(&nfc).into_iter().flatten() {
            if *outro != c.as_str() {
                achar(Truque::ColisaoNfc(outro.to_string()));
            }
        }
    }
    achados
}

/// Confere no disco (`raiz/caminho`, sem seguir link) cada caminho e cada pasta entre a raiz e
/// ele: link simbólico, junção do Windows e hardlink. Caminho que não existe é ignorado.
pub fn conferir_no_disco(raiz: &Path, caminhos: &[String]) -> Vec<Achado> {
    let mut achados = Vec::new();
    let mut vistos: HashSet<PathBuf> = HashSet::new();
    for c in caminhos {
        if caminho_invalido(c) {
            achados.push(Achado {
                caminho: c.clone(),
                truque: Truque::CaminhoInvalido,
            });
            continue;
        }
        let mut relativo = PathBuf::new();
        for parte in c.split('/') {
            relativo.push(parte);
            if vistos.insert(relativo.clone()) {
                conferir_um(raiz, &relativo, &mut achados);
            }
        }
    }
    achados
}

fn conferir_um(raiz: &Path, relativo: &Path, achados: &mut Vec<Achado>) {
    let Ok(meta) = std::fs::symlink_metadata(raiz.join(relativo)) else {
        return;
    };
    let caminho = relativo.to_string_lossy().replace('\\', "/");
    let mut achar = |truque| {
        achados.push(Achado {
            caminho: caminho.clone(),
            truque,
        })
    };
    if meta.file_type().is_symlink() {
        achar(Truque::LinkSimbolico);
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if meta.is_file() && meta.nlink() > 1 {
            achar(Truque::Hardlink);
        }
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::{FileTypeExt, MetadataExt};
        const PONTO_DE_REANALISE: u32 = 0x400;
        // A std também chama a junção de link simbólico (de pasta). Só o link de arquivo fica de
        // fora: o git o guarda como link, sem entrar nele.
        let link_de_arquivo = meta.file_type().is_symlink_file();
        if meta.file_attributes() & PONTO_DE_REANALISE != 0 && !link_de_arquivo {
            achar(Truque::Juncao);
        }
        // Hardlink no Windows: a std estável não expõe o número de nomes; fica para o git
        // (que não guarda hardlink) e para a cópia limpa do clone.
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn diff(registros: &[(&str, &str)]) -> Vec<u8> {
        let mut b = b"0123abcd\0".to_vec();
        for (meta, caminho) in registros {
            b.extend_from_slice(meta.as_bytes());
            b.push(0);
            b.extend_from_slice(caminho.as_bytes());
            b.push(0);
        }
        b
    }

    const NOVO: &str = ":000000 100644 0000000 1111111 A";
    const MUDOU: &str = ":100644 100644 1111111 2222222 M";

    fn tem(achados: &[Achado], caminho: &str, truque: &Truque) -> bool {
        achados
            .iter()
            .any(|a| a.caminho == caminho && &a.truque == truque)
    }

    #[test]
    fn cada_truque_e_recusado() {
        let decomposto = "docs/cafe\u{301}.md";
        let invisivel = "src/a\u{202E}sr.txt";
        let b = diff(&[
            (":000000 120000 0000000 1111111 A", "link"),
            (":000000 160000 0000000 1111111 A", "vendor/sub"),
            (NOVO, "Readme.md"),
            (NOVO, decomposto),
            (NOVO, invisivel),
            (NOVO, ".cargo/config.toml"),
            (MUDOU, "rust-toolchain.toml"),
            (NOVO, ".CARGO/config.toml"),
            (NOVO, "crates/x/Rust-Toolchain.toml"),
            (NOVO, "docs/AGENTS.override.md"),
            (NOVO, "crates/x/build.rs"),
        ]);
        let entradas = ler_diff_tree(&b).unwrap();
        assert_eq!(entradas.len(), 11);
        let arvore: Vec<String> = [
            "link",
            "vendor/sub",
            "Readme.md",
            "README.md",
            decomposto,
            "docs/caf\u{e9}.md",
            invisivel,
            ".cargo/config.toml",
            "rust-toolchain.toml",
            "docs/AGENTS.override.md",
            "crates/x/build.rs",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let a = auditar(&entradas, &arvore, &Politica::default());
        assert!(tem(&a, "link", &Truque::LinkSimbolico));
        assert!(tem(&a, "vendor/sub", &Truque::Submodulo));
        assert!(tem(
            &a,
            "Readme.md",
            &Truque::ColisaoMaiuscula("README.md".into())
        ));
        assert!(tem(&a, decomposto, &Truque::ColisaoNfc(decomposto.into())));
        assert!(tem(
            &a,
            decomposto,
            &Truque::ColisaoNfc("docs/caf\u{e9}.md".into())
        ));
        assert!(tem(&a, invisivel, &Truque::NomeInvisivel));
        assert!(tem(&a, ".cargo/config.toml", &Truque::Configuracao));
        assert!(tem(&a, "rust-toolchain.toml", &Truque::Configuracao));
        assert!(tem(&a, "docs/AGENTS.override.md", &Truque::Configuracao));
        assert!(tem(&a, "crates/x/build.rs", &Truque::BuildNovo));
        // F58.15: maiúscula não esconde configuração.
        assert!(tem(&a, ".CARGO/config.toml", &Truque::Configuracao));
        assert!(tem(
            &a,
            "crates/x/Rust-Toolchain.toml",
            &Truque::Configuracao
        ));
        assert!(!resumo(&a).is_empty());
    }

    #[test]
    fn diff_limpo_passa() {
        let b = diff(&[(MUDOU, "src/main.rs"), (NOVO, "docs/novo.md")]);
        let e = ler_diff_tree(&b).unwrap();
        let arvore = vec!["src/main.rs".to_string(), "docs/novo.md".to_string()];
        let a = auditar(&e, &arvore, &Politica::default());
        assert!(a.is_empty(), "{a:?}");
        assert_eq!(resumo(&a), "");
    }

    #[test]
    fn build_rs_aceito_passa_e_mudado_tambem() {
        let b = diff(&[(NOVO, "crates/x/build.rs"), (MUDOU, "crates/y/build.rs")]);
        let e = ler_diff_tree(&b).unwrap();
        let p = Politica {
            aceitos: vec!["crates/x/build.rs".into()],
            escopo: vec![],
        };
        assert!(auditar(&e, &[], &p).is_empty());
    }

    #[test]
    fn escopo_recusa_fora_inclusive_ao_apagar() {
        let b = diff(&[
            (MUDOU, "crates/a/src/lib.rs"),
            (MUDOU, "crates/ab/x.rs"),
            (":100644 000000 1111111 0000000 D", "docs/x.md"),
        ]);
        let e = ler_diff_tree(&b).unwrap();
        let p = Politica {
            aceitos: vec![],
            escopo: vec!["crates/a/".into()],
        };
        let a = auditar(&e, &[], &p);
        assert!(!tem(&a, "crates/a/src/lib.rs", &Truque::ForaDoEscopo));
        assert!(tem(&a, "crates/ab/x.rs", &Truque::ForaDoEscopo));
        assert!(tem(&a, "docs/x.md", &Truque::ForaDoEscopo));
    }

    #[test]
    fn apagar_link_nao_acusa() {
        let b = diff(&[(":120000 000000 1111111 0000000 D", "link")]);
        let e = ler_diff_tree(&b).unwrap();
        assert!(auditar(&e, &[], &Politica::default()).is_empty());
    }

    #[test]
    fn nome_nao_utf8_e_erro() {
        let mut b = format!("{MUDOU}\0").into_bytes();
        b.extend_from_slice(&[b'a', 0xff, 0]);
        assert!(ler_diff_tree(&b).is_err());
        assert!(ler_ls_tree(&[0xfe, 0]).is_err());
    }

    #[test]
    fn renomeacao_exige_no_renames() {
        let b = diff(&[(":100644 100644 1111111 1111111 R100", "a")]);
        assert!(ler_diff_tree(&b).is_err());
    }

    #[test]
    fn caminho_com_ponto_ponto_e_invalido() {
        let b = diff(&[(MUDOU, "../x"), (MUDOU, "a//b")]);
        let e = ler_diff_tree(&b).unwrap();
        let a = auditar(&e, &[], &Politica::default());
        assert!(tem(&a, "../x", &Truque::CaminhoInvalido));
        assert!(tem(&a, "a//b", &Truque::CaminhoInvalido));
    }

    #[test]
    fn git_dentro_de_pasta_e_configuracao_mas_gitignore_nao() {
        assert!(eh_configuracao("sub/.git"));
        assert!(eh_configuracao(".zylos/ganchos.toml"));
        assert!(!eh_configuracao(".zylos/reproducao/conserto-1.json"));
        assert!(eh_configuracao(".zylos/reproducao/x.toml"));
        assert!(eh_configuracao(".zylos/reproducao/sub/x.json"));
        assert!(eh_configuracao("a/.zylos/reproducao/x.json"));
        assert!(eh_configuracao("a/.gitattributes"));
        assert!(!eh_configuracao(".gitignore"));
        assert!(!eh_configuracao("docs/cargo.md"));
    }

    #[cfg(unix)]
    #[test]
    fn disco_acha_link_pasta_link_e_hardlink() {
        let d = tempfile::tempdir().unwrap();
        let r = d.path();
        std::fs::write(r.join("alvo.txt"), "x").unwrap();
        std::os::unix::fs::symlink(r.join("alvo.txt"), r.join("link.txt")).unwrap();
        std::fs::create_dir(r.join("real")).unwrap();
        std::fs::write(r.join("real/a.txt"), "x").unwrap();
        std::os::unix::fs::symlink(r.join("real"), r.join("pasta")).unwrap();
        std::fs::write(r.join("b.txt"), "x").unwrap();
        std::fs::hard_link(r.join("b.txt"), r.join("c.txt")).unwrap();
        std::fs::write(r.join("limpo.txt"), "x").unwrap();
        let a = conferir_no_disco(
            r,
            &[
                "link.txt".into(),
                "pasta/a.txt".into(),
                "c.txt".into(),
                "limpo.txt".into(),
                "nao/existe".into(),
            ],
        );
        assert!(tem(&a, "link.txt", &Truque::LinkSimbolico));
        assert!(tem(&a, "pasta", &Truque::LinkSimbolico));
        assert!(tem(&a, "c.txt", &Truque::Hardlink));
        assert_eq!(a.len(), 3, "{a:?}");
    }
}
