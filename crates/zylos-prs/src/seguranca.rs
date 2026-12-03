//! Quem pode entrar na fila e como os logs saem limpos.
//!
//! O repositório é público: a fila só testa PRs abertos pelo próprio zylos ou pelo Victor,
//! cujos commits também são só deles, no mesmo repositório (nunca fork) e contra o master.

use crate::modelo::Pr;

/// Por que um PR ficou fora da fila.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recusa {
    Fork,
    BaseErrada(String),
    AutorDeFora(String),
    CommitDeFora(String),
}

impl std::fmt::Display for Recusa {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Recusa::Fork => write!(f, "vem de um fork; a fila nunca testa fork"),
            Recusa::BaseErrada(b) => write!(f, "aponta para {b}, não para o ramo principal"),
            Recusa::AutorDeFora(a) => write!(f, "aberto por {a}, que não está na lista de autores"),
            Recusa::CommitDeFora(a) => {
                write!(f, "tem commit de {a}, que não está na lista de autores")
            }
        }
    }
}

/// Confere um PR. `autores_commits` são os logins dos commits do PR.
pub fn conferir(
    pr: &Pr,
    principal: &str,
    autores: &[String],
    autores_commits: &[String],
) -> Result<(), Recusa> {
    if pr.de_fork {
        return Err(Recusa::Fork);
    }
    if pr.base != principal {
        return Err(Recusa::BaseErrada(pr.base.clone()));
    }
    let permitido = |a: &str| autores.iter().any(|x| x.eq_ignore_ascii_case(a));
    if !permitido(&pr.autor) {
        return Err(Recusa::AutorDeFora(pr.autor.clone()));
    }
    if let Some(a) = autores_commits.iter().find(|a| !permitido(a)) {
        return Err(Recusa::CommitDeFora(a.clone()));
    }
    Ok(())
}

/// Esconde segredos conhecidos (valores exatos) e formatos comuns de chave antes de qualquer
/// texto ir para um comentário de PR, para o Telegram ou para o log.
pub fn mascarar(texto: &str, segredos: &[String]) -> String {
    let mut t = texto.to_string();
    for s in segredos.iter().filter(|s| s.len() >= 6) {
        t = t.replace(s.as_str(), "***");
    }
    const PREFIXOS: &[&str] = &[
        "ghp_",
        "gho_",
        "ghs_",
        "ghu_",
        "github_pat_",
        "sk-ant-",
        "sk-proj-",
        "sk-",
        "xoxb-",
        "xoxp-",
        "AKIA",
        "glpat-",
    ];
    let mut saida = String::with_capacity(t.len());
    let mut resto = t.as_str();
    'fora: while !resto.is_empty() {
        for p in PREFIXOS {
            if resto.starts_with(p) && limite_antes(&saida) {
                let fim = resto[p.len()..]
                    .find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'))
                    .map(|i| i + p.len())
                    .unwrap_or(resto.len());
                if fim - p.len() >= 12 {
                    saida.push_str(p);
                    saida.push_str("***");
                    resto = &resto[fim..];
                    continue 'fora;
                }
            }
        }
        let c = resto.chars().next().unwrap_or(' ');
        saida.push(c);
        resto = &resto[c.len_utf8()..];
    }
    // Blocos de chave privada inteiros.
    while let Some(i) = saida.find("-----BEGIN ") {
        let fim = saida[i..]
            .find("-----END ")
            .and_then(|j| saida[i + j + 9..].find("-----").map(|k| i + j + 9 + k + 5))
            .unwrap_or(saida.len());
        saida.replace_range(i..fim, "[chave privada escondida]");
    }
    saida
}

fn limite_antes(s: &str) -> bool {
    s.chars()
        .last()
        .is_none_or(|c| !(c.is_ascii_alphanumeric() || c == '_'))
}

/// Corta um log longo mantendo o fim (onde costuma estar o erro).
pub fn cortar_fim(texto: &str, max: usize) -> String {
    if texto.len() <= max {
        return texto.to_string();
    }
    let mut i = texto.len() - max;
    while !texto.is_char_boundary(i) {
        i += 1;
    }
    format!("[…]\n{}", &texto[i..])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr() -> Pr {
        Pr {
            numero: 1,
            titulo: "t".into(),
            ramo: "r".into(),
            base: "master".into(),
            sha: "s".into(),
            autor: "zylos-bot".into(),
            rascunho: false,
            de_fork: false,
            criado_em: String::new(),
        }
    }

    #[test]
    fn so_autores_da_lista_e_nunca_fork() {
        let autores = vec!["zylos-bot".to_string(), "dono".to_string()];
        assert!(conferir(&pr(), "master", &autores, &["Dono".into()]).is_ok());
        let mut f = pr();
        f.de_fork = true;
        assert_eq!(conferir(&f, "master", &autores, &[]), Err(Recusa::Fork));
        let mut a = pr();
        a.autor = "estranho".into();
        assert!(matches!(
            conferir(&a, "master", &autores, &[]),
            Err(Recusa::AutorDeFora(_))
        ));
        assert!(matches!(
            conferir(&pr(), "master", &autores, &["estranho".into()]),
            Err(Recusa::CommitDeFora(_))
        ));
        let mut b = pr();
        b.base = "outro".into();
        assert!(matches!(
            conferir(&b, "master", &autores, &[]),
            Err(Recusa::BaseErrada(_))
        ));
    }

    #[test]
    fn mascara_segredos() {
        let t = "token=ghp_ABCDEFGHIJKLMNOPQRSTUV e chave sk-ant-api03-xxxxxxxxxxxxxxxx e meu-segredo-123 e sk-curta";
        let m = mascarar(t, &["meu-segredo-123".into()]);
        assert!(!m.contains("ABCDEFGHIJ"));
        assert!(!m.contains("xxxxxxxxxxxx"));
        assert!(!m.contains("meu-segredo-123"));
        assert!(
            m.contains("sk-curta"),
            "não esconde texto curto que só parece chave"
        );
        assert!(m.contains("ghp_***"));
        let k = "a\n-----BEGIN OPENSSH PRIVATE KEY-----\nabc\n-----END OPENSSH PRIVATE KEY-----\nb";
        let m = mascarar(k, &[]);
        assert!(!m.contains("abc"));
        assert!(m.starts_with("a\n[chave privada escondida]"));
    }

    #[test]
    fn corta_mantendo_o_fim() {
        let t = "começo ".repeat(100) + "ERRO no fim";
        let c = cortar_fim(&t, 30);
        assert!(c.ends_with("ERRO no fim"));
        assert!(c.len() < 40);
    }
}
