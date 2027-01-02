//! Numa conversa por voz com o microfone sempre aberto (F102), decide quando o bot baixa a voz,
//! cala ou volta a falar, e quando a pessoa terminou a vez dela. Não toca em nada do navegador.

use zylos_contrato::conversa_voz::{frase_aberta, palavras, reacao, sem_eco, sim_ou_nao, Reacao};

use super::ditado::juntar;
use super::ouvir::Aviso;

/// Silêncio que fecha a vez da pessoa.
const PAUSA_MS: f64 = 300.0;
/// O mesmo, quando a frase parece ter parado no meio ("veja o contrato de").
const PAUSA_NO_MEIO_MS: f64 = 1_800.0;
/// Silêncio, depois de um "aham" ou de um barulho, para o bot voltar ao volume normal.
const VOLTA_MS: f64 = 600.0;
/// Voz por este tempo sem nenhuma palavra é barulho.
const BARULHO_MS: f64 = 6_000.0;

#[derive(Debug, Clone, PartialEq)]
pub enum Acao {
    Abaixar,
    Restaurar,
    Calar,
    /// A pessoa terminou de falar.
    Turno(String),
}

#[derive(Default)]
pub struct Turnos {
    finais: String,
    provisorio: String,
    voz: bool,
    /// Quando a voz começou, parou ou chegou o último texto.
    ultimo: f64,
    baixou: bool,
    /// O bot já foi calado nesta vez: o resto do que ela disser é ouvido até o fim.
    interrompeu: bool,
    /// A voz que não parou era barulho; não baixa de novo até ela parar.
    barulho: bool,
    /// O bot fez uma pergunta de sim ou não: um "sim" por cima dela é resposta, não murmúrio.
    pub pergunta: bool,
}

impl Turnos {
    /// O que a pessoa já disse nesta vez.
    pub fn texto(&self) -> String {
        juntar(&self.finais, &self.provisorio)
    }

    pub fn ouvir(&mut self, aviso: Aviso, agora_ms: f64) {
        match aviso {
            Aviso::Final { texto, .. } => {
                self.finais = juntar(&self.finais, &texto);
                self.provisorio.clear();
            }
            Aviso::Provisorio { texto } => self.provisorio = texto,
            Aviso::Voz { falando } => {
                self.voz = falando;
                self.barulho = false;
            }
            Aviso::Fim | Aviso::Erro { .. } => return,
        }
        self.ultimo = agora_ms;
    }

