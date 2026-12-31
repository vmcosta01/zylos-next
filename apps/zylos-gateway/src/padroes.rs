//! Padrões de modelo e de raciocínio por canal, por projeto e do tenant inteiro (F39.39), com a
//! recusa do que não daria certo já na hora de salvar (F39.40).

use std::collections::BTreeMap;
use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use zylos_agente::origem_escolha::{Camada, Candidato};
use zylos_agente::EscolhaModelo;
use zylos_pensar::bots::Bot;
use zylos_pensar::raciocinio::NivelRaciocinio;

/// O padrão de uma camada.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Padrao {
    /// `provedor/modelo`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) modelo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub(crate) raciocinio: Option<NivelRaciocinio>,
}

impl Padrao {
    pub(crate) fn vazio(&self) -> bool {
        self.modelo.is_none() && self.raciocinio.is_none()
    }
}

/// Os padrões de um tenant.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Padroes {
    #[serde(default, skip_serializing_if = "Padrao::vazio")]
    pub(crate) global: Padrao,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) projeto: BTreeMap<String, Padrao>,
    /// `telegram` (todas as conversas do canal) ou `telegram:123` (uma só, que ganha).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub(crate) canal: BTreeMap<String, Padrao>,
}

/// `provedor/modelo` sem o provedor.
pub(crate) fn so_o_modelo(alvo: &str) -> &str {
    alvo.split_once('/').map_or(alvo, |(_, m)| m).trim()
}

fn caminho(tenant: &str) -> PathBuf {
    let raiz = crate::dados::caminho("padroes");
    crate::identidade::raiz_do_tenant(&raiz, tenant).join("padroes.json")
}

/// Os padrões do tenant; sem arquivo, nenhum.
pub(crate) fn ler(tenant: &str) -> Result<Padroes, String> {
    let arquivo = caminho(tenant);
    match std::fs::read_to_string(&arquivo) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| format!("padroes.json mal feito: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Padroes::default()),
        Err(e) => Err(format!("não li padroes.json: {e}")),
    }
}

/// Muda os padrões do tenant. Uma mudança por vez: duas juntas não se apagam.
pub(crate) fn mudar(tenant: &str, f: impl FnOnce(&mut Padroes)) -> Result<Padroes, String> {
    static TRAVA: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _g = TRAVA.lock().unwrap_or_else(|e| e.into_inner());
    let mut p = ler(tenant)?;
    f(&mut p);
    let arquivo = caminho(tenant);
    if let Some(pasta) = arquivo.parent() {
        std::fs::create_dir_all(pasta).map_err(|e| format!("não criei a pasta: {e}"))?;
    }
    let texto = serde_json::to_vec_pretty(&p).map_err(|e| e.to_string())?;
    zylos_pensar::escrita_segura::gravar_atomico(&arquivo, &texto, 3)
        .map_err(|e| format!("não gravei padroes.json: {e}"))?;
    Ok(p)
}

/// Canal e id de uma conversa de canal: `canal:id`, ou a chave do webhook
/// `webhook/{canal}/{bot}:{id}` (partes codificadas), que volta ao nome do canal do webhook
/// para valer o padrão salvo para `{canal}:{id}` e para o canal.
fn canal_e_id(conversa: &str) -> Option<(String, String)> {
    let Some(resto) = conversa.strip_prefix("webhook/") else {
        let (canal, id) = conversa.split_once(':')?;
        return Some((canal.to_string(), id.to_string()));
    };
    let decodificar = |t: &str| {
        url::form_urlencoded::parse(t.as_bytes())
            .next()
            .map(|(k, _)| k.into_owned())
    };
    let (canal, resto) = resto.split_once('/')?;
    let (_bot, id) = resto.split_once(':')?;
    let canal = crate::canais_api::canal_do_webhook(&decodificar(canal)?);
    Some((canal, decodificar(id)?))
}

impl Padroes {
    /// As camadas que valem para uma execução, da mais específica para o global.
    fn camadas(
        &self,
        projeto: Option<&str>,
        conversa: Option<&str>,
    ) -> Vec<(Camada, String, &Padrao)> {
        let mut saem = Vec::new();
        // A conversa de um canal é `canal:id`; a do webhook tem chave própria (F34.15).
        if let Some((canal, id)) = conversa.and_then(canal_e_id) {
            for chave in [format!("{canal}:{id}"), canal] {
                if let Some((chave, p)) = self.canal.get_key_value(&chave) {
                    saem.push((Camada::Canal, format!("canal {chave}"), p));
                }
            }
        }
        if let Some((nome, p)) = projeto.and_then(|n| self.projeto.get_key_value(n)) {
            saem.push((Camada::Projeto, format!("projeto {nome}"), p));
        }
        saem.push((Camada::Padrao, "padrão global".into(), &self.global));
        saem
    }

