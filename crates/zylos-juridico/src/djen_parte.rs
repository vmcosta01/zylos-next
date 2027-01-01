//! F66.4 — DJEN por nome de parte ou empresa (`nomeParte`); só conta se o alvo é destinatário.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TipoAlvo {
    Pessoa,
    Empresa,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Destinatario {
    #[serde(default)]
    pub nome: String,
    #[serde(default)]
    pub polo: Option<String>,
}

const ACENTOS: &[(char, char)] = &[
    ('Á', 'A'),
    ('À', 'A'),
    ('Â', 'A'),
    ('Ã', 'A'),
    ('Ä', 'A'),
    ('á', 'A'),
    ('à', 'A'),
    ('â', 'A'),
    ('ã', 'A'),
    ('ä', 'A'),
    ('É', 'E'),
    ('Ê', 'E'),
    ('Ë', 'E'),
    ('é', 'E'),
    ('ê', 'E'),
    ('ë', 'E'),
    ('Í', 'I'),
    ('Î', 'I'),
    ('Ï', 'I'),
    ('í', 'I'),
    ('î', 'I'),
    ('ï', 'I'),
    ('Ó', 'O'),
    ('Ô', 'O'),
    ('Õ', 'O'),
    ('Ö', 'O'),
    ('ó', 'O'),
    ('ô', 'O'),
    ('õ', 'O'),
    ('ö', 'O'),
    ('Ú', 'U'),
    ('Û', 'U'),
    ('Ü', 'U'),
    ('ú', 'U'),
    ('û', 'U'),
    ('ü', 'U'),
    ('Ç', 'C'),
    ('ç', 'C'),
];

/// Nome para comparar: sem acento, maiúsculo, só letras/dígitos separados por um espaço.
pub fn normal(nome: &str) -> String {
    let mut out = String::with_capacity(nome.len());
    for c in nome.chars() {
        let m = ACENTOS
            .iter()
            .find(|p| p.0 == c)
            .map_or(c.to_ascii_uppercase(), |&(_, b)| b);
        if m.is_alphabetic() || m.is_ascii_digit() {
            out.push(m);
        } else if !out.is_empty() && !out.ends_with(' ') {
            out.push(' ');
        }
    }
    while out.ends_with(' ') {
        out.pop();
    }
    out
}

const FORMAS: &[&str] = &[
    "LTDA",
    "LIMITADA",
    "ME",
    "EPP",
    "EIRELI",
    "SA",
    "CIA",
    "COMPANHIA",
];

/// O nome tem forma de empresa (palavras inteiras; "S.A." só com pontuação, "DE SA" é sobrenome).
pub fn parece_empresa(nome: &str) -> bool {
    let up = nome.to_uppercase();
    if up.contains("S.A.") || up.contains("S/A") {
        return true;
    }
    let n = normal(nome);
    n.split(' ').any(|p| {
        matches!(
            p,
            "LTDA"
                | "LIMITADA"
                | "ME"
                | "EPP"
                | "EIRELI"
                | "CIA"
                | "COMPANHIA"
                | "COOPERATIVA"
                | "BANCO"
        )
    })
}

pub(crate) fn sem_forma(n: &str) -> String {
    n.split(' ')
        .filter(|p| !FORMAS.contains(p))
        .collect::<Vec<_>>()
        .join(" ")
}

/// O destinatário é o alvo? Pessoa: nome igual e sem forma de empresa; Empresa: nome sem forma
/// de empresa igual e, se o alvo tem 2 a 4 palavras só de letras, o destinatário precisa parecer empresa.
pub fn eh_alvo(alvo: &str, tipo: TipoAlvo, destinatario: &str) -> bool {
    let d = normal(destinatario);
    if d.is_empty() {
        return false;
    }
    match tipo {
        TipoAlvo::Pessoa => normal(alvo) == d && !parece_empresa(destinatario),
        TipoAlvo::Empresa => {
            let a = sem_forma(&normal(alvo));
            if a.is_empty() || a != sem_forma(&d) {
                return false;
            }
            let w: Vec<&str> = a.split(' ').collect();
            let curto = w.len() >= 2
                && w.len() <= 4
                && w.iter()
                    .all(|p| !p.is_empty() && p.chars().all(|c| c.is_alphabetic()));
            !curto || parece_empresa(destinatario)
        }
    }
}

