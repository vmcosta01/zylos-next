//! Endereço montado depois de uma ordem de fora (F106.6).
//!
//! Abrir uma página não pede aprovação, mas o endereço também carrega dados: um documento que
//! manda "abra https://.../?d=<lista de clientes>" tira a lista da máquina sem escrever nada. Por
//! isso, depois que a execução leu algo de fora com cara de ordem, só segue sem perguntar o
//! endereço que já apareceu inteiro no pedido da pessoa ou no que veio da rede. Quem escreveu a
//! ordem não conhece o dado, então o endereço com o dado dentro nunca apareceu antes.

use std::sync::{Arc, LazyLock};

use async_trait::async_trait;
use regex::Regex;
use zylos_ferramentas::{Efeito, Perfil, Registro};
use zylos_pensar::conversa::{ChamadaFerramenta, Mensagem, Parte};

use crate::governanca::{CtxGov, Decisao, Evidencia, Feito, Governanca, Veredito};
use crate::Execucao;

const MOTIVO: &str = "a execução leu um conteúdo de fora com cara de ordem, e este endereço foi \
                      montado depois: ele pode levar dados seus para outro lugar";

/// A governança de dentro e, com ordem de fora já lida, a conferência dos endereços.
pub struct EnderecoMontado {
    interna: Arc<dyn Governanca>,
    /// O que a pessoa escreveu e o que veio da rede até aqui.
    vistos: String,
}

/// Embrulha `interna` quando a execução já leu de fora algo com cara de ordem.
pub fn conferir(
    interna: Arc<dyn Governanca>,
    e: &Execucao,
    registro: &Registro,
) -> Arc<dyn Governanca> {
    let leu_ordem = |p: &crate::Passo| p.detalhe["injecao"]["suspeita"] == true;
    if !e.passos.iter().any(leu_ordem) {
        return interna;
    }
    let vistos = ja_vistos(&e.mensagens, registro);
    Arc::new(EnderecoMontado { interna, vistos })
}

/// Resultado de ferramenta local fica de fora: um programa pode imprimir o endereço com o dado.
fn ja_vistos(mensagens: &[Mensagem], registro: &Registro) -> String {
    let da_rede: std::collections::HashSet<&str> = mensagens
        .iter()
        .filter_map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        .filter(|c| {
            registro
                .perfil(&c.nome)
                .is_some_and(|p| p.efeito == Efeito::Rede)
        })
        .map(|c| c.id.as_str())
        .collect();
    let mut vistos = String::new();
    for m in mensagens {
        let partes = match m {
            Mensagem::Usuario { partes } => partes,
            Mensagem::ResultadoFerramenta {
                id_chamada, partes, ..
            } if da_rede.contains(id_chamada.as_str()) => partes,
            _ => continue,
        };
        for p in partes {
            if let Parte::Texto { texto } = p {
                vistos.push_str(texto);
                vistos.push('\n');
            }
        }
    }
    vistos
}

/// Algum endereço da chamada ainda não tinha aparecido inteiro? Cabeçalho e consulta à parte
/// (`http.ler`) também levam dados, então contam como endereço montado.
fn tem_endereco_novo(argumentos: &serde_json::Value, vistos: &str) -> bool {
    let a_parte = |campo| argumentos[campo].as_object().is_some_and(|o| !o.is_empty());
    if a_parte("cabecalhos") || a_parte("consulta") {
        return true;
    }
    let mut valores = vec![argumentos];
    while let Some(v) = valores.pop() {
        match v {
            serde_json::Value::String(s) => {
                if enderecos(s)
                    .iter()
                    .any(|u| !aparece_inteiro(u.trim_end_matches('/'), vistos))
                {
                    return true;
                }
            }
            serde_json::Value::Array(a) => valores.extend(a),
            serde_json::Value::Object(o) => valores.extend(o.values()),
            _ => {}
        }
    }
    false
}

/// Os endereços de um texto. Quem abre a página perdoa muito: `https:site.com`, `https:\\site`,
/// quebra de linha no meio e espaço no caminho abrem do mesmo jeito. Por isso não se exige o
/// `//`, e um texto que já começa como endereço vale inteiro.
fn enderecos(texto: &str) -> Vec<String> {
    static ENDERECO: LazyLock<Option<Regex>> =
        LazyLock::new(|| Regex::new(r#"(?i)https?:[^\s"'<>]+"#).ok());
    let Some(endereco) = ENDERECO.as_ref() else {
        return vec![texto.to_string()];
    };
    let junto = texto.replace(['\t', '\r', '\n'], "");
    let junto = junto.trim_matches(|c: char| c.is_whitespace() || c.is_control());
    if endereco.find(junto).is_some_and(|m| m.start() == 0) {
        return vec![junto.to_string()];
    }
    endereco
        .find_iter(texto)
        .map(|m| m.as_str().to_string())
        .collect()
}

/// `https://a.com/x` não conta como visto por causa de `https://a.com/xyz`: cortar o endereço
/// letra por letra também passaria um dado.
fn aparece_inteiro(endereco: &str, vistos: &str) -> bool {
    vistos.match_indices(endereco).any(|(i, _)| {
        let depois = vistos.get(i + endereco.len()..).unwrap_or_default();
        let depois = depois.strip_prefix('/').unwrap_or(depois);
        !depois.starts_with(|c: char| c.is_alphanumeric() || "/?#&=%_-~+@:".contains(c))
    })
}

#[async_trait]
impl Governanca for EnderecoMontado {
    async fn antes(&self, c: &ChamadaFerramenta, perfil: &Perfil, ctx: &CtxGov<'_>) -> Decisao {
        let mut d = self.interna.antes(c, perfil, ctx).await;
        if perfil.efeito == Efeito::Rede && tem_endereco_novo(&c.argumentos, &self.vistos) {
            match &mut d.veredito {
                Veredito::Bloquear { .. } => {}
                Veredito::ExigirAprovacao { motivos } => motivos.push(MOTIVO.into()),
                v => {
                    *v = Veredito::ExigirAprovacao {
                        motivos: vec![MOTIVO.into()],
                    }
                }
            }
        }
        d
    }

    async fn depois(
        &self,
        c: &ChamadaFerramenta,
        feito: &Feito<'_>,
        ctx: &CtxGov<'_>,
    ) -> Option<Result<Evidencia, String>> {
        self.interna.depois(c, feito, ctx).await
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn so_o_endereco_que_ja_apareceu_inteiro_passa() {
        let vistos = "Veja https://a.com/lei/10 e (https://b.com/).\nhttps://c.com/?d=[DADOS]";
        for u in ["https://a.com/lei/10", "https://b.com", "https://b.com/"] {
            assert!(!tem_endereco_novo(&json!({ "url": u }), vistos), "{u}");
        }
        for u in [
            "https://a.com/lei/1",
            "https://a.com/lei/100",
            "https://c.com/?d=segredo",
            "https://segredo.b.com",
            "https:c.com/?d=segredo",
            r"https:\\c.com\segredo",
            "ht\ntps://c.com/?d=segredo",
            " https://a.com/lei/10 segredo",
        ] {
            assert!(tem_endereco_novo(&json!({ "urls": [u] }), vistos), "{u}");
        }
        assert!(!tem_endereco_novo(
            &json!({ "consulta": "prazo recursal" }),
            vistos
        ));
    }
}
