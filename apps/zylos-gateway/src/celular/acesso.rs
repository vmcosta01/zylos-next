//! Regras de quem pode falar com a porta do celular (29.B2 e 29.B4).
//!
//! A porta do celular serve o mesmo roteador da porta principal, mas com a camada
//! [`so_celular`] por fora de tudo no lugar do `local_guard`: pedido com `Origin` dá 403;
//! rota fora da [lista do celular](rota_do_celular) dá 403; o resto exige um token de
//! aparelho ativo (`Bearer zyl_cel_…`, ou `?access_token=` nas rotas de stream). Um
//! aparelho pendente só consulta `GET /api/v1/celular/eu`.
//!
//! O pareamento é a única rota sem token: o código é o segredo. Por isso ele só aceita origem
//! de rede privada (SEGURANCA E6) e no máximo [`PEDIDOS_POR_MINUTO`] pedidos por minuto por
//! endereço de origem (SEGURANCA S2), além do fechamento depois de 10 erros que fica no
//! [`crate::relay_api::RelayStore`].

use std::collections::{HashMap, VecDeque};
use std::hash::Hash;
use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::Duration;

use axum::{
    extract::{ConnectInfo, Request, State},
    http::{header, Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
    Json,
};

use futures_util::StreamExt;

use crate::identidade::Identidade;
use crate::relay_api::{agora, Autenticacao, RelayState, RelayStore};

/// Única rota da porta do celular que não pede token (o código é o segredo).
pub const ROTA_PAREAR: &str = "/api/v1/celular/parear";
/// Rota que o aparelho usa para saber o próprio estado (e, com `DELETE`, desparear).
pub const ROTA_EU: &str = "/api/v1/celular/eu";

/// De quanto em quanto tempo um stream aberto pela porta do celular confere de novo o token
/// (38.2): aparelho revogado ou vencido perde a conexão viva em até este intervalo.
pub const RECONFERIR_A_CADA: Duration = Duration::from_secs(5);

/// Marca posta por [`so_celular`] em todo pedido que passou por ela. Só a porta do celular
/// a põe; as camadas de dentro (`exigir_auth`, token de processo) confiam nela.
#[derive(Debug, Clone, Copy)]
pub struct PelaPortaDoCelular;

/// Aparelho que consumiu o código e espera a confirmação no PC.
#[derive(Debug, Clone)]
pub struct AparelhoPendente {
    pub id: String,
    pub conferencia: String,
}

/// O que o papel do aparelho deixa fazer pela porta do celular (38.3). Ler é sempre
/// permitido; mudar algo pede o papel certo, mesmo onde a rota só confere o dono.
pub fn papel_permite(metodo: &Method, caminho: &str, quem: &Identidade) -> bool {
    if metodo == Method::GET {
        return true;
    }
    let partes: Vec<&str> = caminho
        .strip_prefix("/api/v1/")
        .unwrap_or_default()
        .split('/')
        .collect();
    match partes.as_slice() {
        // Desparear a si mesmo, parear, travar e registrar a chave do túnel valem para qualquer papel.
        ["celular", "eu"]
        | ["celular", "parear"]
        | ["celular", "eu", "travar"]
        | ["celular", "eu", "fora"]
        // A tela do PC tem permissão própria por aparelho, conferida na rota (95.1).
        | ["celular", "tela", ..] => true,
        ["execucoes", _, "decidir"] | ["aprovacoes", _, "decidir"] => quem.pode_aprovar(),
        _ => quem.pode_executar(),
    }
}

/// Um trecho de caminho que é um id (não vazio, sem `/`).
fn id(s: &str) -> bool {
    !s.is_empty() && !s.contains('/')
}

/// A lista de rotas do celular (ARQUITETURA §2.1). O resto dá 403 na porta do celular: de
/// propósito ficam de fora provedores, chaves, cofre, regras de aprovação, MCP, federação,
/// controle do computador, pareamento de outros aparelhos e tudo de administração.
pub fn rota_do_celular(metodo: &Method, caminho: &str) -> bool {
    let Some(r) = caminho.strip_prefix("/api/v1/") else {
        return false;
    };
    let get = metodo == Method::GET;
    let post = metodo == Method::POST;
    let partes: Vec<&str> = r.split('/').collect();
    match partes.as_slice() {
        ["health"] | ["bots"] | ["eventos", "painel"] | ["events"] | ["celular", "canal"] => get,
        ["bots", n, "perguntar" | "executar"] => post && id(n),
        ["threads"] => get || post,
        // Lista fechada: rota nova debaixo de `/threads` (como `importar`/`exportar`) não
        // entra no celular sem passar por aqui.
        ["threads", t] => (get || post) && id(t) && *t != "importar",
        ["threads", t, "messages"] => (get || post) && id(t),
        ["execucoes"] => get,
        ["execucoes", e] => get && id(e) && *e != "previsao",
        ["execucoes", e, "eventos"] => get && id(e),
        ["execucoes", e, "cancelar" | "decidir" | "responder"] => post && id(e),
        ["aprovacoes"] => get,
        ["aprovacoes", a] => get && id(a) && *a != "regras" && *a != "grupos" && *a != "tratadas",
        ["aprovacoes", a, "decidir"] => post && id(a) && *a != "grupos",
        // Só anotar: ler e mudar o caderno continua no PC.
        ["cerebro", "anotar"] => post,
        ["celular", "eu"] => get || metodo == Method::DELETE,
        // Só o envio retomável: ler, listar ou apagar arquivos do PC fica de fora.
        ["files", "tus"] => post,
        ["files", "tus", e] => {
            id(e) && [Method::PATCH, Method::HEAD, Method::DELETE].contains(metodo)
        }
        ["celular", "eu", "fora"] => post,
        ["celular", "eu", "travar"] => post,
        ["celular", "parear"] => post,
        ["celular", "tela"] | ["celular", "tela", "quadros"] => get,
        ["celular", "tela", "copiado"] => get || post,
        ["celular", "arquivos"] | ["celular", "arquivos", "baixar"] => get,
        ["celular", "tela", "abrir" | "acoes" | "fechar"] => post,
        _ => false,
    }
}

/// Rotas de stream que aceitam o token na query (`EventSource`/WebSocket não mandam cabeçalho).
fn aceita_token_na_query(caminho: &str) -> bool {
    caminho == "/api/v1/events"
        || caminho == "/api/v1/eventos/painel"
        || caminho == "/api/v1/celular/canal"
        || caminho
            .strip_prefix("/api/v1/execucoes/")
            .and_then(|r| r.strip_suffix("/eventos"))
            .is_some_and(id)
}

fn token_do_aparelho(req: &Request) -> Option<String> {
    if let Some(h) = req.headers().get(header::AUTHORIZATION) {
        let (esquema, t) = h.to_str().ok()?.split_once(' ')?;
        return esquema
            .eq_ignore_ascii_case("bearer")
            .then(|| t.trim().to_string());
    }
    if aceita_token_na_query(req.uri().path()) {
        for par in req.uri().query()?.split('&') {
            if let Some(v) = par.strip_prefix("access_token=") {
                return Some(v.to_string());
            }
        }
    }
    None
}

fn recusar(status: StatusCode, erro: &str, msg: &str) -> Response {
    (
        status,
        Json(serde_json::json!({ "erro": erro, "error": msg })),
    )
        .into_response()
}

/// Camada mais externa da porta do celular. Ver o comentário do módulo.
///
/// O 401 traz `erro: "aparelho"` para o proxy do app distinguir do 401 da sessão local
/// (APP_FLOW §5: só o 401 do PC desconecta o aparelho).
pub async fn so_celular(State(st): State<RelayState>, mut req: Request, next: Next) -> Response {
    if req.headers().contains_key(header::ORIGIN) {
        return recusar(
            StatusCode::FORBIDDEN,
            "origem",
            "a porta do celular não atende navegador",
        );
    }
    let caminho = req.uri().path().to_string();
    if !rota_do_celular(req.method(), &caminho) {
        return recusar(
            StatusCode::FORBIDDEN,
            "rota",
            "rota fora do que o celular pode usar",
        );
    }
    req.extensions_mut().insert(PelaPortaDoCelular);
    if caminho == ROTA_PAREAR {
        if req.extensions().get::<super::fora::PeloTunel>().is_some() {
            return recusar(StatusCode::FORBIDDEN, "rede", "pareie na mesma rede do PC");
        }
        return next.run(req).await;
    }
    let Some(token) = token_do_aparelho(&req) else {
        return recusar(
            StatusCode::UNAUTHORIZED,
            "aparelho",
            "token do aparelho ausente",
        );
    };
    let aut = conferir(st.store.clone(), token.clone()).await;
    match aut {
        Autenticacao::Ativo(a) => {
            if !st
                .limite_aparelho
                .permitir(a.id.clone(), PEDIDOS_DO_APARELHO, agora())
            {
                return recusar(
                    StatusCode::TOO_MANY_REQUESTS,
                    "limite",
                    "pedidos demais em um minuto; espere um pouco",
                );
            }
            let tunel = req.extensions().get::<super::fora::PeloTunel>().cloned();
            if let Some(t) = &tunel {
                // 403, e não 401: o app entende 401 como aparelho revogado e apaga o pareamento.
                if t.aparelho != a.id {
                    tracing::warn!(target: "auditoria", aparelho = %a.id, tunel = %t.aparelho, "celular: token de outro aparelho no túnel");
                    return recusar(
                        StatusCode::FORBIDDEN,
                        "aparelho",
                        "token só vale no túnel do próprio aparelho",
                    );
                }
            }
            // Pelo túnel a porta não está exposta: não marca origem pública nem avisa.
            if tunel.is_none() {
                let ip = req
                    .extensions()
                    .get::<ConnectInfo<SocketAddr>>()
                    .map(|c| c.0.ip());
                if let Some(ip) = ip.filter(|ip| !origem_privada(*ip)) {
                    let mut de_fora = st.origem_publica.lock().unwrap_or_else(|p| p.into_inner());
                    if de_fora.insert(a.id.clone()) {
                        tracing::warn!(target: "auditoria", aparelho = %a.id, %ip, "celular: conexão de endereço da internet");
                    }
                }
            }
            // O token do aparelho não segue adiante: as camadas de dentro usam a extensão.
            req.headers_mut().remove(header::AUTHORIZATION);
            if !papel_permite(req.method(), &caminho, &a.identidade) {
                tracing::info!(target: "auditoria", aparelho = %a.id, %caminho, "celular: papel do aparelho não permite");
                return recusar(
                    StatusCode::FORBIDDEN,
                    "papel",
                    "o papel deste aparelho não permite; mude no PC",
                );
            }
            // Antes de passar adiante: recusar depois deixaria a decisão gravada.
            if a.travado && eh_decidir(req.method(), &caminho) {
                return recusar(
                    StatusCode::FORBIDDEN,
                    "travado",
                    "aprovações por este celular travadas por PINs errados; destrave no PC",
                );
            }
            let metodo = req.method().clone();
            req.extensions_mut().insert(a);
            let resp = next.run(req).await;
            let resp = so_campos_da_visao(&metodo, &caminho, resp).await;
            cortar_stream_ao_revogar(resp, st.store.clone(), token)
        }
        Autenticacao::Pendente { id, conferencia }
            if caminho == ROTA_EU && req.method() == Method::GET =>
        {
            if req.extensions().get::<super::fora::PeloTunel>().is_some() {
                return recusar(
                    StatusCode::FORBIDDEN,
                    "aparelho",
                    "pendente não entra pelo túnel",
                );
            }
            req.extensions_mut()
                .insert(AparelhoPendente { id, conferencia });
            next.run(req).await
        }
        Autenticacao::Pendente { .. } => recusar(
            StatusCode::UNAUTHORIZED,
            "pendente",
            "confirme o pareamento no PC antes",
        ),
        Autenticacao::Invalido => recusar(
            StatusCode::UNAUTHORIZED,
            "aparelho",
            "token do aparelho inválido, revogado ou vencido",
        ),
    }
}

/// Rota `decidir` (execução ou aprovação): a única que o travado não pode usar.
fn eh_decidir(metodo: &Method, caminho: &str) -> bool {
    metodo == Method::POST
        && caminho.ends_with("/decidir")
        && (caminho.contains("/execucoes/") || caminho.contains("/aprovacoes/"))
}

/// Confere o token no banco fora do executor (o SQLite bloqueia).
async fn conferir(store: std::sync::Arc<RelayStore>, token: String) -> Autenticacao {
    conferir_firme(store, token)
        .await
        .unwrap_or(Autenticacao::Invalido)
}

/// Como [`conferir`], mas `None` quando o banco falhou (não dá para saber o estado).
async fn conferir_firme(store: std::sync::Arc<RelayStore>, token: String) -> Option<Autenticacao> {
    let agora = crate::relay_api::agora();
    tokio::task::spawn_blocking(move || store.authenticate(&token, agora))
        .await
        .ok()
        .and_then(Result::ok)
}

/// Maior corpo JSON que passa pela visão remota (38.4).
const MAX_CORPO_VISAO: usize = 16 * 1024 * 1024;

/// Resposta JSON de sucesso sai só com os campos da visão remota (38.4). Stream, texto e
/// erro (status fora de 2xx) passam como vieram.
async fn so_campos_da_visao(metodo: &Method, caminho: &str, resp: Response) -> Response {
    let json = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|ct| ct.to_ascii_lowercase().starts_with("application/json"));
    if !json || !resp.status().is_success() {
        return resp;
    }
    let (mut partes, corpo) = resp.into_parts();
    let Ok(bytes) = axum::body::to_bytes(corpo, MAX_CORPO_VISAO).await else {
        return recusar(
            StatusCode::BAD_GATEWAY,
            "resposta",
            "resposta grande demais para o celular",
        );
    };
    let Ok(valor) = serde_json::from_slice::<serde_json::Value>(&bytes) else {
        return recusar(StatusCode::BAD_GATEWAY, "resposta", "resposta inválida");
    };
    let visto = super::visao::visao_remota(metodo, caminho, valor);
    let novo = serde_json::to_vec(&visto).unwrap_or_else(|_| b"{}".to_vec());
    partes.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(partes, axum::body::Body::from(novo))
}

