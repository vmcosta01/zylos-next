//! Servidor do nosso motor do Qwen4, no formato do llama-server.
//!
//! ```text
//! zylos-motor-servidor --modelo <arquivo.gguf> [--tabela-ple <arquivo.gguf>]
//!     [--porta 8090] [--cache-mb 8192] [--perfil <arquivo.txt>] [--aquecer 32]
//!     [--max-gerar 4096] [--max-ler 32768] [--conta-exata]
//! ```
//!
//! Os especialistas ficam no arquivo e são lidos sob demanda, com um cache de
//! `--cache-mb` na RAM. Com `--perfil`, os mais usados de cada camada são
//! lidos antes do primeiro pedido, e o perfil é gravado a cada 10 minutos.
//! Ouve só em 127.0.0.1.

use std::fs::File;
use std::io::BufReader;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::http;
use zylos_motor::montagem::montar_no_disco;
use zylos_motor::perfil::Perfil;
use zylos_motor::servidor::{FontePle, GeradorTronco, Limites};
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tokenizador::Tokenizador;

struct Opcoes {
    modelo: PathBuf,
    tabela_ple: Option<PathBuf>,
    porta: u16,
    cache_mb: usize,
    perfil: Option<PathBuf>,
    aquecer: usize,
    conta_exata: bool,
    /// Usar a placa de vídeo (só com o recurso `cuda`).
    placa: bool,
    /// Memória da placa que nunca é usada, em MB.
    placa_folga_mb: usize,
    /// Teto de pesos na placa, em MB (`None`: sem teto).
    placa_max_mb: Option<usize>,
    cortar: Option<(usize, usize)>,
    limites: Limites,
}

fn ler_opcoes() -> Result<Opcoes, String> {
    let mut args = std::env::args().skip(1);
    let mut modelo = None;
    let mut o = Opcoes {
        modelo: PathBuf::new(),
        tabela_ple: None,
        porta: 8090,
        cache_mb: 8192,
        perfil: None,
        aquecer: 32,
        conta_exata: false,
        placa: false,
        placa_folga_mb: 512,
        placa_max_mb: None,
        cortar: None,
        limites: Limites::default(),
    };
    while let Some(chave) = args.next() {
        let mut valor = || args.next().ok_or(format!("{chave} sem valor"));
        let numero = |v: String| {
            v.parse::<usize>()
                .map_err(|_| format!("{chave}: {v} não é número"))
        };
        match chave.as_str() {
            "--modelo" => modelo = Some(PathBuf::from(valor()?)),
            "--tabela-ple" => o.tabela_ple = Some(PathBuf::from(valor()?)),
            "--porta" => {
                o.porta = valor()?
                    .parse()
                    .map_err(|_| "--porta inválida".to_string())?
            }
            "--cache-mb" => o.cache_mb = numero(valor()?)?,
            "--perfil" => o.perfil = Some(PathBuf::from(valor()?)),
            "--aquecer" => o.aquecer = numero(valor()?)?,
            "--max-gerar" => o.limites.max_gerar = numero(valor()?)?,
            "--max-ler" => o.limites.max_ler = numero(valor()?)?,
            "--conta-exata" => o.conta_exata = true,
            "--placa" => o.placa = true,
            "--placa-folga-mb" => o.placa_folga_mb = numero(valor()?)?,
            "--placa-max-mb" => o.placa_max_mb = Some(numero(valor()?)?),
            "--cortar-especialistas" => {
                let v = valor()?;
                let (a, b) = v
                    .split_once(',')
                    .ok_or_else(|| format!("--cortar-especialistas espera k1,k2 e veio {v}"))?;
                o.cortar = Some((numero(a.to_string())?, numero(b.to_string())?));
            }
            "--ajuda" | "-h" | "--help" => return Err(String::new()),
            outra => return Err(format!("opção desconhecida {outra}")),
        }
    }
    o.modelo = modelo.ok_or("falta --modelo")?;
    Ok(o)
}

/// Abre a placa NVIDIA e a instala no motor.
#[cfg(feature = "cuda")]
fn instalar_placa(folga_mb: usize, max_mb: Option<usize>) -> Result<String, String> {
    use zylos_motor::acelerador::{instalar, Placa, Plano};
    let placa = zylos_motor::placa_cuda::PlacaCuda::abrir(0).map_err(|e| e.to_string())?;
    let nome = placa.nome();
    let plano = Plano {
        folga_bytes: folga_mb.saturating_mul(1 << 20),
        maximo_bytes: max_mb.map_or(usize::MAX, |m| m.saturating_mul(1 << 20)),
        ..Plano::default()
    };
    instalar(Arc::new(placa), plano).map_err(|e| e.to_string())?;
    let teto = max_mb.map_or(String::new(), |m| format!(", teto de {m} MB"));
    Ok(format!("placa: {nome}, folga de {folga_mb} MB{teto}"))
}

