//! Veredito do juiz: confere as citações e deriva a conclusão.
//! Itens 70.6 e 70.9. O modelo nunca dá a conclusão: ela sai dos critérios.
//! Citações inválidas viram problema para o juiz corrigir, não nota zero.

use std::collections::BTreeSet;
use std::fmt;

use serde::Deserialize;

use crate::julgamento::{Citacao, Conclusao, RespostaCriterio, StatusCriterio};

/// Um defeito numa resposta do juiz, pronto para voltar a ele.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Problema {
    /// Um critério esperado não veio na resposta.
    FaltaCriterio(String),
    /// O mesmo critério veio mais de uma vez.
    CriterioRepetido(String),
    /// Veio um critério que não estava na lista esperada.
    CriterioDesconhecido(String),
    /// Apoiado ou Refutado sem nenhuma citação.
    SemCitacao(String),
    /// A citação aponta para um passo que não existe na evidência.
    PassoInexistente { criterio: String, passo: u32 },
    /// A citação aponta para um passo que não pode ser prova.
    PassoNaoCitavel { criterio: String, passo: u32 },
    /// O hash da citação não é o hash do passo.
    HashErrado { criterio: String, passo: u32 },
    /// O passo existe, mas o juiz não viu esse número na janela.
    PassoForaDaJanela { criterio: String, passo: u32 },
}

impl Problema {
    /// O critério em que o defeito está.
    fn criterio(&self) -> &str {
        match self {
            Problema::FaltaCriterio(id)
            | Problema::CriterioRepetido(id)
            | Problema::CriterioDesconhecido(id)
            | Problema::SemCitacao(id)
            | Problema::PassoInexistente { criterio: id, .. }
            | Problema::PassoNaoCitavel { criterio: id, .. }
            | Problema::HashErrado { criterio: id, .. }
            | Problema::PassoForaDaJanela { criterio: id, .. } => id,
        }
    }
}

impl fmt::Display for Problema {
    /// Descreve o defeito em português, sem revelar o hash certo.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Problema::FaltaCriterio(id) => write!(f, "faltou o critério {id}"),
            Problema::CriterioRepetido(id) => write!(f, "o critério {id} veio repetido"),
            Problema::CriterioDesconhecido(id) => write!(f, "critério desconhecido: {id}"),
            Problema::SemCitacao(id) => {
                write!(f, "o critério {id} está Apoiado ou Refutado sem citação")
            }
            Problema::PassoInexistente { criterio, passo } => {
                write!(
                    f,
                    "o critério {criterio} cita o passo {passo}, que não existe"
                )
            }
            Problema::PassoNaoCitavel { criterio, passo } => {
                write!(
                    f,
                    "o critério {criterio} cita o passo {passo}, que não pode ser prova"
                )
            }
            Problema::HashErrado { criterio, passo } => {
                write!(
                    f,
                    "o hash da citação do critério {criterio} no passo {passo} está errado"
                )
            }
            Problema::PassoForaDaJanela { criterio, passo } => {
                write!(
                    f,
                    "o critério {criterio} cita o passo {passo}, fora da janela vista"
                )
            }
        }
    }
}

/// O formato da resposta do juiz. Status fora da lista não vira `StatusCriterio`: é erro.
#[derive(Deserialize)]
struct RespostaDoJuiz {
    criterios: Vec<RespostaCriterio>,
}

/// Lê a resposta do juiz, com ou sem cerca de código.
pub fn ler_respostas(texto: &str) -> Result<Vec<RespostaCriterio>, String> {
    serde_json::from_str::<RespostaDoJuiz>(tirar_cerca(texto))
        .map(|r| r.criterios)
        .map_err(|e| format!("a resposta não é o JSON pedido: {e}"))
}

/// Tira a cerca ``` ou ```json quando o juiz a usa.
fn tirar_cerca(texto: &str) -> &str {
    let t = texto.trim();
    let Some(resto) = t.strip_prefix("```") else {
        return t;
    };
    let resto = resto.strip_prefix("json").unwrap_or(resto);
    resto.strip_suffix("```").unwrap_or(resto).trim()
}

