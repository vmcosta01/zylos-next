//! Envio de arquivo que continua de onde parou (34.17), pelo TUS 1.0.0 do gateway
//! (`tus_api.rs`). Vale no navegador, no app do computador e no do celular.
//!
//! O arquivo vai em pedaços. Quando a rede cai, a tela espera, pergunta ao gateway quanto
//! chegou e segue dali. O envio aberto fica anotado no aparelho: se o app fechar no meio,
//! escolher o mesmo arquivo de novo continua o envio.

use serde::{Deserialize, Serialize};

const MAX_GUARDADOS: usize = 20;

/// Um envio aberto no gateway, reconhecido pelo arquivo escolhido.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
struct Aberto {
    /// Pasta, nome original, tamanho e data do arquivo.
    arquivo: String,
    id: String,
    /// Nome com que o gateway vai guardar.
    nome: String,
}

#[derive(Debug, PartialEq)]
enum Acao {
    Seguir,
    /// Rede ou gateway fora do ar, ou posição trocada: espera e pergunta quanto chegou.
    Perguntar,
    /// O envio venceu no gateway: abre outro.
    Recomecar,
    Falhar,
}

/// O que fazer com a resposta (`None` = não veio) de um pedido; `aberto` = o envio já tem id.
fn acao(status: Option<u16>, aberto: bool) -> Acao {
    match status {
        Some(200..=299) => Acao::Seguir,
        None | Some(408 | 429 | 500..=599) => Acao::Perguntar,
        Some(409) if aberto => Acao::Perguntar,
        Some(404) if aberto => Acao::Recomecar,
        _ => Acao::Falhar,
    }
}

/// 1, 2, 4, 8 e depois sempre 15 segundos.
fn espera_ms(tentativa: usize) -> u32 {
    [1000, 2000, 4000, 8000]
        .get(tentativa)
        .copied()
        .unwrap_or(15_000)
}

fn metadados(pasta: &str, nome: &str) -> String {
    use base64::{engine::general_purpose::STANDARD, Engine};
    format!(
        "folder {},filename {}",
        STANDARD.encode(pasta),
        STANDARD.encode(nome)
    )
}

/// O id no fim do `Location`. Só hexadecimais: ele volta para dentro de uma URL.
fn id_do_local(local: &str) -> Option<String> {
    let id = local.rsplit('/').next()?;
    (id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| id.to_string())
}

/// Tira o envio de `arquivo` da lista e, com `novo`, põe este no fim; os mais antigos saem.
fn anotar(lista: &mut Vec<Aberto>, arquivo: &str, novo: Option<Aberto>) {
    lista.retain(|a| a.arquivo != arquivo);
    lista.extend(novo);
    let sobra = lista.len().saturating_sub(MAX_GUARDADOS);
    lista.drain(..sobra);
}

#[cfg(target_arch = "wasm32")]
pub use navegador::enviar;

#[cfg(target_arch = "wasm32")]
mod navegador {
    use super::*;
    use gloo_net::http::{Method, RequestBuilder, Response};
    use gloo_timers::future::TimeoutFuture;

    const PEDACO: f64 = 1024.0 * 1024.0;
    /// Quanto espera por uma resposta. Um pedaço cabe nisto mesmo numa rede de 80 kbit/s.
    const PRAZO_MS: u32 = 120_000;
    /// Sem nada novo por este tempo, para; o envio fica anotado para continuar depois.
    const SEM_AVANCO_MS: f64 = 10.0 * 60.0 * 1000.0;
    const GUARDADO_EM: &str = "zylos_envios";

    fn deposito() -> Option<web_sys::Storage> {
        web_sys::window()?.local_storage().ok().flatten()
    }

    fn abertos() -> Vec<Aberto> {
        deposito()
            .and_then(|d| d.get_item(GUARDADO_EM).ok().flatten())
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_default()
    }

    fn guardar(arquivo: &str, novo: Option<Aberto>) {
        let mut lista = abertos();
        anotar(&mut lista, arquivo, novo);
        if let (Some(d), Ok(t)) = (deposito(), serde_json::to_string(&lista)) {
            let _ = d.set_item(GUARDADO_EM, &t);
        }
    }

    /// Manda o pedido; `None` se a resposta não veio no prazo.
    async fn pedir(
        metodo: Method,
        url: &str,
        cabecalhos: &[(&str, &str)],
        pedaco: Option<web_sys::Blob>,
    ) -> Result<Option<Response>, String> {
        let mut pedido = crate::auth::authed(RequestBuilder::new(url).method(metodo))
            .header("Tus-Resumable", "1.0.0")
            .abort_signal(Some(&web_sys::AbortSignal::timeout_with_u32(PRAZO_MS)));
        for (nome, valor) in cabecalhos {
            pedido = pedido.header(nome, valor);
        }
        let pronto = match pedaco {
            Some(p) => pedido.body(p),
            None => pedido.build(),
        }
        .map_err(|e| crate::tf!("não deu para enviar: {e}", "could not send: {e}"))?;
        Ok(pronto.send().await.ok())
    }

    fn chegou(r: &Response) -> Option<f64> {
        r.headers().get("Upload-Offset")?.parse().ok()
    }

    fn motivo(status: u16) -> String {
        match status {
            413 => crate::contrato::passa_do_limite_do_anexo(),
            401 | 403 => crate::t!(
                "sem permissão: entre de novo no cockpit",
                "no permission: sign in to the cockpit again"
            )
            .into(),
            s => crate::tf!(
                "o gateway recusou (erro {s})",
                "the gateway refused (error {s})"
            ),
        }
    }