#[cfg(not(feature = "cuda"))]
fn instalar_placa(_folga_mb: usize, _max_mb: Option<usize>) -> Result<String, String> {
    Err("--placa pede o motor compilado com --features cuda".into())
}

fn rodar(o: Opcoes) -> Result<(), String> {
    // Conta direto nos pesos quantizados, como o llama.cpp; --conta-exata
    // volta ao caminho do gabarito (mais lento, igual bit a bit).
    zylos_motor::conta_rapida::ligar(!o.conta_exata);
    // Corte sem treino de especialistas (desligado por padrão; muda respostas).
    zylos_motor::moe::cortar_especialistas_em(o.cortar);
    let mut leitor = Leitor::novo(BufReader::new(
        File::open(&o.modelo).map_err(|e| format!("abrir o modelo: {e}"))?,
    ))
    .map_err(|e| format!("ler o GGUF: {e:?}"))?;
    let config = ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("configuração: {e:?}"))?;
    let tok = Tokenizador::do_gguf(leitor.gguf()).map_err(|e| format!("tokenizador: {e:?}"))?;
    let orcamento = o.cache_mb.saturating_mul(1 << 20);
    let arquivo = ArquivoEspecialistas::abrir(&o.modelo, orcamento)
        .map_err(|e| format!("especialistas: {e:?}"))?;
    if o.placa {
        // A placa entra antes de montar: as matrizes que todo token usa sobem
        // para ela enquanto o modelo é montado.
        eprintln!("{}", instalar_placa(o.placa_folga_mb, o.placa_max_mb)?);
    }
    let modelo = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo))
        .map_err(|e| format!("montar o modelo: {e:?}"))?;
    if let Some(oc) = zylos_motor::acelerador::ocupacao() {
        eprintln!(
            "placa: {} matrizes, {} MB; {} ficaram na CPU",
            oc.matrizes,
            oc.bytes >> 20,
            oc.recusadas
        );
    }
    let ple = match &o.tabela_ple {
        Some(caminho) => FontePle::Tabela(
            TabelaPle::abrir(leitor.gguf(), caminho).map_err(|e| format!("tabela PLE: {e:?}"))?,
        ),
        None if config.ple_dim > 0 => return Err("este modelo precisa de --tabela-ple".into()),
        None => FontePle::Nenhuma,
    };
    let perfil = match &o.perfil {
        Some(caminho) => Perfil::carregar(caminho).map_err(|e| format!("perfil: {e:?}"))?,
        None => Perfil::default(),
    };
    if !perfil.is_empty() {
        let t = Instant::now();
        perfil.aquecer(&modelo, o.aquecer);
        eprintln!("cache aquecido em {:.1} s", t.elapsed().as_secs_f64());
    }
    let mut gerador = GeradorTronco::novo(modelo, ple);
    let escuta =
        TcpListener::bind(("127.0.0.1", o.porta)).map_err(|e| format!("porta {}: {e}", o.porta))?;
    let endereco = escuta.local_addr().map_err(|e| format!("endereço: {e}"))?;
    eprintln!("ouvindo em http://{endereco}");
    // Base do perfil: o salvo antes; os usos desta sessão somam por cima.
    let base = perfil;
    let mut ultimo = Instant::now();
    let caminho_perfil = o.perfil.clone();
    let gravar = move || {
        if let Some(caminho) = &caminho_perfil {
            let mut atual = base.clone();
            atual.somar(&arquivo.usos());
            if let Err(e) = atual.salvar(caminho) {
                eprintln!("gravar o perfil: {e:?}");
            }
        }
    };
    http::servir(&escuta, &mut gerador, &tok, &o.limites, || {
        if ultimo.elapsed() >= Duration::from_secs(600) {
            gravar();
            ultimo = Instant::now();
        }
        false
    })
    .map_err(|e| format!("escuta: {e}"))
}

fn main() -> ExitCode {
    match ler_opcoes().and_then(rodar) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) if e.is_empty() => {
            eprintln!("uso: zylos-motor-servidor --modelo <arquivo.gguf> [--tabela-ple <arquivo>] [--porta 8090] [--cache-mb 8192] [--perfil <arquivo>] [--aquecer 32] [--max-gerar 4096] [--max-ler 32768] [--conta-exata] [--placa] [--placa-folga-mb 512] [--placa-max-mb <n>] [--cortar-especialistas 4,16]");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
