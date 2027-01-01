//! Mede o motor com o modelo real, sem servidor: tempo de ler um texto e de escrever,
//! uso do cache de especialistas e memória do processo.
//!
//! ```text
//! cargo run --release -p zylos-motor --example medir_real -- \
//!     --modelo <arquivo.gguf> --tabela-ple <arquivo.gguf> --texto <arquivo.txt> \
//!     [--ler 256] [--escrever 32] [--cache-mb 2048] [--folga-mb <n>] [--nucleos <n>] [--perfil <arquivo>] [--traco <arquivo>] [--k1 4 --k2 16] [--nota ler|escrever]
//! ```
//!
//! `--folga-mb` liga o cache automático, que deixa essa memória livre, no lugar de
//! `--cache-mb`. `--perfil` usa e depois atualiza o perfil dos especialistas mais usados. `--traco` grava,
//! por bloco lido ou palavra escrita, os especialistas pedidos (`camada:especialista`).
//! `--k1` e `--k2` ligam o corte de especialistas (`moe::cortar_especialistas_em`).
//! `--nota` imprime `nota:` (ms por palavra lida ou escrita) e `palavras:` (a marca das palavras
//! escritas), para `zylos-medicao comparar --nota nota: --resultado palavras:` provar qual de duas
//! versões do motor é mais rápida escrevendo o mesmo texto (F98.6).
//! A marca no fim muda se qualquer bit dos logits mudar. A saída não mostra o texto.

use std::collections::HashMap;
use std::fmt::Write;
use std::fs::File;
use std::io::BufReader;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::Instant;
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::cronometro;
use zylos_motor::leitura::{escrever, ler, Opcoes};
use zylos_motor::montagem::montar_no_disco;
use zylos_motor::perfil::Perfil;
use zylos_motor::servidor::FontePle;
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tokenizador::Tokenizador;
use zylos_motor::tronco::EstadoMotor;

/// Anota os especialistas pedidos desde a última vez, pela diferença das contagens.
struct Traco {
    antes: HashMap<(u16, u16), u64>,
    texto: String,
}

impl Traco {
    fn anotar(&mut self, tipo: char, arquivo: &ArquivoEspecialistas) {
        self.texto.push(tipo);
        for (chave, n) in arquivo.usos() {
            let chave = (chave.camada, chave.especialista);
            if self.antes.insert(chave, n) != Some(n) {
                let _ = write!(self.texto, " {}:{}", chave.0, chave.1);
            }
        }
        self.texto.push('\n');
    }
}

