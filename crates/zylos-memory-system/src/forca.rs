//! Força e histórico das memórias (F61.4 e F61.5).
//!
//! Cada lembrança tem uma força que cai com o tempo sem uso e sobe quando ela é usada ou
//! repetida; abaixo de [`LIMIAR_FRIA`] ela fica arquivada (fora da busca normal e do prompt,
//! sem ser apagada). Quando um fato novo substitui um antigo, o antigo vai para o histórico
//! com as provas que tinha, e a busca mostra "antes X, agora Y". Tudo fica dentro do
//! `content` do nó, como a origem (F56.3): memória antiga, sem os campos, segue igual.

use chrono::{DateTime, SecondsFormat, Utc};
use serde_json::{json, Value};

/// Campo com `{usos, repeticoes, ultimo_uso}`.
pub const CAMPO_FORCA: &str = "forca";
/// Campo com as versões antigas: `[{texto, provas, origem, ate}]`, da mais velha à mais nova.
pub const CAMPO_HISTORICO: &str = "historico";
/// Dias sem uso para a força cair pela metade.
pub const MEIA_VIDA_DIAS: f64 = 30.0;
/// Abaixo disto a lembrança está fria (arquivada): sem uso nem repetição, uns 60 dias.
pub const LIMIAR_FRIA: f64 = 0.25;
/// Quanto um uso vale perto de uma repetição (repetir é a pessoa ou o agente afirmar de novo).
const PESO_USO: f64 = 0.5;
/// Versões antigas guardadas por lembrança.
const MAX_HISTORICO: usize = 10;

fn contador(content: &Value, campo: &str) -> u32 {
    content
        .get(CAMPO_FORCA)
        .and_then(|f| f.get(campo))
        .and_then(Value::as_u64)
        .unwrap_or(0) as u32
}

fn data(s: Option<&str>) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s?)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

/// O que faz duas lembranças serem a mesma: o conteúdo sem o que muda a cada gravação (a
/// execução, a data da anotação e a força). Origem, chave, validade e histórico contam: na
/// dúvida, são duas.
pub(crate) fn impressao_do_fato(content: &Value) -> String {
    let mut limpo = content.clone();
    if let Some(mapa) = limpo.as_object_mut() {
        for campo in ["execucao", CAMPO_FORCA, crate::tempo::CAMPO_ANOTADA_EM] {
            mapa.remove(campo);
        }
        if let Some(Value::String(texto)) = mapa.get_mut("texto") {
            *texto = texto.trim().to_string();
        }
    }
    em_ordem(&limpo)
}

/// JSON com as chaves em ordem: com `preserve_order`, a ordem de gravação mudaria o texto.
fn em_ordem(valor: &Value) -> String {
    match valor {
        Value::Object(mapa) => {
            let mut partes: Vec<String> = mapa
                .iter()
                .map(|(chave, v)| format!("{}:{}", json!(chave), em_ordem(v)))
                .collect();
            partes.sort();
            format!("{{{}}}", partes.join(","))
        }
        Value::Array(itens) => {
            let partes: Vec<String> = itens.iter().map(em_ordem).collect();
            format!("[{}]", partes.join(","))
        }
        outro => outro.to_string(),
    }
}

/// Quantas vezes a lembrança voltou numa busca.
pub fn usos(content: &Value) -> u32 {
    contador(content, "usos")
}

/// Quantas provas a versão atual tem: a primeira vez que foi dita mais as repetições.
pub fn provas(content: &Value) -> u32 {
    1 + contador(content, "repeticoes")
}

/// Força agora: `(1 + 0,5·usos + repetições) · 0,5^(dias desde o último uso / 30)`.
/// `criada_em` é o `created_at` do nó (vale quando nunca foi usada).
pub fn forca(content: &Value, criada_em: &str, agora: DateTime<Utc>) -> f64 {
    let base =
        1.0 + PESO_USO * f64::from(usos(content)) + f64::from(contador(content, "repeticoes"));
    let ultimo = data(
        content
            .get(CAMPO_FORCA)
            .and_then(|f| f.get("ultimo_uso"))
            .and_then(Value::as_str),
    )
    .or_else(|| data(Some(criada_em)));
    let dias = ultimo.map_or(0.0, |d| (agora - d).num_seconds().max(0) as f64 / 86_400.0);
    base * 0.5_f64.powf(dias / MEIA_VIDA_DIAS)
}

