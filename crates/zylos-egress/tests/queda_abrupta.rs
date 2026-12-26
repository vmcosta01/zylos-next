use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

const VAR: &str = "ZYLOS_QUEDA_ARQUIVO";
const FILHO: &str = "filho_grava_sem_parar";

fn linha(n: usize) -> String {
    let recheio = "x".repeat(8 * 1024);
    format!("{{\"n\":{n},\"recheio\":\"{recheio}\"}}")
}

#[test]
#[ignore = "roda só como filho do teste de queda"]
fn filho_grava_sem_parar() {
    let Ok(caminho) = std::env::var(VAR) else {
        return;
    };
    let caminho = PathBuf::from(caminho);
    let mut n = 0usize;
    loop {
        n += 1;
        if zylos_egress::jsonl::anexar_linhas(&caminho, &[linha(n)]).is_ok() {
            println!("{n}");
            let _ = std::io::stdout().flush();
        }
    }
}

fn ler_confirmacoes(ler: &mut impl BufRead, confirmadas: &mut Vec<usize>) {
    let mut linha = String::new();
    loop {
        linha.clear();
        match ler.read_line(&mut linha) {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                if let Ok(n) = linha.trim().parse::<usize>() {
                    confirmadas.push(n);
                }
            }
        }
    }
}

fn esperar_confirmacoes(ler: &mut impl BufRead, confirmadas: &mut Vec<usize>, alvo: usize) {
    let mut linha = String::new();
    loop {
        linha.clear();
        match ler.read_line(&mut linha) {
            Ok(0) | Err(_) => return,
            Ok(_) => {
                if let Ok(n) = linha.trim().parse::<usize>() {
                    confirmadas.push(n);
                    if confirmadas.len() >= alvo {
                        return;
                    }
                }
            }
        }
    }
}

#[test]
fn queda_abrupta_preserva_confirmadas() {
    for rodada in 1..=5 {
        let pasta =
            std::env::temp_dir().join(format!("zylos-queda-{rodada}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&pasta);
        std::fs::create_dir_all(&pasta).unwrap();
        let caminho = pasta.join("historico.jsonl");
        let mut filho: Child = Command::new(std::env::current_exe().unwrap())
            .arg("--exact")
            .arg(FILHO)
            .arg("--ignored")
            .arg("--nocapture")
            .env(VAR, &caminho)
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut ler = BufReader::new(filho.stdout.take().unwrap());
        let mut confirmadas: Vec<usize> = Vec::new();
        esperar_confirmacoes(&mut ler, &mut confirmadas, 20);
        assert!(
            confirmadas.len() >= 20,
            "rodada {rodada}: só {confirmadas:?} confirmadas"
        );
        filho.kill().unwrap();
        let _ = filho.wait();
        ler_confirmacoes(&mut ler, &mut confirmadas);
        let final_linha = linha(usize::MAX);
        zylos_egress::jsonl::anexar_linhas(&caminho, std::slice::from_ref(&final_linha)).unwrap();
        let texto = std::fs::read_to_string(&caminho).unwrap();
        let linhas: Vec<&str> = texto.lines().collect();
        for l in &linhas {
            serde_json::from_str::<serde_json::Value>(l)
                .unwrap_or_else(|e| panic!("rodada {rodada}: linha ilegível {l:?}: {e}"));
        }
        assert_eq!(
            linhas.last(),
            Some(&final_linha.as_str()),
            "rodada {rodada}: a linha final não ficou no fim"
        );
        for n in &confirmadas {
            let esperado = linha(*n);
            assert_eq!(
                linhas.iter().filter(|l| **l == esperado).count(),
                1,
                "rodada {rodada}: a confirmação {n} não aparece uma vez só"
            );
        }
        let _ = std::fs::remove_dir_all(&pasta);
    }
}
