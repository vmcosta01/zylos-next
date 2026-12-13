//! `cargo xtask travas [--corpo ARQ]`: bug em duas fases (F58.10).
//!
//! - Fase 0 (mitigação): uma trava temporária que fecha a falha, marcada no código com o
//!   comentário `zylos:trava #N motivo` (N = issue), e um teste marcado `zylos:trava-teste #N`
//!   que prova que a trava segura. O PR diz "Mitiga #N".
//! - Fase 1 (raiz): a correção de verdade tira a trava e inverte o teste, que passa a provar o
//!   comportamento certo e é remarcado `zylos:raiz-teste #N`. O PR diz "Corrige #N" (ou "Fecha",
//!   "Resolve", "Fixes", "Closes", "Resolves").
//!
//! Sem `--corpo`, confere só a árvore (toda marca com issue, toda trava com teste). Com o corpo
//! do PR, confere também o que ele diz mitigar ou corrigir.

use anyhow::{bail, Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Trava,
    TravaTeste,
    RaizTeste,
}

impl Tipo {
    fn nome(self) -> &'static str {
        match self {
            Tipo::Trava => "zylos:trava",
            Tipo::TravaTeste => "zylos:trava-teste",
            Tipo::RaizTeste => "zylos:raiz-teste",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Marca {
    pub tipo: Tipo,
    pub issue: Option<u64>,
    pub arquivo: String,
    pub linha: usize,
}

/// Lê `#123` no começo de `resto` (depois de espaços).
fn numero(resto: &str) -> Option<u64> {
    let d = resto.trim_start().strip_prefix('#')?;
    let fim = d.find(|c: char| !c.is_ascii_digit()).unwrap_or(d.len());
    d[..fim].parse().ok()
}

/// Acha as marcas num arquivo. A marca termina em espaço, fim de linha ou `#`:
/// `zylos:travado` não é marca e `zylos:trava-teste` não é lida como `zylos:trava`.
pub fn marcas(arquivo: &str, texto: &str) -> Vec<Marca> {
    // Mais longas primeiro, para `trava-teste` não cair em `trava`.
    const TIPOS: [Tipo; 3] = [Tipo::TravaTeste, Tipo::RaizTeste, Tipo::Trava];
    let mut v = Vec::new();
    for (i, linha) in texto.lines().enumerate() {
        let mut pos = 0;
        while let Some(achou) = linha[pos..].find("zylos:") {
            let ini = pos + achou;
            pos = ini + "zylos:".len();
            let resto = &linha[ini..];
            for tipo in TIPOS {
                let Some(depois) = resto.strip_prefix(tipo.nome()) else {
                    continue;
                };
                let termina = depois
                    .chars()
                    .next()
                    .is_none_or(|c| c.is_whitespace() || c == '#');
                if termina {
                    v.push(Marca {
                        tipo,
                        issue: numero(depois),
                        arquivo: arquivo.to_string(),
                        linha: i + 1,
                    });
                }
                break;
            }
        }
    }
    v
}

/// Números citados no corpo do PR por verbo: (mitiga, corrige), sem repetição e ordenados.
/// Depois do verbo, contam os `#N` seguidos, separados só por vírgula, "e" ou "and".
pub fn citacoes(corpo: &str) -> (Vec<u64>, Vec<u64>) {
    const MITIGA: &[&str] = &["mitiga"];
    const CORRIGE: &[&str] = &["corrige", "fecha", "resolve", "resolves", "fixes", "closes"];
    let mut mitiga = std::collections::BTreeSet::new();
    let mut corrige = std::collections::BTreeSet::new();
    for linha in corpo.to_lowercase().lines() {
        for frase in linha.split(['.', ';', '!', '?']) {
            let mut alvo: Option<&mut std::collections::BTreeSet<u64>> = None;
            for palavra in frase.split_whitespace() {
                let limpa = palavra.trim_matches(|c: char| !c.is_alphanumeric() && c != '#');
                if MITIGA.contains(&limpa) {
                    alvo = Some(&mut mitiga);
                } else if CORRIGE.contains(&limpa) {
                    alvo = Some(&mut corrige);
                } else if let Some(n) = numero(limpa) {
                    if let Some(a) = alvo.as_deref_mut() {
                        a.insert(n);
                    }
                } else if ![
                    "e", "and", "&", "issue", "issues", "o", "a", "os", "as", "the", "",
                ]
                .contains(&limpa)
                {
                    // Outra palavra encerra a lista: "corrige #1 e menciona #9" só corrige #1.
                    alvo = None;
                }
            }
        }
    }
    (mitiga.into_iter().collect(), corrige.into_iter().collect())
}

/// Confere as regras do bug em duas fases sobre as marcas da árvore inteira.
pub fn conferir(todas: &[Marca], mitiga: &[u64], corrige: &[u64]) -> Vec<String> {
    let mut p = Vec::new();
    let com = |t: Tipo, n: u64| -> Vec<&Marca> {
        todas
            .iter()
            .filter(|m| m.tipo == t && m.issue == Some(n))
            .collect()
    };
    for m in todas.iter().filter(|m| m.issue.is_none()) {
        p.push(format!(
            "{}:{}: marca {} sem número de issue",
            m.arquivo,
            m.linha,
            m.tipo.nome()
        ));
    }
    let mut travas: Vec<u64> = todas
        .iter()
        .filter(|m| m.tipo == Tipo::Trava)
        .filter_map(|m| m.issue)
        .collect();
    travas.sort_unstable();
    travas.dedup();
    for n in travas {
        if com(Tipo::TravaTeste, n).is_empty() {
            p.push(format!(
                "trava #{n} sem teste marcado zylos:trava-teste #{n}"
            ));
        }
    }
    for &n in corrige {
        if mitiga.contains(&n) {
            p.push(format!("o PR diz Mitiga e Corrige #{n} ao mesmo tempo"));
            continue;
        }
        for m in com(Tipo::Trava, n) {
            p.push(format!(
                "Corrige #{n} mas a trava continua em {}:{}",
                m.arquivo, m.linha
            ));
        }
        for m in com(Tipo::TravaTeste, n) {
            p.push(format!(
                "Corrige #{n} mas o teste da trava não foi invertido ({}:{}); remarque como zylos:raiz-teste #{n}",
                m.arquivo, m.linha
            ));
        }
        if com(Tipo::RaizTeste, n).is_empty() {
            p.push(format!("Corrige #{n} sem teste zylos:raiz-teste #{n}"));
        }
    }
    for &n in mitiga.iter().filter(|n| !corrige.contains(n)) {
        // Trava sem teste já sai pela regra 2; aqui só o que falta de todo.
        if com(Tipo::Trava, n).is_empty() {
            p.push(format!("Mitiga #{n} sem trava marcada zylos:trava #{n}"));
            if com(Tipo::TravaTeste, n).is_empty() {
                p.push(format!(
                    "Mitiga #{n} sem teste marcado zylos:trava-teste #{n}"
                ));
            }
        }
    }
    p
}

const TETO_ARQUIVO: u64 = 2 * 1024 * 1024;
const ESTE_ARQUIVO: &str = "xtask/src/travas.rs";

pub fn rodar(mut args: Vec<String>) -> Result<()> {
    let corpo = crate::opcao(&mut args, "--corpo")?;
    if let Some(a) = args.first() {
        bail!("argumento desconhecido: {a}");
    }
    let raiz = crate::raiz();
    let saida = std::process::Command::new("git")
        .args(["ls-files", "-z"])
        .current_dir(&raiz)
        .output()
        .context("rodar git ls-files")?;
    if !saida.status.success() {
        bail!(
            "git ls-files falhou:\n{}",
            String::from_utf8_lossy(&saida.stderr)
        );
    }
    let mut todas = Vec::new();
    for nome in saida.stdout.split(|b| *b == 0).filter(|c| !c.is_empty()) {
        let nome = String::from_utf8_lossy(nome).into_owned();
        if nome == ESTE_ARQUIVO {
            continue;
        }
        let caminho = raiz.join(&nome);
        match std::fs::metadata(&caminho) {
            Ok(m) if m.is_file() && m.len() <= TETO_ARQUIVO => {}
            _ => continue,
        }
        let Ok(bytes) = std::fs::read(&caminho) else {
            continue;
        };
        if let Ok(texto) = std::str::from_utf8(&bytes) {
            todas.extend(marcas(&nome, texto));
        }
    }
    let (mitiga, corrige) = match &corpo {
        Some(c) => citacoes(&std::fs::read_to_string(c).with_context(|| format!("ler {c}"))?),
        None => (Vec::new(), Vec::new()),
    };
    let problemas = conferir(&todas, &mitiga, &corrige);
    if problemas.is_empty() {
        println!("travas: ok ({} marca(s))", todas.len());
        return Ok(());
    }
    for p in &problemas {
        eprintln!("- {p}");
    }
    bail!("{} problema(s) nas travas (F58.10)", problemas.len())
}

#[cfg(test)]
mod testes {
    use super::*;

    const TRAVA: &str = concat!("zylos:", "trava");
    const TESTE: &str = concat!("zylos:", "trava-teste");
    const RAIZ: &str = concat!("zylos:", "raiz-teste");

    fn m(t: &str) -> Vec<Marca> {
        marcas("a.rs", t)
    }

    #[test]
    fn le_marcas_com_e_sem_numero_na_linha_certa() {
        let t = format!("fn a() {{}}\n// {TRAVA} #12 fecha o vazamento\n// {TRAVA} sem numero\n");
        let v = m(&t);
        assert_eq!(v.len(), 2);
        assert_eq!(
            (v[0].tipo, v[0].issue, v[0].linha),
            (Tipo::Trava, Some(12), 2)
        );
        assert_eq!((v[1].issue, v[1].linha), (None, 3));
    }

    #[test]
    fn trava_teste_nao_vira_trava_e_palavra_maior_nao_e_marca() {
        let v = m(&format!(
            "// {TESTE} #3\n// {RAIZ} #4\n// {TRAVA}do #5\n// {TRAVA}#6"
        ));
        let tipos: Vec<_> = v.iter().map(|x| (x.tipo, x.issue)).collect();
        assert_eq!(
            tipos,
            vec![
                (Tipo::TravaTeste, Some(3)),
                (Tipo::RaizTeste, Some(4)),
                (Tipo::Trava, Some(6))
            ]
        );
    }

    #[test]
    fn citacoes_por_verbo() {
        let (mi, co) = citacoes(
            "Mitiga #1 e #2. Corrige #7; fixes #8\nCloses #8 e menciona #99 depois do ponto. Fecha #10",
        );
        assert_eq!(mi, vec![1, 2]);
        assert_eq!(co, vec![7, 8, 10]);
        let (mi, co) = citacoes("Corrige o #5 e a issue #6");
        assert!(mi.is_empty());
        assert_eq!(co, vec![5, 6]);
        let (mi, co) = citacoes("só cita #5 sem verbo");
        assert!(mi.is_empty() && co.is_empty());
    }

    fn marca(tipo: Tipo, n: Option<u64>) -> Marca {
        Marca {
            tipo,
            issue: n,
            arquivo: "x.rs".into(),
            linha: 1,
        }
    }

    #[test]
    fn regra_1_marca_sem_issue() {
        let p = conferir(&[marca(Tipo::RaizTeste, None)], &[], &[]);
        assert!(p[0].contains("sem número de issue"), "{p:?}");
        assert!(conferir(&[marca(Tipo::RaizTeste, Some(1))], &[], &[]).is_empty());
    }

    #[test]
    fn regra_2_trava_precisa_de_teste() {
        let p = conferir(&[marca(Tipo::Trava, Some(4))], &[], &[]);
        assert_eq!(p, vec!["trava #4 sem teste marcado zylos:trava-teste #4"]);
        let ok = [
            marca(Tipo::Trava, Some(4)),
            marca(Tipo::TravaTeste, Some(4)),
        ];
        assert!(conferir(&ok, &[], &[]).is_empty());
    }

    #[test]
    fn regra_5_mitiga_e_corrige_juntos() {
        let p = conferir(&[], &[3], &[3]);
        assert_eq!(p, vec!["o PR diz Mitiga e Corrige #3 ao mesmo tempo"]);
    }

    #[test]
    fn fluxo_das_duas_fases() {
        let fase0 = [
            marca(Tipo::Trava, Some(9)),
            marca(Tipo::TravaTeste, Some(9)),
        ];
        assert!(conferir(&fase0, &[9], &[]).is_empty());
        // Mitiga sem trava nem teste.
        let p = conferir(&[], &[9], &[]);
        assert_eq!(p.len(), 2, "{p:?}");
        // Fase 1 errada: diz Corrige mas deixou a trava e o teste velho.
        let p = conferir(&fase0, &[], &[9]);
        assert!(p.iter().any(|x| x.contains("a trava continua")), "{p:?}");
        assert!(p.iter().any(|x| x.contains("não foi invertido")), "{p:?}");
        assert!(
            p.iter().any(|x| x.contains("sem teste zylos:raiz-teste")),
            "{p:?}"
        );
        // Fase 1 certa.
        assert!(conferir(&[marca(Tipo::RaizTeste, Some(9))], &[], &[9]).is_empty());
    }
}
