//! F78.10: a sala de reunião em redes simuladas. O gateway real fica num "datacenter"; a dona
//! da reunião, num 4G; o convidado, num Wi-Fi atrás de um roteador doméstico. Cada um tem a
//! própria pilha de rede (n0-computer/patchbay, MIT/Apache-2.0). Os participantes falam a
//! mesma sinalização da página da sala e mandam áudio de verdade (WebRTC, `str0m`).
//!
//! Só roda com `ZYLOS_REDE_RUIM=1`: precisa de Linux, `tc`, `nft` e namespaces de usuário.

#[cfg(not(target_os = "linux"))]
fn main() {}

#[cfg(target_os = "linux")]
fn main() -> anyhow::Result<()> {
    if std::env::var("ZYLOS_REDE_RUIM").as_deref() != Ok("1") {
        eprintln!("rede ruim: pulado (ligue com ZYLOS_REDE_RUIM=1)");
        return Ok(());
    }
    // Antes de qualquer thread: o processo inteiro entra no namespace de usuário.
    patchbay::init_userns()?;
    tokio::runtime::Runtime::new()?.block_on(laboratorio::rodar())
}

#[cfg(target_os = "linux")]
mod laboratorio {
    use std::net::SocketAddr;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use anyhow::{bail, ensure, Context, Result};
    use axum::body::Body;
    use axum::http::Request;
    use axum::Router;
    use futures_util::{SinkExt, StreamExt};
    use patchbay::{Device, IpSupport, Lab, LinkCondition, LinkDirection, RouterPreset};
    use serde_json::{json, Value};
    use str0m::change::{SdpAnswer, SdpOffer};
    use str0m::media::{Direction, MediaKind, MediaTime, Mid};
    use str0m::net::{Protocol, Receive};
    use str0m::{Candidate, Event, IceConnectionState, Input, Output, Rtc};
    use tokio::net::UdpSocket;
    use tokio_tungstenite::tungstenite::Message;
    use tower::ServiceExt;
    use zylos_gateway::identidade::Identidade;
    use zylos_gateway::sala_api::{rotas_api, rotas_publicas, SalasApi};

    const PORTA_HTTP: u16 = 3000;
    const PORTA_SFU: u16 = 3478;
    /// Um pacote de áudio a cada 20 ms, como o navegador.
    const PACOTE: Duration = Duration::from_millis(20);

    /// O que cada participante conta para o teste.
    #[derive(Default)]
    struct Placar {
        /// Pacotes de áudio que chegaram dos outros.
        ouvidos: AtomicU64,
        /// Vezes que entrou na chamada (1 = nunca caiu).
        entradas: AtomicU64,
    }

    impl Placar {
        fn ouvidos(&self) -> u64 {
            self.ouvidos.load(Ordering::Relaxed)
        }

        /// Quantos pacotes chegaram durante `tempo`.
        async fn ouvidos_em(&self, tempo: Duration) -> u64 {
            let antes = self.ouvidos();
            tokio::time::sleep(tempo).await;
            self.ouvidos() - antes
        }

        /// Espera voltar a chegar áudio (25 pacotes); devolve quanto demorou.
        async fn voltar_a_ouvir(&self, prazo: Duration) -> Result<Duration> {
            let (inicio, antes) = (Instant::now(), self.ouvidos());
            while self.ouvidos() < antes + 25 {
                ensure!(inicio.elapsed() < prazo, "sem áudio depois de {prazo:?}");
                tokio::time::sleep(Duration::from_millis(50)).await;
            }
            Ok(inicio.elapsed())
        }
    }

