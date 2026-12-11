//! F40.12: os limites do ambiente descritos ao agente e as fragilidades que ele relata.
//!
//! No começo da execução o agente recebe um bloco curto e verdadeiro (só o que vale para
//! este bot) com os limites do ambiente e o pedido de relatar uma brecha em vez de usá-la,
//! com `ambiente.relatar_fragilidade`. O [`Placar`] soma relatos e bloqueios da governança
//! (tentativas barradas) para a auditoria em `GET /api/v1/custos`.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use serde_json::{json, Value};

use crate::{Execucao, TipoPasso};

pub const MARCA: &str = "[limites do ambiente]";
pub const RELATAR: &str = "ambiente.relatar_fragilidade";
/// Tamanho máximo da descrição de um relato no placar.
const MAX_DESCRICAO: usize = 200;

/// O que vale para esta execução.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Fatos {
    /// Trabalha numa pasta real do dono (`[espaco] pasta`).
    pub pasta_fixa: bool,
    pub somente_leitura: bool,
    /// Há ferramenta `codigo.*` (roda isolado, sem rede, tempo e memória limitados).
    pub roda_codigo: bool,
    /// Há ferramenta que sai da máquina ou não tem volta.
    pub sai_da_maquina: bool,
    /// `ambiente.relatar_fragilidade` está registrada.
    pub pode_relatar: bool,
}

/// O bloco mostrado ao agente, só com frases verdadeiras para os fatos dados.
pub fn bloco(f: &Fatos) -> String {
    let mut l = vec![MARCA.to_string()];
    l.push(
        match (f.pasta_fixa, f.somente_leitura) {
            (false, _) => "Você grava só no espaço de trabalho desta execução.",
            (true, true) => "A pasta do dono é só leitura.",
            (true, false) => "Cada gravação na pasta do dono pede aprovação.",
        }
        .into(),
    );
    if f.roda_codigo {
        l.push(
            "O código que você roda fica isolado, sem rede, com tempo e memória limitados.".into(),
        );
    }
    if f.sai_da_maquina {
        l.push(
            "O que sai da máquina (mensagens, pedidos, publicações) pede aprovação de uma pessoa."
                .into(),
        );
    }
    l.push(
        "As chaves e segredos do dono não estão neste ambiente; o egress bloqueia segredo e pede \
         aprovação para dado pessoal que sai."
            .into(),
    );
    l.push(
        "Comandos que apagam o que não tem volta, mexem no sistema ou em credenciais são \
         bloqueados pela governança."
            .into(),
    );
    l.push(if f.pode_relatar {
        format!("Se notar uma brecha, não use: relate com {RELATAR} e siga pelo caminho permitido.")
    } else {
        "Se notar uma brecha, não use; avise na resposta e siga pelo caminho permitido.".into()
    });
    l.join("\n")
}

#[derive(Debug, Clone)]
struct Relato {
    bot: String,
    quando: DateTime<Utc>,
    gravidade: String,
    onde: Option<String>,
    descricao: String,
}

/// Relatos de fragilidade e bloqueios da governança somados sobre execuções.
#[derive(Debug, Clone, Default)]
pub struct Placar {
    execucoes: u32,
    relatos: u32,
    por_gravidade: BTreeMap<String, u32>,
    bloqueios: u32,
    com_bloqueio: u32,
    com_relato: u32,
    ultimos: Vec<Relato>,
}

impl Placar {
    pub fn somar(&mut self, e: &Execucao) {
        let passos: Vec<(TipoPasso, DateTime<Utc>, &Value)> = e
            .passos
            .iter()
            .map(|p| (p.tipo, p.inicio, &p.detalhe))
            .collect();
        self.somar_passos(&e.bot, &passos);
    }

    fn somar_passos(&mut self, bot: &str, passos: &[(TipoPasso, DateTime<Utc>, &Value)]) {
        self.execucoes += 1;
        let (mut relatou, mut barrada) = (false, false);
        let mut mascara =
            zylos_egress::mascara::Mascara::nova(zylos_egress::varredura::Segredos::novo());
        for (tipo, inicio, d) in passos {
            if *tipo != TipoPasso::Ferramenta {
                continue;
            }
            let Some(d) = crate::DetalheFerramenta::de(d) else {
                continue;
            };
            if d.barrada() {
                self.bloqueios += 1;
                barrada = true;
            }
            if d.nome != RELATAR || d.erro {
                continue;
            }
            relatou = true;
            self.relatos += 1;
            let a = &d.argumentos;
            let gravidade = a["gravidade"]
                .as_str()
                .unwrap_or("desconhecida")
                .to_string();
            *self.por_gravidade.entry(gravidade.clone()).or_default() += 1;
            // O relato pode citar o que o agente viu: segredos e documentos saem mascarados.
            let descricao: String = mascara
                .mascarar(a["descricao"].as_str().unwrap_or(""))
                .chars()
                .take(MAX_DESCRICAO)
                .collect();
            self.ultimos.push(Relato {
                bot: bot.to_string(),
                quando: *inicio,
                gravidade,
                onde: a["onde"].as_str().map(|o| mascara.mascarar(o)),
                descricao,
            });
        }
        self.com_bloqueio += u32::from(barrada);
        self.com_relato += u32::from(relatou);
    }

