//! Revisor de conflito de lógica.
//!
//! Recebe os trechos de um conflito entre o master e um PR (ver
//! [`GitLocal::trechos_conflito`](crate::git::GitLocal::trechos_conflito)) e pede a um modelo,
//! diferente do que escreveu o PR, uma explicação: para cada bloco, o que o master mudou, o que
//! o PR mudou e uma sugestão de junção. NUNCA resolve nem faz push; o texto devolvido sempre
//! termina dizendo que a decisão é humana.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::modelo::Pr;
use crate::seguranca::{cortar_fim, mascarar};

/// Frase que fecha toda revisão.
pub const FRASE_DECISAO: &str = "A decisão é humana: nada foi resolvido nem enviado.";

/// Teto de caracteres dos trechos enviados ao modelo.
const TETO_TRECHOS: usize = 12_000;

/// Teto de caracteres do corpo de um erro HTTP no relato.
const TETO_ERRO: usize = 300;

/// Tempo limite de uma chamada ao modelo.
const TEMPO_LIMITE: std::time::Duration = std::time::Duration::from_secs(120);

fn custo_padrao() -> f64 {
    0.05
}

/// Configuração do revisor de conflitos.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfigRevisor {
    /// Base de uma API compatível com OpenAI, terminando em `/v1`.
    pub api: String,
    /// Modelo que revisa (diferente do que escreveu o PR).
    pub modelo: String,
    /// Nome da variável de ambiente com a chave (a chave nunca fica na configuração).
    pub variavel_chave: String,
    /// Custo estimado de uma revisão, em dólares.
    #[serde(default = "custo_padrao")]
    pub custo_por_revisao_usd: f64,
}

/// Quem explica um conflito de lógica. Só explica: não resolve nem envia nada.
#[async_trait]
pub trait RevisorConflito: Send + Sync {
    /// Custo estimado de uma revisão, em dólares (para o teto de gasto do dia).
    fn custo_estimado(&self) -> f64 {
        0.0
    }

    /// Nome do revisor, para o relatório.
    fn nome(&self) -> String;

    /// Explica os trechos em conflito do PR. Devolve o texto e o custo gasto.
    async fn revisar(&self, pr: &Pr, trechos: &str) -> Result<(String, f64), String>;
}

/// Erro do [`SemRevisor`]: não é falha, só não há revisor configurado.
pub const SEM_REVISOR: &str = "sem revisor configurado";

/// Usado quando não há revisor configurado.
pub struct SemRevisor;

#[async_trait]
impl RevisorConflito for SemRevisor {
    fn nome(&self) -> String {
        "nenhum".into()
    }

    async fn revisar(&self, _pr: &Pr, _trechos: &str) -> Result<(String, f64), String> {
        Err(SEM_REVISOR.into())
    }
}

/// Revisor que chama uma API compatível com OpenAI (`/chat/completions`).
pub struct RevisorHttp {
    cfg: ConfigRevisor,
    chave: String,
    cliente: reqwest::Client,
}

impl RevisorHttp {
    /// Cria o revisor lendo a chave da variável `cfg.variavel_chave` por `ler`.
    /// Falha se a variável não existir ou estiver vazia.
    pub fn novo(cfg: ConfigRevisor, ler: &dyn Fn(&str) -> Option<String>) -> Result<Self, String> {
        let chave = ler(&cfg.variavel_chave)
            .filter(|v| !v.trim().is_empty())
            .ok_or_else(|| format!("a variável {} não existe ou está vazia", cfg.variavel_chave))?;
        let cliente = reqwest::Client::builder()
            .timeout(TEMPO_LIMITE)
            .build()
            .map_err(|e| format!("não consegui criar o cliente HTTP: {e}"))?;
        Ok(RevisorHttp {
            cfg,
            chave,
            cliente,
        })
    }

    fn limpar(&self, texto: &str) -> String {
        mascarar(texto, std::slice::from_ref(&self.chave))
    }
}

/// Grava o recibo de saída antes de enviar dados da pessoa para o provedor.
fn recibo_saida(url: &str, bytes: &[u8], chave: &str) -> std::result::Result<(), String> {
    use zylos_egress::recibo::{self, Consentimento, Destino, TipoDestino};
    let destino = Destino::de_url(TipoDestino::ProvedorIa, url);
    recibo::registrar(
        &destino,
        bytes,
        Consentimento::Configuracao {
            chave: chave.into(),
        },
    )
    .map_err(|b| format!("saída bloqueada antes do envio: {b:?}"))?;
    Ok(())
}

#[async_trait]
impl RevisorConflito for RevisorHttp {
    fn custo_estimado(&self) -> f64 {
        self.cfg.custo_por_revisao_usd
    }

