//! O `ARCHITECTURE.md` só pode citar tipos que existem no código.
//! Este teste extrai os identificadores entre crases do documento e procura
//! a definição de cada um nos `.rs` do workspace. Falha listando o que não achou.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Nomes citados no doc que não são tipos do zylos (arquivos, cabeçalhos HTTP,
/// tipos de crates de fora). Cada um com o motivo de estar fora.
const FORA_DO_CODIGO: &[(&str, &str)] = &[
    ("Dockerfile", "é um arquivo, não um tipo"),
    ("Deprecation", "cabeçalho HTTP"),
    ("CancellationToken", "tipo do tokio-util, crate de fora"),
    ("FromRequestParts", "tipo do axum, crate de fora"),
];

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// True se o texto parece tipo Rust: começa com maiúscula, só letras, dígitos
/// e `_`, não tem `::` e tem ao menos uma minúscula.
fn parece_tipo(texto: &str) -> bool {
    let mut chars = texto.chars();
    match chars.next() {
        Some(c) if c.is_ascii_uppercase() => {}
        _ => return false,
    }
    texto.len() == texto.chars().count()
        && texto
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_')
        && !texto.contains("::")
        // `ZYLOS_LISTEN` e afins são variáveis de ambiente, não tipos.
        && texto.chars().any(|c| c.is_ascii_lowercase())
}

/// Extrai os identificadores entre crases de um texto, ignorando o que estiver
/// dentro de blocos de código cercados por ``` (pares de linhas com ```).
fn extrair_tipos(texto: &str) -> BTreeSet<String> {
    let mut achados = BTreeSet::new();
    let mut em_codigo = false;
    for linha in texto.lines() {
        if linha.trim_start().starts_with("```") {
            em_codigo = !em_codigo;
            continue;
        }
        if em_codigo {
            continue;
        }
        for pedaco in linha.split('`').skip(1).step_by(2) {
            if parece_tipo(pedaco) {
                achados.insert(pedaco.to_string());
            }
        }
    }
    achados
}

/// Reconhece `struct X`, `enum X`, `trait X`, `type X` ou `union X` numa linha.
fn linha_define_tipo(linha: &str, nome: &str) -> bool {
    if linha.trim_start().starts_with("//") {
        return false;
    }
    for palavra in ["struct", "enum", "trait", "type", "union"] {
        let chave = format!("{palavra} {nome}");
        if let Some(pos) = linha.find(&chave) {
            let depois = &linha[pos + chave.len()..];
            let antes_ok =
                pos == 0 || !linha[..pos].ends_with(|c: char| c.is_alphanumeric() || c == '_');
            let depois_ok =
                depois.is_empty() || !depois.starts_with(|c: char| c.is_alphanumeric() || c == '_');
            if antes_ok && depois_ok {
                return true;
            }
        }
    }
    false
}

/// Reconhece variante de enum: a linha, sem espaços no começo, começa com
/// `X,`, `X {`, `X(`, `X =` ou é só `X`.
fn linha_e_variante(linha: &str, nome: &str) -> bool {
    let sem_espaco = linha.trim_start();
    if sem_espaco == nome {
        return true;
    }
    for resto in [",", " {", "(", " ="] {
        let com = format!("{nome}{resto}");
        if sem_espaco.starts_with(&com) {
            return true;
        }
    }
    false
}

/// True se algum `.rs` de `pastas` define o tipo `nome` (struct, enum, trait,
/// type, union ou variante de enum). Recursão manual com `read_dir`.
fn tipo_existe(pastas: &[&Path], nome: &str) -> bool {
    pastas.iter().any(|pasta| buscar_em_pasta(pasta, nome))
}

fn buscar_em_pasta(pasta: &Path, nome: &str) -> bool {
    let ok = |entrada: std::io::Result<std::fs::DirEntry>| -> Option<PathBuf> {
        let e = entrada.ok()?;
        let nome_arq = e.file_name().to_string_lossy().into_owned();
        if nome_arq == "target" || nome_arq == "arquivo" || nome_arq.starts_with('.') {
            return None;
        }
        Some(e.path())
    };
    for caminho in std::fs::read_dir(pasta)
        .into_iter()
        .flatten()
        .filter_map(ok)
    {
        if caminho.is_dir() {
            if buscar_em_pasta(&caminho, nome) {
                return true;
            }
        } else if caminho.extension().and_then(|e| e.to_str()) == Some("rs") {
            if let Ok(conteudo) = std::fs::read_to_string(&caminho) {
                if conteudo
                    .lines()
                    .any(|l| linha_define_tipo(l, nome) || linha_e_variante(l, nome))
                {
                    return true;
                }
            }
        }
    }
    false
}

