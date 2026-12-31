use chrono::{NaiveDate, NaiveDateTime, NaiveTime};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Recibo {
    pub numero: String,
    pub quando: NaiveDateTime,
    pub identificador: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ErroRecibo {
    #[error("o recibo é de {quando}, antes da conferência: parece ser de outra petição")]
    Anterior { quando: String },
    #[error("o texto do recibo está vazio")]
    SemTexto,
    #[error("o texto não parece ser um recibo de protocolo")]
    NaoEProtocolo,
    #[error("não foi encontrado o número do processo no recibo")]
    SemNumero,
    #[error("o recibo é de outro processo: {lido}")]
    OutroProcesso { lido: String },
    #[error("não foi encontrada a data e a hora do protocolo no recibo")]
    SemData,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case", tag = "situacao")]
pub enum ContraPrazo {
    NoPrazo { folga_minutos: i64 },
    ForaDoPrazo { atraso_minutos: i64 },
    SemPrazo,
}

static RE_DATA: OnceLock<Option<Regex>> = OnceLock::new();
fn re_data() -> Option<&'static Regex> {
    RE_DATA
        .get_or_init(|| Regex::new(r"(\d{1,2})/(\d{1,2})/(\d{4})").ok())
        .as_ref()
}

static RE_HORA: OnceLock<Option<Regex>> = OnceLock::new();
fn re_hora() -> Option<&'static Regex> {
    RE_HORA
        .get_or_init(|| {
            Regex::new(r"(\d{1,2}):(\d{2})(?::(\d{2}))?|(\d{1,2})h(\d{2})(?:min(\d{2})s?)?").ok()
        })
        .as_ref()
}

static RE_ROTULO_BOM: OnceLock<Option<Regex>> = OnceLock::new();
fn re_rotulo_bom() -> Option<&'static Regex> {
    RE_ROTULO_BOM
        .get_or_init(|| {
            Regex::new(
                r"data(?: e hora)? d[oa] (?:protocolo|juntada|recebimento|envio)|hora do protocolo|(?:protocolad|juntad|recebid|enviad|assinad)[oa] (?:em|as)",
            )
            .ok()
        })
        .as_ref()
}

static RE_ROTULO_RUIM: OnceLock<Option<Regex>> = OnceLock::new();
fn re_rotulo_ruim() -> Option<&'static Regex> {
    RE_ROTULO_RUIM
        .get_or_init(|| {
            Regex::new(
                r"(?:impress|gerad|emitid|distribuid|ajuizad|consultad)[oa] em|consulta em|ajuizamento|distribuicao|data da (?:impressao|consulta|distribuicao)",
            )
            .ok()
        })
        .as_ref()
}

static RE_IDENTIFICADOR: OnceLock<Option<Regex>> = OnceLock::new();
fn re_identificador() -> Option<&'static Regex> {
    RE_IDENTIFICADOR
        .get_or_init(|| {
            Regex::new(
                r"\b(?:id(?: do documento)?|numero do protocolo|protocolo n[ºo°.]*)\s*:?\s*(\d{4,20})\b",
            )
            .ok()
        })
        .as_ref()
}

fn hora_de(texto: &str) -> Option<NaiveTime> {
    let captura = re_hora()?.captures(texto)?;
    let (hora, minuto, segundo) = if let (Some(h), Some(m)) = (captura.get(1), captura.get(2)) {
        (h, m, captura.get(3))
    } else if let (Some(h), Some(m)) = (captura.get(4), captura.get(5)) {
        (h, m, captura.get(6))
    } else {
        return None;
    };
    let hora: u32 = hora.as_str().parse().ok()?;
    let minuto: u32 = minuto.as_str().parse().ok()?;
    let segundo = segundo
        .map(|g| g.as_str().parse().unwrap_or(0))
        .unwrap_or(0);
    NaiveTime::from_hms_opt(hora, minuto, segundo)
}

