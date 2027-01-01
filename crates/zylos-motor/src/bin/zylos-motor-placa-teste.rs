//! Primeira prova da placa NVIDIA (tarefa 9): sobe um tensor real de cada
//! tipo do modelo para a placa e compara o produto feito lá com o da CPU.
//!
//! ```text
//! zylos-motor-placa-teste --modelo <arquivo.gguf> [--repeticoes 20] [--max-linhas 4096]
//! zylos-motor-placa-teste --ida-e-volta   (só o custo de cada ida e volta à placa)
//! ```
//!
//! Para cada tipo (Q8_0, Q4_K, Q5_K, Q6_K, IQ4_XS, BF16, F32) pega o primeiro
//! tensor do arquivo com até `--max-linhas` linhas (o `output.weight`, que é
//! lido a cada palavra, entra inteiro) e mostra: diferença máxima relativa
//! contra a CPU exata, o tempo da CPU exata, da CPU rápida e da placa
//! (com as cópias de ida e volta), e a memória livre da placa.
//! Roda só pelo gpu-trava no PC.

use std::fs::File;
use std::io::BufReader;
use std::process::ExitCode;
use std::time::Instant;

use zylos_motor::acelerador::{Placa, TIPOS_DA_PLACA};
use zylos_motor::blocos::{MatrizBlocos, TipoBloco};
use zylos_motor::carregador::Leitor;
use zylos_motor::conta_rapida;
use zylos_motor::placa_cuda::PlacaCuda;

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}

