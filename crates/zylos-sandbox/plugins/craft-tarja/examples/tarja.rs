//! `tarja entrada.pdf saida.pdf pagina,x0,y0,x1,y1 ...`
use zylos_plugin_craft_tarja::{apagar, Marca};

fn main() {
    let a: Vec<String> = std::env::args().skip(1).collect();
    let marcas: Vec<Marca> = a[2..]
        .iter()
        .map(|m| {
            let n: Vec<f64> = m.split(',').map(|n| n.parse().unwrap()).collect();
            Marca {
                pagina: n[0] as usize,
                x0: n[1],
                y0: n[2],
                x1: n[3],
                y1: n[4],
            }
        })
        .collect();
    match apagar(std::fs::read(&a[0]).unwrap(), &marcas) {
        Ok(s) => {
            println!(
                "{} letras, {} imagens, {} comentários",
                s.letras, s.imagens, s.comentarios
            );
            std::fs::write(&a[1], s.pdf).unwrap();
        }
        Err((tipo, m)) => println!("{tipo}: {m}"),
    }
}
