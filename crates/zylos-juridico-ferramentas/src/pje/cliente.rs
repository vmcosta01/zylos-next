//! O pedido ao tribunal: uma operação só (consultarProcesso), um POST por chamada, sem
//! redirecionamento e sem segunda tentativa. Senha recusada trava antes de devolver o erro.

use std::time::Duration;

use reqwest::{redirect::Policy, Client, StatusCode, Url};
use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
use zylos_juridico::cnj::Numero;
use zylos_juridico::mni::{self, ErroMni, LIMITE_CONSULTA, LIMITE_DOCUMENTO};

use super::estado::{numero20, Estado, Vez};

/// Endereço do MNI de um tribunal, já conferido.
pub struct Endereco {
    url: Url,
    #[cfg(test)]
    simulado: bool,
}

impl Endereco {
    pub fn conferir(bruto: &str) -> anyhow::Result<Self> {
        let regra = "use o endereço https do serviço MNI do tribunal, terminado em .jus.br, sem usuário, porta nem parâmetros";
        let mut url = Url::parse(bruto.trim())
            .map_err(|_| anyhow::anyhow!("endereço do PJe inválido: {regra}"))?;
        if url.query() == Some("wsdl") {
            url.set_query(None);
        }
        let certo = url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && url.query().is_none()
            && url.fragment().is_none()
            && url.host_str().is_some_and(|h| h.ends_with(".jus.br"));
        if !certo {
            anyhow::bail!("endereço do PJe recusado: {regra}");
        }
        Ok(Self {
            url,
            #[cfg(test)]
            simulado: false,
        })
    }

    /// A senha só vai ao tribunal do próprio processo.
    fn serve_para(&self, n: &Numero) -> anyhow::Result<()> {
        #[cfg(test)]
        if self.simulado {
            return Ok(());
        }
        let sigla = n
            .sigla()
            .ok_or_else(|| anyhow::anyhow!("não reconheci o tribunal deste número"))?;
        let dominio = format!("{}.jus.br", sigla.to_ascii_lowercase());
        let host = self.url.host_str().unwrap_or_default();
        if host != dominio && !host.ends_with(&format!(".{dominio}")) {
            anyhow::bail!("o processo é do {sigla}, mas o endereço guardado é {host}");
        }
        Ok(())
    }

    #[cfg(test)]
    pub(super) fn simulado(url: &str) -> Self {
        Self {
            url: Url::parse(url).unwrap(),
            simulado: true,
        }
    }
}

/// Sem `Debug`, para a senha não ir parar num log.
pub struct Credencial {
    pub cpf: String,
    pub senha: String,
}

#[derive(Debug, thiserror::Error)]
pub enum ErroConsulta {
    #[error("consulta travada: o tribunal recusou a senha em {0} e nada foi enviado agora. A pessoa confere PJE_CPF e PJE_SENHA na aba Tokens e cofre e aperta \"Tentar de novo\"")]
    Travada(String),
    #[error("o tribunal recusou o CPF ou a senha. Não vou tentar de novo sozinho: a pessoa confere PJE_CPF e PJE_SENHA na aba Tokens e cofre e aperta \"Tentar de novo\"")]
    SenhaRecusada,
    #[error("{0}")]
    Outro(String),
}

fn outro(e: impl std::fmt::Display) -> ErroConsulta {
    ErroConsulta::Outro(e.to_string())
}

/// Consulta o processo; com `documento`, traz só esse documento. Quem chama tem a vez.
pub async fn consultar(
    _vez: &Vez,
    estado: &Estado,
    endereco: &Endereco,
    credencial: &Credencial,
    grau: u8,
    numero: &Numero,
    documento: Option<&str>,
) -> Result<mni::Processo, ErroConsulta> {
    if let Some(trava) = estado.trava().map_err(outro)? {
        return Err(ErroConsulta::Travada(trava.quando));
    }
    endereco.serve_para(numero).map_err(outro)?;
    let numero = numero20(numero);
    let limite = if documento.is_some() {
        LIMITE_DOCUMENTO
    } else {
        LIMITE_CONSULTA
    };
    let (status, tipo, corpo) = enviar(endereco, credencial, &numero, documento, limite).await?;
    let segredos = [credencial.senha.as_str(), credencial.cpf.as_str()];
    match interpretar(status, &tipo, &corpo, &segredos) {
        Err(ErroConsulta::SenhaRecusada) => {
            estado.travar(grau).map_err(|e| {
                outro(format!(
                    "o tribunal recusou a senha e não consegui gravar a trava ({e}): não consulte de novo antes de conferir a senha"
                ))
            })?;
            Err(ErroConsulta::SenhaRecusada)
        }
        Ok(p) if p.numero != numero => Err(outro("o tribunal devolveu outro processo")),
        r => r,
    }
}

