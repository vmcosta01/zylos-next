//! Ponta a ponta com uma skill Python de verdade: grava (com os dublês HTTP e SMTP), porta para
//! Rust, passa no portão com 100% dos casos, e o self-test recusa os 5 portes errados.
//! Pula quando não há `python3`/`python` no PATH.

use std::path::PathBuf;
use std::process::Command;

use serde_json::{json, Value};
use zylos_assimilator::selftest::{referencia, selftest};
use zylos_assimilator::{
    gate, record, Ambiente, ComandoOriginal, Efeito, GateOpts, HttpResponseRule, OpcoesGravacao,
    Recording, Resultado,
};

fn python() -> Option<&'static str> {
    ["python3", "python"].into_iter().find(|p| {
        Command::new(p)
            .arg("--version")
            .output()
            .map(|o| o.status.success())
            .unwrap_or(false)
    })
}

fn gravar(py: &str) -> Recording {
    let script =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/divisao/divisao.py");
    let original = ComandoOriginal::novo(py, &["divisao.py"]).com_arquivo(script);
    let mut op = OpcoesGravacao::nova("divisao");
    op.regras_http = vec![HttpResponseRule::nova("POST", "/alertas", 202, "{}")];
    op.fuzz = 32;
    record(
        &original,
        &[
            json!({"a": 10, "b": 3}),
            json!({"a": 7, "b": 0}),
            json!({"a": 250, "b": 5}),
            json!({"a": 9, "b": 2, "avisar": true}),
            json!({"a": -8, "b": 3}),
        ],
        &op,
    )
    .expect("grava a skill Python")
}

#[test]
fn skill_python_portada_passa_no_portao_e_selftest_recusa_os_5() {
    let Some(py) = python() else {
        eprintln!("sem python no PATH: pulando");
        return;
    };
    let rec = gravar(py);
    assert!(rec.instaveis.is_empty(), "instáveis: {:?}", rec.instaveis);
    assert_eq!(rec.cases.len(), 5);
    assert!(rec.heldout.len() >= 10);
    // Os efeitos do Python foram gravados pelos dublês.
    let c = |id: &str| rec.cases.iter().find(|c| c.id == id).unwrap();
    assert_eq!(
        c("c003").efeitos,
        vec![Efeito::http("POST", "/alertas", json!({"valor": 250}))]
    );
    assert!(
        matches!(&c("c004").efeitos[..], [Efeito::Email { para, dados, .. }]
        if para == &["dono@local".to_string()] && dados.ends_with("9/2"))
    );
    assert_eq!(
        c("c002").resultado,
        Resultado::erro("ZeroDivisionError", "division by zero")
    );

    let pasta = tempfile::tempdir().unwrap();
    rec.salvar(pasta.path()).unwrap();
    let opts = GateOpts {
        exigir_caso_de_erro: true,
        proibidos: vec![pasta.path().to_path_buf()],
        ..Default::default()
    };
    let g = gate(&rec, &referencia, &opts);
    assert!(g.aprovado(), "{:#?}", g);

    let r = selftest(&rec, &opts);
    assert!(r.oraculo_aprovado);
    assert_eq!(r.plantas.len(), 5);
    assert!(r.confiavel(), "{:?}", r.plantas);
}

#[test]
fn porte_que_so_acerta_os_casos_visiveis_cai_no_fuzz() {
    let Some(py) = python() else {
        return;
    };
    let rec = gravar(py);
    // Divisão euclidiana: igual ao Python com divisor positivo (todos os casos visíveis),
    // diferente com divisor negativo (só o fuzz tem).
    let euclidiana = |e: &Value, amb: &mut Ambiente| match referencia(e, amb) {
        Resultado::Ok { .. } => {
            let a = e.get("a").and_then(Value::as_i64).unwrap_or(0);
            let b = e.get("b").and_then(Value::as_i64).unwrap_or(0);
            Resultado::ok(json!({"quociente": a.div_euclid(b), "resto": a.rem_euclid(b)}))
        }
        erro => erro,
    };
    let g = gate(&rec, &euclidiana, &GateOpts::default());
    let falhou: Vec<_> = g
        .checks
        .iter()
        .filter(|c| !c.passou)
        .map(|c| c.nome.as_str())
        .collect();
    assert_eq!(falhou, ["casos_fuzz"], "{:#?}", g.checks);
}

