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

/// Unidade de tempo escrita por extenso ou abreviada ("2 hours", "30 min", "5m30s", "3 dias").
fn unidade(u: &str) -> Option<u64> {
    let u = u.trim_end_matches(['.', ',', ')', ';', ':']);
    match u {
        "ms" => Some(0),
        "s" | "sec" | "secs" | "second" | "seconds" | "seg" | "segundo" | "segundos" => Some(1),
        "m" | "min" | "mins" | "minute" | "minutes" | "minuto" | "minutos" => Some(60),
        "h" | "hr" | "hrs" | "hour" | "hours" | "hora" | "horas" => Some(3600),
        "d" | "day" | "days" | "dia" | "dias" => Some(86_400),
        _ => None,
    }
}

/// Soma "2 hours 30 minutes", "1h 5m", "5m30s" a partir das palavras dadas; para na primeira
/// palavra que não for número+unidade (ou "and"/"e").
fn soma_duracoes(palavras: &[&str]) -> Option<Duration> {
    let mut total = 0f64;
    let mut achou = false;
    let mut i = 0;
    while i < palavras.len() {
        let p = palavras[i].trim_end_matches([',', '.', ')', ';']);
        if achou && (p == "and" || p == "e") {
            i += 1;
            continue;
        }
        // relógio de contagem: "0:59:30" (com só dois campos não dá para saber a unidade)
        if let [h, m, s] = p.split(':').collect::<Vec<_>>()[..] {
            if let (Ok(h), Ok(m), Ok(s)) = (h.parse::<u32>(), m.parse::<u32>(), s.parse::<u32>()) {
                total += f64::from(h) * 3600.0 + f64::from(m) * 60.0 + f64::from(s);
                achou = true;
            }
            break;
        }
        // número sozinho seguido da unidade na próxima palavra
        if let Ok(n) = p.parse::<f64>() {
            match palavras.get(i + 1).and_then(|u| unidade(u)) {
                Some(mult) => {
                    total += n * mult as f64;
                    achou = true;
                    i += 2;
                    continue;
                }
                None => break,
            }
        }
        // grudado: "5m30s", "2h", "90s"
        match duracao_go(p).or_else(|| {
            let fim = p.find(|c: char| !c.is_ascii_digit() && c != '.')?;
            let n: f64 = p[..fim].parse().ok()?;
            Some(Duration::from_secs_f64(n * unidade(&p[fim..])? as f64))
        }) {
            Some(d) if p.starts_with(|c: char| c.is_ascii_digit()) => {
                total += d.as_secs_f64();
                achou = true;
                i += 1;
            }
            _ => break,
        }
    }
    achou.then(|| Duration::from_secs_f64(total))
}

/// Hora do relógio ("3am", "3:30 pm", "15:00", "15h") → (hora, minuto).
fn hora_do_relogio(p: &str, prox: Option<&str>) -> Option<(u32, u32)> {
    let p = p.trim_end_matches([',', '.', ')', ';']);
    let (corpo, sufixo) = if let Some(c) = p.strip_suffix("am") {
        (c, Some(false))
    } else if let Some(c) = p.strip_suffix("pm") {
        (c, Some(true))
    } else {
        let s = prox.map(|x| x.trim_end_matches([',', '.', ')', ';']));
        match s {
            Some("am") | Some("a.m") => (p, Some(false)),
            Some("pm") | Some("p.m") => (p, Some(true)),
            _ => (p.strip_suffix('h').unwrap_or(p), None),
        }
    };
    let (h, m) = match corpo.split_once(':') {
        Some((h, m)) => (h.parse::<u32>().ok()?, m.get(..2)?.parse::<u32>().ok()?),
        None => (corpo.parse::<u32>().ok()?, 0),
    };
    // Sem am/pm nem ":", um número solto não é hora ("resets 3" é ambíguo demais).
    if sufixo.is_none() && !corpo.contains(':') && !p.ends_with('h') {
        return None;
    }
    let h = match sufixo {
        Some(pm) if (1..=12).contains(&h) => (h % 12) + if pm { 12 } else { 0 },
        Some(_) => return None,
        None => h,
    };
    (h < 24 && m < 60).then_some((h, m))
}

