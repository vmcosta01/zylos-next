//! A ligação do painel com o zylos, pela ponte que o navegador abre.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use futures::channel::mpsc::{unbounded, UnboundedReceiver, UnboundedSender};
use futures::{Stream, StreamExt};
use leptos::prelude::*;
use serde_json::Value;
use wasm_bindgen::prelude::*;
use zylos_extensao_nucleo::mensagem::{DaPonte, DoPainel, Metodo, Situacao};

use crate::navegador::js;

/// De quanto em quanto tempo o painel confere a ligação, ou tenta de novo, em ms.
const CONFERIR_A_CADA: u32 = 3_000;
const CAIU: &str = "A ligação com o zylos caiu.";

/// A ligação com o zylos. Cai e volta sozinha.
#[derive(Clone)]
pub struct Canal {
    situacao: RwSignal<Situacao>,
    porta: Rc<RefCell<Option<Porta>>>,
    pedidos: Rc<Pedidos>,
}

/// O canal aberto, com quem ouve as mensagens dele.
struct Porta {
    js: JsValue,
    _ao_receber: Closure<dyn FnMut(String)>,
    _ao_cair: Closure<dyn FnMut(String)>,
}

/// Quem espera a resposta de cada pedido em andamento.
#[derive(Default)]
struct Pedidos {
    ultimo: Cell<u64>,
    esperando: RefCell<HashMap<u64, UnboundedSender<DaPonte>>>,
}

impl Canal {
    /// Abre a ligação e continua tentando enquanto o painel existir.
    pub fn abrir() -> Self {
        let canal = Self {
            situacao: RwSignal::new(Situacao::Desligado),
            porta: Rc::default(),
            pedidos: Rc::default(),
        };
        canal.ligar();
        // O sim, o "desligar" e o zylos fechado acontecem fora daqui, e ninguém avisa o painel.
        let vigia = canal.clone();
        wasm_bindgen_futures::spawn_local(async move {
            loop {
                gloo_timers::future::TimeoutFuture::new(CONFERIR_A_CADA).await;
                vigia.cumprimentar();
            }
        });
        canal
    }

    /// Como está a ligação, para a tela.
    pub fn situacao(&self) -> Signal<Situacao> {
        self.situacao.into()
    }

    /// Faz um pedido e espera a resposta inteira. O erro vem em frase para a pessoa.
    pub async fn pedir(
        &self,
        metodo: Metodo,
        rota: &str,
        corpo: Option<Value>,
    ) -> Result<Value, String> {
        resposta(self.comecar(metodo, rota, corpo)?).await
    }

    /// Ouve os eventos de uma rota até ela acabar. Largar o futuro cancela o pedido.
    pub async fn ouvir(&self, rota: &str, ao_chegar: impl FnMut(Value)) -> Result<(), String> {
        eventos(self.comecar(Metodo::Get, rota, None)?, ao_chegar).await
    }

    fn ligar(&self) {
        let canal = self.clone();
        let ao_receber = Closure::new(move |texto: String| canal.receber(&texto));
        let canal = self.clone();
        let ao_cair = Closure::new(move |_motivo: String| canal.cair());
        let Ok(js) = js::ligar(&ao_receber, &ao_cair) else {
            return self.cair();
        };
        *self.porta.borrow_mut() = Some(Porta {
            js,
            _ao_receber: ao_receber,
            _ao_cair: ao_cair,
        });
        self.cumprimentar();
    }

    /// Pede a situação à ponte. Se ela caiu, quem avisa é o `ao_cair`.
    fn cumprimentar(&self) {
        let _ = self.enviar(&DoPainel::Ola {
            versao: js::versao(),
        });
    }

    fn mudar(&self, situacao: Situacao) {
        if self.situacao.get_untracked() != situacao {
            self.situacao.set(situacao);
        }
    }

    fn receber(&self, texto: &str) {
        match serde_json::from_str(texto) {
            Ok(DaPonte::Situacao { situacao }) => self.mudar(situacao),
            Ok(mensagem) => self.pedidos.entregar(mensagem),
            Err(_) => {}
        }
    }

    fn cair(&self) {
        self.mudar(Situacao::Desligado);
        self.pedidos.largar_todos();
        let canal = self.clone();
        // Fora do aviso do navegador, para poder soltar as funções que ele chama.
        wasm_bindgen_futures::spawn_local(async move {
            gloo_timers::future::TimeoutFuture::new(CONFERIR_A_CADA).await;
            canal.ligar();
        });
    }

