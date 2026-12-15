//! Tabela de preços do operador: quanto custa cada modelo por milhão de tokens.
//!
//! O gateway **não sabe preços**: eles mudam, variam por contrato e não vêm na resposta do
//! provedor. Quem os conhece é o operador, que os põe num arquivo JSON apontado por
//! `ZYLOS_PRECOS_FILE`:
//!
//! ```json
//! { "modelos": {
//!     "claude-sonnet-5-5":   { "entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0 },
//!     "anthropic/claude-x":  { "entrada_por_milhao_usd": 1.0, "saida_por_milhao_usd": 5.0 }
//! } }
//! ```
//!
//! A chave é o nome do modelo (como aparece na resposta do bot) ou `provedor/modelo`, que vence
//! quando existe.
//!
//! **Tabela semanal (F56.14).** Por baixo da do operador fica a tabela pública que o gateway
//! baixa toda semana (`zylos_pensar::precos`, arquivo `precos-modelos.json` na casa do zylos):
//! o que o operador escreveu vence; o resto vem dela. `ZYLOS_PRECOS=0` desliga a semanal. A
//! tabela nova vale na próxima subida do gateway; `GET /api/v1/modelos/precos` mostra a data. Sem arquivo, sem a entrada do modelo ou sem a divisão entrada/saída na resposta
//! do provedor, **não há custo**: a Frota mostra "—", nunca um zero inventado.

use std::collections::HashMap;
use std::path::Path;

use serde::Deserialize;

/// `ZYLOS_PRECOS=0` desliga a tabela semanal (F56.14).
pub fn semanal_ligada(var: &dyn Fn(&str) -> Option<String>) -> bool {
    !matches!(
        var("ZYLOS_PRECOS").as_deref().map(str::trim),
        Some("0" | "nao" | "não" | "false")
    )
}

/// Baixa a tabela semanal quando ela falta ou venceu; confere a cada 6 horas. Erro só vai
/// para o log (a tabela velha continua valendo).
pub async fn manter_tabela_semanal(cancelar: tokio_util::sync::CancellationToken) {
    let var = |k: &str| std::env::var(k).ok();
    if !semanal_ligada(&var) {
        return;
    }
    let url = var("ZYLOS_PRECOS_URL")
        .filter(|u| !u.trim().is_empty())
        .unwrap_or_else(|| zylos_pensar::precos::URL_PADRAO.to_string());
    let caminho =
        zylos_pensar::precos::caminho(&zylos_pensar::casa_zylos(&crate::bots_api::ambiente));
    let cliente = reqwest::Client::new();
    loop {
        match zylos_pensar::precos::atualizar_se_preciso(
            &cliente,
            &caminho,
            &url,
            chrono::Utc::now(),
        )
        .await
        {
            Ok(true) => tracing::info!("tabela de preços dos modelos atualizada"),
            Ok(false) => {}
            Err(e) => tracing::warn!(erro = %e, "tabela de preços não atualizou; segue a anterior"),
        }
        tokio::select! {
            _ = cancelar.cancelled() => return,
            _ = tokio::time::sleep(std::time::Duration::from_secs(6 * 3600)) => {}
        }
    }
}

/// `GET /api/v1/modelos/precos`: a data e o tamanho da tabela semanal.
pub async fn get_tabela(_quem: crate::identidade::Identidade) -> axum::response::Response {
    use axum::response::IntoResponse;
    let caminho =
        zylos_pensar::precos::caminho(&zylos_pensar::casa_zylos(&crate::bots_api::ambiente));
    match zylos_pensar::precos::ler(&caminho) {
        Some(t) => axum::Json(serde_json::json!({
            "atualizado_em": t.atualizado_em,
            "vencida": t.vencida(chrono::Utc::now()),
            "fonte": t.fonte,
            "modelos": t.modelos.len(),
            "ligada": semanal_ligada(&|k| std::env::var(k).ok()),
        }))
        .into_response(),
        None => (
            axum::http::StatusCode::NOT_FOUND,
            axum::Json(serde_json::json!({
                "detail": "a tabela semanal de preços ainda não foi baixada",
                "ligada": semanal_ligada(&|k| std::env::var(k).ok()),
            })),
        )
            .into_response(),
    }
}

