//! Nota de economia com travas (F57.12): a régua que diz se uma mudança que corta contexto
//! (F44, F52, 56.4) economiza de verdade, sem que a economia venha de jogar fora informação.
//!
//! - **M1 (sem modelo):** reprocessa execuções já gravadas com a regra de corte em teste. Só
//!   saídas acima de 4 KB entram na nota, em faixas, com o "custo de reler" quando o corte
//!   tirou algo que a conversa usou depois. As saídas pequenas não podem piorar mais de 1%.
//! - **M2 (com modelo real):** linhas A/B das pontas "sem" e "com". Nenhuma tarefa pode passar
//!   a falhar, tarefa que falha conta economia zero ou negativa, tarefas pequenas gastam no
//!   máximo 102% do antes. Linhas negativas continuam na tabela.
//!
//! Tudo é determinístico: as mesmas execuções dão sempre o mesmo número. O código da régua é
//! travado por hash ([`hash_regua`]): mudá-la exige revisar e trocar o hash conferido no teste.

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use zylos_agente::Execucao;
use zylos_pensar::conversa::{Mensagem, Parte};

/// Saídas acima disto entram na nota; as menores só entram na trava das pequenas.
pub const LIMIAR_BYTES: usize = 4 * 1024;
/// Custo fixo, em bytes, de uma chamada para reler o que foi cortado.
pub const CUSTO_CHAMADA_RELER: usize = 200;

/// A regra de corte em teste: dado o nome da ferramenta e o texto da saída, o texto que o
/// modelo passaria a ver (`None` = a regra não mexe).
pub trait Regra {
    fn nome(&self) -> &str;
    fn aplicar(&self, ferramenta: &str, texto: &str) -> Option<String>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Faixa {
    De4a16Kb,
    De16a64Kb,
    Acima64Kb,
}

impl Faixa {
    /// A faixa de uma saída de `bytes`; `None` para as pequenas.
    pub fn de(bytes: usize) -> Option<Faixa> {
        match bytes {
            b if b <= LIMIAR_BYTES => None,
            b if b <= 16 * 1024 => Some(Faixa::De4a16Kb),
            b if b <= 64 * 1024 => Some(Faixa::De16a64Kb),
            _ => Some(Faixa::Acima64Kb),
        }
    }

    pub fn rotulo(self) -> &'static str {
        match self {
            Faixa::De4a16Kb => "4-16 KB",
            Faixa::De16a64Kb => "16-64 KB",
            Faixa::Acima64Kb => ">64 KB",
        }
    }
}

/// Uma saída grande reprocessada. A economia pode ser negativa e a linha continua na tabela.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LinhaM1 {
    pub execucao: String,
    pub ferramenta: String,
    pub faixa: Faixa,
    pub antes: usize,
    pub depois: usize,
    pub reler: usize,
}

impl LinhaM1 {
    pub fn economia(&self) -> i64 {
        self.antes as i64 - self.depois as i64 - self.reler as i64
    }
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NotaM1 {
    pub regra: String,
    pub hash_regua: String,
    pub linhas: Vec<LinhaM1>,
    /// Bytes das saídas pequenas antes e depois da regra.
    pub pequenas_antes: usize,
    pub pequenas_depois: usize,
    /// Travas violadas, em português.
    pub travas: Vec<String>,
}

fn fracao(economia: i64, antes: i64) -> f64 {
    if antes == 0 {
        return 0.0;
    }
    economia as f64 / antes as f64
}

impl NotaM1 {
    /// (antes − depois − reler) / antes, somando as linhas; 0 sem linhas.
    pub fn nota(&self) -> f64 {
        let antes = self.linhas.iter().map(|l| l.antes as i64).sum();
        fracao(self.linhas.iter().map(LinhaM1::economia).sum(), antes)
    }

    /// A mesma conta por faixa, em ordem de faixa: (faixa, nota, linhas).
    pub fn por_faixa(&self) -> Vec<(Faixa, f64, usize)> {
        let mut grupos: BTreeMap<Faixa, (i64, i64, usize)> = BTreeMap::new();
        for l in &self.linhas {
            let g = grupos.entry(l.faixa).or_default();
            g.0 += l.antes as i64;
            g.1 += l.economia();
            g.2 += 1;
        }
        grupos
            .into_iter()
            .map(|(faixa, (antes, economia, n))| (faixa, fracao(economia, antes), n))
            .collect()
    }
}

fn textos(partes: &[Parte]) -> Vec<&str> {
    partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.as_str()),
            _ => None,
        })
        .collect()
}

fn nome_ferramenta(anteriores: &[Mensagem], id_chamada: &str) -> String {
    anteriores
        .iter()
        .filter_map(|m| match m {
            Mensagem::Assistente { chamadas, .. } => Some(chamadas),
            _ => None,
        })
        .flatten()
        .find(|c| c.id == id_chamada)
        .map_or_else(|| "?".to_string(), |c| c.nome.clone())
}

