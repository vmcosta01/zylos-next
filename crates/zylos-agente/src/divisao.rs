//! Dividir o trabalho entre ajudantes valeu a pena? (104.3)
//!
//! Três medidas de uma execução que delegou: os passos críticos (os do principal mais os do
//! maior ajudante de cada rodada, ideia do Kimi K2.5), a fração de ajudantes que terminaram e o
//! custo deles. O tempo poupado compara os ajudantes um por vez com o que passou de fato, mais
//! as voltas em que o principal escreveu os pedidos e juntou as respostas: dividir só ganha
//! quando a sobra paga esse trabalho (ideia do SquidAgent).

use chrono::{DateTime, Utc};
use serde::Serialize;

use crate::{EstadoExecucao, Execucao, Passo, TipoPasso};

/// Poupar menos do que esta parte do tempo de um por vez não compensa o custo da divisão.
const GANHO_MINIMO: f64 = 0.2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Aviso {
    /// Metade dos ajudantes, ou mais, não terminou.
    NaoTerminaram,
    /// Não poupou tempo que pague a divisão.
    PoucoTempo,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Divisao {
    pub ajudantes: usize,
    pub terminaram: usize,
    /// Chamadas ao modelo do principal e de todos os ajudantes.
    pub passos: u32,
    /// As do principal e as do maior ajudante de cada rodada.
    pub passos_criticos: u32,
    /// Negativo quando dividir demorou mais do que fazer um por vez.
    pub segundos_poupados: f64,
    /// `None` quando nenhum ajudante tem preço conhecido.
    pub custo_ajudantes_usd: Option<f64>,
    pub tokens_ajudantes: u64,
    pub aviso: Option<Aviso>,
}

fn segundos(p: &Passo) -> f64 {
    p.fim
        .map_or(0.0, |f| (f - p.inicio).num_milliseconds() as f64 / 1e3)
}

/// Quanto tempo passou com ao menos um ajudante trabalhando. A espera por uma pessoa não conta.
fn tempo_corrido(rodada: &[&Execucao]) -> f64 {
    let mut trechos: Vec<(DateTime<Utc>, f64)> = rodada
        .iter()
        .filter_map(|f| Some((f.passos.first()?.inicio, f.gasto.segundos_ativos)))
        .collect();
    trechos.sort_by_key(|(inicio, _)| *inicio);
    let Some(&(zero, _)) = trechos.first() else {
        return 0.0;
    };
    let (mut total, mut ate) = (0.0, 0.0_f64);
    for (inicio, dura) in trechos {
        let de = (inicio - zero).num_milliseconds() as f64 / 1e3;
        total += (de + dura - ate.max(de)).max(0.0);
        ate = ate.max(de + dura);
    }
    total
}

/// Mede a divisão de `pai`, com as execuções filhas que ele abriu. `None` se não delegou.
pub fn medir(pai: &Execucao, filhas: &[Execucao]) -> Option<Divisao> {
    // Uma rodada: os ajudantes abertos entre duas voltas do modelo, e o tempo das duas.
    let mut rodadas: Vec<(Vec<&Execucao>, f64)> = Vec::new();
    let (mut abertas, mut antes) = (Vec::new(), 0.0);
    for p in &pai.passos {
        if p.tipo == TipoPasso::Pensamento {
            let depois = segundos(p);
            if !abertas.is_empty() {
                rodadas.push((std::mem::take(&mut abertas), antes + depois));
            }
            antes = depois;
        } else if let Some(id) = p.ferramenta().and_then(|f| f.execucao_filha) {
            abertas.extend(filhas.iter().find(|f| f.id == id));
        }
    }
    if !abertas.is_empty() {
        rodadas.push((abertas, antes));
    }
    if rodadas.is_empty() {
        return None;
    }

    let do_pai = pai.gasto.chamadas_modelo;
    let mut d = Divisao {
        ajudantes: 0,
        terminaram: 0,
        passos: do_pai,
        passos_criticos: do_pai,
        segundos_poupados: 0.0,
        custo_ajudantes_usd: None,
        tokens_ajudantes: 0,
        aviso: None,
    };
    let mut um_por_vez = 0.0;
    for (rodada, juntar) in &rodadas {
        let dos_ajudantes = rodada.iter().map(|f| f.gasto.chamadas_modelo);
        d.passos += dos_ajudantes.clone().sum::<u32>();
        d.passos_criticos += dos_ajudantes.max().unwrap_or(0);
        let soma: f64 = rodada.iter().map(|f| f.gasto.segundos_ativos).sum();
        um_por_vez += soma;
        d.segundos_poupados += soma - tempo_corrido(rodada) - juntar;
        for f in rodada {
            d.ajudantes += 1;
            d.terminaram += usize::from(f.estado == EstadoExecucao::Concluida);
            d.tokens_ajudantes += f.gasto.tokens();
            if let Some(c) = f.gasto.custo_usd {
                *d.custo_ajudantes_usd.get_or_insert(0.0) += c;
            }
        }
    }
    // Um ajudante sozinho não é divisão: serve para dar o trabalho a outro papel.
    let dividiu = rodadas.iter().any(|(r, _)| r.len() > 1);
    d.aviso = if d.terminaram * 2 <= d.ajudantes {
        Some(Aviso::NaoTerminaram)
    } else if dividiu && d.segundos_poupados < GANHO_MINIMO * um_por_vez {
        Some(Aviso::PoucoTempo)
    } else {
        None
    };
    Some(d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tipos::{Gasto, PedidoExecucao};
    use chrono::TimeDelta;
    use serde_json::json;

    fn nova() -> Execucao {
        let p = json!({"bot": "b", "sistema": "", "tarefa": "t"});
        Execucao::nova(serde_json::from_value::<PedidoExecucao>(p).unwrap())
    }

    fn passo(e: &mut Execucao, tipo: TipoPasso, de: i64, ate: i64, filha: Option<&str>) {
        let i = e.novo_passo(
            tipo,
            json!({"nome": "agente.delegar", "execucao_filha": filha}),
        );
        let zero = DateTime::<Utc>::UNIX_EPOCH;
        e.passos[i].inicio = zero + TimeDelta::seconds(de);
        e.passos[i].fim = Some(zero + TimeDelta::seconds(ate));
    }

    /// Ajudante que começou em `de`, trabalhou `dura` segundos e chamou o modelo `voltas` vezes.
    fn filha(id: &str, de: i64, dura: i64, voltas: u32) -> Execucao {
        let mut e = nova();
        e.id = id.into();
        e.estado = EstadoExecucao::Concluida;
        passo(&mut e, TipoPasso::Pensamento, de, de + 1, None);
        e.gasto = Gasto {
            segundos_ativos: dura as f64,
            chamadas_modelo: voltas,
            custo_usd: Some(0.01),
            tokens_saida: 100,
            ..Default::default()
        };
        e
    }

    /// O principal pensa de 0 a 10, abre os ajudantes e junta as respostas por 10 segundos.
    fn pai(filhas: &[Execucao]) -> Execucao {
        let mut e = nova();
        passo(&mut e, TipoPasso::Pensamento, 0, 10, None);
        for f in filhas {
            passo(&mut e, TipoPasso::Ferramenta, 10, 100, Some(&f.id));
        }
        passo(&mut e, TipoPasso::Pensamento, 100, 110, None);
        e.gasto.chamadas_modelo = 2;
        e
    }

    #[test]
    fn ajudantes_grandes_em_paralelo_poupam_tempo() {
        let f = [
            filha("a", 10, 60, 5),
            filha("b", 10, 80, 7),
            filha("c", 12, 70, 6),
        ];
        let d = medir(&pai(&f), &f).unwrap();
        // 210 s um por vez; 80 s corridos, mais 20 s para pedir e juntar.
        assert_eq!(d.segundos_poupados, 110.0);
        assert_eq!((d.passos, d.passos_criticos), (20, 9));
        assert_eq!((d.ajudantes, d.terminaram, d.tokens_ajudantes), (3, 3, 300));
        assert!((d.custo_ajudantes_usd.unwrap() - 0.03).abs() < 1e-9);
        assert_eq!(d.aviso, None);
    }

    #[test]
    fn divisao_inutil_avisa() {
        // Ajudantes de 5 segundos: pedir e juntar leva mais do que fazer.
        let f = [filha("a", 10, 5, 1), filha("b", 10, 5, 1)];
        let d = medir(&pai(&f), &f).unwrap();
        assert_eq!(d.segundos_poupados, -15.0);
        assert_eq!(d.aviso, Some(Aviso::PoucoTempo));
        // Grandes, mas um depois do outro (fila ou programa): nada foi poupado.
        let f = [filha("a", 10, 60, 5), filha("b", 70, 60, 5)];
        assert_eq!(medir(&pai(&f), &f).unwrap().aviso, Some(Aviso::PoucoTempo));
    }

    #[test]
    fn ajudante_que_nao_termina_avisa() {
        let mut f = [filha("a", 10, 60, 5), filha("b", 10, 60, 5)];
        f[1].estado = EstadoExecucao::Falhou;
        let d = medir(&pai(&f), &f).unwrap();
        assert_eq!((d.terminaram, d.aviso), (1, Some(Aviso::NaoTerminaram)));
    }

    #[test]
    fn um_ajudante_por_rodada_so_mede() {
        let f = [filha("a", 10, 60, 5)];
        assert_eq!(medir(&pai(&f), &f).unwrap().aviso, None);
        assert_eq!(medir(&pai(&[]), &f), None);
    }
}