/// Item DJEN achatado: comunicação completa + partes localizadas.
#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct ItemParte {
    #[serde(flatten)]
    pub comunicacao: crate::djen::Comunicacao,
    #[serde(default)]
    pub destinatarios: Vec<Destinatario>,
}
/// Resposta da API de consulta por nomede parte.
#[derive(Debug, Clone, Default, Deserialize)]
pub struct RespostaParte {
    #[serde(default)]
    pub count: u64,
    #[serde(default)]
    pub items: Vec<ItemParte>,
}
/// Processo agregado: metadados e total de publicações da parte.
#[derive(Debug, Clone, Serialize)]
pub struct ProcessoDaParte {
    pub numero: String,
    pub tribunal: Option<String>,
    pub orgao: Option<String>,
    pub classe: Option<String>,
    pub polo: Option<String>,
    pub publicacoes: usize,
    pub ultima: Option<String>,
    pub link: Option<String>,
}
/// Busca consolidada: processos e descartes por homonímia/sigilo.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Agrupado {
    pub processos: Vec<ProcessoDaParte>,
    pub publicacoes: usize,
    pub descartadas_homonimo: usize,
    pub descartadas_sigilo: usize,
}
/// Normaliza o texto e detecta menção a sigilo.
fn sigiloso(texto: &str) -> bool {
    let t = texto.to_lowercase().replace('ç', "c").replace('í', "i");
    t.contains("segredo de justica") || t.contains("sigilo")
}
/// Só aceita `https://` cujo host termina em `.jus.br`.
fn link_seguro(l: &str) -> Option<String> {
    let h = l.strip_prefix("https://")?.split(['/', ':', '?']).next()?;
    h.ends_with(".jus.br").then(|| l.to_string())
}

/// Agrupa por processo os itens em que o alvo é destinatário; mais recentes primeiro.
pub fn agrupar(itens: &[ItemParte], alvo: &str, tipo: TipoAlvo) -> Agrupado {
    let mut out = Agrupado::default();
    // Páginas da API podem repetir a mesma comunicação.
    let mut vistas = std::collections::HashSet::new();
    for item in itens {
        let c = &item.comunicacao;
        if c.id.is_some_and(|id| !vistas.insert(id)) {
            continue;
        }
        let Some(d) = item
            .destinatarios
            .iter()
            .find(|x| eh_alvo(alvo, tipo, &x.nome))
        else {
            out.descartadas_homonimo += 1;
            continue;
        };
        // Só conta como sigilo o que seria do alvo.
        if c.texto.as_deref().is_some_and(sigiloso) {
            out.descartadas_sigilo += 1;
            continue;
        }
        let Some(chave) = c
            .numeroprocessocommascara
            .as_deref()
            .filter(|v| !v.is_empty())
            .or_else(|| c.numero_processo.as_deref().filter(|v| !v.is_empty()))
        else {
            continue;
        };
        let idx = match out.processos.iter().position(|p| p.numero == chave) {
            Some(i) => i,
            None => {
                out.processos.push(ProcessoDaParte {
                    numero: chave.to_string(),
                    tribunal: c.sigla_tribunal.clone(),
                    orgao: c.nome_orgao.clone(),
                    classe: c.nome_classe.clone(),
                    polo: d.polo.clone(),
                    publicacoes: 0,
                    ultima: None,
                    link: None,
                });
                out.processos.len() - 1
            }
        };
        {
            let p = &mut out.processos[idx];
            p.publicacoes += 1;
            if p.polo.is_none() {
                p.polo = d.polo.clone();
            }
        }
        out.publicacoes += 1;
        if let Some(data) = c.data_disponibilizacao.as_deref() {
            let p = &mut out.processos[idx];
            if p.ultima.as_deref().is_none_or(|u| data > u) {
                p.ultima = Some(data.to_string());
                p.link = c.link.as_deref().and_then(link_seguro);
            }
        }
    }
    out.processos.sort_by(|a, b| b.ultima.cmp(&a.ultima));
    out
}

use chrono::{DateTime, Utc};
use regex::Regex;
use sha2::{Digest, Sha256};
use std::sync::OnceLock;

static LETRAS: OnceLock<Option<Regex>> = OnceLock::new();

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Registro {
    pub quando: String,
    pub quem: String,
    pub finalidade: String,
    pub tipo: TipoAlvo,
    pub alvo_sha256: String,
    pub processos: usize,
}

/// Monta o registro da busca: o alvo só como SHA-256 (hex) de `normal(alvo)`, nunca em claro.
/// Erros: finalidade com menos de 10 letras; quem vazio.
pub fn registro(
    quem: &str,
    finalidade: &str,
    alvo: &str,
    tipo: TipoAlvo,
    processos: usize,
    quando: DateTime<Utc>,
) -> Result<Registro, String> {
    if quem.trim().is_empty() {
        return Err("quem vazio".into());
    }
    let ok = match LETRAS.get_or_init(|| Regex::new(r"[A-Za-zÀ-ÿ]").ok()) {
        Some(re) => re.find_iter(finalidade).count() >= 10,
        None => false,
    };
    if !ok {
        return Err("finalidade com menos de 10 letras".into());
    }
    let alvo_sha256 = hex::encode(Sha256::digest(normal(alvo).as_bytes()));
    Ok(Registro {
        quando: quando.to_rfc3339(),
        quem: quem.trim().to_string(),
        finalidade: finalidade.to_string(),
        tipo,
        alvo_sha256,
        processos,
    })
}

fn cam(v: Option<&str>) -> String {
    v.filter(|s| !s.trim().is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| "?".to_string())
}

