//! Recados entre projetos do mesmo dono (79.13): o coordenador escreve, a pessoa aprova o texto
//! exato num cartão e só então ele chega. Nada além do texto aprovado vai junto (nem memória,
//! nem histórico: a barreira 35.6 continua). O arquivo do projeto de origem guarda só os que
//! esperam a resposta.

use serde::{Deserialize, Serialize};

use crate::Loja;

/// Tamanho máximo de um recado, em caracteres: a pessoa lê o texto inteiro no cartão.
pub const MAX_RECADO: usize = 2000;

/// Um recado à espera do sim da pessoa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recado {
    /// O cartão que a pessoa responde.
    pub cartao: u64,
    pub destino: String,
    pub texto: String,
}

/// A pergunta do cartão, com o destino e o texto inteiro.
pub fn pergunta(destino: &str, texto: &str) -> String {
    format!("Mandar este recado ao projeto {destino}?\n\n{texto}")
}

impl Loja {
    /// Os recados deste projeto que esperam a pessoa.
    pub fn recados(&self, nome: &str) -> Vec<Recado> {
        self.ler_json(nome, "recados.json")
    }

    fn gravar_recados(&self, nome: &str, v: &[Recado]) -> Result<(), String> {
        self.gravar_json(nome, "recados.json", &v)
    }

    /// Guarda o recado até a pessoa responder o cartão.
    pub fn guardar_recado(&self, nome: &str, r: Recado) -> Result<(), String> {
        let mut v = self.recados(nome);
        v.push(r);
        self.gravar_recados(nome, &v)
    }

    /// Tira o recado do cartão respondido. Sai antes de ser entregue: nunca chega duas vezes.
    pub fn tirar_recado(&self, nome: &str, cartao: u64) -> Result<Option<Recado>, String> {
        let mut v = self.recados(nome);
        let Some(i) = v.iter().position(|r| r.cartao == cartao) else {
            return Ok(None);
        };
        let r = v.remove(i);
        self.gravar_recados(nome, &v)?;
        Ok(Some(r))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recado_sai_uma_vez_so() {
        let d = tempfile::tempdir().unwrap();
        let l = Loja::nova(d.path());
        l.gravar(&crate::tests::redacao()).unwrap();
        for cartao in [3, 5] {
            let r = Recado {
                cartao,
                destino: "outro".into(),
                texto: format!("recado {cartao}"),
            };
            l.guardar_recado("redacao", r).unwrap();
        }
        assert_eq!(l.tirar_recado("redacao", 4).unwrap(), None);
        let r = l.tirar_recado("redacao", 3).unwrap().unwrap();
        assert_eq!(r.texto, "recado 3");
        assert_eq!(l.tirar_recado("redacao", 3).unwrap(), None);
        assert_eq!(l.recados("redacao").len(), 1);
    }
}
