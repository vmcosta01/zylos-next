//! 68.15: antes de entregar a resposta, o código confere quais partes de um documento grande
//! ficaram sem leitura, pelo rastro que `documentos.*` deixa em cada passo.

use std::collections::BTreeSet;
use std::sync::LazyLock;

use regex::Regex;
use serde::Serialize;

/// O que uma chamada de `documentos.*` deixou no passo.
pub struct Leitura<'a> {
    pub rastro: &'a serde_json::Value,
    pub no_programa: bool,
}

/// Resumo do que foi lido de um documento.
#[derive(Serialize, Debug, Clone, PartialEq, Eq)]
pub struct Documento {
    pub nome: String,
    pub partes: u32,
    pub pelo_modelo: BTreeSet<u32>,
    pub pelo_programa: BTreeSet<u32>,
    pub procurou: bool,
    /// Um programa abriu o arquivo por outra ferramenta, que não conta partes.
    pub por_fora: bool,
}

impl Documento {
    /// Só o nome do arquivo, sem as pastas.
    pub fn arquivo(&self) -> &str {
        self.nome.rsplit('/').next().unwrap_or(&self.nome)
    }

    /// Partes que não estão em nenhum dos dois conjuntos.
    pub fn faltam(&self) -> Vec<u32> {
        (1..=self.partes)
            .filter(|n| !self.pelo_modelo.contains(n) && !self.pelo_programa.contains(n))
            .collect()
    }
}

/// Mais que isso não é documento: é rastro estragado.
const MAX_PARTES: u64 = 1_000_000;

/// Junta as leituras por documento, na ordem em que apareceram.
pub fn juntar(leituras: &[Leitura]) -> Vec<Documento> {
    let mut docs: Vec<(String, Documento)> = Vec::new();
    for l in leituras {
        let r = l.rastro;
        let (Some(nome), Some(impressao), Some(partes)) = (
            r["documento"].as_str(),
            r["impressao"].as_str(),
            r["partes"]
                .as_u64()
                .filter(|n| (1..=MAX_PARTES).contains(n)),
        ) else {
            continue;
        };

        let novo = || {
            let d = Documento {
                nome: nome.to_string(),
                partes: partes as u32,
                pelo_modelo: BTreeSet::new(),
                pelo_programa: BTreeSet::new(),
                procurou: false,
                por_fora: false,
            };
            (impressao.to_string(), d)
        };

        let i = match docs.iter().position(|(_, d)| d.nome == nome) {
            Some(i) => {
                // Outra impressão: o arquivo mudou, e o que se leu dele não vale mais.
                if docs[i].0 != impressao {
                    docs[i] = novo();
                }
                i
            }
            None => {
                docs.push(novo());
                docs.len() - 1
            }
        };

        let d = &mut docs[i].1;
        match r["acao"].as_str() {
            Some("procurar") => d.procurou = true,
            Some("ler") => {
                let ate = &r[if l.no_programa { "ate" } else { "mostrou_ate" }];
                let (Some(de), Some(ate)) = (r["de"].as_u64(), ate.as_u64()) else {
                    continue;
                };
                let cortada = !l.no_programa && r["cortada"].as_bool() == Some(true);
                if de == 0 || ate > partes || cortada {
                    continue;
                }
                let lidas = if l.no_programa {
                    &mut d.pelo_programa
                } else {
                    &mut d.pelo_modelo
                };
                lidas.extend(de as u32..=ate as u32);
            }
            _ => {}
        }
    }
    docs.into_iter().map(|(_, d)| d).collect()
}

/// Começo da nota que volta ao modelo.
pub const NOTA: &str = "[documento sem ler]";

/// Decisão do laço: entregar ou voltar para ler o que falta.
pub enum Decisao {
    Entregar(Option<String>),
    Voltar(String),
}

static RE_QUER_TUDO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r"(?i)\b(resuma|resumo|resumir|todos|todas|tudo|inteiro|inteira|completo|completa|integral|na\s+íntegra|na\s+integra|liste|listar|enumere|analise|analisar|análise|revise|revisar|compare|comparar|quantos|quantas|nenhum|do\s+começo\s+ao\s+fim|do\s+comeco\s+ao\s+fim|sem\s+perder\s+nada|cada)\b",
    )
    .expect("regex")
});

/// O pedido exige o documento inteiro?
pub fn quer_tudo(tarefa: &str) -> bool {
    RE_QUER_TUDO.is_match(tarefa)
}