    pub async fn rodar() -> Result<()> {
        let lab = Lab::new().await?;
        let roteador = async |nome, tipo| {
            let r = lab.add_router(nome).preset(tipo);
            r.ip_support(IpSupport::V4Only).build().await
        };
        let dc = roteador("dc", RouterPreset::Public).await?;
        let casa = roteador("casa", RouterPreset::Home).await?;
        let torre = roteador("torre", RouterPreset::IspCgnat).await?;
        let servidor = lab.add_device("servidor").iface("eth0", dc.id());
        let servidor = servidor.build().await?;
        let dona = lab.add_device("dona").iface("eth0", torre.id());
        let dona = dona.build().await?;
        let convidado = lab.add_device("convidado").iface("eth0", casa.id());
        let convidado = convidado.build().await?;
        rede(&dona, LinkCondition::mobile_4g()).await?;
        rede(&convidado, LinkCondition::wifi()).await?;

        let ip = servidor.ip().context("servidor sem IP")?;
        std::env::set_var("ZYLOS_SFU_IP", ip.to_string());
        std::env::set_var("ZYLOS_SFU_PORTA", PORTA_SFU.to_string());
        let links = servidor.spawn(async |_| subir_gateway().await)?.await??;

        let sfu = SocketAddr::from((ip, PORTA_SFU));
        let placar_dona = entrar(&dona, sfu, &links.0, "Dona")?;
        // O convite do convidado vale uma entrada só: a volta tem de ser pelo passe.
        let placar = entrar(&convidado, sfu, &links.1, "Convidado")?;

        let demora = placar.voltar_a_ouvir(Duration::from_secs(20)).await?;
        println!("começo: os dois se ouvem em {demora:?}");
        placar_dona.voltar_a_ouvir(Duration::from_secs(20)).await?;

        rede(&convidado, LinkCondition::wifi_bad()).await?;
        let ouvidos = placar.ouvidos_em(Duration::from_secs(5)).await;
        println!("Wi-Fi fraco: {ouvidos} de 250 pacotes em 5 s");
        ensure!(ouvidos >= 200, "Wi-Fi fraco: só {ouvidos} de 250 pacotes");
        rede(&convidado, LinkCondition::wifi()).await?;

        let placa = convidado.iface("eth0").context("sem placa")?;
        placa.link_down().await?;
        tokio::time::sleep(Duration::from_secs(2)).await;
        placa.link_up().await?;
        let demora = placar.voltar_a_ouvir(Duration::from_secs(60)).await?;
        println!("queda de 2 s: voltou a ouvir em {demora:?}");

        placa.link_down().await?;
        tokio::time::sleep(Duration::from_secs(20)).await;
        placa.link_up().await?;
        let demora = placar.voltar_a_ouvir(Duration::from_secs(60)).await?;
        let entradas = placar.entradas.load(Ordering::Relaxed);
        println!("queda de 20 s: voltou a ouvir em {demora:?} ({entradas} entradas)");
        ensure!(entradas >= 2, "a queda longa devia ter pedido uma volta");

        // Saiu do Wi-Fi para o 4G: outro endereço, a conexão antiga morre sem avisar.
        placa.replug(torre.id()).await?;
        let demora = placar.voltar_a_ouvir(Duration::from_secs(60)).await?;
        println!("troca de Wi-Fi para 4G: voltou a ouvir em {demora:?}");
        placar_dona.voltar_a_ouvir(Duration::from_secs(60)).await?;
        ensure!(
            placar_dona.entradas.load(Ordering::Relaxed) == 1,
            "a queda de um não pode derrubar o outro"
        );
        Ok(())
    }

    async fn rede(quem: &Device, condicao: LinkCondition) -> Result<()> {
        let placa = quem.iface("eth0").context("sem placa")?;
        placa.set_condition(condicao, LinkDirection::Both).await
    }

    /// Sobe o gateway da sala e devolve os links da dona e do convidado.
    async fn subir_gateway() -> Result<(String, String)> {
        let api = SalasApi::default();
        let com_login = rotas_api(api.clone()).layer(axum::middleware::from_fn(
            |mut req: Request<Body>, next: axum::middleware::Next| async move {
                req.extensions_mut().insert(Identidade::local());
                next.run(req).await
            },
        ));
        let app = Router::new()
            .nest("/api/v1", com_login)
            .merge(rotas_publicas(api));
        let sala = post(&app, "/api/v1/salas").await?;
        let id = sala["sala"].as_str().context("sala sem id")?;
        let convite = post(&app, &format!("/api/v1/salas/{id}/convites")).await?;
        let porta = tokio::net::TcpListener::bind(("0.0.0.0", PORTA_HTTP)).await?;
        let servico = app.into_make_service_with_connect_info::<SocketAddr>();
        tokio::spawn(async move { axum::serve(porta, servico).await });
        let link = |v: &Value| v.as_str().map(str::to_string);
        link(&sala["link_dono"])
            .zip(link(&convite["link"]))
            .context("sem links")
    }

    async fn post(app: &Router, uri: &str) -> Result<Value> {
        let req = Request::post(uri)
            .header("content-type", "application/json")
            .body(Body::from("{}"))?;
        let resp = app.clone().oneshot(req).await?;
        ensure!(resp.status().is_success(), "{uri}: {}", resp.status());
        let corpo = axum::body::to_bytes(resp.into_body(), 1 << 20).await?;
        Ok(serde_json::from_slice(&corpo)?)
    }

    /// Põe alguém na reunião, na rede de `onde`: entra pelo link e, se cair, volta com o
    /// passe, como a página da sala faz.
    fn entrar(onde: &Device, sfu: SocketAddr, link: &str, nome: &str) -> Result<Arc<Placar>> {
        let (caminho, convite) = link.split_once("#convite=").context("link sem convite")?;
        let url = format!("ws://{}:{PORTA_HTTP}{caminho}/sinal", sfu.ip());
        let mut primeira = json!({ "tipo": "entrar", "convite": convite, "nome": nome });
        let (placar, nome) = (Arc::new(Placar::default()), nome.to_string());
        let p = placar.clone();
        onde.spawn(async move |_| loop {
            let mut passe = None;
            if let Err(e) = conversar(&url, &primeira, sfu, &p, &mut passe).await {
                println!("  {nome} caiu: {e:#}");
            }
            if let Some(passe) = passe {
                primeira = json!({ "tipo": "voltar", "passe": passe });
            }
            tokio::time::sleep(Duration::from_secs(1)).await;
        })?;
        Ok(placar)
    }