/// Mês por extenso ou abreviado, em inglês ou português ("dec", "december", "dez") → 1..=12.
fn mes(p: &str) -> Option<u32> {
    const MESES: [&[&str]; 12] = [
        &["jan", "january", "janeiro"],
        &["feb", "february", "fev", "fevereiro"],
        &["mar", "march", "março"],
        &["apr", "april", "abr", "abril"],
        &["may", "mai", "maio"],
        &["jun", "june", "junho"],
        &["jul", "july", "julho"],
        &["aug", "august", "ago", "agosto"],
        &["sep", "sept", "september", "set", "setembro"],
        &["oct", "october", "out", "outubro"],
        &["nov", "november", "novembro"],
        &["dec", "december", "dez", "dezembro"],
    ];
    let p = p.trim_end_matches(['.', ',']);
    (1..)
        .zip(MESES)
        .find_map(|(n, nomes)| nomes.contains(&p).then_some(n))
}

/// A espera até `dia/mes h:m` no fuso de `agora`: a data deste ano ou, se já passou há mais de
/// um dia, a do ano que vem.
fn ate_a_data<Tz: TimeZone>(
    agora: DateTime<Tz>,
    (mes, dia): (u32, u32),
    (h, m): (u32, u32),
) -> Option<Duration> {
    [agora.year(), agora.year() + 1]
        .into_iter()
        .find_map(|ano| {
            let alvo = chrono::NaiveDate::from_ymd_opt(ano, mes, dia)?.and_hms_opt(h, m, 0)?;
            let alvo = agora.timezone().from_local_datetime(&alvo).earliest()?;
            let falta = alvo.signed_duration_since(&agora);
            (falta > -chrono::Duration::days(1)).then(|| falta.to_std().unwrap_or(Duration::ZERO))
        })
}

/// Lê, no texto de erro de um provedor ou de uma CLI, quando a cota volta.
///
/// Entende: data ISO com fuso ("2026-12-16T15:00:00Z", "+03:00"), "try again in 2 hours",
/// "retry after 30 seconds", "tente novamente em 5 minutos", "in 5m30s" e "resets 3am" /
/// "resets at 15:30 (UTC)", "resets Dec 26 at 10am", "Please wait 4182 seconds", "in 0:59:30",
/// o `"retryDelay": "36s"` do Gemini e o "usage limit reached|1798041600" (segundos desde 1970)
/// do Claude Code. Hora sem data cai no próximo horário igual; sem fuso, ou com um
/// fuso por nome (ex. `America/Sao_Paulo`), vale o horário local da máquina, que é onde a CLI
/// escreveu. Acima de 7 dias devolve `None` (é mais provável ter lido errado).
pub fn espera_do_texto(texto: &str, agora: DateTime<Utc>) -> Option<Duration> {
    let minusculo = texto.to_lowercase();
    let palavras: Vec<&str> = minusculo
        .split(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == '(')
        .filter(|p| !p.is_empty())
        .collect();
    let limite = |d: Duration| (d <= SETE_DIAS).then_some(d);

    // 1. Data e hora ISO com fuso.
    for p in &palavras {
        let p = p.trim_end_matches([',', '.', ')', ';', '"']);
        if let Ok(dt) = DateTime::parse_from_rfc3339(&p.to_uppercase()) {
            let diff = dt.with_timezone(&Utc).signed_duration_since(agora);
            return limite(diff.to_std().unwrap_or(Duration::ZERO));
        }
    }

    // "limit reached|<segundos desde 1970>".
    for p in &palavras {
        let Some((_, n)) = p.split_once("reached|") else {
            continue;
        };
        let digitos = n.split(|c: char| !c.is_ascii_digit()).next().unwrap_or("");
        if digitos.len() != 10 {
            continue;
        }
        let Ok(segundos) = digitos.parse() else {
            continue;
        };
        let Some(dt) = Utc.timestamp_opt(segundos, 0).single() else {
            continue;
        };
        let diff = dt.signed_duration_since(agora);
        return limite(diff.to_std().unwrap_or(Duration::ZERO));
    }

    // 2. Duração relativa depois de "in", "after", "em", "daqui a", "wait".
    for (i, p) in palavras.iter().enumerate() {
        let gatilho = matches!(
            *p,
            "in" | "after" | "em" | "após" | "apos" | "within" | "wait" | "aguarde"
        ) || (*p == "a" && i > 0 && palavras[i - 1] == "daqui")
            || p.ends_with("retry_after")
            || *p == "retry-after:"
            || p.trim_end_matches(':').ends_with("retrydelay");
        if gatilho {
            // Em JSON o ":" pode vir sozinho entre a chave e o valor.
            let valor = i + 1 + usize::from(palavras.get(i + 1) == Some(&":"));
            if let Some(d) = palavras.get(valor..).and_then(soma_duracoes) {
                return limite(d);
            }
            // "retry after 30" sem unidade = segundos.
            if matches!(*p, "after" | "retry-after:") || p.ends_with("retry_after") {
                // Em JSON o ":" pode vir sozinho entre a chave e o número.
                let num = palavras[i + 1..palavras.len().min(i + 3)]
                    .iter()
                    .find_map(|x| {
                        let x = x.trim_matches([':', '=', ',', '.', ')', ';', '}']);
                        (!x.is_empty()).then(|| x.parse::<u64>().ok())
                    });
                if let Some(Some(n)) = num {
                    return limite(Duration::from_secs(n));
                }
            }
        }
    }

    // 3. Hora do relógio depois de "resets", "reset", "until", "volta", "às".
    for (i, p) in palavras.iter().enumerate() {
        if !matches!(
            *p,
            "resets" | "reset" | "reset:" | "until" | "at" | "volta" | "às" | "as" | "renova"
        ) {
            continue;
        }
        let mut j = i + 1;
        if matches!(palavras.get(j), Some(&"at") | Some(&"às")) {
            j += 1;
        }
        let Some(&alvo) = palavras.get(j) else {
            continue;
        };
        // "resets Dec 26 at 10am": a data antes da hora.
        let data = mes(alvo).and_then(|mes| {
            let dia = palavras.get(j + 1)?.trim_end_matches([',', '.']);
            let dia = dia.trim_end_matches(char::is_alphabetic).parse().ok()?;
            Some((mes, dia))
        });
        if data.is_some() {
            j += 2;
            if matches!(palavras.get(j), Some(&"at") | Some(&"às")) {
                j += 1;
            }
        }
        let hora = palavras
            .get(j)
            .and_then(|p| hora_do_relogio(p, palavras.get(j + 1).copied()));
        let Some((h, m)) = hora else {
            continue;
        };
        let utc = palavras[j..palavras.len().min(j + 4)]
            .iter()
            .any(|x| matches!(x.trim_end_matches([')', ',', '.']), "utc" | "gmt" | "z"));
        let local = agora.with_timezone(&Local);
        let espera = match (data, utc) {
            (Some(d), true) => ate_a_data(agora, d, (h, m)),
            (Some(d), false) => ate_a_data(local, d, (h, m)),
            (None, true) => proxima(agora, h, m),
            (None, false) => proxima(local, h, m),
        };
        if let Some(d) = espera {
            return limite(d);
        }
    }
    None
}

