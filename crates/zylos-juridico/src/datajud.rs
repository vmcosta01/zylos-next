//! Acompanhar um processo pelo DataJud (F66.3): a lógica pura; a consulta fica no
//! `zylos processo`.
//!
//! Mesmo contrato do [`crate::djen`]: erro de consulta nunca é "sem novidades", a movimentação
//! só vira vista depois do relatório gravado, e o relatório diz o estado com o rótulo exato.
//! Processo com sigilo (`nivelSigilo` > 0) é marcado assim: o relatório fica na máquina e
//! nada dele deve ir a canal ou modelo de fora.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

/// A API pública do DataJud (o índice do tribunal vai no caminho: `.../api_publica_tjsp/_search`).
pub const URL_BASE: &str = "https://api-publica.datajud.cnj.jus.br";
/// Onde o CNJ publica a chave pública vigente (ela muda de tempos em tempos).
pub const ONDE_ACHAR_A_CHAVE: &str = "https://datajud-wiki.cnj.jus.br/api-publica/acesso";

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Codigo {
    #[serde(default)]
    pub codigo: Option<i64>,
    #[serde(default)]
    pub nome: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize, Serialize)]
pub struct Movimento {
    #[serde(default)]
    pub codigo: Option<i64>,
    #[serde(default)]
    pub nome: Option<String>,
    #[serde(default, rename = "dataHora")]
    pub data_hora: Option<String>,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Processo {
    #[serde(default, rename = "numeroProcesso")]
    pub numero: Option<String>,
    #[serde(default)]
    pub tribunal: Option<String>,
    #[serde(default)]
    pub grau: Option<String>,
    #[serde(default)]
    pub classe: Option<Codigo>,
    #[serde(default, rename = "orgaoJulgador")]
    pub orgao: Option<Codigo>,
    #[serde(default, rename = "dataAjuizamento")]
    pub ajuizamento: Option<String>,
    #[serde(default, rename = "nivelSigilo")]
    pub nivel_sigilo: Option<i64>,
    #[serde(default)]
    pub movimentos: Vec<Movimento>,
}

#[derive(Debug, Deserialize)]
struct Hit {
    #[serde(rename = "_source")]
    source: Processo,
}

#[derive(Debug, Deserialize)]
struct Hits {
    #[serde(default)]
    hits: Vec<Hit>,
}

#[derive(Debug, Deserialize)]
struct Partes {
    #[serde(default)]
    failed: u64,
    #[serde(default)]
    total: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct Resposta {
    #[serde(default)]
    timed_out: bool,
    #[serde(default, rename = "_shards")]
    partes: Option<Partes>,
    hits: Hits,
}

/// O corpo da busca pelo número (20 dígitos).
pub fn consulta(numero_20: &str) -> serde_json::Value {
    serde_json::json!({ "query": { "match": { "numeroProcesso": numero_20 } } })
}

/// O que veio na resposta: os registros e, se a consulta não terminou por inteiro, o motivo.
#[derive(Debug, Clone)]
pub struct Leitura {
    pub processos: Vec<Processo>,
    pub incompleta: Option<String>,
}

/// Os registros do processo na resposta (pode haver um por grau). Resposta sem `hits` é erro.
/// Com HTTP 200, `timed_out` ou parte falhada em `_shards` diz que pode faltar registro.
pub fn ler_resposta(json: &str) -> Result<Leitura, serde_json::Error> {
    let r: Resposta = serde_json::from_str(json)?;
    let mut motivos = Vec::new();
    if let Some(p) = r.partes.filter(|p| p.failed > 0) {
        let de = p.total.map(|t| format!(" de {t}")).unwrap_or_default();
        motivos.push(format!("{}{de} partes do DataJud falharam", p.failed));
    }
    if r.timed_out {
        motivos.push("o DataJud parou antes de terminar (tempo esgotado)".into());
    }
    Ok(Leitura {
        processos: r.hits.hits.into_iter().map(|h| h.source).collect(),
        incompleta: (!motivos.is_empty()).then(|| motivos.join("; ")),
    })
}

/// A chave de uma movimentação (para saber o que já foi visto).
pub fn chave(m: &Movimento) -> String {
    format!(
        "{}|{}|{}",
        m.data_hora.as_deref().unwrap_or_default(),
        m.codigo.unwrap_or_default(),
        m.nome.as_deref().unwrap_or_default()
    )
}

/// As movimentações ainda não vistas, da mais antiga para a mais nova.
pub fn novas<'a>(ps: &'a [Processo], vistas: &HashSet<String>) -> Vec<&'a Movimento> {
    let mut ja = HashSet::new();
    let mut v: Vec<&Movimento> = ps
        .iter()
        .flat_map(|p| &p.movimentos)
        .filter(|m| {
            let k = chave(m);
            !vistas.contains(&k) && ja.insert(k)
        })
        .collect();
    v.sort_by(|a, b| a.data_hora.cmp(&b.data_hora));
    v
}

