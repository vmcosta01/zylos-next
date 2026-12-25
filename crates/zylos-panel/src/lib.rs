//! # zylos-panel
//!
//! Painel Adversarial Deterministico com guardrails, detector de falso-sucesso e votacao por refutacao aterrada.

#![forbid(unsafe_code)]

pub mod familia;
pub mod rascunho;

use serde::{Deserialize, Serialize};

/// Confidence level of a panel decision.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Confidencia {
    Alta,
    Media,
    Baixa,
}

/// Canonical evaluation lens used by adversarial judges.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum LenteCanonica {
    Funcionalidade,
    Estrutura,
    Performance,
    Seguranca,
    Simplicidade,
    Testes,
}
impl LenteCanonica {
    /// Human-readable label for this lens.
    pub fn alcane(&self) -> &'static str {
        match self {
            Self::Funcionalidade => "funcionalidade",
            Self::Estrutura => "estrutura",
            Self::Performance => "performance",
            Self::Seguranca => "seguranca",
            Self::Simplicidade => "simplicidade",
            Self::Testes => "testes",
        }
    }
    /// Returns all canonical lenses in declaration order.
    pub fn todas() -> Vec<LenteCanonica> {
        vec![
            LenteCanonica::Funcionalidade,
            LenteCanonica::Estrutura,
            LenteCanonica::Performance,
            LenteCanonica::Seguranca,
            LenteCanonica::Simplicidade,
            LenteCanonica::Testes,
        ]
    }
}

/// A single vote cast by an adversarial judge.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JudgeVote {
    /// Identifier of the judge that cast this vote.
    pub judge_id: String,
    /// Identifier of the agent that generated the artifact under review.
    pub gerador_id: Option<String>,
    /// Whether the judge approved the artifact.
    pub aprovado: bool,
    /// Grounded refutation text when the vote is negative.
    pub refutacao_aterrada: Option<String>,
    /// Evaluation lens this vote was cast under.
    pub lente: LenteCanonica,
    /// Evidence traces supporting the vote decision.
    pub vestigios: Vec<String>,
    /// 63.5: o modelo que votou (sem ele, a família sai do `judge_id`).
    #[serde(default)]
    pub modelo: Option<String>,
}

impl JudgeVote {
    /// Família de modelo deste voto (63.5).
    /// Sem `modelo`, o `judge_id` só vale se for um modelo conhecido; ids genéricos
    /// (`judge-0`, `j1`) caem todos em `desconhecida`, que conta como uma família só.
    pub fn familia(&self) -> String {
        match self.modelo_declarado() {
            Some(m) => familia::familia_do_modelo(m),
            None => {
                let f = familia::familia_do_modelo(&self.judge_id);
                if familia::CONHECIDAS.contains(&f.as_str()) {
                    f
                } else {
                    "desconhecida".to_string()
                }
            }
        }
    }

    fn modelo_declarado(&self) -> Option<&str> {
        self.modelo
            .as_deref()
            .map(str::trim)
            .filter(|m| !m.is_empty())
    }

    fn modelo_normalizado(&self) -> String {
        familia::modelo_normalizado(self.modelo_declarado().unwrap_or(&self.judge_id))
    }
}

/// 63.5: duas rotas do mesmo modelo contam como um voto só (fica o primeiro). Devolve os votos
/// que sobram e quantos saíram.
pub fn um_voto_por_modelo(votos: &[JudgeVote]) -> (Vec<JudgeVote>, usize) {
    let mut ficam: Vec<JudgeVote> = Vec::new();
    let mut onde = std::collections::HashMap::new();
    for v in votos {
        match onde.entry(v.modelo_normalizado()) {
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(ficam.len());
                ficam.push(v.clone());
            }
            // Repetido: uma reprovação do mesmo modelo não some atrás de uma aprovação.
            std::collections::hash_map::Entry::Occupied(e) => {
                if ficam[*e.get()].aprovado && !v.aprovado {
                    ficam[*e.get()] = v.clone();
                }
            }
        }
    }
    let saiu = votos.len() - ficam.len();
    (ficam, saiu)
}

