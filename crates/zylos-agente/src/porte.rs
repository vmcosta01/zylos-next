//! F38.10: acima de um tamanho, resumo simples aprovado pela pessoa antes de qualquer código.
//!
//! Regra sobre os modos de permissão (37.4). Uma tarefa grande (texto longo, muitos itens de
//! lista ou muitos arquivos citados) começa no modo plano: o modelo pode ler e pesquisar, mas
//! nada que grava, envia ou roda código passa até a pessoa aprovar o resumo apresentado com
//! `plano.apresentar` (fluxo que já existe no 37.4). A exceção é a tarefa que diz
//! "teste rápido": segue direto, e o motivo fica num passo do rastro.
//!
//! Desligada por padrão no agente; o gateway liga por padrão para bot que programa.
//! `ZYLOS_RESUMO_ANTES=1` vale para todos os bots; `ZYLOS_RESUMO_ANTES=0` desliga.

use std::collections::BTreeSet;

/// Limites a partir dos quais a tarefa é grande.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Config {
    /// Caracteres da tarefa.
    pub limite_caracteres: usize,
    /// Itens de lista (linhas com `-`, `*`, `•`, `1.` ou `1)`).
    pub limite_itens: usize,
    /// Arquivos distintos citados.
    pub limite_arquivos: usize,
    /// Vale só para bot que programa (mexe em arquivos e tem `testes.rodar`).
    pub so_quem_programa: bool,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            limite_caracteres: 1200,
            limite_itens: 5,
            limite_arquivos: 6,
            so_quem_programa: false,
        }
    }
}

/// O tamanho medido da tarefa.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Medida {
    pub caracteres: usize,
    pub itens: usize,
    pub arquivos: usize,
}

const EXTENSOES: &[&str] = &["rs", "toml", "md", "ts", "py", "js", "json", "yml", "yaml"];

fn item_de_lista(linha: &str) -> bool {
    let l = linha.trim_start();
    if l.starts_with("- ") || l.starts_with("* ") || l.starts_with("• ") {
        return true;
    }
    let digitos = l.chars().take_while(char::is_ascii_digit).count();
    digitos > 0
        && matches!(l[digitos..].chars().next(), Some('.') | Some(')'))
        && l[digitos + 1..].starts_with(' ')
}

fn parece_arquivo(palavra: &str) -> bool {
    let p = palavra.trim_matches(|c: char| !(c.is_alphanumeric() || "/._-".contains(c)));
    if p.is_empty() || p.contains("://") || p.starts_with("www.") {
        return false;
    }
    let ext = p.rsplit_once('.').map(|(base, e)| (!base.is_empty(), e));
    if matches!(ext, Some((true, e)) if EXTENSOES.iter().any(|x| x.eq_ignore_ascii_case(e))) {
        return true;
    }
    // Caminho sem extensão conhecida: barra no meio e um pedaço de 3+ letras ("e/ou" não).
    p.contains('/')
        && !p.ends_with('/')
        && p.split('/')
            .any(|seg| seg.chars().filter(|c| c.is_alphabetic()).count() >= 3)
}

/// Mede a tarefa.
pub fn medir(tarefa: &str) -> Medida {
    let t = tarefa.trim();
    let arquivos: BTreeSet<&str> = t
        .split_whitespace()
        .filter(|p| parece_arquivo(p))
        .map(|p| p.trim_matches(|c: char| !(c.is_alphanumeric() || "/._-".contains(c))))
        .collect();
    Medida {
        caracteres: t.chars().count(),
        itens: t.lines().filter(|l| item_de_lista(l)).count(),
        arquivos: arquivos.len(),
    }
}

/// Por que a tarefa é grande, em português simples; `None` se não for.
pub fn grande(cfg: &Config, m: &Medida) -> Option<String> {
    let mut motivos = Vec::new();
    if m.caracteres >= cfg.limite_caracteres {
        motivos.push(format!(
            "{} caracteres (limite {})",
            m.caracteres, cfg.limite_caracteres
        ));
    }
    if m.itens >= cfg.limite_itens {
        motivos.push(format!(
            "{} itens de lista (limite {})",
            m.itens, cfg.limite_itens
        ));
    }
    if m.arquivos >= cfg.limite_arquivos {
        motivos.push(format!(
            "{} arquivos citados (limite {})",
            m.arquivos, cfg.limite_arquivos
        ));
    }
    (!motivos.is_empty()).then(|| motivos.join(", "))
}

pub(crate) fn sem_acento(t: &str) -> String {
    t.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' => 'a',
            'é' | 'ê' => 'e',
            'í' => 'i',
            'ó' | 'ô' | 'õ' => 'o',
            'ú' => 'u',
            'ç' => 'c',
            outro => outro,
        })
        .collect()
}

