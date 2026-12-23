//! As frentes de um caso com vários processos (F82.10): cada uma com quem representamos, a fase,
//! o último evento e o prazo. Regime que não é o civil comum é avisado antes de aplicar ficha ou
//! prazo do CPC.

use crate::cnj::ler;
use crate::normas::sem_acento;
use crate::ordem_teor::{regime, Regime};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    Principal,
    Recurso,
    Incidente,
    Execucao,
    Apenso,
}

impl Tipo {
    pub fn nome(self) -> &'static str {
        match self {
            Tipo::Principal => "principal",
            Tipo::Recurso => "recurso",
            Tipo::Incidente => "incidente",
            Tipo::Execucao => "execução",
            Tipo::Apenso => "apenso",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frente {
    pub numero: String,
    pub tipo: Tipo,
    #[serde(default)]
    pub ligada_a: Option<String>,
    pub representamos: String,
    pub fase: String,
    #[serde(default)]
    pub classe: String,
    #[serde(default)]
    pub orgao: String,
    #[serde(default)]
    pub ultimo_evento: Option<Evento>,
    #[serde(default)]
    pub prazo: Option<Prazo>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Evento {
    pub data: NaiveDate,
    pub descricao: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Prazo {
    pub vence: NaiveDate,
    pub para: String,
}

fn digitos(s: &str) -> String {
    s.chars().filter(|c| c.is_ascii_digit()).collect()
}

/// O segmento do número do CNJ manda; sem ele, o órgão e a classe.
fn regime_de(f: &Frente) -> Regime {
    match ler(&f.numero).map(|n| n.segmento) {
        Some(5) => Regime::Trabalhista,
        Some(6) => Regime::Eleitoral,
        Some(7 | 9) => Regime::Penal,
        _ => regime(&f.orgao, &f.orgao, &f.classe),
    }
}

/// O que dizer antes de usar ficha ou prazo do CPC nesta frente; `None` no regime civil comum.
pub fn aviso_de_regime(f: &Frente) -> Option<String> {
    let fiscal = sem_acento(&f.classe).contains("execucao fiscal");
    let (nome, conferir) = match regime_de(f) {
        Regime::Trabalhista if fiscal => (
            "Execução fiscal na Justiça do Trabalho",
            "a Lei 6.830/1980 e a CLT",
        ),
        _ if fiscal => ("Execução fiscal", "a Lei 6.830/1980"),
        Regime::Comum => return None,
        Regime::Trabalhista => ("Regime trabalhista", "a CLT"),
        Regime::Eleitoral => (
            "Regime eleitoral",
            "o Código Eleitoral e as resoluções do TSE",
        ),
        Regime::Penal => ("Regime penal", "o CPP"),
        Regime::Juizado => ("Juizado especial", "a lei do juizado"),
    };
    Some(format!(
        "{nome}: as fichas e os prazos do CPC não se aplicam sem conferir {conferir}."
    ))
}

/// O que está errado ou faltando nas frentes.
pub fn problemas(frentes: &[Frente]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut vistos: Vec<String> = Vec::new();
    for f in frentes.iter() {
        match ler(&f.numero) {
            Some(n) if n.valido() => {}
            _ => out.push(format!("número inválido: {}", f.numero)),
        }
        let d = digitos(&f.numero);
        if vistos.contains(&d) {
            out.push(format!("número repetido: {}", f.numero));
        } else {
            vistos.push(d.clone());
        }
        if f.tipo != Tipo::Principal {
            match f.ligada_a.as_deref() {
                None => out.push(format!("{}: falta dizer a que processo se liga", f.numero)),
                Some(l) if digitos(l) == d => out.push(format!("{} ligada a si mesma", f.numero)),
                Some(l) if !frentes.iter().any(|g| digitos(&g.numero) == digitos(l)) => out.push(
                    format!("{} ligada a processo fora da lista: {}", f.numero, l),
                ),
                _ => {}
            }
        }
        if f.representamos.trim().is_empty() {
            out.push(format!("{}: falta quem representamos", f.numero));
        }
        if f.fase.trim().is_empty() {
            out.push(format!("{}: falta a fase", f.numero));
        }
        if let (Some(p), Some(e)) = (&f.prazo, &f.ultimo_evento) {
            if p.vence < e.data {
                out.push(format!("{}: prazo anterior ao último evento", f.numero));
            }
        }
    }
    if !frentes.is_empty() && !frentes.iter().any(|f| f.tipo == Tipo::Principal) {
        out.push("nenhuma frente principal".to_string());
    }
    out
}

fn texto_prazo(p: &Prazo, hoje: NaiveDate) -> String {
    let dias = (p.vence - hoje).num_days();
    if dias < 0 {
        format!("VENCIDO há {} dias", -dias)
    } else if dias == 0 {
        "vence hoje".to_string()
    } else {
        format!("vence em {} dias", dias)
    }
}

/// As frentes em Markdown, a principal primeiro, com os prazos vencidos e o mais próximo no topo.
pub fn quadro(frentes: &[Frente], hoje: NaiveDate) -> String {
    let mut ordenadas: Vec<&Frente> = frentes.iter().collect();
    ordenadas.sort_by_key(|f| f.tipo != Tipo::Principal);
    let prox = ordenadas
        .iter()
        .filter_map(|f| f.prazo.as_ref().map(|p| (*f, p)))
        .filter(|(_, p)| p.vence >= hoje)
        .min_by_key(|(_, p)| p.vence);
    let mut s = String::new();
    s.push_str("# Quadro de frentes\n\n");
    for f in &ordenadas {
        if let Some(p) = f.prazo.as_ref().filter(|p| p.vence < hoje) {
            s.push_str(&format!(
                "**Prazo {}:** {} — {}\n\n",
                texto_prazo(p, hoje),
                f.numero,
                p.para
            ));
        }
    }
    if let Some((f, p)) = prox {
        s.push_str(&format!(
            "**Prazo mais próximo:** {} — {} ({})\n\n",
            f.numero,
            p.para,
            texto_prazo(p, hoje)
        ));
    }
    for f in ordenadas.iter() {
        s.push_str(&format!("## {} — {}\n\n", f.numero, f.tipo.nome()));
        s.push_str(&format!("- Representamos: {}\n", f.representamos));
        s.push_str(&format!("- Fase: {}\n", f.fase));
        match &f.ultimo_evento {
            Some(e) => s.push_str(&format!("- Último evento: {} — {}\n", e.data, e.descricao)),
            None => s.push_str("- Último evento: -\n"),
        }
        match &f.prazo {
            Some(p) => s.push_str(&format!(
                "- Prazo: {} — {} ({})\n",
                p.para,
                p.vence,
                texto_prazo(p, hoje)
            )),
            None => s.push_str("- Prazo: -\n"),
        }
        if let Some(a) = aviso_de_regime(f) {
            s.push_str(&format!("- Aviso: {}\n", a));
        }
        s.push('\n');
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::NaiveDate;

    fn num(seq: &str, ano: &str, seg: u8, trib: &str, org: &str) -> String {
        let d = crate::cnj::digito(seq, ano, seg, trib, org).unwrap_or_default();
        format!("{seq}-{d}.{ano}.{seg}.{trib}.{org}")
    }

    fn frente(numero: String, tipo: Tipo) -> Frente {
        Frente {
            numero,
            tipo,
            ligada_a: None,
            representamos: "Cliente".into(),
            fase: "inicial".into(),
            classe: String::new(),
            orgao: String::new(),
            ultimo_evento: None,
            prazo: None,
        }
    }

    #[test]
    fn aviso_trabalhista_e_execucao_fiscal() {
        let f = frente(num("0000001", "2024", 5, "17", "0001"), Tipo::Principal);
        assert!(aviso_de_regime(&f).is_some());
        let mut t = f;
        t.classe = "Execução Fiscal".into();
        assert!(aviso_de_regime(&t).is_some_and(|a| a.contains("6.830") && a.contains("CLT")));
        let mut g = frente(num("0000002", "2024", 8, "08", "0024"), Tipo::Execucao);
        g.classe = "Execucao Fiscal".into();
        assert!(aviso_de_regime(&g).is_some());
    }

    #[test]
    fn sem_aviso_civel() {
        let f = frente(num("0000003", "2024", 8, "08", "0024"), Tipo::Principal);
        assert_eq!(aviso_de_regime(&f), None);
    }

    #[test]
    fn recurso_sem_ligada_a() {
        let p = frente(num("0000004", "2024", 8, "08", "0024"), Tipo::Principal);
        let mut r = frente(num("0000005", "2024", 8, "08", "0024"), Tipo::Recurso);
        r.ligada_a = None;
        let ps = problemas(&[p, r]);
        assert!(ps.iter().any(|s| s.contains("a que processo")));
    }

    #[test]
    fn quadro_separa_e_prazo_no_topo() {
        let hoje = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap();
        let mut p = frente(num("0000006", "2024", 8, "08", "0024"), Tipo::Principal);
        p.prazo = Some(Prazo {
            vence: NaiveDate::from_ymd_opt(2024, 1, 20).unwrap(),
            para: "contestacao".into(),
        });
        let mut r = frente(num("0000007", "2024", 8, "08", "0024"), Tipo::Recurso);
        r.ligada_a = Some(p.numero.clone());
        r.prazo = Some(Prazo {
            vence: NaiveDate::from_ymd_opt(2024, 1, 15).unwrap(),
            para: "recurso".into(),
        });
        let q = quadro(&[p, r], hoje);
        assert!(q.contains("Prazo mais próximo"));
        assert!(q.contains("0000007"));
        assert!(q.contains("##"));
    }

    #[test]
    fn prazo_vencido_marcado() {
        let hoje = NaiveDate::from_ymd_opt(2024, 1, 10).unwrap();
        let mut f = frente(num("0000008", "2024", 8, "08", "0024"), Tipo::Principal);
        f.prazo = Some(Prazo {
            vence: NaiveDate::from_ymd_opt(2024, 1, 5).unwrap(),
            para: "x".into(),
        });
        assert!(quadro(&[f], hoje).contains("VENCIDO"));
    }
}
