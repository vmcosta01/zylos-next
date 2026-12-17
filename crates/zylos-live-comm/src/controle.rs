//! F49.15: controle remoto durante a chamada, com aprovação e prazo.
//!
//! Alguém pede o controle da tela do dono; só o dono concede, por alguns minutos; o
//! controle expira sozinho e volta ao dono quando ele mexe no mouse (o humano tem
//! prioridade). Cada ação traz um identificador único: se a resposta se perde, repetir a
//! mesma ação é recusado como "repetida" em vez de clicar duas vezes. Quem age a partir
//! de uma observação da tela (um agente com uma foto) precisa de uma observação recente.
//!
//! Este módulo só decide; quem mexe no mouse e no teclado é o gateway.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

/// Prazo da concessão quando o dono não diz outro.
pub const MINUTOS_PADRAO: u32 = 5;
/// Prazo máximo de uma concessão.
pub const MAX_MINUTOS: u32 = 30;
/// Idade máxima da observação em que uma ação se baseia.
pub const OBSERVACAO_VALIDA: Duration = Duration::from_secs(30);
/// Quantos identificadores de ação ficam lembrados para recusar repetições.
pub const IDS_LEMBRADOS: usize = 256;
/// Tamanho máximo de um identificador de ação.
pub const MAX_ID: usize = 64;

/// Situação do controle da tela do dono.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Situacao {
    /// O dono tem a tela.
    Livre,
    /// `por` pediu e espera a resposta do dono.
    Pedido { por: String },
    /// `para` controla até `ate`.
    Concedido { para: String, ate: Instant },
}

/// Por que um pedido ou ação foi recusado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Recusa {
    /// Já há um pedido ou uma concessão de outra pessoa.
    Ocupado,
    /// Não há pedido para responder.
    NinguemPediu,
    /// Quem mandou a ação não está com o controle.
    SemControle,
    /// O controle venceu.
    Vencido,
    /// Esta ação (mesmo id) já foi recebida.
    Repetida,
    /// Identificador vazio ou grande demais.
    IdInvalido,
    /// A observação em que a ação se baseia é velha.
    ObservacaoVelha,
}

impl Recusa {
    /// Texto curto para quem pediu.
    pub fn texto(&self) -> &'static str {
        match self {
            Recusa::Ocupado => "outra pessoa já pediu ou está com o controle",
            Recusa::NinguemPediu => "ninguém pediu o controle",
            Recusa::SemControle => "você não está com o controle",
            Recusa::Vencido => "o tempo do controle acabou",
            Recusa::Repetida => "esta ação já foi recebida (talvez já tenha sido feita)",
            Recusa::IdInvalido => "ação sem identificador válido",
            Recusa::ObservacaoVelha => "a tela vista é velha; olhe de novo antes de agir",
        }
    }
}

/// O controle da tela do dono numa sala.
#[derive(Debug, Clone)]
pub struct Controle {
    situacao: Situacao,
    ids: VecDeque<String>,
}

impl Default for Controle {
    fn default() -> Self {
        Self {
            situacao: Situacao::Livre,
            ids: VecDeque::new(),
        }
    }
}

impl Controle {
    /// Situação agora (já considerando o prazo).
    pub fn situacao(&self, agora: Instant) -> Situacao {
        match &self.situacao {
            Situacao::Concedido { ate, .. } if agora >= *ate => Situacao::Livre,
            s => s.clone(),
        }
    }

    /// `quem` pede o controle. Um pedido novo da mesma pessoa só repete o anterior.
    pub fn pedir(&mut self, quem: &str, agora: Instant) -> Result<(), Recusa> {
        match self.situacao(agora) {
            Situacao::Livre => {
                self.situacao = Situacao::Pedido {
                    por: quem.to_string(),
                };
                Ok(())
            }
            Situacao::Pedido { por } if por == quem => Ok(()),
            _ => Err(Recusa::Ocupado),
        }
    }

    /// O dono responde ao pedido. Aceito: devolve quem ganhou e até quando. `minutos` vai
    /// de 1 a [`MAX_MINUTOS`]; 0 vira [`MINUTOS_PADRAO`].
    pub fn responder(
        &mut self,
        aceito: bool,
        minutos: u32,
        agora: Instant,
    ) -> Result<Option<(String, Instant)>, Recusa> {
        let Situacao::Pedido { por } = self.situacao(agora) else {
            return Err(Recusa::NinguemPediu);
        };
        if !aceito {
            self.situacao = Situacao::Livre;
            return Ok(None);
        }
        let minutos = if minutos == 0 {
            MINUTOS_PADRAO
        } else {
            minutos.min(MAX_MINUTOS)
        };
        let ate = agora + Duration::from_secs(u64::from(minutos) * 60);
        self.situacao = Situacao::Concedido {
            para: por.clone(),
            ate,
        };
        self.ids.clear();
        Ok(Some((por, ate)))
    }

