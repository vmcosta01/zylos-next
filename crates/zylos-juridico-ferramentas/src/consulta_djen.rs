//! A consulta por período à API pública do DJEN (F85.4). O período que passa do teto da API é
//! dividido ao meio até caber; um único dia acima do teto é erro, nunca resposta pela metade.

use std::collections::HashSet;
use std::time::Duration;

use anyhow::{bail, Context, Result};
use chrono::{NaiveDate, TimeDelta};
use reqwest::{Client, StatusCode};
use serde::de::DeserializeOwned;
use serde::Deserialize;
use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};

use zylos_juridico::djen;

pub struct Api {
    cliente: Client,
    base: String,
    max_paginas: u32,
    espera_429: Duration,
    /// O serviço limita as consultas por minuto.
    pausa: Duration,
}

/// O trecho tem mais publicações do que a API entrega de uma vez.
#[derive(Debug, thiserror::Error)]
#[error("{count} publicações não cabem numa consulta")]
struct NaoCoube {
    count: u64,
}

/// O serviço pediu para parar: as próximas consultas também falhariam.
#[derive(Debug, thiserror::Error)]
#[error("o DJEN limitou as consultas (HTTP 429){0}")]
pub(crate) struct Limite(String);

impl Api {
    pub fn oficial() -> Result<Self> {
        Self::nova(
            djen::URL_API,
            50,
            Duration::from_secs(60),
            Duration::from_secs(2),
        )
    }

    #[cfg(test)]
    pub(crate) fn simulada(url: &str, max_paginas: u32) -> Result<Self> {
        Self::nova(url, max_paginas, Duration::ZERO, Duration::ZERO)
    }

    fn nova(base: &str, max_paginas: u32, espera_429: Duration, pausa: Duration) -> Result<Self> {
        let cliente = Client::builder()
            .timeout(Duration::from_secs(60))
            .user_agent("zylos-djen")
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .context("não deu para montar o cliente HTTP do DJEN")?;
        Ok(Self {
            cliente,
            base: base.trim_end_matches('/').to_string(),
            max_paginas,
            espera_429,
            pausa,
        })
    }

    /// Espera entre uma consulta e outra, para não passar do limite por minuto.
    pub(crate) async fn pausar(&self) {
        tokio::time::sleep(self.pausa).await;
    }

    /// Todas as publicações do filtro entre `inicio` e `fim`, sem repetição pela `chave`.
    pub async fn periodo<T: DeserializeOwned>(
        &self,
        filtro: &[(&str, String)],
        inicio: NaiveDate,
        fim: NaiveDate,
        recibo: &str,
        chave: impl Fn(&T) -> String,
    ) -> Result<Vec<T>> {
        let mut resultado: Vec<T> = Vec::new();
        let mut vistos: HashSet<String> = HashSet::new();
        let mut pilha: Vec<(NaiveDate, NaiveDate)> = vec![(inicio, fim)];
        while let Some((inicio, fim)) = pilha.pop() {
            match self.trecho(filtro, inicio, fim, recibo).await {
                Ok(itens) => {
                    for item in itens {
                        if vistos.insert(chave(&item)) {
                            resultado.push(item);
                        }
                    }
                }
                Err(erro) => {
                    let Some(NaoCoube { count }) = erro.downcast_ref::<NaoCoube>() else {
                        return Err(erro);
                    };
                    if inicio >= fim {
                        bail!(
                            "o dia {} tem mais publicações do que a API entrega ({count}): consulte por processo ou no site do DJEN; nada foi dado como lido",
                            inicio.format("%d/%m/%Y")
                        );
                    }
                    let meio = inicio + TimeDelta::days((fim - inicio).num_days() / 2);
                    pilha.push((meio + TimeDelta::days(1), fim));
                    pilha.push((inicio, meio));
                }
            }
        }
        Ok(resultado)
    }

    async fn trecho<T: DeserializeOwned>(
        &self,
        filtro: &[(&str, String)],
        inicio: NaiveDate,
        fim: NaiveDate,
        recibo: &str,
    ) -> Result<Vec<T>> {
        let mut itens: Vec<T> = Vec::new();
        let mut pagina: u32 = 1;
        loop {
            let mut parametros: Vec<(&str, String)> = filtro.to_vec();
            parametros.push((
                "dataDisponibilizacaoInicio",
                inicio.format("%Y-%m-%d").to_string(),
            ));
            parametros.push((
                "dataDisponibilizacaoFim",
                fim.format("%Y-%m-%d").to_string(),
            ));
            parametros.push(("pagina", pagina.to_string()));
            parametros.push(("itensPorPagina", djen::ITENS_POR_PAGINA.to_string()));
            let resposta = self.buscar(&parametros, recibo).await?;
            let count = resposta.count;
            if pagina == 1
                && count > u64::from(self.max_paginas) * u64::from(djen::ITENS_POR_PAGINA)
            {
                return Err(NaoCoube { count }.into());
            }
            let cheia = resposta.items.len() as u64 >= u64::from(djen::ITENS_POR_PAGINA);
            itens.extend(resposta.items);
            if !cheia {
                if (itens.len() as u64) < count {
                    bail!(
                        "a API disse {} publicações e entregou {}",
                        count,
                        itens.len()
                    );
                }
                return Ok(itens);
            }
            if pagina >= self.max_paginas {
                return Err(NaoCoube { count }.into());
            }
            pagina += 1;
        }
    }

