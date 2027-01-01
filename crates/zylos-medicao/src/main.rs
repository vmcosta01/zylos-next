mod comandos;

use std::env;
use std::fs;
use std::path::Path;
use std::process;

fn uso() {
    eprintln!("uso: zylos-medicao sessao --entrada ARQ.jsonl [--precos precos.json] [--limiar 0.8] [--saida DIR]");
    eprintln!("     zylos-medicao portao ...");
    eprint!("{}", comandos::USO);
}

fn falha(mensagem: &str) -> ! {
    eprintln!("{}", mensagem);
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        uso();
        process::exit(2);
    }

    match args[1].as_str() {
        "portao" => {
            let codigo = zylos_medicao::portao::principal(&args[2..]);
            process::exit(codigo);
        }
        "sessao" => executar_sessao(&args[2..]),
        "comparar" | "crescimento" | "memoria" | "regressao" => {
            process::exit(comandos::principal(&args[1], &args[2..]))
        }
        _ => {
            uso();
            process::exit(2);
        }
    }
}

fn executar_sessao(args: &[String]) {
    let mut entrada = None;
    let mut precos_caminho = None;
    let mut limiar = 0.8_f64;
    let mut saida = String::from("target/medicao");

    let mut iterador = args.iter();
    while let Some(arg) = iterador.next() {
        match arg.as_str() {
            "--entrada" => entrada = iterador.next().map(String::as_str),
            "--precos" => precos_caminho = iterador.next().map(String::as_str),
            "--limiar" => {
                let valor = iterador
                    .next()
                    .unwrap_or_else(|| falha("falta valor em --limiar"));
                limiar = valor.parse().unwrap_or_else(|_| falha("--limiar invalido"));
            }
            "--saida" => {
                saida = iterador
                    .next()
                    .unwrap_or_else(|| falha("falta valor em --saida"))
                    .clone()
            }
            _ => falha(&format!("argumento desconhecido: {}", arg)),
        }
    }

    let caminho_entrada = entrada.unwrap_or_else(|| falha("--entrada obrigatorio"));
    let linhas = fs::read_to_string(caminho_entrada)
        .unwrap_or_else(|e| falha(&format!("erro ao ler entrada: {}", e)));

    let tabela = match precos_caminho {
        Some(caminho) => {
            let texto = fs::read_to_string(caminho)
                .unwrap_or_else(|e| falha(&format!("erro ao ler precos: {}", e)));
            zylos_medicao::sessao::TabelaPrecos::de_json(&texto)
                .unwrap_or_else(|e| falha(&format!("erro no parse de precos: {}", e)))
        }
        None => zylos_medicao::sessao::TabelaPrecos::default(),
    };

    let relatorio = zylos_medicao::sessao::relatorio(&linhas, &tabela, limiar)
        .unwrap_or_else(|e| falha(&format!("erro na medicao: {}", e)));

    fs::create_dir_all(&saida)
        .unwrap_or_else(|e| falha(&format!("erro ao criar diretorio: {}", e)));

    let json = serde_json::to_string_pretty(&relatorio)
        .unwrap_or_else(|e| falha(&format!("erro ao serializar: {}", e)));
    fs::write(Path::new(&saida).join("sessao.json"), json)
        .unwrap_or_else(|e| falha(&format!("erro ao gravar json: {}", e)));

    let markdown = relatorio.markdown();
    fs::write(Path::new(&saida).join("sessao.md"), &markdown)
        .unwrap_or_else(|e| falha(&format!("erro ao gravar md: {}", e)));

    print!("{}", markdown);

    if relatorio.aprovado {
        process::exit(0);
    } else {
        process::exit(1);
    }
}
