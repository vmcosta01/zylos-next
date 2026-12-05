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
=== PROBLEMAS A CORRIGIR ===
1. estatistica.rs: tire o `use std::f64;` e as constantes depreciadas `std::f64::NAN`/`INFINITY` (use `f64::NAN`, `f64::INFINITY`); ordene com `total_cmp` depois de filtrar.
2. mad_relativo/iqr_relativo podem continuar devolvendo None com mediana 0, mas `julgar` tem de tratar None como amostra instável (nunca como estável).
9. (só a parte de estatística) Testes de mad_relativo e iqr_relativo com valores conhecidos.
(Corrija só estatistica.rs; portao.rs é de outro colega.)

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
