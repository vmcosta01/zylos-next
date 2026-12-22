//! F40.1: assinaturas de falha no laço. A melhoria do harness só compõe quando o diagnóstico
//! nasce do agrupamento de falhas parecidas, não de uma nota solta por execução. Aqui ficam:
//!
//! - [`detectar`]: as assinaturas de uma execução, lidas dos passos `ferramenta` (sem
//!   chamar modelo): mesma chamada repetida em seguida, erros de ferramenta seguidos, o mesmo
//!   erro várias vezes, os mesmos argumentos repetidos fora de sequência e oscilação entre
//!   duas chamadas (A, B, A, B).
//! - [`agrupar`]: soma as assinaturas de várias execuções pela [`Assinatura::chave`], com
//!   exemplos, para o diagnóstico (`GET /api/v1/custos`, bloco `assinaturas`) e para o laço
//!   de evolução (F33/F36), que escolhe o que corrigir pelo que mais se repete.
//! - No laço, [`AVISO_ERROS_SEGUIDOS`] erros de ferramenta seguidos rendem um aviso ao modelo
//!   para mudar de abordagem (a repetição da mesma chamada já tinha aviso e limite).

use std::collections::BTreeMap;

use serde::Serialize;
use serde_json::Value;

use crate::{Execucao, TipoPasso};

/// Erros de ferramenta seguidos que rendem aviso ao modelo (e de novo a cada múltiplo).
pub const AVISO_ERROS_SEGUIDOS: u32 = 3;
/// A partir de quantas ocorrências uma sequência vira assinatura.
const MINIMO: u32 = 3;
/// Exemplos guardados por grupo.
const MAX_EXEMPLOS: usize = 5;

/// Uma assinatura de falha numa execução.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Assinatura {
    /// A mesma chamada (nome e argumentos) várias vezes seguidas.
    Repeticao { ferramenta: String, vezes: u32 },
    /// Chamadas seguidas que deram erro (a ferramenta é a da primeira).
    ErrosSeguidos { ferramenta: String, vezes: u32 },
    /// O mesmo erro (texto normalizado) na mesma ferramenta, em qualquer ponto.
    MesmoErro {
        ferramenta: String,
        erro: String,
        vezes: u32,
    },
    /// Os mesmos argumentos na mesma ferramenta, fora de sequência.
    ArgsRepetidos { ferramenta: String, vezes: u32 },
    /// Alternância entre duas chamadas (A, B, A, B...).
    Oscilacao { a: String, b: String, vezes: u32 },
}

impl Assinatura {
    /// Chave estável para agrupar entre execuções (sem contagens).
    pub fn chave(&self) -> String {
        match self {
            Assinatura::Repeticao { ferramenta, .. } => format!("repeticao:{ferramenta}"),
            Assinatura::ErrosSeguidos { ferramenta, .. } => format!("erros_seguidos:{ferramenta}"),
            Assinatura::MesmoErro {
                ferramenta, erro, ..
            } => format!("mesmo_erro:{ferramenta}:{erro}"),
            Assinatura::ArgsRepetidos { ferramenta, .. } => format!("args_repetidos:{ferramenta}"),
            Assinatura::Oscilacao { a, b, .. } => format!("oscilacao:{a}<->{b}"),
        }
    }
}

/// Uma chamada como as regras a veem.
struct Chamada {
    nome: String,
    args: String,
    erro: bool,
    texto_erro: Option<String>,
}

/// Normaliza o texto de erro para agrupar: minúsculas, números e caminhos viram `#`,
/// espaços colapsados, até 80 caracteres.
pub fn normalizar_erro(t: &str) -> String {
    let mut s = String::new();
    let mut ultimo_hash = false;
    for palavra in t.split_whitespace() {
        let p = palavra.to_lowercase();
        let variavel = p.chars().any(|c| c.is_ascii_digit()) || p.contains('/') || p.contains('\\');
        if variavel {
            if !ultimo_hash {
                if !s.is_empty() {
                    s.push(' ');
                }
                s.push('#');
            }
            ultimo_hash = true;
        } else {
            if !s.is_empty() {
                s.push(' ');
            }
            s.push_str(&p);
            ultimo_hash = false;
        }
        if s.chars().count() >= 80 {
            break;
        }
    }
    s.chars().take(80).collect()
}

fn chamadas(e: &Execucao) -> Vec<Chamada> {
    e.passos
        .iter()
        .filter(|p| p.tipo == TipoPasso::Ferramenta)
        // Chamadas de dentro de um programa (code mode) ficam de fora: o programa é a chamada.
        .filter(|p| p.detalhe["pai"].is_null())
        .map(|p| {
            let d = &p.detalhe;
            Chamada {
                nome: d["nome"].as_str().unwrap_or("?").to_string(),
                args: crate::governanca::hash_canonico(&d["argumentos"]),
                erro: d["erro"].as_bool().unwrap_or(false),
                texto_erro: d["erro_texto"].as_str().map(normalizar_erro),
            }
        })
        .collect()
}