/// Variável com o caminho do arquivo de preços.
pub const PRECOS_ENV: &str = "ZYLOS_PRECOS_FILE";
/// Teto de tamanho do arquivo (uma tabela de preços cabe folgada em 256 KB).
const MAX_BYTES: u64 = 256 * 1024;
/// Acima disto por milhão de tokens o valor é digitação errada, não preço.
const PRECO_MAXIMO: f64 = 100_000.0;
/// Sem preço de cache escrito na tabela, vale entrada × isto (o que a Anthropic cobra):
/// melhor estimar alto do que mostrar barato.
pub const MULTIPLICADOR_CACHE_ESCRITO_PADRAO: f64 = 1.25;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Preco {
    pub entrada_por_milhao_usd: f64,
    pub saida_por_milhao_usd: f64,
    /// Quanto o modo rápido/prioridade multiplica o preço (F37.25). Sem ele, vale
    /// [`MULTIPLICADOR_RAPIDO_PADRAO`]: melhor estimar alto do que mostrar barato.
    #[serde(default)]
    pub multiplicador_rapido: Option<f64>,
    /// Tokens lidos do cache de prompt, por milhão. Sem ele, vale o preço de entrada.
    #[serde(default)]
    pub cache_lido_por_milhao_usd: Option<f64>,
    /// Tokens escritos no cache de prompt, por milhão. Sem ele, vale entrada ×
    /// [`MULTIPLICADOR_CACHE_ESCRITO_PADRAO`].
    #[serde(default)]
    pub cache_escrito_por_milhao_usd: Option<f64>,
}

/// Multiplicador do modo rápido quando a tabela não diz o do modelo.
pub const MULTIPLICADOR_RAPIDO_PADRAO: f64 = 2.0;

impl Preco {
    fn valido(&self) -> bool {
        [self.entrada_por_milhao_usd, self.saida_por_milhao_usd]
            .iter()
            .all(|p| p.is_finite() && (0.0..=PRECO_MAXIMO).contains(p))
            && self
                .multiplicador_rapido
                .is_none_or(|m| m.is_finite() && (1.0..=20.0).contains(&m))
            && [
                self.cache_lido_por_milhao_usd,
                self.cache_escrito_por_milhao_usd,
            ]
            .iter()
            .flatten()
            .all(|p| p.is_finite() && (0.0..=PRECO_MAXIMO).contains(p))
    }
}

#[derive(Debug, Deserialize)]
struct Arquivo {
    modelos: HashMap<String, Preco>,
}

/// Preços carregados. O padrão (vazio) significa "não há preço para nada".
#[derive(Debug, Clone, Default)]
pub struct Precos {
    por_modelo: HashMap<String, Preco>,
}

impl Precos {
    /// Lê o arquivo de `ZYLOS_PRECOS_FILE`; qualquer problema vira aviso no log e tabela vazia
    /// (a Frota segue funcionando, só sem custo).
    pub fn do_ambiente() -> Self {
        let mut base = semanal_ligada(&|k| std::env::var(k).ok())
            .then(|| {
                let casa = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
                zylos_pensar::precos::ler(&zylos_pensar::precos::caminho(&casa))
            })
            .flatten()
            .map(|t| Self::da_tabela_semanal(&t))
            .unwrap_or_default();
        let Some(caminho) = std::env::var(PRECOS_ENV)
            .ok()
            .filter(|c| !c.trim().is_empty())
        else {
            return base;
        };
        match Self::de_arquivo(Path::new(&caminho)) {
            Ok(p) => {
                base.por_modelo.extend(p.por_modelo);
                base
            }
            Err(motivo) => {
                tracing::warn!(motivo = %motivo, "tabela de preços do operador ignorada");
                base
            }
        }
    }

