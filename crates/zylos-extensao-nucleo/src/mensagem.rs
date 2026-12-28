//! Mensagens entre o painel, a ponte e o gateway.

use serde::{Deserialize, Serialize};

/// Maior tamanho, em bytes UTF-8, do texto de uma [`DaPonte::Parte`].
///
/// O navegador aceita até 1 MiB por mensagem, e um byte vira até 6 no JSON (`\u0001`): com
/// este teto a mensagem pronta sempre cabe.
pub const MAX_PARTE: usize = 170 * 1024;

/// Mensagem enviada pelo painel para a ponte.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum DoPainel {
    /// Primeira mensagem do painel, com a versão da extensão.
    Ola { versao: String },
    /// Pedido de uma rota do gateway.
    Pedir {
        /// Identificador do pedido, para casar com a resposta.
        id: u64,
        /// Método HTTP do pedido.
        metodo: Metodo,
        /// Caminho completo da rota, como `/api/v1/bots`.
        rota: String,
        /// Corpo JSON do pedido, se houver.
        corpo: Option<serde_json::Value>,
    },
    /// Cancela um pedido ainda em andamento.
    Cancelar { id: u64 },
}

/// Método HTTP aceito pela extensão.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Metodo {
    /// Leitura, sem efeito colateral.
    #[serde(rename = "GET")]
    Get,
    /// Escrita, com efeito colateral.
    #[serde(rename = "POST")]
    Post,
}

/// Mensagem enviada pela ponte para o painel.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum DaPonte {
    /// Situação atual da ligação da extensão.
    Situacao { situacao: Situacao },
    /// Começo de uma resposta, com o status HTTP.
    Inicio { id: u64, status: u16 },
    /// Pedaço do corpo da resposta, em ordem.
    Parte { id: u64, texto: String },
    /// Fim de uma resposta.
    Fim { id: u64 },
    /// Erro, em frase em português para a pessoa.
    Falha { id: Option<u64>, erro: String },
}

/// Situação da ligação da extensão com o gateway.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Situacao {
    /// Extensão desligada.
    Desligado,
    /// Aguardando a pessoa aceitar a ligação.
    EsperandoSim,
    /// Ligação recusada pela pessoa.
    Recusada,
    /// Arquivo da extensão alterado depois da aceitação.
    ArquivoAlterado,
    /// Ligação ativa.
    Ligada,
}

/// Quebra `texto` em [`DaPonte::Parte`]s em ordem, cada uma com até [`MAX_PARTE`] bytes e sem
/// cortar caractere. Texto vazio dá lista vazia.
pub fn quebrar(id: u64, texto: &str) -> Vec<DaPonte> {
    let mut partes = Vec::new();
    let mut resto = texto;
    while !resto.is_empty() {
        let mut fim = resto.len().min(MAX_PARTE);
        while !resto.is_char_boundary(fim) {
            fim -= 1;
        }
        let (parte, depois) = resto.split_at(fim);
        partes.push(DaPonte::Parte {
            id,
            texto: parte.to_owned(),
        });
        resto = depois;
    }
    partes
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O texto de volta, conferindo o tamanho do JSON de cada parte.
    fn juntar(partes: &[DaPonte]) -> String {
        partes
            .iter()
            .map(|p| {
                assert!(serde_json::to_vec(p).unwrap().len() < 1024 * 1024);
                match p {
                    DaPonte::Parte { id: 5, texto } => texto.as_str(),
                    outra => panic!("não é parte do pedido 5: {outra:?}"),
                }
            })
            .collect()
    }

    #[test]
    fn quebra_cabe_no_navegador_e_junta_de_volta() {
        assert!(quebrar(5, "").is_empty());
        for texto in [
            "olá".to_owned(),
            "a".repeat(MAX_PARTE + 1),
            format!("a{}", "é".repeat(MAX_PARTE)),
            "\u{0001}".repeat(MAX_PARTE * 2),
        ] {
            assert_eq!(juntar(&quebrar(5, &texto)), texto);
        }
    }

    #[test]
    fn serializa_do_painel_com_tag_tipo() {
        let json = serde_json::to_string(&DoPainel::Ola {
            versao: "1.0".to_owned(),
        })
        .unwrap();
        assert_eq!(json, r#"{"tipo":"ola","versao":"1.0"}"#);
    }

    #[test]
    fn serializa_pedir_com_metodo_maiusculo() {
        let json = serde_json::to_string(&DoPainel::Pedir {
            id: 4,
            metodo: Metodo::Get,
            rota: "/api/v1/bots".to_owned(),
            corpo: None,
        })
        .unwrap();
        assert_eq!(
            json,
            r#"{"tipo":"pedir","id":4,"metodo":"GET","rota":"/api/v1/bots","corpo":null}"#
        );
    }

    #[test]
    fn desserializa_da_ponte() {
        let mensagem: DaPonte =
            serde_json::from_str(r#"{"tipo":"parte","id":1,"texto":"oi"}"#).unwrap();
        assert_eq!(
            mensagem,
            DaPonte::Parte {
                id: 1,
                texto: "oi".to_owned()
            }
        );
    }

    #[test]
    fn situacao_serializa_em_snake_case() {
        assert_eq!(
            serde_json::to_string(&Situacao::ArquivoAlterado).unwrap(),
            r#""arquivo_alterado""#
        );
    }
}
