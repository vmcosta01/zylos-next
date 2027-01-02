//! F109.3: das execuções gravadas, só os momentos que valem aula para um modelo pequeno.
//!
//! Ideia do Nanbeige4.3 (arXiv 2612.22025): a aula rende quando o professor acerta e o aluno
//! erra, e dentro da tarefa o que ensina é o erro e o conserto, a saída da repetição, o plano e
//! o encerramento. Cada aula para na mensagem que se quer ensinar. Isto só separa as aulas; o
//! treino é outro passo. O que já fica de fora de [`crate::trajetorias`] (dado pessoal, segredo,
//! conversa resumida) fica de fora aqui também.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_pensar::conversa::{ChamadaFerramenta, DefinicaoFerramenta, Mensagem, Parte};

use crate::trajetorias::{motivo_de_fora, na_validacao, para_sft};
use crate::Execucao;

/// Tentativas de cada lado para a taxa de acerto valer.
pub const MIN_TENTATIVAS: usize = 3;
/// O professor precisa acertar pelo menos isto.
pub const PROFESSOR_MIN: f64 = 0.8;
/// O aluno pode acertar no máximo isto.
pub const ALUNO_MAX: f64 = 0.2;

/// Uma tentativa de uma tarefa com teste automático.
#[derive(Debug, Clone, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tentativa {
    pub tarefa: String,
    pub origem: Origem,
    pub quem: Quem,
    /// O veredito do teste automático da tarefa.
    pub passou: bool,
    /// Id da execução.
    pub execucao: String,
}

/// De onde veio a tarefa. Quem monta a lista declara; sem isso a linha é recusada.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Origem {
    Publica,
    Inventada,
    /// Do dono ou de clientes: nunca vira aula.
    Pessoal,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Quem {
    Professor,
    Aluno,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Momento {
    Conserto,
    SaidaDaRepeticao,
    Plano,
    Encerramento,
}

#[derive(Debug, Default, Serialize)]
pub struct Aulas {
    /// No formato de [`para_sft`], com `momento`, `tarefa` e `execucao`.
    pub treino: Vec<Value>,
    /// Tarefas guardadas para prova: nenhuma aula sai delas.
    pub prova: Vec<String>,
    pub fora: Vec<Value>,
}

fn tem_texto(partes: &[Parte]) -> bool {
    partes
        .iter()
        .any(|p| matches!(p, Parte::Texto { texto } if !texto.trim().is_empty()))
}

fn mesmas_chamadas(a: &[ChamadaFerramenta], b: &[ChamadaFerramenta]) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|(x, y)| x.nome == y.nome && x.argumentos == y.argumentos)
}

/// As mensagens do modelo que valem aula, pelo índice, em ordem.
pub fn momentos(mensagens: &[Mensagem]) -> Vec<(usize, Momento)> {
    // O provedor pode repetir o id da chamada em voltas diferentes: o resultado que vale é o
    // primeiro depois dela.
    let deu_erro = |i: usize, id: &str| {
        mensagens[i + 1..].iter().find_map(|m| match m {
            Mensagem::ResultadoFerramenta {
                id_chamada, erro, ..
            } if id_chamada == id => Some(*erro),
            _ => None,
        })
    };
    let mut achados = Vec::new();
    // Ferramenta com erro ainda sem conserto, e os argumentos que falharam.
    let mut falhas: HashMap<&str, Vec<&Value>> = HashMap::new();
    let mut anteriores: Vec<&[ChamadaFerramenta]> = Vec::new();

    for (i, m) in mensagens.iter().enumerate() {
        let Mensagem::Assistente { partes, chamadas } = m else {
            continue;
        };
        let mut consertou = false;
        for c in chamadas {
            match deu_erro(i, &c.id) {
                Some(true) => falhas.entry(&c.nome).or_default().push(&c.argumentos),
                Some(false)
                    if falhas
                        .get(c.nome.as_str())
                        .is_some_and(|f| !f.contains(&&c.argumentos)) =>
                {
                    falhas.remove(c.nome.as_str());
                    consertou = true;
                }
                _ => {}
            }
        }
        let saiu = matches!(anteriores.as_slice(), [.., a, b]
            if !a.is_empty() && mesmas_chamadas(a, b) && !mesmas_chamadas(b, chamadas));
        let momento = if consertou {
            Some(Momento::Conserto)
        } else if saiu {
            Some(Momento::SaidaDaRepeticao)
        } else if anteriores.is_empty() && !chamadas.is_empty() && tem_texto(partes) {
            Some(Momento::Plano)
        } else if i + 1 == mensagens.len() && chamadas.is_empty() && tem_texto(partes) {
            Some(Momento::Encerramento)
        } else {
            None
        };
        achados.extend(momento.map(|m| (i, m)));
        anteriores.push(chamadas);
    }
    achados
}

