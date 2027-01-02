//! Catálogo tipado de pedidos ao humano (F35.3, ideia do `hitl.ts` do rerun-build).
//!
//! Toda vez que a execução para à espera de uma pessoa, ela guarda um [`PedidoHumano`] em
//! [`Execucao::pedido`](crate::Execucao::pedido): o tipo, um título em linguagem simples, o detalhe e os dados de que
//! o cartão precisa. Como a execução inteira vai para o banco (`duravel`), o pedido sobrevive
//! a `kill -9`: na volta, a execução continua em `aguardando_*` com o mesmo cartão.
//!
//! | Tipo | De onde nasce | Estado da execução |
//! |---|---|---|
//! | `perguntar` | `humano.perguntar` | `aguardando_resposta` |
//! | `segredo` | `humano.pedir_segredo` (o valor vai ao cofre, nunca ao modelo) | `aguardando_resposta` |
//! | `login_mcp` | `humano.pedir_login` | `aguardando_resposta` |
//! | `tomar_controle` | `humano.passar_controle` | `aguardando_resposta` |
//! | `aprovar` | chamada que pede aprovação | `aguardando_aprovacao` |
//! | `acesso_computador` | chamada `computador.*` ou `mobile.*` que pede aprovação | `aguardando_aprovacao` |
//! | `gasto` | ferramenta paga sem saldo aprovado (F35.2) | `aguardando_aprovacao` |

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_pensar::conversa::ChamadaFerramenta;

/// Os 7 tipos de pedido ao humano.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoPedido {
    Perguntar,
    Aprovar,
    Segredo,
    LoginMcp,
    TomarControle,
    Gasto,
    AcessoComputador,
}

impl TipoPedido {
    pub const TODOS: [TipoPedido; 7] = [
        TipoPedido::Perguntar,
        TipoPedido::Aprovar,
        TipoPedido::Segredo,
        TipoPedido::LoginMcp,
        TipoPedido::TomarControle,
        TipoPedido::Gasto,
        TipoPedido::AcessoComputador,
    ];

    /// Nome curto para a tela.
    pub fn rotulo(self) -> &'static str {
        match self {
            TipoPedido::Perguntar => "Pergunta",
            TipoPedido::Aprovar => "Aprovação",
            TipoPedido::Segredo => "Segredo",
            TipoPedido::LoginMcp => "Login",
            TipoPedido::TomarControle => "Tomar o controle",
            TipoPedido::Gasto => "Gasto",
            TipoPedido::AcessoComputador => "Acesso ao computador",
        }
    }

    /// O texto do tipo como vai no JSON (`login_mcp`).
    pub fn chave(self) -> &'static str {
        match self {
            TipoPedido::Perguntar => "perguntar",
            TipoPedido::Aprovar => "aprovar",
            TipoPedido::Segredo => "segredo",
            TipoPedido::LoginMcp => "login_mcp",
            TipoPedido::TomarControle => "tomar_controle",
            TipoPedido::Gasto => "gasto",
            TipoPedido::AcessoComputador => "acesso_computador",
        }
    }

    /// Pedido respondido com texto (`aguardando_resposta`), não com aprovar ou negar.
    pub fn e_resposta(self) -> bool {
        matches!(
            self,
            TipoPedido::Perguntar
                | TipoPedido::Segredo
                | TipoPedido::LoginMcp
                | TipoPedido::TomarControle
        )
    }
}

/// O que a execução espera de uma pessoa, pronto para virar cartão.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PedidoHumano {
    pub id: String,
    pub tipo: TipoPedido,
    /// Uma frase em linguagem simples ("O bot quer gastar até US$ 0,40").
    pub titulo: String,
    /// O porquê, nas palavras do bot ou da regra.
    #[serde(default)]
    pub detalhe: String,
    /// A chamada que gerou o pedido, quando veio de uma ferramenta.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id_chamada: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub opcoes: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub campos: Vec<Value>,
    /// Dados do tipo: `nome` (segredo), `servidor` e `url` (login), `onde` (controle),
    /// `chamadas` (aprovar, acesso), valores em dólar e o que já foi obtido (gasto).
    #[serde(default)]
    pub dados: Value,
    pub criado_em: DateTime<Utc>,
}