/// Resposta de stream (eventos ou a tela do PC) passa a reconferir o token a cada
/// [`RECONFERIR_A_CADA`]; se o aparelho não estiver mais ativo, o stream termina. O resto
/// volta como veio.
fn cortar_stream_ao_revogar(
    resp: Response,
    store: std::sync::Arc<RelayStore>,
    token: String,
) -> Response {
    let tipo = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_ascii_lowercase();
    let da_tela = tipo == super::tela::TIPO_DO_STREAM;
    if !da_tela && !tipo.starts_with("text/event-stream") {
        return resp;
    }
    let (partes, corpo) = resp.into_parts();
    let mut dados = corpo.into_data_stream();
    let vigiado = async_stream::stream! {
        let mut relogio = tokio::time::interval(RECONFERIR_A_CADA);
        // O primeiro tique é imediato: o token acabou de ser conferido.
        relogio.tick().await;
        loop {
            tokio::select! {
                _ = relogio.tick() => {
                    // Banco com falha momentânea (`None`) não derruba o stream; tenta no
                    // próximo tique.
                    let estado = conferir_firme(store.clone(), token.clone()).await;
                    if estado.is_some_and(|a| !matches!(a, Autenticacao::Ativo(_))) {
                        tracing::info!(target: "auditoria", "celular: stream encerrado, aparelho não está mais ativo");
                        // Avisa o app antes de fechar, para ele não reconectar em silêncio. O
                        // stream da tela é binário: fechar já basta.
                        if !da_tela {
                            yield Ok(axum::body::Bytes::from_static(
                                b"event: revogado\ndata: {}\n\n",
                            ));
                        }
                        break;
                    }
                }
                pedaco = dados.next() => match pedaco {
                    Some(p) => yield p,
                    None => break,
                },
            }
        }
    };
    Response::from_parts(partes, axum::body::Body::from_stream(vigiado))
}

