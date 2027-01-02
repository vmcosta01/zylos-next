//! F49.4: página da sala de reunião. O convidado abre `/sala/<id>#convite=<token>` (sem login
//! no cockpit), dá o nome, libera câmera e microfone e espera o dono aprovar. A mídia vai
//! direto entre os navegadores (malha P2P, até 8 pessoas); o gateway só repassa a sinalização
//! e só entre aprovados (`zylos_live_comm::salas`).

use serde::Deserialize;

/// F78.10: espera entre as tentativas de voltar e quantas são (cobrem os 2 minutos do passe).
pub const ESPERA_DE_VOLTA_MS: u32 = 2_000;
pub const TENTATIVAS_DE_VOLTA: usize = 60;

/// Id da sala em `/sala/<id>` (1 a 64 caracteres hexadecimais minúsculos).
pub fn na_sala(caminho: &str) -> Option<String> {
    let id = caminho.strip_prefix("/sala/")?.trim_end_matches('/');
    hex_minusculo(id, 64)
}

/// Token do convite em `#convite=<token>` (64 caracteres hexadecimais).
pub fn convite_do_hash(hash: &str) -> Option<String> {
    let token = hash.strip_prefix("#convite=")?.to_ascii_lowercase();
    hex_minusculo(&token, 64).filter(|t| t.len() == 64)
}

fn hex_minusculo(texto: &str, max: usize) -> Option<String> {
    let ok = !texto.is_empty()
        && texto.len() <= max
        && texto
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
    ok.then(|| texto.to_string())
}

/// Endereço do WebSocket de sinalização para a origem da página (http → ws, https → wss).
pub fn url_sinal(origem: &str, sala: &str) -> String {
    let (esquema, host) = match origem.strip_prefix("https://") {
        Some(host) => ("wss", host),
        None => ("ws", origem.strip_prefix("http://").unwrap_or(origem)),
    };
    format!("{esquema}://{host}/sala/{sala}/sinal")
}

/// Participante como o servidor o descreve.
#[derive(Deserialize, Debug, Clone, PartialEq)]
pub struct Pessoa {
    /// Id na sala.
    pub id: String,
    /// Nome de exibição.
    pub nome: String,
    /// `"dono"` ou `"convidado"` (F49.15: o controle é da tela do dono).
    #[serde(default)]
    pub papel: String,
}

/// Mensagens do servidor (o espelho de `zylos_live_comm::salas::Aviso`, mais o erro).
#[derive(Deserialize, Debug, Clone, PartialEq)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Aviso {
    /// Na sala de espera.
    Espera,
    /// STUN/TURN do zylos (F49.10), chega logo antes do `aprovado`.
    Ice {
        /// `"relay"` (toda mídia pelo servidor) ou `"all"`.
        politica: String,
        /// Lista no formato `iceServers` do WebRTC.
        servidores: serde_json::Value,
    },
    /// F78.10: passe para voltar à chamada se a conexão cair (vale uma vez).
    Passe {
        /// O passe; fica só na memória da página.
        passe: String,
    },
    /// F49.6: o servidor tem SFU; chega antes do `aprovado`. Com ele, a mídia vai por
    /// uma conexão só com o servidor em vez da malha P2P.
    Modo {
        /// `true` quando o SFU está ligado.
        sfu: bool,
    },
    /// Oferta SDP do SFU (renegociação: alguém entrou ou saiu).
    SfuOferta {
        /// SDP.
        sdp: String,
    },
    /// Resposta SDP do SFU à minha oferta.
    SfuResposta {
        /// SDP.
        sdp: String,
    },
    /// Aprovado; `participantes` são os outros que já estão na chamada.
    Aprovado {
        /// Meu id.
        voce: String,
        /// `"dono"` ou `"convidado"`.
        #[serde(default)]
        papel: String,
        /// Quem já está na chamada.
        participantes: Vec<Pessoa>,
    },
    /// O dono não aprovou.
    Recusado,
    /// F49.18: a sala é cifrada ponta a ponta (chega antes do `aprovado`).
    Cifrada,
    /// F49.18: mensagem do grupo de chaves, que o servidor só repassa.
    Mls {
        /// Quem mandou.
        de: String,
        /// Bytes em base64.
        dados: String,
    },
    /// (Só para donos) alguém espera aprovação.
    NaEspera {
        /// Id de quem espera.
        id: String,
        /// Nome de quem espera.
        nome: String,
    },
    /// F49.15: este zylos aceita controle remoto da tela do dono.
    ControleDisponivel,
    /// F49.15 (só para o dono): alguém pede o controle da tela.
    ControlePedido {
        /// Id de quem pede.
        quem: String,
        /// Nome de quem pede.
        nome: String,
    },
    /// F49.15: quem está com o controle da tela do dono (`para` vazio: ninguém).
    Controle {
        #[serde(default)]
        para: Option<String>,
        #[serde(default)]
        nome: Option<String>,
        #[serde(default)]
        segundos: Option<u64>,
        #[serde(default)]
        motivo: Option<String>,
    },
    /// Alguém entrou na chamada.
    Entrou {
        /// Id de quem entrou.
        id: String,
        /// Nome de quem entrou.
        nome: String,
    },
    /// Alguém saiu.
    Saiu {
        /// Id de quem saiu.
        id: String,
    },
    /// Oferta SDP de outro participante.
    Oferta {
        /// Quem mandou.
        de: String,
        /// SDP.
        sdp: String,
    },
    /// Resposta SDP de outro participante.
    Resposta {
        /// Quem mandou.
        de: String,
        /// SDP.
        sdp: String,
    },
    /// Candidato ICE de outro participante.
    Candidato {
        /// Quem mandou.
        de: String,
        /// `RTCIceCandidate.toJSON()` em texto.
        candidato: String,
    },
    /// F49.5: alguém pediu para gravar; preciso aceitar ou recusar.
    PedidoDeGravacao {
        /// Nome de quem pediu.
        por: String,
    },
    /// (Para quem pediu) falta o aceite destas pessoas.
    GravacaoAguardando {
        /// Nomes.
        faltam: Vec<String>,
    },
    /// Todos aceitaram.
    GravacaoLiberada,
    /// Alguém recusou.
    GravacaoNegada {
        /// Quem recusou.
        motivo: String,
    },
    /// Alguém entrou e ainda não aceitou.
    GravacaoPausada {
        /// Quem falta.
        motivo: String,
    },
    /// O dono parou.
    GravacaoParada,
    /// F49.8: a ata está sendo escrita.
    AtaEmAndamento,
    /// F49.8: a ata ficou pronta.
    Ata {
        /// Resumo, decisões e tarefas.
        ata: AtaDaReuniao,
    },
    /// F49.8: a ata não saiu (o motivo vai ao dono como erro).
    AtaFalhou,
    /// F49.12: preços configurados no gateway (só o dono recebe), para a estimativa.
    Precos {
        /// Dólares por GB de saída.
        banda_gb: f64,
        /// Dólares por minuto de transcrição.
        transcricao_min: f64,
        /// Dólares por hora de GPU própria.
        gpu_hora: f64,
        /// Dólares por GB por mês de gravação guardada.
        armazenamento_gb_mes: f64,
        /// Dólares por ata.
        ata: f64,
    },
    /// F49.11: o agente respondeu a quem o chamou pelo nome.
    AgenteFala {
        /// Nome do agente.
        nome: String,
        /// O que ele disse.
        texto: String,
        /// Áudio em base64 (sem a API de voz, não vem).
        #[serde(default)]
        audio: Option<String>,
    },
    /// F102: alguém fala por cima do agente; a voz dele baixa, ou volta se não era com ele.
    AgenteBaixa { baixa: bool },
    /// F102: o agente calou para todos.
    AgenteCala,
    /// F49.20: o agente se apresenta (nome e robô) ou muda de estado.
    AgenteEstado {
        /// Nome do agente, quando ele se apresenta.
        #[serde(default)]
        nome: Option<String>,
        /// `{"forma", "cor"}`, quando ele se apresenta.
        #[serde(default)]
        robo: serde_json::Value,
        /// Está preparando uma resposta.
        pensando: bool,
    },
    /// F49.11: alguém mostrou a tela ao agente.
    TelaComAgente {
        /// Nome de quem mostrou.
        quem: String,
    },
    /// F49.14: a gravação terminou e foi guardada (só o dono recebe).
    GravacaoSalva {
        /// Trilhas gravadas (áudio e vídeo de cada pessoa).
        trilhas: usize,
        /// Parou antes por ter chegado ao teto de tamanho.
        #[serde(default)]
        cortada: bool,
    },
    /// F49.9: lembrete da reunião marcada (para quem já está na sala).
    Lembrete {
        /// Texto pronto.
        texto: String,
    },
    /// F49.9: os agentes da reunião foram acordados com a pauta.
    AgentesAcordados {
        /// Nomes dos bots.
        bots: Vec<String>,
    },
    /// F49.7: o agente do dono passou a ouvir ou parou.
    Escuta {
        /// Se o agente está ouvindo.
        ligada: bool,
    },
    /// F49.7: o agente transcreveu uma fala.
    Transcricao {
        /// Nome de quem falou.
        quem: String,
        /// O que disse.
        texto: String,
    },
    /// Pedido recusado pelo servidor.
    Erro {
        /// Motivo.
        mensagem: String,
    },
}

/// Uma tarefa da ata.
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct TarefaDaAta {
    /// O que fazer.
    pub descricao: String,
    /// Nome de quem ficou com ela.
    #[serde(default)]
    pub responsavel: Option<String>,
    /// Prazo como foi dito.
    #[serde(default)]
    pub prazo: Option<String>,
}

/// A ata da reunião (F49.8).
#[derive(Clone, Debug, PartialEq, serde::Deserialize)]
pub struct AtaDaReuniao {
    /// Resumo.
    pub resumo: String,
    /// Decisões.
    #[serde(default)]
    pub decisoes: Vec<String>,
    /// Tarefas.
    #[serde(default)]
    pub tarefas: Vec<TarefaDaAta>,
}

/// Situação da gravação, como a tela mostra.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Gravacao {
    /// Ninguém pediu.
    #[default]
    Nenhuma,
    /// Esperando o aceite destas pessoas.
    Aguardando(Vec<String>),
    /// Todos aceitaram.
    Liberada,
    /// Alguém recusou (motivo).
    Negada(String),
    /// Alguém entrou e ainda não aceitou (motivo).
    Pausada(String),
    /// O dono parou.
    Parada,
}