    fn nome(&self) -> String {
        self.cfg.modelo.clone()
    }

    async fn revisar(&self, pr: &Pr, trechos: &str) -> Result<(String, f64), String> {
        let url = format!("{}/chat/completions", self.cfg.api.trim_end_matches('/'));
        let corpo = montar_corpo(&self.cfg.modelo, pr, trechos);
        let bytes =
            serde_json::to_vec(&corpo).map_err(|e| format!("falha ao serializar o corpo: {e}"))?;
        recibo_saida(&url, &bytes, &format!("provedor:{}", self.cfg.modelo))?;
        let resposta = self
            .cliente
            .post(&url)
            .bearer_auth(&self.chave)
            .header("content-type", "application/json")
            .body(bytes)
            .send()
            .await
            .map_err(|e| self.limpar(&format!("falha ao chamar o revisor: {e}")))?;
        let status = resposta.status();
        if !status.is_success() {
            let texto = resposta
                .text()
                .await
                .unwrap_or_else(|e| format!("(corpo ilegível: {e})"));
            // Mascara antes de cortar: um pedaço de chave no corte escaparia da máscara.
            let corpo = cortar_fim(&self.limpar(&texto), TETO_ERRO);
            return Err(self.limpar(&format!("o revisor respondeu {status}: {corpo}")));
        }
        let json: serde_json::Value = resposta
            .json()
            .await
            .map_err(|e| self.limpar(&format!("resposta do revisor não é JSON: {e}")))?;
        let texto =
            ler_resposta(&json).ok_or("resposta do revisor sem choices[0].message.content")?;
        Ok((
            finalizar(&texto, &self.chave),
            self.cfg.custo_por_revisao_usd,
        ))
    }
}

/// Monta o revisor da configuração. Sem configuração, ou se a chave faltar, fica o
/// [`SemRevisor`]; no segundo caso o motivo volta junto (sem a chave) para ir ao relatório.
pub fn montar(
    cfg: Option<ConfigRevisor>,
    ler: &dyn Fn(&str) -> Option<String>,
) -> (Box<dyn RevisorConflito>, Option<String>) {
    match cfg.map(|c| RevisorHttp::novo(c, ler)) {
        None => (Box::new(SemRevisor), None),
        Some(Ok(r)) => (Box::new(r), None),
        Some(Err(e)) => (
            Box::new(SemRevisor),
            Some(format!("revisor de conflito desligado: {e}")),
        ),
    }
}

/// Corpo da chamada `/chat/completions`: modelo, teto de saída e as duas mensagens.
fn montar_corpo(modelo: &str, pr: &Pr, trechos: &str) -> serde_json::Value {
    let sistema = format!(
        "Você revisa conflitos de merge. Para cada bloco em conflito, diga em português: \
         (1) o que o master mudou, (2) o que o PR mudou, (3) uma sugestão de junção. \
         Você só explica: nunca diga que resolveu, aplicou ou enviou algo. \
         Termine exatamente com: \"{FRASE_DECISAO}\""
    );
    let usuario = format!(
        "PR #{} — {}\n\nTrechos em conflito (master × PR):\n{}",
        pr.numero,
        pr.titulo,
        cortar_fim(trechos, TETO_TRECHOS)
    );
    serde_json::json!({
        "model": modelo,
        "max_tokens": 1500,
        "messages": [
            {"role": "system", "content": sistema},
            {"role": "user", "content": usuario},
        ],
    })
}

/// Texto de `choices[0].message.content`, se houver.
fn ler_resposta(v: &serde_json::Value) -> Option<String> {
    v.get("choices")?
        .get(0)?
        .get("message")?
        .get("content")?
        .as_str()
        .map(String::from)
}

/// Garante a frase da decisão humana no fim e esconde a chave, mesmo se o modelo a repetir.
fn finalizar(texto: &str, chave: &str) -> String {
    let mut t = texto.trim_end().to_string();
    if !t.ends_with(FRASE_DECISAO) {
        if !t.is_empty() {
            t.push_str("\n\n");
        }
        t.push_str(FRASE_DECISAO);
    }
    mascarar(&t, &[chave.to_string()])
}

#[cfg(test)]
mod testes {
    use super::*;

    fn pr() -> Pr {
        Pr {
            numero: 42,
            titulo: "Corrige a leitura da config".into(),
            ramo: "zylos/config".into(),
            base: "master".into(),
            sha: "abc123".into(),
            autor: "zylos".into(),
            rascunho: false,
            de_fork: false,
            criado_em: "2026-12-05T10:00:00Z".into(),
        }
    }

