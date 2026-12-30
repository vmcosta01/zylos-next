//! Dá aos exemplos a pilha que a CLI já se dá. O Windows reserva só 1 MB para a linha principal,
//! e em modo de desenvolvimento uma execução do agente com modelo real passa disso: o programa
//! fechava com "stack overflow" antes de qualquer resultado (defeito 303).

const PILHA: usize = 16 * 1024 * 1024;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    let alvo = |v: &str| std::env::var(v).unwrap_or_default();
    if alvo("CARGO_CFG_TARGET_OS") != "windows" {
        return;
    }
    let opcao = match alvo("CARGO_CFG_TARGET_ENV").as_str() {
        "msvc" => "/STACK:",
        _ => "-Wl,--stack,",
    };
    println!("cargo:rustc-link-arg-examples={opcao}{PILHA}");
}
