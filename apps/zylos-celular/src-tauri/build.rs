//! Declara os comandos do app para o Tauri gerar uma permissão por comando (`allow-<nome>`):
//! só responde o comando que `capabilities/principal.json` lista.

const COMANDOS: &[&str] = &[
    "vinculo_estado",
    "convite_ler",
    "convite_sondar",
    "parear",
    "pin_criar",
    "pin_conferir",
    "biometria",
    "desparear",
    "controle_estado",
    "controle_ligar",
    "controle_parar",
    "tela_abrir",
    "arquivo_baixar",
    "proibidos_mudar",
    "abrir_ajustes",
    "rascunho_pegar",
    "pedido_pendente",
];

/// O cockpit compilado (`trunk build`). Sem ele a pasta fica vazia, para `cargo check` e os
/// testes passarem; o `cargo tauri build` sempre a refaz.
const COCKPIT: &str = "../../zylos-cockpit/dist";

fn main() {
    if let Err(e) = std::fs::create_dir_all(COCKPIT) {
        eprintln!("{COCKPIT}: {e}");
        std::process::exit(1);
    }
    let app = tauri_build::AppManifest::new().commands(COMANDOS);
    if let Err(e) = tauri_build::try_build(tauri_build::Attributes::new().app_manifest(app)) {
        eprintln!("tauri-build: {e:#}");
        std::process::exit(1);
    }
}
