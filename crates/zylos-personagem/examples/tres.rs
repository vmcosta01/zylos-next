//! Três personagens de prova: `cargo run --release -p zylos-personagem --example tres -- <pasta>`.

use zylos_personagem::{
    Cabelo, Especie, Ficha, ParteDeBaixo, ParteDeCima, Personagem, confere, foto, glb,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let pasta = std::env::args().nth(1).ok_or("diga a pasta de saída")?;
    let fichas = [
        (
            "menino",
            Ficha {
                altura: 1.25,
                cabecas: 4.2,
                listras_cima: Some([0.95, 0.95, 0.9]),
                ..Ficha::default()
            },
        ),
        (
            "mulher",
            Ficha {
                altura: 1.68,
                cabecas: 7.0,
                largura: 0.35,
                pele: [0.48, 0.31, 0.22],
                cabelo: Cabelo::Longo,
                cor_cabelo: [0.12, 0.07, 0.05],
                cima: ParteDeCima::MangaLonga,
                cor_cima: [0.80, 0.28, 0.24],
                baixo: ParteDeBaixo::Saia,
                cor_baixo: [0.95, 0.80, 0.45],
                ..Ficha::default()
            },
        ),
        (
            "cachorro",
            Ficha {
                especie: Especie::Quadrupede,
                altura: 0.6,
                cabecas: 4.0,
                pele: [0.78, 0.52, 0.28],
                cabelo: Cabelo::Careca,
                cor_sapato: [0.1, 0.08, 0.08],
                ..Ficha::default()
            },
        ),
    ];
    for (nome, ficha) in fichas {
        let p = Personagem::criar(&ficha)?;
        let laudo = confere::conferir(&p);
        println!("{nome}: {}", serde_json::to_string_pretty(&laudo)?);
        foto::prancha(&p, 480).save(format!("{pasta}/{nome}.png"))?;
        std::fs::write(format!("{pasta}/{nome}.glb"), glb::escrever(&p)?)?;
    }
    Ok(())
}
