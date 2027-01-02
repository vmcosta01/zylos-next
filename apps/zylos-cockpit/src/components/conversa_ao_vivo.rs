//! A conversa por voz com o microfone sempre aberto (F102): a pessoa fala por cima do bot para
//! calar, corrigir ou cancelar, e ouve a resposta frase a frase enquanto ela é escrita.
//!
//! A voz nunca aprova um passo grave: enviar, apagar, protocolar e pagar esperam o botão.

use std::cell::{Cell, RefCell};
use std::rc::{Rc, Weak};

use gloo_timers::future::TimeoutFuture;
use leptos::prelude::*;
use leptos::task::spawn_local;
use serde_json::{json, Value};
use zylos_contrato::conversa_voz::{intencao, sim_ou_nao, so_murmurio, Frases, Intencao};
use zylos_contrato::historico::{PAPEL_ASSISTENTE, PAPEL_USUARIO};

use super::boca::Boca;
use super::execucao_ao_vivo::{acao, acompanhar, AoVivo, Fim};
use super::ouvir::{Falta, Ouvido};
use super::turnos::{Acao, Turnos};
use super::voice_panel::{VoicePhase, VoiceSpeed};
use crate::ui_error::user_message;

const PASSO_MS: u32 = 100;
/// Volume da voz do bot enquanto se confere se é a pessoa falando.
const BAIXO: f64 = 0.15;
/// Sem nada para falar por este tempo, o bot avisa que ouviu.
const AVISA_MS: f64 = 1_500.0;
/// Mensagens da conversa que vão junto com o próximo pedido.
const MAX_HISTORICO: usize = 20;

/// O que a conversa mostra e lê da tela.
#[derive(Clone, Copy)]
pub struct Tela {
    pub fase: RwSignal<VoicePhase>,
    pub transcricao: RwSignal<String>,
    pub resposta: RwSignal<String>,
    pub erro: RwSignal<Option<String>>,
    pub mudo: RwSignal<bool>,
    pub velocidade: RwSignal<VoiceSpeed>,
    pub execucao: RwSignal<Option<AoVivo>>,
}

/// As frases da mensagem que está sendo escrita.
#[derive(Default)]
struct Falando {
    numero: usize,
    inicio: usize,
    frases: Frases,
}

struct Dentro {
    tela: Tela,
    bot: String,
    boca: Boca,
    ouvido: RefCell<Option<Ouvido>>,
    turnos: RefCell<Turnos>,
    historico: RefCell<Vec<Value>>,
    /// O pedido em andamento, com as correções.
    pedido: RefCell<String>,
    /// O que foi dito enquanto o pedido ainda estava sendo aceito.
    depois: RefCell<Option<String>>,
    comecando: Cell<bool>,
    falando: RefCell<Falando>,
    /// As mensagens até esta, escritas antes de uma correção, não são faladas.
    pular_ate: Cell<usize>,
    /// A pessoa pediu silêncio: o trabalho segue, e a voz só volta no próximo pedido.
    calado: Cell<bool>,
    /// Desde quando o pedido espera a primeira frase; `None` depois que o bot falou.
    sem_falar_desde: Cell<Option<f64>>,
    /// Perguntou "cancelo?" e espera o sim.
    confirmando: Cell<bool>,
    /// Já avisou que há um botão esperando na tela.
    avisou_botao: Cell<bool>,
}

/// Uma conversa aberta; soltar fecha o microfone e cala o bot. O trabalho em andamento segue.
pub struct Conversa(Rc<Dentro>);

impl Drop for Conversa {
    fn drop(&mut self) {
        self.0.ouvido.take();
        self.0.boca.calar();
    }
}

impl Conversa {
    /// Com `bot` vazio, só transcreve.
    pub async fn abrir(tela: Tela, bot: String) -> Result<Self, Falta> {
        let dentro = Rc::new(Dentro {
            tela,
            boca: Boca::nova(bot.clone()),
            bot,
            ouvido: RefCell::default(),
            turnos: RefCell::default(),
            historico: RefCell::default(),
            pedido: RefCell::default(),
            depois: RefCell::default(),
            comecando: Cell::new(false),
            falando: RefCell::default(),
            pular_ate: Cell::new(0),
            calado: Cell::new(false),
            sem_falar_desde: Cell::new(None),
            confirmando: Cell::new(false),
            avisou_botao: Cell::new(false),
        });
        let (ao_aviso, ao_parar) = (Rc::downgrade(&dentro), Rc::downgrade(&dentro));
        let ouvido = Ouvido::conversar(
            move |aviso| {
                if let Some(d) = ao_aviso.upgrade() {
                    d.turnos.borrow_mut().ouvir(aviso, js_sys::Date::now());
                    d.passo();
                }
            },
            move |erro| {
                if let Some(d) = ao_parar.upgrade() {
                    d.boca.calar();
                    d.falhar(&erro.unwrap_or_else(|| {
                        crate::t!("a escuta terminou", "listening ended").into()
                    }));
                }
            },
        )
        .await?;
        *dentro.ouvido.borrow_mut() = Some(ouvido);
        tela.fase.set(VoicePhase::Listening);
        let dele = Rc::downgrade(&dentro);
        spawn_local(async move {
            loop {
                TimeoutFuture::new(PASSO_MS).await;
                let Some(d) = dele.upgrade() else { return };
                d.passo();
            }
        });
        Ok(Self(dentro))
    }

