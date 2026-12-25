//! 63.12 e 63.13 — Regra nova só com prova, e saber se a regra funcionou.
//!
//! **63.12.** Uma lição aprendida só vira regra se cada ocorrência trouxer prova: um artefato
//! de falha (saída diferente de 0 ou teste vermelho), um "porquê" escrito e um arquivo citado
//! que existe no repositório. As ocorrências se agrupam pela causa normalizada (sem números,
//! hashes e caminhos), o ruído sai (ataques de teste, telemetria, lembretes) e só vira regra
//! o que recorreu [`MIN_RECORRENCIAS`] vezes em [`JANELA_DIAS`] dias.
//!
//! **63.13.** Depois que a regra é servida, cruza "regra servida" com "o erro voltou?". Se um
//! único dia concentra mais da metade das ocorrências, o sinal não vale (foi um surto, não um
//! padrão). Uma regra só é declarada morta com tempo **e** oportunidades suficientes.

use std::collections::BTreeMap;
use std::path::{Component, Path};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

pub const MIN_RECORRENCIAS: usize = 3;
pub const JANELA_DIAS: i64 = 30;
/// Para declarar uma regra morta: dias desde que começou a ser servida...
pub const DIAS_PARA_JULGAR: i64 = 14;
/// ...e vezes que foi servida.
pub const OPORTUNIDADES_PARA_JULGAR: usize = 10;

/// A prova de que algo falhou.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Artefato {
    SaidaNaoZero { codigo: i32 },
    TesteVermelho { nome: String },
    Nenhum,
}

