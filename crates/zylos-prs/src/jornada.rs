//! Jornada do PR (F48.6, ideia do CodeRabbit): o corpo do PR descreve os passos que provam
//! que a mudança funciona; o zylos repete cada passo numa sandbox (32.5) e guarda a prova.
//!
//! ```text
//! <!-- zylos:jornada -->
//! ### Jornada para conferir
//! - `./meu-app ola` → `Olá`
//! - `test -f saida.txt`
//! - `./meu-app --quebrar` ✗ → `erro:`
//! <!-- /zylos:jornada -->
//! ```
//!
//! Cada passo é uma linha de lista (`- ` ou `N. `) com o comando entre crases; `→` seguido de
//! um trecho entre crases é o texto que a saída precisa conter; `✗` (ou `(falha)`) antes da
//! seta diz que o comando deve sair com código diferente de 0. Este módulo só lê e confere:
//! quem roda os comandos é o `zylos prs jornada`.

pub const INICIO: &str = "<!-- zylos:jornada -->";
pub const FIM: &str = "<!-- /zylos:jornada -->";
pub const MAX_PASSOS: usize = 20;
const MAX_COMANDO: usize = 500;
/// Quanto da saída de cada passo entra na prova (os últimos bytes).
const MAX_SAIDA: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Passo {
    pub comando: String,
    pub espera_texto: Option<String>,
    pub espera_falha: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroJornada {
    #[error("o bloco da jornada abre mas não fecha (falta {FIM})")]
    SemFim,
    #[error("jornada sem passos")]
    SemPassos,
    #[error("jornada com {0} passos; o máximo é {MAX_PASSOS}")]
    Demais(usize),
    #[error("linha {0}: passo de lista sem comando entre crases")]
    SemComando(usize),
    #[error("linha {0}: comando com mais de {MAX_COMANDO} caracteres")]
    ComandoLongo(usize),
}

/// `None` quando o corpo não tem o bloco.
pub fn ler(corpo: &str) -> Option<Result<Vec<Passo>, ErroJornada>> {
    let mut dentro = false;
    let mut fechou = false;
    let mut passos = Vec::new();
    for (i, linha) in corpo.lines().enumerate() {
        if !dentro {
            dentro = linha.contains(INICIO);
            continue;
        }
        if linha.contains(FIM) {
            fechou = true;
            break;
        }
        if !e_passo(linha.trim_start()) {
            continue;
        }
        match passo(linha, i + 1) {
            Ok(p) => passos.push(p),
            Err(e) => return Some(Err(e)),
        }
    }
    if !dentro {
        return None;
    }
    // Sem o fim, listas do resto do corpo virariam comandos.
    if !fechou {
        return Some(Err(ErroJornada::SemFim));
    }
    Some(match passos.len() {
        0 => Err(ErroJornada::SemPassos),
        n if n > MAX_PASSOS => Err(ErroJornada::Demais(n)),
        _ => Ok(passos),
    })
}

/// Linha de passo: começa com `- ` ou com `N. `.
fn e_passo(linha: &str) -> bool {
    let resto = linha.trim_start_matches(|c: char| c.is_ascii_digit());
    linha.starts_with("- ") || (resto.len() < linha.len() && resto.starts_with(". "))
}

/// O primeiro trecho entre crases e o que vem depois dele.
fn entre_crases(linha: &str) -> Option<(&str, &str)> {
    let a = linha.find('`')? + 1;
    let b = a + linha[a..].find('`')?;
    Some((&linha[a..b], &linha[b + 1..]))
}

fn passo(linha: &str, numero: usize) -> Result<Passo, ErroJornada> {
    let (comando, resto) = entre_crases(linha).ok_or(ErroJornada::SemComando(numero))?;
    if comando.trim().is_empty() {
        return Err(ErroJornada::SemComando(numero));
    }
    if comando.chars().count() > MAX_COMANDO {
        return Err(ErroJornada::ComandoLongo(numero));
    }
    let seta = resto.find('→').or_else(|| resto.find("->"));
    let antes = seta.map_or(resto, |p| &resto[..p]);
    Ok(Passo {
        comando: comando.to_string(),
        espera_texto: seta
            .and_then(|p| entre_crases(&resto[p..]))
            .map(|(t, _)| t.to_string()),
        espera_falha: antes.contains('✗') || antes.contains("(falha)"),
    })
}

/// Resultado de rodar um passo (quem roda preenche).
#[derive(Debug, Clone)]
pub struct Rodado {
    pub codigo_saida: i64,
    pub saida: String,
    pub erros: String,
    pub morto: bool,
    /// A sandbox não chegou a rodar o comando; o motivo está em `erros`.
    pub nao_rodou: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Veredito {
    Passou,
    /// O motivo, em português simples.
    Falhou(String),
}

pub fn conferir(p: &Passo, r: &Rodado) -> Veredito {
    // Antes de tudo: um passo que devia falhar não passa porque a sandbox falhou.
    if r.nao_rodou {
        return Veredito::Falhou("a sandbox não rodou o comando".into());
    }
    if r.morto {
        return Veredito::Falhou("cortado por tempo ou memória".into());
    }
    if p.espera_falha && r.codigo_saida == 0 {
        return Veredito::Falhou("devia falhar, mas saiu com código 0".into());
    }
    if !p.espera_falha && r.codigo_saida != 0 {
        return Veredito::Falhou(format!("saiu com código {}", r.codigo_saida));
    }
    match &p.espera_texto {
        Some(t) if !r.saida.contains(t.as_str()) && !r.erros.contains(t.as_str()) => {
            Veredito::Falhou(format!("a saída não tem `{t}`"))
        }
        _ => Veredito::Passou,
    }
}

/// Roda os passos em ordem com `rodar` e para no primeiro que falha. `avisar` recebe cada
/// passo com o veredito (para mostrar o andamento).
pub async fn rodar_ate_falhar<F, Fut>(
    passos: &[Passo],
    mut rodar: F,
    mut avisar: impl FnMut(usize, &Veredito),
) -> Vec<Rodado>
where
    F: FnMut(&Passo) -> Fut,
    Fut: std::future::Future<Output = Rodado>,
{
    let mut rodados = Vec::new();
    for (i, p) in passos.iter().enumerate() {
        let r = rodar(p).await;
        let v = conferir(p, &r);
        rodados.push(r);
        avisar(i, &v);
        if v != Veredito::Passou {
            break;
        }
    }
    rodados
}

/// `true` quando todos os passos rodaram e passaram.
pub fn passou(passos: &[Passo], rodados: &[Rodado]) -> bool {
    passos.len() == rodados.len()
        && passos
            .iter()
            .zip(rodados)
            .all(|(p, r)| conferir(p, r) == Veredito::Passou)
}

/// Prova em Markdown, para anexar ao PR. O rodador para no primeiro passo que falha; os
/// seguintes aparecem como "não rodado".
pub fn prova(numero_pr: u64, sha: &str, passos: &[Passo], rodados: &[Rodado]) -> String {
    let curto: String = sha.chars().take(12).collect();
    let mut t = format!("### Prova da jornada\n\nPR #{numero_pr}, commit `{curto}`\n\n");
    let mut passaram = 0;
    let mut quebrou = false;
    for (i, p) in passos.iter().enumerate() {
        let n = i + 1;
        let r = match rodados.get(i) {
            Some(r) if !quebrou => r,
            _ => {
                t.push_str(&format!("{n}. `{}` — não rodado\n\n", p.comando));
                continue;
            }
        };
        match conferir(p, r) {
            Veredito::Passou => {
                passaram += 1;
                t.push_str(&format!(
                    "{n}. `{}` ✅ (código {})\n",
                    p.comando, r.codigo_saida
                ));
            }
            Veredito::Falhou(motivo) => {
                quebrou = true;
                t.push_str(&format!(
                    "{n}. `{}` ❌ {motivo} (código {})\n",
                    p.comando, r.codigo_saida
                ));
            }
        }
        let tudo = format!("{}{}", r.saida, r.erros);
        t.push_str(&format!("```text\n{}\n```\n\n", cauda(&tudo)));
    }
    let total = passos.len();
    if passaram == total {
        t.push_str(&format!("Resultado: passou ({total} de {total})\n"));
    } else {
        t.push_str(&format!(
            "Resultado: falhou ({passaram} de {total} passaram)\n"
        ));
    }
    t
}

/// Os últimos [`MAX_SAIDA`] bytes, cortados em fronteira de caractere.
fn cauda(s: &str) -> &str {
    let mut inicio = s.len().saturating_sub(MAX_SAIDA);
    while !s.is_char_boundary(inicio) {
        inicio += 1;
    }
    &s[inicio..]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passo(c: &str, tx: Option<&str>, falha: bool) -> Passo {
        Passo {
            comando: c.into(),
            espera_texto: tx.map(String::from),
            espera_falha: falha,
        }
    }

    fn rodado(codigo: i64, saida: &str, erros: &str, morto: bool) -> Rodado {
        Rodado {
            codigo_saida: codigo,
            saida: saida.into(),
            erros: erros.into(),
            morto,
            nao_rodou: false,
        }
    }

    #[test]
    fn le_os_tres_tipos_de_passo() {
        let corpo =
            format!("{INICIO}\n### t\n- `a` → `x`\n1. `b`\n- `c` ✗ -> `y`\n{FIM}\n- `fora`");
        let ps = ler(&corpo).unwrap().unwrap();
        assert_eq!(ps.len(), 3);
        assert_eq!(ps[0], passo("a", Some("x"), false));
        assert_eq!(ps[1], passo("b", None, false));
        assert_eq!(ps[2], passo("c", Some("y"), true));
    }

    #[test]
    fn corpo_sem_bloco_e_none() {
        assert_eq!(ler("- `a`"), None);
    }

    #[test]
    fn erros_de_formato() {
        let sem = format!("{INICIO}\n### t\n- cargo run\n{FIM}");
        assert_eq!(ler(&sem), Some(Err(ErroJornada::SemComando(3))));
        let aberto = format!("{INICIO}\n- `a`\n\n## Prova\n- `b`");
        assert_eq!(ler(&aberto), Some(Err(ErroJornada::SemFim)));
        let vazio = format!("{INICIO}\ntexto\n{FIM}");
        assert_eq!(ler(&vazio), Some(Err(ErroJornada::SemPassos)));
        let lista: Vec<String> = (1..=21).map(|i| format!("- `c{i}`")).collect();
        let muitos = format!("{INICIO}\n{}\n{FIM}", lista.join("\n"));
        assert_eq!(ler(&muitos), Some(Err(ErroJornada::Demais(21))));
        let longo = format!("{INICIO}\n- `{}`\n{FIM}", "a".repeat(501));
        assert_eq!(ler(&longo), Some(Err(ErroJornada::ComandoLongo(2))));
    }

    #[test]
    fn conferir_cada_caso() {
        let p = passo("a", Some("x"), false);
        assert_eq!(
            conferir(&p, &rodado(0, "tem x", "", false)),
            Veredito::Passou
        );
        assert_eq!(
            conferir(&p, &rodado(0, "", "x no stderr", false)),
            Veredito::Passou
        );
        assert!(matches!(
            conferir(&p, &rodado(1, "x", "", false)),
            Veredito::Falhou(_)
        ));
        assert!(matches!(
            conferir(&p, &rodado(0, "nada", "", false)),
            Veredito::Falhou(_)
        ));
        assert!(matches!(
            conferir(&p, &rodado(0, "x", "", true)),
            Veredito::Falhou(_)
        ));
        let f = passo("a", None, true);
        assert_eq!(conferir(&f, &rodado(2, "", "", false)), Veredito::Passou);
        let sem_sandbox = Rodado {
            nao_rodou: true,
            ..rodado(-1, "", "sem sandbox", false)
        };
        assert!(matches!(conferir(&f, &sem_sandbox), Veredito::Falhou(_)));
        assert!(matches!(
            conferir(&f, &rodado(0, "", "", false)),
            Veredito::Falhou(_)
        ));
    }

    #[test]
    fn prova_de_pr_bom() {
        let ps = vec![passo("a", Some("x"), false), passo("b", None, false)];
        let rs = vec![rodado(0, "x", "", false), rodado(0, "ok", "", false)];
        let t = prova(7, "abcdef1234567890", &ps, &rs);
        assert!(t.contains("PR #7, commit `abcdef123456`"));
        assert_eq!(t.matches('✅').count(), 2);
        assert!(t.contains("Resultado: passou (2 de 2)"));
        assert!(passou(&ps, &rs));
    }

    #[test]
    fn prova_de_pr_quebrado() {
        let ps = vec![
            passo("a", None, false),
            passo("b", Some("x"), false),
            passo("c", None, false),
        ];
        let rs = vec![rodado(0, "", "", false), rodado(1, "", "boom", false)];
        let t = prova(9, "0123456789abcdef", &ps, &rs);
        assert!(t.contains("2. `b` ❌ saiu com código 1"));
        assert!(t.contains("boom"));
        assert!(t.contains("3. `c` — não rodado"));
        assert!(t.contains("Resultado: falhou (1 de 3 passaram)"));
        assert!(!passou(&ps, &rs));
    }

    /// Aceite da 48.6: a mesma jornada passa no PR bom e falha no quebrado, com prova.
    #[tokio::test]
    async fn jornada_passa_no_pr_bom_e_falha_no_quebrado() {
        let corpo = format!(
            "{INICIO}\n- `exemplo ola` → `Olá`\n- `exemplo --quebrar` ✗ → `erro:`\n- `test -f saida.txt`\n{FIM}"
        );
        let passos = ler(&corpo).unwrap().unwrap();
        // O "app" do PR: no bom, `ola` cumprimenta; no quebrado, sai com 1.
        let app = |quebrado: bool| {
            move |p: &Passo| {
                let r = match (p.comando.as_str(), quebrado) {
                    ("exemplo ola", false) => rodado(0, "Olá, mundo", "", false),
                    ("exemplo ola", true) => rodado(1, "", "panicked", false),
                    ("exemplo --quebrar", _) => rodado(2, "", "erro: pedido", false),
                    _ => rodado(0, "", "", false),
                };
                std::future::ready(r)
            }
        };
        let bom = rodar_ate_falhar(&passos, app(false), |_, _| {}).await;
        assert!(passou(&passos, &bom));
        assert!(prova(1, "a", &passos, &bom).contains("Resultado: passou (3 de 3)"));
        let mut vistos = 0;
        let ruim = rodar_ate_falhar(&passos, app(true), |_, _| vistos += 1).await;
        assert_eq!((ruim.len(), vistos), (1, 1));
        assert!(!passou(&passos, &ruim));
        let t = prova(2, "b", &passos, &ruim);
        assert!(t.contains("panicked") && t.contains("Resultado: falhou (0 de 3 passaram)"));
    }

    #[test]
    fn saida_longa_e_cortada_sem_quebrar_caractere() {
        let longa = "ç".repeat(3000);
        assert_eq!(cauda(&longa), "ç".repeat(1000));
        let t = prova(
            1,
            "sha",
            &[passo("a", None, false)],
            &[rodado(0, &longa, "", false)],
        );
        assert!(t.len() < 2300);
    }
}
