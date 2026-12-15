//! Pilha de 8 MiB para o `main` no Windows (MSVC), igual à do Linux.
//!
//! O padrão do Windows é 1 MiB. No build de depuração o `main` do CLI (clap com todos os
//! subcomandos + o futuro do tokio) já ficava perto disso, e o subcomando
//! `evolucao experimento` (F43.14) passou do limite: o binário estourava a pilha até no
//! `--version`. Em release o quadro é menor e não estourava.

fn main() {
    let alvo = std::env::var("TARGET").unwrap_or_default();
    if alvo.contains("windows") && alvo.contains("msvc") {
        println!("cargo:rustc-link-arg-bins=/STACK:8388608");
    }
}