async fn enviar(
    endereco: &Endereco,
    credencial: &Credencial,
    numero: &str,
    documento: Option<&str>,
    limite: usize,
) -> Result<(StatusCode, String, Vec<u8>), ErroConsulta> {
    // O recibo leva o que foi pedido, nunca a credencial.
    let pedido = format!("consultarProcesso {numero} {}", documento.unwrap_or("-"));
    recibo::registrar(
        &Destino::de_url(TipoDestino::Conector, endereco.url.as_str()),
        pedido.as_bytes(),
        Consentimento::Aprovacao {
            id: "juridico.pje".into(),
        },
    )
    .map_err(|b| outro(format!("o recibo de saída não deixou enviar: {b:?}")))?;
    let cliente = Client::builder()
        .redirect(Policy::none())
        .retry(reqwest::retry::never())
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(120))
        .build()
        .map_err(outro)?;
    let rede = |e: reqwest::Error| {
        outro(format!(
            "falha ao falar com o tribunal: {}",
            e.without_url()
        ))
    };
    let mut resposta = cliente
        .post(endereco.url.clone())
        .header("content-type", "text/xml; charset=utf-8")
        .header("soapaction", format!("\"{}\"", mni::SOAP_ACTION))
        .body(mni::envelope(&mni::Consulta {
            cpf: &credencial.cpf,
            senha: &credencial.senha,
            numero,
            documento,
        }))
        .send()
        .await
        .map_err(rede)?;
    let status = resposta.status();
    let tipo = resposta
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .unwrap_or_default()
        .to_owned();
    let mut corpo = Vec::new();
    while let Some(pedaco) = resposta.chunk().await.map_err(rede)? {
        if corpo.len() + pedaco.len() > limite {
            return Err(outro(format!(
                "a resposta do tribunal passou de {} MB e foi recusada",
                limite / (1024 * 1024)
            )));
        }
        corpo.extend_from_slice(&pedaco);
    }
    Ok((status, tipo, corpo))
}

fn interpretar(
    status: StatusCode,
    tipo: &str,
    corpo: &[u8],
    segredos: &[&str],
) -> Result<mni::Processo, ErroConsulta> {
    if status == StatusCode::UNAUTHORIZED {
        return Err(ErroConsulta::SenhaRecusada);
    }
    if status.is_redirection() {
        return Err(outro(
            "o endereço do tribunal redireciona para outro lugar e não segui: confira o endereço do serviço",
        ));
    }
    // Uma página no lugar do XML é bloqueio ou manutenção, não resposta do serviço.
    if tipo.to_ascii_lowercase().starts_with("text/html") {
        return Err(outro(format!(
            "o tribunal respondeu uma página comum (HTTP {}), não o serviço: se for bloqueio de acesso, peça a liberação ao tribunal pelo caminho oficial",
            status.as_u16()
        )));
    }
    match mni::ler_resposta(corpo, tipo, segredos) {
        Ok(p) if status.is_success() => Ok(p),
        Err(ErroMni::SenhaRecusada) => Err(ErroConsulta::SenhaRecusada),
        Err(e @ ErroMni::Recusado(_)) => Err(outro(e)),
        // 403 sem explicação pode ser a senha: na dúvida, para.
        _ if status == StatusCode::FORBIDDEN => Err(ErroConsulta::SenhaRecusada),
        Err(e) if status.is_success() => Err(outro(e)),
        _ => Err(outro(format!(
            "o tribunal respondeu HTTP {}",
            status.as_u16()
        ))),
    }
}

/// Um tribunal de mentira: responde na ordem dada e guarda os pedidos.
#[cfg(test)]
pub(super) mod simulado {
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    pub struct Simulado {
        porta: u16,
        pedidos: Arc<Mutex<Vec<String>>>,
    }