    /// O microfone aberto, para desenhar o som.
    pub fn fluxo(&self) -> Option<web_sys::MediaStream> {
        self.0.ouvido.borrow().as_ref().and_then(Ouvido::fluxo)
    }
}

fn com(d: &Weak<Dentro>, faz: impl FnOnce(&Rc<Dentro>)) {
    if let Some(d) = d.upgrade() {
        faz(&d);
    }
}

impl Dentro {
    fn falhar(&self, erro: &str) {
        self.tela.erro.set(Some(user_message(erro)));
        self.tela.fase.set(VoicePhase::Error);
    }

    /// A execução que ainda roda.
    fn andando(&self) -> Option<String> {
        self.tela.execucao.with_untracked(|e| {
            e.as_ref()
                .filter(|e| e.fim.is_none())
                .map(|e| e.execucao_id.clone())
        })
    }

    fn dizer(&self, frase: impl Into<String>) {
        self.sem_falar_desde.set(None);
        if !self.tela.mudo.get_untracked() {
            self.boca.dizer(frase.into());
        }
    }

    fn passo(self: &Rc<Self>) {
        if self.tela.fase.get_untracked() == VoicePhase::Error {
            return;
        }
        self.boca
            .velocidade(self.tela.velocidade.get_untracked().rate());
        if self.tela.mudo.get_untracked() && self.boca.tocando() {
            self.boca.calar();
        }
        self.turnos.borrow_mut().pergunta = self.confirmando.get();
        let acoes = self.turnos.borrow_mut().passo(
            &self.boca.dito(),
            self.boca.tocando(),
            js_sys::Date::now(),
        );
        let ouvindo = self.turnos.borrow().texto();
        if !ouvindo.is_empty() && self.tela.transcricao.with_untracked(|t| *t != ouvindo) {
            self.tela.transcricao.set(ouvindo);
        }
        for acao in acoes {
            match acao {
                Acao::Abaixar => self.boca.volume(BAIXO),
                Acao::Restaurar => self.boca.volume(1.0),
                Acao::Calar => self.calar(),
                Acao::Turno(frase) => self.turno(frase),
            }
        }
        self.falar_o_que_chegou(false);
        self.avisar_botao();
        let espera = self.sem_falar_desde.get();
        if espera.is_some_and(|desde| js_sys::Date::now() - desde > AVISA_MS) {
            self.dizer(crate::t!("Certo, vou ver.", "Right, let me check."));
        }
        let fase = if self.boca.tocando() {
            VoicePhase::Speaking
        } else if self.comecando.get() || self.andando().is_some() {
            VoicePhase::Processing
        } else {
            VoicePhase::Listening
        };
        if self.tela.fase.get_untracked() != fase {
            self.tela.fase.set(fase);
        }
    }

    fn calar(&self) {
        self.boca.calar();
        self.boca.volume(1.0);
        self.calado.set(true);
        self.sem_falar_desde.set(None);
    }