/// Verdadeiro quando a força caiu abaixo de [`LIMIAR_FRIA`].
pub fn fria(content: &Value, criada_em: &str, agora: DateTime<Utc>) -> bool {
    forca(content, criada_em, agora) < LIMIAR_FRIA
}

fn somar(content: &mut Value, campo: &str, agora: DateTime<Utc>) {
    let n = contador(content, campo) + 1;
    if let Some(o) = content.as_object_mut() {
        let f = o.entry(CAMPO_FORCA).or_insert_with(|| json!({}));
        if !f.is_object() {
            *f = json!({});
        }
        f[campo] = json!(n);
        f["ultimo_uso"] = json!(agora.to_rfc3339_opts(SecondsFormat::Secs, true));
    }
}

/// A lembrança foi usada (voltou numa busca): força sobe e o relógio recomeça.
pub fn usar(content: &mut Value, agora: DateTime<Utc>) {
    somar(content, "usos", agora);
}

/// O mesmo fato foi afirmado de novo: mais uma prova.
pub fn repetir(content: &mut Value, agora: DateTime<Utc>) {
    somar(content, "repeticoes", agora);
}

/// Uma versão antiga do fato.
#[derive(Debug, Clone, PartialEq)]
pub struct Versao {
    pub texto: String,
    pub provas: u32,
    pub origem: Option<String>,
    /// Até quando valeu (quando foi substituída), RFC 3339.
    pub ate: String,
}

/// As versões antigas, da mais velha à mais nova, sem as que voltaram a valer.
pub fn historico(content: &Value) -> Vec<Versao> {
    versoes(content, false)
}

/// Como [`historico`], com as versões que depois voltaram a valer: sem elas, perguntar por
/// uma data antiga (F72.9) daria a versão errada.
pub(crate) fn linha_do_tempo(content: &Value) -> Vec<Versao> {
    versoes(content, true)
}

