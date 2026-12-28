//! 33.12: todo plugin promovido ao núcleo passa no portão contra a gravação guardada, tanto o
//! `.wasm` do repositório quanto o que sai do código-fonte compilado agora.
#![cfg(feature = "wasm")]

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use zylos_assimilator::porte_wasm::PorteWasm;
use zylos_assimilator::rules::Regras;
use zylos_assimilator::selftest::selftest;
use zylos_assimilator::{gate, GateOpts, Recording};

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn conferir(slug: &str, pasta: &Path) {
    let rec = Recording::carregar(pasta).unwrap();
    assert!(rec.integra(), "a gravação de {slug} foi mexida");
    let opts = GateOpts {
        exigir_caso_de_erro: true,
        conhecidas: Regras::carregar(pasta, &rec.skill)
            .map(|r| r.conhecidas().to_vec())
            .unwrap_or_default(),
        ..Default::default()
    };
    assert!(selftest(&rec, &opts).confiavel(), "self-test de {slug}");
    let passa = |wasm: &Path| {
        let porte = PorteWasm::de_arquivo(wasm).unwrap();
        let g = gate(&rec, &porte, &opts);
        assert!(g.aprovado(), "{slug}: {}\n{:#?}", g.resumo(), g.mismatches);
        porte.sha256
    };
    let guardados = raiz().join("crates/zylos-sandbox/tests/plugins");
    let sha = passa(&guardados.join(format!("{slug}.wasm")));
    let manifesto: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(guardados.join(format!("{slug}.json"))).unwrap(),
    )
    .unwrap();
    assert_eq!(manifesto["plugin_sha256"], sha.as_str(), "SHA de {slug}");

    let saida = tempfile::tempdir().unwrap();
    let compilou = Command::new(env!("CARGO"))
        .args(["run", "-q", "-p", "xtask", "--", "plugins", "--so", slug])
        .arg("--saida")
        .arg(saida.path())
        .current_dir(raiz())
        .status()
        .unwrap();
    assert!(compilou.success(), "o código-fonte de {slug} não compilou");
    passa(&saida.path().join(format!("{slug}.wasm")));
}

#[test]
fn promovidos_passam_no_portao() {
    let pasta = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/promovidos");
    // Sem nenhum promovido a pasta não existe.
    let com_gravacao: BTreeSet<String> = std::fs::read_dir(&pasta)
        .into_iter()
        .flatten()
        .map(|p| p.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    let registro =
        std::fs::read_to_string(raiz().join("crates/zylos-ferramentas/src/plugins_promovidos.rs"))
            .unwrap();
    let (lista, _) = registro.split_once("// zylos:promovidos").unwrap();
    let embutidos: BTreeSet<String> = lista
        .lines()
        .filter_map(|l| {
            l.trim()
                .strip_prefix("wasm: include_bytes!(\"")?
                .split_once(".wasm")
        })
        .filter_map(|(caminho, _)| caminho.rsplit('/').next().map(str::to_string))
        .collect();
    assert_eq!(
        embutidos, com_gravacao,
        "plugin embutido sem gravação, ou o contrário"
    );
    for slug in &com_gravacao {
        conferir(slug, &pasta.join(slug));
    }
}
