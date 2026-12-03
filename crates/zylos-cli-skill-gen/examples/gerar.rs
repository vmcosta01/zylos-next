//! `cargo run -p zylos-cli-skill-gen --example gerar -- git` imprime a skill gerada e a
//! verificação.

fn main() {
    let bin = std::env::args().nth(1).unwrap_or_else(|| "git".into());
    let arv = match zylos_cli_skill_gen::parse_help(&bin) {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let s = zylos_cli_skill_gen::emit_skill(&arv);
    println!("{}", s.skill_md);
    for r in zylos_cli_skill_gen::verify_skill(&s) {
        eprintln!(
            "{} {}: {}",
            if r.passou { "ok " } else { "ERRO" },
            r.caso,
            r.detalhe
        );
    }
}
