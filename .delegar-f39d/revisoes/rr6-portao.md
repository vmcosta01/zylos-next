Você é revisor de código Rust do zylos-next (repositório público, tudo em Rust). Esta é a SEGUNDA revisão de uma tarefa: confira (1) se cada problema da lista abaixo foi de fato corrigido e (2) se as correções criaram problemas novos (bugs, casos de borda, testes frágeis, clippy).
Responda em português: "VEREDITO: aprovado | aprovado com ajustes | reprovado", depois a lista numerada de pendências, cada uma com arquivo, trecho e correção curta. Só problemas reais, nada de estilo. No máximo 40 linhas.

=== PROBLEMAS A CORRIGIR ===
1. estatistica.rs: tire o `use std::f64;` e as constantes depreciadas `std::f64::NAN`/`INFINITY` (use `f64::NAN`, `f64::INFINITY`); ordene com `total_cmp` depois de filtrar.
2. mad_relativo/iqr_relativo podem continuar devolvendo None com mediana 0, mas `julgar` tem de tratar None como amostra instável (nunca como estável).
3. portao.rs: `Veredito` precisa ter os casos globais `SemBaseline` e `ClasseDiferente { atual: String, base: String }` como variantes de enum, não string solta.
4. ClasseMaquina::detectar: use blocos `#[cfg(target_os = "linux")]`, `#[cfg(target_os = "windows")]` e `#[cfg(not(any(...)))]` em vez de `cfg!` em tempo de execução.
5. `resumo_markdown` deve ser `pub fn resumo_markdown(&self) -> String` (sem parâmetro extra), iterando os próprios resultados.
6. Bench presente no atual e ausente na baseline é falha (`SemBaselineDoBench`), assim como bench que some do atual. Itere a união das chaves.
7. Mediana None (todos os valores filtrados) é falha de amostra (`PoucasAmostras`), não 0.0.
8. `principal`: argumento desconhecido devolve 2 com mensagem de uso.
9. Testes novos: mad_relativo e iqr_relativo com valores conhecidos; `principal` com arquivos temporários (aprovado=0, reprovado=1, uso errado=2) — use tempfile se precisar e eu adiciono em dev-dependencies; a frase de BM25 aparece no markdown quando um bench tem "bm25" no nome.
10. clippy: portao.rs ~166 "iterate on a map's keys" (use `.keys()`), ~384 variável que não precisa de `mut`.

Resultado: 22 testes passam.
=== crates/zylos-medicao/src/estatistica.rs ===
fn limpar(dados: &[f64]) -> Vec<f64> {
    dados.iter().copied().filter(|v| v.is_finite()).collect()
}

pub fn mediana(dados: &[f64]) -> Option<f64> {
    let mut v = limpar(dados);
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.total_cmp(b));
    let n = v.len();
    if n % 2 == 0 {
        Some((v[n / 2 - 1] + v[n / 2]) / 2.0)
    } else {
        Some(v[n / 2])
    }
}

/// Quartis por interpolacao linear (metodo R-7).
/// Para probabilidade p e n elementos (ordenados), o indice continuo
/// e h = (n - 1) * p. O resultado e v[floor(h)] + (h - floor(h)) * (v[ceil(h)] - v[floor(h)]).
pub fn quartis(dados: &[f64]) -> Option<(f64, f64, f64)> {
    let mut v = limpar(dados);
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let n = v.len();
    let q = |p: f64| -> f64 {
        let h = (n as f64 - 1.0) * p;
        let lo = h.floor() as usize;
        let hi = h.ceil() as usize;
        let frac = h - lo as f64;
        v[lo] + frac * (v[hi] - v[lo])
    };
    Some((q(0.25), q(0.50), q(0.75)))
}

pub fn iqr(dados: &[f64]) -> Option<f64> {
    quartis(dados).map(|(q1, _, q3)| q3 - q1)
}