    fn enviar(&self, mensagem: &DoPainel) -> Result<(), String> {
        let texto = serde_json::to_string(mensagem).map_err(|e| e.to_string())?;
        let porta = self.porta.borrow();
        let porta = porta.as_ref().ok_or(CAIU)?;
        js::enviar(&porta.js, &texto).map_err(|_| CAIU.to_string())
    }

    fn comecar(&self, metodo: Metodo, rota: &str, corpo: Option<Value>) -> Result<Espera, String> {
        let (id, chegadas) = self.pedidos.novo();
        let espera = Espera {
            id,
            canal: self.clone(),
            chegadas,
        };
        self.enviar(&DoPainel::Pedir {
            id,
            metodo,
            rota: rota.to_string(),
            corpo,
        })?;
        Ok(espera)
    }
}

impl Pedidos {
    fn novo(&self) -> (u64, UnboundedReceiver<DaPonte>) {
        let id = self.ultimo.get() + 1;
        self.ultimo.set(id);
        let (envio, chegadas) = unbounded();
        self.esperando.borrow_mut().insert(id, envio);
        (id, chegadas)
    }

    fn entregar(&self, mensagem: DaPonte) {
        let (id, acabou) = match &mensagem {
            DaPonte::Inicio { id, .. } | DaPonte::Parte { id, .. } => (*id, false),
            DaPonte::Fim { id } | DaPonte::Falha { id: Some(id), .. } => (*id, true),
            DaPonte::Falha { id: None, .. } | DaPonte::Situacao { .. } => return,
        };
        let mut esperando = self.esperando.borrow_mut();
        if let Some(envio) = esperando.get(&id) {
            // Só falha se quem esperava já desistiu.
            let _ = envio.unbounded_send(mensagem);
        }
        if acabou {
            esperando.remove(&id);
        }
    }

    /// Devolve se ainda estava em andamento.
    fn largar(&self, id: u64) -> bool {
        self.esperando.borrow_mut().remove(&id).is_some()
    }

    fn largar_todos(&self) {
        self.esperando.borrow_mut().clear();
    }
}

/// As mensagens de um pedido. Largada antes do fim, cancela o pedido no zylos.
struct Espera {
    id: u64,
    canal: Canal,
    chegadas: UnboundedReceiver<DaPonte>,
}

impl Stream for Espera {
    type Item = DaPonte;

    fn poll_next(
        mut self: std::pin::Pin<&mut Self>,
        contexto: &mut std::task::Context<'_>,
    ) -> std::task::Poll<Option<DaPonte>> {
        self.chegadas.poll_next_unpin(contexto)
    }
}

impl Drop for Espera {
    fn drop(&mut self) {
        if self.canal.pedidos.largar(self.id) {
            // Sem ligação não há o que cancelar.
            let _ = self.canal.enviar(&DoPainel::Cancelar { id: self.id });
        }
    }
}

/// Junta a resposta e separa sucesso de erro.
async fn resposta(mut chegadas: impl Stream<Item = DaPonte> + Unpin) -> Result<Value, String> {
    let (mut status, mut corpo) = (0, String::new());
    while let Some(mensagem) = chegadas.next().await {
        match mensagem {
            DaPonte::Inicio { status: s, .. } => status = s,
            DaPonte::Parte { texto, .. } => corpo.push_str(&texto),
            DaPonte::Falha { erro, .. } => return Err(erro),
            DaPonte::Fim { .. } => return conferir(status, &corpo),
            DaPonte::Situacao { .. } => {}
        }
    }
    Err(CAIU.to_string())
}

fn conferir(status: u16, corpo: &str) -> Result<Value, String> {
    let valor = serde_json::from_str(corpo).unwrap_or(Value::Null);
    if (200..300).contains(&status) {
        return Ok(valor);
    }
    let frase = ["error", "detail"].iter().find_map(|c| valor[*c].as_str());
    Err(frase.map_or_else(
        || format!("O zylos respondeu com erro {status}."),
        str::to_string,
    ))
}