/// Pedidos de pareamento aceitos por endereço de origem numa janela de 60 s (acerto ou erro).
pub const PEDIDOS_POR_MINUTO: usize = 5;

/// Origem que pode pedir pareamento: RFC 1918, 100.64/10 (Tailscale/CGNAT), link-local,
/// ULA `fc00::/7` e loopback (o próprio PC, `adb reverse` no emulador). IPv4 mapeado em IPv6
/// conta como o IPv4.
pub fn origem_privada(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || (o[0] == 100 && (o[1] & 0b1100_0000) == 64)
        }
        IpAddr::V6(v6) => {
            let s = v6.segments();
            v6.is_loopback() || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80
        }
    }
}

/// Teto por aparelho pareado: folgado para as telas que se atualizam sozinhas, curto para um
/// celular com defeito não ocupar o PC.
pub const PEDIDOS_DO_APARELHO: usize = 1200;

/// Janela deslizante de um minuto por quem pede (endereço ou aparelho), em memória.
#[derive(Debug)]
pub struct LimitePorMinuto<K> {
    pedidos: Mutex<HashMap<K, VecDeque<u64>>>,
}

impl<K> Default for LimitePorMinuto<K> {
    fn default() -> Self {
        Self {
            pedidos: Mutex::default(),
        }
    }
}