    async fn buscar<T: DeserializeOwned>(
        &self,
        parametros: &[(&str, String)],
        recibo: &str,
    ) -> Result<Resposta<T>> {
        let dados = serde_json::to_vec(parametros)?;
        let mut tentativas = 0;
        loop {
            recibo::registrar(
                &Destino::de_url(TipoDestino::Conector, &self.base),
                &dados,
                Consentimento::Aprovacao {
                    id: recibo.to_string(),
                },
            )
            .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
            let resposta = self
                .cliente
                .get(&self.base)
                .query(parametros)
                .send()
                .await
                .context("não deu para falar com a API do DJEN")?;
            let status = resposta.status();
            if status == StatusCode::TOO_MANY_REQUESTS {
                tentativas += 1;
                let pedido = resposta
                    .headers()
                    .get("Retry-After")
                    .and_then(|v| v.to_str().ok())
                    .and_then(|s| s.trim().parse::<u64>().ok());
                if tentativas >= 2 {
                    return Err(Limite(match pedido {
                        Some(n) => format!(" e pediu para esperar {n} s"),
                        None => String::new(),
                    })
                    .into());
                }
                let espera = match pedido {
                    Some(n) if n > 300 => {
                        return Err(Limite(format!(" e pediu para esperar {n} s")).into());
                    }
                    Some(n) => Duration::from_secs(n),
                    None => self.espera_429,
                };
                tokio::time::sleep(espera).await;
                continue;
            }
            if !status.is_success() {
                bail!("a API do DJEN respondeu {status}");
            }
            let texto = resposta
                .text()
                .await
                .context("não deu para ler a resposta do DJEN")?;
            return serde_json::from_str::<Resposta<T>>(&texto)
                .map_err(|_| anyhow::anyhow!("a resposta do DJEN não veio no formato esperado"));
        }
    }

    /// GET {base}/{hash}/certidao, com teto de bytes.
    pub(crate) async fn certidao(&self, hash: &str) -> Result<Vec<u8>> {
        if hash.is_empty()
            || hash.len() > 200
            || !hash
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
        {
            bail!("hash de certidão inválido: {hash}");
        }
        let url = format!("{}/{hash}/certidao", self.base);
        recibo::registrar(
            &Destino::de_url(TipoDestino::Conector, &url),
            hash.as_bytes(),
            Consentimento::Aprovacao {
                id: "zylos djen certidao".to_string(),
            },
        )
        .map_err(|b| anyhow::anyhow!("saída bloqueada antes do envio: {b:?}"))?;
        let mut resposta = self
            .cliente
            .get(&url)
            .send()
            .await
            .context("não deu para falar com a API do DJEN")?;
        let status = resposta.status();
        if status == StatusCode::NOT_FOUND {
            bail!("o DJEN não tem certidão desta publicação");
        }
        if !status.is_success() {
            bail!("a API do DJEN respondeu {status}");
        }
        let mut bytes: Vec<u8> = Vec::new();
        while let Some(trecho) = resposta
            .chunk()
            .await
            .context("não deu para ler a certidão do DJEN")?
        {
            if bytes.len() + trecho.len() > 10 * 1024 * 1024 {
                bail!("a certidão do DJEN passou de 10 MiB");
            }
            bytes.extend_from_slice(&trecho);
        }
        if !bytes.starts_with(b"%PDF-") {
            bail!("a certidão do DJEN não veio como PDF");
        }
        Ok(bytes)
    }
}

/// O `count` a menor da API não encerra a leitura; a menos do que ele diz é erro.
#[derive(Deserialize)]
#[serde(bound(deserialize = "T: Deserialize<'de>"))]
struct Resposta<T> {
    #[serde(default)]
    count: u64,
    #[serde(default = "Vec::new")]
    items: Vec<T>,
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::NaiveDate;
    use std::collections::HashMap;
    use std::sync::{Arc, Mutex};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    #[derive(Deserialize, Debug, Clone, PartialEq, Eq)]
    struct Item {
        id: String,
    }

    fn data(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
    }

    type Responder = Arc<dyn Fn(&HashMap<String, String>) -> (u16, String) + Send + Sync>;

