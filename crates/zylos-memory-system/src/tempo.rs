//! F72.9: "o que ele sabia em 12/03?". Diz se uma lembrança era visível numa data, e com que
//! texto, sem apagar nada. Dois relógios: quando o fato vale (`vale_de`, `valida_ate`) e
//! quando o zylos soube (`anotada_em`, `invalidada_em`).
//!
//! Ideia do future-agi/omega (Apache-2.0, commit c076780f), sem código copiado.
use chrono::{DateTime, SecondsFormat, TimeZone, Utc};
use serde_json::{json, Value};

/// Campo JSON de quando o fato passou a valer.
pub const CAMPO_VALE_DE: &str = "vale_de";
/// Campo JSON de quando o zylos soube do fato.
pub const CAMPO_ANOTADA_EM: &str = "anotada_em";
/// Campo JSON de quando o fato foi invalidado.
pub const CAMPO_INVALIDADA_EM: &str = "invalidada_em";

/// O que se sabia de uma lembrança numa data.
#[derive(Debug, Clone, PartialEq)]
pub enum Veredito {
    Visivel { texto: String, versao_antiga: bool },
    AindaNaoAnotada,
    AindaNaoValia,
    JaNaoValia,
    Invalidada,
}

/// Lê um campo de data; ilegível vira `None` e some da conta.
fn campo_data(content: &Value, campo: &str) -> Option<DateTime<Utc>> {
    content.get(campo).and_then(Value::as_str).and_then(data)
}

/// Texto atual da lembrança; ausente ou não-texto vira string vazia.
fn texto_atual(content: &Value) -> String {
    content
        .get("texto")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_string()
}

/// Diz se a lembrança era visível em `em`, sem apagar nada.
pub fn visivel(content: &Value, criada_em: &str, em: DateTime<Utc>) -> Veredito {
    // A primeira versão nasceu em `criada_em` (`anotada_em` é da versão atual). Data
    // ilegível conta como "sempre soube": não esconde.
    if data(criada_em).is_some_and(|d| d > em) {
        return Veredito::AindaNaoAnotada;
    }
    // A primeira versão antiga com `ate` depois de `em` é a que valia.
    for v in crate::forca::linha_do_tempo(content) {
        if data(&v.ate).is_some_and(|d| d > em) {
            return Veredito::Visivel {
                texto: v.texto,
                versao_antiga: true,
            };
        }
    }
    // Sem versão antiga: vale o texto atual e as datas dele.
    if campo_data(content, CAMPO_INVALIDADA_EM).is_some_and(|d| d <= em) {
        return Veredito::Invalidada;
    }
    if campo_data(content, CAMPO_VALE_DE).is_some_and(|d| d > em) {
        return Veredito::AindaNaoValia;
    }
    if campo_data(content, crate::origem::CAMPO_VALIDA_ATE).is_some_and(|d| d <= em) {
        return Veredito::JaNaoValia;
    }
    Veredito::Visivel {
        texto: texto_atual(content),
        versao_antiga: false,
    }
}

/// Grava quando o zylos soube; sem `vale_de`, remove o campo antigo.
pub fn anotar(content: &mut Value, agora: DateTime<Utc>, vale_de: Option<DateTime<Utc>>) {
    let Some(o) = content.as_object_mut() else {
        return;
    };
    o.insert(
        CAMPO_ANOTADA_EM.into(),
        json!(agora.to_rfc3339_opts(SecondsFormat::Secs, true)),
    );
    match vale_de {
        Some(d) => {
            o.insert(
                CAMPO_VALE_DE.into(),
                json!(d.to_rfc3339_opts(SecondsFormat::Secs, true)),
            );
        }
        None => {
            o.remove(CAMPO_VALE_DE);
        }
    }
}

/// Grava `invalidada_em` só se ainda não há: nunca apaga nem reescreve.
pub fn invalidar(content: &mut Value, agora: DateTime<Utc>) {
    let Some(o) = content.as_object_mut() else {
        return;
    };
    if o.get(CAMPO_INVALIDADA_EM).is_none() {
        o.insert(
            CAMPO_INVALIDADA_EM.into(),
            json!(agora.to_rfc3339_opts(SecondsFormat::Secs, true)),
        );
    }
}

/// Aceita RFC 3339 ou `AAAA-MM-DD` (fim do dia, 23:59:59 UTC).
pub fn data(s: &str) -> Option<DateTime<Utc>> {
    if let Ok(d) = DateTime::parse_from_rfc3339(s) {
        return Some(d.with_timezone(&Utc));
    }
    let mut p = s.split('-');
    let (a, m, d) = (p.next()?, p.next()?, p.next()?);
    if p.next().is_some() {
        return None;
    }
    let ano = a.parse::<i32>().ok()?;
    let mes = m.parse::<u32>().ok()?;
    let dia = d.parse::<u32>().ok()?;
    Utc.with_ymd_and_hms(ano, mes, dia, 23, 59, 59).single()
}

#[cfg(test)]
mod testes {
    use super::*;
    use chrono::TimeZone;

    fn dt(s: &str) -> DateTime<Utc> {
        data(s).unwrap_or_else(|| panic!("data de teste invalida: {s}"))
    }

    fn base(texto: &str) -> Value {
        json!({ "texto": texto })
    }

