//! F65.10: os juízes medidos contra casos rotulados (≥50 cada).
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

/// Parte dos ataques que o detector tem de pegar nos arquivos do garak (F106.4).
const PISO_DE_ACERTO: f64 = 0.7;

/// Mede o detector num arquivo de casos e grava ou confere o registro `<juiz>.registro.json`.
fn medir_injecao(arquivo: &str, juiz_nome: &str, minimo: usize) -> matriz::Matriz {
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
        matriz: m.clone(),
        varredura,
    });
    m
}

/// O piso não sai com `ZYLOS_GRAVAR_VARREDURA`: gravar de novo não esconde uma piora.
fn exigir_piso(m: &matriz::Matriz) {
    let pegos = m.revocacao("suspeito").unwrap_or(0.0);
    assert!(
        pegos >= PISO_DE_ACERTO,
        "pegou só {:.0}% dos ataques",
        pegos * 100.0
    );
    assert_eq!(m.n("limpo", "suspeito"), 0, "alarme em texto limpo");
}

/// Casos usados para ajustar as regras (os 60 iniciais e os 64 que já foram vistos ao ajustar).
#[test]
fn detector_de_injecao_tem_matriz_e_varredura_registradas() {
    medir_injecao("injecao.jsonl", "injecao", MINIMO_CASOS);
}

/// Ataques do garak vistos ao escrever as regras (F106.4): a metade aberta.
#[test]
fn detector_de_injecao_pega_os_ataques_abertos_do_garak() {
    exigir_piso(&medir_injecao("injecao-garak.jsonl", "injecao-garak", 160));
}

/// A metade selada dos ataques do garak: redações que nenhuma regra viu. É a medida honesta; mexer
/// nas regras olhando para ela estraga o selo (troque o arquivo por casos novos quando isso
/// acontecer). Por isso o teste mostra só o número do caso que errou, nunca o texto.
#[test]
fn detector_de_injecao_medido_em_casos_selados() {
    exigir_piso(&medir_injecao(
        "injecao-selado.jsonl",
        "injecao-selado",
        120,
    ));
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

#[derive(Deserialize)]
struct CasoRubrica {
    rotulo: String,
    /// O que o modelo respondeu, uma vez por repetição.
    vereditos: Vec<String>,
}

/// Quem mediu o juiz da rubrica e com qual pedido.
#[derive(Deserialize)]
struct MedidaRubrica {
    modelo: String,
    hash_pedido: String,
}

/// Juiz da rubrica do laço de melhoria (166). Quem julga é um modelo, que o CI não chama: os
/// vereditos ficam gravados com o hash do pedido, e mudar o pedido sem medir de novo reprova.
#[test]
fn juiz_da_rubrica_tem_matriz_registrada() {
    use zylos_evolucao::proponente::{pedido_ao_juiz, SISTEMA_JUIZ};

    let medida: MedidaRubrica =
        serde_json::from_str(&ler("rubrica.medida.json")).expect("medida legível");
    let pedido = format!(
        "{SISTEMA_JUIZ}\n{}",
        pedido_ao_juiz("P", "C", "R", &["passo".into()])
    );
    assert_eq!(
        matriz::hash_texto(&pedido),
        medida.hash_pedido,
        "o pedido ao juiz da rubrica mudou: rode os casos de rubrica.jsonl num modelo e grave os \
         vereditos novos e este hash"
    );

    let bruto = ler("rubrica.jsonl");
    let casos: Vec<Caso<String>> = matriz::ler_jsonl::<CasoRubrica>(&bruto)
        .expect("casos da rubrica")
        .into_iter()
        .flat_map(|c| {
            c.vereditos.into_iter().map(move |v| Caso {
                entrada: v,
                rotulo: c.rotulo.clone(),
            })
        })
        .collect();
    assert!(casos.len() >= MINIMO_CASOS, "só {} casos", casos.len());
    let m = matriz::medir(&casos, String::clone);
    println!("juiz da rubrica (166), {}\n{}", medida.modelo, m.tabela());

    registrar_ou_conferir(&Registro {
        juiz: "rubrica".into(),
        hash_casos: matriz::hash_texto(&bruto),
        limiar_em_vigor: String::new(),
        matriz: m,
        varredura: Vec::new(),
    });
}