/// As assinaturas de falha de uma execução, em ordem de tipo.
pub fn detectar(e: &Execucao) -> Vec<Assinatura> {
    let cs = chamadas(e);
    let mut v = Vec::new();
    // Sequências: repetição e erros seguidos (fica a maior de cada ferramenta).
    let mut rep: BTreeMap<String, u32> = BTreeMap::new();
    let mut err: BTreeMap<String, u32> = BTreeMap::new();
    let (mut i, n) = (0, cs.len());
    while i < n {
        let mut j = i + 1;
        while j < n && cs[j].nome == cs[i].nome && cs[j].args == cs[i].args {
            j += 1;
        }
        let vezes = (j - i) as u32;
        if vezes >= MINIMO {
            let m = rep.entry(cs[i].nome.clone()).or_default();
            *m = (*m).max(vezes);
        }
        i = j;
    }
    let mut i = 0;
    while i < n {
        if !cs[i].erro {
            i += 1;
            continue;
        }
        let mut j = i + 1;
        while j < n && cs[j].erro {
            j += 1;
        }
        let vezes = (j - i) as u32;
        if vezes >= MINIMO {
            let m = err.entry(cs[i].nome.clone()).or_default();
            *m = (*m).max(vezes);
        }
        i = j;
    }
    v.extend(
        rep.into_iter()
            .map(|(ferramenta, vezes)| Assinatura::Repeticao { ferramenta, vezes }),
    );
    v.extend(
        err.into_iter()
            .map(|(ferramenta, vezes)| Assinatura::ErrosSeguidos { ferramenta, vezes }),
    );
    // Mesmo erro em qualquer ponto.
    let mut erros: BTreeMap<(String, String), u32> = BTreeMap::new();
    for c in cs.iter().filter(|c| c.erro) {
        if let Some(t) = c.texto_erro.as_ref().filter(|t| !t.is_empty()) {
            *erros.entry((c.nome.clone(), t.clone())).or_default() += 1;
        }
    }
    v.extend(
        erros
            .into_iter()
            .filter(|(_, n)| *n >= MINIMO)
            .map(|((ferramenta, erro), vezes)| Assinatura::MesmoErro {
                ferramenta,
                erro,
                vezes,
            }),
    );
    // Mesmos argumentos fora de sequência: total menos a maior sequência já contada.
    let mut total: BTreeMap<(String, String), u32> = BTreeMap::new();
    let mut seguidas: BTreeMap<(String, String), u32> = BTreeMap::new();
    let mut corrida = 0u32;
    for (k, c) in cs.iter().enumerate() {
        let chave = (c.nome.clone(), c.args.clone());
        *total.entry(chave.clone()).or_default() += 1;
        corrida = if k > 0 && cs[k - 1].nome == c.nome && cs[k - 1].args == c.args {
            corrida + 1
        } else {
            1
        };
        let m = seguidas.entry(chave).or_default();
        *m = (*m).max(corrida);
    }
    let mut args: BTreeMap<String, u32> = BTreeMap::new();
    for (chave, t) in total {
        let fora = t.saturating_sub(seguidas.get(&chave).copied().unwrap_or(0)) + 1;
        if t >= MINIMO && fora >= MINIMO {
            let m = args.entry(chave.0).or_default();
            *m = (*m).max(t);
        }
    }
    v.extend(
        args.into_iter()
            .map(|(ferramenta, vezes)| Assinatura::ArgsRepetidos { ferramenta, vezes }),
    );
    // Oscilação: A, B, A, B com A != B (chamadas inteiras), ao menos 4 seguidas.
    let mut i = 0;
    while i + 3 < n {
        let dif = |x: usize, y: usize| cs[x].nome != cs[y].nome || cs[x].args != cs[y].args;
        let igual = |x: usize, y: usize| !dif(x, y);
        if dif(i, i + 1) && igual(i, i + 2) && igual(i + 1, i + 3) {
            let mut j = i + 4;
            while j < n && igual(j, j - 2) {
                j += 1;
            }
            v.push(Assinatura::Oscilacao {
                a: cs[i].nome.clone(),
                b: cs[i + 1].nome.clone(),
                vezes: (j - i) as u32,
            });
            i = j;
        } else {
            i += 1;
        }
    }
    v
}

/// Um grupo de assinaturas iguais em várias execuções.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Grupo {
    pub chave: String,
    /// Uma assinatura de exemplo (a primeira vista).
    pub exemplo: Assinatura,
    /// Em quantas execuções apareceu.
    pub execucoes: u32,
    /// Ids de algumas execuções (as primeiras).
    pub exemplos: Vec<String>,
}