    /// Chamado a cada aviso e a cada 100 ms. `dito` é o que o bot fala ou falou há pouco, e
    /// `tocando`, se a voz dele está saindo agora.
    pub fn passo(&mut self, dito: &str, tocando: bool, agora_ms: f64) -> Vec<Acao> {
        let mut acoes = Vec::new();
        let parada = !self.voz && self.provisorio.is_empty();
        let quieta = agora_ms - self.ultimo;
        if tocando && !self.interrompeu {
            if self.voz && !self.baixou && !self.barulho {
                self.baixou = true;
                acoes.push(Acao::Abaixar);
            }
            let texto = self.texto();
            let respondeu =
                self.pergunta && parada && sim_ou_nao(&sem_eco(&texto, dito).join(" ")).is_some();
            if respondeu || reacao(&texto, dito, parada) != Reacao::Nada {
                self.interrompeu = true;
                self.baixou = false;
                acoes.push(Acao::Calar);
            } else {
                self.barulho |= self.voz && texto.is_empty() && quieta >= BARULHO_MS;
                if parada && quieta >= VOLTA_MS {
                    self.finais.clear();
                }
                if self.baixou && (self.barulho || (parada && quieta >= VOLTA_MS)) {
                    self.baixou = false;
                    acoes.push(Acao::Restaurar);
                }
            }
            return acoes;
        }
        if std::mem::take(&mut self.baixou) {
            acoes.push(Acao::Restaurar);
        }
        let pausa = if frase_aberta(&self.finais) {
            PAUSA_NO_MEIO_MS
        } else {
            PAUSA_MS
        };
        if parada && quieta >= pausa {
            self.interrompeu = false;
            let frase = std::mem::take(&mut self.finais);
            let dela = sem_eco(&frase, dito);
            if dela.len() == palavras(&frase).len() && !dela.is_empty() {
                acoes.push(Acao::Turno(frase));
            } else if !dela.is_empty() {
                acoes.push(Acao::Turno(dela.join(" ")));
            }
        }
        acoes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DITO: &str = "O contrato termina na sexta e a multa é de dez por cento.";

    fn voz(falando: bool) -> Option<Aviso> {
        Some(Aviso::Voz { falando })
    }
    fn parcial(t: &str) -> Option<Aviso> {
        Some(Aviso::Provisorio { texto: t.into() })
    }
    fn texto(t: &str) -> Option<Aviso> {
        Some(Aviso::Final {
            texto: t.into(),
            duvidoso: false,
        })
    }

    /// Cada linha: quando, o que chegou e se a voz do bot está saindo. Volta (quando, ação).
    fn tocar(roteiro: Vec<(u32, Option<Aviso>, bool)>) -> Vec<(u32, Acao)> {
        let mut t = Turnos::default();
        let mut feitas = Vec::new();
        for (ms, aviso, tocando) in roteiro {
            if let Some(a) = aviso {
                t.ouvir(a, f64::from(ms));
            }
            let acoes = t.passo(DITO, tocando, f64::from(ms));
            feitas.extend(acoes.into_iter().map(|a| (ms, a)));
        }
        feitas
    }

    #[test]
    fn aham_so_abaixa_por_um_instante() {
        let feitas = tocar(vec![
            (0, voz(true), true),
            (300, parcial("aham"), true),
            (500, voz(false), true),
            (900, texto("Aham."), true),
            (1400, None, true),
            (1500, None, true),
            (3000, None, false),
        ]);
        assert_eq!(feitas, [(0, Acao::Abaixar), (1500, Acao::Restaurar)]);
    }

    #[test]
    fn sim_por_cima_da_pergunta_e_resposta() {
        let mut t = Turnos {
            pergunta: true,
            ..Turnos::default()
        };
        let pergunta = "Vou cancelar este pedido: leia o contrato. Confirma?";
        t.ouvir(texto("Confirma.").unwrap(), 0.0);
        assert!(t.passo(pergunta, true, 0.0).is_empty(), "é eco");
        t.passo(pergunta, true, 700.0);
        t.ouvir(texto("Sim.").unwrap(), 800.0);
        assert_eq!(t.passo(pergunta, true, 800.0), [Acao::Calar]);
        assert_eq!(
            t.passo(pergunta, false, 1200.0),
            [Acao::Turno("Sim.".into())]
        );
    }

    #[test]
    fn para_cala_e_a_correcao_que_vem_junto_nao_se_perde() {
        let feitas = tocar(vec![
            (0, voz(true), true),
            (400, parcial("para"), true),
            (500, parcial("para na verdade"), false),
            (900, parcial("para, na verdade é o outro contrato"), false),
            (1200, voz(false), false),
            (1700, texto("Para, na verdade é o outro contrato."), false),
            (1900, None, false),
            (2000, None, false),
            (2500, None, false),
        ]);
        assert_eq!(
            feitas,
            [
                (0, Acao::Abaixar),
                (400, Acao::Calar),
                (
                    2000,
                    Acao::Turno("Para, na verdade é o outro contrato.".into())
                ),
            ]
        );
    }

    #[test]
    fn frase_por_cima_cala_uma_vez_so() {
        let feitas = tocar(vec![
            (0, voz(true), true),
            (400, parcial("é o"), true),
            (700, parcial("é o outro contrato"), true),
            (800, parcial("é o outro contrato"), true),
            (1000, voz(false), false),
            (1500, texto("É o outro contrato."), false),
            (1800, None, false),
        ]);
        assert_eq!(
            feitas,
            [
                (0, Acao::Abaixar),
                (700, Acao::Calar),
                (1800, Acao::Turno("É o outro contrato.".into())),
            ]
        );
    }

    #[test]
    fn barulho_devolve_o_volume() {
        let feitas = tocar(vec![
            (0, voz(true), true),
            (3000, None, true),
            (6000, None, true),
            (7000, None, true),
            (8000, voz(false), true),
            (9000, voz(true), true),
        ]);
        assert_eq!(
            feitas,
            [
                (0, Acao::Abaixar),
                (6000, Acao::Restaurar),
                (9000, Acao::Abaixar)
            ]
        );
    }

    #[test]
    fn eco_nao_cala_nem_vira_pedido() {
        let feitas = tocar(vec![
            (0, voz(true), true),
            (500, parcial("o contrato termina na"), true),
            (900, voz(false), false),
            (1400, texto("O contrato termina na sexta."), false),
            (2000, None, false),
        ]);
        assert_eq!(feitas, [(0, Acao::Abaixar), (900, Acao::Restaurar)]);
    }

    #[test]
    fn frase_cortada_no_meio_espera_o_resto() {
        let feitas = tocar(vec![
            (0, voz(true), false),
            (800, voz(false), false),
            (1300, texto("Veja o contrato de"), false),
            (2500, voz(true), false),
            (3000, voz(false), false),
            (3500, texto("locação."), false),
            (3800, None, false),
        ]);
        assert_eq!(
            feitas,
            [(3800, Acao::Turno("Veja o contrato de locação.".into()))]
        );
    }
}
