//! Quanto cada formato da conta rápida muda a resposta do modelo real.
//!
//! ```text
//! cargo run --release -p zylos-motor --example medir_formatos -- \
//!     <modelo.gguf> <tabela-ple.gguf> <texto.txt> <palavras> <pasta> [forma ...]
//! ```
//!
//! Lê o texto em janelas de 512 palavras, cada uma do zero, e compara cada forma com a conta
//! exata na segunda metade de cada janela, palavra a palavra: a distância KL e a perda na
//! palavra que vem de verdade (é o que diz se a forma acerta menos). As janelas e a perda são
//! as do `llama-perplexity -c 512`, para comparar com o llama.cpp. A conta exata é
//! lenta: cada janela dela fica guardada na `pasta` (uns 250 MB) e serve às próximas rodadas
//! com o mesmo texto e o mesmo modelo. As formas são `todos`, um
//! formato (`q4k`) ou todos menos um (`-q4k`). A saída só tem números, nunca o texto.
//! Com `ZYLOS_LAMQ_DIR=<pasta>`, os especialistas roteados vêm dos pesos do LookAtMyQuant; com
//! `ZYLOS_LAMQ_QUENTES=N` e `ZYLOS_LAMQ_PERFIL=<perfil>`, os N mais usados de cada camada ficam no GGUF.

use std::fs::File;
use std::io::BufReader;
use std::path::Path;
use std::process::ExitCode;
use std::sync::Arc;
use zylos_motor::blocos::TipoBloco;
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::conta_rapida;
use zylos_motor::lamq::{FonteLamq, FonteMista, Tabelas};
use zylos_motor::leitura::{logits_de_cada, Opcoes};
use zylos_motor::moe::FonteEspecialistas;
use zylos_motor::montagem::montar_no_disco;
use zylos_motor::perfil::Perfil;
use zylos_motor::servidor::FontePle;
use zylos_motor::sob_demanda::ArquivoEspecialistas;
use zylos_motor::tabela_ple::TabelaPle;
use zylos_motor::tokenizador::Tokenizador;
use zylos_motor::tronco::{EstadoMotor, ModeloMotor};

/// Palavras de cada janela, lida do zero.
const JANELA: usize = 512;
/// Palavras por bloco de leitura.
const BLOCO: usize = 64;

const FORMATOS: [(&str, TipoBloco); 6] = [
    ("q4k", TipoBloco::Q4K),
    ("q5k", TipoBloco::Q5K),
    ("q6k", TipoBloco::Q6K),
    ("iq4xs", TipoBloco::Iq4Xs),
    ("q8_0", TipoBloco::Q8_0),
    ("bf16", TipoBloco::Bf16),
];

/// Liga a conta rápida só nos formatos da `forma`; `exata` desliga.
fn escolher(forma: &str) -> Result<(), String> {
    conta_rapida::ligar(forma != "exata");
    if matches!(forma, "exata" | "todos") {
        conta_rapida::so_nos_formatos(None);
        return Ok(());
    }
    let (menos, nome) = forma
        .strip_prefix('-')
        .map_or((false, forma), |n| (true, n));
    if !FORMATOS.iter().any(|&(n, _)| n == nome) {
        return Err(format!("forma desconhecida {forma}"));
    }
    let tipos: Vec<TipoBloco> = FORMATOS
        .iter()
        .filter(|&&(n, _)| (n == nome) != menos)
        .map(|&(_, t)| t)
        .collect();
    conta_rapida::so_nos_formatos(Some(&tipos));
    Ok(())
}

/// Log-probabilidades de cada posição da segunda metade da janela que tem palavra seguinte.
fn passar(m: &ModeloMotor, ple: &FontePle, janela: &[u32]) -> Result<Vec<Vec<f32>>, String> {
    let mut e = EstadoMotor::novo(m);
    let mut saidas = Vec::new();
    let (de, ate) = (JANELA / 2, JANELA - 1);
    for (i, parte) in janela.chunks(BLOCO).enumerate() {
        let base = i * BLOCO;
        let embs = (base..base + parte.len())
            .map(|pos| ple.entrada(janela, pos))
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        let embs: Vec<_> = embs.iter().map(Option::as_deref).collect();
        let palavras: Vec<usize> = parte.iter().map(|&t| t as usize).collect();
        let tarefas = Opcoes::default().tarefas;
        let logits = logits_de_cada(m, &mut e, &palavras, base, &embs, tarefas)
            .map_err(|e| e.to_string())?;
        for (pos, l) in (base..).zip(logits) {
            if (de..ate).contains(&pos) {
                saidas.push(log_prob(l));
            }
        }
    }
    Ok(saidas)
}

