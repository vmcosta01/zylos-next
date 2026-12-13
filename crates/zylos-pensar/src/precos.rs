//! Tabela de preços dos modelos, atualizada toda semana (F56.14).
//!
//! A fonte padrão é a lista pública de modelos do OpenRouter (`/api/v1/models`, sem chave),
//! que traz o preço por token de entrada e de saída de centenas de modelos. A tabela fica num
//! JSON na casa do zylos (`precos-modelos.json`) com a data da última atualização; quando ela
//! passa de 7 dias (ou não existe), o gateway baixa de novo. Falha ao baixar mantém a tabela
//! velha: preço um pouco velho é melhor que nenhum.
//!
//! - `ZYLOS_PRECOS_URL`: outra fonte no mesmo formato.
//! - `ZYLOS_PRECOS=0`: não baixa nada.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// A URL da fonte sem usuário e senha, para não gravar credencial no arquivo da tabela.
fn fonte_sem_credencial(url: &str) -> String {
    match reqwest::Url::parse(url) {
        Ok(mut u) => {
            let _ = u.set_username("");
            let _ = u.set_password(None);
            u.to_string()
        }
        Err(_) => "<fonte inválida>".into(),
    }
}

/// Fonte padrão.
pub const URL_PADRAO: &str = "https://openrouter.ai/api/v1/models";
/// Idade máxima da tabela antes de baixar de novo.
pub const VALIDADE: chrono::Duration = chrono::Duration::days(7);
/// Nome do arquivo na casa do zylos.
pub const ARQUIVO: &str = "precos-modelos.json";

/// Preço de um modelo, em dólares por milhão de tokens.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Preco {
    pub entrada_usd_por_milhao: f64,
    pub saida_usd_por_milhao: f64,
}

/// A tabela inteira, com a data em que foi baixada.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabelaPrecos {
    pub atualizado_em: DateTime<Utc>,
    pub fonte: String,
    pub modelos: BTreeMap<String, Preco>,
}

/// Erros da tabela de preços.
#[derive(Debug, thiserror::Error)]
pub enum ErroPrecos {
    #[error("a fonte de preços não respondeu: {0}")]
    Rede(String),
    #[error("a fonte de preços respondeu HTTP {0}")]
    Http(u16),
    #[error("a fonte de preços mandou algo que não é a lista de modelos: {0}")]
    Formato(String),
    #[error("não gravei a tabela de preços: {0}")]
    Gravar(String),
}

impl TabelaPrecos {
    /// Velha demais (ou com data no futuro, relógio torto)?
    pub fn vencida(&self, agora: DateTime<Utc>) -> bool {
        agora - self.atualizado_em >= VALIDADE || self.atualizado_em > agora
    }

    /// O preço de um modelo: nome exato, senão sem o prefixo do provedor
    /// (`anthropic/claude-x` casa `claude-x`).
    pub fn preco(&self, modelo: &str) -> Option<Preco> {
        if let Some(p) = self.modelos.get(modelo) {
            return Some(*p);
        }
        self.modelos
            .iter()
            .find(|(k, _)| k.rsplit('/').next() == Some(modelo))
            .map(|(_, p)| *p)
    }
}

fn por_milhao(v: &Value) -> Option<f64> {
    let por_token = match v {
        Value::String(s) => s.trim().parse::<f64>().ok()?,
        Value::Number(n) => n.as_f64()?,
        _ => return None,
    };
    // Preço negativo é "variável" no OpenRouter (roteadores): fica de fora.
    (por_token.is_finite() && por_token >= 0.0).then_some(por_token * 1_000_000.0)
}

/// Lê a lista no formato do OpenRouter: `{"data": [{"id", "pricing": {"prompt", "completion"}}]}`.
pub fn de_openrouter(v: &Value) -> Result<BTreeMap<String, Preco>, ErroPrecos> {
    let lista = v["data"]
        .as_array()
        .ok_or_else(|| ErroPrecos::Formato("falta a lista `data`".into()))?;
    let mut modelos = BTreeMap::new();
    for m in lista {
        let Some(id) = m["id"].as_str().filter(|s| !s.is_empty()) else {
            continue;
        };
        let (Some(e), Some(s)) = (
            por_milhao(&m["pricing"]["prompt"]),
            por_milhao(&m["pricing"]["completion"]),
        ) else {
            continue;
        };
        modelos.insert(
            id.to_string(),
            Preco {
                entrada_usd_por_milhao: e,
                saida_usd_por_milhao: s,
            },
        );
    }
    if modelos.is_empty() {
        return Err(ErroPrecos::Formato("nenhum modelo com preço".into()));
    }
    Ok(modelos)
}

/// Baixa a tabela de `url`.
pub async fn baixar(
    cliente: &reqwest::Client,
    url: &str,
    agora: DateTime<Utc>,
) -> Result<TabelaPrecos, ErroPrecos> {
    let r = cliente
        .get(url)
        .header(reqwest::header::USER_AGENT, "zylos-precos/1.0")
        .timeout(Duration::from_secs(30))
        .send()
        .await
        .map_err(|e| ErroPrecos::Rede(e.without_url().to_string()))?;
    if !r.status().is_success() {
        return Err(ErroPrecos::Http(r.status().as_u16()));
    }
    let v: Value = r
        .json()
        .await
        .map_err(|e| ErroPrecos::Formato(e.without_url().to_string()))?;
    Ok(TabelaPrecos {
        atualizado_em: agora,
        fonte: fonte_sem_credencial(url),
        modelos: de_openrouter(&v)?,
    })
}