pub fn mad(dados: &[f64]) -> Option<f64> {
    let med = mediana(dados)?;
    let v = limpar(dados);
    let desvios: Vec<f64> = v.into_iter().map(|x| (x - med).abs()).collect();
    mediana(&desvios)
}

pub fn mad_relativo(dados: &[f64]) -> Option<f64> {
    let m = mad(dados)?;
    let med = mediana(dados)?;
    if med == 0.0 { None } else { Some(m / med) }
}

pub fn iqr_relativo(dados: &[f64]) -> Option<f64> {
    let i = iqr(dados)?;
    let med = mediana(dados)?;
    if med == 0.0 { None } else { Some(i / med) }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn teste_mediana() {
        assert_eq!(mediana(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(mediana(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
        assert_eq!(mediana(&[]), None);
        assert_eq!(mediana(&[f64::NAN, f64::INFINITY]), None);
    }

    #[test]
    fn teste_quartis() {
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        let (q1, q2, q3) = quartis(&d).unwrap();
        assert!((q1 - 2.0).abs() < 1e-9);
        assert!((q2 - 3.0).abs() < 1e-9);
        assert!((q3 - 4.0).abs() < 1e-9);
    }

    #[test]
    fn teste_iqr_mad() {
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        assert!((iqr(&d).unwrap() - 2.0).abs() < 1e-9);
        assert!((mad(&d).unwrap() - 1.0).abs() < 1e-9);
    }

    #[test]
    fn teste_relativos() {
        let d = [10.0, 10.0, 10.0, 10.0, 10.0];
        assert_eq!(mad_relativo(&d), Some(0.0));
        assert_eq!(iqr_relativo(&d), Some(0.0));
    }

    #[test]
    fn teste_mad_relativo_valores_conhecidos() {
        // dados: 1..=5 => mediana=3, desvios absolutos: [2,1,0,1,2] => mad=1, mad_relativo=1/3
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        let mr = mad_relativo(&d).unwrap();
        assert!((mr - 1.0 / 3.0).abs() < 1e-9);
        // mediana zero => None (tratado como instavel no portao)
        let z = [-1.0, 0.0, 1.0];
        assert_eq!(mad_relativo(&z), None);
        // entrada vazia => None
        assert_eq!(mad_relativo(&[]), None);
    }

    #[test]
    fn teste_iqr_relativo_valores_conhecidos() {
        // dados: 1..=5 => q1=2, q3=4, iqr=2, mediana=3, iqr_relativo=2/3
        let d = [1.0, 2.0, 3.0, 4.0, 5.0];
        let ir = iqr_relativo(&d).unwrap();
        assert!((ir - 2.0 / 3.0).abs() < 1e-9);
        // mediana zero => None (tratado como instavel no portao)
        let z = [-1.0, 0.0, 1.0];
        assert_eq!(iqr_relativo(&z), None);
        // entrada vazia => None
        assert_eq!(iqr_relativo(&[]), None);
    }
}
=== crates/zylos-medicao/src/portao.rs ===
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::path::PathBuf;

use crate::estatistica;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ClasseMaquina {
    pub cpu: String,
    pub nucleos: u32,
    pub so: String,
    pub arq: String,
}

impl ClasseMaquina {
    pub fn detectar() -> Self {
        #[cfg(target_os = "linux")]
        let cpu = fs::read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|c| c.lines().find(|l| l.starts_with("model name")).map(str::to_owned))
            .and_then(|l| l.split(':').nth(1).map(|s| s.trim().to_owned()))
            .unwrap_or_else(|| "desconhecida".to_owned());
        #[cfg(target_os = "windows")]
        let cpu = env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "desconhecida".to_owned());
        #[cfg(not(any(target_os = "linux", target_os = "windows")))]
        let cpu = "desconhecida".to_owned();
        let nucleos = std::thread::available_parallelism()
            .map(|n| n.get() as u32)
            .unwrap_or(0);
        Self {
            cpu,
            nucleos,
            so: env::consts::OS.to_owned(),
            arq: env::consts::ARCH.to_owned(),
        }
    }

    pub fn chave(&self) -> String {
        let c = self.cpu.to_lowercase().replace(' ', "_");
        format!("{}-{}-{}-{}", c, self.nucleos, self.so, self.arq)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Amostras {
    pub classe: ClasseMaquina,
    pub medidas: BTreeMap<String, Vec<f64>>,
}

#[derive(Debug, Clone)]
pub struct Regras {
    pub min_amostras: usize,
    pub mad_rel_max: f64,
    pub iqr_rel_max: f64,
    pub tolerancia: f64,
}

impl Default for Regras {
    fn default() -> Self {
        Self {
            min_amostras: 10,
            mad_rel_max: 0.05,
            iqr_rel_max: 0.10,
            tolerancia: 0.05,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ResultadoBench {
    Ok,
    PoucasAmostras,
    Instavel { mad_rel: f64, iqr_rel: f64 },
    Regressao { mediana_atual: f64, mediana_base: f64, delta: f64 },
    SumiuDoAtual,
    SemBaselineDoBench,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum Veredito {
    SemBaseline,
    ClasseDiferente { atual: String, base: String },
    Resultados { aprovado: bool, benches: BTreeMap<String, ResultadoBench> },
}

impl Veredito {
    pub fn resumo_markdown(&self) -> String {
        let mut md = String::from("# Veredito do Portao\n\n");
        let resultados = match self {
            Veredito::SemBaseline => {
                md.push_str("**Erro:** SemBaseline\n\n");
                return md;
            }
            Veredito::ClasseDiferente { atual, base } => {
                md.push_str(&format!("**Erro:** ClasseDiferente{{atual:{}, base:{}}}\n\n", atual, base));
                return md;
            }
            Veredito::Resultados { aprovado, benches } => {
                md.push_str(&format!(
                    "**Status:** {}\n\n",
                    if *aprovado { "Aprovado" } else { "Reprovado" }
                ));
                benches
            }
        };
        md.push_str("| Bench | Resultado |\n|---|---|\n");
        for (nome, res) in resultados {
            let desc = match res {
                ResultadoBench::Ok => "Ok".to_owned(),
                ResultadoBench::PoucasAmostras => "Poucas amostras".to_owned(),
                ResultadoBench::Instavel { mad_rel, iqr_rel } => {
                    format!("Instavel (mad={:.4}, iqr={:.4})", mad_rel, iqr_rel)
                }
                ResultadoBench::Regressao {
                    mediana_atual,
                    mediana_base,
                    delta,
                } => {
                    format!(
                        "Regressao (atual={:.2}, base={:.2}, delta={:.4})",
                        mediana_atual, mediana_base, delta
                    )
                }
                ResultadoBench::SumiuDoAtual => "Sumiu do atual".to_owned(),
                ResultadoBench::SemBaselineDoBench => "Sem baseline do bench".to_owned(),
            };
            md.push_str(&format!("| {} | {} |\n", nome, desc));
        }
        if resultados.keys().any(|n| n.to_lowercase().contains("bm25")) {
            md.push_str("\nMedição sem embeddings quando o bench é só BM25; compare só com baseline desta mesma máquina.\n");
        }
        md
    }
}

fn verificar_estabilidade(dados: &[f64], r: &Regras) -> Result<(), ResultadoBench> {
    if dados.len() < r.min_amostras {
        return Err(ResultadoBench::PoucasAmostras);
    }
    let mr = estatistica::mad_relativo(dados);
    let ir = estatistica::iqr_relativo(dados);
    match (mr, ir) {
        (Some(m), Some(i)) => {
            if m > r.mad_rel_max || i > r.iqr_rel_max {
                Err(ResultadoBench::Instavel { mad_rel: m, iqr_rel: i })
            } else {
                Ok(())
            }
        }
        _ => Err(ResultadoBench::Instavel {
            mad_rel: mr.unwrap_or(f64::INFINITY),
            iqr_rel: ir.unwrap_or(f64::INFINITY),
        }),
    }
}

pub fn julgar(atual: &Amostras, baseline: Option<&Amostras>, r: &Regras) -> Veredito {
    let Some(base) = baseline else {
        return Veredito::SemBaseline;
    };
    if atual.classe != base.classe {
        return Veredito::ClasseDiferente {
            atual: atual.classe.chave(),
            base: base.classe.chave(),
        };
    }

    let mut resultados = BTreeMap::new();
    let mut todos_ok = true;

    let todas_chaves: BTreeSet<String> = atual
        .medidas
        .keys()
        .chain(base.medidas.keys())
        .cloned()
        .collect();

    for nome in todas_chaves {
        let dados_atual = atual.medidas.get(&nome);
        let dados_base = base.medidas.get(&nome);

        match (dados_atual, dados_base) {
            (None, Some(_)) => {
                resultados.insert(nome, ResultadoBench::SumiuDoAtual);
                todos_ok = false;
            }
            (Some(_), None) => {
                resultados.insert(nome, ResultadoBench::SemBaselineDoBench);
                todos_ok = false;
            }
            (Some(da), Some(db)) => {
                if let Err(e) = verificar_estabilidade(da, r) {
                    resultados.insert(nome, e);
                    todos_ok = false;
                    continue;
                }
                if let Err(e) = verificar_estabilidade(db, r) {
                    resultados.insert(nome, e);
                    todos_ok = false;
                    continue;
                }

                let med_atual_opt = estatistica::mediana(da);
                let med_base_opt = estatistica::mediana(db);

                match (med_atual_opt, med_base_opt) {
                    (Some(med_atual), Some(med_base)) => {
                        if med_base > 0.0 && med_atual > med_base * (1.0 + r.tolerancia) {
                            let delta = (med_atual - med_base) / med_base;
                            resultados.insert(
                                nome,
                                ResultadoBench::Regressao {
                                    mediana_atual: med_atual,
                                    mediana_base: med_base,
                                    delta,
                                },
                            );
                            todos_ok = false;
                        } else {
                            resultados.insert(nome, ResultadoBench::Ok);
                        }
                    }
                    _ => {
                        resultados.insert(nome, ResultadoBench::PoucasAmostras);
                        todos_ok = false;
                    }
                }
            }
            (None, None) => {}
        }
    }

    Veredito::Resultados {
        aprovado: todos_ok,
        benches: resultados,
    }
}

pub fn principal(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("Uso: zylos-medicao <classe|julgar> [opcoes]");
        return 2;
    }
    match args[0].as_str() {
        "classe" => {
            let c = ClasseMaquina::detectar();
            match serde_json::to_string_pretty(&c) {
                Ok(s) => {
                    println!("{}", s);
                    0
                }
                Err(_) => 2,
            }
        }
        "julgar" => {
            let mut caminho_atual = None;
            let mut caminho_base = None;
            let mut dir_saida = None;
            let mut i = 1;
            while i < args.len() {
                match args[i].as_str() {
                    "--atual" => {
                        i += 1;
                        caminho_atual = args.get(i).cloned();
                    }
                    "--baseline" => {
                        i += 1;
                        caminho_base = args.get(i).cloned();
                    }
                    "--saida" => {
                        i += 1;
                        dir_saida = args.get(i).cloned();
                    }
                    desconhecido => {
                        eprintln!("Argumento desconhecido: {}", desconhecido);
                        eprintln!("Uso: zylos-medicao julgar --atual A.json --baseline B.json [--saida DIR]");
                        return 2;
                    }
                }
                i += 1;
            }
            let (Some(ca), Some(cb)) = (caminho_atual, caminho_base) else {
                eprintln!("Uso: zylos-medicao julgar --atual A.json --baseline B.json [--saida DIR]");
                return 2;
            };
            let atual: Amostras = match fs::read_to_string(&ca)
                .map_err(|e| e.to_string())
                .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
            {
                Ok(a) => a,
                Err(_) => return 2,
            };
            let baseline: Amostras = match fs::read_to_string(&cb)
                .map_err(|e| e.to_string())
                .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
            {
                Ok(b) => b,
                Err(_) => return 2,
            };
            let regras = Regras::default();
            let veredito = julgar(&atual, Some(&baseline), &regras);
            let md = veredito.resumo_markdown();
            let json = match serde_json::to_string_pretty(&veredito) {
                Ok(j) => j,
                Err(_) => return 2,
            };

            if let Some(dir) = dir_saida {
                let p = PathBuf::from(dir);
                if fs::create_dir_all(&p).is_err() {
                    return 2;
                }
                if fs::write(p.join("portao.json"), json).is_err() {
                    return 2;
                }
                if fs::write(p.join("portao.md"), md).is_err() {
                    return 2;
                }
            } else {
                println!("{}", json);
            }
            let aprovado = matches!(veredito, Veredito::Resultados { aprovado: true, .. });
            if aprovado { 0 } else { 1 }
        }
        _ => 2,
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::io::Write;

    fn classe_teste() -> ClasseMaquina {
        ClasseMaquina {
            cpu: "teste".into(),
            nucleos: 4,
            so: "linux".into(),
            arq: "x86_64".into(),
        }
    }

    fn amostras_fake(medidas: BTreeMap<String, Vec<f64>>) -> Amostras {
        Amostras {
            classe: classe_teste(),
            medidas,
        }
    }

    fn dados_estaveis(base: f64) -> Vec<f64> {
        (0..15).map(|i| base + (i as f64 * 0.0001)).collect()
    }

    fn dados_instaveis(base: f64) -> Vec<f64> {
        (0..15).map(|i| base + (i as f64 * 2.0)).collect()
    }

    #[test]
    fn falha_sem_baseline() {
        let a = amostras_fake(BTreeMap::new());
        let v = julgar(&a, None, &Regras::default());
        assert_eq!(v, Veredito::SemBaseline);
    }

    #[test]
    fn falha_classe_diferente() {
        let mut a = amostras_fake(BTreeMap::new());
        let b = amostras_fake(BTreeMap::new());
        a.classe.cpu = "outra".into();
        let v = julgar(&a, Some(&b), &Regras::default());
        assert!(matches!(v, Veredito::ClasseDiferente { .. }));
    }

    #[test]
    fn instavel_rejeitada_mesmo_mais_rapida() {
        let mut ma = BTreeMap::new();
        ma.insert("bench1".into(), dados_instaveis(5.0));
        let mut mb = BTreeMap::new();
        mb.insert("bench1".into(), dados_estaveis(10.0));
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let v = julgar(&a, Some(&b), &Regras::default());
        match v {
            Veredito::Resultados { aprovado, benches } => {
                assert!(!aprovado);
                assert!(matches!(
                    benches.get("bench1"),
                    Some(ResultadoBench::Instavel { .. })
                ));
            }
            _ => panic!("esperado Resultados"),
        }
    }

    #[test]
    fn regressao_10_por_cento_falha() {
        let mut ma = BTreeMap::new();
        ma.insert("bench1".into(), dados_estaveis(11.0));
        let mut mb = BTreeMap::new();
        mb.insert("bench1".into(), dados_estaveis(10.0));
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let v = julgar(&a, Some(&b), &Regras::default());
        match v {
            Veredito::Resultados { aprovado, benches } => {
                assert!(!aprovado);
                assert!(matches!(
                    benches.get("bench1"),
                    Some(ResultadoBench::Regressao { .. })
                ));
            }
            _ => panic!("esperado Resultados"),
        }
    }

    #[test]
    fn regressao_3_por_cento_passa() {
        let mut ma = BTreeMap::new();
        ma.insert("bench1".into(), dados_estaveis(10.3));
        let mut mb = BTreeMap::new();
        mb.insert("bench1".into(), dados_estaveis(10.0));
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let v = julgar(&a, Some(&b), &Regras::default());
        match v {
            Veredito::Resultados { aprovado, benches } => {
                assert!(aprovado);
                assert_eq!(benches.get("bench1"), Some(&ResultadoBench::Ok));
            }
            _ => panic!("esperado Resultados"),
        }
    }

    #[test]
    fn bench_sumido_do_atual_falha() {
        let ma = BTreeMap::new();
        let mut mb = BTreeMap::new();
        mb.insert("bench1".into(), dados_estaveis(10.0));
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let v = julgar(&a, Some(&b), &Regras::default());
        match v {
            Veredito::Resultados { aprovado, benches } => {
                assert!(!aprovado);
                assert_eq!(benches.get("bench1"), Some(&ResultadoBench::SumiuDoAtual));
            }
            _ => panic!("esperado Resultados"),
        }
    }

    #[test]
    fn bench_sem_baseline_falha() {
        let mut ma = BTreeMap::new();
        ma.insert("bench1".into(), dados_estaveis(10.0));
        let mb = BTreeMap::new();
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let v = julgar(&a, Some(&b), &Regras::default());
        match v {
            Veredito::Resultados { aprovado, benches } => {
                assert!(!aprovado);
                assert_eq!(benches.get("bench1"), Some(&ResultadoBench::SemBaselineDoBench));
            }
            _ => panic!("esperado Resultados"),
        }
    }

    #[test]
    fn frase_bm25_no_resumo() {
        let mut ma = BTreeMap::new();
        ma.insert("bm25_busca".into(), dados_estaveis(10.0));
        let mut mb = BTreeMap::new();
        mb.insert("bm25_busca".into(), dados_estaveis(10.0));
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let v = julgar(&a, Some(&b), &Regras::default());
        let md = v.resumo_markdown();
        assert!(md.contains("Medição sem embeddings quando o bench é só BM25; compare só com baseline desta mesma máquina."));
    }

    #[test]
    fn principal_aprovado_e_reprovado() {
        let dir = tempfile::tempdir().expect("criar tempdir");
        let mut ma = BTreeMap::new();
        ma.insert("bench1".into(), dados_estaveis(10.0));
        let mut mb = BTreeMap::new();
        mb.insert("bench1".into(), dados_estaveis(10.0));
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let pa = dir.path().join("atual.json");
        let pb = dir.path().join("base.json");
        let saida = dir.path().join("saida");
        fs::write(&pa, serde_json::to_string(&a).expect("serializar")).expect("escrever");
        fs::write(&pb, serde_json::to_string(&b).expect("serializar")).expect("escrever");
        let args_ok: Vec<String> = vec![
            "julgar".into(),
            "--atual".into(),
            pa.to_str().expect("caminho").into(),
            "--baseline".into(),
            pb.to_str().expect("caminho").into(),
            "--saida".into(),
            saida.to_str().expect("caminho").into(),
        ];
        assert_eq!(principal(&args_ok), 0);
        assert!(saida.join("portao.json").exists());
        assert!(saida.join("portao.md").exists());

        let mut mc = BTreeMap::new();
        mc.insert("bench1".into(), dados_estaveis(12.0));
        let c = amostras_fake(mc);
        let pc = dir.path().join("atual_lento.json");
        fs::write(&pc, serde_json::to_string(&c).expect("serializar")).expect("escrever");
        let args_reprovado: Vec<String> = vec![
            "julgar".into(),
            "--atual".into(),
            pc.to_str().expect("caminho").into(),
            "--baseline".into(),
            pb.to_str().expect("caminho").into(),
        ];
        assert_eq!(principal(&args_reprovado), 1);
    }

    #[test]
    fn principal_argumento_desconhecido() {
        let args: Vec<String> = vec!["julgar".into(), "--xyz".into()];
        assert_eq!(principal(&args), 2);
    }
}
