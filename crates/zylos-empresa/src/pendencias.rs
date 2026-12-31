//! Caixa do que só a pessoa pode fazer, por projeto (F79.7).
//!
//! Guarda o pedido, a origem (qual conversa) e o que ele destrava, SEM notificar:
//! nada de aviso, cartão, mensagem no chat nem motivo que acorde alguém. Aparece
//! quando a pessoa pedir. Fica em `pendencias.jsonl` na pasta do projeto e nunca é
//! reescrito: cada entrada é uma linha acrescentada. O id é a posição da linha.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};

use crate::projeto::Autor;
use crate::{registro, Loja};

/// Teto do pedido, em caracteres.
pub const MAX_PEDIDO: usize = 500;
/// Teto do que o pedido destrava, em caracteres.
pub const MAX_DESTRAVA: usize = 300;
const ARQUIVO: &str = "pendencias.jsonl";

/// Uma linha do arquivo: um pedido novo ou a conclusão de um pedido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
enum Entrada {
    Pedido {
        autor: Autor,
        pedido: String,
        destrava: String,
        em: String,
    },
    Feito {
        pendencia: u64,
        autor: Autor,
        em: String,
    },
}

/// Uma pendência: o que só a pessoa pode fazer, de onde veio e o que destrava.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Pendencia {
    /// Posição da linha do pedido no arquivo (1, 2, 3...).
    pub id: u64,
    pub autor: Autor,
    pub pedido: String,
    pub destrava: String,
    pub em: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub feito_em: Option<String>,
}

impl Pendencia {
    /// `#<id> <origem> <data>: <pedido> (destrava: <destrava>)`, para o modelo; a que já foi
    /// feita termina com a data.
    pub fn linha(&self) -> String {
        let dia = |em: &str| em.chars().take(16).collect::<String>();
        let numa_linha = |s: &str| s.split_whitespace().collect::<Vec<_>>().join(" ");
        let feita = self
            .feito_em
            .as_deref()
            .map(|em| format!(" [feita em {}]", dia(em)))
            .unwrap_or_default();
        format!(
            "#{} {} {}: {} (destrava: {}){feita}",
            self.id,
            registro::origem(&self.autor),
            dia(&self.em),
            numa_linha(&self.pedido),
            numa_linha(&self.destrava)
        )
    }
}

/// O pedido como chave de repetido: sem diferença de maiúsculas, acento e espaços.
fn chave(pedido: &str) -> String {
    let palavras: Vec<&str> = pedido.split_whitespace().collect();
    registro::normalizar(&palavras.join(" "))
}

/// O texto sem as pontas, se cabe em `max` caracteres e não está vazio.
fn conferir<'a>(campo: &str, texto: &'a str, max: usize) -> Result<&'a str, String> {
    let texto = texto.trim();
    if texto.is_empty() {
        return Err(format!("{campo} vazio"));
    }
    if texto.chars().count() > max {
        return Err(format!("{campo} passa de {max} caracteres"));
    }
    Ok(texto)
}

impl Loja {
    fn arquivo_de_pendencias(&self, nome: &str) -> Result<PathBuf, String> {
        if !self.existe(nome) {
            return Err(format!("não há o projeto {nome}"));
        }
        Ok(self.pasta(nome).ok_or("nome inválido")?.join(ARQUIVO))
    }

    /// Todas as pendências, mais velhas primeiro. Linha ilegível fica de fora sem mudar o id
    /// das seguintes.
    pub fn pendencias(&self, nome: &str) -> Vec<Pendencia> {
        let texto = self
            .arquivo_de_pendencias(nome)
            .and_then(|p| std::fs::read(p).map_err(|e| e.to_string()))
            .unwrap_or_default();
        let mut v: Vec<Pendencia> = Vec::new();
        for (i, l) in String::from_utf8_lossy(&texto).lines().enumerate() {
            match serde_json::from_str(l) {
                Ok(Entrada::Pedido {
                    autor,
                    pedido,
                    destrava,
                    em,
                }) => v.push(Pendencia {
                    id: i as u64 + 1,
                    autor,
                    pedido,
                    destrava,
                    em,
                    feito_em: None,
                }),
                Ok(Entrada::Feito { pendencia, em, .. }) => {
                    if let Some(p) = v.iter_mut().find(|p| p.id == pendencia) {
                        p.feito_em = Some(em);
                    }
                }
                Err(_) => {}
            }
        }
        v
    }

    /// Registra o que só a pessoa pode fazer, sem notificar ninguém. O mesmo pedido da mesma
    /// origem, ainda aberto, devolve o que já existe.
    pub fn pedir_a_pessoa(
        &self,
        nome: &str,
        autor: Autor,
        pedido: &str,
        destrava: &str,
    ) -> Result<Pendencia, String> {
        let arquivo = self.arquivo_de_pendencias(nome)?;
        let pedido = conferir("pedido", pedido, MAX_PEDIDO)?;
        let destrava = conferir("destrava", destrava, MAX_DESTRAVA)?;
        let _trava = registro::GRAVANDO.lock().unwrap_or_else(|e| e.into_inner());
        let repetida = self.pendencias(nome).into_iter().find(|p| {
            p.feito_em.is_none() && p.autor == autor && chave(&p.pedido) == chave(pedido)
        });
        if let Some(p) = repetida {
            return Ok(p);
        }
        let mut p = Pendencia {
            id: 0,
            autor,
            pedido: pedido.to_string(),
            destrava: destrava.to_string(),
            em: crate::agora(),
            feito_em: None,
        };
        let entrada = Entrada::Pedido {
            autor: p.autor.clone(),
            pedido: p.pedido.clone(),
            destrava: p.destrava.clone(),
            em: p.em.clone(),
        };
        let linha = serde_json::to_string(&entrada).map_err(|e| e.to_string())?;
        p.id = registro::acrescentar(&arquivo, &linha)?;
        Ok(p)
    }

