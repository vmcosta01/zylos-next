//! Laço de revisão com parada (F50.4).
//!
//! Revisa até 2 rodadas limpas seguidas (sem achado Maior ou Bloqueador). Na 5ª rodada sem
//! essa sequência, ou quando um achado novo exige desfazer um conserto da rodada anterior,
//! pergunta ao Victor: o laço não gira para sempre nem desfaz trabalho sozinho.

use crate::achados::{impede, Achado, Gravidade};
use serde::{Deserialize, Serialize};

/// Quantas rodadas limpas seguidas encerram o laço.
pub const LIMPAS_PARA_PARAR: u32 = 2;

/// Rodada em que, sem as limpas seguidas, o laço pergunta ao Victor.
pub const RODADA_PARA_PERGUNTAR: u32 = 5;

/// Próximo passo do laço de revisão.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Proximo {
    /// Pedir outra rodada de revisão.
    Revisar,
    /// Rodadas limpas seguidas suficientes: encerrar.
    Parar,
    /// O laço não decide sozinho; o motivo vai para o Victor.
    PerguntarAoVictor { motivo: String },
}

/// Estado do laço de revisão de um PR.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Laco {
    /// Rodadas já registradas.
    pub rodada: u32,
    /// Rodadas limpas consecutivas.
    pub limpas_seguidas: u32,
    /// Achados que o autor consertou na rodada anterior.
    #[serde(default)]
    pub consertados: Vec<Achado>,
}

impl Laco {
    /// Registra uma rodada (achados do revisor, já sintetizados, e os consertos que o autor
    /// fez depois dela) e diz o próximo passo.
    pub fn registrar(&mut self, achados: &[Achado], consertados_agora: &[Achado]) -> Proximo {
        self.rodada += 1;
        if impede(achados) {
            self.limpas_seguidas = 0;
        } else {
            self.limpas_seguidas += 1;
        }
        let reaberto = achados.iter().find_map(|novo| {
            self.consertados
                .iter()
                .find(|velho| desfaz_um(novo, velho))
                .map(|velho| (novo, velho))
        });
        let decisao = if let Some((novo, velho)) = reaberto {
            Proximo::PerguntarAoVictor {
                motivo: format!(
                    "o achado em {} pede desfazer o conserto feito em {}",
                    local(novo),
                    local(velho)
                ),
            }
        } else if self.limpas_seguidas >= LIMPAS_PARA_PARAR {
            Proximo::Parar
        } else if self.rodada >= RODADA_PARA_PERGUNTAR {
            Proximo::PerguntarAoVictor {
                motivo: format!(
                    "{} rodadas sem {LIMPAS_PARA_PARAR} limpas seguidas",
                    self.rodada
                ),
            }
        } else {
            Proximo::Revisar
        };
        // Os consertos desta rodada valem só para a rodada seguinte.
        self.consertados = consertados_agora.to_vec();
        decisao
    }
}

/// true se o achado novo (Maior ou Bloqueador) cai no mesmo arquivo do conserto e, quando os
/// dois têm linha, a até 3 linhas dele; sem linha em algum lado, o mesmo arquivo basta.
fn desfaz_um(novo: &Achado, velho: &Achado) -> bool {
    if novo.gravidade < Gravidade::Maior {
        return false;
    }
    match (&novo.arquivo, &velho.arquivo) {
        (Some(a), Some(b)) if a == b => {}
        _ => return false,
    }
    match (novo.linha, velho.linha) {
        (Some(a), Some(b)) => a.abs_diff(b) <= 3,
        _ => true,
    }
}