impl Gravacao {
    /// Situação depois de `aviso` (`None`: o aviso não é sobre gravação).
    pub fn depois(aviso: &Aviso) -> Option<Gravacao> {
        Some(match aviso {
            Aviso::GravacaoAguardando { faltam } => Gravacao::Aguardando(faltam.clone()),
            Aviso::GravacaoLiberada => Gravacao::Liberada,
            Aviso::GravacaoNegada { motivo } => Gravacao::Negada(motivo.clone()),
            Aviso::GravacaoPausada { motivo } => Gravacao::Pausada(motivo.clone()),
            Aviso::GravacaoParada => Gravacao::Parada,
            _ => return None,
        })
    }

    /// Frase para a faixa da chamada.
    pub fn texto(&self) -> String {
        match self {
            Gravacao::Nenhuma => String::new(),
            Gravacao::Aguardando(faltam) => {
                format!(
                    "Pedido de gravação: falta o aceite de {}.",
                    faltam.join(", ")
                )
            }
            Gravacao::Liberada => "Todos aceitaram a gravação.".into(),
            Gravacao::Negada(motivo) => format!("Sem gravação: {motivo}."),
            Gravacao::Pausada(motivo) => format!("Gravação suspensa: {motivo}."),
            Gravacao::Parada => "A gravação foi encerrada.".into(),
        }
    }

    /// Há um pedido em andamento (o dono vê "Parar" em vez de "Pedir").
    pub fn em_andamento(&self) -> bool {
        matches!(
            self,
            Gravacao::Aguardando(_) | Gravacao::Liberada | Gravacao::Pausada(_)
        )
    }
}

/// F49.11: maior pedaço da foto da tela numa mensagem (o servidor aceita até 48 KiB).
pub const PEDACO_TELA: usize = 45 * 1024;

/// F49.11: a foto da tela (JPEG em base64) em mensagens `tela_parte` para o WebSocket.
pub fn pedacos_da_tela(base64: &str) -> Vec<serde_json::Value> {
    let partes: Vec<&[u8]> = base64.as_bytes().chunks(PEDACO_TELA).collect();
    let total = partes.len();
    partes
        .into_iter()
        .enumerate()
        .map(|(n, p)| {
            serde_json::json!({
                "tipo": "tela_parte",
                "n": n,
                "total": total,
                "dados": String::from_utf8_lossy(p),
            })
        })
        .collect()
}

fn dolar(v: f64) -> String {
    format!("US$ {v:.2}").replace('.', ",")
}

/// F49.15: onde o clique caiu na imagem do vídeo, de 0 a 1 em cada eixo. O `<video>`
/// mostra a imagem inteira dentro da caixa (como `object-fit: contain`), com faixas
/// vazias dos lados ou em cima e embaixo; clique nas faixas não conta.
pub fn ponto_no_video(
    (cx, cy): (f64, f64),
    (caixa_l, caixa_a): (f64, f64),
    (video_l, video_a): (f64, f64),
) -> Option<(f64, f64)> {
    if caixa_l <= 0.0 || caixa_a <= 0.0 || video_l <= 0.0 || video_a <= 0.0 {
        return None;
    }
    let escala = (caixa_l / video_l).min(caixa_a / video_a);
    let (l, a) = (video_l * escala, video_a * escala);
    let (x0, y0) = ((caixa_l - l) / 2.0, (caixa_a - a) / 2.0);
    let (x, y) = ((cx - x0) / l, (cy - y0) / a);
    ((0.0..=1.0).contains(&x) && (0.0..=1.0).contains(&y)).then_some((x, y))
}

/// F49.15: a faixa que diz quem está com o controle.
pub fn texto_controle(nome: &str, eu: bool, segundos: u64) -> String {
    let minutos = segundos.div_ceil(60);
    if eu {
        format!("Você está com o controle da tela do dono por até {minutos} min. Clique no vídeo dele para clicar na tela; o teclado também vai para lá.")
    } else {
        format!("{nome} está com o controle da tela do dono por até {minutos} min.")
    }
}

/// F49.14: o aviso ao dono quando a gravação é guardada.
#[cfg(any(target_arch = "wasm32", test))]
fn texto_gravacao(trilhas: usize, cortada: bool) -> String {
    let base = format!(
        "Gravação guardada: {trilhas} trilhas, uma de áudio e uma de vídeo por pessoa, na pasta da sala."
    );
    if cortada {
        format!("{base} Ela parou antes do fim por ter chegado ao tamanho máximo.")
    } else {
        base
    }
}

/// F49.12: as duas linhas da estimativa para o dono: como a sala está agora e como fica
/// com gravação e agente ligados (para ver o custo antes de ligar).
pub fn texto_custo(
    p: &zylos_contrato::sala_custo::Precos,
    s: zylos_contrato::sala_custo::Situacao,
) -> (String, String) {
    use zylos_contrato::sala_custo::{estimar, Situacao};
    let agora = estimar(p, s);
    let tudo = estimar(
        p,
        Situacao {
            gravando: true,
            agente: true,
            ..s
        },
    );
    let linha = |e: &zylos_contrato::sala_custo::Estimativa| {
        format!(
            "{} por hora (banda {}, transcrição {}, gravação guardada {} por mês, ata {})",
            dolar(e.usd_total),
            dolar(e.usd_banda),
            dolar(e.usd_transcricao),
            dolar(e.usd_gravacao_mes),
            dolar(e.usd_ata)
        )
    };
    (
        format!("Custo estimado agora: {}.", linha(&agora)),
        format!("Com gravação e agente ligados: {}.", linha(&tudo)),
    )
}

/// Em que ponto a pessoa está.
#[derive(Clone, Debug, PartialEq)]
pub enum Fase {
    /// Digitando o nome.
    Inicio,
    /// Conectando.
    Entrando,
    /// Na sala de espera.
    Espera,
    /// Na chamada.
    NaChamada,
    /// F78.10: a conexão caiu e a página está voltando sozinha.
    Voltando,
    /// O dono recusou.
    Recusado,
    /// Algo deu errado (mensagem para a pessoa).
    Erro(String),
}

#[cfg(target_arch = "wasm32")]
pub use navegador::PaginaSala;

/// Fora do navegador (checagem no host) a sala não tem WebRTC: só um aviso.
#[cfg(not(target_arch = "wasm32"))]
#[leptos::component]
pub fn PaginaSala() -> impl leptos::IntoView {
    "A sala de reunião só funciona no navegador."
}

/// F49.16: o navegador é de celular (Android, iPhone, iPad)?
pub fn eh_celular(user_agent: &str) -> bool {
    let agente = user_agent.to_lowercase();
    ["android", "iphone", "ipad", "ipod", "mobile"]
        .iter()
        .any(|m| agente.contains(m))
}

/// F49.16: aviso para quem entra pelo celular.
pub const AVISO_CELULAR: &str = "No celular, mantenha a tela ligada e esta página aberta durante a reunião: o navegador corta o áudio quando a tela apaga ou você troca de app.";

#[cfg(target_arch = "wasm32")]
mod navegador {
    use std::cell::RefCell;
    use std::collections::HashMap;

    use leptos::prelude::*;
    use leptos::task::spawn_local;
    use serde_json::json;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;
    use wasm_bindgen_futures::JsFuture;
    use web_sys::{
        CanvasRenderingContext2d, HtmlCanvasElement, HtmlMediaElement, MediaStream,
        MediaStreamConstraints, MediaStreamTrack, MessageEvent, RtcConfiguration, RtcIceCandidate,
        RtcIceCandidateInit, RtcPeerConnection, RtcPeerConnectionIceEvent, RtcSdpType,
        RtcSessionDescriptionInit, RtcTrackEvent, WebSocket,
    };

    use super::{AtaDaReuniao, Aviso, Fase, Gravacao};
    use crate::components::robo::Estado;
    use crate::components::sala_rosto::{acompanhar, RostoDoAgente};
    use zylos_contrato::robo::Robo;

    thread_local! {
        /// F49.15: estou com o controle da tela do dono (o teclado vai para lá).
        static CONTROLANDO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// F49.15: número da próxima ação (com a hora, vira o id único dela).
        static ACAO: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
    }

    thread_local! {
        /// F49.16: a trava que mantém a tela ligada (o navegador solta quando a página some).
        static TRAVA_TELA: RefCell<Option<JsValue>> = const { RefCell::new(None) };
        /// F49.16: já pedi para manter a tela ligada (pedir de novo quando a página volta).
        static QUER_TELA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        static OUVIU_VOLTA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    }

    /// F49.16: pede ao navegador para não apagar a tela durante a reunião (Screen Wake
    /// Lock). Navegador sem suporte: segue sem a trava.
    fn manter_tela_ligada() {
        QUER_TELA.with(|q| q.set(true));
        let pedido: Result<JsValue, JsValue> = (|| {
            let janela = web_sys::window().ok_or_else(|| JsValue::from_str("sem janela"))?;
            let navegador = js_sys::Reflect::get(&janela, &JsValue::from_str("navigator"))?;
            let trava = js_sys::Reflect::get(&navegador, &JsValue::from_str("wakeLock"))?;
            let pedir = js_sys::Reflect::get(&trava, &JsValue::from_str("request"))?
                .dyn_into::<js_sys::Function>()
                .map_err(|_| JsValue::from_str("wakeLock.request indisponível"))?;
            pedir.call1(&trava, &JsValue::from_str("screen"))
        })();
        if let Ok(promessa) = pedido {
            if let Some(antiga) = TRAVA_TELA.with(|t| t.borrow_mut().replace(promessa)) {
                soltar_promessa(antiga);
            }
        }
    }

    /// F49.16: solta a trava guardada (a promessa vira o "sentinel", que é liberado).
    fn soltar_promessa(promessa: JsValue) {
        let Ok(promessa) = promessa.dyn_into::<js_sys::Promise>() else {
            return;
        };
        let liberar = Closure::once(move |sentinela: JsValue| {
            if let Ok(soltar) = js_sys::Reflect::get(&sentinela, &JsValue::from_str("release"))
                .and_then(|f| f.dyn_into::<js_sys::Function>())
            {
                let _ = soltar.call0(&sentinela);
            }
        });
        let _ = promessa.then(&liberar);
        liberar.forget();
    }