    /// Termina o controle ou o pedido (o dono, quem controla, quem pediu, ou alguém que
    /// saiu da sala). Devolve quem perdeu o controle ou o pedido, se havia.
    pub fn devolver(&mut self, quem: &str, e_dono: bool, agora: Instant) -> Option<String> {
        let alvo = match self.situacao(agora) {
            Situacao::Concedido { para, .. } => para,
            Situacao::Pedido { por } => por,
            Situacao::Livre => {
                self.situacao = Situacao::Livre;
                return None;
            }
        };
        if e_dono || alvo == quem {
            self.situacao = Situacao::Livre;
            self.ids.clear();
            return Some(alvo);
        }
        None
    }

    /// O dono mexeu no mouse: o controle volta para ele na hora e as ações pendentes de
    /// quem controlava deixam de valer. Devolve quem perdeu o controle.
    pub fn humano_mexeu(&mut self, agora: Instant) -> Option<String> {
        match self.situacao(agora) {
            Situacao::Concedido { para, .. } => {
                self.situacao = Situacao::Livre;
                self.ids.clear();
                Some(para)
            }
            _ => None,
        }
    }

    /// O prazo venceu? Devolve quem perdeu o controle (uma vez só).
    pub fn vencer(&mut self, agora: Instant) -> Option<String> {
        if let Situacao::Concedido { para, ate } = &self.situacao {
            if agora >= *ate {
                let para = para.clone();
                self.situacao = Situacao::Livre;
                self.ids.clear();
                return Some(para);
            }
        }
        None
    }

    /// Confere uma ação de `quem`. `observada_em` é quando foi vista a tela em que a ação
    /// se baseia (agente com foto); pessoas olhando o vídeo ao vivo mandam `None`.
    pub fn acao(
        &mut self,
        quem: &str,
        id: &str,
        observada_em: Option<Instant>,
        agora: Instant,
    ) -> Result<(), Recusa> {
        if id.is_empty() || id.len() > MAX_ID {
            return Err(Recusa::IdInvalido);
        }
        match &self.situacao {
            Situacao::Concedido { para, ate } if para == quem => {
                if agora >= *ate {
                    return Err(Recusa::Vencido);
                }
            }
            _ => return Err(Recusa::SemControle),
        }
        if self.ids.iter().any(|i| i == id) {
            return Err(Recusa::Repetida);
        }
        if observada_em.is_some_and(|t| agora.saturating_duration_since(t) > OBSERVACAO_VALIDA) {
            return Err(Recusa::ObservacaoVelha);
        }
        if self.ids.len() >= IDS_LEMBRADOS {
            self.ids.pop_front();
        }
        self.ids.push_back(id.to_string());
        Ok(())
    }
}

