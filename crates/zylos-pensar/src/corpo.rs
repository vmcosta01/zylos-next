//! Teto de leitura do corpo das respostas dos provedores.
//!
//! Um provedor mal-comportado (ou comprometido) pode mandar um corpo gigante;
//! sem teto, `resp.text()` estoura a memória do processo. Aqui o corpo é lido
//! pedaço a pedaço e para de crescer ao passar do teto.
//!
//! O teto padrão é 64 MiB, igual ao do SDK oficial da Anthropic. Pode ser
//! trocado pela variável `ZYLOS_PENSAR_TETO_RESPOSTA_MB` (inteiro 1..=1024);
//! valor ausente ou inválido cai no padrão.
//!
//! Respostas de erro (status não 2xx) só precisam do começo do corpo, então
//! são lidas até `TETO_ERRO` e o resto é descartado.

/// Teto padrão do corpo de resposta de sucesso (64 MiB, igual ao SDK oficial).
pub(crate) const TETO_PADRAO: usize = 64 * 1024 * 1024;

/// Teto do corpo de resposta de erro (64 KiB): o trecho de erro só usa o começo.
pub(crate) const TETO_ERRO: usize = 64 * 1024;

/// Nome da variável de ambiente que troca o teto.
const VAR_TETO: &str = "ZYLOS_PENSAR_TETO_RESPOSTA_MB";

/// Teto em uso, já em bytes.
pub(crate) fn teto_resposta() -> usize {
    interpretar_teto(std::env::var(VAR_TETO).ok().as_deref())
}

/// Interpretação pura do valor da variável de ambiente (testável sem env).
fn interpretar_teto(v: Option<&str>) -> usize {
    let Some(v) = v else {
        return TETO_PADRAO;
    };
    let Ok(mb) = v.trim().parse::<usize>() else {
        return TETO_PADRAO;
    };
    if mb == 0 || mb > 1024 {
        return TETO_PADRAO;
    }
    mb * 1024 * 1024
}

/// Por que a leitura do corpo parou.
pub(crate) enum Falha {
    Rede(reqwest::Error),
    /// O corpo de sucesso passou do teto (em MB).
    Grande(usize),
}

/// Lê o corpo até `teto` bytes. Devolve o texto (UTF-8 com substituição de bytes
/// inválidos) e se o corpo passou do teto; ao passar, a leitura para e o excesso não é
/// guardado.
pub(crate) async fn ler_ate(
    resp: &mut reqwest::Response,
    teto: usize,
) -> Result<(String, bool), reqwest::Error> {
    ler_ate_parar(resp, teto, |_| false)
        .await
        .map(|(t, passou, _)| (t, passou))
}

/// Como [`ler_ate`], mas `parar` vê cada pedaço e pode encerrar a leitura (o último valor
/// devolvido diz se encerrou).
async fn ler_ate_parar(
    resp: &mut reqwest::Response,
    teto: usize,
    mut parar: impl FnMut(&[u8]) -> bool,
) -> Result<(String, bool, bool), reqwest::Error> {
    let mut buf: Vec<u8> = Vec::new();
    let (mut passou, mut parou) = (false, false);
    while let Some(pedaco) = resp.chunk().await? {
        let cabe = teto - buf.len();
        if pedaco.len() > cabe {
            buf.extend_from_slice(&pedaco[..cabe]);
            passou = true;
            break;
        }
        buf.extend_from_slice(&pedaco);
        if parar(&pedaco) {
            parou = true;
            break;
        }
    }
    Ok((String::from_utf8_lossy(&buf).into_owned(), passou, parou))
}

/// Lê a resposta de um provedor: corpo de erro só até [`TETO_ERRO`] (o trecho do erro só
/// usa o começo; o resto é descartado), corpo de sucesso até [`teto_resposta`], e passar
/// dele é falha.
pub(crate) async fn ler_resposta(
    resp: &mut reqwest::Response,
    sucesso: bool,
) -> Result<String, Falha> {
    ler_resposta_ate(resp, sucesso, |_| false)
        .await
        .map(|(t, _)| t)
}

/// Como [`ler_resposta`], mas `parar` vê cada pedaço do corpo de sucesso e pode encerrar a
/// leitura no meio; o segundo valor diz se encerrou.
pub(crate) async fn ler_resposta_ate(
    resp: &mut reqwest::Response,
    sucesso: bool,
    parar: impl FnMut(&[u8]) -> bool,
) -> Result<(String, bool), Falha> {
    if !sucesso {
        return ler_ate(resp, TETO_ERRO)
            .await
            .map(|(t, _)| (t, false))
            .map_err(Falha::Rede);
    }
    let teto = teto_resposta();
    match ler_ate_parar(resp, teto, parar).await {
        Ok((_, true, _)) => Err(Falha::Grande(teto / 1024 / 1024)),
        Ok((t, false, parou)) => Ok((t, parou)),
        Err(e) => Err(Falha::Rede(e)),
    }
}

/// O erro de quando a resposta passou do teto.
pub(crate) fn grande_demais(mb: usize) -> crate::linguas::ErroProvedor {
    crate::linguas::ErroProvedor::RespostaEstranha {
        motivo: format!(
            "a resposta do provedor passou de {mb} MB; aumente {VAR_TETO} se for de propósito"
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    async fn servidor(corpo: Vec<u8>) -> reqwest::Response {
        let app = axum::Router::new().route("/", axum::routing::get(move || async move { corpo }));
        let ouvinte = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = ouvinte.local_addr().unwrap();
        tokio::spawn(async move { axum::serve(ouvinte, app).await.unwrap() });
        reqwest::get(format!("http://{endereco}/")).await.unwrap()
    }

    #[tokio::test]
    async fn corpo_pequeno_lido_inteiro() {
        let corpo = b"0123456789".to_vec();
        let mut resp = servidor(corpo).await;
        let (texto, passou) = ler_ate(&mut resp, 1000).await.unwrap();
        assert!(!passou);
        assert_eq!(texto, "0123456789");
    }

    #[tokio::test]
    async fn corpo_grande_para_no_teto() {
        let corpo = vec![b'x'; 5000];
        let mut resp = servidor(corpo).await;
        let (texto, passou) = ler_ate(&mut resp, 1000).await.unwrap();
        assert!(passou);
        assert_eq!(texto.len(), 1000);
    }

    #[test]
    fn teto_valido_vem_da_variavel() {
        assert_eq!(interpretar_teto(Some("1")), 1024 * 1024);
        assert_eq!(interpretar_teto(Some("256")), 256 * 1024 * 1024);
        assert_eq!(interpretar_teto(Some(" 64 ")), 64 * 1024 * 1024);
    }

    #[test]
    fn teto_invalido_vem_padrao() {
        assert_eq!(interpretar_teto(None), TETO_PADRAO);
        assert_eq!(interpretar_teto(Some("")), TETO_PADRAO);
        assert_eq!(interpretar_teto(Some("abc")), TETO_PADRAO);
        assert_eq!(interpretar_teto(Some("0")), TETO_PADRAO);
        assert_eq!(interpretar_teto(Some("-5")), TETO_PADRAO);
        assert_eq!(interpretar_teto(Some("1025")), TETO_PADRAO);
        assert_eq!(interpretar_teto(Some("99999")), TETO_PADRAO);
    }
}