impl<K: Eq + Hash> LimitePorMinuto<K> {
    /// Registra um pedido em `agora` (segundos). `false` se passou de `teto`; o pedido
    /// recusado não conta, para quem espera um minuto voltar a passar.
    pub fn permitir(&self, quem: K, teto: usize, agora: u64) -> bool {
        let mut mapa = self.pedidos.lock().unwrap_or_else(|p| p.into_inner());
        // Limpa origens paradas para o mapa não crescer sem fim.
        if mapa.len() > 1024 {
            mapa.retain(|_, v| v.back().is_some_and(|t| t + 60 > agora));
        }
        let fila = mapa.entry(quem).or_default();
        while fila.front().is_some_and(|t| t + 60 <= agora) {
            fila.pop_front();
        }
        if fila.len() >= teto {
            return false;
        }
        fila.push_back(agora);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn papel_leitor_so_le_e_aprovador_so_decide() {
        let com = |p: crate::identidade::Papel| Identidade {
            tenant: "t".into(),
            dono: "t:a".into(),
            papeis: vec![p],
        };
        use crate::identidade::Papel::*;
        let mutacoes = [
            (Method::POST, "/api/v1/bots/b/perguntar"),
            (Method::POST, "/api/v1/bots/b/executar"),
            (Method::POST, "/api/v1/threads"),
            (Method::POST, "/api/v1/threads/t1"),
            (Method::POST, "/api/v1/threads/t1/messages"),
            (Method::POST, "/api/v1/execucoes/e1/cancelar"),
            (Method::POST, "/api/v1/execucoes/e1/responder"),
            (Method::POST, "/api/v1/execucoes/e1/decidir"),
            (Method::POST, "/api/v1/aprovacoes/a1/decidir"),
        ];
        // Leitor (o padrão de um aparelho novo): nenhuma mutação passa.
        for (m, c) in &mutacoes {
            assert!(!papel_permite(m, c, &com(Leitor)), "{m} {c}");
            assert!(papel_permite(m, c, &com(Operador)), "{m} {c}");
        }
        assert!(papel_permite(
            &Method::GET,
            "/api/v1/execucoes",
            &com(Leitor)
        ));
        assert!(papel_permite(
            &Method::DELETE,
            "/api/v1/celular/eu",
            &com(Leitor)
        ));
        assert!(papel_permite(
            &Method::POST,
            "/api/v1/aprovacoes/a1/decidir",
            &com(Aprovador)
        ));
        assert!(!papel_permite(
            &Method::POST,
            "/api/v1/bots/b/executar",
            &com(Aprovador)
        ));
    }

    #[test]
    fn lista_de_rotas_do_celular() {
        let g = Method::GET;
        let p = Method::POST;
        let d = Method::DELETE;
        for (m, c) in [
            (&g, "/api/v1/health"),
            (&g, "/api/v1/bots"),
            (&p, "/api/v1/bots/calc/perguntar"),
            (&p, "/api/v1/bots/calc/executar"),
            (&g, "/api/v1/threads"),
            (&p, "/api/v1/threads"),
            (&g, "/api/v1/threads/t1/messages"),
            (&g, "/api/v1/execucoes"),
            (&g, "/api/v1/execucoes/e1"),
            (&g, "/api/v1/execucoes/e1/eventos"),
            (&p, "/api/v1/execucoes/e1/decidir"),
            (&p, "/api/v1/execucoes/e1/responder"),
            (&p, "/api/v1/execucoes/e1/cancelar"),
            (&g, "/api/v1/aprovacoes"),
            (&g, "/api/v1/aprovacoes/a1"),
            (&p, "/api/v1/aprovacoes/a1/decidir"),
            (&g, "/api/v1/eventos/painel"),
            (&g, "/api/v1/events"),
            (&g, "/api/v1/celular/eu"),
            (&d, "/api/v1/celular/eu"),
            (&g, "/api/v1/celular/canal"),
            (&p, "/api/v1/celular/parear"),
            (&p, "/api/v1/files/tus"),
            (&Method::PATCH, "/api/v1/files/tus/e1"),
            (&Method::HEAD, "/api/v1/files/tus/e1"),
            (&d, "/api/v1/files/tus/e1"),
            (&p, "/api/v1/cerebro/anotar"),
        ] {
            assert!(rota_do_celular(m, c), "{m} {c} devia passar");
        }
        for (m, c) in [
            (&p, "/api/v1/health"),
            (&d, "/api/v1/threads/t1"),
            (&p, "/api/v1/threads/importar"),
            (&g, "/api/v1/threads/t1/exportar"),
            (&g, "/api/v1/threads/t1/mensagens"),
            (&Method::PATCH, "/api/v1/threads/t1"),
            (&p, "/api/v1/execucoes/e1/bifurcar"),
            (&g, "/api/v1/execucoes/e1/rastro"),
            (&g, "/api/v1/aprovacoes/regras"),
            (&g, "/api/v1/aprovacoes/tratadas"),
            (&g, "/api/v1/aprovacoes/grupos"),
            (&p, "/api/v1/aprovacoes/regras/r1/revogar"),
            (&p, "/api/v1/aprovacoes/grupos/h/decidir"),
            (&p, "/api/v1/hermes/desktop/relay/pair-code"),
            (&g, "/api/v1/hermes/desktop/relay/devices"),
            (&g, "/api/v1/provedores"),
            (&g, "/api/v1/mcp"),
            (&p, "/api/v1/computer-view/sessions/s/control"),
            (&g, "/api/v1/ws"),
            (&g, "/health"),
            (&g, "/api/v1/bots/calc/perguntar"),
            (&p, "/api/v1/bots//executar"),
            (&g, "/api/v1/celular/parear"),
            (&g, "/api/v1/files"),
            (&p, "/api/v1/files"),
            (&d, "/api/v1/files"),
            (&g, "/api/v1/files/content"),
            (&Method::PATCH, "/api/v1/files/tus"),
            (&p, "/api/v1/files/tus/e1"),
            (&g, "/api/v1/cerebro/paginas"),
            (&g, "/api/v1/cerebro/caixa"),
            (&p, "/api/v1/cerebro/esquecer"),
        ] {
            assert!(!rota_do_celular(m, c), "{m} {c} devia dar 403");
        }
    }

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    #[test]
    fn pareamento_origem_publica_recusada() {
        for ok in [
            "10.1.2.3",
            "172.16.0.1",
            "172.31.255.255",
            "192.168.0.10",
            "100.64.0.1",
            "100.127.255.254",
            "169.254.1.1",
            "127.0.0.1",
            "::1",
            "fd7a:115c:a1e0::1",
            "fe80::1",
            "::ffff:192.168.0.10",
        ] {
            assert!(origem_privada(ip(ok)), "{ok} devia ser privada");
        }
        for ruim in [
            "8.8.8.8",
            "172.32.0.1",
            "100.128.0.1",
            "100.63.255.255",
            "192.169.0.1",
            "2001:db8::1",
            "2800:3f0::1",
            "::ffff:8.8.8.8",
        ] {
            assert!(!origem_privada(ip(ruim)), "{ruim} devia ser pública");
        }
    }

    #[test]
    fn pareamento_limite_por_ip() {
        let l = LimitePorMinuto::default();
        let permitir = |ip, agora| l.permitir(ip, PEDIDOS_POR_MINUTO, agora);
        let a = ip("192.168.0.5");
        for i in 0..PEDIDOS_POR_MINUTO as u64 {
            assert!(permitir(a, 100 + i));
        }
        assert!(!permitir(a, 110), "o sexto no mesmo minuto passa do limite");
        assert!(
            permitir(ip("192.168.0.6"), 110),
            "outra origem tem a própria conta"
        );
        assert!(permitir(a, 160), "o primeiro pedido saiu da janela");
        assert!(!permitir(a, 160));
    }

    /// Roteador mínimo com um SSE sem fim (um evento por segundo) atrás de [`so_celular`],
    /// e um aparelho ativo.
    fn app_com_sse() -> (axum::Router, RelayState, String, String) {
        use crate::identidade::Identidade;
        let st = RelayState::in_memory();
        let agora = crate::relay_api::agora();
        let (codigo, _) = st.store.issue_code(agora, &Identidade::local()).unwrap();
        let par = st.store.pair(&codigo, "cel", "android", agora).unwrap();
        st.store
            .confirmar(zylos_agente::TENANT_LOCAL, &par.device.id, agora)
            .unwrap();
        let app = axum::Router::new()
            .route(
                "/api/v1/events",
                axum::routing::get(|| async {
                    let eventos = async_stream::stream! {
                        let mut i = tokio::time::interval(Duration::from_secs(1));
                        loop {
                            i.tick().await;
                            yield Ok::<_, std::convert::Infallible>(
                                axum::body::Bytes::from_static(b"data: ping\n\n"),
                            );
                        }
                    };
                    Response::builder()
                        .header(header::CONTENT_TYPE, "text/event-stream")
                        .body(axum::body::Body::from_stream(eventos))
                        .unwrap()
                }),
            )
            .layer(axum::middleware::from_fn_with_state(st.clone(), so_celular));
        (app, st, par.token, par.device.id)
    }

    async fn abrir_sse(app: axum::Router, token: &str) -> axum::body::BodyDataStream {
        use tower::ServiceExt;
        let req = axum::http::Request::builder()
            .uri("/api/v1/events")
            .header(header::AUTHORIZATION, format!("Bearer {token}"))
            .body(axum::body::Body::empty())
            .unwrap();
        let resp = app.oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        resp.into_body().into_data_stream()
    }

    #[tokio::test(start_paused = true)]
    async fn stream_cai_em_ate_10s_depois_de_revogar() {
        let (app, st, token, id) = app_com_sse();
        let mut dados = abrir_sse(app, &token).await;
        assert!(dados.next().await.is_some());
        st.store.revoke(zylos_agente::TENANT_LOCAL, &id).unwrap();
        let inicio = tokio::time::Instant::now();
        // O relógio pausado anda sozinho quando tudo espera: lê até o fim.
        let mut tudo = Vec::new();
        while let Some(p) = dados.next().await {
            assert!(
                inicio.elapsed() <= Duration::from_secs(10),
                "stream ainda vivo"
            );
            tudo.extend_from_slice(&p.unwrap());
        }
        assert!(inicio.elapsed() <= Duration::from_secs(10));
        // O app recebe o aviso antes de a conexão fechar.
        assert!(String::from_utf8_lossy(&tudo).contains("event: revogado"));
    }

    #[tokio::test(start_paused = true)]
    async fn stream_segue_sem_revogar() {
        let (app, _st, token, _id) = app_com_sse();
        let mut dados = abrir_sse(app, &token).await;
        let inicio = tokio::time::Instant::now();
        while inicio.elapsed() < Duration::from_secs(12) {
            assert!(dados.next().await.is_some(), "stream caiu sem revogar");
        }
    }
}
