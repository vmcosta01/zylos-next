//! Com o modelo de verdade: `ZYLOS_FALA_PASTA` (a pasta do `zylos fala baixar`) e
//! `ZYLOS_FALA_WAV` (16 kHz mono, com fala de alguém dizendo um valor em reais).

use std::path::PathBuf;
use std::sync::{mpsc, Arc};

use zylos_fala::valores::tem_valor;
use zylos_fala::{ler_wav16, AoVivo, Aviso, Motor};

#[test]
#[ignore = "precisa do modelo baixado e de um áudio"]
fn arquivo_e_ao_vivo_marcam_o_valor() {
    let caminho = |n: &str| PathBuf::from(std::env::var(n).expect(n));
    let (pasta, wav) = (caminho("ZYLOS_FALA_PASTA"), caminho("ZYLOS_FALA_WAV"));
    let motor = Arc::new(Motor::carregar(&pasta).unwrap());
    let trechos = motor
        .transcrever(ler_wav16(&wav).unwrap(), &|| false)
        .unwrap();
    println!("{trechos:#?}");
    assert!(trechos.iter().any(|t| tem_valor(&t.texto) && t.duvidoso));

    let (tx, rx) = mpsc::channel();
    let ouvido = AoVivo::abrir(motor, move |a| tx.send(a).is_ok()).unwrap();
    for bloco in ler_wav16(&wav).unwrap() {
        let pcm = bloco.unwrap().into_iter().map(|a| (a * 32_768.0) as i16);
        assert!(ouvido.empurrar(pcm.collect()));
    }
    drop(ouvido);
    let avisos: Vec<Aviso> = rx.iter().collect();
    println!("{avisos:#?}");
    assert_eq!(avisos.last(), Some(&Aviso::Fim));
    assert!(avisos
        .iter()
        .any(|a| matches!(a, Aviso::Final { texto, duvidoso: true } if tem_valor(texto))));
}