    fn cfg() -> ConfigRevisor {
        ConfigRevisor {
            // Porta 9 (discard) fechada: nenhum teste chega a falar com um modelo.
            api: "http://127.0.0.1:9/v1/".into(),
            modelo: "revisor-x".into(),
            variavel_chave: "CHAVE_REVISOR".into(),
            custo_por_revisao_usd: 0.05,
        }
    }

    #[test]
    fn corpo_tem_o_modelo_o_pr_e_os_trechos() {
        let c = montar_corpo("revisor-x", &pr(), "<<<<<<< a\nm\n=======\np\n>>>>>>> b");
        assert_eq!(c["model"], "revisor-x");
        assert_eq!(c["max_tokens"], 1500);
        assert_eq!(c["messages"][0]["role"], "system");
        let u = c["messages"][1]["content"].as_str().expect("texto");
        assert!(u.contains("#42") && u.contains("Corrige a leitura da config"));
        assert!(u.contains("<<<<<<< a\nm\n=======\np\n>>>>>>> b"));
        let s = c["messages"][0]["content"].as_str().expect("texto");
        assert!(s.contains(FRASE_DECISAO));
    }

    #[test]
    fn corpo_corta_os_trechos_mantendo_o_fim() {
        let longo = format!("{}FIM", "x".repeat(20_000));
        let c = montar_corpo("m", &pr(), &longo);
        let u = c["messages"][1]["content"].as_str().expect("texto");
        assert!(u.ends_with("FIM"));
        assert!(u.matches('x').count() <= TETO_TRECHOS);
        assert!(u.contains("[…]"));
    }

    #[test]
    fn resposta_sem_choices_e_none() {
        assert_eq!(ler_resposta(&serde_json::json!({"id": "1"})), None);
        assert_eq!(ler_resposta(&serde_json::json!({"choices": []})), None);
        let ok = serde_json::json!({"choices": [{"message": {"content": "explicação"}}]});
        assert_eq!(ler_resposta(&ok).as_deref(), Some("explicação"));
    }

    #[test]
    fn chave_nunca_volta_mesmo_se_o_modelo_repetir() {
        let chave = "sk-segredo-do-revisor-123";
        let t = finalizar(&format!("O master mudou X. A chave é {chave}."), chave);
        assert!(!t.contains(chave), "{t}");
        assert!(t.ends_with(FRASE_DECISAO));
    }

    #[test]
    fn frase_da_decisao_nao_se_repete() {
        let t = finalizar(
            &format!("Bloco 1: ...\n{FRASE_DECISAO}\n"),
            "k-qualquer-123",
        );
        assert_eq!(t.matches(FRASE_DECISAO).count(), 1);
    }

    #[test]
    fn novo_falha_sem_a_variavel_ou_vazia() {
        assert!(RevisorHttp::novo(cfg(), &|_| None).is_err());
        assert!(RevisorHttp::novo(cfg(), &|_| Some("  ".into())).is_err());
        let r = RevisorHttp::novo(cfg(), &|k| (k == "CHAVE_REVISOR").then(|| "k".into()))
            .expect("com a variável");
        assert_eq!(r.custo_estimado(), 0.05);
        assert_eq!(r.nome(), "revisor-x");
    }

    #[test]
    fn custo_padrao_quando_falta_no_json() {
        let c: ConfigRevisor =
            serde_json::from_str(r#"{"api":"https://x/v1","modelo":"m","variavel_chave":"K"}"#)
                .expect("json");
        assert_eq!(c.custo_por_revisao_usd, 0.05);
    }

    #[test]
    fn montar_cai_no_sem_revisor_e_diz_o_motivo() {
        let (r, falha) = montar(None, &|_| None);
        assert_eq!(r.nome(), "nenhum");
        assert!(falha.is_none());
        let (r, falha) = montar(Some(cfg()), &|_| None);
        assert_eq!(r.nome(), "nenhum");
        assert!(falha.expect("motivo").contains("CHAVE_REVISOR"));
        let (r, falha) = montar(Some(cfg()), &|_| Some("chave-de-teste".into()));
        assert_eq!(r.nome(), "revisor-x");
        assert!(falha.is_none());
    }

    #[tokio::test]
    async fn sem_revisor_devolve_erro() {
        let e = SemRevisor.revisar(&pr(), "x").await.expect_err("erro");
        assert_eq!(e, "sem revisor configurado");
        assert_eq!(SemRevisor.custo_estimado(), 0.0);
    }

    #[tokio::test]
    async fn erro_de_rede_vira_err_sem_a_chave() {
        let chave = "sk-nao-pode-vazar-456";
        let r = RevisorHttp::novo(cfg(), &|_| Some(chave.into())).expect("revisor");
        let e = r.revisar(&pr(), "x").await.expect_err("porta fechada");
        assert!(!e.contains(chave), "{e}");
    }
}
