//! Modelos por papel de um projeto (79.11): quem escreve, quem revisa, quem audita
//! e quem faz tarefa simples, cada um com a lista em ordem de preferência.

use serde::{Deserialize, Serialize};

use crate::Empresa;

/// Papel de uma conversa no projeto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    Escrever,
    Revisar,
    Auditar,
    Simples,
}

impl Papel {
    pub fn de_texto(s: &str) -> Option<Papel> {
        match s.trim() {
            "escrever" => Some(Papel::Escrever),
            "revisar" => Some(Papel::Revisar),
            "auditar" => Some(Papel::Auditar),
            "simples" => Some(Papel::Simples),
            _ => None,
        }
    }
}

/// Os modelos de cada papel, em ordem de preferência.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Modelos {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub escrever: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub revisar: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub auditar: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub simples: Vec<String>,
}

impl Modelos {
    pub fn vazio(&self) -> bool {
        self.escrever.is_empty()
            && self.revisar.is_empty()
            && self.auditar.is_empty()
            && self.simples.is_empty()
    }

    /// A lista do papel em ordem, sem repetidos; para Revisar e Auditar, sem os
    /// modelos de `autores` (quem escreve nunca é quem revisa).
    pub fn do_papel(&self, papel: Papel, autores: &[String]) -> Vec<String> {
        let lista = match papel {
            Papel::Escrever => &self.escrever,
            Papel::Revisar => &self.revisar,
            Papel::Auditar => &self.auditar,
            Papel::Simples => &self.simples,
        };
        let mut saida: Vec<String> = Vec::new();
        for m in lista {
            if saida.iter().any(|x| mesmo_modelo(x, m)) {
                continue;
            }
            if matches!(papel, Papel::Revisar | Papel::Auditar)
                && autores.iter().any(|a| mesmo_modelo(a, m))
            {
                continue;
            }
            saida.push(m.clone());
        }
        saida
    }
}

/// Iguais sem espaços das pontas, sem diferença de maiúsculas e olhando só o que
/// vem depois do último `/` (o provedor na frente não conta).
pub fn mesmo_modelo(a: &str, b: &str) -> bool {
    fn depois(s: &str) -> &str {
        let s = s.trim();
        s.rsplit_once('/').map_or(s, |(_, n)| n)
    }
    depois(a).eq_ignore_ascii_case(depois(b))
}

/// Os revisores de uma conversa: `[revisao] modelo` primeiro, depois a lista
/// `revisar`, sem os autores e sem repetidos.
pub fn revisores(e: &Empresa, autores: &[String]) -> Vec<String> {
    let mut saida: Vec<String> = Vec::new();
    if let Some(rev) = &e.revisao {
        if !rev.modelo.trim().is_empty() && !autores.iter().any(|a| mesmo_modelo(a, &rev.modelo)) {
            saida.push(rev.modelo.clone());
        }
    }
    for m in e.modelos.do_papel(Papel::Revisar, autores) {
        if !saida.iter().any(|x| mesmo_modelo(x, &m)) {
            saida.push(m);
        }
    }
    saida
}

#[cfg(test)]
mod testes {
    use super::*;

    fn modelos() -> Modelos {
        Modelos {
            escrever: vec!["a".into(), "b".into()],
            revisar: vec!["x/glm".into(), "c".into()],
            auditar: vec!["d".into()],
            simples: vec![],
        }
    }

    #[test]
    fn ordem_e_sem_repetidos() {
        let m = Modelos {
            escrever: vec!["a".into(), "A".into(), "b".into(), "a".into()],
            ..Default::default()
        };
        assert_eq!(m.do_papel(Papel::Escrever, &[]), vec!["a", "b"]);
    }

    #[test]
    fn autor_tira_da_lista_do_revisor() {
        let m = modelos();
        let autores = vec!["y/GLM".to_string()];
        assert_eq!(m.do_papel(Papel::Revisar, &autores), vec!["c"]);
    }

    #[test]
    fn lista_so_com_o_autor_fica_vazia() {
        let m = modelos();
        assert!(m.do_papel(Papel::Auditar, &["D".into()]).is_empty());
        // A reserva de quem escreve não é filtrada: autor pode continuar escrevendo.
        assert_eq!(m.do_papel(Papel::Escrever, &["a".into()]), ["a", "b"]);
    }

    #[test]
    fn mesmo_modelo_ignora_provedor_e_caixa() {
        assert!(mesmo_modelo(" y/GLM ", "glm"));
        assert!(!mesmo_modelo("a", "b"));
    }
}