/// M1: aplica a regra a cada saída de ferramenta das execuções (em ordem de id) e soma.
/// Saídas com erro ficam de fora.
pub fn m1(execucoes: &[Execucao], regra: &dyn Regra) -> NotaM1 {
    let mut ordem: Vec<&Execucao> = execucoes.iter().collect();
    ordem.sort_by(|a, b| a.id.cmp(&b.id));
    let mut linhas = Vec::new();
    let (mut pequenas_antes, mut pequenas_depois) = (0, 0);
    for e in ordem {
        for (i, m) in e.mensagens.iter().enumerate() {
            let Mensagem::ResultadoFerramenta {
                id_chamada,
                partes,
                erro: false,
            } = m
            else {
                continue;
            };
            let texto = textos(partes).join("\n");
            let ferramenta = nome_ferramenta(&e.mensagens[..i], id_chamada);
            let cortado = regra.aplicar(&ferramenta, &texto);
            let visto = cortado.as_deref().unwrap_or(&texto);
            let Some(faixa) = Faixa::de(texto.len()) else {
                pequenas_antes += texto.len();
                pequenas_depois += visto.len();
                continue;
            };
            linhas.push(LinhaM1 {
                execucao: e.id.clone(),
                ferramenta,
                faixa,
                antes: texto.len(),
                depois: visto.len(),
                reler: custo_de_reler(&texto, visto, &e.mensagens[i + 1..]),
            });
        }
    }
    let mut travas = Vec::new();
    // Inteiros: depois > antes × 1,01 sem arredondar.
    if pequenas_depois * 100 > pequenas_antes * 101 {
        travas.push(format!(
            "saídas pequenas pioraram {:.1}% (limite 1%)",
            fracao(
                (pequenas_depois - pequenas_antes) as i64,
                pequenas_antes as i64
            ) * 100.0
        ));
    }
    NotaM1 {
        regra: regra.nome().to_string(),
        hash_regua: hash_regua(),
        linhas,
        pequenas_antes,
        pequenas_depois,
        travas,
    }
}