/// Tempo até o próximo `h:m` no fuso de `agora` (hoje se ainda não passou, senão amanhã).
fn proxima<Tz: TimeZone>(agora: DateTime<Tz>, h: u32, m: u32) -> Option<Duration> {
    let hoje = agora.date_naive().and_hms_opt(h, m, 0)?;
    let mut alvo = agora.timezone().from_local_datetime(&hoje).earliest()?;
    if alvo <= agora {
        let amanha = hoje + chrono::Duration::days(1);
        alvo = agora.timezone().from_local_datetime(&amanha).earliest()?;
    }
    alvo.signed_duration_since(agora).to_std().ok()
}

/// A espera, em segundos inteiros arredondados para cima: cabeçalhos primeiro e, sem eles, o
/// texto do corpo ([`espera_do_texto`]), só quando a recusa é de cota, taxa ou sobrecarga (um
/// 400 com "at 3pm" no texto não vira espera).
pub fn espera_s_com_texto(cab: &HeaderMap, status: u16, texto: &str) -> Option<u64> {
    espera_s(cab).or_else(|| {
        if classificar(status, texto) == TipoRecusa::Outra {
            return None;
        }
        espera_do_texto(texto, Utc::now()).map(|d| d.as_secs_f64().ceil() as u64)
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
    #[test]
    fn texto_relativo_em_ingles_e_portugues() {
        let a = agora_fixo();
        let t = |s: &str| espera_do_texto(s, a).map(|d| d.as_secs());
        assert_eq!(
            t("Rate limit reached. Please try again in 2 hours."),
            Some(7200)
        );
        assert_eq!(t("try again in 1 hour 30 minutes"), Some(5400));
        assert_eq!(t("Please try again in 5m30s."), Some(330));
        assert_eq!(t("Please try again in 20.5s"), Some(20));
        assert_eq!(t("retry after 45 seconds"), Some(45));
        assert_eq!(t(r#"{"error":{"retry_after": 12}}"#), Some(12));
        assert_eq!(
            t("Limite atingido, tente novamente em 30 minutos"),
            Some(1800)
        );
        assert_eq!(t("volte daqui a 3 horas"), Some(10800));
    }

    #[test]
    fn texto_com_data_iso_e_hora_utc() {
        let a = agora_fixo(); // 2024-01-01 12:00 UTC
        let t = |s: &str| espera_do_texto(s, a).map(|d| d.as_secs());
        assert_eq!(t("quota resets at 2024-01-01T15:00:00Z."), Some(3 * 3600));
        assert_eq!(t("reset: 2024-01-01T15:00:00+03:00"), Some(0));
        assert_eq!(t("Usage limit reached, resets 3pm (UTC)"), Some(3 * 3600));
        assert_eq!(t("limit resets at 11:30 UTC"), Some(23 * 3600 + 1800));
        assert_eq!(t("resets 12am utc"), Some(12 * 3600));
    }

    /// Aceite de 23/12. Formatos vistos nos provedores: `retryDelay` (Gemini, `RetryInfo`),
    /// `reached|<epoch>` e data com hora (Claude Code), "Please wait N seconds" (GitHub Models).
    /// O relógio `0:59:30` não foi visto em nenhum, mas só pode querer dizer uma coisa.
    #[test]
    fn texto_nos_formatos_dos_provedores() {
        let a = Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap();
        let t = |s: &str| espera_do_texto(s, a).map(|d| d.as_secs());
        assert_eq!(
            t(r#"{"@type": "RetryInfo", "retryDelay": "36s"}"#),
            Some(36)
        );
        assert_eq!(t(r#"{"retryDelay":"36s"}"#), Some(36));
        assert_eq!(
            t("Claude AI usage limit reached|1798041600"),
            Some(4 * 3600)
        );
        assert_eq!(
            t("Rate limit exceeded. Please wait 4182 seconds before retrying."),
            Some(4182)
        );
        assert_eq!(t("Try again in 0:59:30"), Some(3570));
        assert_eq!(t("resets Dec 26 at 10am (UTC)"), Some(70 * 3600));
        assert_eq!(t("resets Dec 26, 10am (UTC)"), Some(70 * 3600));
        // A data já passou hoje: a cota voltou. Longe demais: leitura duvidosa.
        assert_eq!(t("resets Dec 23 at 9am (UTC)"), Some(0));
        assert_eq!(t("resets Jan 20 at 10am (UTC)"), None);
        let virada = Utc.with_ymd_and_hms(2026, 12, 30, 12, 0, 0).unwrap();
        let d = espera_do_texto("resets Jan 2 at 12pm UTC", virada);
        assert_eq!(d.map(|d| d.as_secs()), Some(3 * 24 * 3600));
    }

    #[test]
    fn texto_sem_fuso_usa_a_hora_local() {
        let a = agora_fixo();
        let local = a.with_timezone(&Local);
        let esperado = proxima(local, 3, 0).unwrap().as_secs();
        let lido = espera_do_texto("5-hour limit reached ∙ resets 3am (America/Sao_Paulo)", a);
        assert_eq!(lido.map(|d| d.as_secs()), Some(esperado));
        assert!(esperado <= 24 * 3600);
    }

    #[test]
    fn texto_sem_espera_ou_absurdo_e_none() {
        let a = agora_fixo();
        assert_eq!(espera_do_texto("internal server error", a), None);
        assert_eq!(espera_do_texto("found 3 errors in 2 files", a), None);
        assert_eq!(espera_do_texto("try again in 30 days", a), None);
        assert_eq!(espera_do_texto("resets 3", a), None);
        assert_eq!(espera_do_texto("at 25:00 utc", a), None);
    }

    #[test]
    fn cabecalho_ganha_do_texto() {
        let cab = cabecalho("retry-after", "7");
        assert_eq!(
            espera_s_com_texto(&cab, 429, "try again in 2 hours"),
            Some(7)
        );
        let vazio = HeaderMap::new();
        assert_eq!(
            espera_s_com_texto(&vazio, 429, "try again in 2 hours"),
            Some(7200)
        );
        assert_eq!(
            espera_s_com_texto(&vazio, 400, "try again in 2 hours"),
            None
        );
    }
}