    impl Simulado {
        pub async fn novo(respostas: Vec<(u16, &'static str, Vec<u8>)>) -> Self {
            let ouvinte = TcpListener::bind("127.0.0.1:0").await.unwrap();
            let porta = ouvinte.local_addr().unwrap().port();
            let pedidos = Arc::new(Mutex::new(Vec::new()));
            let guardados = pedidos.clone();
            tokio::spawn(async move {
                let mut respostas = respostas.into_iter();
                while let Ok((mut fluxo, _)) = ouvinte.accept().await {
                    let mut bruto = Vec::new();
                    let mut buf = [0u8; 4096];
                    while !completo(&bruto) {
                        match fluxo.read(&mut buf).await {
                            Ok(0) | Err(_) => break,
                            Ok(n) => bruto.extend_from_slice(&buf[..n]),
                        }
                    }
                    let texto = String::from_utf8_lossy(&bruto).into_owned();
                    guardados.lock().unwrap().push(texto);
                    let (status, tipo, corpo) =
                        respostas
                            .next()
                            .unwrap_or((500, "text/plain", b"acabou".to_vec()));
                    let cabeca = format!(
                        "HTTP/1.1 {status} X\r\nContent-Type: {tipo}\r\nLocation: /outro\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        corpo.len()
                    );
                    let _ = fluxo.write_all(cabeca.as_bytes()).await;
                    let _ = fluxo.write_all(&corpo).await;
                }
            });
            Self { porta, pedidos }
        }

        pub fn url(&self) -> String {
            format!("http://127.0.0.1:{}/", self.porta)
        }

        pub fn pedidos(&self) -> Vec<String> {
            self.pedidos.lock().unwrap().clone()
        }
    }

    fn completo(bruto: &[u8]) -> bool {
        let texto = String::from_utf8_lossy(bruto);
        let Some((cabeca, _)) = texto.split_once("\r\n\r\n") else {
            return false;
        };
        let tamanho: usize = cabeca
            .lines()
            .filter_map(|l| l.split_once(':'))
            .find(|(n, _)| n.eq_ignore_ascii_case("content-length"))
            .and_then(|(_, v)| v.trim().parse().ok())
            .unwrap_or(0);
        bruto.len() >= cabeca.len() + 4 + tamanho
    }
}

#[cfg(test)]
mod testes {
    use super::simulado::Simulado;
    use super::*;
    use zylos_juridico::cnj::ler;

    const OK: &str = r#"<e:Envelope xmlns:e="x"><e:Body><consultarProcessoResposta><sucesso>true</sucesso><processo><dadosBasicos numero="00000017520268080001" nivelSigilo="0"/></processo></consultarProcessoResposta></e:Body></e:Envelope>"#;
    const RECUSA: &str = r#"<e:Envelope xmlns:e="x"><e:Body><e:Fault><faultstring>Senha segredo-123 inválida para 12345678901</faultstring></e:Fault></e:Body></e:Envelope>"#;

    fn numero() -> Numero {
        ler("0000001-75.2026.8.08.0001").unwrap()
    }

    fn estado() -> (tempfile::TempDir, Estado) {
        let dir = tempfile::tempdir().unwrap();
        let e = Estado::novo(dir.path(), "t1");
        (dir, e)
    }

    async fn pedir(e: &Estado, s: &Simulado) -> Result<mni::Processo, ErroConsulta> {
        let credencial = Credencial {
            cpf: "12345678901".into(),
            senha: "segredo-123".into(),
        };
        let vez = e.vez().await.unwrap();
        let endereco = Endereco::simulado(&s.url());
        consultar(&vez, e, &endereco, &credencial, 1, &numero(), None).await
    }

    fn xml(status: u16, corpo: &str) -> (u16, &'static str, Vec<u8>) {
        (status, "text/xml; charset=utf-8", corpo.as_bytes().to_vec())
    }

