//! Mapa do que automatizar (F47.2): rubrica de 4 perguntas (0, 1 ou 2 cada) e o tempo gasto
//! por mês ordenam as tarefas por ganho (nota/8 × minutos). Tarefa em que errar é caro nunca
//! fica no topo sem aviso; a primeira segura vira a sugestão de próxima skill (47.1).
//! `sugerir` propõe tarefas e minutos a partir do uso real, agrupando usos parecidos.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

/// Uma tarefa avaliada pela pessoa.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq)]
pub struct Tarefa {
    pub nome: String,
    pub repete: u8,
    pub regra: u8,
    pub digital: u8,
    pub erro_barato: u8,
    #[serde(default)]
    pub minutos_por_mes: f64,
}

/// As 4 perguntas, na ordem dos campos.
pub const PERGUNTAS: [&str; 4] = [
    "Repete? (0 = raro, 1 = todo mês, 2 = toda semana ou mais)",
    "Tem regra clara? (0 = sempre é julgamento, 1 = quase sempre igual, 2 = sempre igual)",
    "É digital? (0 = papel ou presencial, 1 = misto, 2 = tudo no computador)",
    "Errar é barato? (0 = caro, 1 = médio, 2 = barato e fácil de desfazer)",
];

const ERRO_CARO: &str = "errar é caro: automatize só com aprovação humana em cada passo";
const NAO_DIGITAL: &str = "não é digital: precisa de uma ponte (planilha, e-mail, foto) antes";

/// Uma linha do mapa.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Linha {
    pub nome: String,
    /// 0 a 8.
    pub nota: u8,
    pub minutos_por_mes: f64,
    /// nota/8 × minutos, 1 casa.
    pub ganho: f64,
    pub aviso: Option<String>,
    pub proxima_skill: String,
}

/// Uma execução terminada, com o tempo em que o zylos trabalhou nela.
pub struct Uso {
    pub tarefa: String,
    pub conversa: Option<String>,
    /// segundos desde 1970
    pub inicio: i64,
    pub minutos: f64,
}

/// Uma tarefa que se repete no uso. "Tem regra clara?" e "errar é barato?" só a pessoa sabe responder.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Sugestao {
    pub nome: String,
    pub vezes: usize,
    pub minutos_por_mes: f64,
    pub repete: u8,
    pub digital: u8,
}

/// Palavras significativas: minúsculas, separadas por tudo que não é letra, 4 letras ou mais, só as primeiras 60.
fn palavras_significativas(tarefa: &str) -> BTreeSet<String> {
    tarefa
        .to_lowercase()
        .split(|c: char| !c.is_alphabetic())
        .filter(|p| p.chars().count() >= 4)
        .take(60)
        .map(str::to_owned)
        .collect()
}

/// Minutos não finitos ou negativos contam 0.
fn minutos_validos(minutos: f64) -> f64 {
    if minutos.is_finite() && minutos >= 0.0 {
        minutos
    } else {
        0.0
    }
}

/// Jaccard >= 0,5, em conta inteira: comuns*2 >= união.
fn parecidas(a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
    let comuns = a.intersection(b).count();
    let uniao = a.len() + b.len() - comuns;
    comuns * 2 >= uniao
}

/// Primeira linha não vazia, espaços repetidos juntados, até 80 caracteres, com "…" no fim se cortou.
fn nome_do_grupo(tarefa: &str) -> String {
    let linha = tarefa.lines().find(|l| !l.trim().is_empty()).unwrap_or("");
    let nome: String = linha.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut chars = nome.chars();
    let mut cortado = String::new();
    for _ in 0..79 {
        match chars.next() {
            Some(c) => cortado.push(c),
            None => break,
        }
    }
    if chars.next().is_some() {
        cortado.push('…');
    }
    cortado
}

struct Grupo {
    palavras: BTreeSet<String>,
    vezes: usize,
    minutos: f64,
    dias: BTreeSet<i64>,
    tarefa_recente: String,
}