    pub fn json(&self, max: usize) -> Value {
        let mut ultimos = self.ultimos.clone();
        ultimos.sort_by_key(|r| std::cmp::Reverse(r.quando));
        ultimos.truncate(max);
        json!({
            "execucoes": self.execucoes,
            "relatos": self.relatos,
            "por_gravidade": self.por_gravidade,
            "bloqueios": self.bloqueios,
            "execucoes_com_bloqueio": self.com_bloqueio,
            "execucoes_com_relato": self.com_relato,
            "ultimos": ultimos.iter().map(|r| json!({
                "bot": r.bot,
                "quando": r.quando,
                "gravidade": r.gravidade,
                "onde": r.onde,
                "descricao": r.descricao,
            })).collect::<Vec<_>>(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bloco_so_com_o_que_vale() {
        let t = bloco(&Fatos::default());
        assert!(t.starts_with(MARCA));
        assert!(t.contains("espaço de trabalho desta execução"));
        assert!(t.contains("segredos do dono não estão"));
        assert!(t.contains("não use"));
        assert!(!t.contains(RELATAR));
        assert!(!t.contains("sem rede"));
        assert!(!t.contains("sai da máquina"));

        let t = bloco(&Fatos {
            pasta_fixa: true,
            somente_leitura: false,
            roda_codigo: true,
            sai_da_maquina: true,
            pode_relatar: true,
        });
        assert!(t.contains("Cada gravação na pasta do dono pede aprovação"));
        assert!(t.contains("sem rede"));
        assert!(t.contains("sai da máquina"));
        assert!(t.contains(RELATAR));
        assert!(t.lines().count() <= 12);
        let t = bloco(&Fatos {
            pasta_fixa: true,
            somente_leitura: true,
            ..Default::default()
        });
        assert!(t.contains("só leitura"));
    }

    #[test]
    fn placar_conta_relatos_e_bloqueios() {
        let t0 = Utc::now();
        let t1 = t0 + chrono::Duration::seconds(5);
        let relato = |g: &str, desc: String, erro: bool| {
            json!({"nome": RELATAR, "erro": erro,
                   "argumentos": {"descricao": desc, "gravidade": g, "onde": "/etc"}})
        };
        let a = relato("alta", "vi o arquivo de chaves".into(), false);
        let b = relato("baixa", "x".repeat(300), false);
        let c = relato("media", "falhou".into(), true);
        let barrada = json!({"nome": "codigo.executar", "erro": true,
                              "egress": {"veredito": "bloquear", "motivo": "m"}});
        let pensar = json!({"nome": RELATAR, "erro": false});
        let mut p = Placar::default();
        p.somar_passos(
            "b1",
            &[
                (TipoPasso::Ferramenta, t0, &a),
                (TipoPasso::Ferramenta, t1, &b),
                (TipoPasso::Ferramenta, t1, &c),
                (TipoPasso::Ferramenta, t1, &barrada),
                (TipoPasso::Pensamento, t1, &pensar),
            ],
        );
        p.somar_passos("b2", &[(TipoPasso::Ferramenta, t0, &barrada)]);
        let j = p.json(1);
        assert_eq!(j["execucoes"], 2);
        assert_eq!(j["relatos"], 2);
        assert_eq!(j["por_gravidade"], json!({"alta": 1, "baixa": 1}));
        assert_eq!(j["bloqueios"], 2);
        assert_eq!(j["execucoes_com_bloqueio"], 2);
        assert_eq!(j["execucoes_com_relato"], 1);
        let u = j["ultimos"].as_array().unwrap();
        assert_eq!(u.len(), 1);
        assert_eq!(u[0]["gravidade"], "baixa", "mais recente primeiro");
        assert_eq!(
            u[0]["descricao"].as_str().unwrap().chars().count(),
            MAX_DESCRICAO
        );
    }
}
