//! `casa.*` (93.8): a casa pelo Home Assistant da pessoa.
//!
//! O que pode abrir a casa (fechadura, portão, alarme e o que mexe neles por dentro) só anda por
//! `casa.acesso`, que pede o sim a cada uso. O resto pode ganhar um sim que vale para a conversa.

use std::sync::Arc;

use async_trait::async_trait;
use reqwest::Method;
use serde_json::{json, Value};

use crate::conta::{chave, rede_do_servico, Conta};
use crate::http::{Corpo, OpcoesHttp, Pedido};
use crate::normaliza::normalizar;
use crate::{Cancelamento, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_LISTA: usize = 100;

/// (tipos, ação, como a pessoa lê, serviço do Home Assistant). O que não está aqui não se faz.
const ACOES: &[(&[&str], &str, &str, &str)] = &[
    (
        &[
            "light",
            "switch",
            "fan",
            "input_boolean",
            "climate",
            "siren",
            "scene",
        ],
        "ligar",
        "Ligar",
        "turn_on",
    ),
    (
        &[
            "light",
            "switch",
            "fan",
            "input_boolean",
            "climate",
            "siren",
        ],
        "desligar",
        "Desligar",
        "turn_off",
    ),
    (
        &["climate"],
        "temperatura",
        "Mudar a temperatura de",
        "set_temperature",
    ),
    (&["media_player"], "tocar", "Tocar em", "media_play"),
    (&["media_player"], "pausar", "Pausar", "media_pause"),
    (
        &["media_player"],
        "volume",
        "Mudar o volume de",
        "volume_set",
    ),
    (&["cover"], "abrir", "Abrir", "open_cover"),
    (&["cover"], "fechar", "Fechar", "close_cover"),
    (&["vacuum"], "limpar", "Limpar com", "start"),
    (&["vacuum"], "parar", "Parar", "stop"),
    (
        &["vacuum"],
        "voltar",
        "Mandar para a base",
        "return_to_base",
    ),
    (&["lock"], "trancar", "Trancar", "lock"),
    (&["lock"], "destrancar", "Destrancar", "unlock"),
    (&["lock"], "abrir", "Abrir", "open"),
    (&["alarm_control_panel"], "armar", "Armar", "alarm_arm_away"),
    (
        &["alarm_control_panel"],
        "armar_em_casa",
        "Armar com gente em casa",
        "alarm_arm_home",
    ),
    (
        &["alarm_control_panel"],
        "desarmar",
        "Desarmar",
        "alarm_disarm",
    ),
    (&["script"], "executar", "Executar", "turn_on"),
    (&["automation"], "executar", "Executar", "trigger"),
    (&["button", "input_button"], "apertar", "Apertar", "press"),
];

pub fn ferramentas() -> Vec<Arc<dyn Ferramenta>> {
    let rede = OpcoesHttp {
        permitir_privados: true,
        ..rede_do_servico()
    };
    let entidade = json!({
        "type": "string",
        "pattern": "^[a-z0-9_]+\\.[a-z0-9_]+$",
        "description": "como casa.ler devolveu"
    });
    let nome = json!({ "type": "string", "minLength": 1, "description": "o nome, exatamente como casa.ler devolveu" });
    vec![
        Arc::new(Ler {
            perfil: Perfil::novo(
                "casa.ler",
                "Lê a casa no Home Assistant: a lista do que existe e o estado de cada coisa, ou \
                 os detalhes de uma entidade.",
                json!({
                    "type": "object",
                    "properties": {
                        "busca": { "type": "string", "description": "parte do nome" },
                        "tipo": { "type": "string", "description": "light, switch, climate, lock, sensor…" },
                        "entidade": entidade.clone()
                    },
                    "additionalProperties": false
                }),
                Efeito::Rede,
            )
            .com_conteudo_externo(),
            rede: rede.clone(),
        }),
        Arc::new(Mexer {
            perfil: Perfil::novo(
                "casa.acionar",
                "Mexe num aparelho da casa: ligar, desligar, temperatura, tocar, pausar, volume, \
                 abrir e fechar cortina, limpar, parar, voltar. Fechadura, portão, alarme, cena, \
                 script, automação e botão vão por casa.acesso.",
                json!({
                    "type": "object",
                    "properties": {
                        "entidade": entidade.clone(),
                        "nome": nome.clone(),
                        "acao": { "type": "string" },
                        "valor": { "type": "number", "description": "graus na temperatura; de 0 a 100 no volume, no brilho e no ventilador" }
                    },
                    "required": ["entidade", "nome", "acao"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_equivalencia(&["entidade"]),
            acesso: false,
            rede: rede.clone(),
        }),
        Arc::new(Mexer {
            perfil: Perfil::novo(
                "casa.acesso",
                "Mexe no que pode abrir a casa: fechadura (trancar, destrancar, abrir), portão \
                 (abrir, fechar), alarme (armar, armar_em_casa, desarmar), cena (ligar), script e \
                 automação (executar), botão (apertar). A pessoa aprova cada uso. Alarme que pede \
                 código numérico não funciona por aqui.",
                json!({
                    "type": "object",
                    "properties": {
                        "entidade": entidade,
                        "nome": nome,
                        "acao": { "type": "string" }
                    },
                    "required": ["entidade", "nome", "acao"],
                    "additionalProperties": false
                }),
                Efeito::EscritaExterna,
            )
            .com_aprovacao_obrigatoria(true),
            acesso: true,
            rede,
        }),
    ]
}

fn invalido(m: impl Into<String>) -> ErroFerramenta {
    ErroFerramenta::ArgumentosInvalidos(m.into())
}

fn campo<'a>(v: &'a Value, c: &str) -> &'a str {
    v[c].as_str().unwrap_or_default()
}

fn tipo_de(entidade: &str) -> &str {
    entidade.split('.').next().unwrap_or_default()
}

fn nome_de(estado: &Value) -> &str {
    campo(&estado["attributes"], "friendly_name")
}

/// Se mexer nisto pode abrir a casa. Na dúvida, sim: pedir uma vez a mais custa pouco.
fn e_acesso(estado: &Value) -> bool {
    const PALAVRAS: [&str; 13] = [
        "fechadura",
        "portao",
        "porta",
        "garagem",
        "alarme",
        "trava",
        "cancela",
        "lock",
        "gate",
        "garage",
        "door",
        "alarm",
        "sirene",
    ];
    let entidade = campo(estado, "entity_id");
    let texto = normalizar(&format!("{entidade} {}", nome_de(estado)));
    let classe = campo(&estado["attributes"], "device_class");
    match tipo_de(entidade) {
        "lock" | "alarm_control_panel" | "siren" => true,
        // Por dentro, estes podem mexer numa fechadura.
        "scene" | "script" | "automation" | "button" | "input_button" => true,
        "cover" if matches!(classe, "" | "garage" | "door" | "gate") => true,
        _ => PALAVRAS.iter().any(|p| texto.contains(p)),
    }
}

/// O serviço e o corpo do pedido.
fn ordem(
    entidade: &str,
    acao: &str,
    valor: Option<f64>,
) -> Result<(&'static str, Value), ErroFerramenta> {
    let tipo = tipo_de(entidade);
    let Some((.., servico)) = ACOES.iter().find(|a| a.0.contains(&tipo) && a.1 == acao) else {
        let aceitas: Vec<&str> = ACOES
            .iter()
            .filter(|a| a.0.contains(&tipo))
            .map(|a| a.1)
            .collect();
        return Err(invalido(format!(
            "{tipo} não aceita \"{acao}\"; aceita: {}",
            aceitas.join(", ")
        )));
    };
    let mut corpo = json!({ "entity_id": entidade });
    let (servico, chave, valor) = match (tipo, acao, valor) {
        ("climate", "temperatura", Some(graus)) => (*servico, "temperature", graus),
        (_, "temperatura" | "volume", None) => return Err(invalido("falta o valor")),
        (_, _, None) => return Ok((servico, corpo)),
        (_, _, Some(v)) if !(0.0..=100.0).contains(&v) => {
            return Err(invalido("valor vai de 0 a 100"))
        }
        ("media_player", "volume", Some(v)) => (*servico, "volume_level", v / 100.0),
        ("light", "ligar", Some(v)) => (*servico, "brightness_pct", v),
        ("fan", "ligar", Some(v)) => ("set_percentage", "percentage", v),
        _ => return Err(invalido(format!("\"{acao}\" em {tipo} não leva valor"))),
    };
    corpo[chave] = json!(valor);
    Ok((servico, corpo))
}

struct Casa<'a> {
    endereco: String,
    conta: Conta<'a>,
}

impl<'a> Casa<'a> {
    fn abrir(rede: &'a OpcoesHttp, ctx: &'a Contexto) -> Result<Casa<'a>, ErroFerramenta> {
        let endereco = chave(
            ctx,
            "CASA_ENDERECO",
            "é o endereço do Home Assistant, como http://homeassistant.local:8123",
        )?;
        conferir_endereco(&endereco)?;
        Ok(Casa {
            endereco: endereco.trim_end_matches('/').to_string(),
            conta: Conta {
                nome: "O Home Assistant",
                login: None,
                credencial: chave(
                    ctx,
                    "CASA_CHAVE",
                    "é o token de acesso de longa duração, criado no Home Assistant em Perfil → \
                     Segurança",
                )?,
                cabecalho: ("Authorization", "Bearer "),
                rede,
                cancelar: &ctx.cancelar,
            },
        })
    }

    async fn pedir(
        &mut self,
        caminho: &str,
        corpo: Option<Value>,
    ) -> Result<Value, ErroFerramenta> {
        let pedido = |metodo, corpo| Pedido {
            metodo,
            url: format!("{}/api/{caminho}", self.endereco),
            cabecalhos: vec![],
            consulta: vec![],
            corpo,
        };
        let r = match corpo {
            None => {
                let p = pedido(Method::GET, None);
                self.conta.ler(p).await?
            }
            Some(c) => {
                let p = pedido(Method::POST, Some(Corpo::Json(c)));
                self.conta.mudar(p).await?
            }
        };
        match r.status {
            200..=299 => serde_json::from_str(&r.corpo).map_err(|_| {
                ErroFerramenta::falhou(
                    "a resposta não é a do Home Assistant: confira CASA_ENDERECO",
                )
            }),
            401 => Err(ErroFerramenta::falhou(
                "o Home Assistant não aceita mais a chave: crie outra em Perfil → Segurança e \
                 guarde como CASA_CHAVE",
            )),
            404 => Err(ErroFerramenta::falhou(
                "isso não existe no Home Assistant; procure com casa.ler",
            )),
            codigo => Err(ErroFerramenta::falhou(format!(
                "o Home Assistant recusou (código {codigo}): {}",
                r.corpo.chars().take(300).collect::<String>()
            ))),
        }
    }
}

/// Sem https, a chave da casa só anda dentro de casa.
fn conferir_endereco(endereco: &str) -> Result<(), ErroFerramenta> {
    let url = url::Url::parse(endereco)
        .map_err(|e| ErroFerramenta::falhou(format!("CASA_ENDERECO não é um endereço: {e}")))?;
    let em_casa = match url.host() {
        Some(url::Host::Ipv4(ip)) => ip.is_private() || ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback() || ip.is_unique_local(),
        Some(url::Host::Domain(d)) => d.ends_with(".local") || !d.contains('.'),
        None => false,
    };
    if url.scheme() == "https" || em_casa {
        return Ok(());
    }
    Err(ErroFerramenta::falhou(
        "CASA_ENDERECO fora da rede de casa precisa ser https: sem isso a chave viaja aberta",
    ))
}

struct Ler {
    perfil: Perfil,
    rede: OpcoesHttp,
}

#[async_trait]
impl Ferramenta for Ler {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let mut casa = Casa::abrir(&self.rede, ctx)?;
        if let Some(entidade) = a["entidade"].as_str() {
            let mut v = casa.pedir(&format!("states/{entidade}"), None).await?;
            if let Some(atributos) = v["attributes"].as_object_mut() {
                // Com eles, qualquer um abre a imagem da câmera.
                atributos.retain(|k, _| !k.contains("token") && !k.contains("picture"));
            }
            let dados = json!({
                "entidade": v["entity_id"],
                "estado": v["state"],
                "desde": v["last_changed"],
                "detalhes": v["attributes"],
            });
            return Ok(Saida::texto(format!("{dados:#}")).com_dados(dados));
        }
        let busca = normalizar(campo(&a, "busca"));
        let v = casa.pedir("states", None).await?;
        let achados: Vec<Value> = v
            .as_array()
            .into_iter()
            .flatten()
            .filter(|e| {
                let entidade = campo(e, "entity_id");
                (a["tipo"].is_null() || a["tipo"] == tipo_de(entidade))
                    && (normalizar(nome_de(e)).contains(&busca) || entidade.contains(&busca))
            })
            .map(
                |e| json!({ "entidade": e["entity_id"], "nome": nome_de(e), "estado": e["state"] }),
            )
            .collect();
        let dados = json!({
            "total": achados.len(),
            "itens": achados.into_iter().take(MAX_LISTA).collect::<Vec<_>>(),
        });
        Ok(Saida::texto(format!("{dados:#}")).com_dados(dados))
    }
}