/// Números em faixas para gente ler: `1 a 3, 7, 9 e 10`.
pub fn faixas(ns: &[u32]) -> String {
    const MAX: usize = 12;
    let mut grupos: Vec<(u32, u32)> = Vec::new();
    for &n in ns {
        match grupos.last_mut() {
            Some((_, fim)) if *fim + 1 == n => *fim = n,
            _ => grupos.push((n, n)),
        }
    }
    let mut pedacos: Vec<(String, u32)> = Vec::new();
    for (a, b) in grupos {
        if b - a >= 2 {
            pedacos.push((format!("{a} a {b}"), b - a + 1));
        } else {
            pedacos.extend((a..=b).map(|n| (n.to_string(), 1)));
        }
    }
    let resto: u32 = pedacos.iter().skip(MAX).map(|(_, n)| n).sum();
    let mut textos: Vec<String> = pedacos.into_iter().take(MAX).map(|(t, _)| t).collect();
    if resto > 0 {
        let nome = if resto == 1 { "parte" } else { "partes" };
        textos.push(format!("mais {resto} {nome}"));
    }
    match textos.split_last() {
        Some((fim, [])) => fim.clone(),
        Some((fim, comeco)) => format!("{} e {fim}", comeco.join(", ")),
        None => String::new(),
    }
}

/// Decide se entrega a resposta ou volta para ler o que falta.
pub fn decidir(docs: &[Documento], tarefa: &str, ja_voltou: &mut bool) -> Decisao {
    let quer_tudo = quer_tudo(tarefa);
    let pendentes: Vec<&Documento> = docs
        .iter()
        .filter(|d| !d.por_fora && !d.faltam().is_empty() && (quer_tudo || !d.procurou))
        .collect();
    if pendentes.is_empty() {
        return Decisao::Entregar(None);
    }
    if quer_tudo && !*ja_voltou {
        *ja_voltou = true;
        return Decisao::Voltar(nota(&pendentes));
    }
    Decisao::Entregar(Some(aviso(&pendentes)))
}

fn nota(docs: &[&Documento]) -> String {
    let mut s = String::from(NOTA);
    s.push_str(" A pessoa pediu o documento inteiro, e sobrou parte sem leitura:\n");
    for d in docs {
        let faltam = d.faltam();
        let lidas = d.partes - faltam.len() as u32;
        s.push_str(&format!(
            "- \"{}\": lidas {} de {} partes; faltam {}\n",
            nome_limpo(&d.nome),
            lidas,
            d.partes,
            faixas(&faltam)
        ));
    }
    s.push_str(
        "Leia o que falta com documentos.ler (de, ate). Num programa, documentos.ler traz tudo de uma vez, e dá para mandar pedaços a modelo.perguntar, se existir. O que não der para ler, diga na resposta. Devolva a resposta inteira de novo, sem comentar esta conferência.",
    );
    s
}

fn aviso(docs: &[&Documento]) -> String {
    let mut partes: Vec<String> = Vec::new();
    for d in docs {
        let faltam = d.faltam();
        let lidas = d.partes - faltam.len() as u32;
        if lidas == 0 {
            partes.push(format!(
                "⚠️ Aviso: não li nenhuma das {} partes de \"{}\".",
                d.partes,
                nome_limpo(&d.nome)
            ));
        } else {
            let mut s = format!(
                "⚠️ Aviso: li {} das {} partes de \"{}\".",
                lidas,
                d.partes,
                nome_limpo(&d.nome)
            );
            if faltam.len() == 1 {
                s.push_str(&format!(" Ficou sem leitura a parte {}.", faltam[0]));
            } else {
                s.push_str(&format!(
                    " Ficaram sem leitura as partes {}.",
                    faixas(&faltam)
                ));
            }
            partes.push(s);
        }
    }
    partes.join("\n\n")
}

