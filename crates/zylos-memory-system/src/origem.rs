//! Origem e validade das memórias (F56.3, ideias do joacod/self-context e do Dulus): cada
//! memória diz de onde veio (a pessoa disse, fonte, deduzido, resumo) e até quando vale. Os
//! campos ficam dentro do `content` do nó, sem mudar o banco; memória antiga, sem eles, segue
//! igual.

use chrono::{DateTime, Duration, SecondsFormat, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// De onde veio a memória: a pessoa, uma fonte externa, dedução do agente ou resumo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Origem {
    Pessoa,
    Fonte,
    Deduzido,
    Resumo,
}

impl Origem {
    /// Nomes curtos usados no JSON, em minusculas.
    pub const TODAS: [&'static str; 4] = ["pessoa", "fonte", "deduzido", "resumo"];

    /// Converte texto em Origem (ignora caixa e espacos nas pontas).
    pub fn de_texto(s: &str) -> Option<Self> {
        match s.trim().to_lowercase().as_str() {
            "pessoa" => Some(Origem::Pessoa),
            "fonte" => Some(Origem::Fonte),
            "deduzido" => Some(Origem::Deduzido),
            "resumo" => Some(Origem::Resumo),
            _ => None,
        }
    }

    /// Nome curto gravado no JSON.
    pub fn como_texto(self) -> &'static str {
        match self {
            Origem::Pessoa => "pessoa",
            Origem::Fonte => "fonte",
            Origem::Deduzido => "deduzido",
            Origem::Resumo => "resumo",
        }
    }

    /// Rotulo legivel para exibicao.
    pub fn rotulo(self) -> &'static str {
        match self {
            Origem::Pessoa => "a pessoa disse",
            Origem::Fonte => "de uma fonte",
            Origem::Deduzido => "deduzido pelo agente",
            Origem::Resumo => "resumo automático",
        }
    }
}

/// Campo JSON onde gravamos a origem.
pub const CAMPO_ORIGEM: &str = "origem";
/// Campo JSON onde gravamos a validade (RFC 3339).
pub const CAMPO_VALIDA_ATE: &str = "valida_ate";
/// Aviso usado quando a memoria venceu.
pub const AVISO_VENCIDA: &str = "vencida: confira antes de usar";
/// Teto da validade pedida: 10 anos em horas.
pub const MAX_VALIDADE_HORAS: u64 = 87_600;

/// Lê a origem gravada em content["origem"].
pub fn origem_de(content: &Value) -> Option<Origem> {
    let s = content.get(CAMPO_ORIGEM)?.as_str()?;
    Origem::de_texto(s)
}