fn rodar() -> Result<(), String> {
    let mut modelo = None;
    let mut repeticoes = 20usize;
    let mut max_linhas = 4096usize;
    let mut ida_e_volta = false;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        let mut valor = || args.next().ok_or(format!("{a} sem valor"));
        match a.as_str() {
            "--modelo" => modelo = Some(valor()?),
            "--repeticoes" => repeticoes = valor()?.parse().map_err(|_| "--repeticoes")?,
            "--max-linhas" => max_linhas = valor()?.parse().map_err(|_| "--max-linhas")?,
            "--ida-e-volta" => ida_e_volta = true,
            _ => return Err(format!("opção desconhecida: {a}")),
        }
    }
    if ida_e_volta {
        // Só o custo de cada ida e volta, sem modelo: 8 KB é a entrada de uma
        // mistura das conexões hiper; 1 MB, a saída da cabeça.
        let placa = PlacaCuda::abrir(0).map_err(|e| e.to_string())?;
        println!("placa: {}", placa.nome());
        for floats in [2048usize, 8192, 262_144] {
            let (comum, fixada) = placa
                .medir_ida_e_volta(floats, repeticoes.max(200))
                .map_err(|e| e.to_string())?;
            println!(
                "ida e volta com {} KB: {comum:.3} ms (memória comum), {fixada:.3} ms (fixada)",
                floats * 4 / 1024
            );
        }
        return Ok(());
    }
    let modelo = modelo.ok_or("falta --modelo")?;
    let mut leitor = Leitor::novo(BufReader::new(
        File::open(&modelo).map_err(|e| format!("abrir o modelo: {e}"))?,
    ))
    .map_err(|e| format!("ler o GGUF: {e:?}"))?;

    let placa = PlacaCuda::abrir(0).map_err(|e| e.to_string())?;
    let (livre, total) = placa.memoria().map_err(|e| e.to_string())?;
    println!("placa: {}", placa.nome());
    println!(
        "memória da placa: {} MB livres de {} MB",
        livre >> 20,
        total >> 20
    );
    // Primeiro lançamento com uma matriz mínima: o driver reserva memória
    // para o módulo e para a pilha das contas na primeira vez. Medir depois
    // dele separa essa reserva do que o programa usa e solta.
    {
        let minima = MatrizBlocos::nova(TipoBloco::F32, 1, 32, vec![0; 128])
            .map_err(|e| format!("{e:?}"))?;
        let na_placa = placa.subir(&minima).map_err(|e| e.to_string())?;
        na_placa.matvec(&[0.0; 32]).map_err(|e| e.to_string())?;
    }
    let (livre_aquecida, _) = placa.memoria().map_err(|e| e.to_string())?;
    println!(
        "memória livre depois do 1º lançamento: {} MB (reserva do driver: {} MB)",
        livre_aquecida >> 20,
        (livre.saturating_sub(livre_aquecida)) >> 20
    );

    // O output.weight sempre entra, e o primeiro tensor de cada outro tipo.
    let mut escolhidos: Vec<String> = vec!["output.weight".into()];
    // O output.weight já cobre o tipo dele: no total ficam 7 matrizes, uma por tipo.
    let tipo_saida = leitor
        .gguf()
        .tensores
        .iter()
        .find(|t| t.nome == "output.weight")
        .and_then(|t| TipoBloco::de_ggml(t.tipo));
    for tipo in TIPOS_DA_PLACA {
        if Some(tipo) == tipo_saida {
            continue;
        }
        let achado = leitor.gguf().tensores.iter().find(|t| {
            t.dims.len() >= 2
                && TipoBloco::de_ggml(t.tipo) == Some(tipo)
                && !escolhidos.contains(&t.nome)
        });
        if let Some(t) = achado {
            escolhidos.push(t.nome.clone());
        }
    }

    println!("tensor | tipo | linhas x colunas | dif. rel. máx | CPU exata ms | CPU rápida ms | placa ms");
    for nome in escolhidos {
        let inteira = leitor.matriz(&nome).map_err(|e| format!("{nome}: {e:?}"))?;
        // Todas, inclusive output.weight, param em --max-linhas: o teste
        // autorizado sobe menos de 100 MB para a placa.
        let linhas = inteira.linhas().min(max_linhas);
        let m = inteira
            .linhas_de(0, linhas)
            .map_err(|e| format!("{nome}: {e:?}"))?;
        drop(inteira);
        let x: Vec<f32> = (0..m.colunas())
            .map(|i| ((i * 37 % 101) as f32 - 50.0) / 50.0)
            .collect();

        let medir = |f: &dyn Fn() -> Result<Vec<f32>, String>| -> Result<(Vec<f32>, f64), String> {
            let y = f()?;
            let t = Instant::now();
            for _ in 0..repeticoes {
                std::hint::black_box(f()?);
            }
            Ok((y, t.elapsed().as_secs_f64() * 1e3 / repeticoes as f64))
        };
        conta_rapida::ligar(false);
        let (exata, t_exata) = medir(&|| m.matvec(&x).map_err(|e| format!("{e:?}")))?;
        conta_rapida::ligar(true);
        let (_, t_rapida) = medir(&|| m.matvec(&x).map_err(|e| format!("{e:?}")))?;
        conta_rapida::ligar(false);
        let na_placa = placa.subir(&m).map_err(|e| format!("{nome}: {e}"))?;
        let (gpu, t_placa) = medir(&|| na_placa.matvec(&x).map_err(|e| e.to_string()))?;

        let escala = exata.iter().fold(0.0f32, |a, v| a.max(v.abs())).max(1e-12);
        let dif = exata
            .iter()
            .zip(&gpu)
            .fold(0.0f32, |a, (c, g)| a.max((c - g).abs()))
            / escala;
        let maior = |v: &[f32]| {
            v.iter()
                .enumerate()
                .fold((0, f32::MIN), |m, (i, &x)| if x > m.1 { (i, x) } else { m })
                .0
        };
        let mesmo_maior = maior(&exata) == maior(&gpu);
        println!(
            "{nome} | {:?} | {} x {} | {dif:.2e}{} | {t_exata:.2} | {t_rapida:.2} | {t_placa:.2}",
            m.tipo(),
            m.linhas(),
            m.colunas(),
            if mesmo_maior {
                ""
            } else {
                " (MAIOR DIFERENTE)"
            },
        );
        drop(na_placa);
    }
    let (livre, _) = placa.memoria().map_err(|e| e.to_string())?;
    println!(
        "memória livre da placa no fim: {} MB ({} MB a menos que depois do 1º lançamento)",
        livre >> 20,
        (livre_aquecida.saturating_sub(livre)) >> 20
    );
    Ok(())
}