/// Ponto normalizado (0..=1 na imagem da tela) para pixels de uma tela `largura`×`altura`.
/// Fora do intervalo ou não finito: `None`.
pub fn ponto_na_tela(x: f64, y: f64, largura: u32, altura: u32) -> Option<(i32, i32)> {
    if !(x.is_finite() && y.is_finite()) || !(0.0..=1.0).contains(&x) || !(0.0..=1.0).contains(&y) {
        return None;
    }
    if largura == 0 || altura == 0 {
        return None;
    }
    let px = (x * f64::from(largura - 1)).round() as i32;
    let py = (y * f64::from(altura - 1)).round() as i32;
    Some((px, py))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pede_o_dono_concede_e_vence_no_prazo() {
        let t0 = Instant::now();
        let mut c = Controle::default();
        assert_eq!(c.responder(true, 5, t0), Err(Recusa::NinguemPediu));
        c.pedir("b", t0).unwrap();
        assert_eq!(c.pedir("c", t0), Err(Recusa::Ocupado));
        let (para, ate) = c.responder(true, 5, t0).unwrap().unwrap();
        assert_eq!(para, "b");
        assert_eq!(ate, t0 + Duration::from_secs(300));
        c.acao("b", "1", None, t0).unwrap();
        assert_eq!(c.acao("c", "2", None, t0), Err(Recusa::SemControle));
        let depois = t0 + Duration::from_secs(301);
        assert_eq!(c.acao("b", "3", None, depois), Err(Recusa::Vencido));
        assert_eq!(c.situacao(depois), Situacao::Livre);
        assert_eq!(c.vencer(depois), Some("b".into()));
        assert_eq!(c.vencer(depois), None);
        // Livre de novo: outra pessoa pode pedir.
        c.pedir("c", depois).unwrap();
    }

    #[test]
    fn prazo_fica_entre_1_e_30_minutos() {
        let t0 = Instant::now();
        let mut c = Controle::default();
        c.pedir("b", t0).unwrap();
        let (_, ate) = c.responder(true, 0, t0).unwrap().unwrap();
        assert_eq!(
            ate,
            t0 + Duration::from_secs(u64::from(MINUTOS_PADRAO) * 60)
        );
        c.devolver("b", false, t0).unwrap();
        c.pedir("b", t0).unwrap();
        let (_, ate) = c.responder(true, 999, t0).unwrap().unwrap();
        assert_eq!(ate, t0 + Duration::from_secs(u64::from(MAX_MINUTOS) * 60));
    }

    #[test]
    fn recusa_e_devolucao() {
        let t0 = Instant::now();
        let mut c = Controle::default();
        c.pedir("b", t0).unwrap();
        assert_eq!(c.responder(false, 5, t0), Ok(None));
        assert_eq!(c.situacao(t0), Situacao::Livre);
        c.pedir("b", t0).unwrap();
        c.responder(true, 5, t0).unwrap();
        // Outra pessoa não devolve o controle de b; o dono e o próprio b, sim.
        assert_eq!(c.devolver("c", false, t0), None);
        assert_eq!(c.devolver("x", true, t0), Some("b".into()));
        assert_eq!(c.acao("b", "1", None, t0), Err(Recusa::SemControle));
    }

    #[test]
    fn humano_mexendo_tira_o_controle_e_invalida_o_que_estava_pendente() {
        let t0 = Instant::now();
        let mut c = Controle::default();
        c.pedir("b", t0).unwrap();
        c.responder(true, 5, t0).unwrap();
        assert_eq!(c.humano_mexeu(t0), Some("b".into()));
        assert_eq!(c.humano_mexeu(t0), None);
        assert_eq!(c.acao("b", "1", None, t0), Err(Recusa::SemControle));
    }

    #[test]
    fn acao_repetida_e_observacao_velha_sao_recusadas() {
        let t0 = Instant::now();
        let mut c = Controle::default();
        c.pedir("agente", t0).unwrap();
        c.responder(true, 5, t0).unwrap();
        let agora = t0 + Duration::from_secs(40);
        c.acao("agente", "a1", Some(t0 + Duration::from_secs(20)), agora)
            .unwrap();
        assert_eq!(
            c.acao("agente", "a1", Some(agora), agora),
            Err(Recusa::Repetida)
        );
        assert_eq!(
            c.acao("agente", "a2", Some(t0), agora),
            Err(Recusa::ObservacaoVelha)
        );
        assert_eq!(c.acao("agente", "", None, agora), Err(Recusa::IdInvalido));
        assert_eq!(
            c.acao("agente", &"x".repeat(65), None, agora),
            Err(Recusa::IdInvalido)
        );
    }

    #[test]
    fn ids_lembrados_tem_teto() {
        let t0 = Instant::now();
        let mut c = Controle::default();
        c.pedir("b", t0).unwrap();
        c.responder(true, 5, t0).unwrap();
        for i in 0..(IDS_LEMBRADOS + 10) {
            c.acao("b", &i.to_string(), None, t0).unwrap();
        }
        assert!(c.ids.len() <= IDS_LEMBRADOS);
    }

    #[test]
    fn ponto_normalizado_vira_pixel() {
        assert_eq!(ponto_na_tela(0.0, 0.0, 1920, 1080), Some((0, 0)));
        assert_eq!(ponto_na_tela(1.0, 1.0, 1920, 1080), Some((1919, 1079)));
        assert_eq!(ponto_na_tela(0.5, 0.5, 101, 101), Some((50, 50)));
        assert_eq!(ponto_na_tela(1.2, 0.5, 100, 100), None);
        assert_eq!(ponto_na_tela(f64::NAN, 0.5, 100, 100), None);
        assert_eq!(ponto_na_tela(0.5, 0.5, 0, 100), None);
    }
}