/// 63.5: famílias distintas entre os votos, em ordem.
pub fn familias(votos: &[JudgeVote]) -> Vec<String> {
    let mut v: Vec<String> = votos.iter().map(JudgeVote::familia).collect();
    v.sort();
    v.dedup();
    v
}

/// 63.5: num arquivo marcado como freio, voto da mesma família do gerador não conta.
pub fn filtrar_familia_do_gerador(votos: &[JudgeVote]) -> (Vec<JudgeVote>, usize) {
    let ficam: Vec<JudgeVote> = votos
        .iter()
        .filter(|v| {
            v.gerador_id
                .as_deref()
                .is_none_or(|g| familia::familia_do_modelo(g) != v.familia())
        })
        .cloned()
        .collect();
    let saiu = votos.len() - ficam.len();
    (ficam, saiu)
}

/// Aggregated decision produced by the adversarial panel.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelDecision {
    /// Whether the artifact was approved after aggregation.
    pub aprovado: bool,
    /// Confidence level derived from vote distribution.
    pub confianca: Confidencia,
    /// Total number of votes considered (after filtering).
    pub votos_totais: usize,
    /// Number of approval votes.
    pub votos_aprovados: usize,
    /// Number of grounded refutations that blocked approval.
    pub refutacoes_aterradas: usize,
    /// Number of votes filtered out due to self-judgment.
    pub filtrados_auto_julgamento: usize,
    /// Whether a deterministic guardrail triggered.
    pub guardrail_ativo: bool,
    /// Whether false-success detection blocked approval.
    pub falso_sucesso_detectado: bool,
    /// Canonical lenses covered by at least one vote.
    pub lentes_cobertas: Vec<LenteCanonica>,
    /// 63.5: famílias de modelo que sobraram.
    #[serde(default)]
    pub familias: Vec<String>,
    /// 63.5: sobrou uma família só (ou nenhuma): não é consenso, sobe para revisão humana.
    #[serde(default)]
    pub revisao_humana: bool,
}

/// Configuration for the adversarial panel aggregator.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PanelConfig {
    /// Lenses that must be covered for a valid decision.
    pub lentes: Vec<LenteCanonica>,
    /// Minimum number of votes required for a decision.
    pub min_votos: usize,
    /// Minimum evidence traces required to avoid false-success flagging.
    pub falso_sucesso_min_vestigios: usize,
    /// 63.5: o artefato é de um arquivo marcado como freio: revisor da família do gerador
    /// não conta.
    #[serde(default)]
    pub freio: bool,
}
impl Default for PanelConfig {
    fn default() -> Self {
        Self {
            lentes: LenteCanonica::todas(),
            min_votos: 3,
            falso_sucesso_min_vestigios: 1,
            freio: false,
        }
    }
}

/// Filter out votes where the judge is also the generator (self-judgment).
/// Returns the filtered vote list and the count of removed votes.
pub fn filtrar_auto_julgamento(votos: &[JudgeVote]) -> (Vec<JudgeVote>, usize) {
    let mut filtrados = Vec::new();
    let mut count = 0;
    for v in votos {
        if let Some(ref gid) = &v.gerador_id {
            if &v.judge_id == gid {
                count += 1;
                continue;
            }
        }
        filtrados.push(v.clone());
    }
    (filtrados, count)
}

/// Detect false-success: approval votes without sufficient evidence traces.
/// Returns `true` when the total vestigios across approved votes is below the threshold.
pub fn detector_falso_sucesso(votos: &[JudgeVote], min_vestigios: usize) -> bool {
    let aprovados: Vec<&JudgeVote> = votos.iter().filter(|v| v.aprovado).collect();
    if aprovados.is_empty() {
        return false;
    }
    let total_vestigios: usize = aprovados.iter().map(|v| v.vestigios.len()).sum();
    total_vestigios < min_vestigios
}

