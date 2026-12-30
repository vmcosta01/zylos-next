//! Cliente HTTP da CLI: todo pedido ao gateway leva o token, quando há um.
//!
//! O token vem de `--token` ou de `ZYLOS_TOKEN` (o `access_token` de `POST /api/v1/auth/login`).
//! Sem token, a CLI fala com o gateway no modo local (sem `ZYLOS_AUTH_SECRET`).

use std::sync::OnceLock;
use std::time::Duration;

use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue, AUTHORIZATION};
use reqwest::Method;

static TOKEN: OnceLock<Option<String>> = OnceLock::new();

/// Guarda o token para todos os clientes criados depois. Só a primeira chamada vale.
pub fn definir_token(token: Option<String>) {
    let t = token
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty());
    let _ = TOKEN.set(t);
}

fn cabecalhos() -> Result<HeaderMap> {
    let mut h = HeaderMap::new();
    if let Some(Some(t)) = TOKEN.get() {
        let mut v = HeaderValue::from_str(&format!("Bearer {t}"))
            .map_err(|_| anyhow::anyhow!("o token tem caracteres inválidos"))?;
        v.set_sensitive(true);
        h.insert(AUTHORIZATION, v);
    }
    Ok(h)
}

/// Cliente com o tempo-limite pedido e o token (se houver).
pub fn cliente(tempo: Duration) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .timeout(tempo)
        .default_headers(cabecalhos()?)
        .build()?)
}

/// Manda o pedido ao gateway; se a rede falhar, o erro já diz se é seguro repetir (F39.79).
pub trait Falar {
    async fn falar(self) -> Result<reqwest::Response>;
}

impl Falar for reqwest::RequestBuilder {
    async fn falar(self) -> Result<reqwest::Response> {
        let (cliente, pedido) = self.build_split();
        let pedido = pedido?;
        let (metodo, caminho) = (pedido.method().clone(), pedido.url().path().to_string());
        cliente.execute(pedido).await.map_err(|e| {
            let conselho = conselho(e.is_connect(), &metodo, &caminho);
            anyhow::Error::new(e).context(format!("não deu para falar com o gateway: {conselho}"))
        })
    }
}

/// O que dizer sobre repetir, sem resposta a um pedido.
fn conselho(nao_saiu: bool, metodo: &Method, caminho: &str) -> String {
    if nao_saiu {
        return "o pedido não chegou a sair; pode repetir o comando".into();
    }
    let partes: Vec<&str> = caminho.split('/').filter(|p| !p.is_empty()).collect();
    match partes.as_slice() {
        _ if metodo == Method::GET => "o pedido só consultava; pode repetir o comando".into(),
        // Cancelar o cancelado e pôr o mesmo modo de novo não mudam nada.
        [.., "cancelar" | "modo"] => {
            "o pedido pode ter chegado, mas pode repetir: a segunda vez não muda nada".into()
        }
        // A execução pode já ter seguido e estar pedindo OUTRA aprovação ou resposta.
        [.., "execucoes", id, "decidir" | "responder"] => format!(
            "o pedido pode ter chegado; antes de repetir, veja o que a execução espera agora com \
             `zylos-cli task status {id}`"
        ),
        [.., "executar"] => "o pedido pode ter chegado e o bot já estar trabalhando; antes de \
                             repetir, confira com `zylos-cli execucao listar`"
            .into(),
        _ => "o pedido pode ter chegado; confira se já valeu antes de repetir o comando".into(),
    }
}

/// A rede caiu enquanto a CLI acompanhava uma execução que já existe: repetir o comando criaria
/// outra.
pub async fn acompanhar(
    cliente: &reqwest::Client,
    url: String,
    id: &str,
) -> Result<reqwest::Response> {
    cliente.get(url).send().await.with_context(|| {
        format!(
            "não deu para falar com o gateway: a execução {id} já foi criada; não repita o \
             comando, acompanhe com `zylos-cli task status {id}`"
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_resposta_diz_se_e_seguro_repetir() {
        let c = |nao_saiu, m, caminho| conselho(nao_saiu, &m, caminho);
        assert!(c(true, Method::POST, "/api/v1/bots/b/executar").contains("pode repetir"));
        assert!(c(false, Method::GET, "/api/v1/threads").contains("pode repetir"));
        assert!(c(false, Method::POST, "/api/v1/execucoes/x/cancelar").contains("pode repetir"));
        let executar = c(false, Method::POST, "/api/v1/bots/b/executar");
        assert!(executar.contains("antes de repetir") && executar.contains("execucao listar"));
        // Repetir às cegas aprovaria outra ação, que a pessoa não viu.
        let decidir = c(false, Method::POST, "/api/v1/execucoes/x1/decidir");
        assert!(decidir.contains("antes de repetir") && decidir.contains("task status x1"));
        assert!(c(false, Method::DELETE, "/api/v1/canais/vinculos/a/b").contains("confira"));
    }

    /// Rede de verdade: porta fechada e conexão cortada depois do envio.
    #[tokio::test]
    async fn rede_caida_antes_e_depois_de_o_pedido_sair() {
        use tokio::io::AsyncReadExt;
        let escuta = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!(
            "http://{}/api/v1/bots/b/executar",
            escuta.local_addr().unwrap()
        );
        let corta = tokio::spawn(async move {
            let (mut s, _) = escuta.accept().await.unwrap();
            let _ = s.read(&mut [0u8; 4096]).await;
        });
        // Um cliente por pedido: nenhum reaproveita a conexão que caiu.
        let cliente = || reqwest::Client::builder().no_proxy().build().unwrap();
        let e = cliente().post(&url).body("oi").falar().await.unwrap_err();
        assert!(e.to_string().contains("antes de repetir"), "{e:#}");
        corta.await.unwrap();
        let e = cliente().post(&url).body("oi").falar().await.unwrap_err();
        assert!(e.to_string().contains("não chegou a sair"), "{e:#}");
    }

    #[test]
    fn token_vira_cabecalho_sensivel() {
        definir_token(Some("  abc.def  ".into()));
        let h = cabecalhos().unwrap();
        let v = h.get(AUTHORIZATION).unwrap();
        assert_eq!(v.to_str().unwrap(), "Bearer abc.def");
        assert!(v.is_sensitive());
    }
}
