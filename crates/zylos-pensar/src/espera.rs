//! Lógica de espera e classificação de recusas de provedores.

use chrono::{DateTime, Datelike, Local, TimeZone, Timelike, Utc};
use reqwest::header::HeaderMap;
use std::time::Duration;

/// Tipo de recusa devolvida pelo provedor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoRecusa {
    /// Provedor sobrecarregado (529, 503 ou corpo com "overloaded").
    Sobrecarga,
    /// Cota esgotada (402 ou mensagens de cota no corpo).
    CotaEsgotada,
    /// Limite de taxa atingido (429 sem ser sobrecarga nem cota).
    LimiteDeTaxa,
    /// Qualquer outro status.
    Outra,
}

const SETE_DIAS: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// Classifica o tipo de recusa com base no status HTTP e num trecho do corpo.
pub fn classificar(status: u16, trecho: &str) -> TipoRecusa {
    let minusculo = trecho.to_lowercase();

    if status == 529 || status == 503 || minusculo.contains("overloaded") {
        return TipoRecusa::Sobrecarga;
    }

    if status == 402
        || minusculo.contains("insufficient_quota")
        || minusculo.contains("quota exceeded")
        || minusculo.contains("exceeded your current quota")
        || minusculo.contains("usage limit")
        || minusculo.contains("billing")
        || minusculo.contains("credit balance")
        || minusculo.contains("limite de uso")
    {
        return TipoRecusa::CotaEsgotada;
    }

    if status == 429 {
        return TipoRecusa::LimiteDeTaxa;
    }

    TipoRecusa::Outra
}

/// F43.13: a recusa é falta de saldo/crédito na conta do provedor? 401/403 (chave) e 429 de
/// taxa nunca contam; 429 só conta com texto de saldo (o `insufficient_quota` da OpenAI).
pub fn sem_saldo(status: u16, trecho: &str) -> bool {
    if matches!(status, 401 | 403) {
        return false;
    }
    let minusculo = trecho.to_lowercase();
    status == 402
        || [
            "insufficient_quota",
            "credit balance",
            "insufficient balance",
            "insufficient_balance",
            "payment required",
            "saldo insuficiente",
        ]
        .iter()
        .any(|m| minusculo.contains(m))
}

/// Converte uma data HTTP IMF-fixdate para `DateTime<Utc>`.
pub fn data_http(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc2822(s)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

/// Analisa uma duração no formato Go ("1s", "6m0s", "1h2m3s", "250ms", "1.5s", "0.5m").
pub fn duracao_go(s: &str) -> Option<Duration> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }

    let mut total_ms: f64 = 0.0;
    let mut resto = s;

    while !resto.is_empty() {
        let fim_num = resto
            .find(|c: char| !c.is_ascii_digit() && c != '.')
            .unwrap_or(resto.len());

        if fim_num == 0 {
            return None;
        }

        let num_str = &resto[..fim_num];
        let valor: f64 = num_str.parse().ok()?;
        resto = &resto[fim_num..];

        if resto.starts_with("ms") {
            total_ms += valor;
            resto = &resto[2..];
        } else if resto.starts_with('s') {
            total_ms += valor * 1000.0;
            resto = &resto[1..];
        } else if resto.starts_with('m') {
            total_ms += valor * 60_000.0;
            resto = &resto[1..];
        } else if resto.starts_with('h') {
            total_ms += valor * 3_600_000.0;
            resto = &resto[1..];
        } else {
            return None;
        }
    }

    if total_ms < 0.0 {
        Some(Duration::ZERO)
    } else {
        Some(Duration::from_millis(total_ms.round() as u64))
    }
}

fn cabecalho_str<'a>(cab: &'a HeaderMap, nome: &str) -> Option<&'a str> {
    cab.get(nome)?.to_str().ok()
}

