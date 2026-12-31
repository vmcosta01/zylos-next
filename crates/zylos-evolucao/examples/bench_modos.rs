//! 36.8 — Benchmark determinístico dos modos paralelo × sequencial, sem rede e sem modelo.
//!
//! `cargo run -p zylos-evolucao --example bench_modos --release`
//!
//! 20 skills sintéticas (10 lisas, 6 rugosas, 4 ruidosas, ordem embaralhada por um LCG de
//! semente fixa), 8 casos cada, 3 candidatos (A, B, C). A base passa os casos 6 e 7.
//! - lisa: A conserta 0..=3; B e C nada.
//! - rugosa: A conserta 0 e 1; B conserta 2..=5 só com A já adotado, senão quebra o caso 6.
//! - ruidosa: A conserta 0 e B conserta 1 (1 de 8 = 0,125, dentro da banda de ruído 0,13).
//!
//! Cada chamada ao avaliador espera 2 ms (latência simulada), para medir tempo de parede.
//! O benchmark mede e imprime; não esconde meta não cumprida. A versão com skills e modelos
//! reais roda no runner do PC (pendente, ver `docs/trackrecord.d`).

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use zylos_evolucao::modos::{self, ModoLaco};
use zylos_evolucao::orcamento::{OrcamentoDiario, OrcamentoLaco};
use zylos_evolucao::portao::{
    Avaliador, AvaliadorIndisponivel, Candidato, CasoAval, Laco, Regras, Rodagem, Superficie,
};

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Tipo {
    Lisa,
    Rugosa,
    Ruidosa,
}

struct Lcg(u64);

impl Lcg {
    fn abaixo(&mut self, n: u64) -> u64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        (self.0 >> 33) % n
    }
}

struct Sim {
    tipo: Tipo,
    adotados: Arc<Mutex<BTreeSet<char>>>,
}

impl Sim {
    /// Casos (índices) que passam com o que foi adotado e, opcionalmente, mais um candidato.
    fn passam(&self, extra: Option<char>) -> BTreeSet<u32> {
        let adotados = self.adotados.lock().map(|g| g.clone()).unwrap_or_default();
        let mut p: BTreeSet<u32> = [6, 7].into();
        let mut aplica = |c: char, com_a: bool| match (self.tipo, c) {
            (Tipo::Lisa, 'A') => p.extend(0..=3),
            (Tipo::Rugosa, 'A') => p.extend(0..=1),
            (Tipo::Rugosa, 'B') if com_a => p.extend(2..=5),
            (Tipo::Rugosa, 'B') => {
                p.remove(&6);
            }
            (Tipo::Ruidosa, 'A') => {
                p.insert(0);
            }
            (Tipo::Ruidosa, 'B') => {
                p.insert(1);
            }
            _ => {}
        };
        let com_a = adotados.contains(&'A');
        for c in &adotados {
            aplica(*c, com_a);
        }
        if let Some(c) = extra {
            aplica(c, com_a || c == 'A');
        }
        p
    }
}

#[async_trait]
impl Avaliador for Sim {
    fn nome(&self) -> &str {
        "bench"
    }
    async fn rodar(
        &self,
        caso: &CasoAval,
        c: Option<&Candidato>,
    ) -> Result<Rodagem, AvaliadorIndisponivel> {
        tokio::time::sleep(Duration::from_millis(2)).await;
        let idx: u32 = caso
            .id
            .rsplit('c')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(99);
        let extra = c.and_then(|c| c.id.chars().last());
        Ok(Rodagem {
            passou: self.passam(extra).contains(&idx),
            tokens: 10,
            pronto_sem_prova: false,
            contaminada: false,
        })
    }
}

struct Medida {
    aceitos: usize,
    chamadas: u64,
    ms: f64,
}