/// `casa.acionar` e `casa.acesso`: o mesmo pedido, com aprovações diferentes.
struct Mexer {
    perfil: Perfil,
    acesso: bool,
    rede: OpcoesHttp,
}

#[async_trait]
impl Ferramenta for Mexer {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn aprovacao_pelo_alvo(&self, a: &Value, _c: &Cancelamento) -> Option<String> {
        let (entidade, acao) = (campo(a, "entidade"), campo(a, "acao"));
        let (_, _, verbo, _) = ACOES
            .iter()
            .find(|x| x.0.contains(&tipo_de(entidade)) && x.1 == acao)?;
        Some(format!("{verbo} \"{}\" ({entidade})", campo(a, "nome")))
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let entidade = campo(&a, "entidade");
        let (servico, corpo) = ordem(entidade, campo(&a, "acao"), a["valor"].as_f64())?;
        let mut casa = Casa::abrir(&self.rede, ctx)?;
        let estado = casa.pedir(&format!("states/{entidade}"), None).await?;
        // O sim foi dado ao nome.
        if nome_de(&estado) != campo(&a, "nome") {
            return Err(ErroFerramenta::falhou(format!(
                "nada foi feito: {entidade} se chama \"{}\"",
                nome_de(&estado)
            )));
        }
        if !self.acesso && e_acesso(&estado) {
            return Err(ErroFerramenta::falhou(
                "nada foi feito: isto pode abrir a casa, e por isso vai por casa.acesso",
            ));
        }
        let mudou = casa
            .pedir(
                &format!("services/{}/{servico}", tipo_de(entidade)),
                Some(corpo),
            )
            .await?;
        let agora = mudou
            .as_array()
            .into_iter()
            .flatten()
            .find(|e| e["entity_id"] == entidade);
        Ok(Saida::texto(match agora {
            Some(e) => format!("Feito. Estado: {}", campo(e, "state")),
            // Portão e fechadura demoram a mudar de estado.
            None => "O Home Assistant aceitou o pedido; o estado ainda não mudou.".to_string(),
        }))
    }
}