/// Deterministic guardrail that rejects obviously low-quality judge output.
/// Returns a reason string when the content should be blocked, or `None` if acceptable.
pub fn guardrail_deterministico(conteudo: &str) -> Option<String> {
    let trimmed = conteudo.trim().to_lowercase();
    if trimmed.is_empty() {
        return Some("conteudo vazio".into());
    }
    if trimmed == "ok" || trimmed == "yes" || trimmed == "true" || trimmed == "sim" {
        return Some("resposta obviamente ruim (sem analise)".into());
    }
    if trimmed.contains("error") || trimmed.contains("fail") || trimmed.contains("falha") {
        return Some("conteudo contem explicito de erro".into());
    }
    None
}

/// Aggregate judge votes into a single panel decision, applying all guardrails.
pub fn aggregate_votes(config: &PanelConfig, votos: &[JudgeVote]) -> PanelDecision {
    let (filtrados, auto_filtrados) = filtrar_auto_julgamento(votos);
    let (filtrados, _) = um_voto_por_modelo(&filtrados);
    let filtrados = if config.freio {
        filtrar_familia_do_gerador(&filtrados).0
    } else {
        filtrados
    };
    let familias_restantes = familias(&filtrados);
    let revisao_humana = familias_restantes.len() < 2;
    // O guardrail confere o texto de cada refutação (antes olhava uma string vazia e
    // ficava sempre ativo).
    let guard = filtrados
        .iter()
        .filter_map(|v| v.refutacao_aterrada.as_deref())
        .find_map(guardrail_deterministico);
    let falso_sucesso = detector_falso_sucesso(&filtrados, config.falso_sucesso_min_vestigios);
    let total = filtrados.len();
    let aprovados = filtrados.iter().filter(|v| v.aprovado).count();
    let refutacoes = filtrados
        .iter()
        .filter(|v| !v.aprovado && v.refutacao_aterrada.is_some())
        .count();
    let lentes_cobertas: Vec<LenteCanonica> = filtrados.iter().map(|v| v.lente.clone()).collect();
    let aprovado = refutacoes == 0 && !falso_sucesso && aprovados > 0 && !revisao_humana;
    let confianca = vote_confidence(total, aprovados, refutacoes);
    PanelDecision {
        aprovado,
        confianca,
        votos_totais: total,
        votos_aprovados: aprovados,
        refutacoes_aterradas: refutacoes,
        filtrados_auto_julgamento: auto_filtrados,
        guardrail_ativo: guard.is_some(),
        falso_sucesso_detectado: falso_sucesso,
        lentes_cobertas,
        familias: familias_restantes,
        revisao_humana,
    }
}

