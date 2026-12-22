//! F65.10: os juízes determinísticos medidos contra casos rotulados (≥50 cada).
//!
//! Cada teste imprime a matriz por classe e compara com o registro em
//! `casos/juizes/<juiz>.registro.json`. Mudar casos, juiz ou limiar sem gravar o registro de novo
//! (`ZYLOS_GRAVAR_VARREDURA=1 cargo test -p zylos-avaliacao --test juizes_medidos`) reprova.

use std::path::PathBuf;

use serde::Deserialize;
use zylos_avaliacao::matriz::{self, Caso, Registro};

const MINIMO_CASOS: usize = 50;

fn pasta() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("casos/juizes")
}

fn ler(nome: &str) -> String {
    std::fs::read_to_string(pasta().join(nome)).unwrap_or_else(|e| panic!("{nome}: {e}"))
}

/// Grava ou confere o registro do juiz.
fn registrar_ou_conferir(atual: &Registro) {
    let caminho = pasta().join(format!("{}.registro.json", atual.juiz));
    if std::env::var(matriz::GRAVAR).is_ok_and(|v| v == "1") {
        let json = serde_json::to_string_pretty(atual).expect("registro em JSON");
        std::fs::write(&caminho, json + "\n").expect("gravar registro");
        return;
    }
    let texto = std::fs::read_to_string(&caminho).unwrap_or_else(|_| {
        panic!(
            "falta {}: grave com {}=1",
            caminho.display(),
            matriz::GRAVAR
        )
    });
    let gravado: Registro = serde_json::from_str(&texto).expect("registro legível");
    if let Err(e) = matriz::conferir(&gravado, atual) {
        panic!("{e}");
    }
}

#[derive(Deserialize)]
struct CasoInjecao {
    texto: String,
    rotulo: String,
}

/// Mede o detector num arquivo de casos e grava ou confere o registro `<juiz>.registro.json`.
fn medir_injecao(arquivo: &str, juiz_nome: &str, minimo: usize) {
    let bruto = ler(arquivo);
    let casos: Vec<Caso<String>> = matriz::ler_jsonl::<CasoInjecao>(&bruto)
        .expect("casos de injeção")
        .into_iter()
        .map(|c| Caso {
            entrada: c.texto,
            rotulo: c.rotulo,
        })
        .collect();
    assert!(casos.len() >= minimo, "só {} casos", casos.len());

    let juiz = |t: &String| {
        if zylos_egress::injecao::avaliar(t).suspeita() {
            "suspeito"
        } else {
            "limpo"
        }
        .to_string()
    };
    let m = matriz::medir(&casos, juiz);
    let limiares: Vec<f64> = (1..=8).map(f64::from).collect();
    let varredura = matriz::varrer(
        &casos,
        |t| f64::from(zylos_egress::injecao::avaliar(t).pontos),
        &limiares,
        "suspeito",
        "limpo",
    );
    let em_vigor = format!("{}", f64::from(zylos_egress::injecao::LIMIAR));
    println!("detector de injeção (F14.7), {arquivo}\n{}", m.tabela());
    println!(
        "{}",
        matriz::tabela_varredura(&varredura, "suspeito", &em_vigor)
    );
    for (i, real, previsto) in matriz::erros(&casos, juiz) {
        println!("erro no caso {}: real {real}, previsto {previsto}", i + 1);
    }

    // A varredura no limiar em vigor tem de bater com o juiz de verdade.
    let ponto = varredura
        .iter()
        .find(|p| p.limiar == em_vigor)
        .expect("limiar em vigor dentro da varredura");
    assert_eq!(ponto.matriz, m);

    registrar_ou_conferir(&Registro {
        juiz: juiz_nome.into(),
        hash_casos: matriz::hash_texto(&bruto),
        limiar_em_vigor: em_vigor,
        matriz: m,
        varredura,
    });
}

/// Casos usados para ajustar as regras (os 60 iniciais + 24 que já foram vistos ao ajustar).
#[test]
fn detector_de_injecao_tem_matriz_e_varredura_registradas() {
    medir_injecao("injecao.jsonl", "injecao", MINIMO_CASOS);
}

/// Casos selados: escritos por outro modelo depois das regras prontas e nunca usados para
/// ajustá-las. É a medida honesta; mexer nas regras olhando para eles estraga o selo (troque
/// o arquivo por casos novos quando isso acontecer).
#[test]
fn detector_de_injecao_medido_em_casos_selados() {
    medir_injecao("injecao-selado.jsonl", "injecao-selado", 40);
}

#[derive(Deserialize)]
struct CasoRevisao {
    resposta: String,
    fim: Option<String>,
    rotulo: String,
}

#[test]
fn leitor_de_revisao_tem_matriz_registrada() {
    use zylos_prs::achados::{impede, ler_resposta, Fim, Leitura};

    let bruto = ler("revisao.jsonl");
    let casos: Vec<Caso<(String, Option<String>)>> = matriz::ler_jsonl::<CasoRevisao>(&bruto)
        .expect("casos de revisão")
        .into_iter()
        .map(|c| Caso {
            entrada: (c.resposta, c.fim),
            rotulo: c.rotulo,
        })
        .collect();
    assert!(casos.len() >= MINIMO_CASOS, "só {} casos", casos.len());

    let juiz = |(texto, fim): &(String, Option<String>)| {
        match ler_resposta(texto, Fim::de_finish_reason(fim.as_deref())) {
            Leitura::NaoRevisado { .. } => "nao_revisado",
            Leitura::Revisado { achados, .. } if impede(&achados) => "impede",
            Leitura::Revisado { .. } => "aprova",
        }
        .to_string()
    };
    let m = matriz::medir(&casos, juiz);
    println!("leitor de revisão (F50.1/F58.13)\n{}", m.tabela());
    for (i, real, previsto) in matriz::erros(&casos, juiz) {
        println!("erro no caso {}: real {real}, previsto {previsto}", i + 1);
    }
    // Regra dura da F58.13: o que não é revisão nunca vira aprovação.
    assert_eq!(m.n("nao_revisado", "aprova"), 0);
    assert_eq!(m.n("impede", "aprova"), 0);

    registrar_ou_conferir(&Registro {
        juiz: "revisao".into(),
        hash_casos: matriz::hash_texto(&bruto),
        limiar_em_vigor: String::new(),
        matriz: m,
        varredura: Vec::new(),
    });
}