fn rodar() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let mut opcoes = HashMap::new();
    while let Some(chave) = args.next() {
        let valor = args.next().ok_or(format!("{chave} sem valor"))?;
        opcoes.insert(chave, valor);
    }
    let caminho = |chave: &str| opcoes.get(chave).map(PathBuf::from);
    let numero = |chave: &str, padrao: usize| match opcoes.get(chave) {
        Some(v) => v.parse().map_err(|_| format!("{chave}: {v} não é número")),
        None => Ok(padrao),
    };
    let nota = opcoes.get("--nota").map(String::as_str);
    if !matches!(nota, None | Some("ler" | "escrever")) {
        return Err("--nota: use ler ou escrever".into());
    }
    let nucleos = numero("--nucleos", Opcoes::default().tarefas)?;
    zylos_motor::conta_rapida::ligar(true);
    if opcoes.contains_key("--k1") {
        let corte = (numero("--k1", 4)?, numero("--k2", 16)?);
        zylos_motor::moe::cortar_especialistas_em(Some(corte));
    }

    let caminho_modelo = caminho("--modelo").ok_or("falta --modelo")?;
    let aberto = File::open(&caminho_modelo).map_err(|e| format!("abrir o modelo: {e}"))?;
    let mut leitor =
        Leitor::novo(BufReader::new(aberto)).map_err(|e| format!("ler o GGUF: {e:?}"))?;
    let config = ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("configuração: {e:?}"))?;
    let tok = Tokenizador::do_gguf(leitor.gguf()).map_err(|e| format!("tokenizador: {e:?}"))?;
    let texto = std::fs::read_to_string(caminho("--texto").ok_or("falta --texto")?)
        .map_err(|e| format!("abrir o texto: {e}"))?;
    let mut tokens = tok
        .codificar(&texto, false)
        .map_err(|e| format!("texto: {e:?}"))?;
    tokens.truncate(numero("--ler", 256)?);

    let inicio = Instant::now();
    let arquivo = ArquivoEspecialistas::abrir(
        &caminho_modelo,
        numero("--cache-mb", 2048)?.saturating_mul(1 << 20),
    )
    .map_err(|e| format!("especialistas: {e:?}"))?;
    let m = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo))
        .map_err(|e| format!("montar o modelo: {e:?}"))?;
    let ple = match caminho("--tabela-ple") {
        Some(c) => FontePle::Tabela(
            TabelaPle::abrir(leitor.gguf(), &c).map_err(|e| format!("tabela PLE: {e:?}"))?,
        ),
        None => FontePle::Nenhuma,
    };
    println!("abrir: {:.1} s", inicio.elapsed().as_secs_f64());
    if opcoes.contains_key("--folga-mb") {
        let folga = numero("--folga-mb", 0)?.saturating_mul(1 << 20);
        let bytes = zylos_motor::memoria_livre::acompanhar(&arquivo, folga)
            .map_err(|e| format!("acompanhar a memória: {e}"))?;
        println!("cache automático: {} MB", bytes >> 20);
    }
    let mut perfil = Perfil::default();
    if let Some(c) = caminho("--perfil") {
        perfil = Perfil::carregar(&c).map_err(|e| format!("perfil: {e:?}"))?;
        let inicio = Instant::now();
        perfil.aquecer(&m, 256);
        println!("aquecer: {:.1} s", inicio.elapsed().as_secs_f64());
    }

    let mut traco = Traco {
        antes: HashMap::new(),
        texto: String::new(),
    };
    let mut e = EstadoMotor::novo(&m);
    let op = Opcoes {
        tarefas: nucleos,
        ..Opcoes::default()
    };
    let inicio = Instant::now();
    let mut logits = Vec::new();
    for (i, bloco) in tokens.chunks(op.bloco).enumerate() {
        let base = i * op.bloco;
        let embs = (base..base + bloco.len())
            .map(|pos| ple.entrada(&tokens, pos))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let embs: Vec<_> = embs.iter().map(Option::as_deref).collect();
        let palavras: Vec<usize> = bloco.iter().map(|&t| t as usize).collect();
        logits = ler(&m, &mut e, &palavras, base, &embs, op)
            .map_err(|e| e.to_string())?
            .logits;
        traco.anotar('L', &arquivo);
    }
    let s = inicio.elapsed().as_secs_f64();
    let ms_ler = s * 1e3 / tokens.len().max(1) as f64;
    let lidas = partes_ms(&[0; 6], tokens.len());
    println!(
        "ler {}: {s:.1} s, {:.2} palavras/s; {:?}",
        tokens.len(),
        tokens.len() as f64 / s,
        arquivo.estatisticas()
    );
    println!("  ms por palavra: {lidas}");

    let antes = cronometro::somas();
    let escritas = numero("--escrever", 32)?;
    let mut marca = 0u32;
    let inicio = Instant::now();
    for _ in 0..escritas {
        let proxima = (0..logits.len())
            .max_by(|&a, &b| logits[a].total_cmp(&logits[b]))
            .ok_or("logits vazios")?;
        let pos = tokens.len();
        tokens.push(proxima as u32);
        let emb = ple.entrada(&tokens, pos).map_err(|e| e.to_string())?;
        logits = escrever(&m, &mut e, proxima, pos, emb.as_deref(), nucleos)
            .map_err(|e| e.to_string())?
            .logits;
        traco.anotar('E', &arquivo);
    }
    for x in &logits {
        marca = marca.rotate_left(5) ^ x.to_bits();
    }
    let s = inicio.elapsed().as_secs_f64();
    println!(
        "escrever {escritas}: {s:.1} s, {:.2} palavras/s; {:?}; marca {marca:08x}",
        escritas as f64 / s,
        arquivo.estatisticas()
    );
    println!("  ms por palavra: {}", partes_ms(&antes, escritas));
    if let Some(nota) = nota {
        let ms = match nota {
            "ler" => ms_ler,
            _ => s * 1e3 / escritas.max(1) as f64,
        };
        let palavras = tokens[tokens.len() - escritas..]
            .iter()
            .fold(0u32, |m, t| m.rotate_left(5) ^ t);
        println!("nota: {ms:.4}\npalavras: {palavras:08x}");
    }
    if let Ok(status) = std::fs::read_to_string("/proc/self/status") {
        for linha in status.lines().filter(|l| l.starts_with("VmHWM")) {
            println!("{linha}");
        }
    }
    if let Some(c) = caminho("--traco") {
        std::fs::write(c, traco.texto).map_err(|e| format!("gravar o traço: {e}"))?;
    }
    if let Some(c) = caminho("--perfil") {
        perfil.somar(&arquivo.usos());
        perfil.salvar(&c).map_err(|e| format!("perfil: {e:?}"))?;
    }
    Ok(())
}

/// Quanto cada parte da passada levou desde `antes`, por palavra.
fn partes_ms(antes: &[u64; 6], palavras: usize) -> String {
    let agora = cronometro::somas();
    let uma = |i: usize| {
        let ms = (agora[i] - antes[i]) as f64 / 1e6 / palavras.max(1) as f64;
        format!("{} {ms:.1}", cronometro::PARTES[i].nome())
    };
    (0..6).map(uma).collect::<Vec<_>>().join(", ")
}

fn main() -> ExitCode {
    match rodar() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