/// Compute confidence level from vote counts and refutation presence.
pub fn vote_confidence(total: usize, aprovados: usize, refutacoes: usize) -> Confidencia {
    if total == 0 {
        return Confidencia::Baixa;
    }
    if refutacoes > 0 {
        return Confidencia::Alta;
    }
    let ratio = aprovados as f64 / total as f64;
    if ratio >= 0.75 {
        Confidencia::Alta
    } else if ratio >= 0.5 {
        Confidencia::Media
    } else {
        Confidencia::Baixa
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn mk_vote(
        id: &str,
        gen: Option<&str>,
        apr: bool,
        reff: Option<&str>,
        lente: LenteCanonica,
        vest: usize,
    ) -> JudgeVote {
        JudgeVote {
            judge_id: id.into(),
            gerador_id: gen.map(Into::into),
            aprovado: apr,
            refutacao_aterrada: reff.map(Into::into),
            lente,
            vestigios: (0..vest).map(|i| format!("v{}", i)).collect(),
            modelo: None,
        }
    }

    fn voto_de(modelo: &str, gerador: Option<&str>) -> JudgeVote {
        JudgeVote {
            judge_id: format!("j-{modelo}"),
            gerador_id: gerador.map(Into::into),
            aprovado: true,
            refutacao_aterrada: None,
            lente: LenteCanonica::Funcionalidade,
            vestigios: vec!["rodou os testes".into()],
            modelo: Some(modelo.into()),
        }
    }

    #[test]
    fn uma_familia_so_sobe_para_revisao_humana() {
        let votos = vec![
            voto_de("claude-opus-5-5", None),
            voto_de("openrouter/anthropic/claude-sonnet-5-5", None),
        ];
        let d = aggregate_votes(&PanelConfig::default(), &votos);
        assert!(d.revisao_humana && !d.aprovado, "{d:?}");
        assert_eq!(d.familias, vec!["anthropic".to_string()]);
        let votos = vec![
            voto_de("claude-opus-5-5", None),
            voto_de("z-ai/glm-5.3[1m]", None),
        ];
        let d = aggregate_votes(&PanelConfig::default(), &votos);
        assert!(!d.revisao_humana && d.aprovado, "{d:?}");
    }

    #[test]
    fn duas_rotas_do_mesmo_modelo_sao_um_voto() {
        let votos = vec![
            voto_de("claude-opus-5-5", None),
            voto_de("openrouter/anthropic/claude-opus-5-5[1m]", None),
            voto_de("gpt-6-astra", None),
        ];
        let (ficam, saiu) = um_voto_por_modelo(&votos);
        assert_eq!((ficam.len(), saiu), (2, 1));
        assert_eq!(
            aggregate_votes(&PanelConfig::default(), &votos).votos_totais,
            2
        );
    }

    #[test]
    fn freio_exige_familia_diferente_da_do_gerador() {
        let votos = vec![
            voto_de("claude-opus-5-5", Some("claude-sonnet-5-5")),
            voto_de("gpt-6-astra", Some("claude-sonnet-5-5")),
            voto_de("z-ai/glm-5.3", Some("claude-sonnet-5-5")),
        ];
        let sem = aggregate_votes(&PanelConfig::default(), &votos);
        assert_eq!(sem.votos_totais, 3);
        let com = aggregate_votes(
            &PanelConfig {
                freio: true,
                ..PanelConfig::default()
            },
            &votos,
        );
        assert_eq!(com.votos_totais, 2);
        assert!(!com.familias.contains(&"anthropic".to_string()));
    }
    #[test]
    fn test_guardrail_empty() {
        assert!(guardrail_deterministico("").is_some());
    }
    #[test]
    fn test_guardrail_obvious_bad() {
        assert!(guardrail_deterministico("ok").is_some());
        assert!(guardrail_deterministico("sim").is_some());
    }
    #[test]
    fn test_guardrail_error_content() {
        assert!(guardrail_deterministico("has error here").is_some());
    }
    #[test]
    fn test_guardrail_substantial() {
        assert!(guardrail_deterministico("analise detalhada do modulo X").is_none());
    }
    #[test]
    fn test_falso_sucesso_sem_vestigios() {
        let v = vec![mk_vote(
            "a1",
            None,
            true,
            None,
            LenteCanonica::Funcionalidade,
            0,
        )];
        assert!(detector_falso_sucesso(&v, 1));
    }
    #[test]
    fn test_falso_sucesso_com_vestigios() {
        let v = vec![mk_vote(
            "a1",
            None,
            true,
            None,
            LenteCanonica::Funcionalidade,
            2,
        )];
        assert!(!detector_falso_sucesso(&v, 1));
    }
    #[test]
    fn test_filtrar_auto_julgamento() {
        let v = vec![
            mk_vote(
                "j1",
                Some("j1"),
                true,
                None,
                LenteCanonica::Funcionalidade,
                1,
            ),
            mk_vote(
                "j2",
                Some("j1"),
                true,
                None,
                LenteCanonica::Funcionalidade,
                1,
            ),
        ];
        let (filtrados, count) = filtrar_auto_julgamento(&v);
        assert_eq!(count, 1);
        assert_eq!(filtrados.len(), 1);
        assert_eq!(filtrados[0].judge_id, "j2");
    }
    #[test]
    fn test_aggregate_refutacao_vence() {
        let v = vec![
            mk_vote("j1", None, true, None, LenteCanonica::Funcionalidade, 1),
            mk_vote("j2", None, true, None, LenteCanonica::Funcionalidade, 1),
            mk_vote(
                "j3",
                None,
                false,
                Some("bug"),
                LenteCanonica::Funcionalidade,
                1,
            ),
        ];
        let d = aggregate_votes(&PanelConfig::default(), &v);
        assert!(!d.aprovado);
        assert_eq!(d.refutacoes_aterradas, 1);
    }
    #[test]
    fn test_aggregate_unanime_aprovado() {
        let v = vec![mk_vote(
            "j1",
            None,
            true,
            None,
            LenteCanonica::Funcionalidade,
            1,
        )];
        // 63.5: um voto só é uma família só: não é consenso.
        let d = aggregate_votes(&PanelConfig::default(), &v);
        assert!(!d.aprovado && d.revisao_humana);
        let mut v = v;
        v.push(mk_vote(
            "j2",
            None,
            true,
            None,
            LenteCanonica::Funcionalidade,
            1,
        ));
        // Ids genéricos sem modelo não provam famílias diferentes.
        let d = aggregate_votes(&PanelConfig::default(), &v);
        assert!(!d.aprovado && d.revisao_humana);
        v[0].modelo = Some("claude-opus-5-5".into());
        v[1].modelo = Some("z-ai/glm-5.3[1m]".into());
        let d = aggregate_votes(&PanelConfig::default(), &v);
        assert!(d.aprovado);
        assert_eq!(d.confianca, Confidencia::Alta);
    }
    #[test]
    fn test_aggregate_falso_sucesso_blocks() {
        let v = vec![mk_vote(
            "j1",
            None,
            true,
            None,
            LenteCanonica::Funcionalidade,
            0,
        )];
        let d = aggregate_votes(&PanelConfig::default(), &v);
        assert!(!d.aprovado);
        assert!(d.falso_sucesso_detectado);
    }
    #[test]
    fn test_vote_confidence_alta() {
        assert_eq!(vote_confidence(4, 4, 0), Confidencia::Alta);
        assert_eq!(vote_confidence(3, 3, 1), Confidencia::Alta);
    }
    #[test]
    fn test_vote_confidence_media() {
        assert_eq!(vote_confidence(4, 2, 0), Confidencia::Media);
    }
    #[test]
    fn test_vote_confidence_baixa() {
        assert_eq!(vote_confidence(4, 1, 0), Confidencia::Baixa);
        assert_eq!(vote_confidence(0, 0, 0), Confidencia::Baixa);
    }
    #[test]
    fn test_lente_alcane() {
        assert_eq!(LenteCanonica::Funcionalidade.alcane(), "funcionalidade");
        assert_eq!(LenteCanonica::Seguranca.alcane(), "seguranca");
    }
    #[test]
    fn test_lente_todas() {
        assert_eq!(LenteCanonica::todas().len(), 6);
    }
    #[test]
    fn test_panel_config_default() {
        let c = PanelConfig::default();
        assert_eq!(c.min_votos, 3);
        assert_eq!(c.falso_sucesso_min_vestigios, 1);
    }
    #[test]
    fn test_aggregate_empty() {
        let d = aggregate_votes(&PanelConfig::default(), &[]);
        assert!(!d.aprovado);
        assert_eq!(d.votos_totais, 0);
    }
    #[test]
    fn test_guardrail_english() {
        assert!(guardrail_deterministico("YES").is_some());
        assert!(guardrail_deterministico("TRUE").is_some());
    }
    #[test]
    fn test_guardrail_portuguese() {
        assert!(guardrail_deterministico("SIM").is_some());
    }

    #[test]
    fn juizes_sem_modelo_e_com_id_generico_sao_uma_familia_so() {
        let v = vec![
            mk_vote(
                "judge-0",
                None,
                true,
                None,
                LenteCanonica::Funcionalidade,
                1,
            ),
            mk_vote(
                "judge-1",
                None,
                true,
                None,
                LenteCanonica::Funcionalidade,
                1,
            ),
        ];
        assert_eq!(familias(&v), vec!["desconhecida".to_string()]);
    }

    #[test]
    fn repetido_do_mesmo_modelo_nao_esconde_a_reprovacao() {
        let mut sim = voto_de("claude-opus-5-5", None);
        sim.aprovado = true;
        let mut nao = voto_de("anthropic/Claude-Opus-5.5[1m]", None);
        nao.aprovado = false;
        nao.refutacao_aterrada = Some("quebra".into());
        let (ficam, saiu) = um_voto_por_modelo(&[sim, nao]);
        assert_eq!(saiu, 1);
        assert!(!ficam[0].aprovado);
    }
}