fn rotulo_antes(texto: &str, fim: usize) -> Option<bool> {
    let inicio = texto[..fim]
        .char_indices()
        .rev()
        .take(120)
        .last()
        .map(|(i, _)| i)
        .unwrap_or(0);
    let trecho = &texto[inicio..fim];
    let bom = re_rotulo_bom()?.find_iter(trecho).last();
    let ruim = re_rotulo_ruim()?.find_iter(trecho).last();
    match (bom, ruim) {
        (Some(b), Some(r)) => Some(b.end() > r.end()),
        (Some(_), None) => Some(true),
        (None, Some(_)) => Some(false),
        (None, None) => None,
    }
}

fn quando_do_recibo(texto: &str) -> Option<NaiveDateTime> {
    let padrao = re_data()?;
    let mut melhor: Option<NaiveDateTime> = None;
    for captura in padrao.captures_iter(texto) {
        let (Some(dia), Some(mes), Some(ano)) = (captura.get(1), captura.get(2), captura.get(3))
        else {
            continue;
        };
        let (Ok(dia), Ok(mes), Ok(ano)) = (
            dia.as_str().parse::<u32>(),
            mes.as_str().parse::<u32>(),
            ano.as_str().parse::<i32>(),
        ) else {
            continue;
        };
        let Some(data) = NaiveDate::from_ymd_opt(ano, mes, dia) else {
            continue;
        };
        let Some(m) = captura.get(0) else {
            continue;
        };
        let resto = &texto[m.end()..];
        // A hora pode vir depois de "(sexta-feira) às", mas nunca é a da data seguinte.
        let proxima = padrao.find(resto).map_or(resto.len(), |d| d.start());
        let janela: String = resto[..proxima].chars().take(40).collect();
        let Some(hora) = hora_de(&janela) else {
            continue;
        };
        if rotulo_antes(texto, m.start()) == Some(true) {
            let achado = data.and_time(hora);
            melhor = Some(match melhor {
                Some(atual) => atual.max(achado),
                None => achado,
            });
        }
    }
    melhor
}

fn identificador(texto: &str) -> Option<String> {
    let padrao = re_identificador()?;
    for captura in padrao.captures_iter(texto) {
        let Some(grupo) = captura.get(1) else {
            continue;
        };
        let valor = grupo.as_str();
        let depois = &texto[grupo.end()..];
        let proximo = depois.chars().next();
        if proximo == Some('-') || proximo == Some('.') {
            let resto = &depois[1..];
            if resto.chars().next().is_some_and(|c| c.is_ascii_digit()) {
                continue;
            }
        }
        return Some(valor.to_string());
    }
    None
}

pub fn ler(texto: &str, numero_esperado: &str) -> Result<Recibo, ErroRecibo> {
    if texto.trim().is_empty() {
        return Err(ErroRecibo::SemTexto);
    }
    let limpo = crate::normas::sem_acento(texto);
    let marcadores = ["protocol", "recibo", "juntad", "comprovante"];
    if !marcadores.iter().any(|m| limpo.contains(m)) {
        return Err(ErroRecibo::NaoEProtocolo);
    }
    // O primeiro número é o do próprio recibo; os outros podem ser de processo relacionado.
    let numeros = crate::cnj::no_texto(&limpo);
    let Some(lido) = numeros.first().map(|n| n.formatado()) else {
        return Err(ErroRecibo::SemNumero);
    };
    let esperado = numero_esperado.trim();
    if lido != esperado {
        return Err(ErroRecibo::OutroProcesso { lido });
    }
    let quando = match quando_do_recibo(&limpo) {
        Some(achado) => achado,
        None => return Err(ErroRecibo::SemData),
    };
    Ok(Recibo {
        numero: esperado.to_string(),
        quando,
        identificador: identificador(&limpo),
    })
}