fn local(a: &Achado) -> String {
    match (&a.arquivo, a.linha) {
        (Some(arq), Some(l)) => format!("{arq}:{l}"),
        (Some(arq), None) => arq.clone(),
        (None, _) => "sem local".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn achado(g: Gravidade, arq: &str, linha: u32) -> Achado {
        Achado {
            gravidade: g,
            arquivo: Some(arq.into()),
            linha: Some(linha),
            evidencia: "evidencia".into(),
            texto: "texto".into(),
            fontes: vec![],
            rebaixado: false,
            recusa: None,
        }
    }

    fn pergunta(p: Proximo) -> String {
        match p {
            Proximo::PerguntarAoVictor { motivo } => motivo,
            outro => panic!("esperava PerguntarAoVictor, veio {outro:?}"),
        }
    }

    /// Laço depois de uma rodada em que o autor consertou a.rs:10.
    fn com_conserto() -> Laco {
        let mut laco = Laco::default();
        let conserto = achado(Gravidade::Maior, "a.rs", 10);
        let rodada = [conserto];
        laco.registrar(&rodada, &rodada);
        laco
    }

    #[test]
    fn duas_limpas_seguidas_param() {
        let mut laco = Laco::default();
        assert_eq!(laco.registrar(&[], &[]), Proximo::Revisar);
        assert_eq!(laco.registrar(&[], &[]), Proximo::Parar);
    }

    #[test]
    fn limpa_suja_limpa_nao_para() {
        let mut laco = Laco::default();
        let sujo = [achado(Gravidade::Maior, "a.rs", 1)];
        assert_eq!(laco.registrar(&[], &[]), Proximo::Revisar);
        assert_eq!(laco.registrar(&sujo, &[]), Proximo::Revisar);
        assert_eq!(laco.limpas_seguidas, 0);
        assert_eq!(laco.registrar(&[], &[]), Proximo::Revisar);
    }

    #[test]
    fn cinco_rodadas_sujas_perguntam_na_quinta() {
        let mut laco = Laco::default();
        let sujo = [achado(Gravidade::Bloqueador, "b.rs", 2)];
        for _ in 0..4 {
            assert_eq!(laco.registrar(&sujo, &[]), Proximo::Revisar);
        }
        assert!(pergunta(laco.registrar(&sujo, &[])).contains("5 rodadas"));
    }

    #[test]
    fn detalhe_sozinho_conta_como_limpa() {
        let mut laco = Laco::default();
        let detalhes = [achado(Gravidade::Detalhe, "c.rs", 9)];
        assert_eq!(laco.registrar(&detalhes, &[]), Proximo::Revisar);
        assert_eq!(laco.registrar(&detalhes, &[]), Proximo::Parar);
    }

    #[test]
    fn maior_perto_do_conserto_pergunta() {
        let mut laco = com_conserto();
        let recaida = [achado(Gravidade::Maior, "a.rs", 12)];
        let motivo = pergunta(laco.registrar(&recaida, &[]));
        assert!(
            motivo.contains("a.rs:12") && motivo.contains("a.rs:10"),
            "{motivo}"
        );
    }

    #[test]
    fn outro_arquivo_linha_distante_ou_detalhe_nao_perguntam() {
        for novo in [
            achado(Gravidade::Maior, "b.rs", 10),
            achado(Gravidade::Maior, "a.rs", 30),
            achado(Gravidade::Detalhe, "a.rs", 11),
        ] {
            let mut laco = com_conserto();
            assert_eq!(laco.registrar(&[novo], &[]), Proximo::Revisar);
        }
    }

    #[test]
    fn consertados_so_valem_para_a_rodada_seguinte() {
        let mut laco = com_conserto();
        assert_eq!(laco.registrar(&[], &[]), Proximo::Revisar);
        let depois = [achado(Gravidade::Maior, "a.rs", 11)];
        assert_eq!(laco.registrar(&depois, &[]), Proximo::Revisar);
    }

    #[test]
    fn serde_laco_ida_e_volta() {
        let laco = com_conserto();
        let texto = serde_json::to_string(&laco).expect("serializa");
        let de_volta: Laco = serde_json::from_str(&texto).expect("desserializa");
        assert_eq!(laco, de_volta);
        let velho: Laco =
            serde_json::from_str(r#"{"rodada":1,"limpas_seguidas":1}"#).expect("sem consertados");
        assert!(velho.consertados.is_empty());
    }
}