    /// A tabela semanal (F56.14) no formato daqui. Cada modelo entra pelo id da fonte
    /// (`anthropic/claude-x`) e pelo nome sozinho (`claude-x`), que é como o bot o mostra;
    /// dois ids com o mesmo nome sozinho: vale o primeiro em ordem alfabética.
    pub fn da_tabela_semanal(t: &zylos_pensar::precos::TabelaPrecos) -> Self {
        let mut por_modelo = HashMap::new();
        for (id, p) in &t.modelos {
            let preco = Preco {
                entrada_por_milhao_usd: p.entrada_usd_por_milhao,
                saida_por_milhao_usd: p.saida_usd_por_milhao,
                multiplicador_rapido: None,
                cache_lido_por_milhao_usd: None,
                cache_escrito_por_milhao_usd: None,
            };
            if !preco.valido() {
                continue;
            }
            let id = id.trim().to_ascii_lowercase();
            if id.contains('*') {
                continue;
            }
            if let Some(curto) = id.rsplit_once('/').map(|(_, c)| c.to_string()) {
                por_modelo.entry(curto).or_insert(preco);
            }
            por_modelo.insert(id, preco);
        }
        Self { por_modelo }
    }

    pub fn de_arquivo(caminho: &Path) -> Result<Self, String> {
        let meta = std::fs::metadata(caminho).map_err(|e| format!("não abriu: {}", e.kind()))?;
        if meta.len() > MAX_BYTES {
            return Err(format!("arquivo passa de {MAX_BYTES} bytes"));
        }
        let texto =
            std::fs::read_to_string(caminho).map_err(|e| format!("não leu: {}", e.kind()))?;
        Self::de_json(texto.trim_start_matches('\u{feff}'))
    }

    pub fn de_json(texto: &str) -> Result<Self, String> {
        let a: Arquivo = serde_json::from_str(texto).map_err(|e| format!("JSON inválido: {e}"))?;
        let mut por_modelo = HashMap::new();
        for (nome, preco) in a.modelos {
            if preco.valido() {
                // Maiúsculas não diferenciam; duas chaves que só diferem nelas deixariam o preço
                // dependente da ordem do HashMap (muda a cada execução): melhor recusar a tabela.
                let chave = nome.trim().to_ascii_lowercase();
                // Coringa só é permitido no fim da chave; no meio ou começo (exceto "*" sozinho) é erro.
                if chave[..chave.len().saturating_sub(1)].contains('*') {
                    return Err(format!(
                        "coringa \"*\" só é permitido no fim da chave: \"{chave}\""
                    ));
                }
                if por_modelo.insert(chave.clone(), preco).is_some() {
                    return Err(format!(
                        "preço duplicado para \"{chave}\" (maiúsculas não diferenciam)"
                    ));
                }
            } else {
                tracing::warn!(modelo = %nome, "preço inválido ignorado (negativo, infinito ou absurdo)");
            }
        }
        Ok(Self { por_modelo })
    }

    /// Quantos modelos têm preço.
    pub fn len(&self) -> usize {
        self.por_modelo.len()
    }

    pub fn is_empty(&self) -> bool {
        self.por_modelo.is_empty()
    }

    /// O preço de um modelo (`provedor/modelo` vence o nome sozinho), se a tabela tem.
    /// Depois das buscas exatas, tenta chaves com coringa `*` no fim: vence o prefixo mais longo;
    /// no mesmo comprimento, `provedor/modelo` antes de `modelo`.
    pub fn preco(&self, provedor: &str, modelo: &str) -> Option<Preco> {
        let modelo = modelo.trim().to_ascii_lowercase();
        let com_provedor = format!("{}/{modelo}", provedor.trim().to_ascii_lowercase());

        // 1. Busca exata: provedor/modelo, depois modelo sozinho.
        if let Some(p) = self.por_modelo.get(&com_provedor) {
            return Some(*p);
        }
        if let Some(p) = self.por_modelo.get(&modelo) {
            return Some(*p);
        }

        // 2. Busca com coringa de prefixo.
        let mut melhor: Option<(usize, u8, Preco)> = None;

        for (chave, preco) in &self.por_modelo {
            if let Some(prefixo) = chave.strip_suffix('*') {
                let alvo = if com_provedor.starts_with(prefixo) {
                    (prefixo.len(), 1u8) // prioridade maior para provedor/modelo
                } else if modelo.starts_with(prefixo) {
                    (prefixo.len(), 0u8)
                } else {
                    continue;
                };

                let substituir = match melhor {
                    None => true,
                    Some((melhor_len, melhor_pri, _)) => {
                        alvo.0 > melhor_len || (alvo.0 == melhor_len && alvo.1 > melhor_pri)
                    }
                };

                if substituir {
                    melhor = Some((alvo.0, alvo.1, *preco));
                }
            }
        }

        melhor.map(|(_, _, p)| p)
    }

