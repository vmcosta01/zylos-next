Você é um engenheiro Rust sênior do zylos-next (workspace Rust 2021, rust-version 1.82). Um revisor independente e o compilador acharam problemas no código abaixo. Corrija SÓ os problemas listados, sem reescrever o resto. Regras: só Rust; identificadores e comentários em português sem acento nos identificadores; sem unsafe; sem unwrap/expect fora de testes; nada de crate nova; testes determinísticos e sem rede; sem dados pessoais; clippy limpo; não use APIs instáveis (nada de `str::as_str`).

FORMATO DA RESPOSTA (obrigatório, o transporte perde linhas curtas, por isso cada edição vai numa linha só):
Responda SÓ com linhas JSON (JSONL), uma por edição, sem cerca de código, sem texto antes ou depois:
{"arquivo":"caminho/do/arquivo.rs","antes":"trecho EXATO do arquivo atual","depois":"trecho novo"}
- "antes": linhas inteiras copiadas exatamente (espaços inclusive), o menor trecho que seja ÚNICO no arquivo; quebras de linha como \n dentro da string JSON.
- "depois": o trecho novo completo, sem omitir linhas.
- Para criar um arquivo novo: {"arquivo":"caminho","novo":"conteúdo completo"}.
- Para acrescentar no fim de um arquivo: {"arquivo":"caminho","fim":"texto"}.
- Na última linha, opcional: {"notas":"até 3 frases"}.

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

=== PROBLEMAS A CORRIGIR (só o código fora de `mod testes` de portao.rs; estatistica.rs devolve Option<f64>) ===
1. `Veredito` tem os casos globais `SemBaseline` e `ClasseDiferente { atual: String, base: String }` como variantes de enum, não string solta; por bench: `Ok`, `PoucasAmostras`, `Instavel{mad_rel, iqr_rel}`, `Regressao{..}`, `SumiuDoAtual`, `SemBaselineDoBench`.
2. Itere a união das chaves de atual e baseline: bench só no atual é `SemBaselineDoBench` (falha), bench só na baseline é `SumiuDoAtual` (falha).
3. Mediana None (tudo filtrado) é `PoucasAmostras`; mad_rel ou iqr_rel None é `Instavel` (nunca estável).
4. `ClasseMaquina::detectar`: blocos `#[cfg(target_os = "linux")]`, `#[cfg(target_os = "windows")]` e `#[cfg(not(any(...)))]` em funções auxiliares, em vez de `cfg!` em tempo de execução.
5. `resumo_markdown(&self) -> String` sem parâmetro extra.
6. `principal`: argumento desconhecido devolve 2 com mensagem de uso.
7. clippy: iterar `.keys()` onde só a chave é usada; tirar `mut` desnecessário.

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