/// O que a aula ensina. Duas tentativas com o mesmo acerto dão uma aula só, mesmo que o id da
/// chamada e o texto dos resultados mudem.
fn chave(tarefa: &str, momento: Momento, acerto: &Mensagem) -> String {
    let Mensagem::Assistente { partes, chamadas } = acerto else {
        return String::new();
    };
    let textos: Vec<&str> = partes
        .iter()
        .filter_map(|p| match p {
            Parte::Texto { texto } => Some(texto.trim()),
            _ => None,
        })
        .collect();
    let chamadas: Vec<_> = chamadas.iter().map(|c| (&c.nome, &c.argumentos)).collect();
    json!([tarefa, momento, textos, chamadas]).to_string()
}

/// Por que a tarefa não serve, ou `None` se serve.
fn motivo_da_tarefa(tentativas: &[&Tentativa]) -> Option<&'static str> {
    if tentativas.iter().any(|t| t.origem == Origem::Pessoal) {
        return Some("dado_pessoal");
    }
    let taxa = |quem| {
        let dele: Vec<_> = tentativas.iter().filter(|t| t.quem == quem).collect();
        let certas = dele.iter().filter(|t| t.passou).count();
        (dele.len() >= MIN_TENTATIVAS).then_some(certas as f64 / dele.len() as f64)
    };
    let (Some(professor), Some(aluno)) = (taxa(Quem::Professor), taxa(Quem::Aluno)) else {
        return Some("poucas_tentativas");
    };
    if professor < PROFESSOR_MIN {
        return Some("professor_falha");
    }
    (aluno > ALUNO_MAX).then_some("aluno_ja_sabe")
}