    /// Uma passagem pela reunião, até a conexão cair.
    async fn conversar(
        url: &str,
        primeira: &Value,
        sfu: SocketAddr,
        placar: &Placar,
        passe: &mut Option<String>,
    ) -> Result<()> {
        let abrir = tokio_tungstenite::connect_async(url);
        let (mut ws, _) = tokio::time::timeout(Duration::from_secs(3), abrir).await??;
        ws.send(Message::Text(primeira.to_string())).await?;

        let udp = UdpSocket::bind("0.0.0.0:0").await?;
        udp.connect(sfu).await?;
        let meu = udp.local_addr()?;
        let mut rtc = Rtc::builder()
            .set_crypto_provider(Arc::new(str0m::crypto::from_feature_flags()))
            .build(Instant::now());
        rtc.add_local_candidate(Candidate::host(meu, "udp")?);
        let mut mudanca = rtc.sdp_api();
        let mid = mudanca.add_media(MediaKind::Audio, Direction::SendRecv, None, None, None);
        let (oferta, pendente) = mudanca.apply().context("sem oferta")?;
        let (oferta, mut pendente) = (oferta.to_sdp_string(), Some(pendente));

        let inicio = Instant::now();
        let mut relogio = tokio::time::interval(PACOTE);
        let mut buf = vec![0u8; 2000];
        let mut conectado = false;
        loop {
            let prazo = loop {
                match rtc.poll_output()? {
                    Output::Timeout(t) => break t,
                    // Rede fora do ar: o pacote se perde, como na vida real.
                    Output::Transmit(t) => drop(udp.send(&t.contents).await),
                    Output::Event(Event::Connected) => {
                        conectado = true;
                        placar.entradas.fetch_add(1, Ordering::Relaxed);
                    }
                    Output::Event(Event::MediaData(_)) => {
                        placar.ouvidos.fetch_add(1, Ordering::Relaxed);
                    }
                    Output::Event(Event::IceConnectionStateChange(
                        IceConnectionState::Disconnected,
                    )) => bail!("mídia caiu"),
                    Output::Event(_) => {}
                }
            };
            tokio::select! {
                m = ws.next() => {
                    let Message::Text(t) = m.context("a sala fechou")?? else { continue };
                    let v: Value = serde_json::from_str(&t)?;
                    let sdp = v["sdp"].as_str().unwrap_or_default();
                    let resposta = match v["tipo"].as_str().unwrap_or_default() {
                        "na_espera" => json!({ "tipo": "aprovar", "id": v["id"] }),
                        "aprovado" => json!({ "tipo": "sfu_oferta", "sdp": oferta }),
                        "passe" => {
                            *passe = v["passe"].as_str().map(str::to_string);
                            continue;
                        }
                        "sfu_resposta" => {
                            let p = pendente.take().context("resposta sem oferta")?;
                            rtc.sdp_api().accept_answer(p, SdpAnswer::from_sdp_string(sdp)?)?;
                            continue;
                        }
                        "sfu_oferta" => {
                            let r = rtc.sdp_api().accept_offer(SdpOffer::from_sdp_string(sdp)?)?;
                            json!({ "tipo": "sfu_resposta", "sdp": r.to_sdp_string() })
                        }
                        "erro" => bail!("a sala recusou: {}", v["mensagem"]),
                        _ => continue,
                    };
                    ws.send(Message::Text(resposta.to_string())).await?;
                }
                n = udp.recv(&mut buf) => if let Ok(n) = n {
                    let pacote = Receive {
                        proto: Protocol::Udp,
                        source: sfu,
                        destination: meu,
                        contents: buf[..n].try_into()?,
                    };
                    rtc.handle_input(Input::Receive(Instant::now(), pacote))?;
                },
                _ = relogio.tick() => if conectado {
                    falar(&mut rtc, mid, inicio)?;
                },
                _ = tokio::time::sleep_until(prazo.into()) => {}
            }
            rtc.handle_input(Input::Timeout(Instant::now()))?;
        }
    }

    /// Manda 20 ms de áudio (o SFU não decodifica: o conteúdo não importa).
    fn falar(rtc: &mut Rtc, mid: Mid, inicio: Instant) -> Result<()> {
        let agora = Instant::now();
        let Some(w) = rtc.writer(mid) else {
            return Ok(());
        };
        let Some(pt) = w.payload_params().next().map(|p| p.pt()) else {
            return Ok(());
        };
        let tempo = MediaTime::from(agora - inicio);
        w.write(pt, agora, tempo, vec![1u8; 80])?;
        Ok(())
    }
}