/// As palavras de alerta padrão (movimentações que costumam pedir ação rápida).
pub const ALERTAS: &[&str] = &[
    "penhora",
    "bloqueio",
    "liminar",
    "tutela",
    "sentença",
    "acórdão",
    "audiência",
    "citação",
    "intimação",
    "trânsito em julgado",
    "arquivamento",
];

/// As palavras de alerta que o nome da movimentação contém.
pub fn alertas<'a>(m: &Movimento, palavras: &'a [String]) -> Vec<&'a str> {
    let nome = crate::normas::sem_acento(m.nome.as_deref().unwrap_or_default());
    palavras
        .iter()
        .filter(|p| nome.contains(&crate::normas::sem_acento(p)))
        .map(String::as_str)
        .collect()
}

/// Como terminou a consulta.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Estado {
    ChaveAusente,
    NumeroInvalido,
    /// A consulta falhou: NÃO quer dizer que não há movimentação.
    ErroConsulta(String),
    /// A resposta veio incompleta: nem "não encontrado" nem "sem novidades".
    ConsultaIncompleta(String),
    NaoEncontrado,
    SemNovidades,
    Novidades(usize),
}

impl Estado {
    pub fn rotulo(&self) -> &'static str {
        match self {
            Self::ChaveAusente => "chave-ausente",
            Self::NumeroInvalido => "numero-invalido",
            Self::ErroConsulta(_) => "erro-consulta",
            Self::ConsultaIncompleta(_) => "consulta-incompleta",
            Self::NaoEncontrado => "nao-encontrado",
            Self::SemNovidades => "sem-novidades",
            Self::Novidades(_) => "novidades",
        }
    }

    /// 1 quando alguém precisa agir; 0 com a consulta feita.
    pub fn codigo_saida(&self) -> i32 {
        match self {
            Self::SemNovidades | Self::Novidades(_) => 0,
            _ => 1,
        }
    }
}