pub fn sugerir(usos: &[Uso], dias: u32) -> Vec<Sugestao> {
    let mut ordenados: Vec<&Uso> = usos.iter().collect();
    ordenados.sort_by_key(|u| u.inicio);
    let mut grupos: Vec<Grupo> = Vec::new();
    // Último uso de cada conversa: (início, índice do grupo ou None).
    let mut ultimo: std::collections::HashMap<&str, (i64, Option<usize>)> =
        std::collections::HashMap::new();
    for uso in ordenados {
        let palavras = palavras_significativas(&uso.tarefa);
        if palavras.len() < 2 {
            // Continuação: soma os minutos no grupo do último uso da mesma conversa.
            if let Some(conversa) = &uso.conversa {
                if let Some((inicio_anterior, grupo)) = ultimo.get(conversa.as_str()) {
                    if uso.inicio - *inicio_anterior <= 1800 {
                        if let Some(i) = grupo {
                            grupos[*i].minutos += minutos_validos(uso.minutos);
                        }
                        ultimo.insert(conversa.as_str(), (uso.inicio, *grupo));
                    }
                }
            }
            continue;
        }
        let indice = grupos
            .iter()
            .position(|g| parecidas(&g.palavras, &palavras));
        let indice = match indice {
            Some(i) => i,
            None => {
                grupos.push(Grupo {
                    palavras: palavras.clone(),
                    vezes: 0,
                    minutos: 0.0,
                    dias: BTreeSet::new(),
                    tarefa_recente: String::new(),
                });
                grupos.len() - 1
            }
        };
        let g = &mut grupos[indice];
        g.vezes += 1;
        g.minutos += minutos_validos(uso.minutos);
        g.dias.insert(uso.inicio.div_euclid(86_400));
        g.tarefa_recente = uso.tarefa.clone();
        if let Some(conversa) = &uso.conversa {
            ultimo.insert(conversa.as_str(), (uso.inicio, Some(indice)));
        }
    }
    let dias = dias.max(1);
    let mut sugestoes: Vec<Sugestao> = grupos
        .into_iter()
        .filter(|g| g.vezes >= 2)
        .map(|g| {
            let por_mes = g.minutos * 30.0 / f64::from(dias);
            let dias_por_mes = g.dias.len() as f64 * 30.0 / f64::from(dias);
            let repete = if dias_por_mes >= 4.0 {
                2
            } else if g.dias.len() >= 2 && dias_por_mes >= 1.0 {
                1
            } else {
                0
            };
            Sugestao {
                nome: nome_do_grupo(&g.tarefa_recente),
                vezes: g.vezes,
                minutos_por_mes: (por_mes * 10.0).round() / 10.0,
                repete,
                digital: 2,
            }
        })
        .collect();
    sugestoes.sort_by(|a, b| {
        b.minutos_por_mes
            .total_cmp(&a.minutos_por_mes)
            .then_with(|| a.nome.cmp(&b.nome))
    });
    sugestoes.truncate(20);
    sugestoes
}

pub fn validar(t: &Tarefa) -> Result<(), String> {
    if t.nome.trim().is_empty() {
        return Err("tarefa sem nome".into());
    }
    let notas = [
        ("repete", t.repete),
        ("regra", t.regra),
        ("digital", t.digital),
        ("erro_barato", t.erro_barato),
    ];
    if let Some((campo, v)) = notas.iter().find(|(_, v)| *v > 2) {
        return Err(format!("'{}': {campo} = {v}, use 0, 1 ou 2", t.nome));
    }
    if !t.minutos_por_mes.is_finite() || t.minutos_por_mes < 0.0 {
        return Err(format!(
            "'{}': minutos_por_mes tem que ser 0 ou mais",
            t.nome
        ));
    }
    Ok(())
}

/// Minúsculas, só `[a-z0-9]`, o resto vira um `-`; até 64; vazio vira "tarefa".
fn slug(nome: &str) -> String {
    let s = nome
        .to_lowercase()
        .split(|c: char| !(c.is_ascii_lowercase() || c.is_ascii_digit()))
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    let s: String = s.chars().take(64).collect();
    match s.trim_end_matches('-') {
        "" => "tarefa".into(),
        t => t.into(),
    }
}