/// Marcas: sequências de `[A-Za-z0-9_.-]` com 6 ou mais caracteres e pelo menos um dígito
/// (códigos, ids, números de linha com contexto). É o que a conversa cita de uma saída.
fn marcas(texto: &str) -> BTreeSet<&str> {
    texto
        .split(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-')))
        .filter(|p| p.len() >= 6 && p.bytes().any(|b| b.is_ascii_digit()))
        .collect()
}

/// O que o modelo escreveu depois da saída: texto das respostas e argumentos das chamadas.
fn escrito_pelo_modelo(depois: &[Mensagem]) -> String {
    let mut t = String::new();
    for m in depois {
        let Mensagem::Assistente { partes, chamadas } = m else {
            continue;
        };
        for x in textos(partes) {
            t.push_str(x);
            t.push('\n');
        }
        for c in chamadas {
            t.push_str(&c.argumentos.to_string());
            t.push('\n');
        }
    }
    t
}

/// Custo de reler: as linhas do original que o corte tirou e que têm uma marca citada depois
/// pelo modelo (e que não ficou no texto cortado). Soma os bytes dessas linhas (+1 da quebra)
/// mais [`CUSTO_CHAMADA_RELER`]; 0 se nenhuma.
pub fn custo_de_reler(original: &str, cortado: &str, depois: &[Mensagem]) -> usize {
    let ficaram: BTreeSet<&str> = cortado.lines().collect();
    let no_cortado = marcas(cortado);
    let escrito = escrito_pelo_modelo(depois);
    let citadas = marcas(&escrito);
    let linhas: usize = original
        .lines()
        .filter(|l| !ficaram.contains(l))
        .filter(|l| {
            marcas(l)
                .iter()
                .any(|m| citadas.contains(m) && !no_cortado.contains(m))
        })
        .map(|l| l.len() + 1)
        .sum();
    if linhas == 0 {
        return 0;
    }
    linhas + CUSTO_CHAMADA_RELER
}

/// Uma linha A/B de M2, lida do JSONL dos exemplos.
#[derive(Debug, Clone, PartialEq)]
pub struct LinhaM2 {
    pub tarefa: String,
    pub com: bool,
    pub acerto: bool,
    pub tokens_entrada: u64,
    pub pequena: bool,
}

/// Lê `tarefa` (número ou texto), `ponta` ou `braco` (`sem`/`desligado`, `com`/`ligado`),
/// `acerto`, `tokens_entrada_total` (ou `tokens_entrada`) e `pequena` (padrão falso).
/// `None` se faltar campo ou a ponta for desconhecida.
pub fn ler_linha_m2(v: &serde_json::Value) -> Option<LinhaM2> {
    let tarefa = match &v["tarefa"] {
        serde_json::Value::String(s) => s.clone(),
        serde_json::Value::Number(n) => n.to_string(),
        _ => return None,
    };
    let ponta = v["ponta"].as_str().or_else(|| v["braco"].as_str())?;
    let com = match ponta {
        "com" | "ligado" => true,
        "sem" | "desligado" => false,
        _ => return None,
    };
    let tokens = v["tokens_entrada_total"]
        .as_u64()
        .or_else(|| v["tokens_entrada"].as_u64())?;
    Some(LinhaM2 {
        tarefa,
        com,
        acerto: v["acerto"].as_bool()?,
        tokens_entrada: tokens,
        pequena: v["pequena"].as_bool().unwrap_or(false),
    })
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TarefaM2 {
    pub tarefa: String,
    pub pequena: bool,
    pub acerto_sem: bool,
    pub acerto_com: bool,
    pub tokens_sem: f64,
    pub tokens_com: f64,
    /// (sem − com) / sem; negativa continua.
    pub economia: f64,
    /// A que entra na nota: se a ponta "com" falhou, no máximo zero.
    pub contada: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct NotaM2 {
    pub hash_regua: String,
    pub tarefas: Vec<TarefaM2>,
    pub travas: Vec<String>,
}

impl NotaM2 {
    /// Média de `contada`; 0 sem tarefas.
    pub fn nota(&self) -> f64 {
        if self.tarefas.is_empty() {
            return 0.0;
        }
        self.tarefas.iter().map(|t| t.contada).sum::<f64>() / self.tarefas.len() as f64
    }
}

/// Uma ponta de uma tarefa: acerto só se todas as repetições acertaram; tokens em média.
#[derive(Default)]
struct Ponta {
    linhas: u32,
    erros: u32,
    tokens: u64,
    pequena: bool,
}

impl Ponta {
    fn somar(&mut self, l: &LinhaM2) {
        self.linhas += 1;
        self.erros += u32::from(!l.acerto);
        self.tokens += l.tokens_entrada;
        self.pequena |= l.pequena;
    }

    fn acerto(&self) -> bool {
        self.erros == 0
    }

    fn tokens(&self) -> f64 {
        self.tokens as f64 / f64::from(self.linhas)
    }
}

/// M2: junta as pontas por tarefa e aplica as travas.
pub fn m2(linhas: &[LinhaM2]) -> NotaM2 {
    let mut por_tarefa: BTreeMap<&str, (Ponta, Ponta)> = BTreeMap::new();
    for l in linhas {
        let (sem, com) = por_tarefa.entry(&l.tarefa).or_default();
        let ponta = if l.com { com } else { sem };
        ponta.somar(l);
    }
    let mut tarefas = Vec::new();
    let mut travas = Vec::new();
    for (nome, (sem, com)) in por_tarefa {
        if sem.linhas == 0 || com.linhas == 0 {
            travas.push(format!("tarefa {nome} sem par"));
            continue;
        }
        let (tokens_sem, tokens_com) = (sem.tokens(), com.tokens());
        let economia = if tokens_sem > 0.0 {
            (tokens_sem - tokens_com) / tokens_sem
        } else {
            0.0
        };
        if sem.acerto() && !com.acerto() {
            travas.push(format!("tarefa {nome} passou a falhar"));
        }
        tarefas.push(TarefaM2 {
            tarefa: nome.to_string(),
            pequena: sem.pequena || com.pequena,
            acerto_sem: sem.acerto(),
            acerto_com: com.acerto(),
            tokens_sem,
            tokens_com,
            economia,
            contada: if com.acerto() {
                economia
            } else {
                economia.min(0.0)
            },
        });
    }
    let pequenas = tarefas.iter().filter(|t| t.pequena);
    let (sem, com) = pequenas.fold((0.0, 0.0), |(s, c), t| (s + t.tokens_sem, c + t.tokens_com));
    if sem > 0.0 && com > sem * 1.02 {
        travas.push(format!(
            "tarefas pequenas gastaram {:.1}% do antes (limite 102%)",
            com / sem * 100.0
        ));
    }
    NotaM2 {
        hash_regua: hash_regua(),
        tarefas,
        travas,
    }
}

/// sha256 do código da régua (este arquivo até os testes). Vai em cada nota, e o teste
/// `regua_travada` confere contra o hash revisado gravado ao lado do crate.
pub fn hash_regua() -> String {
    let fonte = include_str!("nota_economia.rs");
    let regua = fonte
        .split("\n#[cfg(test)]\nmod testes")
        .next()
        .unwrap_or(fonte);
    // Sem `\r`: o checkout do Windows não muda o hash.
    let regua = regua.replace('\r', "");
    format!("{:x}", Sha256::digest(regua.as_bytes()))
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    use zylos_pensar::conversa::ChamadaFerramenta;

    struct Cortar(usize);

    impl Regra for Cortar {
        fn nome(&self) -> &str {
            "cortar"
        }
        fn aplicar(&self, _: &str, texto: &str) -> Option<String> {
            (texto.len() > self.0).then(|| texto[..self.0].to_string())
        }
    }

    struct Engordar;

    impl Regra for Engordar {
        fn nome(&self) -> &str {
            "engordar"
        }
        fn aplicar(&self, _: &str, texto: &str) -> Option<String> {
            Some(format!("{texto}{}", "x".repeat(texto.len() / 50)))
        }
    }

    /// Uma execução que lê `saida` com `ler` e depois diz `fala`.
    fn execucao(id: &str, saida: &str, fala: &str) -> Execucao {
        let mut e = crate::exec_base();
        e.id = id.into();
        e.mensagens = vec![
            Mensagem::Assistente {
                partes: vec![],
                chamadas: vec![ChamadaFerramenta {
                    id: "c1".into(),
                    nome: "ler".into(),
                    argumentos: json!({}),
                }],
            },
            Mensagem::ResultadoFerramenta {
                id_chamada: "c1".into(),
                partes: vec![Parte::texto(saida)],
                erro: false,
            },
            Mensagem::Assistente {
                partes: vec![Parte::texto(fala)],
                chamadas: vec![],
            },
        ];
        e
    }

    #[test]
    fn corte_sem_citacao_economiza_tudo_que_tirou() {
        let nota = m1(
            &[execucao("e1", &"a".repeat(5 * 1024), "ok")],
            &Cortar(1024),
        );
        assert_eq!(
            nota.linhas,
            [LinhaM1 {
                execucao: "e1".into(),
                ferramenta: "ler".into(),
                faixa: Faixa::De4a16Kb,
                antes: 5120,
                depois: 1024,
                reler: 0,
            }]
        );
        assert!((nota.nota() - 0.8).abs() < 1e-9);
    }

    #[test]
    fn citar_depois_o_que_foi_cortado_custa_reler() {
        let saida = format!("{}\nerro ERR-4711x na linha 9\n", "a".repeat(5 * 1024));
        let nota = m1(
            &[execucao("e1", &saida, "o erro é ERR-4711x")],
            &Cortar(1024),
        );
        assert_eq!(
            nota.linhas[0].reler,
            "erro ERR-4711x na linha 9".len() + 1 + 200
        );
    }

    #[test]
    fn mesma_entrada_em_outra_ordem_da_a_mesma_nota() {
        let a = execucao("a", &"a".repeat(20_000), "ok");
        let b = execucao("b", &"b".repeat(70_000), "ok");
        assert_eq!(
            m1(&[a.clone(), b.clone()], &Cortar(1024)),
            m1(&[b, a], &Cortar(1024))
        );
    }

    #[test]
    fn saida_pequena_que_engorda_2_por_cento_viola_a_trava() {
        let nota = m1(&[execucao("e1", &"c".repeat(1000), "ok")], &Engordar);
        assert_eq!(nota.travas, ["saídas pequenas pioraram 2.0% (limite 1%)"]);
    }

    fn linha(tarefa: &str, com: bool, acerto: bool, tokens: u64) -> LinhaM2 {
        LinhaM2 {
            tarefa: tarefa.into(),
            com,
            acerto,
            tokens_entrada: tokens,
            pequena: false,
        }
    }

    #[test]
    fn tarefa_que_passa_a_falhar_trava_e_nao_conta_economia() {
        let nota = m2(&[
            linha("1", false, true, 1000),
            linha("1", true, false, 800),
            linha("2", false, true, 1000),
            linha("2", true, true, 1100),
        ]);
        assert_eq!(nota.travas, ["tarefa 1 passou a falhar"]);
        assert_eq!(nota.tarefas[0].contada, 0.0);
        // A linha negativa continua na tabela e na nota.
        assert!((nota.tarefas[1].contada + 0.1).abs() < 1e-9);
        assert!((nota.nota() + 0.05).abs() < 1e-9);
    }

    #[test]
    fn le_as_linhas_dos_exemplos() {
        let l = ler_linha_m2(&json!({"braco": "ligado", "tarefa": 3, "acerto": true,
            "tokens_entrada_total": 900}));
        assert_eq!(l, Some(linha("3", true, true, 900)));
        assert_eq!(ler_linha_m2(&json!({"braco": "talvez", "tarefa": 3})), None);
    }

    #[test]
    fn regua_travada() {
        let revisado = include_str!("../regua-nota-economia.sha256").trim();
        assert_eq!(
            hash_regua(),
            revisado,
            "a régua da nota de economia mudou: revise a mudança e grave {} em \
             crates/zylos-avaliacao/regua-nota-economia.sha256",
            hash_regua()
        );
    }
}