    /// A pessoa terminou uma frase.
    fn turno(self: &Rc<Self>, frase: String) {
        self.tela.transcricao.set(frase.clone());
        if self.bot.is_empty() {
            return;
        }
        if self.confirmando.take() {
            match sim_ou_nao(&frase) {
                Some(true) => return self.cancelar(),
                Some(false) => {
                    self.calado.set(false);
                    return self.dizer(crate::t!("Certo, continuo.", "Right, I'll keep going."));
                }
                // Mudou de assunto: não cancela e segue como pedido.
                None => {}
            }
        }
        match intencao(&frase) {
            Intencao::Calar => self.calar(),
            Intencao::Cancelar => {
                self.calar();
                if self.andando().is_none() {
                    return self.dizer(crate::t!(
                        "Não há trabalho em andamento.",
                        "There is no work in progress."
                    ));
                }
                self.confirmando.set(true);
                let pedido = resumo(&self.pedido.borrow());
                let pergunta = crate::tf!(
                    "Vou cancelar este pedido: {pedido}. Confirma?",
                    "I will cancel this request: {pedido}. Is that right?"
                );
                // Na tela também: com o som desligado, ninguém ouviria a pergunta.
                self.tela.resposta.set(pergunta.clone());
                self.dizer(pergunta);
            }
            Intencao::Fala if self.espera_botao() && sim_ou_nao(&frase).is_some() => {
                self.dizer(crate::t!(
                    "Esse passo só anda com o botão na tela.",
                    "That step only moves with the button on the screen."
                ));
            }
            // "Aham" enquanto ele trabalha não é correção.
            Intencao::Fala if self.andando().is_some() && so_murmurio(&frase) => {}
            Intencao::Fala => self.pedir(frase),
        }
    }

    fn espera_botao(&self) -> bool {
        self.tela.execucao.with_untracked(|e| {
            e.as_ref().is_some_and(|e| {
                e.fim.is_none()
                    && (e.aprovacao.is_some() || e.pergunta.is_some() || e.pedido.is_some())
            })
        })
    }

    fn avisar_botao(&self) {
        let espera = self.espera_botao();
        if espera && !self.avisou_botao.get() && !self.calado.get() {
            let pergunta = self.tela.execucao.with_untracked(|e| {
                e.as_ref()
                    .and_then(|e| e.pergunta.as_ref())
                    .map(|p| p.texto.clone())
            });
            if let Some(p) = pergunta {
                self.dizer(p);
            }
            self.dizer(crate::t!(
                "Preciso da sua resposta na tela para continuar.",
                "I need your answer on the screen to continue."
            ));
        }
        self.avisou_botao.set(espera);
    }

    /// Com um trabalho em andamento, a frase o corrige; sem ele, começa outro.
    fn pedir(self: &Rc<Self>, frase: String) {
        if self.comecando.get() {
            let junto = match self.depois.take() {
                Some(antes) => format!("{antes} {frase}"),
                None => frase,
            };
            *self.depois.borrow_mut() = Some(junto);
            return;
        }
        self.boca.calar();
        self.calado.set(false);
        let Some(id) = self.andando() else {
            return self.comecar(frase);
        };
        let d = Rc::downgrade(self);
        // O que o bot escrevia antes da correção não vale mais.
        self.pular_ate.set(self.falando.borrow().numero);
        spawn_local(async move {
            let r = acao(&id, "orientar", json!({ "texto": frase })).await;
            com(&d, |d| match r {
                Ok(()) => {
                    d.pedido.borrow_mut().push_str(&format!(". {frase}"));
                    d.dizer(crate::t!("Certo, ajustando.", "Right, adjusting."));
                }
                // Terminou bem na hora: a correção vira um pedido novo, com a conversa junto.
                Err(_) if d.andando().is_none() => d.comecar(frase),
                Err(e) => {
                    d.tela.erro.set(Some(user_message(&e)));
                    d.dizer(crate::t!(
                        "Não consegui passar a correção.",
                        "I could not pass on the correction."
                    ));
                }
            });
        });
    }

    fn comecar(self: &Rc<Self>, frase: String) {
        self.comecando.set(true);
        self.tela.erro.set(None);
        self.tela.resposta.set(String::new());
        *self.pedido.borrow_mut() = frase.clone();
        *self.falando.borrow_mut() = Falando::default();
        self.pular_ate.set(0);
        self.sem_falar_desde.set(Some(js_sys::Date::now()));
        let caminho = format!(
            "/api/v1/bots/{}/executar",
            crate::auth::url_encode(&self.bot)
        );
        let corpo = json!({
            "tarefa": frase,
            "historico": *self.historico.borrow(),
            "estilo": "conciso",
        });
        let d = Rc::downgrade(self);
        spawn_local(async move {
            let r: Result<Value, String> =
                crate::gateway_http::post_json_detalhado(&caminho, &corpo).await;
            com(&d, |d| {
                d.comecando.set(false);
                let id = r.and_then(|v| {
                    v["execucao_id"]
                        .as_str()
                        .map(str::to_string)
                        .ok_or_else(|| "resposta sem execucao_id".to_string())
                });
                let seguiu = id.and_then(|id| {
                    let execucao = d.tela.execucao;
                    execucao.set(Some(AoVivo::novo(id)));
                    let d = Rc::downgrade(d);
                    acompanhar(execucao, move |e| com(&d, |d| d.terminou(&e)))
                });
                if let Err(e) = seguiu {
                    d.tela.erro.set(Some(user_message(&e)));
                    d.dizer(crate::t!(
                        "Não consegui começar. O motivo está na tela.",
                        "I could not start. The reason is on the screen."
                    ));
                }
                if let Some(frase) = d.depois.take() {
                    d.turno(frase);
                }
            });
        });
    }

