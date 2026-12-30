//! Declara os comandos do app para o Tauri gerar uma permissão por comando (`allow-<nome>`).
//! Com o manifesto, um comando só responde à janela cuja capability o lista (19.D2): a
//! pergunta rápida não alcança cofre, pastas nem configuração.

const COMANDOS: &[&str] = &[
    "estado_gateway",
    "status",
    "reiniciar_gateway",
    "abrir_pasta_logs",
    "abrir_pasta_dados",
    "config_desktop",
    "salvar_config_desktop",
    "sair",
    "pedido_pendente",
    "mostrar_janela",
    "abrir_no_principal",
    "esconder_rapida",
    "inicio_com_sistema",
    "definir_inicio_com_sistema",
    "chaves_no_cofre",
    "guardar_chave",
    "apagar_chave",
    "importar_chaves_hermes",
    "detectar_configuracao",
    "importar_bots_antigos",
    "escolher_pasta",
    "pastas_ligadas",
    "ligar_pasta",
    "desligar_pasta",
    "definir_busca",
    "ler_logs",
    "gerar_diagnostico",
    "estado_atualizacao",
    "procurar_atualizacao",
    "aplicar_atualizacao",
    "cancelar_espera_atualizacao",
    "escolher_pasta_dados",
    "mover_dados",
    "definir_controle_computador",
    "definir_celular",
    "definir_celular_fora",
    "aprovar_pr",
    "assinar_aprovacao",
    "chave_aprovacao_publica",
    "apps_artefato",
    "instalar_app_artefato",
    "desinstalar_app_artefato",
    "abrir_app_artefato",
    "meu_app_artefato",
    "pedido_app_artefato",
    "responder_permissao_app",
    "gravacao_estado",
    "gravacao_microfones",
    "gravacoes",
    "gravacao_comecar",
    "gravacao_ordem",
    "gravacao_montar",
    "gravacao_abrir",
    "gravacao_foto",
    "gravacao_quadro",
    "gravacao_cobrir",
    "gravacao_conferir",
    "gravacao_aceitar_fotos",
    "gravacao_cortar",
    "gravacao_texto",
    "gravacao_salvar_guia",
    "gravacao_documento",
    "gravacao_apagar",
];

fn main() {
    // No Windows o manifesto (Common Controls v6) vai em todo executável, inclusive nos de
    // teste: sem ele, um teste que usa o Tauri morre com STATUS_ENTRYPOINT_NOT_FOUND. Por isso
    // o tauri-build não embute o dele e o linker embute o nosso (mesmo conteúdo).
    let alvo_msvc = std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows")
        && std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc");
    let mut windows = tauri_build::WindowsAttributes::new();
    if alvo_msvc {
        windows = tauri_build::WindowsAttributes::new_without_app_manifest();
        let manifesto = std::path::Path::new("windows-app-manifest.xml");
        println!("cargo:rerun-if-changed={}", manifesto.display());
        println!("cargo:rustc-link-arg=/MANIFEST:EMBED");
        println!(
            "cargo:rustc-link-arg=/MANIFESTINPUT:{}",
            manifesto
                .canonicalize()
                .expect("windows-app-manifest.xml")
                .display()
        );
        println!("cargo:rustc-link-arg=/WX");
    }
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .windows_attributes(windows)
            .app_manifest(tauri_build::AppManifest::new().commands(COMANDOS)),
    )
    .expect("falha ao preparar o build do Tauri");
}