    /// Os candidatos de modelo e de raciocínio, para mostrar de onde veio cada valor.
    pub(crate) fn candidatos(
        &self,
        projeto: Option<&str>,
        conversa: Option<&str>,
    ) -> (Vec<Candidato>, Vec<Candidato>) {
        let camadas = self.camadas(projeto, conversa);
        let de = |valor: fn(&Padrao) -> Option<String>| {
            camadas
                .iter()
                .filter_map(|(camada, fonte, p)| {
                    Some(Candidato {
                        camada: *camada,
                        fonte: fonte.clone(),
                        valor: valor(p)?,
                    })
                })
                .collect()
        };
        (
            de(|p| p.modelo.clone()),
            de(|p| p.raciocinio.map(|n| n.chave().to_string())),
        )
    }

    /// Põe na escolha o que ela não diz. O do canal e o do projeto ganham do bot; o global só
    /// vale para o bot que não diz o dele. `modelo_fixo`: a conversa já tem modelo próprio.
    pub(crate) fn completar(
        &self,
        escolha: &mut EscolhaModelo,
        bot: Option<&Bot>,
        projeto: Option<&str>,
        conversa: Option<&str>,
        modelo_fixo: bool,
    ) {
        let bot_tem_modelo = bot.is_none_or(|b| b.modelo.is_some());
        let bot_tem_nivel = bot.is_none_or(|b| b.agente.modelos.raciocinio.is_some());
        for (camada, _, p) in self.camadas(projeto, conversa) {
            let global = camada == Camada::Padrao;
            if escolha.modelo.is_none() && !modelo_fixo && !(global && bot_tem_modelo) {
                escolha.modelo.clone_from(&p.modelo);
            }
            if escolha.raciocinio.is_none() && !(global && bot_tem_nivel) {
                escolha.raciocinio = p.raciocinio;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn padrao(modelo: &str, raciocinio: Option<NivelRaciocinio>) -> Padrao {
        Padrao {
            modelo: Some(modelo.into()),
            raciocinio,
        }
    }

    fn exemplo() -> Padroes {
        Padroes {
            global: padrao("p/global", Some(NivelRaciocinio::Baixo)),
            projeto: [("site".to_string(), padrao("p/projeto", None))].into(),
            canal: [
                ("telegram".to_string(), padrao("p/canal", None)),
                ("telegram:7".to_string(), padrao("p/conversa", None)),
            ]
            .into(),
        }
    }

    fn bot(modelo: Option<&str>) -> Bot {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join("ana");
        std::fs::create_dir_all(&pasta).unwrap();
        let modelo = modelo.map_or(String::new(), |m| format!("modelo = \"{m}\"\n"));
        std::fs::write(
            pasta.join("bot.toml"),
            format!("provedor = \"p\"\n{modelo}"),
        )
        .unwrap();
        std::fs::write(pasta.join("ALMA.md"), "Ana.").unwrap();
        zylos_pensar::bots::carregar(d.path(), "ana").unwrap()
    }

    #[test]
    fn o_mais_especifico_ganha_e_o_global_so_cobre_o_bot_sem_modelo() {
        let p = exemplo();
        let modelo = |bot: &Bot, projeto, conversa, fixo| {
            let mut e = EscolhaModelo::default();
            p.completar(&mut e, Some(bot), projeto, conversa, fixo);
            e.modelo
        };
        let (com, sem) = (bot(Some("do-bot")), bot(None));
        let site = Some("site");
        for (veio, esperado) in [
            (
                modelo(&com, site, Some("telegram:7"), false),
                Some("p/conversa"),
            ),
            (
                modelo(&com, site, Some("telegram:8"), false),
                Some("p/canal"),
            ),
            (modelo(&com, site, None, false), Some("p/projeto")),
            // Webhook com chave própria: vale o padrão salvo para `canal:id`.
            (
                modelo(&com, site, Some("webhook/telegram/calc:7"), false),
                Some("p/projeto"),
            ),
            // Conversa do cockpit: o id não é de canal.
            (modelo(&com, None, Some("telegram"), false), None),
            (modelo(&com, None, None, false), None),
            (modelo(&sem, None, None, false), Some("p/global")),
            (modelo(&sem, site, None, true), None),
        ] {
            assert_eq!(veio.as_deref(), esperado);
        }
        // O que a pessoa escolheu no pedido fica.
        let mut e = EscolhaModelo {
            modelo: Some("p/pedido".into()),
            ..Default::default()
        };
        p.completar(&mut e, Some(&sem), site, None, false);
        assert_eq!(e.modelo.as_deref(), Some("p/pedido"));
        assert_eq!(e.raciocinio, Some(NivelRaciocinio::Baixo));
    }

    #[test]
    fn mostra_as_camadas_na_ordem() {
        let (modelos, niveis) = exemplo().candidatos(Some("site"), Some("telegram:7"));
        let valores: Vec<_> = modelos.iter().map(|c| c.valor.as_str()).collect();
        assert_eq!(valores, ["p/conversa", "p/canal", "p/projeto", "p/global"]);
        assert_eq!(niveis[0].valor, "baixo");
    }
}