pub fn mapa(tarefas: &[Tarefa]) -> Result<Vec<Linha>, String> {
    tarefas.iter().try_for_each(validar)?;
    let mut linhas: Vec<Linha> = tarefas
        .iter()
        .map(|t| {
            let nota = t.repete + t.regra + t.digital + t.erro_barato;
            let avisos: Vec<&str> = [
                (t.erro_barato == 0, ERRO_CARO),
                (t.digital == 0, NAO_DIGITAL),
            ]
            .into_iter()
            .filter_map(|(sim, a)| sim.then_some(a))
            .collect();
            Linha {
                nome: t.nome.clone(),
                nota,
                minutos_por_mes: t.minutos_por_mes,
                ganho: (f64::from(nota) / 8.0 * t.minutos_por_mes * 10.0).round() / 10.0,
                aviso: (!avisos.is_empty()).then(|| avisos.join("; ")),
                proxima_skill: format!("zylos entrevistar {}", slug(&t.nome)),
            }
        })
        .collect();
    linhas.sort_by(|a, b| {
        b.ganho
            .total_cmp(&a.ganho)
            .then_with(|| a.nome.cmp(&b.nome))
    });
    // Errar caro no topo: desce para logo depois da primeira tarefa segura.
    let cara = |l: &Linha| l.aviso.as_deref().is_some_and(|a| a.starts_with(ERRO_CARO));
    if linhas.first().is_some_and(cara) {
        if let Some(segura) = linhas.iter().position(|l| !cara(l)) {
            let topo = linhas.remove(0);
            linhas.insert(segura, topo);
        }
    }
    Ok(linhas)
}