    /// Envia `f` para `pasta` com o nome `nome` e devolve o nome guardado, que é o de antes
    /// quando continua um envio aberto. `andamento` recebe de 0 a 1.
    pub async fn enviar(
        f: &web_sys::File,
        pasta: &str,
        nome: String,
        andamento: impl Fn(f64),
    ) -> Result<String, String> {
        let raiz = crate::gateway_http::api_url("/api/v1/files/tus")?;
        let tamanho = f.size();
        let arquivo = format!("{pasta}/{}/{tamanho}/{}", f.name(), f.last_modified());
        let mut envio = abertos().into_iter().find(|a| a.arquivo == arquivo);
        // Até onde o gateway disse que tem; `None` = perguntar.
        let mut posicao = None;
        let mut maior = 0.0;
        let mut avancou_em = js_sys::Date::now();
        let mut tentativa = 0;
        let mut recomecou = false;
        andamento(0.0);
        loop {
            let resposta = match (&envio, posicao) {
                (None, _) => {
                    let total = tamanho.to_string();
                    let dados = metadados(pasta, &nome);
                    let c = [("Upload-Length", &*total), ("Upload-Metadata", &*dados)];
                    pedir(Method::POST, &raiz, &c, None).await?
                }
                (Some(a), None) => {
                    pedir(Method::HEAD, &format!("{raiz}/{}", a.id), &[], None).await?
                }
                (Some(a), Some(de)) => {
                    let pedaco = f
                        .slice_with_f64_and_f64(de, (de + PEDACO).min(tamanho))
                        .map_err(|_| {
                            crate::t!("não deu para ler o arquivo", "could not read the file")
                        })?;
                    let de = de.to_string();
                    let c = [
                        ("Upload-Offset", &*de),
                        ("Content-Type", "application/offset+octet-stream"),
                    ];
                    pedir(Method::PATCH, &format!("{raiz}/{}", a.id), &c, Some(pedaco)).await?
                }
            };
            let status = resposta.as_ref().map(Response::status);
            match (acao(status, envio.is_some()), resposta) {
                (Acao::Seguir, Some(r)) => {
                    if envio.is_none() {
                        let id = r.headers().get("Location").and_then(|l| id_do_local(&l));
                        let novo = Aberto {
                            arquivo: arquivo.clone(),
                            id: id.ok_or_else(|| motivo(r.status()))?,
                            nome: nome.clone(),
                        };
                        guardar(&arquivo, Some(novo.clone()));
                        envio = Some(novo);
                    }
                    let Some(p) = chegou(&r) else {
                        return Err(motivo(r.status()));
                    };
                    posicao = Some(p);
                    if p > maior {
                        maior = p;
                        avancou_em = js_sys::Date::now();
                        tentativa = 0;
                    }
                    if p >= tamanho {
                        guardar(&arquivo, None);
                        andamento(1.0);
                        return Ok(envio.map_or(nome, |a| a.nome));
                    }
                    andamento(p / tamanho);
                }
                (Acao::Recomecar, _) if !recomecou => {
                    recomecou = true;
                    guardar(&arquivo, None);
                    envio = None;
                    posicao = None;
                    maior = 0.0;
                }
                (Acao::Perguntar, _) => {
                    if js_sys::Date::now() - avancou_em > SEM_AVANCO_MS {
                        return Err(crate::t!(
                            "a rede não voltou; escolha o mesmo arquivo de novo para continuar de onde parou",
                            "the network did not come back; pick the same file again to continue where it stopped"
                        )
                        .into());
                    }
                    TimeoutFuture::new(espera_ms(tentativa)).await;
                    tentativa += 1;
                    posicao = None;
                }
                _ => {
                    guardar(&arquivo, None);
                    return Err(motivo(status.unwrap_or_default()));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn queda_pergunta_vencido_recomeca_e_recusa_para() {
        for s in [None, Some(502), Some(500), Some(409)] {
            assert_eq!(acao(s, true), Acao::Perguntar, "{s:?}");
        }
        assert_eq!(acao(Some(204), true), Acao::Seguir);
        assert_eq!(acao(Some(404), true), Acao::Recomecar);
        // Sem envio aberto, 404 é gateway antigo e 409 é nome repetido.
        for s in [404, 409, 413, 401, 403, 422] {
            assert_eq!(acao(Some(s), false), Acao::Falhar, "{s}");
        }
    }

    #[test]
    fn espera_cresce_ate_quinze_segundos() {
        let v: Vec<u32> = [0, 1, 2, 3, 4, 5, 99].map(espera_ms).to_vec();
        assert_eq!(v, [1000, 2000, 4000, 8000, 15_000, 15_000, 15_000]);
    }

    #[test]
    fn metadados_e_id_no_formato_do_gateway() {
        assert_eq!(
            metadados("anexos", "a.txt"),
            "folder YW5leG9z,filename YS50eHQ="
        );
        let id = "0123456789abcdef0123456789abcdef";
        let local = format!("/api/v1/files/tus/{id}");
        assert_eq!(id_do_local(&local).as_deref(), Some(id));
        assert_eq!(id_do_local("/api/v1/files/tus/../x"), None);
    }

    #[test]
    fn um_envio_por_arquivo_e_os_mais_antigos_saem() {
        let novo = |n: usize| Aberto {
            arquivo: format!("f{n}"),
            id: n.to_string(),
            nome: String::new(),
        };
        let mut lista = Vec::new();
        for n in 0..=MAX_GUARDADOS {
            anotar(&mut lista, &format!("f{n}"), Some(novo(n)));
        }
        assert_eq!(lista.len(), MAX_GUARDADOS);
        assert_eq!(lista[0].arquivo, "f1");
        anotar(&mut lista, "f1", None);
        assert_eq!(lista[0].arquivo, "f2");
    }
}
