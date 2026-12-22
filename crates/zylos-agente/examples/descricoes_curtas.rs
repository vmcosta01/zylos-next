//! Mostra o que vai para o modelo de cada ferramenta nativa (F25.2) e quantos caracteres a
//! economia tira: `cargo run -p zylos-agente --example descricoes_curtas`.
fn main() {
    let defs = zylos_ferramentas::Registro::com_nativas().definicoes();
    let (mut antes, mut depois) = (0usize, 0usize);
    for d in &defs {
        let c = zylos_agente::economia::compactar(d);
        antes += d.descricao.len() + d.esquema.to_string().len();
        depois += c.descricao.len() + c.esquema.to_string().len();
        println!("{:<28} {}", d.nome, c.descricao);
    }
    println!(
        "\n{} ferramentas: {antes} -> {depois} caracteres",
        defs.len()
    );
}