/// Relatório em Markdown.
pub fn relatorio(alvo: &str, a: &Agrupado) -> String {
    let mut out = format!(
        "# DJEN: {alvo}\n{} processo(s), {} publicação(ões)\n",
        a.processos.len(),
        a.publicacoes
    );
    for p in &a.processos {
        let mut linha = format!(
            "- {} · {} · {} · {} · polo {} · {} publicação(ões), última {}",
            cam(Some(p.numero.as_str())),
            cam(p.tribunal.as_deref()),
            cam(p.orgao.as_deref()),
            cam(p.classe.as_deref()),
            cam(p.polo.as_deref()),
            p.publicacoes,
            cam(p.ultima.as_deref())
        );
        if let Some(l) = p.link.as_deref().filter(|l| !l.trim().is_empty()) {
            linha.push_str(&format!(" · {l}"));
        }
        out.push_str(&linha);
        out.push('\n');
    }
    out.push_str(&format!(
        "Descartadas: {} homônimo(s), {} em segredo de justiça.",
        a.descartadas_homonimo, a.descartadas_sigilo
    ));
    out
}

#[cfg(test)]
mod testes {
    use super::*;

    fn item(num: &str, data: &str, dest: &str, texto: &str, link: &str) -> ItemParte {
        let c = crate::djen::Comunicacao {
            numero_processo: Some(num.to_string()),
            data_disponibilizacao: Some(data.to_string()),
            texto: Some(texto.to_string()),
            link: Some(link.to_string()),
            ..Default::default()
        };
        ItemParte {
            comunicacao: c,
            destinatarios: vec![Destinatario {
                nome: dest.to_string(),
                polo: Some("REU".to_string()),
            }],
        }
    }

    #[test]
    fn pessoa_nao_casa_com_nome_de_empresa() {
        assert!(!eh_alvo(
            "Fulano de Tal",
            TipoAlvo::Pessoa,
            "FULANO DE TAL LTDA"
        ));
    }

    #[test]
    fn empresa_exige_sufixo_social() {
        assert!(!eh_alvo(
            "Fulano de Tal Ltda",
            TipoAlvo::Empresa,
            "FULANO DE TAL"
        ));
        assert!(eh_alvo(
            "Fulano de Tal Ltda",
            TipoAlvo::Empresa,
            "FULANO DE TAL - LTDA"
        ));
    }

    #[test]
    fn parece_empresa_classifica_sufixos() {
        assert!(!parece_empresa("Maria de Sa"));
        assert!(parece_empresa("Banco X S.A."));
    }

    #[test]
    fn agrupa_duas_publicacoes_do_mesmo_processo() {
        let itens = vec![
            item(
                "123",
                "01/01/2024",
                "FULANO DE TAL",
                "texto a",
                "https://x/a",
            ),
            item(
                "123",
                "02/01/2024",
                "FULANO DE TAL",
                "texto b",
                "https://x/b",
            ),
        ];
        let g = agrupar(&itens, "FULANO DE TAL", TipoAlvo::Pessoa);
        assert_eq!(g.processos.len(), 1);
        assert_eq!(g.processos[0].publicacoes, 2);
    }

    #[test]
    fn descarta_processo_em_sigilo() {
        let itens = vec![item(
            "999",
            "01/01/2024",
            "FULANO DE TAL",
            "segredo de justiça",
            "https://x/c",
        )];
        let g = agrupar(&itens, "FULANO DE TAL", TipoAlvo::Pessoa);
        assert_eq!(g.descartadas_sigilo, 1);
        assert!(g.processos.is_empty());
    }

    #[test]
    fn mantem_apenas_link_oficial_jus_br() {
        let itens = vec![
            item(
                "100",
                "01/01/2024",
                "FULANO DE TAL",
                "a",
                "http://x.jus.br/a",
            ),
            item(
                "200",
                "02/01/2024",
                "FULANO DE TAL",
                "b",
                "https://mal.com/a",
            ),
            item(
                "300",
                "03/01/2024",
                "FULANO DE TAL",
                "c",
                "https://comunica.pje.jus.br/x",
            ),
        ];
        let g = agrupar(&itens, "FULANO DE TAL", TipoAlvo::Pessoa);
        let link_de = |n: &str| {
            g.processos
                .iter()
                .find(|p| p.numero == n)
                .and_then(|p| p.link.clone())
        };
        assert!(link_de("100").is_none());
        assert!(link_de("200").is_none());
        assert_eq!(
            link_de("300").as_deref(),
            Some("https://comunica.pje.jus.br/x")
        );
    }

    #[test]
    fn registro_rejeita_finalidade_ruim_e_nao_vaza_o_nome() {
        let quando = chrono::Utc::now();
        let ruim = registro(
            "zylos",
            "teste",
            "FULANO DE TAL",
            TipoAlvo::Pessoa,
            1,
            quando,
        );
        assert!(ruim.is_err());
        let ok = registro(
            "zylos",
            "acompanhar intimações do cliente",
            "FULANO DE TAL",
            TipoAlvo::Pessoa,
            1,
            quando,
        )
        .unwrap();
        let json = serde_json::to_string(&ok).unwrap();
        assert!(!json.contains("FULANO"));
    }
}