/// O relatório da consulta.
pub fn relatorio(
    numero: &str,
    estado: &Estado,
    ps: &[Processo],
    novas: &[&Movimento],
    palavras: &[String],
) -> String {
    let mut md = format!("# Processo {numero} · {}\n\n", estado.rotulo());
    match estado {
        Estado::ChaveAusente => md.push_str(&format!(
            "Falta a chave pública do DataJud (ZYLOS_DATAJUD_CHAVE). A vigente está em \
             {ONDE_ACHAR_A_CHAVE}\n"
        )),
        Estado::NumeroInvalido => md.push_str(
            "O número não tem a forma do número único ou o dígito verificador não confere.\n",
        ),
        Estado::ErroConsulta(m) => md.push_str(&format!(
            "A consulta falhou: {m}\n\nNão verifiquei: isto NÃO quer dizer que não há \
             movimentação.\n"
        )),
        Estado::ConsultaIncompleta(m) => md.push_str(&format!(
            "A resposta do DataJud veio incompleta: {m}. Rode de novo mais tarde.\n\n\
             Não dá para dizer que o processo não existe nem que não há movimentação nova.\n"
        )),
        Estado::NaoEncontrado => md.push_str(
            "O DataJud não tem este processo (pode estar em segredo, ainda não ter sido \
             enviado pelo tribunal ou o número estar errado).\n",
        ),
        Estado::SemNovidades => md.push_str("Nenhuma movimentação nova.\n"),
        Estado::Novidades(_) => {}
    }
    if matches!(estado, Estado::ConsultaIncompleta(_)) && !novas.is_empty() {
        md.push_str("\nO que veio está abaixo, mas pode faltar movimentação.\n");
    }
    if let Some(p) = ps.first() {
        if p.nivel_sigilo.unwrap_or(0) > 0 {
            md.push_str(
                "\n**SIGILO**: o processo tem nível de sigilo; este relatório fica nesta \
                 máquina.\n",
            );
        }
        let nome = |c: &Option<Codigo>| {
            c.as_ref()
                .and_then(|c| c.nome.clone())
                .unwrap_or_else(|| "[VERIFICAR]".into())
        };
        md.push_str(&format!(
            "\n- **Classe:** {}\n- **Órgão:** {}\n- **Grau:** {}\n",
            nome(&p.classe),
            nome(&p.orgao),
            p.grau.as_deref().unwrap_or("[VERIFICAR]")
        ));
    }
    for m in novas {
        let a = alertas(m, palavras);
        md.push_str(&format!(
            "- {} {}{}\n",
            m.data_hora.as_deref().unwrap_or("[sem data]"),
            m.nome.as_deref().unwrap_or("[sem nome]"),
            if a.is_empty() {
                String::new()
            } else {
                format!(" ⚠️ ALERTA: {}", a.join(", "))
            }
        ));
    }
    md
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Resposta no formato da API, com dados inventados.
    const RESPOSTA: &str = r#"{"took": 3, "hits": {"total": {"value": 1}, "hits": [{"_source": {
        "numeroProcesso": "00000010020268260001", "tribunal": "TJSP", "grau": "G1",
        "classe": {"codigo": 7, "nome": "Procedimento Comum Cível"},
        "orgaoJulgador": {"codigo": 1, "nome": "1ª Vara Cível"}, "nivelSigilo": 0,
        "movimentos": [
            {"codigo": 26, "nome": "Distribuição", "dataHora": "2026-03-01T10:00:00.000Z"},
            {"codigo": 11382, "nome": "Bloqueio/Penhora on line", "dataHora": "2026-03-10T09:00:00.000Z"},
            {"codigo": 26, "nome": "Distribuição", "dataHora": "2026-03-01T10:00:00.000Z"}
        ]}}]}}"#;

    fn palavras() -> Vec<String> {
        ALERTAS.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn le_e_separa_o_que_e_novo() -> Result<(), serde_json::Error> {
        let l = ler_resposta(RESPOSTA)?;
        assert_eq!(l.incompleta, None);
        let ps = l.processos;
        assert_eq!(
            ps[0].classe.as_ref().and_then(|c| c.nome.as_deref()),
            Some("Procedimento Comum Cível")
        );
        let n = novas(&ps, &HashSet::new());
        assert_eq!(n.len(), 2, "a repetida conta uma vez");
        assert_eq!(n[0].nome.as_deref(), Some("Distribuição"));
        let vistas: HashSet<String> = n.iter().map(|m| chave(m)).collect();
        assert!(novas(&ps, &vistas).is_empty());
        assert!(ler_resposta(r#"{"error": "x"}"#).is_err());
        Ok(())
    }

    #[test]
    fn timed_out_sem_shards_e_incompleta() -> Result<(), serde_json::Error> {
        let l = ler_resposta(r#"{"timed_out": true, "hits": {"hits": []}}"#)?;
        assert!(l.processos.is_empty());
        assert_eq!(
            l.incompleta.as_deref(),
            Some("o DataJud parou antes de terminar (tempo esgotado)")
        );
        Ok(())
    }

    #[test]
    fn shards_com_falha_e_incompleta_mesmo_com_registros() -> Result<(), serde_json::Error> {
        let l = ler_resposta(
            r#"{"_shards": {"failed": 6, "total": 10}, "hits": {"hits": [{"_source": {
                "numeroProcesso": "00000010020268260001", "movimentos": []
            }}]}}"#,
        )?;
        assert_eq!(l.processos.len(), 1);
        assert_eq!(
            l.incompleta.as_deref(),
            Some("6 de 10 partes do DataJud falharam")
        );
        Ok(())
    }

    #[test]
    fn completa_e_vazia_nao_e_incompleta() -> Result<(), serde_json::Error> {
        let l = ler_resposta(
            r#"{"timed_out": false, "_shards": {"failed": 0, "total": 10}, "hits": {"hits": []}}"#,
        )?;
        assert!(l.processos.is_empty());
        assert_eq!(l.incompleta, None);
        Ok(())
    }

    #[test]
    fn alerta_por_palavra_e_relatorio() -> Result<(), serde_json::Error> {
        let ps = ler_resposta(RESPOSTA)?.processos;
        let n = novas(&ps, &HashSet::new());
        assert_eq!(alertas(n[1], &palavras()), ["penhora", "bloqueio"]);
        let r = relatorio(
            "0000001-00.2026.8.26.0001",
            &Estado::Novidades(2),
            &ps,
            &n,
            &palavras(),
        );
        assert!(r.contains("⚠️ ALERTA: penhora, bloqueio"), "{r}");
        assert!(!r.contains("SIGILO"));
        let mut sig = ps.clone();
        sig[0].nivel_sigilo = Some(1);
        assert!(relatorio("x", &Estado::SemNovidades, &sig, &[], &palavras()).contains("SIGILO"));
        Ok(())
    }

    #[test]
    fn erro_nunca_e_sem_novidades() {
        let e = Estado::ErroConsulta("504".into());
        assert_eq!(e.codigo_saida(), 1);
        assert!(relatorio("x", &e, &[], &[], &[]).contains("Não verifiquei"));
        assert_eq!(Estado::SemNovidades.codigo_saida(), 0);
        assert_eq!(Estado::NaoEncontrado.codigo_saida(), 1);
    }
}