    fn cancelar(self: &Rc<Self>) {
        let Some(id) = self.andando() else {
            return self.dizer(crate::t!("Já tinha terminado.", "It had already finished."));
        };
        let d = Rc::downgrade(self);
        spawn_local(async move {
            let r = acao(&id, "cancelar", json!({})).await;
            com(&d, |d| match r {
                Ok(()) => d.dizer(crate::t!("Cancelado.", "Cancelled.")),
                Err(e) => {
                    d.tela.erro.set(Some(user_message(&e)));
                    d.dizer(crate::t!(
                        "Não consegui cancelar. Use o botão na tela.",
                        "I could not cancel. Use the button on the screen."
                    ));
                }
            });
        });
    }

    /// Fala as frases novas da resposta.
    fn falar_o_que_chegou(&self, fim: bool) {
        // Até o pedido novo ser aceito, a tela ainda tem a resposta do anterior.
        if self.comecando.get() {
            return;
        }
        let prontas = self.tela.execucao.with_untracked(|e| {
            let Some(e) = e else { return Vec::new() };
            let mut f = self.falando.borrow_mut();
            let mut prontas = Vec::new();
            let (numero, inicio) = e.mensagem;
            if f.numero != numero {
                // O fim da mensagem anterior, que pode não ter ponto.
                if let Some(antes) = e.texto.get(f.inicio..inicio) {
                    if f.numero > self.pular_ate.get() {
                        prontas = f.frases.novas(antes, true);
                    }
                }
                *f = Falando {
                    numero,
                    inicio,
                    frases: Frases::default(),
                };
            }
            // Um descarte pode ter deixado o texto menor que o começo da mensagem.
            let novas = f.frases.novas(e.texto.get(inicio..).unwrap_or(""), fim);
            if numero > self.pular_ate.get() {
                prontas.extend(novas);
            }
            prontas
        });
        if !self.calado.get() {
            prontas.into_iter().for_each(|p| self.dizer(p));
        }
    }

    fn terminou(self: &Rc<Self>, execucao: &AoVivo) {
        let texto = execucao.texto_final();
        self.falar_o_que_chegou(true);
        let falhou =
            matches!(&execucao.fim, Some(Fim::Erro { codigo, .. }) if codigo != "cancelada");
        if falhou && !self.calado.get() {
            // O motivo pode trazer código, que não serve para ouvir.
            self.dizer(crate::t!(
                "Não deu certo. O motivo está na tela.",
                "It did not work. The reason is on the screen."
            ));
        } else if self.sem_falar_desde.take().is_some() && !self.calado.get() {
            // Nada foi escrito aos poucos: fala a resposta inteira.
            for frase in Frases::default().novas(&texto, true) {
                self.dizer(frase);
            }
        }
        self.confirmando.set(false);
        self.tela.resposta.set(texto.clone());
        // O painel ao vivo já mostrou o mesmo texto: fica só a resposta.
        self.tela.execucao.set(None);
        let pedido = self.pedido.take();
        if texto.trim().is_empty() {
            return;
        }
        let mut h = self.historico.borrow_mut();
        h.push(json!({ "papel": PAPEL_USUARIO, "texto": pedido }));
        h.push(json!({ "papel": PAPEL_ASSISTENTE, "texto": texto }));
        let excesso = h.len().saturating_sub(MAX_HISTORICO);
        h.drain(..excesso);
    }
}

/// Começo do pedido, para repetir em voz alta antes de cancelar.
fn resumo(pedido: &str) -> String {
    const MAX: usize = 80;
    let pedido = pedido.trim().trim_end_matches(['.', '?', '!']);
    if pedido.chars().count() <= MAX {
        return pedido.to_string();
    }
    let corte: String = pedido.chars().take(MAX).collect();
    corte
        .rsplit_once(' ')
        .map_or(corte.as_str(), |(antes, _)| antes)
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::resumo;

    #[test]
    fn resumo_do_pedido_para_confirmar() {
        assert_eq!(resumo("Leia o contrato."), "Leia o contrato");
        let longo = resumo(&"palavra ".repeat(30));
        assert!(longo.chars().count() <= 80 && longo.ends_with("palavra"));
    }
}
