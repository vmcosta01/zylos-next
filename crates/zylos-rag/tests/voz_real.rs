//! A voz de verdade: baixa os arquivos (uns 100 MB) e fala. Fica fora do CI:
//!
//! `cargo test -p zylos-rag --test voz_real -- --ignored --nocapture`
//!
//! Precisa do `espeak-ng` (`ZYLOS_ESPEAK` aponta outro). Com `ZYLOS_VOZ_SAIDA=<pasta>`, grava os
//! áudios para ouvir.
#![cfg(feature = "local")]

use std::time::Instant;
use zylos_rag::voz::{self, Voz};

const TEXTOS: [(&str, &str); 4] = [
    ("dia", "Bom dia! Hoje você tem duas audiências e um prazo que vence na sexta-feira. Quer que eu comece pelo mais urgente?"),
    ("numeros", "O prazo de quinze dias úteis termina em 23 de janeiro de 2027, às 18h30. O valor da causa é de R$ 48.750,00, com multa de 2% ao mês."),
    ("juridico", "O agravo de instrumento foi interposto contra a decisão que indeferiu a tutela de urgência. O relator, desembargador João Guimarães, concedeu efeito suspensivo e intimou o agravado para apresentar contrarrazões, nos termos do artigo 1.019 do Código de Processo Civil."),
    ("nomes", "A doutora Conceição Magalhães, de Cachoeiro de Itapemirim, ligou para o senhor Thiago Vasconcelos sobre a usucapião do imóvel em Guarapari."),
];

#[tokio::test]
#[ignore = "baixa a voz e precisa do espeak-ng"]
async fn fala_de_verdade() {
    let ambiente = |n: &str| std::env::var(n).ok();
    let pasta = voz::pasta(&ambiente);
    voz::baixar(&pasta).await.unwrap();
    assert!(voz::presente(&pasta));
    let t = Instant::now();
    let v = Voz::carregar(&pasta, voz::programa_espeak(&ambiente)).unwrap();
    println!("carregar: {:.1?}", t.elapsed());
    for (nome, texto) in TEXTOS {
        let t = Instant::now();
        let audio = v.falar(texto).unwrap();
        let segundos = (audio.len() - 44) as f32 / (2 * voz::TAXA) as f32;
        println!("{nome}: {segundos:.1} s de som em {:.1?}", t.elapsed());
        // Fala humana fica entre 8 e 25 letras por segundo.
        let ritmo = texto.chars().count() as f32 / segundos;
        assert!(
            (6.0..25.0).contains(&ritmo),
            "{nome}: {ritmo} letras por segundo"
        );
        if let Some(d) = std::env::var_os("ZYLOS_VOZ_SAIDA") {
            std::fs::write(std::path::Path::new(&d).join(format!("{nome}.wav")), audio).unwrap();
        }
    }
    assert!(v.falar("...").is_err());
}
