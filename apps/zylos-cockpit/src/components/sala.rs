//! F49.4: página da sala de reunião. O convidado abre `/sala/<id>#convite=<token>` (sem login
//! no cockpit), dá o nome, libera câmera e microfone e espera o dono aprovar. A mídia vai
//! direto entre os navegadores (malha P2P, até 8 pessoas); o gateway só repassa a sinalização
//! e só entre aprovados (`zylos_live_comm::salas`).

use serde::Deserialize;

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
    /// Aprovado; `participantes` são os outros que já estão na chamada.
    Aprovado {
        /// Meu id.
        voce: String,
        /// Quem já está na chamada.
        participantes: Vec<Pessoa>,
    },
    /// O dono não aprovou.
    Recusado,
    /// (Só para donos) alguém espera aprovação.
    NaEspera {
        /// Id de quem espera.
        id: String,
        /// Nome de quem espera.
        nome: String,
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
    /// Pedido recusado pelo servidor.
    Erro {
        /// Motivo.
        mensagem: String,
    },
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
        HtmlMediaElement, MediaStream, MediaStreamConstraints, MessageEvent, RtcConfiguration,
        RtcIceCandidate, RtcIceCandidateInit, RtcPeerConnection, RtcPeerConnectionIceEvent,
        RtcSdpType, RtcSessionDescriptionInit, RtcTrackEvent, WebSocket,
    };

    use super::{Aviso, Fase};

    thread_local! {
        static SOCKET: RefCell<Option<WebSocket>> = const { RefCell::new(None) };
        static LOCAL: RefCell<Option<MediaStream>> = const { RefCell::new(None) };
        /// Uma conexão por participante (malha P2P).
        static CONEXOES: RefCell<HashMap<String, RtcPeerConnection>> = RefCell::new(HashMap::new());
        /// Vídeo de cada participante, guardado porque ele pode chegar antes da tela criar o
        /// `<video>` dele.
        static REMOTOS: RefCell<HashMap<String, MediaStream>> = RefCell::new(HashMap::new());
        /// Configuração WebRTC (JSON) com o STUN/TURN que o servidor mandou.
        static ICE: RefCell<Option<String>> = const { RefCell::new(None) };
    }

    /// `RtcConfiguration` com os servidores ICE recebidos (vazia se o servidor não tem TURN).
    fn configuracao() -> RtcConfiguration {
        ICE.with(|i| {
            i.borrow()
                .as_deref()
                .and_then(|json| js_sys::JSON::parse(json).ok())
                .map_or_else(RtcConfiguration::new, |v| v.unchecked_into())
        })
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

    /// Até 3 vídeos por linha em tela larga; 1 por linha no celular.
    const LARGURA_VIDEO: &str = "min(100%, 32vw, 480px)";

    #[derive(Clone, Copy)]
    struct Tela {
        fase: RwSignal<Fase>,
        na_espera: RwSignal<Vec<(String, String)>>,
        pessoas: RwSignal<Vec<(String, String)>>,
    }

    fn enviar(valor: serde_json::Value) {
        SOCKET.with(|s| {
            if let Some(ws) = s.borrow().as_ref() {
                let _ = ws.send_with_str(&valor.to_string());
            }
        });
    }

    fn video(id: &str) -> Option<HtmlMediaElement> {
        web_sys::window()?
            .document()?
            .get_element_by_id(id)?
            .dyn_into::<HtmlMediaElement>()
            .ok()
    }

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
                        pc.add_track_0(&faixa, local);
                    }
                }
            }
        });
        let para = id.to_string();
        let no_candidato = Closure::<dyn FnMut(RtcPeerConnectionIceEvent)>::new(
            move |e: RtcPeerConnectionIceEvent| {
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
            let Ok(fluxo) = e.streams().get(0).dyn_into::<MediaStream>() else {
                return;
            };
            REMOTOS.with(|r| r.borrow_mut().insert(de.clone(), fluxo));
            ligar_videos();
        });
        pc.set_ontrack(Some(na_faixa.as_ref().unchecked_ref()));
        na_faixa.forget();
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

    fn tratar(tela: Tela, aviso: Aviso) {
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
            Aviso::Recusado => tela.fase.set(Fase::Recusado),
            Aviso::Erro { mensagem } => tela.fase.set(Fase::Erro(mensagem)),
            Aviso::NaEspera { id, nome } => tela.na_espera.update(|v| v.push((id, nome))),
            Aviso::Aprovado { participantes, .. } => {
                tela.pessoas.set(
                    participantes
                        .iter()
                        .map(|p| (p.id.clone(), p.nome.clone()))
                        .collect(),
                );
                tela.fase.set(Fase::NaChamada);
                LOCAL.with(|l| {
                    if let (Some(local), Some(v)) = (l.borrow().as_ref(), video("video-local")) {
                        v.set_src_object(Some(local));
                    }
                });
                for p in participantes {
                    oferecer(p.id);
                }
            }
            Aviso::Entrou { id, nome } => tela.pessoas.update(|v| v.push((id, nome))),
            Aviso::Saiu { id } => {
                if let Some(pc) = CONEXOES.with(|c| c.borrow_mut().remove(&id)) {
                    pc.close();
                }
                REMOTOS.with(|r| r.borrow_mut().remove(&id));
                tela.pessoas.update(|v| v.retain(|(p, _)| *p != id));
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

    fn conectar(tela: Tela, url: String, convite: String, nome: String) {
        let Ok(ws) = WebSocket::new(&url) else {
            tela.fase
                .set(Fase::Erro("Não foi possível conectar à sala.".into()));
            return;
        };
        let ao_abrir = Closure::<dyn FnMut()>::new(move || {
            enviar(json!({ "tipo": "entrar", "convite": convite, "nome": nome }));
        });
        let na_mensagem = Closure::<dyn FnMut(MessageEvent)>::new(move |e: MessageEvent| {
            let Some(texto) = e.data().as_string() else {
                return;
            };
            if let Ok(aviso) = serde_json::from_str::<Aviso>(&texto) {
                tratar(tela, aviso);
            }
        });
        let ao_fechar = Closure::<dyn FnMut()>::new(move || {
            if matches!(
                tela.fase.get_untracked(),
                Fase::Entrando | Fase::Espera | Fase::NaChamada
            ) {
                tela.fase
                    .set(Fase::Erro("A conexão com a sala caiu.".into()));
            }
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
            return view! { <div class="sala"><h1>"Sala de reunião"</h1><p>"Link inválido ou incompleto."</p></div> }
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
                        conectar(tela, url, convite, nome);
                    }
                    None => tela
                        .fase
                        .set(Fase::Erro("Permita câmera e microfone para entrar.".into())),
                }
            });
        };
        let decidir = move |tipo: &'static str, id: String| {
            enviar(json!({ "tipo": tipo, "id": id }));
            tela.na_espera.update(|v| v.retain(|(p, _)| *p != id));
        };

        view! {
            <div class="sala">
                <h1>"Sala de reunião"</h1>
                <Show when=move || tela.fase.get() == Fase::Inicio>
                    <label>"Seu nome " <input prop:value=nome on:input=move |e| nome.set(event_target_value(&e))/></label>
                    <button on:click=entrar.clone()>"Entrar"</button>
                </Show>
                <p>{move || match tela.fase.get() {
                    Fase::Entrando => "Entrando…".to_string(),
                    Fase::Espera => "Aguardando o dono da sala aprovar sua entrada…".to_string(),
                    Fase::Recusado => "O dono da sala não aprovou sua entrada.".to_string(),
                    Fase::Erro(m) => m,
                    Fase::Inicio | Fase::NaChamada => String::new(),
                }}</p>
                <ul class="sala-espera">
                    <For each=move || tela.na_espera.get() key=|(id, _)| id.clone() let:pessoa>
                        <li>
                            {pessoa.1.clone()} " quer entrar "
                            <button on:click={let id = pessoa.0.clone(); move |_| decidir("aprovar", id.clone())}>"Aprovar"</button>
                            <button on:click={let id = pessoa.0.clone(); move |_| decidir("recusar", id.clone())}>"Recusar"</button>
                        </li>
                    </For>
                </ul>
                <div class="sala-videos" style:display=move || if tela.fase.get() == Fase::NaChamada { "flex" } else { "none" } style:flex-wrap="wrap" style:gap="8px">
                    <video id="video-local" autoplay=true muted=true playsinline=true style:width=LARGURA_VIDEO></video>
                    <For each=move || tela.pessoas.get() key=|(id, _)| id.clone() let:pessoa>
                        <figure>
                            <video id=format!("video-{}", pessoa.0) autoplay=true playsinline=true style:width=LARGURA_VIDEO></video>
                            <figcaption>{pessoa.1.clone()}</figcaption>
                        </figure>
                    </For>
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
        };
        assert_eq!(
            a,
            Aviso::Aprovado {
                voce: "v".into(),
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
}