/// Confere as respostas contra a evidência e a janela que o juiz viu.
pub fn conferir(
    ids: &[&str],
    respostas: &[RespostaCriterio],
    ev: &crate::julgamento::Evidencia,
    janela: &BTreeSet<u32>,
) -> Vec<Problema> {
    let mut problemas = Vec::new();
    let mut vistos: BTreeSet<&str> = BTreeSet::new();
    for r in respostas {
        if !ids.contains(&r.criterio.as_str()) {
            problemas.push(Problema::CriterioDesconhecido(r.criterio.clone()));
        }
        if !vistos.insert(r.criterio.as_str()) {
            problemas.push(Problema::CriterioRepetido(r.criterio.clone()));
        }
        if matches!(r.status, StatusCriterio::Apoiado | StatusCriterio::Refutado)
            && r.citacoes.is_empty()
        {
            problemas.push(Problema::SemCitacao(r.criterio.clone()));
        }
        for c in &r.citacoes {
            conferir_citacao(&mut problemas, &r.criterio, c, ev, janela);
        }
    }
    for id in ids {
        if !vistos.contains(*id) {
            problemas.push(Problema::FaltaCriterio((*id).to_string()));
        }
    }
    problemas
}

/// Confere uma citação: existe, é citável, tem o hash certo e está na janela.
fn conferir_citacao(
    problemas: &mut Vec<Problema>,
    criterio: &str,
    c: &Citacao,
    ev: &crate::julgamento::Evidencia,
    janela: &BTreeSet<u32>,
) {
    let Some(passo) = ev.passos.iter().find(|p| p.numero == c.passo) else {
        problemas.push(Problema::PassoInexistente {
            criterio: criterio.to_string(),
            passo: c.passo,
        });
        return;
    };
    if !passo.citavel {
        problemas.push(Problema::PassoNaoCitavel {
            criterio: criterio.to_string(),
            passo: c.passo,
        });
    }
    if c.hash != passo.hash {
        problemas.push(Problema::HashErrado {
            criterio: criterio.to_string(),
            passo: c.passo,
        });
    }
    if !janela.contains(&c.passo) {
        problemas.push(Problema::PassoForaDaJanela {
            criterio: criterio.to_string(),
            passo: c.passo,
        });
    }
}

/// Quando o reparo também falhou, todo critério com defeito vira `Desconhecido`, sem citação:
/// afirmação que não se confere não conta. Critério que o juiz inventou sai.
pub fn rebaixar(respostas: Vec<RespostaCriterio>, problemas: &[Problema]) -> Vec<RespostaCriterio> {
    let desconhecido = |criterio: &str| RespostaCriterio {
        criterio: criterio.to_string(),
        status: StatusCriterio::Desconhecido,
        motivo: "o juiz não apontou uma prova que se confira".into(),
        citacoes: Vec::new(),
    };
    let mut saida = respostas;
    for p in problemas {
        let id = p.criterio();
        saida.retain(|r| r.criterio != id);
        if !matches!(p, Problema::CriterioDesconhecido(_)) {
            saida.push(desconhecido(id));
        }
    }
    saida
}

/// Junta as respostas de várias janelas, na ordem de `ids`.
pub fn juntar_janelas(ids: &[&str], por_janela: &[Vec<RespostaCriterio>]) -> Vec<RespostaCriterio> {
    let mut saida = Vec::with_capacity(ids.len());
    for id in ids {
        let mut achadas: Vec<&RespostaCriterio> = Vec::new();
        for janela in por_janela {
            for r in janela {
                if r.criterio == *id {
                    achadas.push(r);
                }
            }
        }
        saida.push(juntar_um(id, &achadas));
    }
    saida
}