// peça solta: o recibo comparado com o prazo ainda só é usado nos testes deste arquivo
pub fn contra_prazo(r: &Recibo, prazo: Option<NaiveDate>) -> ContraPrazo {
    let Some(prazo) = prazo else {
        return ContraPrazo::SemPrazo;
    };
    let limite = prazo.and_time(NaiveTime::from_hms_opt(23, 59, 59).unwrap_or_default());
    if r.quando <= limite {
        let folga = limite.signed_duration_since(r.quando).num_minutes();
        ContraPrazo::NoPrazo {
            folga_minutos: folga.max(0),
        }
    } else {
        let atraso = r.quando.signed_duration_since(limite).num_minutes();
        ContraPrazo::ForaDoPrazo {
            atraso_minutos: atraso.max(1),
        }
    }
}

pub fn quanto_falta(prazo: NaiveDate, agora: NaiveDateTime) -> String {
    let limite = prazo.and_time(NaiveTime::from_hms_opt(23, 59, 59).unwrap_or_default());
    let minutos = limite.signed_duration_since(agora).num_minutes();
    let (tempo, plural) = por_extenso(minutos.abs());
    if agora > limite {
        format!("o prazo venceu há {tempo}")
    } else if plural {
        format!("faltam {tempo}")
    } else {
        format!("falta {tempo}")
    }
}

/// As duas maiores unidades, e se a frase vai para o plural.
fn por_extenso(minutos: i64) -> (String, bool) {
    let conta = |n: i64, nome: &str| format!("{n} {nome}{}", if n == 1 { "" } else { "s" });
    let (dias, horas, resto) = (minutos / 1440, minutos % 1440 / 60, minutos % 60);
    let (maior, menor) = if dias > 0 {
        ((dias, "dia"), (horas, "hora"))
    } else if horas > 0 {
        ((horas, "hora"), (resto, "minuto"))
    } else if resto > 0 {
        ((resto, "minuto"), (0, ""))
    } else {
        return ("menos de um minuto".to_string(), false);
    };
    let mut texto = conta(maior.0, maior.1);
    if menor.0 > 0 {
        texto = format!("{texto} e {}", conta(menor.0, menor.1));
    }
    (texto, maior.0 != 1)
}

#[cfg(test)]
mod testes {
    use super::*;

    fn data(ano: i32, mes: u32, dia: u32, hora: u32, minuto: u32) -> NaiveDateTime {
        NaiveDate::from_ymd_opt(ano, mes, dia)
            .unwrap()
            .and_hms_opt(hora, minuto, 0)
            .unwrap()
    }

    #[test]
    fn recibo_comum() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026 às 14:32\nID do documento: 987654321";
        let r = ler(texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(r.numero, "0001234-56.2024.8.08.0001");
        assert_eq!(r.quando, data(2026, 5, 10, 14, 32));
        assert_eq!(r.identificador.as_deref(), Some("987654321"));
    }

