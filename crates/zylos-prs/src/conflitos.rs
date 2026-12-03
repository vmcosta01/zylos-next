//! Conflito simples é resolvido sozinho; conflito de lógica vai para revisão.
//!
//! "Simples" é só o arquivo-lista em que cada PR acrescenta linhas (CHANGELOG, trackrecord,
//! índices de docs): a resolução junta as linhas dos dois lados, sem repetir. Se algum lado
//! mudou ou apagou uma linha que já existia, deixa de ser simples. Código nunca é resolvido
//! sozinho.

use crate::regras::casa;

/// Tipo de conflito pelo arquivo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Simples,
    Logica,
}

/// Arquivo resolvido.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolucao {
    pub texto: String,
    /// Quantos blocos de conflito foram juntados.
    pub blocos: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroConflito {
    #[error("o arquivo não tem marcadores de conflito")]
    SemMarcadores,
    #[error("marcadores de conflito malformados: {0}")]
    Malformado(String),
    #[error("conflito que não é só de lista: {0}")]
    NaoSimples(String),
}

const LISTAS: &[&str] = &[
    "docs/trackrecord.d/**",
    "CHANGELOG.md",
    "**/CHANGELOG.md",
    "docs/TRACKRECORD.md",
];

/// Diz se o conflito neste arquivo pode ser resolvido sozinho.
pub fn tipo_do_arquivo(caminho: &str) -> Tipo {
    if LISTAS.iter().any(|g| casa(g, caminho)) {
        return Tipo::Simples;
    }
    let nome = caminho.rsplit('/').next().unwrap_or(caminho).to_lowercase();
    if caminho.starts_with("docs/")
        && nome.ends_with(".md")
        && (nome.contains("indice") || nome.contains("index"))
    {
        return Tipo::Simples;
    }
    Tipo::Logica
}

fn marcador(l: &str, m: &str) -> bool {
    l == m || l.starts_with(&format!("{m} "))
}

/// Tem marcadores de conflito do git?
pub fn tem_marcadores(conteudo: &str) -> bool {
    conteudo.lines().any(|l| {
        let l = l.trim_end_matches('\r');
        marcador(l, "<<<<<<<") || marcador(l, ">>>>>>>")
    })
}

#[derive(PartialEq)]
enum Parte {
    Fora,
    Nossa,
    Base,
    Deles,
}