fn parse_retry_after(valor: &str, agora: DateTime<Utc>) -> Option<Duration> {
    if let Ok(segs) = valor.parse::<i64>() {
        if segs <= 0 {
            return Some(Duration::ZERO);
        }
        return Some(Duration::from_secs(segs as u64));
    }

    if let Some(data) = data_http(valor) {
        let diff = data.signed_duration_since(agora);
        if diff.num_seconds() <= 0 {
            Some(Duration::ZERO)
        } else {
            Some(diff.to_std().ok()?)
        }
    } else {
        None
    }
}

/// Lê `retry-after-ms` (milissegundos, número decimal como "1500" ou "1500.5").
///
/// Devolve `None` apenas quando o valor não é um número válido (aí quem chama
/// decide se cai em outro cabeçalho); o teto de 7 dias é checado no chamador,
/// igual ao `retry-after`.
fn parse_retry_after_ms(valor: &str) -> Option<f64> {
    let ms = valor.trim().parse::<f64>().ok()?;
    if ms.is_finite() {
        Some(ms)
    } else {
        None
    }
}

fn espera_anthropic(cab: &HeaderMap, agora: DateTime<Utc>) -> Option<Duration> {
    let pares = [
        (
            "anthropic-ratelimit-requests-reset",
            "anthropic-ratelimit-requests-remaining",
        ),
        (
            "anthropic-ratelimit-tokens-reset",
            "anthropic-ratelimit-tokens-remaining",
        ),
        (
            "anthropic-ratelimit-input-tokens-reset",
            "anthropic-ratelimit-input-tokens-remaining",
        ),
        (
            "anthropic-ratelimit-output-tokens-reset",
            "anthropic-ratelimit-output-tokens-remaining",
        ),
    ];

    let mut max_dur = None;

    for (reset, remaining) in pares {
        let restante = cabecalho_str(cab, remaining);
        let conta = matches!(restante, None | Some("0"));

        if !conta {
            continue;
        }

        if let Some(val) = cabecalho_str(cab, reset) {
            if let Ok(dt) = DateTime::parse_from_rfc3339(val) {
                let utc = dt.with_timezone(&Utc);
                let diff = utc.signed_duration_since(agora);
                let dur = if diff.num_seconds() <= 0 {
                    Duration::ZERO
                } else {
                    diff.to_std().ok()?
                };
                max_dur = Some(max_dur.map_or(dur, |m: Duration| m.max(dur)));
            }
        }
    }

    max_dur
}

fn espera_openai(cab: &HeaderMap) -> Option<Duration> {
    let pares = [
        (
            "x-ratelimit-reset-requests",
            "x-ratelimit-remaining-requests",
        ),
        ("x-ratelimit-reset-tokens", "x-ratelimit-remaining-tokens"),
    ];

    let mut max_dur = None;

    for (reset, remaining) in pares {
        let restante = cabecalho_str(cab, remaining);
        let conta = matches!(restante, None | Some("0"));

        if !conta {
            continue;
        }

        if let Some(val) = cabecalho_str(cab, reset) {
            if let Some(dur) = duracao_go(val) {
                max_dur = Some(max_dur.map_or(dur, |m: Duration| m.max(dur)));
            }
        }
    }

    max_dur
}

fn espera_generico(cab: &HeaderMap, agora: DateTime<Utc>) -> Option<Duration> {
    let val = cabecalho_str(cab, "x-ratelimit-reset")?;
    let num: f64 = val.parse().ok()?;

    if num > 1_000_000_000.0 {
        let epoch = Utc.timestamp_opt(num as i64, 0).single()?;
        let diff = epoch.signed_duration_since(agora);
        if diff.num_seconds() <= 0 {
            Some(Duration::ZERO)
        } else {
            diff.to_std().ok()
        }
    } else if num <= 0.0 {
        Some(Duration::ZERO)
    } else {
        Some(Duration::from_secs_f64(num))
    }
}

