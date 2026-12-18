//! Catraca de asserções (CÓRTEX C1): impede fechar uma tarefa enfraquecendo a suíte de testes.
//! `contar` mede o arquivo; `piorou` compara a medição antiga com a nova.

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
/// Métricas de teste de um arquivo.
pub struct Contagem {
    pub testes: usize,
    pub assercoes: usize,
    pub constantes: usize,
}

/// Extensão minúscula do arquivo: parte depois do último ponto.
fn ext(caminho: &str) -> String {
    caminho
        .rsplit('.')
        .next()
        .unwrap_or("")
        .to_ascii_lowercase()
}

/// Conta ocorrências de `alvo` em `linha`.
fn ocorrencias(linha: &str, alvo: &str) -> usize {
    let mut total = 0;
    let mut resto = linha;
    while let Some(p) = resto.find(alvo) {
        total += 1;
        resto = &resto[p + alvo.len()..];
    }
    total
}

/// Conta `nome!(` em `linha`, ignorando macros compostas (`debug_assert!(` não conta),
/// reconhecidas quando o caractere anterior faz parte de um identificador.
fn macros(linha: &str, nomes: &[&str]) -> usize {
    let mut total = 0;
    for nome in nomes {
        let chave = format!("{nome}!(");
        let mut resto = linha;
        while let Some(p) = resto.find(&chave) {
            let antes = &resto[..p];
            let livre = match antes.chars().next_back() {
                None => true,
                Some(c) => !(c.is_alphanumeric() || c == '_' || c == '$'),
            };
            if livre {
                total += 1;
            }
            resto = &resto[p + 1..];
        }
    }
    total
}

fn conta_rs(linha: &str, c: &mut Contagem) {
    let t = linha.trim_start();
    if t.starts_with("//") {
        return;
    }
    if t.starts_with("#[test]") || t.starts_with("#[tokio::test") {
        c.testes += 1;
    }
    // `.unwrap_err()` não entra: não contém nenhuma das macros abaixo.
    c.assercoes += macros(linha, &["assert", "assert_eq", "assert_ne"]);
    c.constantes += ocorrencias(linha, "assert!(true)") + ocorrencias(linha, "assert_eq!(1, 1)");
}

fn conta_py(linha: &str, c: &mut Contagem) {
    let t = linha.trim_start();
    if t.starts_with("//") || t.starts_with('#') {
        return;
    }
    if t.starts_with("def test_") || t.starts_with("async def test_") {
        c.testes += 1;
    }
    if t.starts_with("assert ") || linha.contains("self.assert") {
        c.assercoes += 1;
    }
    c.constantes += ocorrencias(linha, "assert True");
}

fn conta_js(linha: &str, c: &mut Contagem) {
    let t = linha.trim_start();
    if t.starts_with("//") {
        return;
    }
    if t.starts_with("it(") || t.starts_with("test(") {
        c.testes += 1;
    }
    c.assercoes += ocorrencias(linha, "expect(");
    c.constantes += ocorrencias(linha, "expect(true).toBe(true)");
}

/// Conta testes, asserções e asserções constantes de `texto`, pela extensão de `caminho`.
/// Extensões desconhecidas devolvem tudo zero.
pub fn contar(caminho: &str, texto: &str) -> Contagem {
    let mut c = Contagem::default();
    let ext = ext(caminho);
    let um = |linha: &str, c: &mut Contagem| conta_rs(linha, c);
    let f: &dyn Fn(&str, &mut Contagem) = match ext.as_str() {
        "rs" => &um,
        "py" => &conta_py,
        "js" | "ts" | "jsx" | "tsx" => &conta_js,
        _ => return c,
    };
    for linha in texto.lines() {
        f(linha, &mut c);
    }
    c
}

/// Começo da nota que a catraca devolve ao modelo.
pub const NOTA_CATRACA: &str = "[catraca de asserções]";

/// Devolve o motivo de `depois` ser pior que `antes`, ou `None` se não piorou.
pub fn piorou(caminho: &str, antes: Contagem, depois: Contagem) -> Option<String> {
    let mut motivos: Vec<String> = Vec::new();
    if depois.testes < antes.testes {
        motivos.push(format!(
            "{}: {} teste(s) a menos",
            caminho,
            antes.testes - depois.testes
        ));
    }
    if depois.assercoes < antes.assercoes {
        motivos.push(format!(
            "{}: {} asserção(ões) a menos",
            caminho,
            antes.assercoes - depois.assercoes
        ));
    }
    if depois.constantes > antes.constantes {
        motivos.push(format!(
            "{}: asserção constante nova (assert!(true) ou parecida)",
            caminho
        ));
    }
    if motivos.is_empty() {
        None
    } else {
        Some(motivos.join("; "))
    }
}