    /// F49.16: ao sair da reunião, deixa a tela voltar a apagar sozinha.
    fn soltar_tela() {
        QUER_TELA.with(|q| q.set(false));
        if let Some(promessa) = TRAVA_TELA.with(|t| t.borrow_mut().take()) {
            soltar_promessa(promessa);
        }
    }

    /// F49.16: quando a página volta a aparecer, pede a trava de novo (uma vez só por
    /// página).
    fn ligar_volta_da_tela() {
        if OUVIU_VOLTA.with(|o| o.get()) {
            return;
        }
        let Some(documento) = web_sys::window().and_then(|j| j.document()) else {
            return;
        };
        OUVIU_VOLTA.with(|o| o.set(true));
        let retorno = Closure::<dyn FnMut()>::new(|| {
            let visivel = web_sys::window()
                .and_then(|j| j.document())
                .is_some_and(|d| d.visibility_state() == web_sys::VisibilityState::Visible);
            if visivel && QUER_TELA.with(|q| q.get()) {
                manter_tela_ligada();
            }
        });
        if documento
            .add_event_listener_with_callback("visibilitychange", retorno.as_ref().unchecked_ref())
            .is_ok()
        {
            retorno.forget();
        } else {
            OUVIU_VOLTA.with(|o| o.set(false));
        }
    }

    /// F49.15: manda uma ação ao computador do dono, com id único.
    fn acao_controle(acao: serde_json::Value) {
        let n = ACAO.with(|a| {
            let n = a.get() + 1;
            a.set(n);
            n
        });
        let id = format!("{}-{n}", js_sys::Date::now() as u64);
        enviar(json!({ "tipo": "controle_acao", "id": id, "acao": acao }));
    }

    /// F49.15: clique no vídeo do dono vira clique na tela dele.
    fn clique_no_video(e: web_sys::MouseEvent, dono: &str) {
        if !CONTROLANDO.with(|c| c.get()) {
            return;
        }
        let Some(v) = video(&format!("video-{dono}"))
            .and_then(|v| v.dyn_into::<web_sys::HtmlVideoElement>().ok())
        else {
            return;
        };
        let r = v.get_bounding_client_rect();
        let ponto = super::ponto_no_video(
            (
                f64::from(e.client_x()) - r.left(),
                f64::from(e.client_y()) - r.top(),
            ),
            (r.width(), r.height()),
            (f64::from(v.video_width()), f64::from(v.video_height())),
        );
        let botao = match e.button() {
            1 => "middle",
            2 => "right",
            _ => "left",
        };
        if let Some((x, y)) = ponto {
            e.prevent_default();
            acao_controle(json!({ "clique": { "x": x, "y": y, "botao": botao } }));
        }
    }

    /// F49.15: enquanto controlo, as teclas vão para o computador do dono (uma vez só por
    /// página).
    fn ligar_teclado_do_controle() {
        thread_local! {
            static LIGADO: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        }
        if LIGADO.with(|l| l.replace(true)) {
            return;
        }
        let Some(janela) = web_sys::window() else {
            return;
        };
        for (evento, apertada) in [("keydown", true), ("keyup", false)] {
            let f = Closure::<dyn FnMut(web_sys::KeyboardEvent)>::new(
                move |e: web_sys::KeyboardEvent| {
                    if !CONTROLANDO.with(|c| c.get()) || e.repeat() {
                        return;
                    }
                    e.prevent_default();
                    acao_controle(json!({ "tecla": { "tecla": e.key(), "apertada": apertada } }));
                },
            );
            let _ = janela.add_event_listener_with_callback(evento, f.as_ref().unchecked_ref());
            f.forget();
        }
    }

    thread_local! {
        static SOCKET: RefCell<Option<WebSocket>> = const { RefCell::new(None) };
        /// F78.10: passe para voltar sem o convite se a conexão cair.
        static PASSE: RefCell<Option<String>> = const { RefCell::new(None) };
        static LOCAL: RefCell<Option<MediaStream>> = const { RefCell::new(None) };
        /// Uma conexão por participante (malha P2P).
        static CONEXOES: RefCell<HashMap<String, RtcPeerConnection>> = RefCell::new(HashMap::new());
        /// Vídeo de cada participante, guardado porque ele pode chegar antes da tela criar o
        /// `<video>` dele.
        static REMOTOS: RefCell<HashMap<String, MediaStream>> = RefCell::new(HashMap::new());
        /// A mídia vai pelo SFU do servidor (F49.6) em vez da malha P2P.
        static SFU: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// Configuração WebRTC (JSON) com o STUN/TURN que o servidor mandou.
        static ICE: RefCell<Option<String>> = const { RefCell::new(None) };
        /// F49.18: sala cifrada ponta a ponta.
        static CIFRADA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
        /// F49.18: grupo de chaves e cifra dos quadros.
        static CIFRA: RefCell<Option<crate::components::sala_cifra::Cifra>> = const { RefCell::new(None) };
    }

    /// F49.18: manda as mensagens do grupo de chaves pelo servidor.
    fn mandar_mls(envios: Vec<crate::components::sala_cifra::Envio>) {
        for (para, dados) in envios {
            enviar(json!({ "tipo": "mls", "para": para, "dados": dados }));
        }
    }

    fn atualizar_codigo(tela: Tela) {
        let codigo = CIFRA.with(|c| {
            let c = c.borrow();
            let c = c.as_ref()?;
            Some(format!("{} ({} no grupo)", c.codigo()?, c.membros()))
        });
        tela.codigo.set(codigo);
    }

    /// F49.18: ao entrar numa sala cifrada, o dono cria o grupo e os outros pedem para
    /// entrar nele (o id do grupo é o id do dono).
    fn cifra_ao_entrar(tela: Tela, eu: &str, sou_dono: bool, id_dono: &str) {
        if !CIFRADA.with(|c| c.get()) {
            return;
        }
        let Some(mut cifra) = crate::components::sala_cifra::Cifra::nova(eu) else {
            return;
        };
        let envios = cifra.aprovado(id_dono, sou_dono, id_dono);
        CIFRA.with(|c| *c.borrow_mut() = Some(cifra));
        mandar_mls(envios);
        atualizar_codigo(tela);
    }

    fn cifra_mensagem(tela: Tela, de: &str, dados: &str) {
        let envios = CIFRA.with(|c| c.borrow_mut().as_mut().map(|c| c.mensagem(de, dados)));
        mandar_mls(envios.unwrap_or_default());
        atualizar_codigo(tela);
    }

    fn cifra_saiu(tela: Tela, id: &str) {
        let envios = CIFRA.with(|c| c.borrow_mut().as_mut().map(|c| c.saiu(id)));
        mandar_mls(envios.unwrap_or_default());
        atualizar_codigo(tela);
    }

    /// F49.18: põe a cifra (ou decifra) no caminho dos quadros de um `RTCRtpSender` ou
    /// `RTCRtpReceiver` (Chromium, com `encodedInsertableStreams`). Sem chave, o quadro
    /// é descartado: nada sai nem entra em claro.
    fn transformar(alvo: &JsValue, enviar: bool, video: bool) {
        let campo = |o: &JsValue, nome: &str| js_sys::Reflect::get(o, &JsValue::from_str(nome));
        let Ok(criar) =
            campo(alvo, "createEncodedStreams").and_then(|f| f.dyn_into::<js_sys::Function>())
        else {
            return;
        };
        let Ok(fluxos) = criar.call0(alvo) else {
            return;
        };
        let (Ok(leitura), Ok(escrita)) = (campo(&fluxos, "readable"), campo(&fluxos, "writable"))
        else {
            return;
        };
        let passo = Closure::<dyn FnMut(JsValue, JsValue)>::new(
            move |quadro: JsValue, controle: JsValue| {
                let Ok(dados) = campo(&quadro, "data") else {
                    return;
                };
                let bytes = js_sys::Uint8Array::new(&dados).to_vec();
                let chave = campo(&quadro, "type").ok().and_then(|t| t.as_string())
                    == Some("key".to_string());
                let saida = CIFRA.with(|c| {
                    let mut c = c.borrow_mut();
                    let cifra = c.as_mut()?;
                    if enviar {
                        cifra.cifrar(video, chave, &bytes)
                    } else {
                        cifra.decifrar(video, chave, &bytes)
                    }
                });
                let Some(v) = saida else { return };
                let novo = js_sys::Uint8Array::from(&v[..]).buffer();
                let _ = js_sys::Reflect::set(&quadro, &JsValue::from_str("data"), &novo);
                if let Ok(f) =
                    campo(&controle, "enqueue").and_then(|f| f.dyn_into::<js_sys::Function>())
                {
                    let _ = f.call1(&controle, &quadro);
                }
            },
        );
        let transformador = js_sys::Object::new();
        let _ = js_sys::Reflect::set(
            &transformador,
            &JsValue::from_str("transform"),
            passo.as_ref(),
        );
        passo.forget();
        let Ok(meio) = web_sys::TransformStream::new_with_transformer(&transformador) else {
            return;
        };
        let atravessar = campo(&leitura, "pipeThrough")
            .and_then(|f| f.dyn_into::<js_sys::Function>())
            .and_then(|f| f.call1(&leitura, &meio));
        if let Ok(saida) = atravessar {
            if let Ok(f) = campo(&saida, "pipeTo").and_then(|f| f.dyn_into::<js_sys::Function>()) {
                let _ = f.call1(&saida, &escrita);
            }
        }
    }

    /// `RtcConfiguration` com os servidores ICE recebidos (vazia se o servidor não tem TURN).
    fn configuracao() -> RtcConfiguration {
        let cfg: RtcConfiguration = ICE.with(|i| {
            i.borrow()
                .as_deref()
                .and_then(|json| js_sys::JSON::parse(json).ok())
                .map_or_else(RtcConfiguration::new, |v| v.unchecked_into())
        });
        // F49.18: na sala cifrada, cada quadro passa pela cifra antes de sair.
        if CIFRADA.with(|c| c.get()) {
            let _ = js_sys::Reflect::set(
                &cfg,
                &JsValue::from_str("encodedInsertableStreams"),
                &JsValue::TRUE,
            );
        }
        cfg
    }

    /// Põe no `<video>` de cada participante o vídeo que já chegou dele.
    fn ligar_videos() {
        REMOTOS.with(|r| {
            for (id, fluxo) in r.borrow().iter() {
                if let Some(v) = video(&format!("video-{id}")) {
                    v.set_src_object(Some(fluxo));
                }
            }
        });
    }