/// A pessoa pediu "teste rápido" (ou "testes rápidos")?
pub fn teste_rapido(tarefa: &str) -> bool {
    let t = sem_acento(tarefa);
    let palavras: Vec<&str> = t
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect();
    palavras.windows(2).enumerate().any(|(i, w)| {
        let negado = i > 0 && matches!(palavras[i - 1], "sem" | "nao" | "nada");
        !negado && matches!(w[0], "teste" | "testes") && matches!(w[1], "rapido" | "rapidos")
    })
}

/// Lê `ZYLOS_RESUMO_ANTES`: `0` desliga; `1` liga para todos os bots; ausente ou outro valor
/// liga só para bot que programa (valor errado não desliga).
pub fn do_ambiente(valor: Option<&str>) -> Option<Config> {
    match valor.map(str::trim) {
        Some("0") => None,
        Some("1") => Some(Config::default()),
        _ => Some(Config {
            so_quem_programa: true,
            ..Config::default()
        }),
    }
}

/// O que fazer no começo da tarefa.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Decisao {
    /// Tarefa pequena: nada muda.
    Seguir,
    /// Grande, mas "teste rápido": segue e registra o motivo.
    SeguirRegistrado(String),
    /// Grande: começa no modo plano até a pessoa aprovar o resumo.
    ExigirResumo { motivo: String, nota: String },
}

/// Decide pelo tamanho da tarefa.
pub fn decidir(cfg: &Config, tarefa: &str) -> Decisao {
    let Some(motivo) = grande(cfg, &medir(tarefa)) else {
        return Decisao::Seguir;
    };
    if teste_rapido(tarefa) {
        return Decisao::SeguirRegistrado(motivo);
    }
    let nota = format!(
        "Esta tarefa é grande ({motivo}). Antes de qualquer edição, escreva um resumo simples, \
         em português sem jargão, de 5 a 10 linhas: o que vai mudar, o que muda para a pessoa e \
         o que fica de fora. Apresente com plano.apresentar e espere a aprovação; até lá, só \
         leia e pesquise."
    );
    Decisao::ExigirResumo { motivo, nota }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn tarefa_curta_segue() {
        assert_eq!(
            decidir(&Config::default(), "corrija o typo no README.md"),
            Decisao::Seguir
        );
    }

    #[test]
    fn texto_longo_exige_resumo_com_o_numero() {
        let t = "a".repeat(1300);
        match decidir(&Config::default(), &t) {
            Decisao::ExigirResumo { motivo, nota } => {
                assert!(motivo.contains("1300 caracteres"));
                assert!(nota.contains("plano.apresentar"));
            }
            outra => panic!("{outra:?}"),
        }
    }

    #[test]
    fn itens_de_lista_e_arquivos_contam() {
        let itens = "faça:\n- a\n- b\n* c\n1. d\n2) e\n";
        assert_eq!(medir(itens).itens, 5);
        assert!(matches!(
            decidir(&Config::default(), itens),
            Decisao::ExigirResumo { .. }
        ));
        let arquivos = "mude a.rs b.rs c.toml d.md src/e.rs src/f.py e de novo a.rs";
        assert_eq!(medir(arquivos).arquivos, 6);
        assert!(grande(&Config::default(), &medir(arquivos)).is_some());
        let cinco = "mude a.rs b.rs c.toml d.md src/e.rs e a.rs";
        assert!(grande(&Config::default(), &medir(cinco)).is_none());
        assert_eq!(medir("veja https://x.com/a/b.md e 3.5").arquivos, 0);
        assert_eq!(medir("e/ou isto, www.site.com/x").arquivos, 0);
        assert_eq!(medir("README.MD main.RS").arquivos, 2);
    }

    #[test]
    fn do_ambiente_so_desliga_com_zero() {
        assert_eq!(do_ambiente(Some("0")), None);
        assert_eq!(do_ambiente(Some(" 0 ")), None);
        assert_eq!(do_ambiente(Some("1")), Some(Config::default()));
        for valor in [None, Some("sim"), Some("")] {
            let cfg = do_ambiente(valor).expect("deve ligar");
            assert!(cfg.so_quem_programa, "valor {valor:?}");
        }
    }

    #[test]
    fn teste_rapido_passa_registrado() {
        let t = format!("Teste rápido: {}", "x".repeat(1300));
        assert!(matches!(
            decidir(&Config::default(), &t),
            Decisao::SeguirRegistrado(m) if m.contains("caracteres")
        ));
        assert!(teste_rapido("são só testes rápidos"));
        assert!(teste_rapido("TESTE RAPIDO"));
        assert!(!teste_rapido("rápido teste"));
        assert!(!teste_rapido("teste completo, rápido depois"));
        assert!(!teste_rapido("tarefa grande, mas sem teste rápido"));
    }
}
