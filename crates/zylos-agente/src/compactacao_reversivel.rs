//! F71.7: compactação que se pode desfazer e medir. O original já fica no arquivo da execução
//! ([`ArquivoContexto`]); aqui ficam a conta X → Y bytes, a recusa do resumo que não encolhe e a
//! volta ao texto igual pelo marcador.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::arquivo_contexto::{Arquivado, ArquivoContexto};

/// Registro de auditoria de uma compactação, guardado no passo dela.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Auditoria {
    /// Bytes que os resultados ocupavam.
    pub antes_bytes: usize,
    /// Bytes do que ficou no lugar.
    pub depois_bytes: usize,
    /// O commit do espaço de trabalho, quando é um repositório.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub commit: Option<String>,
}

impl Auditoria {
    /// O comentário de uma linha.
    pub fn comentario(&self) -> String {
        let commit = self.commit.as_deref();
        format!(
            "compactado: {} → {} bytes{}",
            self.antes_bytes,
            self.depois_bytes,
            commit.map(|c| format!(", commit {c}")).unwrap_or_default()
        )
    }
}

/// O resumo só entra se ocupar menos que o texto que ele resume.
pub fn encolheu(original: &[String], resumo: &str) -> bool {
    resumo.len() < original.iter().map(String::len).sum()
}

/// O arquivado que cada marcador de `texto` cita.
fn citados<'a>(texto: &str, arquivo: &'a ArquivoContexto) -> Vec<&'a Arquivado> {
    texto
        .split("[arquivado chave=")
        .skip(1)
        .filter_map(|r| r.split_whitespace().next())
        .filter_map(|chave| arquivo.itens.iter().find(|i| i.chave == chave))
        .collect()
}

/// Os originais citados pelos marcadores de `compactado`, iguais ao que saiu. O que foi podado
/// duas vezes volta pelo primeiro corte: segue o marcador da mesma chamada até o texto inteiro.
pub fn restaurar(compactado: &str, arquivo: &ArquivoContexto) -> Vec<String> {
    citados(compactado, arquivo)
        .into_iter()
        .map(|mut item| {
            for _ in 0..arquivo.itens.len() {
                let anterior = citados(&item.texto, arquivo)
                    .into_iter()
                    .find(|a| a.id_chamada == item.id_chamada && a.chave != item.chave);
                match anterior {
                    Some(a) => item = a,
                    None => break,
                }
            }
            item.texto.clone()
        })
        .collect()
}

/// O commit atual da pasta, sem processo externo: a auditoria nunca atrasa a compactação.
pub fn commit_atual(raiz: &Path) -> Option<String> {
    let git = raiz.join(".git");
    let cabeca = std::fs::read_to_string(git.join("HEAD")).ok()?;
    let commit = match cabeca.trim().strip_prefix("ref: ") {
        Some(r) => std::fs::read_to_string(git.join(r)).ok()?,
        None => cabeca,
    };
    let commit = commit.trim();
    if commit.len() < 40 || !commit.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    Some(commit[..12].to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn restaura_igual_byte_a_byte_pelo_marcador() {
        let original = "Olá!\r\nção, é, í\n\n  fim sem quebra";
        let mut arquivo = ArquivoContexto::default();
        arquivo.arquivar("c1", "arquivos.ler", original, "limite");
        arquivo.arquivar("c2", "arquivos.ler", "outro", "limite");
        let texto = format!("resumo\n{}", ArquivoContexto::marcador(&arquivo.itens[0]));
        assert_eq!(restaurar(&texto, &arquivo), [original]);
        assert!(restaurar("sem marcador", &arquivo).is_empty());
    }

    #[test]
    fn resumo_que_nao_encolhe_e_recusado() {
        let original = ["abc".to_string(), "de".to_string()];
        assert!(encolheu(&original, "abcd"));
        assert!(!encolheu(&original, "abcde"));
    }

    #[test]
    fn comentario_diz_de_quanto_para_quanto() {
        let mut a = Auditoria {
            antes_bytes: 12_000,
            depois_bytes: 800,
            commit: None,
        };
        assert_eq!(a.comentario(), "compactado: 12000 → 800 bytes");
        a.commit = Some("abc123".into());
        assert_eq!(
            a.comentario(),
            "compactado: 12000 → 800 bytes, commit abc123"
        );
    }

    #[test]
    fn commit_pela_ref_e_solto() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(commit_atual(d.path()), None);
        let git = d.path().join(".git");
        std::fs::create_dir_all(git.join("refs/heads")).unwrap();
        std::fs::write(git.join("HEAD"), "ref: refs/heads/x\n").unwrap();
        assert_eq!(commit_atual(d.path()), None);
        let sha = "0123456789abcdef0123456789abcdef01234567";
        std::fs::write(git.join("refs/heads/x"), format!("{sha}\n")).unwrap();
        assert_eq!(commit_atual(d.path()).as_deref(), Some("0123456789ab"));
        std::fs::write(git.join("HEAD"), sha).unwrap();
        assert_eq!(commit_atual(d.path()).as_deref(), Some("0123456789ab"));
    }
}