/// Entrega cada evento do fluxo assim que fica completo.
async fn eventos(
    mut chegadas: impl Stream<Item = DaPonte> + Unpin,
    mut ao_chegar: impl FnMut(Value),
) -> Result<(), String> {
    let (mut status, mut pendente) = (0, String::new());
    while let Some(mensagem) = chegadas.next().await {
        match mensagem {
            DaPonte::Inicio { status: s, .. } => status = s,
            DaPonte::Parte { texto, .. } => pendente.push_str(&texto),
            DaPonte::Falha { erro, .. } => return Err(erro),
            DaPonte::Fim { .. } => return conferir(status, &pendente).map(|_| ()),
            DaPonte::Situacao { .. } => {}
        }
        // Resposta de erro não é fluxo: fica inteira para o fim.
        while let (200, Some(fim)) = (status, pendente.find("\n\n")) {
            let evento: String = pendente.drain(..fim + 2).collect();
            dados(&evento).into_iter().for_each(&mut ao_chegar);
        }
    }
    Err(CAIU.to_string())
}

/// O JSON das linhas `data:`; `None` no sinal de vida, que não tem dado.
fn dados(evento: &str) -> Option<Value> {
    let linhas: Vec<&str> = evento
        .lines()
        .filter_map(|l| l.strip_prefix("data:"))
        .collect();
    serde_json::from_str(&linhas.join("\n")).ok()
}

#[cfg(test)]
mod testes {
    use futures::executor::block_on;
    use futures::stream::iter;
    use serde_json::json;

    use super::*;

    fn inicio(status: u16) -> DaPonte {
        DaPonte::Inicio { id: 1, status }
    }

    fn parte(texto: &str) -> DaPonte {
        DaPonte::Parte {
            id: 1,
            texto: texto.into(),
        }
    }

    const FIM: DaPonte = DaPonte::Fim { id: 1 };

    fn falha(id: Option<u64>) -> DaPonte {
        DaPonte::Falha {
            id,
            erro: "O zylos fechou.".into(),
        }
    }

    #[test]
    fn resposta_em_partes_vira_um_json_so() {
        let chegadas = [inicio(200), parte("{\"bo"), parte("ts\":[]}"), FIM];
        assert_eq!(block_on(resposta(iter(chegadas))), Ok(json!({"bots": []})));
    }

    #[test]
    fn erro_vem_com_a_frase_do_zylos() {
        let casos = [
            (
                vec![
                    inicio(409),
                    parte(r#"{"erro":"esperando_sim","error":"Falta o sim."}"#),
                    FIM,
                ],
                "Falta o sim.",
            ),
            (
                vec![inicio(500), parte("<html>"), FIM],
                "O zylos respondeu com erro 500.",
            ),
            (vec![inicio(200), falha(Some(1))], "O zylos fechou."),
            // A ligação caiu no meio.
            (vec![inicio(200), parte("{}")], CAIU),
        ];
        for (chegadas, frase) in casos {
            let sem_eventos = |_| panic!("erro não é evento");
            assert_eq!(
                block_on(resposta(iter(chegadas.clone()))),
                Err(frase.to_string())
            );
            assert_eq!(
                block_on(eventos(iter(chegadas), sem_eventos)),
                Err(frase.to_string())
            );
        }
    }

    #[test]
    fn evento_partido_ao_meio_chega_inteiro_e_sinal_de_vida_nao_chega() {
        let chegadas = [
            inicio(200),
            parte("event: x\ndata: {\"n\":1}\n\n: vivo\n\nda"),
            parte("ta: {\"n\":\ndata: 2}\n"),
            parte("\n"),
            FIM,
        ];
        let mut vistos = Vec::new();
        assert_eq!(
            block_on(eventos(iter(chegadas), |v| vistos.push(v))),
            Ok(())
        );
        assert_eq!(vistos, [json!({"n": 1}), json!({"n": 2})]);
    }

    #[test]
    fn cada_resposta_vai_para_o_seu_pedido() {
        let pedidos = Pedidos::default();
        let (primeiro, chegadas_do_primeiro) = pedidos.novo();
        let (segundo, chegadas_do_segundo) = pedidos.novo();
        pedidos.entregar(DaPonte::Falha {
            id: Some(segundo),
            erro: "não".into(),
        });
        pedidos.entregar(falha(None));
        assert!(!pedidos.largar(segundo));
        pedidos.largar_todos();
        assert!(!pedidos.largar(primeiro));
        assert_eq!(
            block_on(resposta(chegadas_do_primeiro)),
            Err(CAIU.to_string())
        );
        assert_eq!(
            block_on(resposta(chegadas_do_segundo)),
            Err("não".to_string())
        );
    }
}