/// O arquivo da tabela na casa do zylos.
pub fn caminho(casa: &Path) -> PathBuf {
    casa.join(ARQUIVO)
}

/// A tabela guardada, se existe e é legível.
pub fn ler(caminho: &Path) -> Option<TabelaPrecos> {
    let t = std::fs::read_to_string(caminho).ok()?;
    serde_json::from_str(&t).ok()
}

/// Grava a tabela (arquivo temporário e troca, para nunca ficar pela metade).
pub fn gravar(caminho: &Path, t: &TabelaPrecos) -> Result<(), ErroPrecos> {
    if let Some(p) = caminho.parent() {
        std::fs::create_dir_all(p).map_err(|e| ErroPrecos::Gravar(e.to_string()))?;
    }
    let tmp = caminho.with_extension("json.tmp");
    let texto = serde_json::to_string(t).map_err(|e| ErroPrecos::Gravar(e.to_string()))?;
    std::fs::write(&tmp, texto)
        .and_then(|_| std::fs::rename(&tmp, caminho))
        .map_err(|e| ErroPrecos::Gravar(e.to_string()))
}

/// Baixa de novo se a tabela não existe ou venceu. `Ok(true)` = baixou.
pub async fn atualizar_se_preciso(
    cliente: &reqwest::Client,
    caminho: &Path,
    url: &str,
    agora: DateTime<Utc>,
) -> Result<bool, ErroPrecos> {
    if ler(caminho).is_some_and(|t| !t.vencida(agora)) {
        return Ok(false);
    }
    let t = baixar(cliente, url, agora).await?;
    gravar(caminho, &t)?;
    Ok(true)
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;

    #[test]
    fn fonte_nao_guarda_credencial() {
        assert_eq!(
            fonte_sem_credencial("https://eu:segredo@precos.exemplo/modelos?x=1"),
            "https://precos.exemplo/modelos?x=1"
        );
        assert_eq!(fonte_sem_credencial("nao é url"), "<fonte inválida>");
    }

    fn exemplo() -> Value {
        json!({"data": [
            {"id": "anthropic/claude-x", "pricing": {"prompt": "0.000003", "completion": "0.000015"}},
            {"id": "roteador/auto", "pricing": {"prompt": "-1", "completion": "-1"}},
            {"id": "sem-preco"},
            {"id": "gratis/m", "pricing": {"prompt": "0", "completion": "0"}}
        ]})
    }

    #[test]
    fn le_o_formato_do_openrouter() {
        let m = de_openrouter(&exemplo()).unwrap();
        assert_eq!(m.len(), 2);
        let p = m["anthropic/claude-x"];
        assert!((p.entrada_usd_por_milhao - 3.0).abs() < 1e-9);
        assert!((p.saida_usd_por_milhao - 15.0).abs() < 1e-9);
        assert_eq!(m["gratis/m"].entrada_usd_por_milhao, 0.0);
        assert!(de_openrouter(&json!({"data": []})).is_err());
        assert!(de_openrouter(&json!({"erro": 1})).is_err());
    }

    #[test]
    fn vence_em_sete_dias_e_acha_sem_prefixo() {
        let agora = Utc::now();
        let t = TabelaPrecos {
            atualizado_em: agora - chrono::Duration::days(6),
            fonte: "x".into(),
            modelos: de_openrouter(&exemplo()).unwrap(),
        };
        assert!(!t.vencida(agora));
        assert!(t.vencida(agora + chrono::Duration::days(1)));
        assert!(t.preco("claude-x").is_some());
        assert!(t.preco("nao-existe").is_none());
    }

    #[tokio::test]
    async fn baixa_quando_falta_ou_venceu_e_mantem_a_velha_se_falhar() {
        use axum::{routing::get, Json, Router};
        let app = Router::new()
            .route("/ok", get(|| async { Json(exemplo()) }))
            .route(
                "/quebrado",
                get(|| async { (axum::http::StatusCode::BAD_GATEWAY, "fora") }),
            );
        let l = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        tokio::spawn(async move { axum::serve(l, app).await.unwrap() });
        let d = tempfile::tempdir().unwrap();
        let arq = caminho(d.path());
        let c = reqwest::Client::new();
        let agora = Utc::now();
        assert!(atualizar_se_preciso(&c, &arq, &format!("{base}/ok"), agora)
            .await
            .unwrap());
        // Ainda nova: não baixa.
        assert!(
            !atualizar_se_preciso(&c, &arq, &format!("{base}/quebrado"), agora)
                .await
                .unwrap()
        );
        // Venceu e a fonte caiu: erro, mas a velha continua lá.
        let depois = agora + chrono::Duration::days(8);
        assert!(
            atualizar_se_preciso(&c, &arq, &format!("{base}/quebrado"), depois)
                .await
                .is_err()
        );
        assert_eq!(ler(&arq).unwrap().atualizado_em, agora);
        // Venceu e a fonte voltou: data nova.
        assert!(
            atualizar_se_preciso(&c, &arq, &format!("{base}/ok"), depois)
                .await
                .unwrap()
        );
        assert_eq!(ler(&arq).unwrap().atualizado_em, depois);
    }
}
