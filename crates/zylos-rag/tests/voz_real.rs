//! As vozes de verdade: baixa os arquivos e fala. Fica fora do CI:
//!
//! `cargo test -p zylos-rag --features vozes --test voz_real -- --ignored --nocapture`
//!
//! Sem mais nada, só a Faber (uns 100 MB); `ZYLOS_VOZ_SO=grace,pokka` escolhe outras.
//! Precisa do `espeak-ng` (`ZYLOS_ESPEAK` aponta outro). Com `ZYLOS_VOZ_SAIDA=<pasta>`, grava os
//! áudios para ouvir.
#![cfg(feature = "vozes")]

use std::time::Instant;
use zylos_contrato::voz::{timbre, PADRAO};
use zylos_rag::voz::locutor::{self, Locutor};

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
    let so = ambiente("ZYLOS_VOZ_SO").unwrap_or_else(|| PADRAO.id.into());
    for id in so.split(',') {
        let t = timbre(id).unwrap();
        locutor::baixar(t.programa, &ambiente).await.unwrap();
        assert!(locutor::presente(t.programa, &ambiente));
        let inicio = Instant::now();
        let mut l = Locutor::carregar(t.programa, &ambiente).unwrap();
        println!("{id}: carregar em {:.1?}", inicio.elapsed());
        for (nome, texto) in TEXTOS {
            let inicio = Instant::now();
            let audio = l.falar(t, texto).unwrap();
            let taxa = u32::from_le_bytes(audio[24..28].try_into().unwrap());
            let segundos = (audio.len() - 44) as f32 / (2 * taxa) as f32;
            println!(
                "{id}, {nome}: {segundos:.1} s de som em {:.1?}",
                inicio.elapsed()
            );
            // Fala humana fica entre 8 e 25 letras por segundo.
            let ritmo = texto.chars().count() as f32 / segundos;
            assert!(
                (6.0..25.0).contains(&ritmo),
                "{id}, {nome}: {ritmo} letras por segundo"
            );
            if let Some(d) = std::env::var_os("ZYLOS_VOZ_SAIDA") {
                let arquivo = std::path::Path::new(&d).join(format!("{id}-{nome}.wav"));
                std::fs::write(arquivo, audio).unwrap();
            }
        }
        assert!(l.falar(t, "...").is_err());
    }
}