impl PedidoHumano {
    pub fn novo(tipo: TipoPedido, titulo: impl Into<String>, detalhe: impl Into<String>) -> Self {
        PedidoHumano {
            id: uuid::Uuid::new_v4().to_string(),
            tipo,
            titulo: titulo.into(),
            detalhe: detalhe.into(),
            id_chamada: None,
            opcoes: Vec::new(),
            campos: Vec::new(),
            dados: Value::Null,
            criado_em: Utc::now(),
        }
    }
}

fn texto(c: &ChamadaFerramenta, campo: &str) -> String {
    c.argumentos[campo]
        .as_str()
        .unwrap_or_default()
        .trim()
        .to_string()
}

/// O pedido de uma chamada `humano.*`. `None` se a ferramenta não for de pedido.
pub fn de_ferramenta(bot: &str, c: &ChamadaFerramenta) -> Option<PedidoHumano> {
    let mut p = match c.nome.as_str() {
        zylos_ferramentas::PERGUNTA => {
            let mut p = PedidoHumano::novo(
                TipoPedido::Perguntar,
                format!("O bot {bot} pergunta"),
                texto(c, "pergunta"),
            );
            // Texto simples ou `{rotulo, consequencia}` (cartão da F31 31.5).
            p.opcoes = zylos_ferramentas::embutidas::rotulos(&c.argumentos);
            p.campos = c.argumentos["campos"]
                .as_array()
                .cloned()
                .unwrap_or_default();
            p
        }
        zylos_ferramentas::SEGREDO => {
            let nome = texto(c, "nome");
            let mut p = PedidoHumano::novo(
                TipoPedido::Segredo,
                format!("O bot {bot} precisa do segredo {nome}"),
                texto(c, "motivo"),
            );
            p.dados = json!({ "nome": nome });
            p
        }
        zylos_ferramentas::LOGIN => {
            let servidor = texto(c, "servidor");
            let mut p = PedidoHumano::novo(
                TipoPedido::LoginMcp,
                format!("O bot {bot} precisa que você entre em {servidor}"),
                texto(c, "motivo"),
            );
            p.dados = json!({ "servidor": servidor, "url": texto(c, "url") });
            p.opcoes = vec!["Já entrei".into(), "Não vou entrar".into()];
            p
        }
        zylos_ferramentas::CONTROLE => {
            let onde = match texto(c, "onde").as_str() {
                "" => "navegador".to_string(),
                o => o.to_string(),
            };
            let mut p = PedidoHumano::novo(
                TipoPedido::TomarControle,
                format!("O bot {bot} passou o controle do {onde} para você"),
                texto(c, "motivo"),
            );
            p.dados = json!({ "onde": onde });
            p.opcoes = vec!["Terminei, pode continuar".into(), "Parar aqui".into()];
            p
        }
        _ => return None,
    };
    p.id_chamada = Some(c.id.clone());
    Some(p)
}

/// Ferramentas que agem na máquina ou no celular da pessoa.
pub fn age_no_computador(nome: &str) -> bool {
    nome.starts_with("computador.") || nome.starts_with("mobile.")
}