    /// Falas mantidas na tela.
    const MAX_FALAS: usize = 50;

    /// Até 3 vídeos por linha em tela larga; 1 por linha no celular.
    const LARGURA_VIDEO: &str = "min(100%, max(32vw, 280px), 480px)";

    #[derive(Clone, Copy)]
    struct Tela {
        fase: RwSignal<Fase>,
        na_espera: RwSignal<Vec<(String, String)>>,
        pessoas: RwSignal<Vec<(String, String)>>,
        sou_dono: RwSignal<bool>,
        gravacao: RwSignal<Gravacao>,
        /// Quem pediu para gravar, enquanto eu não respondi.
        pedido_gravacao: RwSignal<Option<String>>,
        /// Erro durante a chamada (não tira a pessoa da chamada).
        alerta: RwSignal<Option<String>>,
        /// A ata está sendo escrita.
        gerando_ata: RwSignal<bool>,
        /// A ata pronta.
        ata: RwSignal<Option<AtaDaReuniao>>,
        /// O agente do dono está ouvindo.
        escuta: RwSignal<bool>,
        /// F49.19: nome do agente (vazio até ele se apresentar) e quanto a boca dele está aberta.
        agente: RwSignal<String>,
        boca: RwSignal<f32>,
        /// F49.20: o robô do agente, e se ele pensa ou fala agora.
        robo: RwSignal<Robo>,
        pensando: RwSignal<bool>,
        falando: RwSignal<bool>,
        /// Últimas falas transcritas: (quem, texto).
        falas: RwSignal<Vec<(String, String)>>,
        /// F49.12: preços do gateway (só o dono recebe).
        precos: RwSignal<Option<zylos_contrato::sala_custo::Precos>>,
        /// F49.15: meu id na sala.
        eu: RwSignal<String>,
        /// F49.15: id do dono (a tela que pode ser controlada).
        dono_id: RwSignal<Option<String>>,
        /// F49.15: este zylos aceita controle remoto.
        controle_disponivel: RwSignal<bool>,
        /// F49.15 (dono): quem pede o controle (id, nome).
        pedido_controle: RwSignal<Option<(String, String)>>,
        /// F49.15: quem está com o controle (id, nome, segundos).
        controle: RwSignal<Option<(String, String, u64)>>,
        /// F49.18: a sala é cifrada ponta a ponta.
        cifrada: RwSignal<bool>,
        /// F49.18: código de segurança do grupo (todos comparam em voz alta).
        codigo: RwSignal<Option<String>>,
    }

    fn enviar(valor: serde_json::Value) {
        SOCKET.with(|s| {
            if let Some(ws) = s.borrow().as_ref() {
                let _ = ws.send_with_str(&valor.to_string());
            }
        });
    }

    /// F49.11: tira uma foto da tela que a pessoa escolher (o navegador pergunta qual) e
    /// manda ao agente. A captura para logo depois da foto.
    /// Para as faixas da captura da tela quando cai (em qualquer saída, até num erro).
    struct PararCaptura(MediaStream);

    impl Drop for PararCaptura {
        fn drop(&mut self) {
            for t in self.0.get_tracks().iter() {
                if let Ok(t) = t.dyn_into::<MediaStreamTrack>() {
                    t.stop();
                }
            }
        }
    }

    thread_local! {
        /// A voz do agente tocando agora: uma fala nova para a anterior.
        static VOZ: std::cell::RefCell<Option<HtmlMediaElement>> =
            const { std::cell::RefCell::new(None) };
    }

    fn mostrar_tela(tela: Tela) {
        spawn_local(async move {
            let r: Result<(), JsValue> = async {
                let janela = web_sys::window().ok_or("sem janela")?;
                let md = janela.navigator().media_devices()?;
                let fluxo: MediaStream =
                    JsFuture::from(md.get_display_media()?).await?.dyn_into()?;
                let _parar = PararCaptura(fluxo.clone());
                let doc = janela.document().ok_or("sem documento")?;
                let v: web_sys::HtmlVideoElement = doc.create_element("video")?.dyn_into()?;
                v.set_muted(true);
                v.set_src_object(Some(&fluxo));
                let _ = JsFuture::from(v.play()?).await;
                for _ in 0..50 {
                    if v.video_width() > 0 {
                        break;
                    }
                    gloo_timers::future::TimeoutFuture::new(100).await;
                }
                let (w, h) = (v.video_width(), v.video_height());
                if w == 0 || h == 0 {
                    return Err("a tela não apareceu".into());
                }
                let escala = (1280.0 / f64::from(w)).min(1.0);
                let (lw, lh) = (f64::from(w) * escala, f64::from(h) * escala);
                let canvas: HtmlCanvasElement = doc.create_element("canvas")?.dyn_into()?;
                canvas.set_width(lw as u32);
                canvas.set_height(lh as u32);
                let ctx: CanvasRenderingContext2d =
                    canvas.get_context("2d")?.ok_or("sem canvas")?.dyn_into()?;
                ctx.draw_image_with_html_video_element_and_dw_and_dh(&v, 0.0, 0.0, lw, lh)?;
                drop(_parar);
                let url = canvas.to_data_url_with_type_and_encoder_options(
                    "image/jpeg",
                    &JsValue::from_f64(0.7),
                )?;
                let b64 = url.split_once("base64,").map(|(_, b)| b).unwrap_or("");
                for m in super::pedacos_da_tela(b64) {
                    enviar(m);
                }
                Ok(())
            }
            .await;
            if let Err(e) = r {
                web_sys::console::warn_1(&e);
                tela.alerta
                    .set(Some("A tela não foi mostrada ao agente.".into()));
            }
        });
    }

    /// Toca a voz do agente (mp3 ou wav em base64) e mexe a boca do rosto junto.
    fn tocar_mp3(base64: String, boca: RwSignal<f32>, falando: RwSignal<bool>) {
        // Só letras de base64: nada de fechar o `data:` e mudar o tipo.
        if !base64
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='))
        {
            return;
        }
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(el) = doc
            .create_element("audio")
            .ok()
            .and_then(|e| e.dyn_into::<HtmlMediaElement>().ok())
        else {
            return;
        };
        el.set_src(&crate::components::voice_panel::endereco_do_audio(&base64));
        // F49.20: o fim de uma voz que já foi trocada por outra não conta; por isso começa em
        // "não fala", para a voz nova que não tocar não herdar o estado da antiga.
        falando.set(false);
        let voz = el.clone();
        let mudou = Closure::<dyn FnMut()>::new(move || {
            if VOZ.with(|v| v.borrow().as_ref() == Some(&voz)) {
                let _ = falando.try_set(!voz.paused() && !voz.ended());
            }
        })
        .into_js_value();
        let mudou = mudou.unchecked_ref::<js_sys::Function>();
        el.set_onplaying(Some(mudou));
        el.set_onpause(Some(mudou));
        el.set_onended(Some(mudou));
        let _ = el.play();
        VOZ.with(|v| {
            if let Some(antes) = v.borrow_mut().replace(el.clone()) {
                let _ = antes.pause();
            }
        });
        acompanhar(el, base64, boca);
    }

    fn video(id: &str) -> Option<HtmlMediaElement> {
        web_sys::window()?
            .document()?
            .get_element_by_id(id)?
            .dyn_into::<HtmlMediaElement>()
            .ok()
    }

    /// Chave da conexão única com o SFU em `CONEXOES`.
    const CHAVE_SFU: &str = "sfu";

    /// Conexão com `id`, criando-a com as faixas locais e os servidores ICE se ainda não existe.
    fn conexao(id: &str) -> Option<RtcPeerConnection> {
        if let Some(pc) = CONEXOES.with(|c| c.borrow().get(id).cloned()) {
            return Some(pc);
        }
        let pc = RtcPeerConnection::new_with_configuration(&configuracao()).ok()?;
        LOCAL.with(|l| {
            if let Some(local) = l.borrow().as_ref() {
                for faixa in local.get_tracks().iter() {
                    if let Ok(faixa) = faixa.dyn_into::<web_sys::MediaStreamTrack>() {
                        let envio = pc.add_track_0(&faixa, local);
                        if CIFRADA.with(|c| c.get()) {
                            transformar(&envio, true, faixa.kind() == "video");
                        }
                    }
                }
            }
        });
        let para = id.to_string();
        let no_candidato = Closure::<dyn FnMut(RtcPeerConnectionIceEvent)>::new(
            move |e: RtcPeerConnectionIceEvent| {
                // O SFU é ICE-lite: descobre o endereço pelas checagens; não precisa deles.
                if para == CHAVE_SFU {
                    return;
                }
                let Some(c) = e.candidate() else { return };
                let Ok(texto) = js_sys::JSON::stringify(&c.to_json()) else {
                    return;
                };
                let candidato = String::from(texto);
                enviar(json!({ "tipo": "candidato", "para": para, "candidato": candidato }));
            },
        );
        pc.set_onicecandidate(Some(no_candidato.as_ref().unchecked_ref()));
        no_candidato.forget();
        let de = id.to_string();
        let na_faixa = Closure::<dyn FnMut(RtcTrackEvent)>::new(move |e: RtcTrackEvent| {
            if CIFRADA.with(|c| c.get()) {
                transformar(&e.receiver(), false, e.track().kind() == "video");
            }
            let Ok(fluxo) = e.streams().get(0).dyn_into::<MediaStream>() else {
                return;
            };
            // Pelo SFU, o id do fluxo é o id de quem mandou a faixa.
            let dono = if de == CHAVE_SFU {
                fluxo.id()
            } else {
                de.clone()
            };
            REMOTOS.with(|r| r.borrow_mut().insert(dono, fluxo));
            ligar_videos();
        });
        pc.set_ontrack(Some(na_faixa.as_ref().unchecked_ref()));
        na_faixa.forget();
        // F78.10: sem a conexão com o servidor de mídia não há reunião. Fechar a da sala
        // leva à volta com o passe, que refaz as duas (o endereço pode ter mudado).
        if id == CHAVE_SFU {
            let esta = pc.clone();
            let mudou = Closure::<dyn FnMut()>::new(move || {
                if esta.connection_state() == web_sys::RtcPeerConnectionState::Failed {
                    // Sem rede o navegador demora a avisar que fechou: chama o aviso já.
                    let ws = SOCKET.with(|s| s.borrow().clone());
                    if let Some(ws) = ws {
                        if let Some(f) = ws.onclose() {
                            let _ = f.call0(&ws);
                        }
                        let _ = ws.close();
                    }
                }
            });
            pc.set_onconnectionstatechange(Some(mudou.as_ref().unchecked_ref()));
            mudou.forget();
        }
        CONEXOES.with(|c| c.borrow_mut().insert(id.to_string(), pc.clone()));
        Some(pc)
    }

