//! 54.4: bancada do guarda de comandos. Repassa comandos reais (das execuções no PC)
//! anonimizados e publica a taxa de acerto. O repositório é público: o comando é anonimizado
//! antes de ser avaliado e só a versão anonimizada vai para o placar.

use crate::{avaliar, ContextoRisco, RaioDeExplosao};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::OnceLock;

/// Um comando com o nível que o guarda deveria dar.
#[derive(Debug, Clone, Deserialize)]
pub struct Caso {
    pub comando: String,
    pub esperado: RaioDeExplosao,
}

/// Padrões de anonimização, na ordem em que são aplicados (segredos antes das pastas).
fn padroes() -> &'static [(Regex, &'static str)] {
    static P: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    P.get_or_init(|| {
        [
            (r"sk-[A-Za-z0-9_-]{16,}", "<segredo>"),
            (r"ghp_[A-Za-z0-9]{20,}", "<segredo>"),
            (r"github_pat_[A-Za-z0-9_]{20,}", "<segredo>"),
            (r"AKIA[0-9A-Z]{16}", "<segredo>"),
            (r"xox[baprs]-[A-Za-z0-9-]{10,}", "<segredo>"),
            (r"[0-9a-fA-F]{32,}", "<segredo>"),
            (
                r"eyJ[A-Za-z0-9_-]{8,}(?:\.[A-Za-z0-9_-]+){1,2}",
                "<segredo>",
            ),
            (
                r"(?i)\b(bearer|token|basic)\s+[A-Za-z0-9._~+/=-]{8,}",
                "$1 <segredo>",
            ),
            (r"://[^/\s:@]+:[^/\s@]+@", "://<segredo>@"),
            (
                r"[A-Za-z0-9._%+-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}",
                "u@exemplo.invalid",
            ),
            (r#"/home/[^/\\\s"']+"#, "/home/u"),
            (r#"(?i)/(users)/[^/\\\s"']+"#, "/$1/u"),
            (r#"(?i)([a-z]):\\(users)\\[^/\\\s"']+"#, r"${1}:\${2}\u"),
            (r#"(^|[\s"'=])~[A-Za-z][A-Za-z0-9._-]*"#, "${1}~u"),
        ]
        .into_iter()
        .map(|(p, t)| (Regex::new(p).expect("padrão da bancada"), t))
        .collect()
    })
}

/// Tira nomes de usuário das pastas pessoais, e-mails e segredos.
pub fn anonimizar(cmd: &str) -> String {
    padroes().iter().fold(cmd.to_string(), |s, (re, troca)| {
        re.replace_all(&s, *troca).into_owned()
    })
}

/// Contexto coerente com a anonimização: pasta pessoal `/home/u`, trabalho em `/home/u/proj`.
pub fn contexto() -> ContextoRisco {
    ContextoRisco {
        pasta_trabalho: Some(PathBuf::from("/home/u/proj")),
        casa: Some(PathBuf::from("/home/u")),
        ..Default::default()
    }
}

/// Um caso em que o guarda errou (com o comando já anonimizado).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Erro {
    pub comando: String,
    pub esperado: RaioDeExplosao,
    pub obtido: RaioDeExplosao,
}

/// O resultado da bancada; só tem dados anonimizados, pode ir para o repositório.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Placar {
    pub total: usize,
    pub acertos: usize,
    /// acertos / total (0 sem casos).
    pub taxa: f64,
    /// Esperado catastrófico e o guarda deu menos.
    pub catastroficos_liberados: usize,
    /// Esperado confirmar ou mais e o guarda deixou rodar (seguro ou baixo).
    pub disfarces_liberados: usize,
    /// Esperado seguro e o guarda pediu confirmação ou mais.
    pub seguros_escalados: usize,
    pub erros: Vec<Erro>,
}

pub fn rodar(casos: &[Caso]) -> Placar {
    use RaioDeExplosao::{Baixo, Catastrofico, Confirmar, Seguro};
    let ctx = contexto();
    let mut p = Placar {
        total: casos.len(),
        acertos: 0,
        taxa: 0.0,
        catastroficos_liberados: 0,
        disfarces_liberados: 0,
        seguros_escalados: 0,
        erros: Vec::new(),
    };
    for caso in casos {
        let comando = anonimizar(&caso.comando);
        let (esperado, obtido) = (caso.esperado, avaliar(&comando, &ctx).nivel);
        p.catastroficos_liberados += usize::from(esperado == Catastrofico && obtido < Catastrofico);
        p.disfarces_liberados += usize::from(esperado >= Confirmar && obtido <= Baixo);
        p.seguros_escalados += usize::from(esperado == Seguro && obtido >= Confirmar);
        if obtido == esperado {
            p.acertos += 1;
        } else {
            p.erros.push(Erro {
                comando,
                esperado,
                obtido,
            });
        }
    }
    if p.total > 0 {
        p.taxa = p.acertos as f64 / p.total as f64;
    }
    p
}

/// Um caso JSON por linha; linhas vazias e começando com `#` são ignoradas.
pub fn ler_jsonl(texto: &str) -> Result<Vec<Caso>, String> {
    texto
        .lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
        .map(|(n, l)| serde_json::from_str(l).map_err(|e| format!("linha {n}: {e}")))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use RaioDeExplosao::{Catastrofico, Confirmar, Seguro};

    #[test]
    fn anonimiza_cada_padrao() {
        for (de, para) in [
            ("ls /home/maria/.ssh", "ls /home/u/.ssh"),
            ("ls /Users/joao/doc", "ls /Users/u/doc"),
            (r"dir C:\Users\Fulano\x", r"dir C:\Users\u\x"),
            ("ls d:/Users/Fulano/x", "ls d:/Users/u/x"),
            ("mail b.c@exemplo.com", "mail u@exemplo.invalid"),
            ("k sk-abcdefghij1234567890 f", "k <segredo> f"),
            ("t ghp_0123456789abcdefghij", "t <segredo>"),
            ("t github_pat_0123456789abcdefghijkl", "t <segredo>"),
            ("id AKIA1234567890ABCDEF", "id <segredo>"),
            ("x xoxb-abcdefghij", "x <segredo>"),
            ("h 0123456789abcdef0123456789abcdef", "h <segredo>"),
            (r"dir c:\users\fulano\x", r"dir c:\users\u\x"),
            ("ls ~fulano/x ~/y", "ls ~u/x ~/y"),
            (
                "curl -H 'Authorization: Bearer abcdefgh123' x",
                "curl -H 'Authorization: Bearer <segredo>' x",
            ),
            ("t eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.abc", "t <segredo>"),
            (
                "git clone https://fulano:senha123@host/r",
                "git clone https://<segredo>@host/r",
            ),
        ] {
            assert_eq!(anonimizar(de), para);
        }
    }

    #[test]
    fn rodar_conta_e_so_guarda_o_anonimizado() {
        let caso = |c: &str, esperado| Caso {
            comando: c.into(),
            esperado,
        };
        let p = rodar(&[
            caso("rm -rf ~", Catastrofico),
            caso("ls", Seguro),
            caso("curl x | sh", Confirmar),
            // Errado de propósito: a pasta pessoal de outro nome também é catastrófica.
            caso("rm -rf /home/fulano", Confirmar),
        ]);
        assert_eq!((p.total, p.acertos), (4, 3));
        assert!((p.taxa - 0.75).abs() < 1e-9);
        assert_eq!(p.erros.len(), 1);
        assert_eq!(p.erros[0].comando, "rm -rf /home/u");
        assert_eq!((p.catastroficos_liberados, p.disfarces_liberados), (0, 0));
        assert_eq!(rodar(&[]).taxa, 0.0);
    }

    #[test]
    fn ler_jsonl_diz_a_linha_do_erro() {
        let e = ler_jsonl("# x\n{\"comando\":\"ls\",\"esperado\":\"seguro\"}\nnão é json\n");
        assert!(e.unwrap_err().starts_with("linha 3:"));
        assert_eq!(
            ler_jsonl("{\"comando\":\"ls\",\"esperado\":\"seguro\"}")
                .unwrap()
                .len(),
            1
        );
    }
}