/// Calcula quanto tempo esperar com base nos cabeçalhos do provedor.
///
/// Considera `retry-after-ms`, `retry-after`, cabeçalhos específicos da Anthropic,
/// OpenAI e genéricos. Devolve o maior valor encontrado no grupo aplicável,
/// limitado a 7 dias.
pub fn espera_do_provedor(cab: &HeaderMap, agora: DateTime<Utc>) -> Option<Duration> {
    // `retry-after-ms` tem prioridade: se é um número válido, decide sozinho.
    if let Some(ms) = cabecalho_str(cab, "retry-after-ms").and_then(parse_retry_after_ms) {
        if ms <= 0.0 {
            return Some(Duration::ZERO);
        }
        let dur = Duration::from_secs_f64(ms / 1000.0);
        return if dur > SETE_DIAS { None } else { Some(dur) };
    }

    if let Some(val) = cabecalho_str(cab, "retry-after") {
        if let Some(dur) = parse_retry_after(val, agora) {
            return if dur > SETE_DIAS { None } else { Some(dur) };
        }
    }

    let b = espera_anthropic(cab, agora);
    let c = espera_openai(cab);
    let d = espera_generico(cab, agora);

    let max_dur = b.iter().chain(c.iter()).chain(d.iter()).copied().max();

    match max_dur {
        Some(dur) if dur > SETE_DIAS => None,
        other => other,
    }
}

/// [`espera_do_provedor`] agora, em segundos inteiros arredondados para cima (o que vai no
/// erro `Recusou`).
pub fn espera_s(cab: &HeaderMap) -> Option<u64> {
    espera_do_provedor(cab, Utc::now()).map(|d| {
        let s = d.as_secs();
        if d.subsec_nanos() > 0 {
            s + 1
        } else {
            s
        }
    })
}

/// Lê `x-should-retry`: `true` ou `false`, em qualquer caixa e com espaços sobrando.
///
/// Qualquer outro valor, ou a ausência do cabeçalho, devolve `None` (indiferença).
pub fn repetir_dito(cab: &HeaderMap) -> Option<bool> {
    let val = cabecalho_str(cab, "x-should-retry")?.trim();
    if val.eq_ignore_ascii_case("true") {
        return Some(true);
    }
    if val.eq_ignore_ascii_case("false") {
        return Some(false);
    }
    None
}