    fn descricao(tipo: RtcSdpType, sdp: &str) -> RtcSessionDescriptionInit {
        let d = RtcSessionDescriptionInit::new(tipo);
        d.set_sdp(sdp);
        d
    }

    async fn sdp_local(pc: &RtcPeerConnection, promessa: js_sys::Promise) -> Option<String> {
        let d: RtcSessionDescriptionInit = JsFuture::from(promessa).await.ok()?.unchecked_into();
        JsFuture::from(pc.set_local_description(&d)).await.ok()?;
        Some(pc.local_description()?.sdp())
    }

    /// Quem chega oferece a quem já está.
    fn oferecer(para: String) {
        spawn_local(async move {
            let Some(pc) = conexao(&para) else { return };
            if let Some(sdp) = sdp_local(&pc, pc.create_offer()).await {
                enviar(json!({ "tipo": "oferta", "para": para, "sdp": sdp }));
            }
        });
    }

    fn responder(de: String, sdp: String) {
        spawn_local(async move {
            let Some(pc) = conexao(&de) else { return };
            let remota = descricao(RtcSdpType::Offer, &sdp);
            if JsFuture::from(pc.set_remote_description(&remota))
                .await
                .is_err()
            {
                return;
            }
            if let Some(sdp) = sdp_local(&pc, pc.create_answer()).await {
                enviar(json!({ "tipo": "resposta", "para": de, "sdp": sdp }));
            }
        });
    }

    /// Abre a conexão com o SFU e manda a oferta com as minhas faixas.
    fn entrar_no_sfu() {
        spawn_local(async move {
            let Some(pc) = conexao(CHAVE_SFU) else { return };
            if let Some(sdp) = sdp_local(&pc, pc.create_offer()).await {
                enviar(json!({ "tipo": "sfu_oferta", "sdp": sdp }));
            }
        });
    }

    /// O SFU renegociou: aceita a oferta (desfazendo a minha, se houver) e responde.
    fn responder_ao_sfu(sdp: String) {
        spawn_local(async move {
            let Some(pc) = CONEXOES.with(|c| c.borrow().get(CHAVE_SFU).cloned()) else {
                return;
            };
            if pc.signaling_state() != web_sys::RtcSignalingState::Stable {
                let desfazer = RtcSessionDescriptionInit::new(RtcSdpType::Rollback);
                let _ = JsFuture::from(pc.set_local_description(&desfazer)).await;
            }
            let remota = descricao(RtcSdpType::Offer, &sdp);
            if JsFuture::from(pc.set_remote_description(&remota))
                .await
                .is_err()
            {
                return;
            }
            if let Some(sdp) = sdp_local(&pc, pc.create_answer()).await {
                enviar(json!({ "tipo": "sfu_resposta", "sdp": sdp }));
            }
        });
    }

    fn tratar(tela: Tela, aviso: Aviso) {
        if let Some(g) = Gravacao::depois(&aviso) {
            if !g.em_andamento() {
                tela.pedido_gravacao.set(None);
            }
            tela.gravacao.set(g);
            tela.alerta.set(None);
            return;
        }
        match aviso {
            Aviso::Espera => tela.fase.set(Fase::Espera),
            Aviso::Ice {
                politica,
                servidores,
            } => {
                let politica = if politica == "relay" { "relay" } else { "all" };
                let cfg = json!({ "iceServers": servidores, "iceTransportPolicy": politica });
                ICE.with(|i| *i.borrow_mut() = Some(cfg.to_string()));
            }
            Aviso::Passe { passe } => PASSE.with(|p| *p.borrow_mut() = Some(passe)),
            Aviso::Modo { sfu } => SFU.with(|s| s.set(sfu)),
            Aviso::SfuOferta { sdp } => responder_ao_sfu(sdp),
            Aviso::SfuResposta { sdp } => spawn_local(async move {
                if let Some(pc) = CONEXOES.with(|c| c.borrow().get(CHAVE_SFU).cloned()) {
                    let remota = descricao(RtcSdpType::Answer, &sdp);
                    let _ = JsFuture::from(pc.set_remote_description(&remota)).await;
                }
            }),
            Aviso::Recusado => tela.fase.set(Fase::Recusado),
            Aviso::Cifrada => {
                CIFRADA.with(|c| c.set(true));
                tela.cifrada.set(true);
            }
            Aviso::Mls { de, dados } => cifra_mensagem(tela, &de, &dados),
            Aviso::Erro { mensagem } if tela.fase.get_untracked() == Fase::NaChamada => {
                tela.alerta.set(Some(mensagem));
            }
            Aviso::Erro { mensagem } => tela.fase.set(Fase::Erro(mensagem)),
            Aviso::PedidoDeGravacao { por } => tela.pedido_gravacao.set(Some(por)),
            Aviso::Escuta { ligada } => tela.escuta.set(ligada),
            Aviso::AgenteEstado {
                nome,
                robo,
                pensando,
            } => {
                if let Some(nome) = nome {
                    tela.agente.set(nome);
                }
                if let Some(robo) = crate::components::robo::ler(&robo) {
                    tela.robo.set(robo);
                }
                tela.pensando.set(pensando);
            }
            Aviso::AtaEmAndamento => tela.gerando_ata.set(true),
            Aviso::AtaFalhou => tela.gerando_ata.set(false),
            Aviso::Precos {
                banda_gb,
                transcricao_min,
                gpu_hora,
                armazenamento_gb_mes,
                ata,
            } => tela.precos.set(Some(zylos_contrato::sala_custo::Precos {
                banda_gb,
                transcricao_min,
                gpu_hora,
                armazenamento_gb_mes,
                ata,
            })),
            Aviso::TelaComAgente { quem } => tela.alerta.set(Some(format!(
                "{quem} mostrou a tela ao agente; ele pode usá-la nas respostas."
            ))),
            Aviso::Lembrete { texto } => tela.alerta.set(Some(texto)),
            Aviso::ControleDisponivel => tela.controle_disponivel.set(true),
            Aviso::ControlePedido { quem, nome } => tela.pedido_controle.set(Some((quem, nome))),
            Aviso::Controle {
                para,
                nome,
                segundos,
                motivo,
            } => {
                tela.pedido_controle.set(None);
                match para {
                    Some(para) => {
                        CONTROLANDO.with(|c| c.set(para == tela.eu.get_untracked()));
                        tela.controle.set(Some((
                            para,
                            nome.unwrap_or_default(),
                            segundos.unwrap_or(0),
                        )));
                    }
                    None => {
                        CONTROLANDO.with(|c| c.set(false));
                        tela.controle.set(None);
                        if let Some(m) = motivo {
                            tela.alerta.set(Some(format!("Controle da tela: {m}.")));
                        }
                    }
                }
            }
            Aviso::GravacaoSalva { trilhas, cortada } => tela
                .alerta
                .set(Some(super::texto_gravacao(trilhas, cortada))),
            Aviso::AgentesAcordados { bots } => tela.alerta.set(Some(format!(
                "Agentes avisados com a pauta: {}.",
                bots.join(", ")
            ))),
            Aviso::Ata { ata } => {
                tela.gerando_ata.set(false);
                tela.ata.set(Some(ata));
            }
            Aviso::AgenteBaixa { baixa } => VOZ.with(|v| {
                if let Some(voz) = v.borrow().as_ref() {
                    voz.set_volume(if baixa { 0.15 } else { 1.0 });
                }
            }),
            Aviso::AgenteCala => {
                // Fora do empréstimo: o `pause` chama de volta quem olha esta mesma célula.
                let voz = VOZ.with(|v| v.borrow().clone());
                if let Some(voz) = voz {
                    let _ = voz.pause();
                }
            }
            Aviso::AgenteFala { nome, texto, audio } => {
                if let Some(a) = audio {
                    tocar_mp3(a, tela.boca, tela.falando);
                }
                tela.agente.set(nome.clone());
                tela.falas.update(|f| {
                    f.push((nome, texto));
                    let excesso = f.len().saturating_sub(MAX_FALAS);
                    f.drain(..excesso);
                });
            }
            Aviso::Transcricao { quem, texto } => tela.falas.update(|f| {
                f.push((quem, texto));
                let excesso = f.len().saturating_sub(MAX_FALAS);
                f.drain(..excesso);
            }),
            // Tratados acima, por `Gravacao::depois`.
            Aviso::GravacaoAguardando { .. }
            | Aviso::GravacaoLiberada
            | Aviso::GravacaoNegada { .. }
            | Aviso::GravacaoPausada { .. }
            | Aviso::GravacaoParada => {}
            Aviso::NaEspera { id, nome } => tela.na_espera.update(|v| v.push((id, nome))),
            Aviso::Aprovado {
                voce,
                participantes,
                papel,
            } => {
                tela.sou_dono.set(papel == "dono");
                tela.dono_id.set(if papel == "dono" {
                    Some(voce.clone())
                } else {
                    participantes
                        .iter()
                        .find(|p| p.papel == "dono")
                        .map(|p| p.id.clone())
                });
                if let Some(dono) = tela.dono_id.get_untracked() {
                    cifra_ao_entrar(tela, &voce, papel == "dono", &dono);
                }
                tela.eu.set(voce);
                tela.pessoas.set(
                    participantes
                        .iter()
                        .map(|p| (p.id.clone(), p.nome.clone()))
                        .collect(),
                );
                tela.fase.set(Fase::NaChamada);
                manter_tela_ligada();
                ligar_volta_da_tela();
                LOCAL.with(|l| {
                    if let (Some(local), Some(v)) = (l.borrow().as_ref(), video("video-local")) {
                        v.set_src_object(Some(local));
                    }
                });
                if SFU.with(|s| s.get()) {
                    entrar_no_sfu();
                } else {
                    for p in participantes {
                        oferecer(p.id);
                    }
                }
            }
            Aviso::Entrou { id, nome } => tela.pessoas.update(|v| v.push((id, nome))),
            Aviso::Saiu { id } => {
                if let Some(pc) = CONEXOES.with(|c| c.borrow_mut().remove(&id)) {
                    pc.close();
                }
                REMOTOS.with(|r| r.borrow_mut().remove(&id));
                ligar_videos();
                tela.pessoas.update(|v| v.retain(|(p, _)| *p != id));
                cifra_saiu(tela, &id);
            }
            Aviso::Oferta { de, sdp } => responder(de, sdp),
            Aviso::Resposta { de, sdp } => spawn_local(async move {
                if let Some(pc) = CONEXOES.with(|c| c.borrow().get(&de).cloned()) {
                    let remota = descricao(RtcSdpType::Answer, &sdp);
                    let _ = JsFuture::from(pc.set_remote_description(&remota)).await;
                }
            }),
            Aviso::Candidato { de, candidato } => spawn_local(async move {
                let Some(pc) = CONEXOES.with(|c| c.borrow().get(&de).cloned()) else {
                    return;
                };
                let Ok(init) = js_sys::JSON::parse(&candidato) else {
                    return;
                };
                let init: RtcIceCandidateInit = init.unchecked_into();
                if let Ok(c) = RtcIceCandidate::new(&init) {
                    let promessa = pc.add_ice_candidate_with_opt_rtc_ice_candidate(Some(&c));
                    let _ = JsFuture::from(promessa).await;
                }
            }),
        }
    }