    #[test]
    fn rotulo_e_valor_em_linhas_separadas() {
        let texto = "Comprovante de juntada\nProcesso\n0001234-56.2024.8.08.0001\nData do protocolo\n10/05/2026\n14:32:10";
        let r = ler(texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(
            r.quando,
            data(2026, 5, 10, 14, 32) + chrono::Duration::seconds(10)
        );
    }

    #[test]
    fn hora_com_h() {
        let texto = "Recibo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026 às 14h32min10s";
        let r = ler(texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(
            r.quando,
            data(2026, 5, 10, 14, 32) + chrono::Duration::seconds(10)
        );
    }

    #[test]
    fn ignora_impresso_em_depois() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026 às 14:32\nImpresso em: 11/05/2026 às 09:00";
        let r = ler(texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(r.quando, data(2026, 5, 10, 14, 32));
    }

    #[test]
    fn so_impresso_em_sem_data() {
        let texto = "Recibo\nProcesso: 0001234-56.2024.8.08.0001\nImpresso em: 11/05/2026 às 09:00";
        assert_eq!(
            ler(texto, "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::SemData)
        );
    }

    #[test]
    fn outro_processo() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0002\nData do protocolo: 10/05/2026 às 14:32";
        assert_eq!(
            ler(texto, "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::OutroProcesso {
                lido: "0001234-56.2024.8.08.0002".to_string()
            })
        );
    }

    #[test]
    fn texto_vazio() {
        assert_eq!(
            ler(" ", "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::SemTexto)
        );
    }

    #[test]
    fn data_invalida() {
        let texto =
            "Recibo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 31/02/2026 às 14:32";
        assert_eq!(
            ler(texto, "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::SemData)
        );
    }

    #[test]
    fn prazo_na_borda() {
        let prazo = NaiveDate::from_ymd_opt(2026, 5, 10).unwrap();
        let dentro = Recibo {
            numero: "0001234-56.2024.8.08.0001".to_string(),
            quando: data(2026, 5, 10, 23, 59),
            identificador: None,
        };
        assert_eq!(
            contra_prazo(&dentro, Some(prazo)),
            ContraPrazo::NoPrazo { folga_minutos: 0 }
        );
        let fora = Recibo {
            numero: "0001234-56.2024.8.08.0001".to_string(),
            quando: data(2026, 5, 11, 0, 0),
            identificador: None,
        };
        assert_eq!(
            contra_prazo(&fora, Some(prazo)),
            ContraPrazo::ForaDoPrazo { atraso_minutos: 1 }
        );
    }

    #[test]
    fn quanto_falta_dias_horas_minutos() {
        let prazo = NaiveDate::from_ymd_opt(2026, 5, 13).unwrap();
        assert_eq!(
            quanto_falta(prazo, data(2026, 5, 10, 20, 0)),
            "faltam 3 dias e 3 horas"
        );
        assert_eq!(
            quanto_falta(prazo, data(2026, 5, 13, 23, 19)),
            "faltam 40 minutos"
        );
        assert_eq!(
            quanto_falta(prazo, data(2026, 5, 14, 5, 0)),
            "o prazo venceu há 5 horas"
        );
    }

    #[test]
    fn titulo_e_impresso_sem_data() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nImpresso em 11/05/2026 09:00";
        assert_eq!(
            ler(texto, "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::SemData)
        );
    }

    #[test]
    fn data_solta_no_topo_sem_data() {
        let texto = "11/05/2026 09:00\nRecibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001";
        assert_eq!(
            ler(texto, "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::SemData)
        );
    }

    #[test]
    fn impresso_antes_do_rotulo_bom() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nImpresso em: 11/05/2026 às 09:00\nData do protocolo: 10/05/2026 às 14:32";
        let r = ler(texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(r.quando, data(2026, 5, 10, 14, 32));
    }

    #[test]
    fn duas_datas_boas_vale_a_mais_tardia() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026 às 14:32\nData do recebimento: 10/05/2026 às 15:10";
        let r = ler(texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(r.quando, data(2026, 5, 10, 15, 10));
    }

    #[test]
    fn identificador_nao_pega_comeco_do_cnj() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026 às 14:32\nID: 0001234-56.2024.8.08.0001";
        let r = ler(texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(r.identificador, None);
    }

    #[test]
    fn texto_longo_depois_da_data_nao_derruba() {
        let texto = format!(
            "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026 (domingo) às 14:32\n{}",
            "Documento juntado aos autos. ".repeat(30)
        );
        let recibo = ler(&texto, "0001234-56.2024.8.08.0001").unwrap();
        assert_eq!(recibo.quando.to_string(), "2026-05-10 14:32:00");
    }

    #[test]
    fn data_sem_hora_nao_pega_a_hora_da_seguinte() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026\nImpresso em 11/05/2026 15:00";
        assert_eq!(
            ler(texto, "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::SemData)
        );
    }

    #[test]
    fn numero_certo_so_como_relacionado_e_recusado() {
        let texto = "Recibo de protocolo\nProcesso: 0001234-56.2024.8.08.0002\nRelacionado: 0001234-56.2024.8.08.0001\nData do protocolo: 10/05/2026 14:32";
        assert!(matches!(
            ler(texto, "0001234-56.2024.8.08.0001"),
            Err(ErroRecibo::OutroProcesso { .. })
        ));
    }
}
