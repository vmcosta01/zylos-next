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
];

fn main() {
    tauri_build::try_build(
        tauri_build::Attributes::new()
            .app_manifest(tauri_build::AppManifest::new().commands(COMANDOS)),
    )
    .expect("falha ao preparar o build do Tauri");
}