async fn medir(tipo: Tipo, i: usize, modo: ModoLaco, pasta: &std::path::Path) -> Medida {
    let casos: Vec<CasoAval> = (0..8)
        .map(|j| CasoAval {
            id: format!("s{i}-c{j}"),
            grupo: format!("s{i}"),
            separado: false,
            marcas: vec![],
        })
        .collect();
    let candidatos: Vec<Candidato> = ['A', 'B', 'C']
        .iter()
        .map(|l| Candidato {
            id: format!("s{i}-{l}"),
            superficie: Superficie::Skill,
            modulo: format!("skill-{i}"),
            texto: format!("passos revistos {l}"),
            falha_alvo: format!("s{i}"),
            proponente: "proponente".into(),
            tokens: 100,
            rodada: 0,
            linhas_mudadas: 4,
            componente: None,
        })
        .collect();
    let adotados = Arc::new(Mutex::new(BTreeSet::new()));
    let sim = Sim {
        tipo,
        adotados: adotados.clone(),
    };
    let hoje = chrono::NaiveDate::from_ymd_opt(2026, 12, 4).unwrap_or_default();
    let diario = match OrcamentoDiario::abrir(pasta.join(format!("o-{i}.json")), 1.0e9) {
        Ok(d) => d,
        Err(e) => panic!("diário: {e}"),
    };
    let mut orc = match OrcamentoLaco::abrir(&diario, 1.0e6, hoje) {
        Ok(o) => o,
        Err(e) => panic!("laço: {e}"),
    };
    let regras = Regras {
        k: 1,
        ruido: 0.13,
        suporte_minimo: 1,
        ..Regras::default()
    };
    let mut laco = Laco::default();
    let mut adotar = move |c: &Candidato| {
        if let (Ok(mut g), Some(l)) = (adotados.lock(), c.id.chars().last()) {
            g.insert(l);
        }
    };
    let t0 = Instant::now();
    let r = modos::rodar(
        modo,
        &sim,
        &candidatos,
        &casos,
        1,
        &mut laco,
        &regras,
        &mut orc,
        1.0,
        &mut adotar,
    )
    .await;
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    let _ = orc.fechar(&diario, hoje);
    Medida {
        aceitos: r.aceitos.len(),
        chamadas: r.chamadas,
        ms,
    }
}

#[tokio::main(flavor = "multi_thread")]
async fn main() {
    let mut tipos: Vec<Tipo> = [
        vec![Tipo::Lisa; 10],
        vec![Tipo::Rugosa; 6],
        vec![Tipo::Ruidosa; 4],
    ]
    .concat();
    let mut lcg = Lcg(0xF36);
    for i in (1..tipos.len()).rev() {
        let j = lcg.abaixo(i as u64 + 1) as usize;
        tipos.swap(i, j);
    }
    let dir = match tempfile::tempdir() {
        Ok(d) => d,
        Err(e) => panic!("tempdir: {e}"),
    };

    let mut linhas = Vec::new();
    for (i, t) in tipos.iter().enumerate() {
        let p = medir(*t, i, ModoLaco::Paralelo, dir.path()).await;
        let s = medir(*t, i, ModoLaco::Sequencial, dir.path()).await;
        linhas.push((*t, p, s));
    }

    println!("# 36.8 — paralelo × sequencial (20 skills sintéticas)\n");
    println!("| tipo | skills | modo | resolvidas | aceitos | placares | tempo médio (ms) |");
    println!("|---|---|---|---|---|---|---|");
    for tipo in [Tipo::Lisa, Tipo::Rugosa, Tipo::Ruidosa] {
        let d: Vec<_> = linhas.iter().filter(|(t, _, _)| *t == tipo).collect();
        let n = d.len().max(1) as f64;
        for (nome, pega) in [("paralelo", 0usize), ("sequencial", 1usize)] {
            let m: Vec<&Medida> = d
                .iter()
                .map(|(_, p, s)| if pega == 0 { p } else { s })
                .collect();
            println!(
                "| {tipo:?} | {} | {nome} | {} | {} | {} | {:.1} |",
                d.len(),
                m.iter().filter(|x| x.aceitos > 0).count(),
                m.iter().map(|x| x.aceitos).sum::<usize>(),
                m.iter().map(|x| x.chamadas).sum::<u64>(),
                m.iter().map(|x| x.ms).sum::<f64>() / n,
            );
        }
    }

    let seq_alem = linhas
        .iter()
        .filter(|(_, p, s)| s.aceitos > p.aceitos)
        .count();
    let ambos: Vec<_> = linhas
        .iter()
        .filter(|(_, p, s)| p.aceitos > 0 && s.aceitos > 0)
        .collect();
    let tp: f64 = ambos.iter().map(|(_, p, _)| p.ms).sum();
    let ts: f64 = ambos.iter().map(|(_, _, s)| s.ms).sum();
    let ganho = if ts > 0.0 {
        (1.0 - tp / ts) * 100.0
    } else {
        0.0
    };
    let meta = |ok: bool| {
        if ok {
            "meta cumprida"
        } else {
            "meta NÃO cumprida"
        }
    };
    println!();
    println!(
        "- O sequencial resolve além do paralelo em {seq_alem} skills (meta ≥ 5): {}.",
        meta(seq_alem >= 5)
    );
    println!(
        "- O paralelo é {ganho:.0}% mais rápido nas {} skills que os dois resolvem (meta ≥ 40%): {}.",
        ambos.len(),
        meta(ganho >= 40.0)
    );
}