/// A janela da conta exata que uma rodada anterior guardou, se houver.
fn abrir_guardada(caminho: &Path) -> Result<Option<Vec<Vec<f32>>>, String> {
    if !caminho.exists() {
        return Ok(None);
    }
    let bytes = std::fs::read(caminho).map_err(|e| format!("abrir a janela: {e}"))?;
    let posicoes = JANELA / 2 - 1;
    if bytes.is_empty() || bytes.len() % (4 * posicoes) != 0 {
        return Err("a janela guardada está incompleta; apague o arquivo".into());
    }
    let valores: Vec<f32> = bytes
        .as_chunks()
        .0
        .iter()
        .map(|b| f32::from_le_bytes(*b))
        .collect();
    let vocabulario = valores.len() / posicoes;
    Ok(Some(
        valores.chunks(vocabulario).map(<[f32]>::to_vec).collect(),
    ))
}

fn log_prob(mut logits: Vec<f32>) -> Vec<f32> {
    let maximo = logits.iter().copied().fold(f32::NEG_INFINITY, f32::max);
    let soma: f64 = logits.iter().map(|&l| f64::from(l - maximo).exp()).sum();
    for l in &mut logits {
        *l -= maximo + soma.ln() as f32;
    }
    logits
}

fn kl(certa: &[f32], outra: &[f32]) -> f64 {
    certa
        .iter()
        .zip(outra)
        .map(|(&p, &q)| f64::from(p).exp() * f64::from(p - q))
        .sum()
}

fn melhor(v: &[f32]) -> usize {
    (0..v.len()).fold(0, |a, b| if v[b] > v[a] { b } else { a })
}