#[test]
fn a_arquitetura_so_cita_tipos_que_existem() {
    let doc = std::fs::read_to_string(raiz().join("ARCHITECTURE.md"))
        .expect("não consegui ler o ARCHITECTURE.md na raiz");
    let citados = extrair_tipos(&doc);
    assert!(
        !citados.is_empty(),
        "não achei nenhum tipo entre crases no doc; o teste quebrou?"
    );

    let pasta_raiz = raiz();
    let donas: Vec<PathBuf> = ["apps", "crates", "xtask"]
        .iter()
        .map(|d| pasta_raiz.join(d))
        .filter(|p| p.is_dir())
        .collect();
    let pastas: Vec<&Path> = donas.iter().map(PathBuf::as_path).collect();
    assert!(
        !pastas.is_empty(),
        "não achei apps/, crates/ nem xtask/ na raiz"
    );

    let forados: Vec<&str> = FORA_DO_CODIGO.iter().map(|(n, _)| *n).collect();
    let faltando: Vec<String> = citados
        .iter()
        .filter(|n| !forados.contains(&n.as_str()))
        .filter(|n| !tipo_existe(&pastas, n))
        .cloned()
        .collect();

    assert!(
        faltando.is_empty(),
        "o ARCHITECTURE.md cita tipos que não existem no código: {}\ncorrija o ARCHITECTURE.md ou ponha o nome em FORA_DO_CODIGO com o motivo",
        faltando.join(", ")
    );
}

#[test]
fn a_lista_fora_do_codigo_nao_envelhece() {
    let doc = std::fs::read_to_string(raiz().join("ARCHITECTURE.md"))
        .expect("não consegui ler o ARCHITECTURE.md na raiz");
    for (nome, _) in FORA_DO_CODIGO {
        assert!(
            doc.contains(&format!("`{nome}`")),
            "`{nome}` está em FORA_DO_CODIGO mas não aparece mais no ARCHITECTURE.md; tire da lista"
        );
    }
}

// ---- Testes de unidade das funções puras ----

#[test]
fn extrai_tipos_e_ignora_blocos_de_codigo() {
    let texto = "use `IdentidadeAdmin` e `Perfil`.\n\
                 ```\nlet x = SoNoCodigo;\n```\n\
                 volta com `Governanca`, mas não `minuscula` nem `Com::Caminho`.";
    let achados = extrair_tipos(texto);
    let esperado: BTreeSet<String> = ["IdentidadeAdmin", "Perfil", "Governanca", "SoNoCodigo"]
        .into_iter()
        .map(String::from)
        .collect();
    // `SoNoCodigo` está dentro do bloco de código, então não pode sair.
    assert_eq!(
        achados,
        esperado.into_iter().filter(|n| n != "SoNoCodigo").collect()
    );
}

#[test]
fn descarta_o_que_nao_parece_tipo() {
    assert!(parece_tipo("IdentidadeAdmin"));
    assert!(parece_tipo("AguardandoAprovacao_2"));
    assert!(!parece_tipo("minuscula"));
    assert!(!parece_tipo("ZYLOS_LISTEN"));
    assert!(!parece_tipo(""));
    assert!(!parece_tipo("Com::Caminho"));
    assert!(!parece_tipo("Com Espaço"));
    assert!(!parece_tipo("com.ponto"));
    assert!(!parece_tipo("açúcar"));
}

#[test]
fn reconhece_definicoes_de_tipo() {
    assert!(linha_define_tipo(
        "pub struct IdentidadeAdmin {",
        "IdentidadeAdmin"
    ));
    assert!(linha_define_tipo("enum SemGovernanca {", "SemGovernanca"));
    assert!(linha_define_tipo("pub trait Executor: Send {", "Executor"));
    assert!(linha_define_tipo("type Hash = String;", "Hash"));
    assert!(linha_define_tipo("union Duas {", "Duas"));
    // Não vale quando o nome é só parte de outro identificador.
    assert!(!linha_define_tipo(
        "struct IdentidadeAdminOutra;",
        "IdentidadeAdmin"
    ));
    assert!(!linha_define_tipo(
        "// comentário sobre struct Perfil",
        "Perfil"
    ));
}

#[test]
fn reconhece_variantes_de_enum() {
    assert!(linha_e_variante(
        "    AguardandoAprovacao,",
        "AguardandoAprovacao"
    ));
    assert!(linha_e_variante(
        "    Aprovado { motivo: String },",
        "Aprovado"
    ));
    assert!(linha_e_variante("    Negado(String),", "Negado"));
    assert!(linha_e_variante("    Manual = 3,", "Manual"));
    assert!(linha_e_variante("    Sozinho", "Sozinho"));
    assert!(!linha_e_variante(
        "    let aguardando_aprovacao = 1;",
        "AguardandoAprovacao"
    ));
    assert!(!linha_e_variante(
        "AguardandoAprovacaoExtrema,",
        "AguardandoAprovacao"
    ));
}

#[test]
fn encontra_tipo_em_arquivo_de_verdade() {
    let d = tempfile::tempdir().unwrap();
    let pasta = d.path().join("crates");
    std::fs::create_dir_all(pasta.join("sub")).unwrap();
    std::fs::write(
        pasta.join("sub").join("a.rs"),
        "pub struct MeuTipoInventado;\n",
    )
    .unwrap();
    std::fs::write(pasta.join("ignorado.txt"), "pub struct NaoValeo;\n").unwrap();
    std::fs::create_dir_all(pasta.join("target")).unwrap();
    std::fs::write(pasta.join("target").join("t.rs"), "pub struct NoTarget;\n").unwrap();

    assert!(tipo_existe(&[pasta.as_path()], "MeuTipoInventado"));
    assert!(!tipo_existe(&[pasta.as_path()], "NaoValeo"));
    assert!(!tipo_existe(&[pasta.as_path()], "NoTarget"));
    assert!(!tipo_existe(&[pasta.as_path()], "QueNaoEstaEmLugarNenhum"));
}