/// Resolve juntando as linhas dos dois lados (só para arquivos [`Tipo::Simples`]).
pub fn resolver_uniao(caminho: &str, conteudo: &str) -> Result<Resolucao, ErroConflito> {
    if tipo_do_arquivo(caminho) != Tipo::Simples {
        return Err(ErroConflito::NaoSimples(format!(
            "{caminho} não é um arquivo de lista"
        )));
    }
    if !tem_marcadores(conteudo) {
        return Err(ErroConflito::SemMarcadores);
    }
    let crlf = conteudo.contains("\r\n");
    let fim = if crlf { "\r\n" } else { "\n" };
    let termina = conteudo.ends_with('\n');
    let mut saida: Vec<String> = vec![];
    let (mut nossa, mut base, mut deles): (Vec<&str>, Vec<&str>, Vec<&str>) =
        (vec![], vec![], vec![]);
    let mut parte = Parte::Fora;
    let mut tem_base = false;
    let mut blocos = 0;
    for (n, bruta) in conteudo.lines().enumerate() {
        let l = bruta.trim_end_matches('\r');
        let linha = n + 1;
        if marcador(l, "<<<<<<<") {
            if parte != Parte::Fora {
                return Err(ErroConflito::Malformado(format!(
                    "bloco aninhado na linha {linha}"
                )));
            }
            parte = Parte::Nossa;
            tem_base = false;
            nossa.clear();
            base.clear();
            deles.clear();
        } else if marcador(l, "|||||||") {
            if parte != Parte::Nossa {
                return Err(ErroConflito::Malformado(format!(
                    "base fora de lugar na linha {linha}"
                )));
            }
            parte = Parte::Base;
            tem_base = true;
        } else if l == "=======" && parte != Parte::Fora {
            if parte != Parte::Nossa && parte != Parte::Base {
                return Err(ErroConflito::Malformado(format!(
                    "separador solto na linha {linha}"
                )));
            }
            parte = Parte::Deles;
        } else if marcador(l, ">>>>>>>") {
            if parte != Parte::Deles {
                return Err(ErroConflito::Malformado(format!(
                    "fechamento solto na linha {linha}"
                )));
            }
            if !tem_base {
                // Sem a base não dá para saber se um lado apagou uma linha: não une às cegas.
                return Err(ErroConflito::NaoSimples(
                    "bloco sem a base (diff3); não dá para conferir o que foi apagado".into(),
                ));
            }
            {
                let mudou = base.iter().any(|b| {
                    !nossa.iter().any(|x| x.trim_end() == b.trim_end())
                        || !deles.iter().any(|x| x.trim_end() == b.trim_end())
                });
                if mudou {
                    return Err(ErroConflito::NaoSimples(
                        "um dos lados mudou ou apagou uma linha que já existia".into(),
                    ));
                }
            }
            for x in &nossa {
                saida.push((*x).to_string());
            }
            for x in &deles {
                // Linha em branco não conta como repetida: é o espaçamento de quem escreveu.
                if x.trim().is_empty() || !nossa.iter().any(|y| y.trim_end() == x.trim_end()) {
                    saida.push((*x).to_string());
                }
            }
            blocos += 1;
            parte = Parte::Fora;
        } else {
            match parte {
                Parte::Fora => saida.push(l.to_string()),
                Parte::Nossa => nossa.push(l),
                Parte::Base => base.push(l),
                Parte::Deles => deles.push(l),
            }
        }
    }
    if parte != Parte::Fora {
        return Err(ErroConflito::Malformado(
            "bloco de conflito sem fechamento".into(),
        ));
    }
    let mut texto = saida.join(fim);
    if termina {
        texto.push_str(fim);
    }
    Ok(Resolucao { texto, blocos })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tipos() {
        assert_eq!(tipo_do_arquivo("CHANGELOG.md"), Tipo::Simples);
        assert_eq!(tipo_do_arquivo("crates/x/CHANGELOG.md"), Tipo::Simples);
        assert_eq!(tipo_do_arquivo("docs/trackrecord.d/140.md"), Tipo::Simples);
        assert_eq!(tipo_do_arquivo("docs/INDICE.md"), Tipo::Simples);
        assert_eq!(tipo_do_arquivo("docs/guia.md"), Tipo::Logica);
        assert_eq!(tipo_do_arquivo("src/lib.rs"), Tipo::Logica);
    }

    #[test]
    fn duas_entradas_viram_as_duas() {
        let t = "# Mudanças\n- a\n<<<<<<< HEAD\n- b\n||||||| base\n=======\n- c\n>>>>>>> ramo\n";
        let r = resolver_uniao("CHANGELOG.md", t).unwrap();
        assert_eq!(r.texto, "# Mudanças\n- a\n- b\n- c\n");
        assert_eq!(r.blocos, 1);
    }

    #[test]
    fn linha_igual_nao_duplica_e_crlf_fica() {
        let t = "x\r\n<<<<<<< HEAD\r\n- b\r\n||||||| b\r\n=======\r\n- b\r\n- c\r\n>>>>>>> r\r\n";
        let r = resolver_uniao("CHANGELOG.md", t).unwrap();
        assert_eq!(r.texto, "x\r\n- b\r\n- c\r\n");
    }

    #[test]
    fn diff3_com_base_intacta_e_com_base_mudada() {
        let ok = "<<<<<<< HEAD\n- a\n- b\n||||||| base\n- a\n=======\n- a\n- c\n>>>>>>> r\n";
        assert_eq!(
            resolver_uniao("CHANGELOG.md", ok).unwrap().texto,
            "- a\n- b\n- c\n"
        );
        let apagou = "<<<<<<< HEAD\n- a\n- b\n||||||| base\n- a\n=======\n- c\n>>>>>>> r\n";
        assert!(matches!(
            resolver_uniao("CHANGELOG.md", apagou),
            Err(ErroConflito::NaoSimples(_))
        ));
    }

    #[test]
    fn codigo_e_malformado_sao_recusados() {
        let t = "<<<<<<< HEAD\na\n=======\nb\n>>>>>>> r\n";
        assert!(matches!(
            resolver_uniao("src/a.rs", t),
            Err(ErroConflito::NaoSimples(_))
        ));
        assert!(matches!(
            resolver_uniao("CHANGELOG.md", "<<<<<<< HEAD\na\n=======\nb\n"),
            Err(ErroConflito::Malformado(_))
        ));
        // Sublinhado de título (setext) fora de bloco não é marcador.
        assert_eq!(
            resolver_uniao("CHANGELOG.md", "a\n=======\nb\n"),
            Err(ErroConflito::SemMarcadores)
        );
        let setext = "Título\n=======\n<<<<<<< HEAD\n- b\n||||||| base\n=======\n- c\n>>>>>>> r\n";
        assert_eq!(
            resolver_uniao("CHANGELOG.md", setext).unwrap().texto,
            "Título\n=======\n- b\n- c\n"
        );
        // Sem a base, não une às cegas.
        assert!(matches!(
            resolver_uniao("CHANGELOG.md", "<<<<<<< HEAD\na\n=======\nb\n>>>>>>> r\n"),
            Err(ErroConflito::NaoSimples(_))
        ));
        assert_eq!(tipo_do_arquivo(".gitignore"), Tipo::Logica);
        assert!(matches!(
            resolver_uniao("CHANGELOG.md", "<<<<<<< a\n<<<<<<< b\n"),
            Err(ErroConflito::Malformado(_))
        ));
        assert_eq!(
            resolver_uniao("CHANGELOG.md", "sem nada\n"),
            Err(ErroConflito::SemMarcadores)
        );
    }
}