    /// Custo em dólares de uma resposta, ou `None` se o modelo não tem preço na tabela.
    /// Só entrada e saída: tokens de cache contados em `entrada` pagam o preço cheio (estima
    /// alto). Quem tem o uso completo usa [`Precos::custo_usd_uso`].
    pub fn custo_usd(&self, provedor: &str, modelo: &str, entrada: u64, saida: u64) -> Option<f64> {
        // Pelo `preco()`, que resolve coringas; antes só a chave exata valia aqui.
        let p = self.preco(provedor, modelo)?;
        Some(
            (entrada as f64 * p.entrada_por_milhao_usd + saida as f64 * p.saida_por_milhao_usd)
                / 1_000_000.0,
        )
    }

    /// Custo completo de uma resposta: entrada fora do cache, cache lido, cache escrito e
    /// saída, vezes o multiplicador do modo rápido quando a resposta saiu nele.
    pub fn custo_usd_uso(
        &self,
        provedor: &str,
        modelo: &str,
        uso: &zylos_pensar::conversa::UsoConversa,
    ) -> Option<f64> {
        let p = self.preco(provedor, modelo)?;
        let lido = p
            .cache_lido_por_milhao_usd
            .unwrap_or(p.entrada_por_milhao_usd);
        let escrito = p
            .cache_escrito_por_milhao_usd
            .unwrap_or(p.entrada_por_milhao_usd * MULTIPLICADOR_CACHE_ESCRITO_PADRAO);
        let base = (uso.entrada as f64 * p.entrada_por_milhao_usd
            + uso.cache_lido as f64 * lido
            + uso.cache_escrito as f64 * escrito
            + uso.saida as f64 * p.saida_por_milhao_usd)
            / 1_000_000.0;
        if !uso.rapido {
            return Some(base);
        }
        Some(
            base * p
                .multiplicador_rapido
                .unwrap_or(MULTIPLICADOR_RAPIDO_PADRAO),
        )
    }
}

impl Precos {
    /// Como [`Precos::custo_usd`], com o modo rápido (F37.25) multiplicando o preço.
    pub fn custo_usd_modo(
        &self,
        provedor: &str,
        modelo: &str,
        entrada: u64,
        saida: u64,
        rapido: bool,
    ) -> Option<f64> {
        let base = self.custo_usd(provedor, modelo, entrada, saida)?;
        if !rapido {
            return Some(base);
        }
        let m = self
            .preco(provedor, modelo)
            .and_then(|p| p.multiplicador_rapido)
            .unwrap_or(MULTIPLICADOR_RAPIDO_PADRAO);
        Some(base * m)
    }
}

#[cfg(test)]
mod tests {

    #[test]
    fn tabela_semanal_entra_pelo_id_e_pelo_nome_curto() {
        use zylos_pensar::precos as semanal;
        let mut modelos = std::collections::BTreeMap::new();
        modelos.insert(
            "anthropic/claude-x".to_string(),
            semanal::Preco {
                entrada_usd_por_milhao: 3.0,
                saida_usd_por_milhao: 15.0,
            },
        );
        let t = semanal::TabelaPrecos {
            atualizado_em: chrono::Utc::now(),
            fonte: "teste".into(),
            modelos,
        };
        let p = Precos::da_tabela_semanal(&t);
        assert_eq!(
            p.preco("anthropic", "claude-x")
                .unwrap()
                .saida_por_milhao_usd,
            15.0
        );
        assert_eq!(
            p.preco("ghostcli", "Claude-X")
                .unwrap()
                .entrada_por_milhao_usd,
            3.0
        );
        assert!(semanal_ligada(&|_| None));
        assert!(!semanal_ligada(&|_| Some("0".into())));
    }