    /// F78.10: solta tudo da conexão que caiu; a volta refaz a chamada do zero.
    fn esquecer_chamada(tela: Tela) {
        for (_, pc) in CONEXOES.with(|c| std::mem::take(&mut *c.borrow_mut())) {
            pc.set_onconnectionstatechange(None);
            pc.close();
        }
        REMOTOS.with(|r| r.borrow_mut().clear());
        CONTROLANDO.with(|c| c.set(false));
        tela.pessoas.set(Vec::new());
        tela.na_espera.set(Vec::new());
        tela.controle.set(None);
        tela.pedido_controle.set(None);
        tela.pedido_gravacao.set(None);
        tela.gravacao.set(Gravacao::Nenhuma);
        tela.escuta.set(false);
        tela.pensando.set(false);
    }

    /// F78.10: tenta voltar com o passe até conseguir ou até o servidor não aceitar mais.
    fn voltar(tela: Tela, url: String) {
        tela.fase.set(Fase::Voltando);
        esquecer_chamada(tela);
        spawn_local(async move {
            for _ in 0..super::TENTATIVAS_DE_VOLTA {
                gloo_timers::future::TimeoutFuture::new(super::ESPERA_DE_VOLTA_MS).await;
                if tela.fase.get_untracked() != Fase::Voltando {
                    return;
                }
                let aberto = SOCKET.with(|s| s.borrow().as_ref().map(WebSocket::ready_state));
                if matches!(aberto, Some(WebSocket::CONNECTING | WebSocket::OPEN)) {
                    continue;
                }
                let Some(passe) = PASSE.with(|p| p.borrow().clone()) else {
                    break;
                };
                conectar(
                    tela,
                    url.clone(),
                    json!({ "tipo": "voltar", "passe": passe }),
                );
            }
            if tela.fase.get_untracked() == Fase::Voltando {
                PASSE.with(|p| p.borrow_mut().take());
                tela.fase
                    .set(Fase::Erro("A conexão com a sala caiu.".into()));
                soltar_tela();
            }
        });
    }

