//! F13.6 — `docs/estado.toml` é a fonte única do "o que funciona / o que é experimental".
//! Este teste falha se o README ou o `docs/estado.md` estiverem diferentes do TOML.
//! `ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-exemplos --test estado` regrava os dois.

use std::path::PathBuf;

const INICIO: &str = "<!-- estado:inicio (gerado de docs/estado.toml) -->";
const FIM: &str = "<!-- estado:fim -->";

fn raiz() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn rotulo(estado: &str) -> &'static str {
    match estado {
        "estavel" => "🟢 estável",
        "beta" => "🟡 beta",
        "experimental" => "🟠 experimental",
        "adiado" => "⚪ adiado",
        outro => panic!("estado desconhecido em docs/estado.toml: {outro}"),
    }
}

fn tabela() -> String {
    let texto = std::fs::read_to_string(raiz().join("docs/estado.toml")).unwrap();
    let v: toml::Value = toml::from_str(&texto).expect("docs/estado.toml válido");
    let areas = v["area"].as_array().expect("[[area]]");
    let mut s = String::from("| Área | Estado | Observação | Próximo passo |\n|---|---|---|---|\n");
    for a in areas {
        let campo = |k: &str| a.get(k).and_then(|x| x.as_str()).unwrap_or("");
        let fase = campo("fase");
        assert!(!campo("nome").is_empty() && !campo("nota").is_empty());
        if campo("estado") != "estavel" {
            assert!(
                !fase.is_empty(),
                "área {} não estável precisa de `fase`",
                campo("nome")
            );
        }
        let passo = if fase.is_empty() {
            "—".to_string()
        } else {
            format!("{fase} do [plano](docs/PLANO-100.md)")
        };
        s.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            campo("nome"),
            rotulo(campo("estado")),
            campo("nota"),
            passo
        ));
    }
    s
}

#[test]
fn readme_e_estado_md_batem_com_o_toml() {
    let t = tabela();
    let bloco = format!("{INICIO}\n{t}{FIM}");
    let readme_p = raiz().join("README.md");
    let readme = std::fs::read_to_string(&readme_p).unwrap();
    let i = readme.find(INICIO).expect("README sem o bloco de estado");
    let f = readme.find(FIM).expect("README sem o fim do bloco") + FIM.len();
    let novo_readme = format!("{}{}{}", &readme[..i], bloco, &readme[f..]);
    let estado_p = raiz().join("docs/estado.md");
    let estado_md = format!(
        "# Estado do zylos\n\nGerado de [`estado.toml`](estado.toml) por `cargo test -p zylos-exemplos --test estado`. Não edite à mão.\n\n{}",
        t.replace("(docs/PLANO-100.md)", "(PLANO-100.md)")
    );
    if std::env::var("ZYLOS_ATUALIZAR_DOCS").as_deref() == Ok("1") {
        std::fs::write(&readme_p, &novo_readme).unwrap();
        std::fs::write(&estado_p, &estado_md).unwrap();
        return;
    }
    assert_eq!(
        readme, novo_readme,
        "README desatualizado: rode ZYLOS_ATUALIZAR_DOCS=1 cargo test -p zylos-exemplos --test estado"
    );
    assert_eq!(
        std::fs::read_to_string(&estado_p).unwrap_or_default(),
        estado_md,
        "docs/estado.md desatualizado"
    );
}
