Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório): só blocos de edição, um por trecho alterado, assim:
### EDITAR: caminho/do/arquivo.rs
<<<<<<< ANTES
(trecho EXATO do arquivo atual, linhas inteiras, o menor trecho único possível)
=======
(trecho novo)
>>>>>>> DEPOIS

Para criar ou trocar um arquivo inteiro pequeno use "### ARQUIVO: caminho" seguido de bloco ```rust.
Copie o ANTES exatamente (espaços inclusive). Não omita linhas dentro do DEPOIS. Depois dos blocos, no máximo 5 linhas de notas. Seja conciso.

=== ESPECIFICAÇÃO ORIGINAL ===
TAREFA:
Item F39.46 (inspirado no codixing): alegações de desempenho com base estatística, não numa rodada solta. Portão que falha sem baseline da mesma classe de máquina e rejeita amostra instável.

A crate `crates/zylos-medicao` existe (deps serde, serde_json, thiserror). O `lib.rs` declara `pub mod sessao; pub mod recall; pub mod estatistica; pub mod portao;`. Escreva SÓ `src/estatistica.rs` e `src/portao.rs` (outro colega faz os demais).
estatistica.rs: `mediana`, `quartis` (método de interpolação linear, documentado), `iqr`, `mad` (desvio absoluto mediano), `mad_relativo = mad/mediana`, `iqr_relativo`. Entrada vazia => None. NaN/infinito são descartados antes.
portao.rs:
- `pub struct ClasseMaquina { pub cpu: String, pub nucleos: u32, pub so: String, pub arq: String }` com `pub fn detectar() -> ClasseMaquina` (lê std::env::consts e `std::thread::available_parallelism`; cpu de /proc/cpuinfo "model name" no Linux, variável PROCESSOR_IDENTIFIER no Windows, senão "desconhecida") e `chave()` normalizada.
- Formato JSON: `Amostras { classe: ClasseMaquina, medidas: BTreeMap<String /*nome do bench*/, Vec<f64> /*ms por rodada*/> }`. Baseline é um arquivo do mesmo formato, gerado pelo chamador na própria máquina (nada embutido).
- `pub struct Regras { pub min_amostras: usize /*10*/, pub mad_rel_max: f64 /*0.05*/, pub iqr_rel_max: f64 /*0.10*/, pub tolerancia: f64 /*0.05 = 5% mais lento ainda passa*/ }`.
- `pub fn julgar(atual: &Amostras, baseline: Option<&Amostras>, r: &Regras) -> Veredito`: falha (`SemBaseline`) se não há baseline ou se a classe da baseline difere da atual (`ClasseDiferente{..}`); por bench: `PoucasAmostras`, `Instavel{mad_rel, iqr_rel}` (atual OU baseline acima do limite), `Regressao{mediana_atual, mediana_base, delta}` se mediana_atual > mediana_base*(1+tolerancia), `Ok`; bench que some do atual é falha. Veredito final aprovado só se todos Ok. Inclua `resumo_markdown()`, com a frase "Medição sem embeddings quando o bench é só BM25; compare só com baseline desta mesma máquina." quando algum nome de bench contém "bm25".
- `pub fn principal(args: &[String]) -> i32`: subcomandos `julgar --atual A.json --baseline B.json [--saida DIR]` (grava DIR/portao.json e .md; 0 aprovado, 1 reprovado, 2 erro de uso) e `classe` (imprime a classe detectada em JSON). Parse à mão.
Testes: estatística com valores conhecidos; sem baseline falha; classe diferente falha; amostra instável rejeitada mesmo se mais rápida; regressão de 10% falha e de 3% passa; bench sumido falha.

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

=== crates/zylos-medicao/src/estatistica.rs (atual) ===
use std::f64;

fn limpar(dados: &[f64]) -> Vec<f64> {
    dados.iter().copied().filter(|v| v.is_finite()).collect()
}

pub fn mediana(dados: &[f64]) -> Option<f64> {
    let mut v = limpar(dados);
    if v.is_empty() {
        return None;
    }
    v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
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
}

=== crates/zylos-medicao/src/portao.rs (atual) ===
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
        let cpu = if cfg!(target_os = "linux") {
            fs::read_to_string("/proc/cpuinfo")
                .ok()
                .and_then(|c| c.lines().find(|l| l.starts_with("model name")).map(str::to_owned))
                .and_then(|l| l.split(':').nth(1).map(|s| s.trim().to_owned()))
                .unwrap_or_else(|| "desconhecida".to_owned())
        } else if cfg!(target_os = "windows") {
            env::var("PROCESSOR_IDENTIFIER").unwrap_or_else(|_| "desconhecida".to_owned())
        } else {
            "desconhecida".to_owned()
        };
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
    Sumido,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Veredito {
    pub aprovado: bool,
    pub erro_global: Option<String>,
    pub resultados: BTreeMap<String, ResultadoBench>,
}

impl Veredito {
    pub fn resumo_markdown(&self, nomes_bench: &BTreeSet<String>) -> String {
        let mut md = String::from("# Veredito do Portao\n\n");
        if let Some(e) = &self.erro_global {
            md.push_str(&format!("**Erro:** {}\n\n", e));
            return md;
        }
        md.push_str(&format!(
            "**Status:** {}\n\n",
            if self.aprovado { "Aprovado" } else { "Reprovado" }
        ));
        md.push_str("| Bench | Resultado |\n|---|---|\n");
        for (nome, res) in &self.resultados {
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
                ResultadoBench::Sumido => "Sumido".to_owned(),
            };
            md.push_str(&format!("| {} | {} |\n", nome, desc));
        }
        if nomes_bench.iter().any(|n| n.to_lowercase().contains("bm25")) {
            md.push_str("\nMedição sem embeddings quando o bench é só BM25; compare só com baseline desta mesma máquina.\n");
        }
        md
    }
}

fn verificar_estabilidade(dados: &[f64], r: &Regras) -> Result<(), ResultadoBench> {
    if dados.len() < r.min_amostras {
        return Err(ResultadoBench::PoucasAmostras);
    }
    let mr = estatistica::mad_relativo(dados).unwrap_or(0.0);
    let ir = estatistica::iqr_relativo(dados).unwrap_or(0.0);
    if mr > r.mad_rel_max || ir > r.iqr_rel_max {
        return Err(ResultadoBench::Instavel {
            mad_rel: mr,
            iqr_rel: ir,
        });
    }
    Ok(())
}

pub fn julgar(atual: &Amostras, baseline: Option<&Amostras>, r: &Regras) -> Veredito {
    let Some(base) = baseline else {
        return Veredito {
            aprovado: false,
            erro_global: Some("SemBaseline".to_owned()),
            resultados: BTreeMap::new(),
        };
    };
    if atual.classe != base.classe {
        return Veredito {
            aprovado: false,
            erro_global: Some(format!(
                "ClasseDiferente{{atual:{}, base:{}}}",
                atual.classe.chave(),
                base.classe.chave()
            )),
            resultados: BTreeMap::new(),
        };
    }

    let mut resultados = BTreeMap::new();
    let mut todos_ok = true;

    for (nome, _) in &base.medidas {
        let Some(dados_atual) = atual.medidas.get(nome) else {
            resultados.insert(nome.clone(), ResultadoBench::Sumido);
            todos_ok = false;
            continue;
        };
        let dados_base = base.medidas.get(nome).unwrap();

        if let Err(e) = verificar_estabilidade(dados_atual, r) {
            resultados.insert(nome.clone(), e);
            todos_ok = false;
            continue;
        }
        if let Err(e) = verificar_estabilidade(dados_base, r) {
            resultados.insert(nome.clone(), e);
            todos_ok = false;
            continue;
        }

        let med_atual = estatistica::mediana(dados_atual).unwrap_or(0.0);
        let med_base = estatistica::mediana(dados_base).unwrap_or(0.0);

        if med_base > 0.0 && med_atual > med_base * (1.0 + r.tolerancia) {
            let delta = (med_atual - med_base) / med_base;
            resultados.insert(
                nome.clone(),
                ResultadoBench::Regressao {
                    mediana_atual: med_atual,
                    mediana_base: med_base,
                    delta,
                },
            );
            todos_ok = false;
        } else {
            resultados.insert(nome.clone(), ResultadoBench::Ok);
        }
    }

    Veredito {
        aprovado: todos_ok,
        erro_global: None,
        resultados,
    }
}

pub fn principal(args: &[String]) -> i32 {
    if args.is_empty() {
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
                    _ => {}
                }
                i += 1;
            }
            let (Some(ca), Some(cb)) = (caminho_atual, caminho_base) else {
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
            let nomes: BTreeSet<String> = atual.medidas.keys().cloned().collect();
            let md = veredito.resumo_markdown(&nomes);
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
            if veredito.aprovado { 0 } else { 1 }
        }
        _ => 2,
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn amostras_fake(medidas: BTreeMap<String, Vec<f64>>) -> Amostras {
        Amostras {
            classe: ClasseMaquina {
                cpu: "teste".into(),
                nucleos: 4,
                so: "linux".into(),
                arq: "x86_64".into(),
            },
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
        assert!(!v.aprovado);
        assert_eq!(v.erro_global.as_deref(), Some("SemBaseline"));
    }

    #[test]
    fn falha_classe_diferente() {
        let mut a = amostras_fake(BTreeMap::new());
        let b = amostras_fake(BTreeMap::new());
        a.classe.cpu = "outra".into();
        let v = julgar(&a, Some(&b), &Regras::default());
        assert!(!v.aprovado);
        assert!(v.erro_global.unwrap().contains("ClasseDiferente"));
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
        assert!(!v.aprovado);
        assert!(matches!(
            v.resultados.get("bench1"),
            Some(ResultadoBench::Instavel { .. })
        ));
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
        assert!(!v.aprovado);
        assert!(matches!(
            v.resultados.get("bench1"),
            Some(ResultadoBench::Regressao { .. })
        ));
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
        assert!(v.aprovado);
        assert_eq!(v.resultados.get("bench1"), Some(&ResultadoBench::Ok));
    }

    #[test]
    fn bench_sumido_falha() {
        let mut ma = BTreeMap::new();
        let mut mb = BTreeMap::new();
        mb.insert("bench1".into(), dados_estaveis(10.0));
        let a = amostras_fake(ma);
        let b = amostras_fake(mb);
        let v = julgar(&a, Some(&b), &Regras::default());
        assert!(!v.aprovado);
        assert_eq!(v.resultados.get("bench1"), Some(&ResultadoBench::Sumido));
    }
}