    #[test]
    fn antes_de_existir() {
        let c = base("x");
        assert_eq!(
            visivel(&c, "2026-03-12T10:00:00Z", dt("2026-03-12T09:00:00Z")),
            Veredito::AindaNaoAnotada
        );
    }

    #[test]
    fn versao_antiga_no_meio_de_duas_trocas() {
        let mut c = base("v1");
        crate::forca::trocar(&mut c, "v2", dt("2026-03-10T10:00:00Z"));
        crate::forca::trocar(&mut c, "v3", dt("2026-03-14T10:00:00Z"));
        // Em 12/03 valia a v2, trocada em 14/03.
        assert_eq!(
            visivel(&c, "2026-03-01T10:00:00Z", dt("2026-03-12T10:00:00Z")),
            Veredito::Visivel {
                texto: "v2".into(),
                versao_antiga: true
            }
        );
        // Antes da primeira troca valia a v1.
        assert_eq!(
            visivel(&c, "2026-03-01T10:00:00Z", dt("2026-03-09T10:00:00Z")),
            Veredito::Visivel {
                texto: "v1".into(),
                versao_antiga: true
            }
        );
    }

    #[test]
    fn fato_que_voltou_a_valer_aparece_nos_dois_periodos() {
        let mut c = base("a");
        anotar(&mut c, dt("2026-03-01T10:00:00Z"), None);
        crate::forca::trocar(&mut c, "b", dt("2026-03-10T10:00:00Z"));
        crate::forca::trocar(&mut c, "a", dt("2026-03-20T10:00:00Z"));
        anotar(&mut c, dt("2026-03-20T10:00:00Z"), None);
        for (em, texto) in [
            ("2026-03-05", "a"),
            ("2026-03-15", "b"),
            ("2026-03-25", "a"),
        ] {
            match visivel(&c, "2026-03-01T10:00:00Z", dt(em)) {
                Veredito::Visivel { texto: t, .. } => assert_eq!(t, texto, "{em}"),
                v => panic!("{em}: {v:?}"),
            }
        }
        // Para quem lê hoje, o texto que voltou não aparece como "antes".
        assert_eq!(crate::forca::historico(&c).len(), 1);
    }

    #[test]
    fn atual_depois_da_troca() {
        let mut c = base("v1");
        crate::forca::trocar(&mut c, "v2", dt("2026-03-10T10:00:00Z"));
        assert_eq!(
            visivel(&c, "2026-03-01T10:00:00Z", dt("2026-03-12T10:00:00Z")),
            Veredito::Visivel {
                texto: "v2".into(),
                versao_antiga: false
            }
        );
    }

    #[test]
    fn vencida() {
        let mut c = base("x");
        c["valida_ate"] = json!("2026-03-11T10:00:00Z");
        assert_eq!(
            visivel(&c, "2026-03-01T10:00:00Z", dt("2026-03-12T10:00:00Z")),
            Veredito::JaNaoValia
        );
    }

    #[test]
    fn ainda_nao_valia() {
        let mut c = base("x");
        c["vale_de"] = json!("2026-03-13T10:00:00Z");
        assert_eq!(
            visivel(&c, "2026-03-01T10:00:00Z", dt("2026-03-12T10:00:00Z")),
            Veredito::AindaNaoValia
        );
    }

    #[test]
    fn invalidada_e_invalidar_duas_vezes() {
        let mut c = base("x");
        invalidar(&mut c, dt("2026-03-11T10:00:00Z"));
        invalidar(&mut c, dt("2026-03-12T10:00:00Z"));
        // A primeira data fica: nunca apaga nem reescreve.
        assert_eq!(c["invalidada_em"], json!("2026-03-11T10:00:00Z"));
        assert_eq!(
            visivel(&c, "2026-03-01T10:00:00Z", dt("2026-03-12T10:00:00Z")),
            Veredito::Invalidada
        );
    }

    #[test]
    fn lembranca_antiga_sem_campo() {
        let c = base("x");
        assert_eq!(
            visivel(&c, "2026-03-01T10:00:00Z", dt("2026-03-12T10:00:00Z")),
            Veredito::Visivel {
                texto: "x".into(),
                versao_antiga: false
            }
        );
    }

    #[test]
    fn anotar_grava_e_remove_vale_de() {
        let mut c = base("x");
        anotar(
            &mut c,
            dt("2026-03-12T10:00:00Z"),
            Some(dt("2026-03-13T10:00:00Z")),
        );
        assert_eq!(c["anotada_em"], json!("2026-03-12T10:00:00Z"));
        assert_eq!(c["vale_de"], json!("2026-03-13T10:00:00Z"));
        anotar(&mut c, dt("2026-03-12T11:00:00Z"), None);
        assert!(c.get("vale_de").is_none());
    }

    #[test]
    fn data_nos_dois_formatos_e_lixo() {
        assert_eq!(
            data("2026-03-12T10:00:00Z"),
            Some(dt("2026-03-12T10:00:00Z"))
        );
        assert_eq!(
            data("2026-03-12"),
            Utc.with_ymd_and_hms(2026, 3, 12, 23, 59, 59).single()
        );
        assert_eq!(data("lixo"), None);
        assert_eq!(data("2026-13-01"), None);
        assert_eq!(data("2026-03-12T10:00:00"), None);
    }
}