/// Separa as aulas e as tarefas da prova. O sorteio da prova é o de [`na_validacao`], pela
/// tarefa: uma tarefa cai sempre do mesmo lado.
pub fn escolher(
    tentativas: &[Tentativa],
    execucao: &dyn Fn(&str) -> Option<Execucao>,
    defs: &dyn Fn(&str) -> Option<DefinicaoFerramenta>,
    fracao_prova: f64,
    semente: &str,
) -> Aulas {
    let mut aulas = Aulas::default();
    let mut por_tarefa: BTreeMap<&str, Vec<&Tentativa>> = BTreeMap::new();
    for t in tentativas {
        por_tarefa.entry(&t.tarefa).or_default().push(t);
    }
    let mut vistas = HashSet::new();
    for (tarefa, grupo) in por_tarefa {
        if let Some(motivo) = motivo_da_tarefa(&grupo) {
            aulas.fora.push(json!({"tarefa": tarefa, "motivo": motivo}));
            continue;
        }
        if na_validacao(tarefa, semente, fracao_prova) {
            aulas.prova.push(tarefa.to_string());
            continue;
        }
        for t in grupo
            .iter()
            .filter(|t| t.quem == Quem::Professor && t.passou)
        {
            let id = &t.execucao;
            let Some(mut e) = execucao(id) else {
                aulas
                    .fora
                    .push(json!({"execucao": id, "motivo": "execucao_nao_achada"}));
                continue;
            };
            if let Some(motivo) = motivo_de_fora(&e, true) {
                aulas.fora.push(json!({"execucao": id, "motivo": motivo}));
                continue;
            }
            // Do fim para o começo, cortando a mesma conversa; a ordem volta no fim.
            let mut dela = Vec::new();
            e.resposta = None;
            // As ferramentas da conversa toda: só as usadas até ali entregariam a resposta.
            let ferramentas = para_sft(&e, defs)["tools"].take();
            for (i, momento) in momentos(&e.mensagens).into_iter().rev() {
                e.mensagens.truncate(i + 1);
                let mut aula = para_sft(&e, defs);
                if !vistas.insert(chave(tarefa, momento, &e.mensagens[i])) {
                    continue;
                }
                if !ferramentas.is_null() {
                    aula["tools"] = ferramentas.clone();
                }
                aula["momento"] = json!(momento);
                aula["tarefa"] = json!(tarefa);
                aula["execucao"] = json!(id);
                dela.push(aula);
            }
            aulas.treino.extend(dela.into_iter().rev());
        }
    }
    aulas
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chama(id: &str, caminho: &str) -> Mensagem {
        usa("arquivos.ler", id, caminho)
    }

    fn usa(nome: &str, id: &str, caminho: &str) -> Mensagem {
        Mensagem::Assistente {
            partes: vec![],
            chamadas: vec![ChamadaFerramenta {
                id: id.into(),
                nome: nome.into(),
                argumentos: json!({"caminho": caminho}),
            }],
        }
    }

    fn resultado(id: &str, erro: bool) -> Mensagem {
        Mensagem::ResultadoFerramenta {
            id_chamada: id.into(),
            partes: vec![Parte::texto("x")],
            erro,
        }
    }

    fn fala(t: &str) -> Mensagem {
        Mensagem::Assistente {
            partes: vec![Parte::texto(t)],
            chamadas: vec![],
        }
    }

    /// Erra o caminho, erra de novo, conserta e responde.
    fn conserto() -> Vec<Mensagem> {
        vec![
            Mensagem::usuario("leia"),
            chama("1", "a"),
            resultado("1", true),
            chama("2", "b"),
            resultado("2", true),
            chama("3", "c"),
            resultado("3", false),
            fala("pronto"),
        ]
    }

    #[test]
    fn erro_conserto_e_encerramento() {
        assert_eq!(
            momentos(&conserto()),
            [(5, Momento::Conserto), (7, Momento::Encerramento)]
        );
    }

    #[test]
    fn id_de_chamada_repetido_nao_troca_o_resultado() {
        let m = [
            chama("0", "a"),
            resultado("0", true),
            chama("0", "b"),
            resultado("0", false),
        ];
        assert_eq!(momentos(&m), [(2, Momento::Conserto)]);
    }

    #[test]
    fn repetir_o_que_falhou_nao_e_conserto() {
        // Os mesmos argumentos, que da segunda vez deram certo: foi sorte, não conserto.
        let m = [
            chama("1", "a"),
            resultado("1", true),
            chama("2", "a"),
            resultado("2", false),
        ];
        assert!(momentos(&m).is_empty());
    }

    #[test]
    fn saida_da_repeticao() {
        let m = [
            chama("1", "a"),
            resultado("1", false),
            chama("2", "a"),
            resultado("2", false),
            chama("3", "b"),
            resultado("3", false),
        ];
        assert_eq!(momentos(&m), [(4, Momento::SaidaDaRepeticao)]);
    }

    #[test]
    fn plano_e_so_a_primeira_fala_com_chamada() {
        let mut plano = chama("1", "a");
        if let Mensagem::Assistente { partes, .. } = &mut plano {
            partes.push(Parte::texto("Primeiro leio, depois resumo."));
        }
        let m = [
            Mensagem::usuario("resuma"),
            plano.clone(),
            resultado("1", false),
            plano,
        ];
        assert_eq!(momentos(&m), [(1, Momento::Plano)]);
    }

    fn execucao(id: &str) -> Option<Execucao> {
        let mut e = crate::trajetorias::tests::exec(id);
        e.mensagens = conserto();
        Some(e)
    }

    fn grupo(
        tarefa: &str,
        origem: Origem,
        professor: [bool; 3],
        aluno: [bool; 3],
    ) -> Vec<Tentativa> {
        let lado = |quem, notas: [bool; 3]| {
            notas.map(|passou| Tentativa {
                tarefa: tarefa.into(),
                origem,
                quem,
                passou,
                execucao: "e1".into(),
            })
        };
        [lado(Quem::Professor, professor), lado(Quem::Aluno, aluno)].concat()
    }

    fn separar(t: &[Tentativa], fracao: f64) -> Aulas {
        escolher(t, &execucao, &|_| None, fracao, "s")
    }

    const SIM: [bool; 3] = [true; 3];
    const NAO: [bool; 3] = [false; 3];

    #[test]
    fn tarefa_que_nao_serve_fica_de_fora_com_o_motivo() {
        let publica = Origem::Publica;
        for (t, motivo) in [
            (grupo("t", Origem::Pessoal, SIM, NAO), "dado_pessoal"),
            (
                grupo("t", publica, SIM, NAO)[1..].to_vec(),
                "poucas_tentativas",
            ),
            (
                grupo("t", publica, [true, true, false], NAO),
                "professor_falha",
            ),
            (
                grupo("t", publica, SIM, [false, false, true]),
                "aluno_ja_sabe",
            ),
        ] {
            let a = separar(&t, 0.0);
            assert_eq!(a.fora, [json!({"tarefa": "t", "motivo": motivo})]);
            assert!(a.treino.is_empty(), "{motivo}");
        }
    }

    #[test]
    fn a_aula_para_no_momento_e_nao_se_repete() {
        // Três tentativas com o mesmo acerto e resultados diferentes: uma aula de cada momento.
        let mut t = grupo("t", Origem::Inventada, SIM, NAO);
        t[1].execucao = "e2".into();
        let varia = |id: &str| {
            let mut e = execucao(id)?;
            e.mensagens[2] = Mensagem::ResultadoFerramenta {
                id_chamada: "1".into(),
                partes: vec![Parte::texto(format!("erro em {id}"))],
                erro: true,
            };
            Some(e)
        };
        let a = escolher(&t, &varia, &|_| None, 0.0, "s");
        let resumo: Vec<_> = a
            .treino
            .iter()
            .map(|x| {
                (
                    x["momento"].clone(),
                    x["messages"].as_array().unwrap().len(),
                )
            })
            .collect();
        // Uma mensagem a mais que na conversa: a do sistema.
        assert_eq!(resumo, [(json!("conserto"), 7), (json!("encerramento"), 9)]);
        assert_eq!(a.treino[0]["messages"][6]["tool_calls"][0]["id"], "3");
    }

    #[test]
    fn a_aula_mostra_as_ferramentas_da_conversa_toda() {
        let com_outra = |id: &str| {
            let mut e = execucao(id)?;
            e.mensagens.splice(
                7..7,
                [usa("arquivos.escrever", "4", "d"), resultado("4", false)],
            );
            Some(e)
        };
        let defs = |n: &str| {
            Some(DefinicaoFerramenta {
                nome: n.into(),
                descricao: String::new(),
                esquema: json!({}),
            })
        };
        let t = grupo("t", Origem::Publica, SIM, NAO);
        let a = escolher(&t, &com_outra, &defs, 0.0, "s");
        assert_eq!(a.treino[0]["momento"], "conserto");
        assert_eq!(a.treino[0]["tools"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn tarefa_da_prova_nao_vira_aula() {
        let a = separar(&grupo("t", Origem::Publica, SIM, NAO), 1.0);
        assert_eq!(a.prova, ["t"]);
        assert!(a.treino.is_empty() && a.fora.is_empty());
    }

    #[test]
    fn execucao_com_dado_sensivel_ou_sumida_fica_de_fora() {
        let t = &grupo("t", Origem::Publica, SIM, NAO);
        let sensivel = |id: &str| {
            let mut e = execucao(id)?;
            let i = e.novo_passo(
                crate::TipoPasso::Ferramenta,
                json!({"egress": {"achados": ["cpf"]}}),
            );
            e.fechar_passo(i);
            Some(e)
        };
        let a = escolher(t, &sensivel, &|_| None, 0.0, "s");
        assert!(a.treino.is_empty());
        assert_eq!(a.fora[0]["motivo"], "dado_sensivel");
        let a = escolher(t, &|_| None, &|_| None, 0.0, "s");
        assert_eq!(a.fora[0]["motivo"], "execucao_nao_achada");
    }
}