    /// Marca uma pendência como feita. A que já estava feita volta como está.
    pub fn concluir_pendencia(
        &self,
        nome: &str,
        id: u64,
        autor: Autor,
    ) -> Result<Pendencia, String> {
        let arquivo = self.arquivo_de_pendencias(nome)?;
        let _trava = registro::GRAVANDO.lock().unwrap_or_else(|e| e.into_inner());
        let mut p = self
            .pendencias(nome)
            .into_iter()
            .find(|p| p.id == id)
            .ok_or_else(|| format!("não há a pendência #{id}"))?;
        if p.feito_em.is_some() {
            return Ok(p);
        }
        let em = crate::agora();
        let entrada = Entrada::Feito {
            pendencia: id,
            autor,
            em: em.clone(),
        };
        let linha = serde_json::to_string(&entrada).map_err(|e| e.to_string())?;
        registro::acrescentar(&arquivo, &linha)?;
        p.feito_em = Some(em);
        Ok(p)
    }
}

#[cfg(test)]
mod testes {
    use std::io::Write as _;

    use super::*;

    fn loja() -> (tempfile::TempDir, Loja) {
        let d = tempfile::tempdir().unwrap();
        let l = Loja::nova(d.path());
        l.gravar(&crate::tests::redacao()).unwrap();
        (d, l)
    }

    fn pedir(l: &Loja, tarefa: u64, pedido: &str) -> Pendencia {
        l.pedir_a_pessoa("redacao", Autor::Conversa { tarefa }, pedido, "o resto")
            .unwrap()
    }

    #[test]
    fn tres_conversas_registram_e_a_lista_sai_completa() {
        let (_d, l) = loja();
        pedir(&l, 1, "Aprovar o deploy");
        pedir(&l, 2, "Confirmar o pagamento");
        pedir(&l, 3, "Enviar o documento");
        let v = l.pendencias("redacao");
        let linhas: Vec<String> = v.iter().map(Pendencia::linha).collect();
        assert_eq!(linhas.len(), 3);
        assert!(linhas[0].starts_with("#1 conversa #1 "), "{linhas:?}");
        assert!(linhas[1].ends_with(": Confirmar o pagamento (destrava: o resto)"));
        assert_eq!(v[2].autor, Autor::Conversa { tarefa: 3 });
        assert!(v.iter().all(|p| p.feito_em.is_none()));
    }

    #[test]
    fn repetido_da_mesma_origem_nao_duplica_ate_ser_feito() {
        let (_d, l) = loja();
        let a = pedir(&l, 1, "Confirmar a operação");
        assert_eq!(pedir(&l, 1, " confirmar  a OPERACAO "), a);
        assert_eq!(pedir(&l, 2, "Confirmar a operação").id, 2);
        l.concluir_pendencia("redacao", a.id, Autor::Sistema)
            .unwrap();
        assert_eq!(pedir(&l, 1, "Confirmar a operação").id, 4);
    }

    #[test]
    fn concluir_marca_uma_vez_e_segue_na_lista() {
        let (_d, l) = loja();
        let a = pedir(&l, 1, "Aprovar o deploy");
        let feito = l
            .concluir_pendencia("redacao", a.id, Autor::Sistema)
            .unwrap();
        assert!(feito.feito_em.is_some());
        let de_novo = l
            .concluir_pendencia("redacao", a.id, Autor::Sistema)
            .unwrap();
        assert_eq!(de_novo, feito);
        assert_eq!(l.pendencias("redacao"), [feito]);
        assert!(l.concluir_pendencia("redacao", 99, Autor::Sistema).is_err());
    }

    #[test]
    fn linha_cortada_nao_perde_a_proxima() {
        let (d, l) = loja();
        pedir(&l, 1, "Aprovar o deploy");
        std::fs::OpenOptions::new()
            .append(true)
            .open(d.path().join("redacao").join(ARQUIVO))
            .unwrap()
            .write_all(b"lixo {")
            .unwrap();
        assert_eq!(pedir(&l, 2, "Confirmar o pagamento").id, 3);
        assert_eq!(l.pendencias("redacao").len(), 2);
    }

    #[test]
    fn recusa_o_que_nao_vale() {
        let (_d, l) = loja();
        let tenta = |nome: &str, pedido: &str, destrava: &str| {
            l.pedir_a_pessoa(nome, Autor::Coordenador, pedido, destrava)
        };
        assert!(tenta("nao-existe", "x", "y").is_err());
        assert!(tenta("redacao", " ", "y").is_err());
        assert!(tenta("redacao", "x", " ").is_err());
        assert!(tenta("redacao", &"á".repeat(MAX_PEDIDO), "y").is_ok());
        assert!(tenta("redacao", &"á".repeat(MAX_PEDIDO + 1), "y").is_err());
        assert!(tenta("redacao", "x", &"a".repeat(MAX_DESTRAVA + 1)).is_err());
    }
}
