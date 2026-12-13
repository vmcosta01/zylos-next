//! O zylos comenta pouco e só fecha issue quando a correção chegou (F57.15).
//!
//! Regras, todas puras (quem chama busca os comentários, os commits e as tags):
//! - **Um comentário por issue/PR**, marcado com [`MARCA`] e editado no lugar; texto igual =
//!   nada a fazer.
//! - **Quieto se o dono falou**: se o dono comentou depois do comentário do zylos (ou antes de
//!   ele existir), o zylos não cria nem edita nada naquela conversa.
//! - **Repetida aponta para a mais antiga**: mesmo código de problema (`Z-...`, F57.6) ou mesmo
//!   título normalizado.
//! - **`fix: #N` marca "corrigido no master"**; um `Revert` desse commit desmarca.
//! - **Fecha só quando a correção está numa versão instalável** (uma tag de versão contém o
//!   commit da correção).

use std::collections::BTreeSet;

/// Marca escondida no comentário do zylos.
pub const MARCA: &str = "<!-- zylos:comentario -->";

/// Um comentário já publicado.
#[derive(Debug, Clone, PartialEq)]
pub struct Comentario {
    pub id: u64,
    pub autor: String,
    pub corpo: String,
}

/// O que fazer com o comentário do zylos.
#[derive(Debug, Clone, PartialEq)]
pub enum Acao {
    Nada,
    Criar(String),
    Editar { id: u64, texto: String },
}

/// `comentarios` em ordem de criação. `texto` é o que o zylos quer dizer agora.
pub fn plano_comentario(comentarios: &[Comentario], dono: &str, texto: &str) -> Acao {
    let corpo = format!("{MARCA}\n{}", texto.trim());
    let meu = comentarios.iter().rposition(|c| c.corpo.contains(MARCA));
    let dono_falou_depois = comentarios
        .iter()
        .enumerate()
        .any(|(i, c)| c.autor.eq_ignore_ascii_case(dono) && meu.is_none_or(|m| i > m));
    if dono_falou_depois {
        return Acao::Nada;
    }
    match meu {
        Some(m) if comentarios[m].corpo.trim() == corpo.trim() => Acao::Nada,
        Some(m) => Acao::Editar {
            id: comentarios[m].id,
            texto: corpo,
        },
        None => Acao::Criar(corpo),
    }
}

/// Uma issue aberta, para achar repetidas.
#[derive(Debug, Clone, PartialEq)]
pub struct Issue {
    pub numero: u64,
    pub titulo: String,
    pub corpo: String,
}

fn codigo_problema(corpo: &str) -> Option<&str> {
    let i = corpo.find("Z-")?;
    let resto = &corpo[i..];
    let fim = resto[2..]
        .find(|c: char| !c.is_ascii_hexdigit())
        .map_or(resto.len(), |f| f + 2);
    (fim == 14).then(|| &resto[..fim])
}

