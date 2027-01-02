//! Servidor do nosso motor do Qwen4, no formato do llama-server.
//!
//! ```text
//! zylos-motor-servidor --modelo <arquivo.gguf> [--tabela-ple <arquivo.gguf>]
//!     [--porta 8090] [--cache-mb auto] [--folga-mb 5120]
//!     [--perfil <arquivo.txt>] [--aquecer 32] [--max-gerar 4096] [--max-ler 32768] [--comecos-mb 1024] [--conversas <pasta>] [--conversas-gb 20] [--gravar-por-dia-gb 10]
//!     [--nucleos <n>] [--conta-exata]
//! ```
//!
//! Os especialistas ficam no arquivo e são lidos sob demanda, com um cache de
//! `--cache-mb` na RAM. Em `auto`, o cache usa a RAM que sobra, deixa `--folga-mb`
//! livres e encolhe quando outro programa precisa de memória. Com `--perfil`, os mais usados de cada camada são
//! lidos antes do primeiro pedido, e o perfil é gravado a cada 10 minutos.
//! `--comecos-mb` é a RAM para os começos de conversa já lidos, que o mesmo
//! dono (`user` no pedido) não precisa ler de novo; 0 desliga.
//! `--nucleos` limita as linhas de execução; sem ele, usa uma por núcleo físico.
//! Ouve só em 127.0.0.1.

use std::fs::File;
use std::io::BufReader;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;
use std::time::{Duration, Instant};
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::guarda::{identidade_dos_arquivos, Guarda};
use zylos_motor::http;
use zylos_motor::memoria_livre;
use zylos_motor::montagem::{montar_mtp, montar_no_disco};
use zylos_motor::perfil::Perfil;
use zylos_motor::servidor::{FontePle, GeradorTronco, Limites};
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tokenizador::Tokenizador;

struct Opcoes {
    modelo: PathBuf,
    tabela_ple: Option<PathBuf>,
    porta: u16,
    /// `None`: usa a memória que sobra.
    cache_mb: Option<usize>,
    folga_mb: usize,
    comecos_mb: usize,
    /// Pasta das conversas no SSD; sem ela, nada é gravado.
    conversas: Option<PathBuf>,
    conversas_gb: usize,
    gravar_por_dia_gb: usize,
    nucleos: Option<usize>,
    perfil: Option<PathBuf>,
    aquecer: usize,
    conta_exata: bool,
    /// Usar a placa de vídeo (só com o recurso `cuda`).
    placa: bool,
    /// Memória da placa que nunca é usada, em MB.
    placa_folga_mb: usize,
    /// Teto de pesos na placa, em MB (`None`: sem teto).
    placa_max_mb: Option<usize>,
    /// Especialistas mais usados (pelo perfil) fixos na placa, em MB (0: não).
    placa_especialistas_mb: usize,
    /// Troca os especialistas fixos na placa conforme o assunto (108.3).
    placa_rodizio: bool,
    /// Temperatura em que o vigia pausa a placa (volta 10 graus abaixo).
    placa_teto_graus: f32,
    cortar: Option<(usize, usize)>,
    /// Menos especialistas quando o roteador está seguro: `(k_min, massa)`.
    confianca: Option<(usize, f32)>,
    /// Desliga a pré-busca dos especialistas (só para medir o ganho dela).
    sem_prebusca: bool,
    /// Especialistas dos blocos de leitura na placa (`--placa-leitura`, precisa de `--placa`).
    placa_leitura: bool,
    rascunho: usize,
    repeticao: usize,
    /// Conversas atendidas ao mesmo tempo.
    juntas: usize,
    limites: Limites,
}