/// Agrupa as assinaturas de várias execuções; os grupos vêm do mais frequente ao menos.
pub fn agrupar<'a>(execucoes: impl IntoIterator<Item = &'a Execucao>) -> Vec<Grupo> {
    let mut m: BTreeMap<String, Grupo> = BTreeMap::new();
    for e in execucoes {
        let mut vistas = std::collections::BTreeSet::new();
        for a in detectar(e) {
            let chave = a.chave();
            if !vistas.insert(chave.clone()) {
                continue;
            }
            let g = m.entry(chave.clone()).or_insert_with(|| Grupo {
                chave,
                exemplo: a,
                execucoes: 0,
                exemplos: Vec::new(),
            });
            g.execucoes += 1;
            if g.exemplos.len() < MAX_EXEMPLOS {
                g.exemplos.push(e.id.clone());
            }
        }
    }
    let mut v: Vec<Grupo> = m.into_values().collect();
    v.sort_by(|a, b| b.execucoes.cmp(&a.execucoes).then(a.chave.cmp(&b.chave)));
    v
}

/// O texto de erro que vai no passo `ferramenta` (para [`detectar`] agrupar).
pub fn texto_erro_do_passo(resumo: &str) -> Value {
    Value::String(resumo.chars().take(200).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn exec(chs: &[(&str, Value, bool, &str)]) -> Execucao {
        let mut e = Execucao::nova(crate::PedidoExecucao {
            bot: "b".into(),
            sistema: String::new(),
            tarefa: "t".into(),
            historico: vec![],
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        for (nome, args, erro, texto) in chs {
            let mut d = json!({"nome": nome, "argumentos": args, "erro": erro});
            if *erro {
                d["erro_texto"] = json!(texto);
            }
            let i = e.novo_passo(TipoPasso::Ferramenta, d);
            e.fechar_passo(i);
        }
        e
    }

    #[test]
    fn sem_falha_sem_assinatura() {
        let e = exec(&[
            ("a.ler", json!({"c": 1}), false, ""),
            ("a.ler", json!({"c": 2}), false, ""),
        ]);
        assert!(detectar(&e).is_empty());
    }

    #[test]
    fn repeticao_e_erros_seguidos_e_mesmo_erro() {
        let x = json!({"caminho": "a.rs"});
        let e = exec(&[
            (
                "arquivos.editar",
                x.clone(),
                true,
                "trecho não encontrado em src/a.rs linha 10",
            ),
            (
                "arquivos.editar",
                x.clone(),
                true,
                "trecho não encontrado em src/a.rs linha 12",
            ),
            (
                "arquivos.editar",
                x.clone(),
                true,
                "trecho não encontrado em src/a.rs linha 14",
            ),
        ]);
        let v = detectar(&e);
        assert!(v.contains(&Assinatura::Repeticao {
            ferramenta: "arquivos.editar".into(),
            vezes: 3
        }));
        assert!(v.contains(&Assinatura::ErrosSeguidos {
            ferramenta: "arquivos.editar".into(),
            vezes: 3
        }));
        assert!(v.iter().any(|a| matches!(a,
            Assinatura::MesmoErro { erro, vezes: 3, .. } if erro == "trecho não encontrado em # linha #")));
        // Sequência inteira não conta também como "fora de sequência".
        assert!(!v
            .iter()
            .any(|a| matches!(a, Assinatura::ArgsRepetidos { .. })));
    }

    #[test]
    fn args_repetidos_fora_de_sequencia_e_oscilacao() {
        let a = json!({"q": "x"});
        let b = json!({"q": "y"});
        let e = exec(&[
            ("web.buscar", a.clone(), false, ""),
            ("web.ler", b.clone(), false, ""),
            ("web.buscar", a.clone(), false, ""),
            ("web.ler", b.clone(), false, ""),
            ("web.buscar", a.clone(), false, ""),
        ]);
        let v = detectar(&e);
        assert!(v.contains(&Assinatura::ArgsRepetidos {
            ferramenta: "web.buscar".into(),
            vezes: 3
        }));
        assert!(v.contains(&Assinatura::Oscilacao {
            a: "web.buscar".into(),
            b: "web.ler".into(),
            vezes: 5
        }));
    }

    #[test]
    fn agrupa_por_chave_e_ordena_por_frequencia() {
        let x = json!({});
        let falha = |t: &str| {
            exec(&[
                ("cmd.rodar", x.clone(), true, t),
                ("cmd.rodar", json!({"k": 1}), true, t),
                ("cmd.rodar", json!({"k": 2}), true, t),
            ])
        };
        let e1 = falha("permissão negada");
        let e2 = falha("permissão negada");
        let e3 = exec(&[("a.ler", x.clone(), false, "")]);
        let g = agrupar([&e1, &e2, &e3]);
        assert_eq!(g[0].execucoes, 2);
        assert_eq!(g[0].exemplos.len(), 2);
        assert!(g.iter().all(|x| x.execucoes == 2));
        assert!(g.iter().any(|x| x.chave == "erros_seguidos:cmd.rodar"));
        assert!(g
            .iter()
            .any(|x| x.chave == "mesmo_erro:cmd.rodar:permissão negada"));
    }

    #[test]
    fn normaliza_numeros_e_caminhos() {
        assert_eq!(
            normalizar_erro("Erro 404 em /tmp/x/y.txt após 3 tentativas"),
            "erro # em # após # tentativas"
        );
    }
}