#[test]
fn drift_ve_quando_o_original_muda() {
    let Some(py) = python() else {
        return;
    };
    let rec = gravar(py);
    let dir = tempfile::tempdir().unwrap();
    let novo = dir.path().join("divisao.py");
    let orig = std::fs::read_to_string(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/divisao/divisao.py"),
    )
    .unwrap();
    std::fs::write(&novo, orig.replace("\"resto\"", "\"sobra\"")).unwrap();
    let mudado = ComandoOriginal::novo(py, &["divisao.py"]).com_arquivo(novo);
    let d = zylos_assimilator::record::drift(&mudado, &rec).unwrap();
    assert!(!d.is_empty());
}

/// 75.17: teste gravado não prova o que exige o app rodando.
#[test]
fn livro_de_provas_segura_o_porte_ate_ter_a_prova_certa() {
    use zylos_assimilator::{Evidencia, Livro, NivelProva};

    let rec = zylos_assimilator::selftest::gravacao_de_referencia();
    let mut livro = Livro::default();
    livro.exigir("abre no app", NivelProva::AppRodando);
    let com = |livro: &Livro| GateOpts {
        livro: Some(livro.clone()),
        ..Default::default()
    };

    let g = gate(&rec, &referencia, &com(&livro));
    assert_eq!(g.resumo(), "recusado: forca_da_prova");
    let depois = g.livro.unwrap();
    assert_eq!(depois.pendentes(), ["abre no app"]);
    assert_eq!(depois.resumo(), "5 provados, 0 refutados, 1 incertos");

    livro
        .anotar(
            "abre no app",
            Evidencia {
                nivel: NivelProva::AppRodando,
                favoravel: true,
                fonte: "rodada no app".into(),
                porte: Some("a".repeat(64)),
            },
        )
        .unwrap();
    assert!(gate(&rec, &referencia, &com(&livro)).aprovado());
    livro.so_do_porte(&"b".repeat(64));
    assert!(!gate(&rec, &referencia, &com(&livro)).aprovado());
}

/// 75.17: comportamento de nível teste é provado (ou refutado) pelos casos ligados a ele.
#[test]
fn comportamento_de_teste_e_provado_pelos_casos_dele() {
    use zylos_assimilator::{Livro, NivelProva};

    let rec = zylos_assimilator::selftest::gravacao_de_referencia();
    let julgar = |casos: Vec<String>, porte: &dyn zylos_assimilator::porte::Porte| {
        let mut livro = Livro::default();
        livro.exigir("divide", NivelProva::Teste);
        livro.comportamentos.get_mut("divide").unwrap().casos = casos;
        gate(
            &rec,
            porte,
            &GateOpts {
                livro: Some(livro),
                ..Default::default()
            },
        )
    };
    let caso = rec.cases[0].id.clone();

    assert!(julgar(vec![caso.clone()], &referencia).aprovado());

    let sem_caso = julgar(vec![], &referencia);
    assert_eq!(sem_caso.resumo(), "recusado: forca_da_prova");
    let sumiu = julgar(vec![caso.clone(), "nao-existe".into()], &referencia);
    assert_eq!(sumiu.livro.unwrap().pendentes(), ["divide"]);

    let vazio = |_: &serde_json::Value, _: &mut zylos_assimilator::porte::Ambiente| {
        zylos_assimilator::Resultado::ok(serde_json::Value::Null)
    };
    let errado = julgar(vec![caso], &vazio);
    let livro = errado.livro.unwrap();
    assert_eq!(
        livro.comportamentos["divide"].status(),
        zylos_assimilator::forca::Status::Refutado
    );
}