fn ler_opcoes() -> Result<Opcoes, String> {
    let mut args = std::env::args().skip(1);
    let mut modelo = None;
    let mut o = Opcoes {
        modelo: PathBuf::new(),
        tabela_ple: None,
        porta: 8090,
        cache_mb: None,
        folga_mb: 5120,
        comecos_mb: 1024,
        conversas: None,
        conversas_gb: 20,
        gravar_por_dia_gb: 10,
        nucleos: None,
        perfil: None,
        aquecer: 32,
        conta_exata: false,
        placa: false,
        placa_folga_mb: 512,
        placa_max_mb: None,
        placa_especialistas_mb: 0,
        placa_rodizio: false,
        placa_teto_graus: 80.0,
        cortar: None,
        confianca: None,
        sem_prebusca: false,
        placa_leitura: false,
        rascunho: 0,
        repeticao: 0,
        juntas: 4,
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
            "--cache-mb" => {
                o.cache_mb = match valor()?.as_str() {
                    "auto" => None,
                    mb => Some(numero(mb.to_string())?),
                }
            }
            "--folga-mb" => o.folga_mb = numero(valor()?)?,
            "--comecos-mb" => o.comecos_mb = numero(valor()?)?,
            "--conversas" => o.conversas = Some(PathBuf::from(valor()?)),
            "--conversas-gb" => o.conversas_gb = numero(valor()?)?,
            "--gravar-por-dia-gb" => o.gravar_por_dia_gb = numero(valor()?)?,
            "--nucleos" => o.nucleos = Some(numero(valor()?)?),
            "--perfil" => o.perfil = Some(PathBuf::from(valor()?)),
            "--aquecer" => o.aquecer = numero(valor()?)?,
            "--max-gerar" => o.limites.max_gerar = numero(valor()?)?,
            "--max-ler" => o.limites.max_ler = numero(valor()?)?,
            "--conta-exata" => o.conta_exata = true,
            "--placa" => o.placa = true,
            "--sem-prebusca" => o.sem_prebusca = true,
            "--placa-leitura" => o.placa_leitura = true,
            "--placa-folga-mb" => o.placa_folga_mb = numero(valor()?)?,
            "--placa-max-mb" => o.placa_max_mb = Some(numero(valor()?)?),
            "--placa-especialistas-mb" => o.placa_especialistas_mb = numero(valor()?)?,
            "--placa-rodizio" => o.placa_rodizio = true,
            "--placa-teto-graus" => {
                let v = valor()?;
                o.placa_teto_graus = v
                    .parse::<f32>()
                    .ok()
                    .filter(|g| (50.0..=95.0).contains(g))
                    .ok_or_else(|| format!("--placa-teto-graus: {v} fora de 50 a 95"))?;
            }
            "--juntas" => o.juntas = numero(valor()?)?,
            "--rascunho" => o.rascunho = numero(valor()?)?,
            "--especialistas-confianca" => {
                let v = valor()?;
                let erro = || {
                    format!("--especialistas-confianca espera k_min,massa (ex.: 4,0.9) e veio {v}")
                };
                let (a, b) = v.split_once(',').ok_or_else(erro)?;
                let k_min = a.trim().parse::<usize>().map_err(|_| erro())?;
                let massa = b
                    .trim()
                    .parse::<f32>()
                    .ok()
                    .filter(|m| *m > 0.0 && *m <= 1.0)
                    .ok_or_else(erro)?;
                o.confianca = Some((k_min.max(1), massa));
            }
            "--repeticao" => o.repeticao = numero(valor()?)?,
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
    if o.rascunho > 0 && o.repeticao > 0 {
        return Err("--rascunho e --repeticao não andam juntos: escolha um".into());
    }
    Ok(o)
}

/// Memória da placa que os pesos deixam para o trabalho que cresce depois de carregar
/// (estados das conversas, contas de leituras longas). Sem ela, a folga pedida encolhia:
/// com 512 MB pedidos, sobraram 487 MB numa leitura longa no PC (defeito 357, 01/01).
#[cfg(feature = "cuda")]
const TRABALHO_MB: usize = 256;

/// Abre a placa NVIDIA e a instala no motor.
#[cfg(feature = "cuda")]
fn instalar_placa(folga_mb: usize, max_mb: Option<usize>) -> Result<String, String> {
    use zylos_motor::acelerador::{instalar, Placa, Plano};
    let placa = zylos_motor::placa_cuda::PlacaCuda::abrir(0).map_err(|e| e.to_string())?;
    let nome = placa.nome();
    let plano = Plano {
        folga_bytes: (folga_mb + TRABALHO_MB).saturating_mul(1 << 20),
        maximo_bytes: max_mb.map_or(usize::MAX, |m| m.saturating_mul(1 << 20)),
        ..Plano::default()
    };
    instalar(Arc::new(placa), plano).map_err(|e| e.to_string())?;
    let teto = max_mb.map_or(String::new(), |m| format!(", teto de {m} MB"));
    Ok(format!(
        "placa: {nome}, folga de {folga_mb} MB mais {TRABALHO_MB} MB para o trabalho{teto}"
    ))
}

#[cfg(not(feature = "cuda"))]
fn instalar_placa(_folga_mb: usize, _max_mb: Option<usize>) -> Result<String, String> {
    Err("--placa pede o motor compilado com --features cuda".into())
}

/// Liga o vigia da placa (68.10): quente demais, energia alta ou sem leitura,
/// as contas vão para a CPU até ela esfriar; sem memória livre (outro
/// programa precisou), a placa é solta até reiniciar.
fn vigiar_placa(teto_graus: f32) -> Result<zylos_motor::vigia::Vigia, String> {
    use zylos_motor::vigia::{Acao, NvidiaSmi, Regras, Vigia};
    let regras = Regras {
        teto_graus,
        volta_graus: teto_graus - 10.0,
        ..Regras::default()
    };
    let agir = |acao: &Acao| match acao {
        Acao::Pausar(motivo) => {
            zylos_motor::acelerador::pausar_placa();
            eprintln!("placa pausada, contas na CPU: {motivo}");
        }
        Acao::Retomar => {
            zylos_motor::acelerador::retomar_placa();
            eprintln!("placa de volta");
        }
        Acao::Soltar(motivo) => {
            // Daqui só para de usar; a linha do motor larga a memória entre duas passadas.
            zylos_motor::acelerador::pedir_soltura();
            eprintln!("placa solta até reiniciar: {motivo}");
        }
        Acao::Nada => {}
    };
    Vigia::iniciar(
        Box::new(NvidiaSmi::novo()),
        regras,
        std::time::Duration::from_secs(2),
        Box::new(agir),
    )
    .map_err(|e| format!("vigia da placa: {e}"))
}

fn rodar(o: Opcoes) -> Result<(), String> {
    // Conta direto nos pesos quantizados, como o llama.cpp; --conta-exata
    // volta ao caminho do gabarito (mais lento, igual bit a bit).
    zylos_motor::conta_rapida::ligar(!o.conta_exata);
    // Corte sem treino de especialistas (desligado por padrão; muda respostas).
    zylos_motor::moe::cortar_especialistas_em(o.cortar);
    // Menos especialistas quando o roteador está seguro (desligado por padrão).
    zylos_motor::moe::especialistas_por_confianca_em(o.confianca);
    zylos_motor::moe::prebusca_em(!o.sem_prebusca);
    if o.placa_leitura {
        zylos_motor::moe::leitura_na_placa_em(true);
    }
    let mut leitor = Leitor::novo(BufReader::new(
        File::open(&o.modelo).map_err(|e| format!("abrir o modelo: {e}"))?,
    ))
    .map_err(|e| format!("ler o GGUF: {e:?}"))?;
    let config = ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("configuração: {e:?}"))?;
    let tok = Tokenizador::do_gguf(leitor.gguf()).map_err(|e| format!("tokenizador: {e:?}"))?;
    let orcamento = o.cache_mb.unwrap_or(0).saturating_mul(1 << 20);
    let arquivo = ArquivoEspecialistas::abrir(&o.modelo, orcamento)
        .map_err(|e| format!("especialistas: {e:?}"))?;
    if o.placa {
        // A placa entra antes de montar: as matrizes que todo token usa sobem
        // para ela enquanto o modelo é montado.
        eprintln!("{}", instalar_placa(o.placa_folga_mb, o.placa_max_mb)?);
        // Com a placa, as matrizes do tronco saem do arquivo mapeado: as que
        // sobem para ela deixam de ocupar RAM.
        let aberto = File::open(&o.modelo).map_err(|e| format!("abrir o modelo: {e}"))?;
        match zylos_motor::mapa::Mapa::abrir(&aberto) {
            Ok(mapa) => leitor = leitor.com_mapa(mapa),
            Err(e) => eprintln!("sem arquivo mapeado ({e}); as matrizes vão para a RAM"),
        }
    }
    // Fica vivo até o servidor fechar: lê a placa a cada 2 s.
    let _vigia = if o.placa {
        Some(vigiar_placa(o.placa_teto_graus)?)
    } else {
        None
    };
    let modelo = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo))
        .map_err(|e| format!("montar o modelo: {e:?}"))?;
    // Rascunho MTP (desligado por padrão): a camada extra do modelo propõe as
    // próximas palavras, e o tronco confere todas numa passada.
    let mtp = if o.rascunho > 0 {
        let p = montar_mtp(&mut leitor, &config, Some(&arquivo))
            .map_err(|e| format!("camada MTP: {e:?}"))?
            .ok_or("--rascunho pede um modelo com camada MTP")?;
        Some(p)
    } else {
        None
    };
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
    // Só agora, com os pesos fixos já na RAM, dá para saber quanto sobra.
    if o.cache_mb.is_none() {
        let bytes = memoria_livre::acompanhar(&arquivo, o.folga_mb.saturating_mul(1 << 20))
            .map_err(|e| format!("acompanhar a memória: {e}"))?;
        eprintln!("cache automático: {} MB agora", bytes >> 20);
    }
    let perfil = match &o.perfil {
        Some(caminho) => Perfil::carregar(caminho).map_err(|e| format!("perfil: {e:?}"))?,
        None => Perfil::default(),
    };
    if !perfil.is_empty() {
        let t = Instant::now();
        perfil.aquecer(&modelo, o.aquecer);
        eprintln!("cache aquecido em {:.1} s", t.elapsed().as_secs_f64());
    }
    if o.placa && !perfil.is_empty() && o.placa_especialistas_mb > 0 {
        let cabem = zylos_motor::acelerador::espaco_para_especialistas() >> 20;
        let fixos = perfil.fixar_na_placa(&modelo, o.placa_especialistas_mb);
        eprintln!("placa: {fixos} especialistas fixos (cabiam {cabem} MB)");
    }
    let mut gerador = GeradorTronco::novo(modelo, ple, o.comecos_mb.saturating_mul(1 << 20))
        .map_err(|e| e.to_string())?
        .com_juntas(o.juntas);
    if o.placa && o.placa_rodizio {
        gerador = gerador.com_rodizio(&perfil);
        eprintln!("placa: especialistas trocados conforme o assunto");
    }
    if let Some(n) = o.nucleos {
        gerador = gerador.com_nucleos(n);
    }
    if let Some(p) = mtp {
        gerador = gerador.com_rascunho(p, o.rascunho);
        eprintln!("rascunho MTP: até {} palavras por passada", o.rascunho);
    }
    if o.repeticao > 0 {
        gerador = gerador
            .com_repeticao(o.repeticao)
            .map_err(|e| e.to_string())?;
        eprintln!(
            "rascunho por repetição: até {} palavras por passada",
            o.repeticao
        );
    }
    if let Some(pasta) = &o.conversas {
        let arquivos: Vec<&Path> = [Some(&o.modelo), o.tabela_ple.as_ref()]
            .into_iter()
            .flatten()
            .map(PathBuf::as_path)
            .collect();
        let gb = |n: usize| (n as u64).saturating_mul(1 << 30);
        let guarda = identidade_dos_arquivos(&arquivos)
            .map_err(|e| e.to_string())
            .and_then(|modelo| {
                Guarda::abrir(pasta, modelo, gb(o.conversas_gb), gb(o.gravar_por_dia_gb))
                    .map_err(|e| e.to_string())
            })
            .map_err(|e| format!("pasta das conversas: {e}"))?;
        gerador = gerador.com_guarda(guarda);
    }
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
            eprintln!("uso: zylos-motor-servidor --modelo <arquivo.gguf> [--tabela-ple <arquivo>] [--porta 8090] [--cache-mb auto] [--folga-mb 5120] [--perfil <arquivo>] [--aquecer 32] [--max-gerar 4096] [--max-ler 32768] [--comecos-mb 1024] [--conversas <pasta>] [--conversas-gb 20] [--gravar-por-dia-gb 10] [--nucleos <n>] [--conta-exata] [--placa] [--placa-leitura] [--placa-folga-mb 512] [--placa-max-mb <n>] [--placa-especialistas-mb <n>] [--placa-rodizio] [--placa-teto-graus 80] [--cortar-especialistas 4,16] [--especialistas-confianca 4,0.9] [--sem-prebusca] [--rascunho 3 | --repeticao 4] [--juntas 4]");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("erro: {e}");
            ExitCode::FAILURE
        }
    }
}