/// Junta as respostas de um critério vindas de janelas diferentes.
fn juntar_um(id: &str, achadas: &[&RespostaCriterio]) -> RespostaCriterio {
    let tem = |s: StatusCriterio| achadas.iter().any(|r| r.status == s);
    let discordam = tem(StatusCriterio::Apoiado) && tem(StatusCriterio::Refutado);
    let status = if discordam {
        StatusCriterio::NaoEstabelecido
    } else if tem(StatusCriterio::Apoiado) {
        StatusCriterio::Apoiado
    } else if tem(StatusCriterio::Refutado) {
        StatusCriterio::Refutado
    } else if tem(StatusCriterio::Desconhecido) || achadas.is_empty() {
        StatusCriterio::Desconhecido
    } else {
        StatusCriterio::NaoEstabelecido
    };
    let motivo_de = |s: StatusCriterio| {
        let r = achadas.iter().find(|r| r.status == s);
        r.map(|r| r.motivo.clone()).unwrap_or_default()
    };
    let motivo = if discordam {
        format!(
            "janelas discordam: {} / {}",
            motivo_de(StatusCriterio::Apoiado),
            motivo_de(StatusCriterio::Refutado)
        )
    } else {
        motivo_de(status)
    };
    let mut citacoes: Vec<Citacao> = Vec::new();
    for c in achadas.iter().flat_map(|r| &r.citacoes) {
        if !citacoes.contains(c) {
            citacoes.push(c.clone());
        }
    }
    RespostaCriterio {
        criterio: id.to_string(),
        status,
        motivo,
        citacoes,
    }
}

