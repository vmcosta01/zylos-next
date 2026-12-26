//! Nenhum comando para a página: quem fala com o Android é só o Rust do app.

fn main() {
    if let Err(e) = tauri_plugin::Builder::new(&[])
        .android_path("android")
        .try_build()
    {
        eprintln!("tauri-plugin: {e:#}");
        std::process::exit(1);
    }
}