    async fn servidor(responder: Responder) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let endereco = listener.local_addr().unwrap();
        tokio::spawn(async move {
            while let Ok((mut fluxo, _)) = listener.accept().await {
                let responder = Arc::clone(&responder);
                tokio::spawn(async move {
                    let mut buffer = Vec::new();
                    let mut linha = [0u8; 4096];
                    loop {
                        match fluxo.read(&mut linha).await {
                            Ok(0) | Err(_) => break,
                            Ok(n) => {
                                buffer.extend_from_slice(&linha[..n]);
                                if buffer.windows(4).any(|w| w == b"\r\n\r\n") {
                                    break;
                                }
                            }
                        }
                    }
                    let texto = String::from_utf8_lossy(&buffer).to_string();
                    let primeira = texto.lines().next().unwrap_or("");
                    let mut parametros: HashMap<String, String> = HashMap::new();
                    if let Some(espaco) = primeira.find(' ') {
                        let caminho = &primeira[espaco + 1..];
                        if let Some(interrogacao) = caminho.find('?') {
                            for par in caminho[interrogacao + 1..].split('&') {
                                if let Some(igual) = par.find('=') {
                                    parametros.insert(
                                        par[..igual].to_string(),
                                        par[igual + 1..].to_string(),
                                    );
                                }
                            }
                        }
                    }
                    let (status, corpo) = responder(&parametros);
                    let resposta = format!(
                        "HTTP/1.1 {status} OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{corpo}",
                        corpo.len()
                    );
                    let _ = fluxo.write_all(resposta.as_bytes()).await;
                });
            }
        });
        format!("http://{endereco}")
    }

    fn pagina_de_itens(itens: &[Item], count: u64) -> String {
        let lista: Vec<serde_json::Value> = itens
            .iter()
            .map(|i| serde_json::json!({ "id": i.id }))
            .collect();
        serde_json::json!({ "count": count, "items": lista }).to_string()
    }

    #[tokio::test]
    async fn periodo_acima_do_teto_volta_completo_sem_repetir() {
        let dias: Vec<NaiveDate> = (0..5)
            .map(|d| data("2026-01-01") + TimeDelta::days(d))
            .collect();
        let mut todos: Vec<Item> = Vec::new();
        for dia in &dias {
            for n in 0..90 {
                todos.push(Item {
                    id: format!("{}-{}", dia.format("%Y-%m-%d"), n),
                });
            }
        }
        let repetido = Item {
            id: "2026-01-01-0".to_string(),
        };
        let todos = Arc::new(todos);
        let responder: Responder = Arc::new({
            let todos = Arc::clone(&todos);
            move |p: &HashMap<String, String>| {
                let inicio = p
                    .get("dataDisponibilizacaoInicio")
                    .map(|s| data(s))
                    .unwrap_or(data("2026-01-01"));
                let fim = p
                    .get("dataDisponibilizacaoFim")
                    .map(|s| data(s))
                    .unwrap_or(data("2026-01-05"));
                let pagina: u32 = p.get("pagina").and_then(|s| s.parse().ok()).unwrap_or(1);
                let por_pagina: u32 = p
                    .get("itensPorPagina")
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(100);
                let mut filtrados: Vec<Item> = todos
                    .iter()
                    .filter(|i| {
                        let dia = data(&i.id[..10]);
                        dia >= inicio && dia <= fim
                    })
                    .cloned()
                    .collect();
                if inicio == data("2026-01-01") && fim == data("2026-01-01") && pagina == 1 {
                    filtrados.push(repetido.clone());
                }
                let inicio_lista = ((pagina - 1) * por_pagina) as usize;
                let fim_lista = ((pagina * por_pagina) as usize).min(filtrados.len());
                let pagina_itens: Vec<Item> = if inicio_lista < filtrados.len() {
                    filtrados[inicio_lista..fim_lista].to_vec()
                } else {
                    Vec::new()
                };
                (200, pagina_de_itens(&pagina_itens, filtrados.len() as u64))
            }
        });
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let resultado = api
            .periodo(
                &[],
                data("2026-01-01"),
                data("2026-01-05"),
                "teste",
                |i: &Item| i.id.clone(),
            )
            .await
            .unwrap();
        assert_eq!(resultado.len(), 450);
        let mut ids: Vec<String> = resultado.iter().map(|i| i.id.clone()).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), 450);
    }

    #[tokio::test]
    async fn um_dia_acima_do_teto_da_erro_que_cita_o_dia() {
        let responder: Responder = Arc::new(|_p: &HashMap<String, String>| {
            (200, r#"{"count":201,"items":[]}"#.to_string())
        });
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let erro = api
            .periodo::<Item>(
                &[],
                data("2026-01-01"),
                data("2026-01-01"),
                "teste",
                |i: &Item| i.id.clone(),
            )
            .await
            .unwrap_err();
        assert!(format!("{erro:#}").contains("01/01/2026"));
    }

    #[tokio::test]
    async fn pagina_cheia_com_count_mentindo_nao_encerra() {
        let responder: Responder = Arc::new(|p: &HashMap<String, String>| {
            let pagina: u32 = p.get("pagina").and_then(|s| s.parse().ok()).unwrap_or(1);
            if pagina == 1 {
                let itens: Vec<Item> = (0..100)
                    .map(|n| Item {
                        id: format!("p1-{n}"),
                    })
                    .collect();
                (200, pagina_de_itens(&itens, 50))
            } else {
                (200, r#"{"count":50,"items":[]}"#.to_string())
            }
        });
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let resultado = api
            .periodo(
                &[],
                data("2026-01-01"),
                data("2026-01-01"),
                "teste",
                |i: &Item| i.id.clone(),
            )
            .await
            .unwrap();
        assert_eq!(resultado.len(), 100);
    }

    #[tokio::test]
    async fn count_maior_que_o_entregue_e_erro() {
        let responder: Responder = Arc::new(|_p: &HashMap<String, String>| {
            (200, r#"{"count":5,"items":[{"id":"a"}]}"#.to_string())
        });
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let erro = api
            .periodo::<Item>(
                &[],
                data("2026-01-01"),
                data("2026-01-01"),
                "teste",
                |i: &Item| i.id.clone(),
            )
            .await
            .unwrap_err();
        assert!(format!("{erro:#}").contains("a API disse 5 publicações e entregou 1"));
    }

    #[tokio::test]
    async fn recusa_uma_vez_passa_duas_vezes_erra() {
        let chamadas = Arc::new(Mutex::new(0u32));
        let responder: Responder = Arc::new({
            let chamadas = Arc::clone(&chamadas);
            move |_p: &HashMap<String, String>| {
                let mut n = chamadas.lock().unwrap();
                *n += 1;
                if *n == 1 {
                    (429, String::new())
                } else {
                    (200, r#"{"count":0,"items":[]}"#.to_string())
                }
            }
        });
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let resultado = api
            .periodo::<Item>(
                &[],
                data("2026-01-01"),
                data("2026-01-01"),
                "teste",
                |i: &Item| i.id.clone(),
            )
            .await
            .unwrap();
        assert_eq!(resultado.len(), 0);

        let chamadas2 = Arc::new(Mutex::new(0u32));
        let responder2: Responder = Arc::new({
            let chamadas2 = Arc::clone(&chamadas2);
            move |_p: &HashMap<String, String>| {
                let mut n = chamadas2.lock().unwrap();
                *n += 1;
                (429, String::new())
            }
        });
        let url2 = servidor(responder2).await;
        let api2 = Api::simulada(&url2, 2).unwrap();
        let erro = api2
            .periodo::<Item>(
                &[],
                data("2026-01-01"),
                data("2026-01-01"),
                "teste",
                |i: &Item| i.id.clone(),
            )
            .await
            .unwrap_err();
        assert!(format!("{erro:#}").contains("429"));
    }

    #[tokio::test]
    async fn certidao_baixa_duas_vezes_um_pedido_so() {
        let chamadas = Arc::new(Mutex::new(0u32));
        let responder: Responder = Arc::new({
            let chamadas = Arc::clone(&chamadas);
            move |_p: &HashMap<String, String>| {
                let mut n = chamadas.lock().unwrap();
                *n += 1;
                (200, "%PDF-1.4 primeiro".to_string())
            }
        });
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let bytes = api.certidao("abc123").await.unwrap();
        assert_eq!(bytes, b"%PDF-1.4 primeiro");
        assert_eq!(*chamadas.lock().unwrap(), 1);
    }

    #[tokio::test]
    async fn certidao_pagina_de_erro_nao_e_guardada() {
        let responder: Responder =
            Arc::new(|_p: &HashMap<String, String>| (200, "<html>erro</html>".to_string()));
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let erro = api.certidao("abc123").await.unwrap_err();
        assert!(format!("{erro:#}").contains("PDF"));
    }

    #[tokio::test]
    async fn certidao_hash_invalido_nao_gera_pedido() {
        let chamadas = Arc::new(Mutex::new(0u32));
        let responder: Responder = Arc::new({
            let chamadas = Arc::clone(&chamadas);
            move |_p: &HashMap<String, String>| {
                *chamadas.lock().unwrap() += 1;
                (200, "%PDF-1.4".to_string())
            }
        });
        let url = servidor(responder).await;
        let api = Api::simulada(&url, 2).unwrap();
        let erro = api.certidao("../x").await.unwrap_err();
        assert!(format!("{erro:#}").contains("inválido"));
        assert_eq!(*chamadas.lock().unwrap(), 0);
    }
}