/// Formata o horário local em que a espera termina, para exibição ao usuário.
///
/// Se for no mesmo dia, devolve "HH:MM". Se for em outro dia, "DD/MM HH:MM".
pub fn quando_volta(espera: Duration, agora_local: DateTime<Local>) -> String {
    let volta =
        agora_local + chrono::Duration::from_std(espera).unwrap_or(chrono::Duration::zero());

    if volta.date_naive() == agora_local.date_naive() {
        format!("{:02}:{:02}", volta.hour(), volta.minute())
    } else {
        format!(
            "{:02}/{:02} {:02}:{:02}",
            volta.day(),
            volta.month(),
            volta.hour(),
            volta.minute()
        )
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn sem_saldo_nao_confunde_chave_nem_taxa() {
        assert!(sem_saldo(402, ""));
        assert!(sem_saldo(
            429,
            "You exceeded your current quota: insufficient_quota"
        ));
        assert!(sem_saldo(400, "Your credit balance is too low"));
        assert!(!sem_saldo(429, "rate limit reached"));
        assert!(!sem_saldo(401, "billing"));
        assert!(!sem_saldo(403, "insufficient_quota"));
    }

    use super::*;
    use chrono::{TimeZone, Utc};
    use reqwest::header::{HeaderMap, HeaderName, HeaderValue};

    fn agora_fixo() -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2024, 1, 1, 12, 0, 0).unwrap()
    }

    fn cabecalho(nome: &str, valor: &str) -> HeaderMap {
        let mut cab = HeaderMap::new();
        cab.insert(
            HeaderName::from_bytes(nome.as_bytes()).unwrap(),
            HeaderValue::from_str(valor).unwrap(),
        );
        cab
    }

    fn dois_cabecalhos(nome_a: &str, val_a: &str, nome_b: &str, val_b: &str) -> HeaderMap {
        let mut cab = cabecalho(nome_a, val_a);
        cab.insert(
            HeaderName::from_bytes(nome_b.as_bytes()).unwrap(),
            HeaderValue::from_str(val_b).unwrap(),
        );
        cab
    }

    #[test]
    fn retry_after_ms_tem_prioridade() {
        let cab = cabecalho("retry-after-ms", "1500");
        assert_eq!(
            espera_do_provedor(&cab, agora_fixo()),
            Some(Duration::from_millis(1500))
        );

        // Valor negativo vale como "já pode tentar".
        let neg = cabecalho("retry-after-ms", "-5");
        assert_eq!(espera_do_provedor(&neg, agora_fixo()), Some(Duration::ZERO));
    }

    #[test]
    fn retry_after_ms_invalido_cai_no_retry_after() {
        let cab = dois_cabecalhos("retry-after-ms", "abc", "retry-after", "30");
        assert_eq!(
            espera_do_provedor(&cab, agora_fixo()),
            Some(Duration::from_secs(30))
        );
    }

    #[test]
    fn espera_s_arredonda_cima_milissegundos() {
        let cab = cabecalho("retry-after-ms", "1500");
        assert_eq!(espera_s(&cab), Some(2));
    }

    #[test]
    fn repetir_dito_le_o_cabecalho() {
        assert_eq!(
            repetir_dito(&cabecalho("x-should-retry", "true")),
            Some(true)
        );
        assert_eq!(
            repetir_dito(&cabecalho("x-should-retry", "FALSE")),
            Some(false)
        );
        assert_eq!(
            repetir_dito(&cabecalho("x-should-retry", " true ")),
            Some(true)
        );
        assert_eq!(repetir_dito(&cabecalho("x-should-retry", "talvez")), None);
        assert_eq!(repetir_dito(&HeaderMap::new()), None);
    }

    #[test]
    fn retry_after_em_segundos() {
        let cab = cabecalho("retry-after", "30");
        let dur = espera_do_provedor(&cab, agora_fixo()).unwrap();
        assert_eq!(dur, Duration::from_secs(30));
    }

    #[test]
    fn retry_after_em_data_http() {
        let cab = cabecalho("retry-after", "Mon, 01 Jan 2024 12:05:00 GMT");
        let dur = espera_do_provedor(&cab, agora_fixo()).unwrap();
        assert_eq!(dur, Duration::from_secs(300));
    }

    #[test]
    fn retry_after_no_passado_e_zero() {
        let cab = cabecalho("retry-after", "Mon, 01 Jan 2024 11:00:00 GMT");
        let dur = espera_do_provedor(&cab, agora_fixo()).unwrap();
        assert_eq!(dur, Duration::ZERO);
    }

    #[test]
    fn anthropic_reset_so_conta_se_acabou() {
        let mut cab = HeaderMap::new();
        cab.insert(
            "anthropic-ratelimit-requests-reset",
            HeaderValue::from_static("2024-01-01T12:05:00Z"),
        );
        cab.insert(
            "anthropic-ratelimit-requests-remaining",
            HeaderValue::from_static("5"),
        );
        cab.insert(
            "anthropic-ratelimit-tokens-reset",
            HeaderValue::from_static("2024-01-01T12:10:00Z"),
        );
        cab.insert(
            "anthropic-ratelimit-tokens-remaining",
            HeaderValue::from_static("0"),
        );

        let dur = espera_do_provedor(&cab, agora_fixo()).unwrap();
        // Só tokens conta (remaining=0), requests ignora (remaining=5)
        assert_eq!(dur, Duration::from_secs(600));
    }

    #[test]
    fn openai_duracao_go() {
        assert_eq!(duracao_go("1s"), Some(Duration::from_secs(1)));
        assert_eq!(duracao_go("6m0s"), Some(Duration::from_secs(360)));
        assert_eq!(
            duracao_go("1h2m3s"),
            Some(Duration::from_secs(3600 + 120 + 3))
        );
        assert_eq!(duracao_go("250ms"), Some(Duration::from_millis(250)));
        assert_eq!(duracao_go("1.5s"), Some(Duration::from_millis(1500)));
        assert_eq!(duracao_go("0.5m"), Some(Duration::from_secs(30)));
        assert_eq!(duracao_go("lixo"), None);
        assert_eq!(duracao_go(""), None);
        assert_eq!(duracao_go("10x"), None);
    }

    #[test]
    fn pega_o_maior_reset() {
        let mut cab = HeaderMap::new();
        cab.insert(
            "anthropic-ratelimit-requests-reset",
            HeaderValue::from_static("2024-01-01T12:01:00Z"),
        );
        cab.insert("x-ratelimit-reset-tokens", HeaderValue::from_static("5m0s"));

        let dur = espera_do_provedor(&cab, agora_fixo()).unwrap();
        // 5 minutos (OpenAI) > 1 minuto (Anthropic)
        assert_eq!(dur, Duration::from_secs(300));
    }

    #[test]
    fn ignora_reset_absurdo() {
        let cab = cabecalho("retry-after", "700000");
        let res = espera_do_provedor(&cab, agora_fixo());
        assert_eq!(res, None);
    }

    #[test]
    fn x_ratelimit_reset_epoch_e_delta() {
        // Epoch: 1704110700 = 2024-01-01T12:05:00Z → 300 segundos depois de agora
        let cab_epoch = cabecalho("x-ratelimit-reset", "1704110700");
        let dur_epoch = espera_do_provedor(&cab_epoch, agora_fixo()).unwrap();
        assert_eq!(dur_epoch, Duration::from_secs(300));

        // Delta: 45 segundos de espera direta
        let cab_delta = cabecalho("x-ratelimit-reset", "45");
        let dur_delta = espera_do_provedor(&cab_delta, agora_fixo()).unwrap();
        assert_eq!(dur_delta, Duration::from_secs(45));
    }

    #[test]
    fn classifica_sobrecarga_cota_e_taxa() {
        assert_eq!(classificar(529, ""), TipoRecusa::Sobrecarga);
        assert_eq!(classificar(503, ""), TipoRecusa::Sobrecarga);
        assert_eq!(classificar(200, "overloaded"), TipoRecusa::Sobrecarga);

        assert_eq!(classificar(402, ""), TipoRecusa::CotaEsgotada);
        assert_eq!(
            classificar(200, "insufficient_quota"),
            TipoRecusa::CotaEsgotada
        );
        assert_eq!(classificar(200, "quota exceeded"), TipoRecusa::CotaEsgotada);
        assert_eq!(
            classificar(200, "exceeded your current quota"),
            TipoRecusa::CotaEsgotada
        );
        assert_eq!(classificar(200, "usage limit"), TipoRecusa::CotaEsgotada);
        assert_eq!(classificar(200, "billing error"), TipoRecusa::CotaEsgotada);
        assert_eq!(
            classificar(200, "credit balance low"),
            TipoRecusa::CotaEsgotada
        );
        assert_eq!(classificar(200, "limite de uso"), TipoRecusa::CotaEsgotada);

        assert_eq!(classificar(429, ""), TipoRecusa::LimiteDeTaxa);
        assert_eq!(classificar(429, "rate limited"), TipoRecusa::LimiteDeTaxa);

        assert_eq!(classificar(500, ""), TipoRecusa::Outra);
        assert_eq!(classificar(200, "ok"), TipoRecusa::Outra);
    }

    #[test]
    fn quando_volta_formata_hoje_e_outro_dia() {
        let agora = Local.with_ymd_and_hms(2024, 1, 1, 14, 30, 0).unwrap();

        let mesma_hora = quando_volta(Duration::from_secs(600), agora);
        assert_eq!(mesma_hora, "14:40");

        let outro_dia = quando_volta(Duration::from_secs(24 * 3600), agora);
        assert_eq!(outro_dia, "02/01 14:30");
    }
}