/// Média e erro padrão da média.
fn media_e_erro(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let media = v.iter().sum::<f64>() / n;
    let variancia = v.iter().map(|x| (x - media).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    (media, (variancia / n).sqrt())
}

/// O que se junta de uma forma, uma entrada por palavra medida.
#[derive(Default)]
struct Placar {
    iguais: usize,
    kl: Vec<f64>,
    perda_a_mais: Vec<f64>,
}

fn rodar() -> Result<(), String> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [modelo, tabela, texto, palavras, pasta, formas @ ..] = args.as_slice() else {
        return Err("uso: <modelo> <tabela> <texto> <palavras> <pasta> [forma ...]".into());
    };
    let palavras: usize = palavras.parse().map_err(|_| "palavras não é número")?;
    let aberto = File::open(modelo).map_err(|e| format!("abrir o modelo: {e}"))?;
    let mut leitor = Leitor::novo(BufReader::new(aberto)).map_err(|e| format!("GGUF: {e:?}"))?;
    let config = ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("configuração: {e:?}"))?;
    let tok = Tokenizador::do_gguf(leitor.gguf()).map_err(|e| format!("tokenizador: {e:?}"))?;
    let arquivo = ArquivoEspecialistas::abrir(Path::new(modelo), 2 << 30)
        .map_err(|e| format!("especialistas: {e:?}"))?;
    let mut m = montar_no_disco(&mut leitor, &config, Arc::clone(&arquivo))
        .map_err(|e| format!("montar: {e:?}"))?;
    // Com ZYLOS_LAMQ_DIR, os especialistas roteados vêm dos pesos do LookAtMyQuant (pasta com
    // layer_XX_packed.safetensors e luts.safetensors); o resto do modelo continua o do GGUF.
    if let Some(pasta) = std::env::var_os("ZYLOS_LAMQ_DIR") {
        let pasta = Path::new(&pasta);
        let tabelas = Arc::new(
            Tabelas::abrir(&pasta.join("luts.safetensors")).map_err(|e| format!("LAMQ: {e}"))?,
        );
        // Com ZYLOS_LAMQ_QUENTES=N e ZYLOS_LAMQ_PERFIL=<perfil.txt>, só os frios vêm do LAMQ.
        let quentes = match (
            std::env::var("ZYLOS_LAMQ_QUENTES"),
            std::env::var_os("ZYLOS_LAMQ_PERFIL"),
        ) {
            (Ok(n), Some(caminho)) => Some((
                Perfil::carregar(Path::new(&caminho)).map_err(|e| format!("perfil: {e:?}"))?,
                n.parse::<usize>()
                    .map_err(|e| format!("ZYLOS_LAMQ_QUENTES: {e}"))?,
            )),
            _ => None,
        };
        for (i, camada) in m.camadas.iter_mut().enumerate() {
            let fonte = FonteLamq::abrir(pasta, i, Arc::clone(&tabelas))
                .map_err(|e| format!("LAMQ camada {i}: {e}"))?;
            let fonte: Arc<dyn FonteEspecialistas> = match &quentes {
                // Os N mais usados da camada pelo perfil continuam do GGUF.
                Some((perfil, n)) => Arc::new(
                    FonteMista::nova(camada.moe.fonte(), fonte, &perfil.mais_usados(i as u16, *n))
                        .map_err(|e| format!("LAMQ camada {i}: {e}"))?,
                ),
                None => Arc::new(fonte),
            };
            camada
                .moe
                .trocar_fonte(fonte)
                .map_err(|e| format!("LAMQ camada {i}: {e}"))?;
        }
        eprintln!(
            "especialistas do LookAtMyQuant em {} camadas",
            m.camadas.len()
        );
    }
    let ple = FontePle::Tabela(
        TabelaPle::abrir(leitor.gguf(), Path::new(tabela)).map_err(|e| format!("PLE: {e:?}"))?,
    );
    let texto = std::fs::read_to_string(texto).map_err(|e| format!("abrir o texto: {e}"))?;
    let mut texto = tok
        .codificar(&texto, false)
        .map_err(|e| format!("texto: {e:?}"))?;
    texto.truncate(palavras);

    let mut perdas_certas = Vec::new();
    let mut placares: Vec<Placar> = formas.iter().map(|_| Placar::default()).collect();
    for (n, janela) in texto.as_chunks::<JANELA>().0.iter().enumerate() {
        let seguintes = &janela[JANELA / 2 + 1..];
        let perdas = |v: &[Vec<f32>]| -> Vec<f64> {
            v.iter()
                .zip(seguintes)
                .map(|(p, &t)| -f64::from(p[t as usize]))
                .collect()
        };
        let guardada = Path::new(pasta).join(format!("exata-{}.f32", n + 1));
        let certas = match abrir_guardada(&guardada)? {
            Some(certas) => certas,
            None if std::env::var_os("ZYLOS_LAMQ_DIR").is_some() => {
                // A referência tem de ser a conta exata do GGUF, guardada numa rodada sem LAMQ.
                return Err(format!(
                    "falta {} (rode antes sem ZYLOS_LAMQ_DIR)",
                    guardada.display()
                ));
            }
            None => {
                escolher("exata")?;
                let certas = passar(&m, &ple, janela)?;
                let bytes: Vec<u8> = certas
                    .iter()
                    .flatten()
                    .flat_map(|x| x.to_le_bytes())
                    .collect();
                std::fs::write(&guardada, bytes).map_err(|e| format!("guardar a janela: {e}"))?;
                certas
            }
        };
        let certa = perdas(&certas);
        println!(
            "janela {}: exata, perda {:.4}",
            n + 1,
            media_e_erro(&certa).0
        );
        for (forma, placar) in formas.iter().zip(&mut placares) {
            escolher(forma)?;
            let outras = passar(&m, &ple, janela)?;
            for (p, q) in certas.iter().zip(&outras) {
                placar.kl.push(kl(p, q));
                placar.iguais += usize::from(melhor(p) == melhor(q));
            }
            let a_mais: Vec<f64> = perdas(&outras)
                .iter()
                .zip(&certa)
                .map(|(a, b)| a - b)
                .collect();
            let (media, erro) = media_e_erro(&a_mais);
            println!(
                "janela {}: {forma}, perda a mais {media:+.4} ± {erro:.4}, KL {:.4}",
                n + 1,
                media_e_erro(&placar.kl[placar.kl.len() - a_mais.len()..]).0
            );
            placar.perda_a_mais.extend(a_mais);
        }
        perdas_certas.extend(certa);
    }
    if perdas_certas.is_empty() {
        return Err(format!("texto curto demais: precisa de {JANELA} palavras"));
    }
    let (perda, erro) = media_e_erro(&perdas_certas);
    println!(
        "exata: perda {perda:.4} ± {erro:.4} em {} palavras",
        perdas_certas.len()
    );
    for (forma, placar) in formas.iter().zip(&placares) {
        let (kl, _) = media_e_erro(&placar.kl);
        let maior = placar.kl.iter().copied().fold(0.0, f64::max);
        let (a_mais, erro) = media_e_erro(&placar.perda_a_mais);
        println!(
            "{forma}: perda a mais {a_mais:+.4} ± {erro:.4}; KL média {kl:.4}, maior {maior:.4}; mesma palavra {}/{}",
            placar.iguais,
            placar.kl.len()
        );
    }
    Ok(())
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
