//! 63.18 — Aviso quando uma verificação para de rodar.
//!
//! Toda verificação grava um marcador com a hora e o estado ([`gravar`]). O sentinela só
//! aceita "verde" se o marcador existe, é recente e diz que verificou de verdade
//! ([`checar`]). Marcador ausente, ilegível ou velho alerta (a verificação parou); marcador
//! novo dizendo "não consegui verificar" também alerta, porque silêncio não é sucesso.

use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::{HealthCheck, Severity};

/// O que a verificação conseguiu fazer na última vez.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "estado", rename_all = "snake_case")]
pub enum Estado {
    /// Rodou de verdade; `ok` diz se passou.
    Verificou { ok: bool },
    /// Não conseguiu verificar (sem rede, sem permissão, ferramenta faltando...).
    NaoVerificou { motivo: String },
}

/// O marcador gravado por uma verificação.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Marcador {
    pub verificacao: String,
    pub quando: DateTime<Utc>,
    #[serde(flatten)]
    pub estado: Estado,
}

/// Caminho do marcador de `verificacao` dentro de `pasta`. O nome só aceita letras,
/// dígitos, `-` e `_`, para não escapar da pasta.
pub fn caminho(pasta: &Path, verificacao: &str) -> Result<PathBuf, String> {
    if verificacao.is_empty()
        || !verificacao
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(format!("nome de verificação inválido: {verificacao:?}"));
    }
    Ok(pasta.join(format!("{verificacao}.json")))
}

/// Grava o marcador agora (arquivo temporário + renomear, para nunca deixar meio arquivo).
pub fn gravar(pasta: &Path, verificacao: &str, estado: Estado) -> Result<(), String> {
    let destino = caminho(pasta, verificacao)?;
    std::fs::create_dir_all(pasta).map_err(|e| e.to_string())?;
    let m = Marcador {
        verificacao: verificacao.to_string(),
        quando: Utc::now(),
        estado,
    };
    // Temporário próprio de cada gravação: duas gravações juntas nunca dividem o mesmo.
    let unico = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let tmp = destino.with_extension(format!("json.{}.{unico}.tmp", std::process::id()));
    let corpo = serde_json::to_vec(&m).map_err(|e| e.to_string())?;
    std::fs::write(&tmp, corpo).map_err(|e| e.to_string())?;
    std::fs::rename(&tmp, &destino).map_err(|e| e.to_string())
}

/// Lê o marcador e decide. `agora` vem de fora para dar para testar.
pub fn checar(
    pasta: &Path,
    verificacao: &str,
    idade_maxima: Duration,
    agora: DateTime<Utc>,
) -> HealthCheck {
    let critico = |razao: &str, detalhe: String| {
        HealthCheck::new(
            "marcador_verificacao",
            verificacao,
            Severity::Critical,
            razao,
            Some(detalhe),
            0,
        )
    };
    let arq = match caminho(pasta, verificacao) {
        Ok(a) => a,
        Err(e) => return critico("nome_invalido", e),
    };
    let bruto = match std::fs::read(&arq) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return critico(
                "marcador_ausente",
                "a verificação nunca gravou marcador (ou parou antes)".into(),
            )
        }
        Err(e) => return critico("marcador_ilegivel", e.to_string()),
    };
    let m: Marcador = match serde_json::from_slice(&bruto) {
        Ok(m) => m,
        Err(e) => return critico("marcador_ilegivel", e.to_string()),
    };
    if m.verificacao != verificacao {
        return critico(
            "marcador_de_outra_verificacao",
            format!("o arquivo diz {:?}", m.verificacao),
        );
    }
    let idade = agora.signed_duration_since(m.quando);
    let max = chrono::Duration::from_std(idade_maxima).unwrap_or(chrono::Duration::MAX);
    if idade > max {
        return critico(
            "verificacao_parou",
            format!(
                "último marcador há {} min (limite {} min)",
                idade.num_minutes(),
                max.num_minutes()
            ),
        );
    }
    if idade < -chrono::Duration::minutes(5) {
        return critico(
            "marcador_no_futuro",
            "o relógio de quem gravou está adiantado; não dá para confiar na hora".into(),
        );
    }
    match m.estado {
        Estado::Verificou { ok: true } => HealthCheck::new(
            "marcador_verificacao",
            verificacao,
            Severity::Healthy,
            "verificou",
            None,
            0,
        ),
        Estado::Verificou { ok: false } => {
            critico("verificacao_falhou", "a última rodada reprovou".into())
        }
        Estado::NaoVerificou { motivo } => HealthCheck::new(
            "marcador_verificacao",
            verificacao,
            Severity::Warning,
            "nao_verificou",
            Some(motivo),
            0,
        ),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    const HORA: Duration = Duration::from_secs(3600);

    #[test]
    fn verde_so_com_marcador_recente_que_verificou() {
        let d = tempfile::tempdir().unwrap();
        let p = d.path();
        assert_eq!(
            checar(p, "guardas", HORA, Utc::now()).reason,
            "marcador_ausente"
        );

        gravar(p, "guardas", Estado::Verificou { ok: true }).unwrap();
        assert_eq!(
            checar(p, "guardas", HORA, Utc::now()).severity,
            Severity::Healthy
        );
        let depois = Utc::now() + chrono::Duration::hours(2);
        let c = checar(p, "guardas", HORA, depois);
        assert_eq!(
            (c.severity, c.reason.as_str()),
            (Severity::Critical, "verificacao_parou")
        );

        gravar(
            p,
            "guardas",
            Estado::NaoVerificou {
                motivo: "sem rede".into(),
            },
        )
        .unwrap();
        let c = checar(p, "guardas", HORA, Utc::now());
        assert_eq!(
            (c.severity, c.reason.as_str()),
            (Severity::Warning, "nao_verificou")
        );

        gravar(p, "guardas", Estado::Verificou { ok: false }).unwrap();
        assert_eq!(
            checar(p, "guardas", HORA, Utc::now()).reason,
            "verificacao_falhou"
        );
    }

    #[test]
    fn marcador_estragado_ou_nome_estranho_alerta() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("x.json"), "meio arqu").unwrap();
        assert_eq!(
            checar(d.path(), "x", HORA, Utc::now()).reason,
            "marcador_ilegivel"
        );
        assert!(gravar(d.path(), "../fora", Estado::Verificou { ok: true }).is_err());
        assert_eq!(
            checar(d.path(), "../fora", HORA, Utc::now()).reason,
            "nome_invalido"
        );
    }
}