/// Confere os arquivos que a execução gravou contra a versão do último commit (`git show
/// HEAD:./<arquivo>` na pasta da execução). Arquivo novo, fora do git ou sem testes não conta.
/// Devolve um motivo por arquivo que piorou.
pub fn conferir_editados(
    raiz: &std::path::Path,
    editados: &std::collections::BTreeSet<String>,
) -> Vec<String> {
    let mut motivos = Vec::new();
    for rel in editados {
        if !matches!(ext(rel).as_str(), "rs" | "py" | "js" | "ts" | "jsx" | "tsx") {
            continue;
        }
        let Ok(abs) = zylos_ferramentas::arquivos::resolver(raiz, rel) else {
            continue;
        };
        // Arquivo apagado conta como zero testes; erro de leitura não vira piora falsa.
        let depois = match std::fs::read(&abs) {
            Ok(b) => String::from_utf8_lossy(&b).into_owned(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => String::new(),
            Err(_) => continue,
        };
        let Some(antes) = versao_do_commit(raiz, rel) else {
            continue;
        };
        if let Some(m) = piorou(rel, contar(rel, &antes), contar(rel, &depois)) {
            motivos.push(m);
        }
    }
    motivos
}

fn versao_do_commit(raiz: &std::path::Path, rel: &str) -> Option<String> {
    let saida = std::process::Command::new("git")
        .arg("show")
        .arg(format!("HEAD:./{rel}"))
        .current_dir(raiz)
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    if !saida.status.success() {
        return None;
    }
    String::from_utf8(saida.stdout).ok()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn rs_remover_assercao_piora() {
        let antes = contar(
            "src/a.rs",
            "#[test]\nfn t() { assert_eq!(1, 2); assert!(x > 0); }\n",
        );
        let depois = contar("src/a.rs", "#[test]\nfn t() { assert_eq!(1, 2); }\n");
        assert_eq!(antes.assercoes, 2);
        assert_eq!(depois.assercoes, 1);
        assert_eq!(
            piorou("src/a.rs", antes, depois).unwrap(),
            "src/a.rs: 1 asserção(ões) a menos"
        );
    }

    #[test]
    fn rs_assercao_constante_piora() {
        let antes = contar("src/b.rs", "#[test]\nfn t() { assert_eq!(x, y); }\n");
        let depois = contar("src/b.rs", "#[test]\nfn t() { assert!(true) }\n");
        assert_eq!(antes.assercoes, depois.assercoes);
        assert_eq!(antes.constantes, 0);
        assert_eq!(depois.constantes, 1);
        let motivo = piorou("src/b.rs", antes, depois).unwrap();
        assert!(motivo.contains("asserção constante nova"), "{motivo}");
    }

    #[test]
    fn rs_apagar_teste_piora() {
        let antes = contar(
            "src/c.rs",
            "#[test]\nfn a() {}\n\n#[tokio::test]\nasync fn b() {}\n",
        );
        let depois = contar("src/c.rs", "#[test]\nfn a() {}\n");
        assert_eq!(antes.testes, 2);
        assert_eq!(depois.testes, 1);
        assert_eq!(
            piorou("src/c.rs", antes, depois).unwrap(),
            "src/c.rs: 1 teste(s) a menos"
        );
    }

    #[test]
    fn py_adicionar_assercao_nao_piora() {
        let antes = contar("tests/t.py", "def test_a():\n x = 1\n");
        let depois = contar(
            "tests/t.py",
            "# comentario\nasync def test_a():\n x = 1\n  assert x == 1\n",
        );
        assert!(piorou("tests/t.py", antes, depois).is_none());
    }

    #[test]
    fn md_da_zero() {
        let texto = "# Título\n#[test]\nfn t() { assert!(true) }\ndef test_x():\n assert True\nit('x'); expect(1).toBe(1)\n";
        assert_eq!(contar("notas.md", texto), Contagem::default());
    }
}