fn nome_limpo(nome: &str) -> String {
    nome.chars()
        .filter(|c| !matches!(c, '"' | '“' | '”'))
        .map(|c| if c.is_control() { ' ' } else { c })
        .take(120)
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn rastro(
        impressao: &str,
        partes: u64,
        acao: &str,
        de: u64,
        ate: u64,
        mostrou_ate: Option<u64>,
        cortada: Option<bool>,
    ) -> serde_json::Value {
        let mut v = serde_json::json!({
            "documento": "autos.pdf",
            "impressao": impressao,
            "partes": partes,
            "acao": acao,
            "de": de,
            "ate": ate,
        });
        if let Some(m) = mostrou_ate {
            v["mostrou_ate"] = serde_json::json!(m);
        }
        if let Some(c) = cortada {
            v["cortada"] = serde_json::json!(c);
        }
        v
    }

    #[test]
    fn leitura_direta_conta_so_o_mostrado_e_cortada_nao_conta() {
        let r1 = rastro("ab12", 40, "ler", 1, 40, Some(2), None);
        let r2 = rastro("ab12", 40, "ler", 3, 40, Some(5), Some(true));
        let docs = juntar(&[
            Leitura {
                rastro: &r1,
                no_programa: false,
            },
            Leitura {
                rastro: &r2,
                no_programa: false,
            },
        ]);
        assert_eq!(docs.len(), 1);
        assert_eq!(
            docs[0].pelo_modelo,
            [1, 2].into_iter().collect::<BTreeSet<_>>()
        );
        assert!(docs[0].pelo_programa.is_empty());
    }

    #[test]
    fn programa_conta_a_faixa_pedida() {
        let r = rastro("ab12", 40, "ler", 5, 9, None, None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: true,
        }]);
        assert_eq!(
            docs[0].pelo_programa,
            [5, 6, 7, 8, 9].into_iter().collect::<BTreeSet<_>>()
        );
        assert!(docs[0].pelo_modelo.is_empty());
    }

    #[test]
    fn documento_que_mudou_zera() {
        let r1 = rastro("ab12", 40, "ler", 1, 40, Some(2), None);
        let r2 = rastro("cd34", 50, "ler", 1, 50, Some(1), None);
        let docs = juntar(&[
            Leitura {
                rastro: &r1,
                no_programa: false,
            },
            Leitura {
                rastro: &r2,
                no_programa: false,
            },
        ]);
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].partes, 50);
        assert_eq!(
            docs[0].pelo_modelo,
            [1].into_iter().collect::<BTreeSet<_>>()
        );
    }

    #[test]
    fn faixas_varios_casos() {
        assert_eq!(faixas(&[1, 2, 3, 7, 9, 10]), "1 a 3, 7, 9 e 10");
        assert_eq!(faixas(&[1]), "1");
        assert_eq!(faixas(&[1, 2]), "1 e 2");
        assert_eq!(faixas(&[1, 2, 3]), "1 a 3");
        assert_eq!(faixas(&[1, 3, 5]), "1, 3 e 5");
        assert_eq!(faixas(&[1, 2, 4, 5, 6]), "1, 2 e 4 a 6");
        assert_eq!(faixas(&[]), "");
        let muitos: Vec<u32> = (1..=20).collect();
        assert_eq!(faixas(&muitos), "1 a 20");
        let isolados: Vec<u32> = (1..=20).map(|n| n * 2).collect();
        assert_eq!(
            faixas(&isolados),
            "2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24 e mais 8 partes"
        );
    }

    #[test]
    fn decidir_volta_uma_vez_e_depois_avisa() {
        let r = rastro("ab12", 40, "ler", 1, 40, Some(2), None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: false,
        }]);
        let mut ja_voltou = false;
        match decidir(&docs, "resuma o documento", &mut ja_voltou) {
            Decisao::Voltar(nota) => {
                assert!(nota.starts_with(NOTA));
                assert!(nota.contains("autos.pdf"));
            }
            Decisao::Entregar(_) => panic!("esperava Voltar"),
        }
        assert!(ja_voltou);
        match decidir(&docs, "resuma o documento", &mut ja_voltou) {
            Decisao::Entregar(Some(aviso)) => {
                assert!(aviso.contains("li 2 das 40 partes"));
            }
            _ => panic!("esperava Entregar com aviso"),
        }
    }

    #[test]
    fn busca_sem_quer_tudo_nao_avisa() {
        let r = rastro("ab12", 40, "procurar", 1, 40, None, None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: false,
        }]);
        assert!(docs[0].procurou);
        let mut ja_voltou = false;
        match decidir(&docs, "o que diz o documento?", &mut ja_voltou) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava Entregar(None)"),
        }
    }

    #[test]
    fn tudo_lido_nao_diz_nada() {
        let r = rastro("ab12", 3, "ler", 1, 3, Some(3), None);
        let docs = juntar(&[Leitura {
            rastro: &r,
            no_programa: false,
        }]);
        let mut ja_voltou = false;
        match decidir(&docs, "resuma", &mut ja_voltou) {
            Decisao::Entregar(None) => {}
            _ => panic!("esperava Entregar(None)"),
        }
    }

    #[test]
    fn rastro_estranho_nao_quebra() {
        let r1 = serde_json::json!({"documento": "x.pdf"});
        let r2 = serde_json::json!({"documento": "x.pdf", "impressao": "a", "partes": 2000000, "acao": "ler", "de": 1, "ate": 10, "mostrou_ate": 2});
        let r3 = serde_json::json!({"documento": "x.pdf", "impressao": "a", "partes": 10, "acao": "ler", "de": 5, "ate": 3, "mostrou_ate": 2});
        let docs = juntar(&[
            Leitura {
                rastro: &r1,
                no_programa: false,
            },
            Leitura {
                rastro: &r2,
                no_programa: false,
            },
            Leitura {
                rastro: &r3,
                no_programa: false,
            },
        ]);
        // A faixa ao contrário não conta como leitura, mas o documento foi aberto.
        assert_eq!(docs.len(), 1);
        assert_eq!(docs[0].faltam().len(), 10);
    }
}
