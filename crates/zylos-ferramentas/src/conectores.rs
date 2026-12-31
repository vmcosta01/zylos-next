//! Conectores (85.11): o catálogo de serviços prontos para ligar e o tipo de cada ação deles.
//!
//! Toda ação de um servidor MCP lê, escreve ou apaga. O tipo sai, nesta ordem, do que a pessoa
//! escreveu no `mcp.toml`, do nome e da dica `destructiveHint`, do efeito geral do servidor e, só
//! nos servidores de confiança, da dica `readOnlyHint`. O que sobra é escrita externa, que pede
//! aprovação. A ideia do tipo por ação vem do oomol-lab/open-connector (Apache-2.0 modificada).

use std::collections::BTreeMap;
use std::sync::LazyLock;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::mcp::ConfigServidor;
use crate::Efeito;

/// Em `sempre_aprovar`: toda ação que não é só leitura.
pub(crate) const TUDO_QUE_MUDA: &str = "*";

/// Palavras que, no nome de uma ação, indicam que ela apaga ou move dinheiro.
const PALAVRAS_SEM_VOLTA: [&str; 21] = [
    "delete",
    "remove",
    "destroy",
    "purge",
    "drop",
    "erase",
    "trash",
    "wipe",
    "refund",
    "pay",
    "transfer",
    "buy",
    "purchase",
    "apagar",
    "excluir",
    "deletar",
    "remover",
    "pagar",
    "transferir",
    "comprar",
    "estornar",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoAcao {
    Le,
    Escreve,
    /// Não dá para desfazer: apagar, pagar, publicar.
    Apaga,
}

impl From<Efeito> for TipoAcao {
    fn from(efeito: Efeito) -> Self {
        match efeito {
            Efeito::Leitura | Efeito::Rede => TipoAcao::Le,
            Efeito::EscritaLocal | Efeito::EscritaExterna => TipoAcao::Escreve,
            Efeito::Irreversivel => TipoAcao::Apaga,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Classificacao {
    pub efeito: Efeito,
    /// Nem `[aprovacao] nunca` nem modo algum dispensam o sim da pessoa.
    pub sempre_aprovar: bool,
}

/// `deleteItem`, `delete-item` e `HTTPDelete` viram palavras em minúsculas.
fn palavras(nome: &str) -> Vec<String> {
    let letras: Vec<char> = nome.chars().collect();
    let mut todas = Vec::new();
    let mut atual = String::new();
    for (i, c) in letras.iter().enumerate() {
        let antes_minuscula = i > 0 && !letras[i - 1].is_uppercase();
        let depois_minuscula = letras.get(i + 1).is_some_and(|d| d.is_lowercase());
        let comeca_palavra = c.is_uppercase() && (antes_minuscula || depois_minuscula);
        if (comeca_palavra || !c.is_alphanumeric()) && !atual.is_empty() {
            todas.push(std::mem::take(&mut atual));
        }
        if c.is_alphanumeric() {
            atual.extend(c.to_lowercase());
        }
    }
    if !atual.is_empty() {
        todas.push(atual);
    }
    todas
}

fn dica(anotacoes: Option<&Value>, nome: &str) -> bool {
    anotacoes
        .and_then(|a| a.get(nome))
        .and_then(Value::as_bool)
        .unwrap_or(false)
}

/// A ação apaga ou move dinheiro, pelo que o servidor diz dela ou pelo nome.
pub fn parece_apagar(nome: &str, anotacoes: Option<&Value>) -> bool {
    dica(anotacoes, "destructiveHint")
        || palavras(nome)
            .iter()
            .any(|p| PALAVRAS_SEM_VOLTA.contains(&p.as_str()))
}

/// O efeito de uma ação de um servidor MCP e se ela sempre pede aprovação.
pub fn classificar(cfg: &ConfigServidor, nome: &str, anotacoes: Option<&Value>) -> Classificacao {
    let escrito = cfg.efeitos.get(nome).copied();
    let sem_volta = parece_apagar(nome, anotacoes).then_some(Efeito::Irreversivel);
    let so_le = cfg.confiar_leitura && dica(anotacoes, "readOnlyHint");
    let efeito = escrito
        .or(sem_volta)
        .or(cfg.efeito)
        .or(so_le.then_some(Efeito::Rede))
        .unwrap_or(Efeito::EscritaExterna);
    let tipo = TipoAcao::from(efeito);
    let na_lista = cfg
        .sempre_aprovar
        .iter()
        .any(|s| s == nome || (tipo != TipoAcao::Le && s == TUDO_QUE_MUDA));
    Classificacao {
        efeito,
        sempre_aprovar: tipo == TipoAcao::Apaga || na_lista,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Area {
    Trabalho,
    VidaPessoal,
    Programacao,
    ImagemVideo,
}

/// Um serviço do catálogo.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Conector {
    pub id: String,
    pub nome: String,
    pub area: Area,
    pub para_que: String,
    pub para_que_en: String,
    pub custo: String,
    pub custo_en: String,
    pub url: String,
    #[serde(default = "sim")]
    pub login: bool,
    /// Vazio = os que o servidor anuncia.
    #[serde(default)]
    pub escopos: Vec<String>,
    #[serde(default)]
    pub efeitos: BTreeMap<String, Efeito>,
    #[serde(default)]
    pub sempre_aprovar: Vec<String>,
    /// Serviço que uma ferramenta do próprio zylos usa, sem servidor MCP.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub direto: Option<Direto>,
}

/// O login de um serviço sem servidor MCP.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Direto {
    /// A ferramenta que usa o login.
    pub ferramenta: String,
    pub autorizacao: String,
    pub token: String,
    /// O cliente OAuth da pessoa: o JSON que ela baixou do serviço, ou `cofre:NOME`.
    pub cliente: String,
    /// O que falta fazer quando o cliente não está lá.
    pub guia: String,
    #[serde(default)]
    pub extras: BTreeMap<String, String>,
}

fn sim() -> bool {
    true
}

impl Conector {
    /// O servidor que entra no `mcp.toml` quando a pessoa conecta o serviço.
    pub fn servidor(&self) -> ConfigServidor {
        ConfigServidor {
            nome: self.id.clone(),
            url: Some(self.url.clone()),
            efeitos: self.efeitos.clone(),
            ligado: true,
            oauth_escopos: self.escopos.clone(),
            sempre_aprovar: self.sempre_aprovar.clone(),
            confiar_leitura: true,
            ..Default::default()
        }
    }
}

#[derive(Deserialize)]
struct ArquivoCatalogo {
    conector: Vec<Conector>,
}

static CATALOGO: LazyLock<Vec<Conector>> = LazyLock::new(|| {
    toml::from_str::<ArquivoCatalogo>(include_str!("presets/conectores.toml"))
        .expect("presets/conectores.toml vai dentro do programa e os testes o conferem")
        .conector
});

pub fn catalogo() -> &'static [Conector] {
    &CATALOGO
}

pub fn achar(id: &str) -> Option<&'static Conector> {
    catalogo().iter().find(|c| c.id == id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn acao_que_apaga_e_reconhecida_pelo_nome_ou_pela_dica() {
        for nome in [
            "delete-item",
            "deleteItem",
            "HTTPDelete",
            "notas.apagar",
            "create_refund",
        ] {
            assert!(parece_apagar(nome, None), "{nome}");
        }
        for nome in ["get_item", "payload_info", "undeleted", "list_dropdowns"] {
            assert!(!parece_apagar(nome, None), "{nome}");
        }
        assert!(parece_apagar(
            "update",
            Some(&json!({"destructiveHint": true}))
        ));
    }

    #[test]
    fn apagar_sempre_pede_mesmo_com_servidor_de_leitura() {
        let cfg = ConfigServidor {
            efeito: Some(Efeito::Leitura),
            confiar_leitura: true,
            ..Default::default()
        };
        let c = classificar(&cfg, "delete_page", Some(&json!({"readOnlyHint": true})));
        assert_eq!(c.efeito, Efeito::Irreversivel);
        assert!(c.sempre_aprovar);
    }

    #[test]
    fn o_que_a_pessoa_escreveu_vale() {
        let cfg = ConfigServidor {
            efeitos: [("remove_filter".to_string(), Efeito::Leitura)].into(),
            ..Default::default()
        };
        let c = classificar(&cfg, "remove_filter", None);
        assert_eq!(c.efeito, Efeito::Leitura);
        assert!(!c.sempre_aprovar);
    }

    #[test]
    fn irreversivel_escrito_a_mao_tambem_pede_sempre() {
        let cfg = ConfigServidor {
            efeito: Some(Efeito::Irreversivel),
            ..Default::default()
        };
        assert!(classificar(&cfg, "publicar", None).sempre_aprovar);
    }

    #[test]
    fn leitura_so_vale_de_servidor_de_confianca() {
        let dica = json!({"readOnlyHint": true});
        let mut cfg = ConfigServidor::default();
        assert_eq!(
            classificar(&cfg, "search", Some(&dica)).efeito,
            Efeito::EscritaExterna
        );
        cfg.confiar_leitura = true;
        assert_eq!(
            classificar(&cfg, "search", Some(&dica)).efeito,
            Efeito::Rede
        );
        assert_eq!(
            classificar(&cfg, "search", None).efeito,
            Efeito::EscritaExterna,
            "sem a dica, pede aprovação"
        );
    }

    #[test]
    fn asterisco_obriga_o_sim_em_tudo_que_muda() {
        let cfg = ConfigServidor {
            confiar_leitura: true,
            sempre_aprovar: vec!["*".into()],
            ..Default::default()
        };
        assert!(classificar(&cfg, "create_document", None).sempre_aprovar);
        let leitura = classificar(&cfg, "list", Some(&json!({"readOnlyHint": true})));
        assert!(!leitura.sempre_aprovar);
    }

    /// 93.18: o Penpot apaga pela mesma ação que lê, e nada no nome avisa.
    #[test]
    fn penpot_le_direto_e_pede_o_sim_no_que_pode_apagar() {
        let cfg = achar("penpot").unwrap().servidor();
        let ler = classificar(&cfg, "export_shape", None);
        assert_eq!((ler.efeito, ler.sempre_aprovar), (Efeito::Rede, false));
        let codigo = classificar(&cfg, "execute_code", Some(&json!({"readOnlyHint": true})));
        assert!(codigo.sempre_aprovar);
    }

    #[test]
    fn catalogo_tem_ids_unicos_e_vira_mcp_toml_valido() {
        let mut ids = std::collections::HashSet::new();
        for c in catalogo() {
            assert!(ids.insert(&c.id), "id repetido: {}", c.id);
            assert!(c.url.starts_with("https://"), "{}", c.id);
            let arquivo = crate::mcp::ArquivoMcp {
                servidores: vec![c.servidor()],
                ..Default::default()
            };
            let texto = toml::to_string(&arquivo).unwrap();
            assert_eq!(crate::mcp::ArquivoMcp::de_toml(&texto).unwrap(), arquivo);
        }
        assert_eq!(achar("autentique").unwrap().nome, "Autentique");
        assert!(achar("nao_existe").is_none());
    }
}