/// Lê a validade gravada em content["valida_ate"] (RFC 3339).
pub fn valida_ate(content: &Value) -> Option<DateTime<Utc>> {
    let s = content.get(CAMPO_VALIDA_ATE)?.as_str()?;
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

/// Verdadeiro se ha valida_ate e ela ja passou.
pub fn vencida(content: &Value, agora: DateTime<Utc>) -> bool {
    match valida_ate(content) {
        Some(dt) => dt <= agora,
        None => false,
    }
}

/// Calcula um prazo a partir de agora, limitado a MAX_VALIDADE_HORAS.
pub fn prazo(agora: DateTime<Utc>, horas: u64) -> DateTime<Utc> {
    let horas = horas.min(MAX_VALIDADE_HORAS);
    agora + Duration::hours(horas as i64)
}

/// Grava "origem" e (se Some) "valida_ate" no objeto JSON.
pub fn marcar(content: &mut Value, origem: Origem, valida_ate: Option<DateTime<Utc>>) {
    if let Value::Object(mapa) = content {
        mapa.insert(
            CAMPO_ORIGEM.to_string(),
            Value::String(origem.como_texto().to_string()),
        );
        if let Some(dt) = valida_ate {
            mapa.insert(
                CAMPO_VALIDA_ATE.to_string(),
                Value::String(dt.to_rfc3339_opts(SecondsFormat::Secs, true)),
            );
        }
    }
}

/// F61.5: ids das memórias de que um resumo foi feito.
pub const CAMPO_FONTES: &str = "fontes";
/// F61.5: aviso gravado no resumo quando uma fonte dele foi apagada.
pub const CAMPO_DESATUALIZADO: &str = "desatualizado";

/// Ids das fontes de um resumo.
pub fn fontes(content: &Value) -> Vec<String> {
    content
        .get(CAMPO_FONTES)
        .and_then(Value::as_array)
        .map(|l| {
            l.iter()
                .filter_map(Value::as_str)
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

/// Uma fonte do resumo foi apagada: tira o id das fontes e grava o aviso para o resumo ser
/// refeito. Devolve `false` (e não muda nada) se o resumo não usava essa fonte.
pub fn marcar_desatualizado(content: &mut Value, id_apagado: &str) -> bool {
    let restantes: Vec<String> = fontes(content)
        .into_iter()
        .filter(|f| f != id_apagado)
        .collect();
    let Value::Object(mapa) = content else {
        return false;
    };
    let tinha = mapa
        .get(CAMPO_FONTES)
        .and_then(Value::as_array)
        .is_some_and(|l| l.len() != restantes.len());
    if tinha {
        mapa.insert(CAMPO_FONTES.to_string(), serde_json::json!(restantes));
        mapa.insert(
            CAMPO_DESATUALIZADO.to_string(),
            Value::String(format!("a fonte {id_apagado} foi apagada")),
        );
    }
    tinha
}

/// O aviso de resumo desatualizado, se houver.
pub fn desatualizado(content: &Value) -> Option<&str> {
    content.get(CAMPO_DESATUALIZADO)?.as_str()
}

/// Texto curto para mostrar junto da memória: a origem e, se houver prazo, até quando vale
/// (ou desde quando venceu, com o aviso).
pub fn descrever(content: &Value, agora: DateTime<Utc>) -> String {
    let mut rotulo = origem_de(content)
        .map_or("origem desconhecida", Origem::rotulo)
        .to_string();
    if let Some(motivo) = desatualizado(content) {
        rotulo.push_str(&format!("; desatualizado ({motivo}): refaça este resumo"));
    }
    match valida_ate(content) {
        None => rotulo,
        Some(dt) if dt <= agora => format!(
            "{rotulo}; vencida em {} UTC: confira antes de usar",
            dt.format("%Y-%m-%d %H:%M")
        ),
        Some(dt) => format!("{rotulo}; vale até {} UTC", dt.format("%Y-%m-%d %H:%M")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn de_texto_aceita_pessoa_com_espacos_e_caixa() {
        assert_eq!(Origem::de_texto("  Pessoa "), Some(Origem::Pessoa));
    }

    #[test]
    fn de_texto_recusa_desconhecido() {
        assert_eq!(Origem::de_texto("x"), None);
        assert_eq!(Origem::de_texto(""), None);
    }

    #[test]
    fn ida_e_volta_marcar_e_ler() {
        let mut v = serde_json::json!({"texto": "oi"});
        let agora = Utc::now();
        let p = prazo(agora, 48);
        marcar(&mut v, Origem::Fonte, Some(p));
        assert_eq!(origem_de(&v), Some(Origem::Fonte));
        let lida = valida_ate(&v).expect("valida_ate deveria existir");
        assert_eq!(lida.timestamp(), p.timestamp());
    }

    #[test]
    fn validade_24h_nao_vencida_em_23h_e_vencida_em_25h() {
        let agora = Utc::now();
        let p = prazo(agora, 24);
        let mut v = serde_json::json!({"texto": "t"});
        marcar(&mut v, Origem::Deduzido, Some(p));
        assert!(!vencida(&v, agora + Duration::hours(23)));
        assert!(vencida(&v, agora + Duration::hours(25)));
        let desc = descrever(&v, agora + Duration::hours(25));
        assert!(desc.contains("vencida em"));
        assert!(desc.contains("confira antes de usar"));
    }

    #[test]
    fn sem_campos_origem_desconhecida_e_nao_vencida() {
        let v = serde_json::json!({"texto": "t"});
        let agora = Utc::now();
        assert_eq!(origem_de(&v), None);
        assert_eq!(valida_ate(&v), None);
        assert!(!vencida(&v, agora));
        assert_eq!(descrever(&v, agora), "origem desconhecida");
    }

    #[test]
    fn valida_ate_invalida_da_none_e_nao_vencida() {
        let v = serde_json::json!({"texto": "t", "valida_ate": "ontem"});
        let agora = Utc::now();
        assert_eq!(valida_ate(&v), None);
        assert!(!vencida(&v, agora));
    }

    #[test]
    fn prazo_limita_a_max_validade_horas() {
        let agora = Utc::now();
        let p1 = prazo(agora, MAX_VALIDADE_HORAS);
        let p2 = prazo(agora, MAX_VALIDADE_HORAS + 10_000);
        assert_eq!(p1, p2);
    }

    #[test]
    fn apagar_uma_fonte_marca_o_resumo_desatualizado() {
        let mut v = serde_json::json!({"texto": "r", "origem": "resumo", "fontes": ["a", "b"]});
        assert!(!marcar_desatualizado(&mut v, "c"));
        assert!(desatualizado(&v).is_none());
        assert!(marcar_desatualizado(&mut v, "a"));
        assert_eq!(fontes(&v), vec!["b".to_string()]);
        let d = descrever(&v, Utc::now());
        assert!(
            d.contains("desatualizado (a fonte a foi apagada): refaça este resumo"),
            "{d}"
        );
    }

    #[test]
    fn marcar_em_nao_objeto_nao_entra_em_panico() {
        let mut v = Value::String("nao sou objeto".to_string());
        marcar(&mut v, Origem::Pessoa, None);
        assert!(v.is_string());
    }
}