    #[tokio::test]
    async fn senha_recusada_nao_tenta_de_novo_ate_a_pessoa_mandar() {
        for primeira in [
            xml(500, RECUSA),
            xml(200, RECUSA),
            xml(401, ""),
            xml(403, ""),
        ] {
            let (_dir, e) = estado();
            let s = Simulado::novo(vec![primeira, xml(200, OK)]).await;
            let erro = pedir(&e, &s).await.unwrap_err();
            assert!(matches!(erro, ErroConsulta::SenhaRecusada), "{erro}");
            assert!(!format!("{erro:?} {erro}").contains("segredo-123"));
            let erro = pedir(&e, &s).await.unwrap_err();
            assert!(matches!(erro, ErroConsulta::Travada(_)), "{erro}");
            assert_eq!(s.pedidos().len(), 1);
            assert!(e.destravar().unwrap());
            pedir(&e, &s).await.unwrap();
            assert_eq!(s.pedidos().len(), 2);
        }
    }

    #[tokio::test]
    async fn duas_consultas_juntas_gastam_uma_tentativa_so() {
        let (_dir, e) = estado();
        let s = Simulado::novo(vec![xml(401, ""), xml(401, "")]).await;
        let (a, b) = tokio::join!(pedir(&e, &s), pedir(&e, &s));
        assert!(a.is_err() && b.is_err());
        assert_eq!(s.pedidos().len(), 1);
    }

    #[tokio::test]
    async fn so_sai_a_consulta_de_processo() {
        let (_dir, e) = estado();
        let s = Simulado::novo(vec![xml(200, OK)]).await;
        pedir(&e, &s).await.unwrap();
        let p = &s.pedidos()[0];
        assert!(p.contains("/consultarProcesso\""), "{p}");
        for proibida in ["Teor", "Avisos", "entregar", "Alteracao"] {
            assert!(!p.contains(proibida), "{p}");
        }
    }

    #[tokio::test]
    async fn redirecionamento_pagina_e_outro_processo_sao_recusados() {
        let outro = OK.replace("0000001752", "0000002482");
        for (resposta, trecho) in [
            (xml(307, ""), "redireciona"),
            ((403, "text/html", b"<html>".to_vec()), "caminho oficial"),
            (xml(200, &outro), "outro processo"),
            (xml(503, "fora do ar"), "HTTP 503"),
        ] {
            let (_dir, e) = estado();
            let s = Simulado::novo(vec![resposta]).await;
            let erro = pedir(&e, &s).await.unwrap_err().to_string();
            assert!(erro.contains(trecho), "{erro}");
            assert_eq!(s.pedidos().len(), 1);
            assert_eq!(e.trava().unwrap(), None);
        }
    }

    #[tokio::test]
    async fn resposta_exagerada_e_recusada() {
        let (_dir, e) = estado();
        let s = Simulado::novo(vec![(200, "text/xml", vec![b'x'; LIMITE_CONSULTA + 1])]).await;
        let erro = pedir(&e, &s).await.unwrap_err().to_string();
        assert!(erro.contains("15 MB"), "{erro}");
    }

    #[tokio::test]
    async fn trava_estragada_nao_deixa_sair() {
        let (dir, e) = estado();
        e.travar(1).unwrap();
        std::fs::write(dir.path().join("pje/t1/trava.json"), b"nao json").unwrap();
        let s = Simulado::novo(vec![xml(200, OK)]).await;
        assert!(pedir(&e, &s).await.is_err());
        assert!(s.pedidos().is_empty());
    }

    #[test]
    fn so_endereco_jus_br_com_https() {
        for ruim in [
            "http://pje.tjes.jus.br/pje/intercomunicacao",
            "https://pje.tjes.jus.br.exemplo.com/",
            "https://falsojus.br/",
            "https://pje.tjes.jus.br:8443/",
            "https://a:b@pje.tjes.jus.br/",
            "https://pje.tjes.jus.br/?x=1",
            "https://pje.tjes.jus.br/#a",
            "nada",
        ] {
            assert!(Endereco::conferir(ruim).is_err(), "{ruim}");
        }
        let certo = Endereco::conferir("https://pje.tjes.jus.br/pje/intercomunicacao?wsdl")
            .ok()
            .unwrap();
        assert_eq!(certo.url.query(), None);
        assert!(certo.serve_para(&numero()).is_ok());
        let sp = ler("0000001-74.2026.8.26.0001").unwrap();
        assert!(certo.serve_para(&sp).is_err());
    }
}
