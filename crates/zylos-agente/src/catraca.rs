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

/// Quem conta uma linha, pela extensão de `caminho`.
fn contador(caminho: &str) -> Option<fn(&str, &mut Contagem)> {
    match ext(caminho).as_str() {
        "rs" => Some(conta_rs),
        "py" => Some(conta_py),
        "js" | "ts" | "jsx" | "tsx" => Some(conta_js),
        _ => None,
    }
}

/// Conta testes, asserções e asserções constantes de `texto`, pela extensão de `caminho`.
/// Extensões desconhecidas devolvem tudo zero.
pub fn contar(caminho: &str, texto: &str) -> Contagem {
    let mut c = Contagem::default();
    let Some(f) = contador(caminho) else {
        return c;
    };
    for linha in texto.lines() {
        f(linha, &mut c);
    }
    c
}

/// Cada teste de `texto` com quantas asserções tem até o teste seguinte.
fn testes_de(caminho: &str, texto: &str) -> Vec<(String, usize)> {
    let mut v: Vec<(String, usize)> = Vec::new();
    let Some(f) = contador(caminho) else {
        return v;
    };
    for linha in texto.lines() {
        let mut c = Contagem::default();
        f(linha, &mut c);
        if c.testes > 0 {
            v.push((String::new(), 0));
        }
        let Some((nome, assercoes)) = v.last_mut() else {
            continue;
        };
        *assercoes += c.assercoes;
        if nome.is_empty() {
            // Em Rust o nome vem depois do atributo; nas outras, na própria linha do teste.
            if let Some((_, resto)) = linha.split_once("fn ") {
                *nome = resto.split('(').next().unwrap_or(resto).trim().to_string();
            } else if ext(caminho) != "rs" {
                *nome = linha.trim().to_string();
            }
        }
    }
    v
}

/// Tira de `antes` os testes que sumiram com o aval do verificador de poda, até `saldo`. Se
/// sumiram mais testes do que ele aprovou, nada é descontado.
fn descontar_podados(caminho: &str, antes: &str, depois: &str, saldo: &mut usize) -> Contagem {
    let mut c = contar(caminho, antes);
    let a_menos = c.testes.saturating_sub(contar(caminho, depois).testes);
    if a_menos == 0 || a_menos > *saldo {
        return c;
    }
    *saldo -= a_menos;
    let ficaram = testes_de(caminho, depois);
    let mut sumidos: Vec<usize> = testes_de(caminho, antes)
        .into_iter()
        .filter(|(nome, _)| !ficaram.iter().any(|(f, _)| f == nome))
        .map(|(_, assercoes)| assercoes)
        .collect();
    // Sumiram mais nomes do que testes: os outros foram reescritos com outro nome.
    sumidos.sort_unstable_by(|a, b| b.cmp(a));
    c.testes -= a_menos;
    c.assercoes = c
        .assercoes
        .saturating_sub(sumidos.iter().take(a_menos).sum());
    c
}

/// Quantos testes o verificador de poda mandou tirar nesta resposta (linhas `PODAR`).
pub fn aprovados_para_podar(resposta: &str) -> usize {
    resposta
        .lines()
        .filter(|l| {
            l.trim_start_matches(|c: char| !c.is_alphabetic())
                .split(|c: char| !c.is_alphabetic())
                .next()
                == Some("PODAR")
        })
        .count()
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
/// `podados` é quantos testes o verificador de poda aprovou tirar. Devolve um motivo por arquivo
/// que piorou.
pub fn conferir_editados(
    raiz: &std::path::Path,
    editados: &std::collections::BTreeSet<String>,
    podados: usize,
) -> Vec<String> {
    let mut saldo = podados;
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
        let base = descontar_podados(rel, &antes, &depois, &mut saldo);
        if let Some(m) = piorou(rel, base, contar(rel, &depois)) {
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
    fn poda_aprovada_nao_piora_e_sem_aval_continua_piorando() {
        let antes = "#[test]\nfn vazio() {}\n\n#[test]\nfn copia() { assert!(a); assert!(b); }\n\n#[test]\nfn fica() { assert_eq!(x, y); }\n";
        let depois = "#[test]\nfn fica() { assert_eq!(x, y); }\n";
        let confere = |depois: &str, mut saldo: usize| {
            let base = descontar_podados("a.rs", antes, depois, &mut saldo);
            piorou("a.rs", base, contar("a.rs", depois))
        };
        assert_eq!(confere(depois, 2), None);
        // Um aval só não cobre dois testes; sem aval, nada muda.
        assert!(confere(depois, 1).unwrap().contains("2 teste(s) a menos"));
        assert!(confere(depois, 0).is_some());
        // O aval é para tirar o teste, não para enfraquecer o que ficou.
        let fraco = "#[test]\nfn fica() {}\n";
        assert_eq!(confere(fraco, 2).unwrap(), "a.rs: 1 asserção(ões) a menos");
    }

    #[test]
    fn conta_so_o_veredito_podar() {
        assert_eq!(
            aprovados_para_podar("**PODAR**\nO teste confere o tipo."),
            1
        );
        assert_eq!(
            aprovados_para_podar("1. PODAR: vazio\n2. MANTER\n3. PODAR"),
            2
        );
        assert_eq!(aprovados_para_podar("MANTER\nNão é caso de PODAR."), 0);
    }

    #[test]
    fn md_da_zero() {
        let texto = "# Título\n#[test]\nfn t() { assert!(true) }\ndef test_x():\n assert True\nit('x'); expect(1).toBe(1)\n";
        assert_eq!(contar("notas.md", texto), Contagem::default());
    }
}