    /// Abre a conexão da sala e manda a 1ª mensagem: `entrar` ou `voltar`.
    fn conectar(tela: Tela, url: String, primeira: serde_json::Value) {
        let Ok(ws) = WebSocket::new(&url) else {
            tela.fase
                .set(Fase::Erro("Não foi possível conectar à sala.".into()));
            return;
        };
        let ao_abrir = Closure::<dyn FnMut()>::new(move || enviar(primeira.clone()));
        let esta = ws.clone();
        let na_mensagem = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
            let Some(texto) = e.data().as_string() else {
                return;
            };
            if let Ok(aviso) = serde_json::from_str::<Aviso>(&texto) {
                tratar(tela, aviso);
            }
        });
        let ao_fechar = Closure::<dyn FnMut()>::new(move || {
            // Uma conexão antiga que fecha tarde não mexe na atual.
            if SOCKET.with(|s| s.borrow().as_ref() != Some(&esta)) {
                return;
            }
            match tela.fase.get_untracked() {
                Fase::NaChamada => return voltar(tela, url.clone()),
                Fase::Voltando => return,
                _ => {}
            }
            if matches!(tela.fase.get_untracked(), Fase::Entrando | Fase::Espera) {
                tela.fase
                    .set(Fase::Erro("A conexão com a sala caiu.".into()));
            }
            soltar_tela();
        });
        ws.set_onopen(Some(ao_abrir.as_ref().unchecked_ref()));
        ws.set_onmessage(Some(na_mensagem.as_ref().unchecked_ref()));
        ws.set_onclose(Some(ao_fechar.as_ref().unchecked_ref()));
        ao_abrir.forget();
        na_mensagem.forget();
        ao_fechar.forget();
        SOCKET.with(|s| *s.borrow_mut() = Some(ws));
    }

    async fn pedir_camera_e_microfone() -> Option<MediaStream> {
        let pedido = MediaStreamConstraints::new();
        pedido.set_audio(&JsValue::TRUE);
        pedido.set_video(&JsValue::TRUE);
        let dispositivos = web_sys::window()?.navigator().media_devices().ok()?;
        let promessa = dispositivos.get_user_media_with_constraints(&pedido).ok()?;
        Some(JsFuture::from(promessa).await.ok()?.unchecked_into())
    }

    /// A página da sala (montada no lugar do cockpit quando o caminho é `/sala/<id>`).
    #[component]
    pub fn PaginaSala() -> impl IntoView {
        let tela = Tela {
            fase: RwSignal::new(Fase::Inicio),
            na_espera: RwSignal::new(Vec::new()),
            pessoas: RwSignal::new(Vec::new()),
            precos: RwSignal::new(None),
            eu: RwSignal::new(String::new()),
            dono_id: RwSignal::new(None),
            controle_disponivel: RwSignal::new(false),
            pedido_controle: RwSignal::new(None),
            controle: RwSignal::new(None),
            cifrada: RwSignal::new(false),
            codigo: RwSignal::new(None),
            sou_dono: RwSignal::new(false),
            gravacao: RwSignal::new(Gravacao::Nenhuma),
            pedido_gravacao: RwSignal::new(None),
            alerta: RwSignal::new(None),
            escuta: RwSignal::new(false),
            agente: RwSignal::new(String::new()),
            robo: RwSignal::new(Robo::automatico("zylos")),
            pensando: RwSignal::new(false),
            falando: RwSignal::new(false),
            boca: RwSignal::new(0.0),
            gerando_ata: RwSignal::new(false),
            ata: RwSignal::new(None),
            falas: RwSignal::new(Vec::new()),
        };
        let nome = RwSignal::new(String::new());
        let janela = web_sys::window().expect("janela do navegador");
        let local = janela.location();
        let caminho = local.pathname().unwrap_or_default();
        let sala = super::na_sala(&caminho);
        let convite = super::convite_do_hash(&local.hash().unwrap_or_default());
        // Tira o convite da barra de endereço para ele não ser copiado sem querer.
        if let Ok(h) = janela.history() {
            let _ = h.replace_state_with_url(&JsValue::NULL, "", Some(&caminho));
        }
        let (Some(sala), Some(convite)) = (sala, convite) else {
            return view! { <div class="sala"><h1>{crate::t!("Sala de reunião", "Meeting room")}</h1><p>{crate::t!("Link inválido ou incompleto.", "Invalid or incomplete link.")}</p></div> }
                .into_any();
        };
        let url = super::url_sinal(&local.origin().unwrap_or_default(), &sala);
        // Depois que a tela desenha um `<video>` novo, liga nele o vídeo que já chegou.
        Effect::new(move |_| {
            tela.pessoas.track();
            ligar_videos();
        });

        let entrar = move |_| {
            let nome = nome.get_untracked().trim().to_string();
            if nome.is_empty() {
                tela.fase
                    .set(Fase::Erro("Digite seu nome para entrar.".into()));
                return;
            }
            tela.fase.set(Fase::Entrando);
            let (url, convite) = (url.clone(), convite.clone());
            spawn_local(async move {
                match pedir_camera_e_microfone().await {
                    Some(m) => {
                        LOCAL.with(|l| *l.borrow_mut() = Some(m));
                        let entrar = json!({ "tipo": "entrar", "convite": convite, "nome": nome });
                        conectar(tela, url, entrar);
                    }
                    None => tela
                        .fase
                        .set(Fase::Erro("Permita câmera e microfone para entrar.".into())),
                }
            });
        };
        let responder_gravacao = move |aceito: bool| {
            enviar(json!({ "tipo": "responder_gravacao", "aceito": aceito }));
            tela.pedido_gravacao.set(None);
            tela.alerta.set(None);
        };
        let gravacao = move |_| {
            tela.alerta.set(None);
            let tipo = if tela.gravacao.get_untracked().em_andamento() {
                "parar_gravacao"
            } else {
                "pedir_gravacao"
            };
            enviar(json!({ "tipo": tipo }));
        };
        let decidir = move |tipo: &'static str, id: String| {
            enviar(json!({ "tipo": tipo, "id": id }));
            tela.na_espera.update(|v| v.retain(|(p, _)| *p != id));
        };

        // F49.16: no celular, aviso para manter a tela ligada e a página aberta.
        let celular = web_sys::window()
            .and_then(|j| j.navigator().user_agent().ok())
            .is_some_and(|ua| super::eh_celular(&ua));
        view! {
            <div class="sala">
                <h1>{crate::t!("Sala de reunião", "Meeting room")}</h1>
                <Show when=move || celular>
                    <p class="sala-aviso-celular">{super::AVISO_CELULAR}</p>
                </Show>
                <Show when=move || tela.cifrada.get()>
                    <p class="sala-cifrada">
                        {crate::t!("Sala cifrada ponta a ponta: o servidor não vê nem ouve a reunião. Código de segurança: ", "End-to-end encrypted room: the server can neither see nor hear the meeting. Safety code: ")}
                        <strong class="sala-codigo">{move || tela.codigo.get().unwrap_or_else(|| "preparando…".into())}</strong>
                        {crate::t!(" (confiram em voz alta: tem que ser igual para todos).", " (read it aloud: it must be the same for everyone).")}
                    </p>
                </Show>
                <Show when=move || tela.fase.get() == Fase::Inicio>
                    <label>{crate::t!("Seu nome ", "Your name ")} <input prop:value=nome on:input=move |e| nome.set(event_target_value(&e))/></label>
                    <button on:click=entrar.clone()>{crate::t!("Entrar", "Join")}</button>
                </Show>
                <p>{move || match tela.fase.get() {
                    Fase::Entrando => "Entrando…".to_string(),
                    Fase::Espera => "Aguardando o dono da sala aprovar sua entrada…".to_string(),
                    Fase::Voltando => "A conexão caiu. Voltando para a reunião…".to_string(),
                    Fase::Recusado => "O dono da sala não aprovou sua entrada.".to_string(),
                    Fase::Erro(m) => m,
                    Fase::Inicio | Fase::NaChamada => String::new(),
                }}</p>
                <Show when=move || tela.fase.get() == Fase::NaChamada>
                    <p class="sala-gravacao" role="status">{move || tela.gravacao.get().texto()}</p>
                    <Show when=move || tela.sou_dono.get() && !tela.cifrada.get()>
                        <button on:click=gravacao>{move || if tela.gravacao.get().em_andamento() { "Parar gravação" } else { "Pedir para gravar" }}</button>
                    </Show>
                    {move || tela.pedido_gravacao.get().map(|por| view! {
                        <div class="sala-consentimento" role="alertdialog">
                            <p>{format!("{por} quer gravar a reunião. A gravação só acontece se todos aceitarem.")}</p>
                            <button on:click=move |_| responder_gravacao(true)>{crate::t!("Aceito ser gravado", "I agree to be recorded")}</button>
                            <button on:click=move |_| responder_gravacao(false)>{crate::t!("Não aceito", "I do not agree")}</button>
                        </div>
                    })}
                    {move || tela.alerta.get().map(|m| view! { <p class="sala-alerta" role="alert">{m}</p> })}
                    <Show when=move || tela.escuta.get()>
                        <p class="sala-escuta" role="status">{crate::t!("O agente do dono está ouvindo e transcrevendo.", "The owner's agent is listening and transcribing.")}</p>
                        <button on:click=move |_| {
                            tela.alerta.set(None);
                            mostrar_tela(tela);
                        }>{crate::t!("Mostrar minha tela ao agente", "Show my screen to the agent")}</button>
                    </Show>
                    <Show when=move || tela.controle_disponivel.get() && !tela.sou_dono.get() && tela.controle.get().is_none()>
                        <button on:click=move |_| {
                            ligar_teclado_do_controle();
                            enviar(json!({ "tipo": "controle_pedir" }));
                            tela.alerta.set(Some("Pedido de controle enviado ao dono.".into()));
                        }>{crate::t!("Pedir controle da tela do dono", "Ask to control the owner's screen")}</button>
                    </Show>
                    {move || tela.pedido_controle.get().map(|(_, nome)| view! {
                        <p class="sala-controle-pedido" role="alert">
                            {format!("{nome} pede o controle da sua tela (mouse e teclado). ")}
                            <button on:click=move |_| enviar(json!({ "tipo": "controle_responder", "aceito": true, "minutos": 5 }))>{crate::t!("Permitir por 5 min", "Allow for 5 min")}</button>
                            <button on:click=move |_| {
                                enviar(json!({ "tipo": "controle_responder", "aceito": false }));
                                tela.pedido_controle.set(None);
                            }>{crate::t!("Recusar", "Decline")}</button>
                        </p>
                    })}
                    {move || tela.controle.get().map(|(para, nome, segundos)| {
                        let eu = para == tela.eu.get();
                        view! {
                            <p class="sala-controle" role="status">
                                {super::texto_controle(&nome, eu, segundos)}
                                <Show when=move || eu || tela.sou_dono.get()>
                                    <button on:click=move |_| enviar(json!({ "tipo": "controle_devolver" }))>{crate::t!("Devolver o controle", "Give control back")}</button>
                                </Show>
                            </p>
                        }
                    })}
                    <Show when=move || tela.sou_dono.get() && !tela.cifrada.get()>
                        <button on:click=move |_| {
                            tela.alerta.set(None);
                            enviar(json!({ "tipo": "escuta", "ligada": !tela.escuta.get_untracked() }));
                        }>{move || if tela.escuta.get() { "Desligar o agente" } else { "Ligar o agente" }}</button>
                        <button disabled=move || tela.gerando_ata.get() on:click=move |_| {
                            tela.alerta.set(None);
                            enviar(json!({ "tipo": "gerar_ata" }));
                        }>{crate::t!("Gerar ata", "Write minutes")}</button>
                    </Show>
                    {move || {
                        let p = tela.precos.get()?;
                        let s = zylos_contrato::sala_custo::Situacao {
                            pessoas: tela.pessoas.with(|v| v.len() as u32) + 1,
                            sfu: SFU.with(|s| s.get()),
                            gravando: tela.gravacao.with(|g| g.em_andamento()),
                            agente: tela.escuta.get(),
                        };
                        let (agora, tudo) = super::texto_custo(&p, s);
                        Some(view! {
                            <div class="sala-custo" role="note">
                                <p>{agora}</p>
                                <p>{tudo}</p>
                            </div>
                        })
                    }}
                    <Show when=move || tela.gerando_ata.get()>
                        <p class="sala-ata-andamento" role="status">{crate::t!("Escrevendo a ata da reunião…", "Writing the meeting minutes…")}</p>
                    </Show>
                    {move || tela.ata.get().map(|ata| view! {
                        <section class="sala-ata" aria-label=crate::t!("Ata da reunião", "Meeting minutes")>
                            <h2>{crate::t!("Ata da reunião", "Meeting minutes")}</h2>
                            <p>{ata.resumo}</p>
                            <Show when={let n = ata.decisoes.len(); move || n > 0}>
                                <h3>{crate::t!("Decisões", "Decisions")}</h3>
                            </Show>
                            <ul>{ata.decisoes.into_iter().map(|d| view! { <li>{d}</li> }).collect_view()}</ul>
                            <Show when={let n = ata.tarefas.len(); move || n > 0}>
                                <h3>{crate::t!("Tarefas", "Tasks")}</h3>
                            </Show>
                            <ul class="sala-ata-tarefas">{ata.tarefas.into_iter().map(|t| {
                                let quem = t.responsavel.unwrap_or_else(|| "sem responsável".into());
                                let prazo = t.prazo.map(|p| format!(" (prazo: {p})")).unwrap_or_default();
                                view! { <li>{format!("{} — {quem}{prazo}", t.descricao)}</li> }
                            }).collect_view()}</ul>
                        </section>
                    })}
                    <Show when=move || !tela.falas.get().is_empty()>
                        <ol class="sala-transcricao" aria-live="polite" aria-label=crate::t!("Transcrição", "Transcript")>
                            {move || tela.falas.get().into_iter().map(|(quem, texto)| view! {
                                <li><strong>{quem}": "</strong>{texto}</li>
                            }).collect_view()}
                        </ol>
                    </Show>
                </Show>
                <ul class="sala-espera">
                    <For each=move || tela.na_espera.get() key=|(id, _)| id.clone() let:pessoa>
                        <li>
                            {pessoa.1.clone()} " quer entrar "
                            <button on:click={let id = pessoa.0.clone(); move |_| decidir("aprovar", id.clone())}>{crate::t!("Aprovar", "Approve")}</button>
                            <button on:click={let id = pessoa.0.clone(); move |_| decidir("recusar", id.clone())}>{crate::t!("Recusar", "Decline")}</button>
                        </li>
                    </For>
                </ul>
                <div class="sala-videos" style:display=move || if tela.fase.get() == Fase::NaChamada { "flex" } else { "none" } style:flex-wrap="wrap" style:gap="8px">
                    <video id="video-local" autoplay=true muted=true playsinline=true style:width=LARGURA_VIDEO></video>
                    <For each=move || tela.pessoas.get() key=|(id, _)| id.clone() let:pessoa>
                        <figure>
                            <video
                                id=format!("video-{}", pessoa.0)
                                autoplay=true
                                playsinline=true
                                style:width=LARGURA_VIDEO
                                style:cursor={let id = pessoa.0.clone(); move || {
                                    let controlando = tela.controle.get().is_some_and(|(p, _, _)| p == tela.eu.get());
                                    if controlando && tela.dono_id.get().as_deref() == Some(id.as_str()) { "crosshair" } else { "default" }
                                }}
                                on:mousedown={let id = pessoa.0.clone(); move |e| {
                                    if tela.dono_id.get_untracked().as_deref() == Some(id.as_str()) {
                                        clique_no_video(e, &id);
                                    }
                                }}
                                on:contextmenu=move |e| { if CONTROLANDO.with(|c| c.get()) { e.prevent_default(); } }
                            ></video>
                            <figcaption>{pessoa.1.clone()}</figcaption>
                        </figure>
                    </For>
                    <Show when=move || tela.escuta.get()>
                        <RostoDoAgente
                            nome=tela.agente
                            robo=tela.robo
                            estado=Signal::derive(move || Estado::de(tela.falando.get(), tela.pensando.get()))
                            abertura=tela.boca
                            largura=LARGURA_VIDEO
                        />
                    </Show>
                </div>
            </div>
        }
        .into_any()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_sala_e_convite_do_link() {
        let id = "ab".repeat(16);
        assert_eq!(na_sala(&format!("/sala/{id}")), Some(id.clone()));
        assert_eq!(na_sala(&format!("/sala/{id}/")), Some(id.clone()));
        assert_eq!(na_sala("/sala/"), None);
        assert_eq!(na_sala("/sala/XYZ"), None);
        assert_eq!(na_sala("/salada/ab"), None);
        let token = "c".repeat(64);
        assert_eq!(convite_do_hash(&format!("#convite={token}")), Some(token));
        assert_eq!(convite_do_hash("#convite=abc"), None);
        assert_eq!(convite_do_hash(""), None);
    }

    #[test]
    fn url_do_websocket_segue_o_esquema_da_pagina() {
        assert_eq!(
            url_sinal("http://127.0.0.1:8080", "ab"),
            "ws://127.0.0.1:8080/sala/ab/sinal"
        );
        assert_eq!(
            url_sinal("https://zylos.exemplo", "ab"),
            "wss://zylos.exemplo/sala/ab/sinal"
        );
    }

    #[test]
    fn le_os_avisos_do_servidor() {
        let a: Aviso = serde_json::from_str(
            r#"{"tipo":"aprovado","voce":"v","participantes":[{"id":"d","nome":"Dono","papel":"dono"}]}"#,
        )
        .unwrap();
        let dono = Pessoa {
            id: "d".into(),
            nome: "Dono".into(),
            papel: "dono".into(),
        };
        assert_eq!(
            a,
            Aviso::Aprovado {
                voce: "v".into(),
                papel: String::new(),
                participantes: vec![dono]
            }
        );
        let e: Aviso = serde_json::from_str(r#"{"tipo":"erro","mensagem":"x"}"#).unwrap();
        assert_eq!(
            e,
            Aviso::Erro {
                mensagem: "x".into()
            }
        );
    }

    #[test]
    fn le_os_servidores_ice() {
        let aviso: Aviso = serde_json::from_str(
            r#"{"tipo":"ice","politica":"relay","servidores":[{"urls":["stun:203.0.113.10:3478"]}]}"#,
        )
        .unwrap();
        let Aviso::Ice {
            politica,
            servidores,
        } = aviso
        else {
            panic!("esperava ice");
        };
        assert_eq!(politica, "relay");
        assert_eq!(servidores[0]["urls"][0], "stun:203.0.113.10:3478");
    }

    #[test]
    fn estimativa_mostra_agora_e_com_tudo_ligado() {
        let p: Aviso = serde_json::from_str(
            r#"{"tipo":"precos","banda_gb":0.09,"transcricao_min":0.006,"gpu_hora":0,"armazenamento_gb_mes":0.023,"ata":0.01}"#,
        )
        .unwrap();
        let Aviso::Precos {
            banda_gb,
            transcricao_min,
            gpu_hora,
            armazenamento_gb_mes,
            ata,
        } = p
        else {
            panic!("esperava preços");
        };
        let precos = zylos_contrato::sala_custo::Precos {
            banda_gb,
            transcricao_min,
            gpu_hora,
            armazenamento_gb_mes,
            ata,
        };
        let (agora, tudo) = texto_custo(
            &precos,
            zylos_contrato::sala_custo::Situacao {
                pessoas: 4,
                sfu: true,
                gravando: false,
                agente: false,
            },
        );
        assert_eq!(agora, "Custo estimado agora: US$ 0,60 por hora (banda US$ 0,60, transcrição US$ 0,00, gravação guardada US$ 0,00 por mês, ata US$ 0,00).");
        assert!(tudo.contains("transcrição US$ 0,36"), "{tudo}");
    }

    #[test]
    fn foto_da_tela_vai_em_pedacos() {
        let b = "A".repeat(PEDACO_TELA * 2 + 10);
        let ps = pedacos_da_tela(&b);
        assert_eq!(ps.len(), 3);
        assert_eq!(ps[2]["n"], 2);
        assert_eq!(ps[0]["total"], 3);
        let junto: String = ps.iter().map(|p| p["dados"].as_str().unwrap()).collect();
        assert_eq!(junto, b);
        let a: Aviso = serde_json::from_str(r#"{"tipo":"tela_com_agente","quem":"Ana"}"#).unwrap();
        assert!(matches!(a, Aviso::TelaComAgente { quem } if quem == "Ana"));
    }

    #[test]
    fn le_a_apresentacao_e_o_estado_do_agente() {
        let a: Aviso = serde_json::from_str(
            r#"{"tipo":"agente_estado","nome":"zylos","robo":{"forma":"gota","cor":"azul"},"pensando":false}"#,
        )
        .unwrap();
        assert!(
            matches!(a, Aviso::AgenteEstado { nome: Some(n), robo, pensando: false }
                if n == "zylos" && crate::components::robo::ler(&robo).is_some())
        );
        let a: Aviso = serde_json::from_str(r#"{"tipo":"agente_estado","pensando":true}"#).unwrap();
        assert!(matches!(
            a,
            Aviso::AgenteEstado {
                nome: None,
                pensando: true,
                ..
            }
        ));
    }

    #[test]
    fn le_a_fala_do_agente() {
        let a: Aviso = serde_json::from_str(
            r#"{"tipo":"agente_fala","nome":"zylos","texto":"O prazo é sexta.","audio":"SUQz","formato":"mp3","ms":900}"#,
        )
        .unwrap();
        assert!(matches!(a, Aviso::AgenteFala { audio: Some(x), .. } if x == "SUQz"));
        let sem: Aviso =
            serde_json::from_str(r#"{"tipo":"agente_fala","nome":"zylos","texto":"Oi"}"#).unwrap();
        assert!(matches!(sem, Aviso::AgenteFala { audio: None, .. }));
    }

    #[test]
    fn reconhece_celular() {
        assert!(eh_celular("Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Mobile Safari/537.36"));
        assert!(eh_celular("Mozilla/5.0 (iPhone; CPU iPhone OS 17_4 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Mobile/15E148 Safari/604.1"));
        assert!(!eh_celular("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/124.0.0.0 Safari/537.36"));
        assert!(!eh_celular("Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.4 Safari/605.1.15"));
    }

    #[test]
    fn clique_no_video_vira_ponto_da_tela() {
        // Caixa 400x300 com vídeo 16:9: imagem 400x225, faixas de 37,5 em cima e embaixo.
        assert_eq!(
            ponto_no_video((200.0, 150.0), (400.0, 300.0), (1920.0, 1080.0)),
            Some((0.5, 0.5))
        );
        assert_eq!(
            ponto_no_video((0.0, 37.5), (400.0, 300.0), (1920.0, 1080.0)),
            Some((0.0, 0.0))
        );
        assert_eq!(
            ponto_no_video((200.0, 10.0), (400.0, 300.0), (1920.0, 1080.0)),
            None
        );
        assert_eq!(
            ponto_no_video((1.0, 1.0), (0.0, 300.0), (1920.0, 1080.0)),
            None
        );
    }

    #[test]
    fn le_os_avisos_do_controle() {
        let c: Aviso =
            serde_json::from_str(r#"{"tipo":"controle","para":"b","nome":"Bia","segundos":300}"#)
                .unwrap();
        assert!(
            matches!(c, Aviso::Controle { para: Some(ref p), segundos: Some(300), .. } if p == "b")
        );
        let fim: Aviso =
            serde_json::from_str(r#"{"tipo":"controle","para":null,"motivo":"o tempo acabou"}"#)
                .unwrap();
        assert!(matches!(
            fim,
            Aviso::Controle {
                para: None,
                motivo: Some(_),
                ..
            }
        ));
        let p: Aviso =
            serde_json::from_str(r#"{"tipo":"controle_pedido","quem":"b","nome":"Bia"}"#).unwrap();
        assert!(matches!(p, Aviso::ControlePedido { .. }));
        let d: Aviso = serde_json::from_str(r#"{"tipo":"controle_disponivel"}"#).unwrap();
        assert_eq!(d, Aviso::ControleDisponivel);
        assert!(texto_controle("Bia", false, 299).contains("Bia está com o controle"));
        assert!(texto_controle("Bia", true, 61).contains("até 2 min"));
    }

    #[test]
    fn le_a_gravacao_salva() {
        let g: Aviso =
            serde_json::from_str(r#"{"tipo":"gravacao_salva","trilhas":4,"cortada":false}"#)
                .unwrap();
        let Aviso::GravacaoSalva { trilhas, cortada } = g else {
            panic!("esperava gravacao_salva");
        };
        assert_eq!(texto_gravacao(trilhas, cortada), "Gravação guardada: 4 trilhas, uma de áudio e uma de vídeo por pessoa, na pasta da sala.");
        assert!(texto_gravacao(2, true).contains("tamanho máximo"));
    }

    #[test]
    fn le_lembrete_e_agentes_acordados() {
        let l: Aviso =
            serde_json::from_str(r#"{"tipo":"lembrete","texto":"começa em 10 minutos"}"#).unwrap();
        assert!(matches!(l, Aviso::Lembrete { texto } if texto.contains("10 minutos")));
        let a: Aviso =
            serde_json::from_str(r#"{"tipo":"agentes_acordados","bots":["ata"]}"#).unwrap();
        assert!(matches!(a, Aviso::AgentesAcordados { bots } if bots == ["ata"]));
    }

    #[test]
    fn le_a_ata_e_o_agente() {
        let ata: Aviso = serde_json::from_str(
            r#"{"tipo":"ata","ata":{"resumo":"R","tarefas":[{"descricao":"T","responsavel":null}]},"markdown":"md"}"#,
        )
        .unwrap();
        let Aviso::Ata { ata } = ata else {
            panic!("esperava a ata")
        };
        assert_eq!(ata.resumo, "R");
        assert!(ata.decisoes.is_empty());
        assert_eq!(ata.tarefas[0].responsavel, None);
        let escuta: Aviso = serde_json::from_str(r#"{"tipo":"escuta","ligada":true}"#).unwrap();
        assert_eq!(escuta, Aviso::Escuta { ligada: true });
    }

    #[test]
    fn situacao_da_gravacao_segue_os_avisos() {
        let ler = |json: &str| serde_json::from_str::<Aviso>(json).unwrap();
        let g = Gravacao::depois(&ler(
            r#"{"tipo":"gravacao_aguardando","faltam":["Ana","Bia"]}"#,
        ))
        .unwrap();
        assert_eq!(g.texto(), "Pedido de gravação: falta o aceite de Ana, Bia.");
        assert!(g.em_andamento());
        let g = Gravacao::depois(&ler(
            r#"{"tipo":"gravacao_negada","motivo":"Bia não aceitou a gravação"}"#,
        ))
        .unwrap();
        assert_eq!(g.texto(), "Sem gravação: Bia não aceitou a gravação.");
        assert!(!g.em_andamento());
        assert_eq!(
            Gravacao::depois(&ler(r#"{"tipo":"gravacao_liberada"}"#)),
            Some(Gravacao::Liberada)
        );
        assert_eq!(Gravacao::depois(&ler(r#"{"tipo":"espera"}"#)), None);
        let pedido = ler(r#"{"tipo":"pedido_de_gravacao","por":"Dono"}"#);
        assert_eq!(pedido, Aviso::PedidoDeGravacao { por: "Dono".into() });
        let aprovado = ler(r#"{"tipo":"aprovado","voce":"v","papel":"dono","participantes":[]}"#);
        assert!(matches!(aprovado, Aviso::Aprovado { papel, .. } if papel == "dono"));
    }
}