    use super::*;
    use zylos_pensar::conversa::UsoConversa;

    fn precos_teste(entrada: f64, saida: f64) -> Preco {
        Preco {
            entrada_por_milhao_usd: entrada,
            saida_por_milhao_usd: saida,
            multiplicador_rapido: None,
            cache_lido_por_milhao_usd: None,
            cache_escrito_por_milhao_usd: None,
        }
    }

    fn tabela_coringas() -> Precos {
        let json = r#"{
            "modelos": {
                "claude-opus-*": {"entrada_por_milhao_usd": 15.0, "saida_por_milhao_usd": 75.0},
                "claude-sonnet-*": {"entrada_por_milhao_usd": 3.0, "saida_por_milhao_usd": 15.0},
                "ghostcli/*": {"entrada_por_milhao_usd": 1.0, "saida_por_milhao_usd": 2.0},
                "*": {"entrada_por_milhao_usd": 0.5, "saida_por_milhao_usd": 1.0}
            }
        }"#;
        Precos::de_json(json).expect("tabela válida")
    }

    #[test]
    fn coringa_prefixo_basico() {
        let t = tabela_coringas();
        let p = t.preco("anthropic", "claude-opus-4").unwrap();
        assert_eq!(p, precos_teste(15.0, 75.0));
    }

    #[test]
    fn coringa_prefixo_mais_longo_vence() {
        let json = r#"{
            "modelos": {
                "gpt-*": {"entrada_por_milhao_usd": 1.0, "saida_por_milhao_usd": 2.0},
                "gpt-4-*": {"entrada_por_milhao_usd": 10.0, "saida_por_milhao_usd": 20.0}
            }
        }"#;
        let t = Precos::de_json(json).unwrap();
        let p = t.preco("openai", "gpt-4-turbo").unwrap();
        assert_eq!(p, precos_teste(10.0, 20.0));
    }

    #[test]
    fn exato_vence_coringa() {
        let json = r#"{
            "modelos": {
                "llama-*": {"entrada_por_milhao_usd": 1.0, "saida_por_milhao_usd": 2.0},
                "llama-3": {"entrada_por_milhao_usd": 5.0, "saida_por_milhao_usd": 10.0}
            }
        }"#;
        let t = Precos::de_json(json).unwrap();
        let p = t.preco("meta", "llama-3").unwrap();
        assert_eq!(p, precos_teste(5.0, 10.0));
    }

    #[test]
    fn coringa_estrela_sozinha() {
        let t = tabela_coringas();
        let p = t.preco("desconhecido", "modelo-xpto").unwrap();
        assert_eq!(p, precos_teste(0.5, 1.0));
    }

    #[test]
    fn coringa_no_meio_recusado() {
        let json = r#"{
            "modelos": {
                "gpt-*-turbo": {"entrada_por_milhao_usd": 1.0, "saida_por_milhao_usd": 2.0}
            }
        }"#;
        let err = Precos::de_json(json).unwrap_err();
        assert!(err.contains("só é permitido no fim"));
    }

    #[test]
    fn coringa_provedor_modelo_vence_modelo_mesmo_tamanho() {
        let json = r#"{
            "modelos": {
                "xpto/*": {"entrada_por_milhao_usd": 8.0, "saida_por_milhao_usd": 9.0},
                "abcde*": {"entrada_por_milhao_usd": 1.0, "saida_por_milhao_usd": 2.0}
            }
        }"#;
        let t = Precos::de_json(json).unwrap();
        // "xpto/abcde" tem tamanho 10, prefixo "xpto/" tam 5 bate com "xpto/*"
        // "abcde" tem tamanho 5, prefixo "abcde" tam 5 bate com "abcde*"
        // Ambos prefixos têm tamanho 5, mas xpto/* é provedor/modelo (prioridade maior)
        let p = t.preco("xpto", "abcde").unwrap();
        assert_eq!(p, precos_teste(8.0, 9.0));
    }

    fn tabela() -> Precos {
        Precos::de_json(
            r#"{"modelos":{
                "Modelo-A":{"entrada_por_milhao_usd":3.0,"saida_por_milhao_usd":15.0},
                "prov/modelo-b":{"entrada_por_milhao_usd":1.0,"saida_por_milhao_usd":2.0},
                "modelo-b":{"entrada_por_milhao_usd":9.0,"saida_por_milhao_usd":9.0}
            }}"#,
        )
        .unwrap()
    }

    #[test]
    fn custo_e_entrada_vezes_preco_mais_saida_vezes_preco() {
        // 1000 entrada a US$3/M + 200 saída a US$15/M = 0,003 + 0,003.
        let c = tabela().custo_usd("x", "modelo-a", 1000, 200).unwrap();
        assert!((c - 0.006).abs() < 1e-12, "{c}");
        // Maiúsculas não importam.
        assert!(tabela().custo_usd("x", "MODELO-A", 1, 1).is_some());
    }

    #[test]
    fn provedor_barra_modelo_vence_o_preco_so_do_modelo() {
        let c = tabela()
            .custo_usd("prov", "modelo-b", 1_000_000, 0)
            .unwrap();
        assert!((c - 1.0).abs() < 1e-12, "{c}");
        let c = tabela()
            .custo_usd("outro", "modelo-b", 1_000_000, 0)
            .unwrap();
        assert!((c - 9.0).abs() < 1e-12, "{c}");
    }

    #[test]
    fn sem_preco_nao_ha_custo_nunca_zero() {
        assert_eq!(tabela().custo_usd("x", "desconhecido", 10, 10), None);
        assert_eq!(Precos::default().custo_usd("x", "modelo-a", 10, 10), None);
    }

    #[test]
    fn chaves_que_so_diferem_por_maiusculas_sao_recusadas() {
        let e = Precos::de_json(
            r#"{"modelos":{
                "Modelo-A":{"entrada_por_milhao_usd":1.0,"saida_por_milhao_usd":1.0},
                "modelo-a":{"entrada_por_milhao_usd":9.0,"saida_por_milhao_usd":9.0}
            }}"#,
        )
        .unwrap_err();
        assert!(e.contains("duplicado"), "{e}");
    }

    #[test]
    fn preco_invalido_e_ignorado_e_json_ruim_e_erro() {
        let p = Precos::de_json(
            r#"{"modelos":{
                "neg":{"entrada_por_milhao_usd":-1.0,"saida_por_milhao_usd":1.0},
                "absurdo":{"entrada_por_milhao_usd":1.0,"saida_por_milhao_usd":1e12},
                "ok":{"entrada_por_milhao_usd":0.0,"saida_por_milhao_usd":1.0}
            }}"#,
        )
        .unwrap();
        assert_eq!(p.len(), 1);
        assert!(p.custo_usd("x", "ok", 5, 5).is_some());
        assert!(Precos::de_json("{").is_err());
        assert!(Precos::de_json(r#"{"modelos":{"a":{"entrada_por_milhao_usd":"x"}}}"#).is_err());
    }

    #[test]
    fn arquivo_com_bom_e_arquivo_enorme() {
        let d = tempfile::tempdir().unwrap();
        let bom = d.path().join("bom.json");
        std::fs::write(
            &bom,
            "\u{feff}{\"modelos\":{\"m\":{\"entrada_por_milhao_usd\":1.0,\"saida_por_milhao_usd\":1.0}}}",
        )
        .unwrap();
        assert_eq!(Precos::de_arquivo(&bom).unwrap().len(), 1);
        let grande = d.path().join("grande.json");
        std::fs::write(&grande, vec![b' '; (MAX_BYTES + 1) as usize]).unwrap();
        assert!(Precos::de_arquivo(&grande).is_err());
        assert!(Precos::de_arquivo(&d.path().join("nao-existe.json")).is_err());
    }

    #[test]
    fn modo_rapido_multiplica_o_preco() {
        let t = Precos::de_json(
            r#"{"modelos":{
                "a":{"entrada_por_milhao_usd":1.0,"saida_por_milhao_usd":1.0},
                "b":{"entrada_por_milhao_usd":1.0,"saida_por_milhao_usd":1.0,"multiplicador_rapido":6.0}
            }}"#,
        )
        .unwrap();
        assert_eq!(t.custo_usd_modo("p", "a", 1_000_000, 0, false), Some(1.0));
        assert_eq!(t.custo_usd_modo("p", "a", 1_000_000, 0, true), Some(2.0));
        assert_eq!(t.custo_usd_modo("p", "b", 1_000_000, 0, true), Some(6.0));
        assert_eq!(t.custo_usd_modo("p", "c", 1, 1, true), None);
    }

    fn uso(entrada: u64, saida: u64, lido: u64, escrito: u64, rapido: bool) -> UsoConversa {
        UsoConversa {
            entrada,
            saida,
            cache_lido: lido,
            cache_escrito: escrito,
            rapido,
            ..Default::default()
        }
    }

    const MILHAO: u64 = 1_000_000;

    #[test]
    fn custo_com_cache_explicito_e_com_padroes() {
        let t = Precos::de_json(
            r#"{"modelos":{
                "m":{"entrada_por_milhao_usd":2.0,"saida_por_milhao_usd":4.0,
                     "cache_lido_por_milhao_usd":0.5,"cache_escrito_por_milhao_usd":3.0},
                "n":{"entrada_por_milhao_usd":2.0,"saida_por_milhao_usd":4.0}
            }}"#,
        )
        .unwrap();
        let u = uso(MILHAO, MILHAO, MILHAO, MILHAO, false);
        // 2 + 0,5 + 3 + 4
        assert_eq!(t.custo_usd_uso("p", "m", &u), Some(9.5));
        // Sem preço de cache: lido = entrada (2), escrito = 2 × 1,25 = 2,5.
        assert_eq!(t.custo_usd_uso("p", "n", &u), Some(10.5));
        assert_eq!(t.custo_usd_uso("p", "x", &u), None);
    }

    #[test]
    fn coringa_vale_no_custo() {
        let t = Precos::de_json(
            r#"{"modelos":{"claude-opus-*":{"entrada_por_milhao_usd":5.0,"saida_por_milhao_usd":25.0}}}"#,
        )
        .unwrap();
        assert_eq!(
            t.custo_usd("anthropic", "claude-opus-5-5", MILHAO, 0),
            Some(5.0)
        );
        assert_eq!(
            t.custo_usd_uso("anthropic", "claude-opus-5-5", &uso(0, MILHAO, 0, 0, false)),
            Some(25.0)
        );
        assert_eq!(
            t.custo_usd_modo("anthropic", "claude-opus-5-5", MILHAO, 0, true),
            Some(10.0)
        );
    }

    #[test]
    fn rapido_multiplica_tudo_e_cache_negativo_invalida() {
        let t = Precos::de_json(
            r#"{"modelos":{
                "m":{"entrada_por_milhao_usd":1.0,"saida_por_milhao_usd":1.0,
                     "cache_lido_por_milhao_usd":1.0,"cache_escrito_por_milhao_usd":1.0,
                     "multiplicador_rapido":3.0},
                "ruim":{"entrada_por_milhao_usd":1.0,"saida_por_milhao_usd":1.0,
                        "cache_lido_por_milhao_usd":-0.5}
            }}"#,
        )
        .unwrap();
        assert_eq!(
            t.custo_usd_uso("p", "m", &uso(MILHAO, MILHAO, MILHAO, MILHAO, true)),
            Some(12.0)
        );
        assert_eq!(t.custo_usd("p", "ruim", 1, 1), None);
        assert_eq!(t.len(), 1);
    }
}