fn titulo_normal(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// A issue mais antiga de `abertas` de que `nova` é repetida, se houver.
pub fn repetida_de(nova: &Issue, abertas: &[Issue]) -> Option<u64> {
    let codigo = codigo_problema(&nova.corpo);
    let titulo = titulo_normal(&nova.titulo);
    abertas
        .iter()
        .filter(|a| a.numero < nova.numero)
        .filter(|a| {
            codigo.is_some_and(|c| codigo_problema(&a.corpo) == Some(c))
                || (!titulo.is_empty() && titulo_normal(&a.titulo) == titulo)
        })
        .map(|a| a.numero)
        .min()
}

/// Um commit do master: sha e mensagem inteira.
#[derive(Debug, Clone, PartialEq)]
pub struct Commit {
    pub sha: String,
    pub mensagem: String,
}

/// Situação da correção de uma issue.
#[derive(Debug, Clone, PartialEq)]
pub enum Correcao {
    Aberta,
    /// Um commit `fix: #N` está no master e não foi revertido.
    NoMaster {
        sha: String,
    },
}

fn corrige(mensagem: &str, n: u64) -> bool {
    let alvo = format!("#{n}");
    mensagem.lines().any(|l| {
        let l = l.trim().to_lowercase();
        ["fix:", "fix(", "fixes ", "corrige ", "closes "]
            .iter()
            .any(|p| l.starts_with(p))
            && l.split(|c: char| !(c == '#' || c.is_ascii_digit()))
                .any(|t| t == alvo)
    })
}

/// `commits` do mais antigo ao mais novo.
pub fn correcao(commits: &[Commit], n: u64) -> Correcao {
    let revertidos: BTreeSet<&str> = commits
        .iter()
        .filter(|c| c.mensagem.starts_with("Revert "))
        .filter_map(|c| {
            let i = c.mensagem.find("This reverts commit ")?;
            c.mensagem[i + 20..]
                .split(|ch: char| !ch.is_ascii_hexdigit())
                .next()
        })
        .collect();
    commits
        .iter()
        .rev()
        .filter(|c| !c.mensagem.starts_with("Revert ") && corrige(&c.mensagem, n))
        .find(|c| {
            !revertidos
                .iter()
                .any(|r| r.len() >= 7 && c.sha.starts_with(r))
        })
        .map_or(Correcao::Aberta, |c| Correcao::NoMaster {
            sha: c.sha.clone(),
        })
}

/// Fecha só com a correção no master **e** numa versão instalável. `em_versao` responde se
/// alguma tag de versão contém o sha (por exemplo `git tag --contains <sha> 'v*'`).
pub fn pode_fechar(c: &Correcao, em_versao: impl Fn(&str) -> bool) -> bool {
    matches!(c, Correcao::NoMaster { sha } if em_versao(sha))
}

#[cfg(test)]
mod testes {
    use super::*;

    fn c(id: u64, autor: &str, corpo: &str) -> Comentario {
        Comentario {
            id,
            autor: autor.into(),
            corpo: corpo.into(),
        }
    }

    #[test]
    fn cinco_edicoes_da_issue_dao_um_comentario() {
        let mut publicados: Vec<Comentario> = Vec::new();
        let mut criados = 0;
        for i in 0..5 {
            match plano_comentario(&publicados, "dono", &format!("situação {i}")) {
                Acao::Criar(t) => {
                    criados += 1;
                    publicados.push(c(1, "zylos-bot", &t));
                }
                Acao::Editar { id, texto } => {
                    assert_eq!(id, 1);
                    publicados[0].corpo = texto;
                }
                Acao::Nada => panic!("devia escrever"),
            }
        }
        assert_eq!((criados, publicados.len()), (1, 1));
        assert!(publicados[0].corpo.ends_with("situação 4"));
        // Mesmo texto: nada.
        assert_eq!(
            plano_comentario(&publicados, "dono", "situação 4"),
            Acao::Nada
        );
    }

    #[test]
    fn quieto_se_o_dono_comentou() {
        let antes = [c(5, "Dono", "vou olhar")];
        assert_eq!(plano_comentario(&antes, "dono", "x"), Acao::Nada);
        let depois = [c(1, "bot", &format!("{MARCA}\nvelho")), c(2, "dono", "ok")];
        assert_eq!(plano_comentario(&depois, "dono", "novo"), Acao::Nada);
        let outro = [
            c(1, "bot", &format!("{MARCA}\nvelho")),
            c(2, "fulano", "+1"),
        ];
        assert!(matches!(
            plano_comentario(&outro, "dono", "novo"),
            Acao::Editar { id: 1, .. }
        ));
    }

    #[test]
    fn repetida_aponta_para_a_mais_antiga() {
        let i = |n, t: &str, b: &str| Issue {
            numero: n,
            titulo: t.into(),
            corpo: b.into(),
        };
        let abertas = [
            i(10, "Doutor trava", "### Problema Z-5e0052784b29"),
            i(12, "outra coisa", "### Problema Z-5e0052784b29"),
            i(14, "Doutor  trava!", ""),
        ];
        assert_eq!(
            repetida_de(&i(20, "x", "Problema Z-5e0052784b29"), &abertas),
            Some(10)
        );
        assert_eq!(repetida_de(&i(21, "doutor trava", ""), &abertas), Some(10));
        assert_eq!(
            repetida_de(&i(22, "nova", "Z-000000000000"), &abertas),
            None
        );
        assert_eq!(repetida_de(&i(9, "Doutor trava", ""), &abertas), None);
    }

    #[test]
    fn revert_remove_a_marca_e_so_fecha_com_versao() {
        let cm = |sha: &str, m: &str| Commit {
            sha: sha.into(),
            mensagem: m.into(),
        };
        let mut commits = vec![
            cm("aaa1111", "feat: outra"),
            cm("bbb2222", "fix: #7 doutor não trava"),
        ];
        assert_eq!(
            correcao(&commits, 7),
            Correcao::NoMaster {
                sha: "bbb2222".into()
            }
        );
        assert_eq!(correcao(&commits, 77), Correcao::Aberta);
        assert!(!pode_fechar(&correcao(&commits, 7), |_| false));
        assert!(pode_fechar(&correcao(&commits, 7), |s| s == "bbb2222"));
        commits.push(cm(
            "ccc3333",
            "Revert \"fix: #7 doutor não trava\"\n\nThis reverts commit bbb2222.",
        ));
        assert_eq!(correcao(&commits, 7), Correcao::Aberta);
        assert!(!pode_fechar(&correcao(&commits, 7), |_| true));
        commits.push(cm("ddd4444", "fix(doutor): #7 de novo"));
        assert_eq!(
            correcao(&commits, 7),
            Correcao::NoMaster {
                sha: "ddd4444".into()
            }
        );
    }
}