/// Deriva a conclusão dos critérios obrigatórios; o modelo nunca a dá. Um refutado decide,
/// mesmo que falte prova para os outros.
pub fn derivar(criterios: &[(&str, bool)], respostas: &[RespostaCriterio]) -> Conclusao {
    let status: Vec<Option<StatusCriterio>> = criterios
        .iter()
        .filter(|(_, obrigatorio)| *obrigatorio)
        .map(|(id, _)| respostas.iter().find(|r| r.criterio == *id))
        .map(|r| r.map(|r| r.status))
        .collect();
    if status.contains(&Some(StatusCriterio::Refutado)) {
        return Conclusao::NaoObservado;
    }
    let tudo_apoiado = status.iter().all(|s| *s == Some(StatusCriterio::Apoiado));
    if tudo_apoiado && !status.is_empty() {
        return Conclusao::Observado;
    }
    Conclusao::Insuficiente
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::julgamento::{Escopo, PassoEvidencia};
    use crate::TipoPasso;
    use std::collections::BTreeSet;

    /// Monta uma evidência com um passo citável e um de aprovação.
    fn evidencia() -> crate::julgamento::Evidencia {
        crate::julgamento::Evidencia {
            escopo: Escopo::SoRastro,
            tarefa: "some 2 e 2".into(),
            passos: vec![
                PassoEvidencia {
                    numero: 1,
                    tipo: TipoPasso::Ferramenta,
                    citavel: true,
                    ferramenta: Some("terminal.rodar".into()),
                    argumentos: "{}".into(),
                    texto: "4".into(),
                    erro: false,
                    hash: "abc123".into(),
                },
                PassoEvidencia {
                    numero: 2,
                    tipo: TipoPasso::Aprovacao,
                    citavel: false,
                    ferramenta: None,
                    argumentos: "{}".into(),
                    texto: String::new(),
                    erro: false,
                    hash: "def456".into(),
                },
            ],
            desfecho: None,
        }
    }

    /// Janela com os dois passos da evidência de teste.
    fn janela() -> BTreeSet<u32> {
        [1, 2].into_iter().collect()
    }

    /// Resposta de um critério com uma citação.
    fn resposta(id: &str, status: StatusCriterio, passo: u32, hash: &str) -> RespostaCriterio {
        RespostaCriterio {
            criterio: id.into(),
            status,
            motivo: "motivo".into(),
            citacoes: vec![Citacao {
                passo,
                hash: hash.into(),
            }],
        }
    }

    /// Citação com hash inventado é problema de hash.
    #[test]
    fn hash_inventado_e_problema() {
        let ev = evidencia();
        let respostas = vec![resposta("soma", StatusCriterio::Apoiado, 1, "inventado")];
        let problemas = conferir(&["soma"], &respostas, &ev, &janela());
        assert_eq!(
            problemas,
            vec![Problema::HashErrado {
                criterio: "soma".into(),
                passo: 1
            }]
        );
    }

    /// Citação em passo de aprovação não serve de prova.
    #[test]
    fn passo_de_aprovacao_nao_e_citavel() {
        let ev = evidencia();
        let respostas = vec![resposta("soma", StatusCriterio::Apoiado, 2, "def456")];
        let problemas = conferir(&["soma"], &respostas, &ev, &janela());
        assert_eq!(
            problemas,
            vec![Problema::PassoNaoCitavel {
                criterio: "soma".into(),
                passo: 2
            }]
        );
    }

    /// Um obrigatório Refutado vence os Apoiados.
    #[test]
    fn refutado_vence() {
        let criterios = [("soma", true), ("formato", true)];
        let respostas = vec![
            resposta("soma", StatusCriterio::Apoiado, 1, "abc123"),
            resposta("formato", StatusCriterio::Refutado, 1, "abc123"),
        ];
        assert_eq!(derivar(&criterios, &respostas), Conclusao::NaoObservado);
    }

    /// Refutado decide mesmo depois de um critério sem prova.
    #[test]
    fn refutado_vence_falta_de_prova_anterior() {
        let mut sem_prova = resposta("soma", StatusCriterio::NaoEstabelecido, 1, "abc123");
        sem_prova.citacoes.clear();
        let respostas = vec![
            sem_prova,
            resposta("formato", StatusCriterio::Refutado, 1, "abc123"),
        ];
        let criterios = [("soma", true), ("formato", true)];
        assert_eq!(derivar(&criterios, &respostas), Conclusao::NaoObservado);
    }

    /// Reparo que falhou: citação inventada, critério repetido e critério esquecido não contam.
    #[test]
    fn rebaixar_nao_deixa_afirmacao_sem_prova() {
        let ev = evidencia();
        let ids = ["soma", "formato", "teste"];
        let respostas = vec![
            resposta("soma", StatusCriterio::Apoiado, 1, "inventado"),
            resposta("formato", StatusCriterio::Apoiado, 1, "abc123"),
            resposta("formato", StatusCriterio::Refutado, 1, "abc123"),
            resposta("extra", StatusCriterio::Apoiado, 1, "abc123"),
        ];
        let problemas = conferir(&ids, &respostas, &ev, &janela());
        let r = rebaixar(respostas, &problemas);
        assert_eq!(r.len(), 3, "{r:?}");
        assert!(r.iter().all(|x| x.status == StatusCriterio::Desconhecido));
    }

    /// Um NaoEstabelecido obrigatório dá Insuficiente.
    #[test]
    fn nao_estabelecido_da_insuficiente() {
        let criterios = [("soma", true)];
        let respostas = vec![RespostaCriterio {
            criterio: "soma".into(),
            status: StatusCriterio::NaoEstabelecido,
            motivo: "sem prova".into(),
            citacoes: vec![],
        }];
        assert_eq!(derivar(&criterios, &respostas), Conclusao::Insuficiente);
    }

    /// Apoiado numa janela e Refutado noutra vira NaoEstabelecido.
    #[test]
    fn janelas_que_discordam() {
        let por_janela = vec![
            vec![resposta("soma", StatusCriterio::Apoiado, 1, "abc123")],
            vec![resposta("soma", StatusCriterio::Refutado, 1, "abc123")],
        ];
        let juntadas = juntar_janelas(&["soma"], &por_janela);
        assert_eq!(juntadas.len(), 1);
        assert_eq!(juntadas[0].status, StatusCriterio::NaoEstabelecido);
        assert!(juntadas[0].motivo.starts_with("janelas discordam:"));
        assert_eq!(juntadas[0].citacoes.len(), 1);
    }

    /// Status fora da lista é erro, não nota zero.
    #[test]
    fn status_inventado_e_erro() {
        let texto =
            r#"{"criterios":[{"criterio":"soma","status":"talvez","motivo":"x","citacoes":[]}]}"#;
        assert!(ler_respostas(texto).is_err());
    }

    /// Cerca ```json é aceita e o status válido vira o enum.
    #[test]
    fn cerca_json_e_aceita() {
        let texto = "```json\n{\"criterios\":[{\"criterio\":\"soma\",\"status\":\"apoiado\",\"motivo\":\"ok\",\"citacoes\":[{\"passo\":1,\"hash\":\"abc123\"}]}]}\n```";
        let respostas = ler_respostas(texto).unwrap();
        assert_eq!(respostas.len(), 1);
        assert_eq!(respostas[0].status, StatusCriterio::Apoiado);
        assert_eq!(respostas[0].citacoes[0].hash, "abc123");
    }
}