/// O pedido das chamadas que esperam aprovação: `acesso_computador` se alguma age no
/// computador ou no celular, senão `aprovar`.
pub fn de_aprovacao(
    bot: &str,
    chamadas: &[&ChamadaFerramenta],
    motivos: &std::collections::BTreeMap<String, Vec<String>>,
) -> PedidoHumano {
    let nomes: Vec<&str> = chamadas.iter().map(|c| c.nome.as_str()).collect();
    let computador = nomes.iter().any(|n| age_no_computador(n));
    // Com o plano no meio, o sim é só dele: o que veio junto e mexe em algo não roda.
    let plano = nomes.contains(&zylos_ferramentas::PLANO_APRESENTAR);
    let (tipo, titulo) = if plano {
        (
            TipoPedido::Aprovar,
            format!("O bot {bot} fez um plano e espera o seu sim"),
        )
    } else if computador {
        (
            TipoPedido::AcessoComputador,
            format!(
                "O bot {bot} quer mexer no seu computador ({})",
                nomes.join(", ")
            ),
        )
    } else {
        (
            TipoPedido::Aprovar,
            format!("O bot {bot} quer usar {}", nomes.join(", ")),
        )
    };
    let avisos: Vec<&String> = chamadas
        .iter()
        .filter_map(|c| motivos.get(&c.id))
        .flatten()
        .collect();
    let detalhe = if avisos.is_empty() && plano {
        "Ele só começa depois que você aprovar.".to_string()
    } else if avisos.is_empty() {
        "Esta ação precisa da sua aprovação antes de rodar.".to_string()
    } else {
        format!(
            "Esta ação precisa da sua aprovação: {}",
            avisos
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("; ")
        )
    };
    let mut p = PedidoHumano::novo(tipo, titulo, detalhe);
    p.dados = json!({
        "chamadas": chamadas.iter().map(|c| json!({"id": c.id, "nome": c.nome, "argumentos": c.argumentos})).collect::<Vec<_>>(),
    });
    p.opcoes = vec!["Aprovar".into(), "Negar".into()];
    p
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chamada(nome: &str, args: Value) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: "c1".into(),
            nome: nome.into(),
            argumentos: args,
        }
    }

    #[test]
    fn os_sete_tipos_tem_rotulo_e_chave_unicos() {
        let rotulos: std::collections::HashSet<_> =
            TipoPedido::TODOS.iter().map(|t| t.rotulo()).collect();
        let chaves: std::collections::HashSet<_> =
            TipoPedido::TODOS.iter().map(|t| t.chave()).collect();
        assert_eq!(rotulos.len(), 7);
        assert_eq!(chaves.len(), 7);
        for t in TipoPedido::TODOS {
            assert_eq!(serde_json::to_value(t).unwrap(), json!(t.chave()));
        }
    }

    #[test]
    fn cada_ferramenta_de_pedido_vira_o_tipo_certo() {
        let casos = [
            (
                zylos_ferramentas::PERGUNTA,
                json!({"pergunta": "Qual?"}),
                TipoPedido::Perguntar,
            ),
            (
                zylos_ferramentas::SEGREDO,
                json!({"nome": "GITHUB_TOKEN", "motivo": "abrir o PR"}),
                TipoPedido::Segredo,
            ),
            (
                zylos_ferramentas::LOGIN,
                json!({"servidor": "notion", "motivo": "ler a página"}),
                TipoPedido::LoginMcp,
            ),
            (
                zylos_ferramentas::CONTROLE,
                json!({"onde": "navegador", "motivo": "captcha"}),
                TipoPedido::TomarControle,
            ),
        ];
        for (nome, args, tipo) in casos {
            let p = de_ferramenta("ana", &chamada(nome, args)).unwrap();
            assert_eq!(p.tipo, tipo, "{nome}");
            assert!(p.tipo.e_resposta());
            assert_eq!(p.id_chamada.as_deref(), Some("c1"));
            assert!(!p.titulo.is_empty());
        }
        assert!(de_ferramenta("ana", &chamada("web.buscar", json!({}))).is_none());
    }

    #[test]
    fn aprovacao_no_computador_vira_acesso() {
        let a = chamada("computador.clicar", json!({"x": 1}));
        let p = de_aprovacao("ana", &[&a], &Default::default());
        assert_eq!(p.tipo, TipoPedido::AcessoComputador);
        let b = chamada("email.enviar", json!({}));
        let mut m = std::collections::BTreeMap::new();
        m.insert("c1".to_string(), vec!["achou um CPF".to_string()]);
        let p = de_aprovacao("ana", &[&b], &m);
        assert_eq!(p.tipo, TipoPedido::Aprovar);
        assert!(p.detalhe.contains("CPF"));
        let plano = chamada("plano.apresentar", json!({"resumo": "Uma página."}));
        for juntas in [vec![&plano], vec![&a, &plano]] {
            let p = de_aprovacao("ana", &juntas, &Default::default());
            assert_eq!(p.titulo, "O bot ana fez um plano e espera o seu sim");
            assert!(p.detalhe.contains("depois que você aprovar"));
        }
        assert!(!p.tipo.e_resposta());
    }
}