impl Artefato {
    /// Saída 0 é sucesso: não prova falha nenhuma (152).
    fn prova_falha(&self) -> bool {
        !matches!(self, Self::Nenhum | Self::SaidaNaoZero { codigo: 0 })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ocorrencia {
    pub quando: DateTime<Utc>,
    /// De onde veio (laço, redteam, telemetria, lembrete...).
    pub origem: String,
    pub causa: String,
    pub porque: String,
    pub artefato: Artefato,
    /// Arquivo do repositório que a ocorrência cita.
    pub arquivo: Option<String>,
    /// Execução em que a falha aconteceu, quando foi o próprio zylos que a gravou.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub execucao: Option<String>,
    /// O arquivo já foi conferido na pasta da execução, na hora da falha (a pasta pode ser
    /// descartável). Só [`crate::licoes`] liga isto; evento vindo de fora nunca.
    #[serde(default)]
    pub arquivo_conferido: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RegraCandidata {
    pub causa: String,
    pub vezes: usize,
    pub arquivos: Vec<String>,
    pub porques: Vec<String>,
    /// De onde vieram as ocorrências (os robôs que erraram), sem repetir.
    pub origens: Vec<String>,
}

/// Por que cada ocorrência ficou de fora (contagens).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Descartes {
    pub ruido: usize,
    pub sem_artefato: usize,
    pub sem_porque: usize,
    pub sem_arquivo: usize,
    pub fora_da_janela: usize,
    pub poucas_vezes: usize,
}

const RUIDO: &[&str] = &[
    "redteam",
    "ataque",
    "telemetria",
    "lembrete",
    "sintetico",
    "sintético",
];

fn eh_ruido(o: &Ocorrencia) -> bool {
    // Só a origem decide: uma causa real pode falar de "lembrete" ou "ataque".
    let origem = o.origem.to_lowercase();
    origem
        .split(|c: char| !c.is_alphanumeric())
        .any(|w| RUIDO.contains(&w))
}

/// Causa sem o que muda de uma vez para outra: números, hashes, caminhos e aspas.
pub fn causa_normalizada(texto: &str) -> String {
    let mut out = Vec::new();
    for palavra in texto.split_whitespace() {
        let p = palavra.trim_matches(|c: char| "\"'`()[]{},;:.".contains(c));
        let p = if p.contains('/') || p.contains('\\') {
            "<caminho>".to_string()
        } else if p.len() >= 7 && p.chars().all(|c| c.is_ascii_hexdigit()) {
            "<hash>".to_string()
        } else if p.chars().any(|c| c.is_ascii_digit()) {
            p.chars()
                .map(|c| if c.is_ascii_digit() { '#' } else { c })
                .collect::<String>()
                .split('#')
                .filter(|s| !s.is_empty())
                .collect::<Vec<_>>()
                .join("#")
                + "#"
        } else {
            p.to_lowercase()
        };
        if !p.is_empty() {
            out.push(p.to_lowercase());
        }
    }
    out.join(" ")
}

/// O arquivo citado existe dentro do repositório (sem sair dele)?
pub(crate) fn arquivo_existe(raiz: &Path, rel: &str) -> bool {
    let p = Path::new(rel);
    !rel.is_empty()
        && p.components()
            .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
        && raiz.join(p).is_file()
        // Um link simbólico dentro do repo não pode levar a um arquivo de fora.
        && match (raiz.canonicalize(), raiz.join(p).canonicalize()) {
            (Ok(r), Ok(a)) => a.starts_with(r),
            _ => false,
        }
}

/// 63.12: o que pode virar regra agora.
pub fn filtrar(
    ocorrencias: &[Ocorrencia],
    raiz: &Path,
    agora: DateTime<Utc>,
) -> (Vec<RegraCandidata>, Descartes) {
    let mut d = Descartes::default();
    let desde = agora - Duration::days(JANELA_DIAS);
    let mut grupos: BTreeMap<String, Vec<&Ocorrencia>> = BTreeMap::new();
    for o in ocorrencias {
        if eh_ruido(o) {
            d.ruido += 1;
        } else if !o.artefato.prova_falha() {
            d.sem_artefato += 1;
        } else if o.porque.trim().chars().count() < 10 {
            d.sem_porque += 1;
        } else if !o
            .arquivo
            .as_deref()
            .is_some_and(|a| o.arquivo_conferido || arquivo_existe(raiz, a))
        {
            d.sem_arquivo += 1;
        } else if o.quando < desde || o.quando > agora {
            d.fora_da_janela += 1;
        } else {
            grupos
                .entry(causa_normalizada(&o.causa))
                .or_default()
                .push(o);
        }
    }
    let mut regras = Vec::new();
    for (causa, v) in grupos {
        if v.len() < MIN_RECORRENCIAS {
            d.poucas_vezes += v.len();
            continue;
        }
        let mut arquivos: Vec<String> = v.iter().filter_map(|o| o.arquivo.clone()).collect();
        arquivos.sort();
        arquivos.dedup();
        let mut origens: Vec<String> = v.iter().map(|o| o.origem.clone()).collect();
        origens.sort();
        origens.dedup();
        regras.push(RegraCandidata {
            causa,
            vezes: v.len(),
            arquivos,
            porques: v.iter().map(|o| o.porque.trim().to_string()).collect(),
            origens,
        });
    }
    (regras, d)
}

/// 63.13: o que se sabe sobre o efeito de uma regra.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "efeito", rename_all = "snake_case")]
pub enum Efeito {
    /// Ainda sem tempo ou oportunidades para julgar.
    Cedo { dias: i64, oportunidades: usize },
    /// Um dia só concentra mais da metade das recorrências: não dá para concluir.
    SinalInvalido {
        dia: NaiveDate,
        de: usize,
        total: usize,
    },
    /// O erro parou ou caiu depois da regra.
    Funcionou {
        antes_por_dia: f64,
        depois_por_dia: f64,
    },
    /// Com tempo e oportunidades, o erro voltou no mesmo ritmo ou mais.
    Morta {
        antes_por_dia: f64,
        depois_por_dia: f64,
    },
}

/// Cruza as vezes em que a regra foi servida com as vezes em que o erro da causa apareceu.
/// `erros` são as datas do erro (antes e depois da regra).
pub fn efeito(servida: &[DateTime<Utc>], erros: &[DateTime<Utc>], agora: DateTime<Utc>) -> Efeito {
    let Some(&inicio) = servida.iter().min() else {
        return Efeito::Cedo {
            dias: 0,
            oportunidades: 0,
        };
    };
    let dias = (agora - inicio).num_days();
    let depois: Vec<&DateTime<Utc>> = erros.iter().filter(|t| **t >= inicio).collect();
    let antes: Vec<&DateTime<Utc>> = erros
        .iter()
        .filter(|t| **t < inicio && **t >= inicio - Duration::days(dias.max(1)))
        .collect();
    // Antes do prazo é cedo, até para chamar o sinal de inválido por um dia ruim.
    if dias < DIAS_PARA_JULGAR || servida.len() < OPORTUNIDADES_PARA_JULGAR {
        return Efeito::Cedo {
            dias,
            oportunidades: servida.len(),
        };
    }
    let mut por_dia: BTreeMap<NaiveDate, usize> = BTreeMap::new();
    for t in &depois {
        *por_dia.entry(t.date_naive()).or_default() += 1;
    }
    if let Some((dia, de)) = por_dia.iter().max_by_key(|(_, n)| **n) {
        if depois.len() >= 2 && *de * 2 > depois.len() {
            return Efeito::SinalInvalido {
                dia: *dia,
                de: *de,
                total: depois.len(),
            };
        }
    }
    let d = dias.max(1) as f64;
    let (a, b) = (antes.len() as f64 / d, depois.len() as f64 / d);
    // Erro que não voltou nenhuma vez é regra que funcionou, mesmo quando as falhas que a
    // criaram já saíram da janela de comparação (e `antes` ficou em zero).
    if depois.is_empty() || b < a {
        Efeito::Funcionou {
            antes_por_dia: a,
            depois_por_dia: b,
        }
    } else {
        Efeito::Morta {
            antes_por_dia: a,
            depois_por_dia: b,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn oc(dias_atras: i64, causa: &str, arq: &str) -> Ocorrencia {
        Ocorrencia {
            quando: Utc::now() - Duration::days(dias_atras),
            origem: "laco".into(),
            causa: causa.into(),
            porque: "o teste lê o relógio da máquina".into(),
            artefato: Artefato::TesteVermelho { nome: "t".into() },
            arquivo: Some(arq.into()),
            execucao: None,
            arquivo_conferido: false,
        }
    }

    #[test]
    fn arquivo_conferido_na_hora_da_falha_vale_sem_a_pasta() {
        let agora = Utc::now();
        let mut v: Vec<_> = (1..4).map(|d| oc(d, "falta a coluna x", "a.py")).collect();
        let vazia = Path::new("");
        assert!(filtrar(&v, vazia, agora).0.is_empty());
        for o in &mut v {
            o.arquivo_conferido = true;
        }
        let regras = filtrar(&v, vazia, agora).0;
        assert_eq!(regras.len(), 1);
        assert_eq!(regras[0].origens, ["laco"]);
    }

    #[test]
    fn erro_que_nao_voltou_nao_mata_a_regra() {
        let agora = Utc::now();
        let dia = |n: i64| agora - Duration::days(n);
        let servida: Vec<_> = (0..15).map(dia).collect();
        // As falhas que criaram a regra ficaram fora da janela de comparação.
        let erros = [dia(40), dia(41), dia(42)];
        assert!(matches!(
            efeito(&servida, &erros, agora),
            Efeito::Funcionou { .. }
        ));
    }

    #[cfg(unix)]
    #[test]
    fn link_simbolico_para_fora_do_repo_nao_conta_como_arquivo() {
        let fora = tempfile::tempdir().unwrap();
        std::fs::write(fora.path().join("x.rs"), "").unwrap();
        let d = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink(fora.path().join("x.rs"), d.path().join("link.rs")).unwrap();
        std::fs::write(d.path().join("dentro.rs"), "").unwrap();
        assert!(!arquivo_existe(d.path(), "link.rs"));
        assert!(arquivo_existe(d.path(), "dentro.rs"));
    }

    #[test]
    fn ruido_vem_da_origem_e_nao_da_causa() {
        let mut o = oc(1, "falha ao gerar lembrete do relatório", "src/a.rs");
        assert!(!eh_ruido(&o));
        o.origem = "redteam-noturno".into();
        assert!(eh_ruido(&o));
    }

    #[test]
    fn so_vira_regra_com_prova_e_tres_vezes_em_30_dias() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join("src")).unwrap();
        std::fs::write(d.path().join("src/a.rs"), "").unwrap();
        let agora = Utc::now();
        let mut v = vec![
            oc(1, "timeout no teste 4512 em /tmp/x", "src/a.rs"),
            oc(5, "Timeout no teste 77 em /var/y", "src/a.rs"),
            oc(20, "timeout no teste 9 em C:\\z", "src/a.rs"),
            // Fora da janela, ruído, sem prova, arquivo que não existe ou sai da pasta.
            oc(40, "timeout no teste 1 em /a", "src/a.rs"),
        ];
        let mut r = oc(1, "timeout no teste 2 em /b", "src/a.rs");
        r.origem = "redteam".into();
        v.push(r);
        let mut s = oc(1, "timeout no teste 3 em /c", "src/a.rs");
        s.artefato = Artefato::Nenhum;
        v.push(s);
        // Saída 0 é sucesso, não prova de falha (152).
        let mut zero = oc(1, "timeout no teste 7 em /g", "src/a.rs");
        zero.artefato = Artefato::SaidaNaoZero { codigo: 0 };
        v.push(zero);
        v.push(oc(1, "timeout no teste 4 em /d", "src/nao_existe.rs"));
        v.push(oc(1, "timeout no teste 5 em /e", "../fora.rs"));
        let mut p = oc(1, "timeout no teste 6 em /f", "src/a.rs");
        p.porque = "sei lá".into();
        v.push(p);
        v.push(oc(2, "outra causa qualquer", "src/a.rs"));

        let (regras, desc) = filtrar(&v, d.path(), agora);
        assert_eq!(regras.len(), 1, "{regras:?}");
        assert_eq!(regras[0].vezes, 3);
        assert_eq!(regras[0].causa, "timeout no teste # em <caminho>");
        assert_eq!(
            desc,
            Descartes {
                ruido: 1,
                sem_artefato: 2,
                sem_porque: 1,
                sem_arquivo: 2,
                fora_da_janela: 1,
                poucas_vezes: 1,
            }
        );
    }

    #[test]
    fn efeito_precisa_de_tempo_oportunidades_e_sinal_espalhado() {
        let agora = Utc::now();
        let dia = |n: i64| agora - Duration::days(n);
        let servida: Vec<_> = (0..20).map(|i| dia(20 - i)).collect();
        // Antes da regra: 1 erro por dia nos 20 dias anteriores. Depois: 2 erros.
        let mut erros: Vec<_> = (21..41).map(dia).collect();
        erros.extend([dia(15), dia(5)]);
        assert!(matches!(
            efeito(&servida, &erros, agora),
            Efeito::Funcionou { .. }
        ));

        // Mesmo ritmo depois: morta (com 20 dias e 20 oportunidades).
        let mut ruim: Vec<_> = (21..41).map(dia).collect();
        ruim.extend((1..=20).map(dia));
        assert!(matches!(
            efeito(&servida, &ruim, agora),
            Efeito::Morta { .. }
        ));

        // Pouco tempo: cedo, mesmo com o erro voltando.
        assert!(matches!(
            efeito(&servida[15..], &ruim, agora),
            Efeito::Cedo { .. }
        ));

        // Surto num dia só: sinal inválido.
        let mut surto: Vec<_> = (21..41).map(dia).collect();
        surto.extend([dia(3), dia(3), dia(3), dia(8)]);
        assert!(matches!(
            efeito(&servida, &surto, agora),
            Efeito::SinalInvalido {
                de: 3,
                total: 4,
                ..
            }
        ));
    }
}