fn versoes(content: &Value, com_as_que_voltaram: bool) -> Vec<Versao> {
    content
        .get(CAMPO_HISTORICO)
        .and_then(Value::as_array)
        .map(|l| {
            l.iter()
                .filter(|v| com_as_que_voltaram || !voltou(v))
                .map(|v| Versao {
                    texto: v["texto"].as_str().unwrap_or_default().to_string(),
                    provas: v["provas"].as_u64().unwrap_or(1) as u32,
                    origem: v["origem"].as_str().map(str::to_string),
                    ate: v["ate"].as_str().unwrap_or_default().to_string(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Troca o fato por `novo`: a versão atual (texto, provas, origem) vai para o histórico.
/// Se `novo` é igual a uma versão antiga, ela volta com as provas dela mais esta.
/// A origem da versão nova fica a cargo de quem chama (`origem::marcar`).
pub fn trocar(content: &mut Value, novo: &str, agora: DateTime<Utc>) {
    let Some(o) = content.as_object_mut() else {
        return;
    };
    let atual = json!({
        "texto": o.get("texto").cloned().unwrap_or(Value::Null),
        "provas": provas(&Value::Object(o.clone())),
        "origem": o.get(crate::origem::CAMPO_ORIGEM).cloned().unwrap_or(Value::Null),
        "ate": agora.to_rfc3339_opts(SecondsFormat::Secs, true),
    });
    let mut lista = o
        .get(CAMPO_HISTORICO)
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    let mut provas_antes = 0;
    if let Some(v) = lista
        .iter_mut()
        .find(|v| !voltou(v) && v["texto"].as_str() == Some(novo))
    {
        provas_antes = v["provas"].as_u64().unwrap_or(1);
        v["voltou"] = json!(true);
    }
    lista.push(atual);
    let corte = lista.len().saturating_sub(MAX_HISTORICO);
    lista.drain(..corte);
    o.insert(CAMPO_HISTORICO.into(), Value::Array(lista));
    o.insert("texto".into(), json!(novo));
    o.insert(
        CAMPO_FORCA.into(),
        json!({
            "usos": 0,
            "repeticoes": provas_antes,
            "ultimo_uso": agora.to_rfc3339_opts(SecondsFormat::Secs, true),
        }),
    );
}

fn voltou(v: &Value) -> bool {
    v["voltou"].as_bool() == Some(true)
}

fn plural(n: u32) -> &'static str {
    if n == 1 {
        "prova"
    } else {
        "provas"
    }
}

/// "agora (2 provas); antes: X (3 provas, até 2026-12-10)" — `None` sem histórico.
pub fn descrever_historico(content: &Value) -> Option<String> {
    let antes = historico(content);
    let ultima = antes.last()?;
    let p = provas(content);
    Some(format!(
        "agora ({p} {}); antes: \"{}\" ({} {}, até {})",
        plural(p),
        ultima.texto,
        ultima.provas,
        plural(ultima.provas),
        ultima.ate.get(..10).unwrap_or(&ultima.ate),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;

    fn agora() -> DateTime<Utc> {
        DateTime::parse_from_rfc3339("2026-12-15T12:00:00Z")
            .unwrap()
            .with_timezone(&Utc)
    }

    #[test]
    fn forca_cai_pela_metade_em_30_dias_e_esfria_em_60() {
        let c = json!({"texto": "x"});
        let criada = (agora() - Duration::days(30)).to_rfc3339();
        assert!((forca(&c, &criada, agora()) - 0.5).abs() < 1e-6);
        assert!(!fria(&c, &criada, agora()));
        let velha = (agora() - Duration::days(61)).to_rfc3339();
        assert!(fria(&c, &velha, agora()));
    }

    #[test]
    fn uso_e_repeticao_sobem_a_forca_e_recomecam_o_relogio() {
        let velha = (agora() - Duration::days(90)).to_rfc3339();
        let mut c = json!({"texto": "x"});
        assert!(fria(&c, &velha, agora()));
        usar(&mut c, agora());
        assert!((forca(&c, &velha, agora()) - 1.5).abs() < 1e-6);
        repetir(&mut c, agora());
        assert!((forca(&c, &velha, agora()) - 2.5).abs() < 1e-6);
        assert_eq!(provas(&c), 2);
        assert_eq!(usos(&c), 1);
    }

    #[test]
    fn trocar_guarda_antes_e_agora_com_as_provas() {
        let mut c = json!({"texto": "deploy às 22h", "origem": "pessoa"});
        repetir(&mut c, agora());
        repetir(&mut c, agora());
        trocar(&mut c, "deploy às 23h", agora());
        assert_eq!(c["texto"], "deploy às 23h");
        assert_eq!(provas(&c), 1);
        let h = historico(&c);
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].texto, "deploy às 22h");
        assert_eq!(h[0].provas, 3);
        assert_eq!(h[0].origem.as_deref(), Some("pessoa"));
        assert_eq!(
            descrever_historico(&c).unwrap(),
            "agora (1 prova); antes: \"deploy às 22h\" (3 provas, até 2026-12-15)"
        );
    }

    #[test]
    fn voltar_a_versao_antiga_soma_as_provas_dela() {
        let mut c = json!({"texto": "A"});
        repetir(&mut c, agora());
        trocar(&mut c, "B", agora());
        trocar(&mut c, "A", agora());
        assert_eq!(c["texto"], "A");
        assert_eq!(provas(&c), 3);
        let h = historico(&c);
        assert_eq!(h.len(), 1);
        assert_eq!(h[0].texto, "B");
    }

    #[test]
    fn sem_campos_a_memoria_antiga_segue_igual() {
        let c = json!({"texto": "x"});
        assert_eq!(provas(&c), 1);
        assert!(historico(&c).is_empty());
        assert!(descrever_historico(&c).is_none());
    }
}