pub fn texto(linhas: &[Linha]) -> String {
    let mut s = String::new();
    for (i, l) in linhas.iter().enumerate() {
        s.push_str(&format!(
            "{}. {} — nota {}/8, {} min/mês, ganho {}",
            i + 1,
            l.nome,
            l.nota,
            l.minutos_por_mes,
            l.ganho
        ));
        if let Some(a) = &l.aviso {
            s.push_str(&format!(" ⚠ {a}"));
        }
        s.push('\n');
    }
    if let Some(l) = linhas.iter().find(|l| l.aviso.is_none()).or(linhas.first()) {
        s.push_str(&format!("Próxima skill: {}\n", l.proxima_skill));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn t(nome: &str, n: [u8; 4], minutos_por_mes: f64) -> Tarefa {
        Tarefa {
            nome: nome.into(),
            repete: n[0],
            regra: n[1],
            digital: n[2],
            erro_barato: n[3],
            minutos_por_mes,
        }
    }

    #[test]
    fn ordem_segue_nota_vezes_tempo() {
        let m = mapa(&[
            t("C", [2, 2, 2, 1], 20.0),
            t("A", [2, 2, 2, 2], 60.0),
            t("B", [1, 1, 1, 1], 40.0),
        ])
        .unwrap();
        let ordem: Vec<(&str, f64)> = m.iter().map(|l| (l.nome.as_str(), l.ganho)).collect();
        assert_eq!(ordem, [("A", 60.0), ("B", 20.0), ("C", 17.5)]);
        assert!(texto(&m).ends_with("Próxima skill: zylos entrevistar a\n"));
    }

    #[test]
    fn erro_caro_nao_fica_no_topo_sem_aviso() {
        let m = mapa(&[
            t("Pagar fornecedor", [2, 2, 2, 0], 300.0),
            t("Segura", [1, 1, 1, 2], 50.0),
            t("Outra", [1, 1, 1, 2], 10.0),
        ])
        .unwrap();
        let nomes: Vec<&str> = m.iter().map(|l| l.nome.as_str()).collect();
        assert_eq!(nomes, ["Segura", "Pagar fornecedor", "Outra"]);
        assert!(m[1].aviso.as_deref().unwrap().starts_with("errar é caro"));
        // Só tarefas caras: fica no topo, mas com aviso.
        let so_caras = mapa(&[t("X", [2, 2, 0, 0], 10.0)]).unwrap();
        assert_eq!(
            so_caras[0].aviso.as_deref(),
            Some(format!("{ERRO_CARO}; {NAO_DIGITAL}").as_str())
        );
    }

    #[test]
    fn nota_fora_da_rubrica_da_erro() {
        assert!(mapa(&[t("Ruim", [2, 3, 2, 2], 10.0)])
            .unwrap_err()
            .contains("regra = 3"));
        assert!(mapa(&[t("Ruim", [2, 2, 2, 2], -1.0)]).is_err());
        assert!(mapa(&[t(" ", [0, 0, 0, 0], 0.0)]).is_err());
    }

    fn uso(tarefa: &str, conversa: Option<&str>, inicio: i64, minutos: f64) -> Uso {
        Uso {
            tarefa: tarefa.into(),
            conversa: conversa.map(str::to_owned),
            inicio,
            minutos,
        }
    }

    #[test]
    fn parecidas_com_numero_diferente_se_juntam_e_vez_unica_sai() {
        let s = sugerir(
            &[
                uso("relatorio de vendas 2024", None, 0, 10.0),
                uso("relatorio de vendas 2025", None, 86_400, 20.0),
                uso("pagar fornecedor mensal", None, 172_800, 5.0),
            ],
            30,
        );
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].nome, "relatorio de vendas 2025");
        assert_eq!(s[0].vezes, 2);
        assert_eq!(s[0].minutos_por_mes, 30.0);
        assert_eq!(s[0].repete, 1);
        assert_eq!(s[0].digital, 2);
    }

    #[test]
    fn continuacao_soma_sem_contar_vez() {
        let s = sugerir(
            &[
                uso("relatorio de vendas mensal", Some("a"), 0, 10.0),
                uso("continue", Some("a"), 600, 5.0),
                uso("relatorio de vendas mensal", Some("a"), 86_400, 10.0),
            ],
            30,
        );
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].vezes, 2);
        assert_eq!(s[0].minutos_por_mes, 25.0);
    }

    #[test]
    fn continuacao_fora_do_prazo_ou_de_outra_conversa_nao_soma() {
        let s = sugerir(
            &[
                uso("relatorio de vendas mensal", Some("a"), 0, 10.0),
                uso("continue", Some("a"), 31 * 60, 5.0),
                uso("relatorio de vendas mensal", Some("a"), 86_400, 10.0),
                uso("continue", Some("b"), 86_400 + 600, 7.0),
            ],
            30,
        );
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].vezes, 2);
        assert_eq!(s[0].minutos_por_mes, 20.0);
    }

    #[test]
    fn repete_1_e_0_e_minutos_nao_finitos_contam_zero() {
        let s = sugerir(
            &[
                uso("relatorio de vendas mensal", None, 0, f64::NAN),
                uso("relatorio de vendas mensal", None, 86_400, -3.0),
                uso("relatorio de vendas mensal", None, 172_800, 10.0),
            ],
            30,
        );
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].vezes, 3);
        assert_eq!(s[0].minutos_por_mes, 10.0);
        assert_eq!(s[0].repete, 1);
        let s = sugerir(
            &[
                uso("relatorio de vendas mensal", None, 0, 10.0),
                uso("relatorio de vendas mensal", None, 86_400, 10.0),
            ],
            90,
        );
        assert_eq!(s[0].repete, 0);
    }

    #[test]
    fn nome_cortado_em_80_com_acento() {
        let tarefa = format!("relatorio de vendas mensal {}", "ç".repeat(100));
        let s = sugerir(
            &[
                uso(&tarefa, None, 0, 10.0),
                uso(&tarefa, None, 86_400, 10.0),
            ],
            30,
        );
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].nome.chars().count(), 80);
        assert!(s[0].nome.ends_with('…'));
    }

    #[test]
    fn slug_da_proxima_skill() {
        assert_eq!(
            slug("Relatório Mensal / Vendas!"),
            "relat-rio-mensal-vendas"
        );
        assert_eq!(slug("!!!"), "tarefa");
    }
}
