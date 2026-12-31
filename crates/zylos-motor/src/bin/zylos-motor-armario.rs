//! Ferramenta de medição do armário de especialistas do zylos-motor.
//!
//! O armário é um arquivo só com os especialistas do modelo: um bloco
//! contínuo por especialista, com um manifesto que registra a posição,
//! o tamanho e o SHA-256 de cada parte. Este binário prova, com o GGUF
//! real, que o armário abre, confere o SHA-256 de tudo e devolve os
//! mesmos bytes do GGUF; mede quanto tempo leva ler do armário comparado
//! com ler do GGUF; e que gravar de novo e ser interrompido (processo
//! morto) no começo, no meio ou no fim sempre deixa um armário que
//! passa no SHA-256 completo.
//!
//! Uso:
//!   zylos-motor-armario gravar     --modelo M.gguf --saida A.bin [--camadas N]
//!   zylos-motor-armario conferir  --modelo M.gguf --saida A.bin [--camadas N] [--amostras K]
//!   zylos-motor-armario interromper --modelo M.gguf --saida A.bin [--camadas N] --apos-ms T
//!
//! `gravar` lê os especialistas do GGUF e grava o armário. `conferir`
//! confere o SHA-256 de tudo, abre o armário e compara amostras de
//! especialistas entre armário e GGUF, medindo os dois tempos. `interromper`
//! dispara a si mesmo como `gravar`, mata o processo filho após T
//! milissegundos e confere que o armário continua íntegro.

use std::env;
use std::fs::{self, File};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{self, Command};
use std::time::{Duration, Instant};

use zylos_motor::armario::{self, Manifesto};
use zylos_motor::carregador::{ConfigQwen4, Leitor};
use zylos_motor::montagem::locais_dos_especialistas;
use zylos_motor::sob_demanda::Trecho;

const FORMATO: &str = "gguf-especialistas-v1";
const ALINHAMENTO: u64 = 4096;
const AMOSTRAS_PADRAO: usize = 512;

struct Opcoes {
    modelo: PathBuf,
    saida: PathBuf,
    camadas: Option<usize>,
    amostras: usize,
    apos_ms: Option<u64>,
}

fn nome_arquivo(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.to_string_lossy().into_owned())
}

fn erro_uso() -> String {
    "uso: zylos-motor-armario <gravar|conferir|interromper> --modelo M.gguf --saida A.bin [--camadas N] [--amostras K] [--apos-ms T]"
        .to_string()
}

fn parse_usize(valor: &str, nome: &str) -> Result<usize, String> {
    valor
        .parse::<usize>()
        .map_err(|_| format!("{nome} inválido: {valor}"))
}

fn parse_u64(valor: &str, nome: &str) -> Result<u64, String> {
    valor
        .parse::<u64>()
        .map_err(|_| format!("{nome} inválido: {valor}"))
}

fn parse_args(args: &[String]) -> Result<(String, Opcoes), String> {
    let Some(comando) = args.first() else {
        return Err(erro_uso());
    };
    if !matches!(comando.as_str(), "gravar" | "conferir" | "interromper") {
        return Err(format!("comando desconhecido: {comando}"));
    }
    let mut modelo: Option<PathBuf> = None;
    let mut saida: Option<PathBuf> = None;
    let mut camadas: Option<usize> = None;
    let mut amostras: usize = AMOSTRAS_PADRAO;
    let mut apos_ms: Option<u64> = None;
    let mut i = 1;
    while i < args.len() {
        let chave = args[i].as_str();
        let valor = args.get(i + 1).ok_or_else(erro_uso)?;
        match chave {
            "--modelo" => modelo = Some(PathBuf::from(valor)),
            "--saida" => saida = Some(PathBuf::from(valor)),
            "--camadas" => camadas = Some(parse_usize(valor, "--camadas")?),
            "--amostras" => amostras = parse_usize(valor, "--amostras")?,
            "--apos-ms" => apos_ms = Some(parse_u64(valor, "--apos-ms")?),
            _ => return Err(format!("argumento desconhecido: {chave}")),
        }
        i += 2;
    }
    let Some(modelo) = modelo else {
        return Err(erro_uso());
    };
    let Some(saida) = saida else {
        return Err(erro_uso());
    };
    if comando == "interromper" && apos_ms.is_none() {
        return Err("interromper exige --apos-ms T".to_string());
    }
    Ok((
        comando.clone(),
        Opcoes {
            modelo,
            saida,
            camadas,
            amostras,
            apos_ms,
        },
    ))
}

fn abrir_leitor(modelo: &Path) -> Result<Leitor<File>, String> {
    let arquivo = File::open(modelo).map_err(|e| format!("abrir {}: {e}", nome_arquivo(modelo)))?;
    Leitor::novo(arquivo).map_err(|e| format!("ler cabeçalho de {}: {e:?}", nome_arquivo(modelo)))
}

fn config_de(leitor: &mut Leitor<File>) -> Result<ConfigQwen4, String> {
    ConfigQwen4::do_gguf(leitor.gguf()).map_err(|e| format!("configuração do modelo: {e:?}"))
}

fn camadas_alvo(config: &ConfigQwen4, opcoes: &Opcoes) -> Result<usize, String> {
    match opcoes.camadas {
        Some(n) => {
            if n > config.camadas {
                return Err(format!(
                    "--camadas {n} maior que o número de camadas do modelo ({})",
                    config.camadas
                ));
            }
            Ok(n)
        }
        None => Ok(config.camadas),
    }
}

fn ler_trecho(arquivo: &mut File, t: &Trecho) -> Result<Vec<u8>, String> {
    let Some(tamanho) = t.bytes() else {
        return Err(format!(
            "trecho sem tamanho definido (tipo {:?}, posição {}, {}x{})",
            t.tipo, t.posicao, t.linhas, t.colunas
        ));
    };
    arquivo
        .seek(SeekFrom::Start(t.posicao))
        .map_err(|e| format!("buscar a posição {} no modelo: {e}", t.posicao))?;
    let mut buf = vec![0u8; tamanho];
    arquivo
        .read_exact(&mut buf)
        .map_err(|e| format!("ler {tamanho} bytes do modelo: {e}"))?;
    Ok(buf)
}

fn ler_bloco_especialista(
    arquivo: &mut File,
    porta: &Trecho,
    cima: &Trecho,
    baixo: &Trecho,
) -> Result<Vec<u8>, String> {
    let mut bloco = Vec::new();
    bloco.extend_from_slice(&ler_trecho(arquivo, porta)?);
    bloco.extend_from_slice(&ler_trecho(arquivo, cima)?);
    bloco.extend_from_slice(&ler_trecho(arquivo, baixo)?);
    Ok(bloco)
}

fn gravar_armario(opcoes: &Opcoes) -> Result<Manifesto, String> {
    let mut leitor = abrir_leitor(&opcoes.modelo)?;
    let config = config_de(&mut leitor)?;
    let camadas = camadas_alvo(&config, opcoes)?;

    let mut arquivo = File::open(&opcoes.modelo)
        .map_err(|e| format!("abrir {}: {e}", nome_arquivo(&opcoes.modelo)))?;

    let inicio = Instant::now();
    // Só as posições vão para a memória; cada especialista é lido do modelo
    // quando a gravação chega nele (o modelo inteiro não cabe na RAM, e a
    // interrupção pega a gravação de verdade, não só a leitura).
    let mut locais = Vec::with_capacity(camadas);
    for camada in 0..camadas {
        let da_camada = locais_dos_especialistas(&mut leitor, &config, camada)
            .map_err(|e| format!("camada {camada}: {e:?}"))?;
        locais.push(da_camada);
    }
    let mut falha: Option<String> = None;
    let blocos = locais
        .iter()
        .enumerate()
        .flat_map(|(c, da_camada)| da_camada.iter().enumerate().map(move |(e, l)| (c, e, l)))
        .map_while(|(camada, especialista, local)| {
            if falha.is_some() {
                return None;
            }
            match ler_bloco_especialista(&mut arquivo, &local.porta, &local.cima, &local.baixo) {
                Ok(bloco) => Some((camada as u16, especialista as u16, bloco)),
                Err(e) => {
                    falha = Some(format!("camada {camada}, especialista {especialista}: {e}"));
                    None
                }
            }
        });
    let manifesto = armario::gravar(&opcoes.saida, FORMATO, blocos, ALINHAMENTO)
        .map_err(|e| format!("gravar {}: {e}", nome_arquivo(&opcoes.saida)))?;
    if let Some(e) = falha {
        return Err(format!(
            "armário {} ficou incompleto ({} partes): {e}",
            nome_arquivo(&opcoes.saida),
            manifesto.partes.len()
        ));
    }
    let decorrido = inicio.elapsed();
    let mb = manifesto.tamanho_arquivo as f64 / 1_048_576.0;
    let segundos = decorrido.as_secs_f64();
    let mb_s = if segundos > 0.0 { mb / segundos } else { 0.0 };
    println!(
        "gravado {}: {} partes, {mb:.2} MB, {segundos:.3} s, {mb_s:.2} MB/s",
        nome_arquivo(&opcoes.saida),
        manifesto.partes.len()
    );
    Ok(manifesto)
}

fn conferir(opcoes: &Opcoes) -> Result<(), String> {
    let inicio_tudo = Instant::now();
    armario::conferir_tudo(&opcoes.saida)
        .map_err(|e| format!("conferir_tudo {}: {e}", nome_arquivo(&opcoes.saida)))?;
    let tempo_tudo = inicio_tudo.elapsed();

    let mut leitor = abrir_leitor(&opcoes.modelo)?;
    let config = config_de(&mut leitor)?;
    let mut armario = armario::abrir(&opcoes.saida)
        .map_err(|e| format!("abrir {}: {e}", nome_arquivo(&opcoes.saida)))?;
    let manifesto = armario.manifesto().clone();
    let total = manifesto.partes.len();
    if total == 0 {
        return Err(format!(
            "armário {} sem partes",
            nome_arquivo(&opcoes.saida)
        ));
    }

    let k = opcoes.amostras.min(total);
    let indices = amostras(total, k);
    let mut arquivo = File::open(&opcoes.modelo)
        .map_err(|e| format!("abrir {}: {e}", nome_arquivo(&opcoes.modelo)))?;

    let mut tempo_armario = Duration::ZERO;
    let mut tempo_gguf = Duration::ZERO;
    for (pos, &indice) in indices.iter().enumerate() {
        let parte = &manifesto.partes[indice];
        let camada = parte.camada;
        let especialista = parte.especialista;
        let locais = locais_dos_especialistas(&mut leitor, &config, camada as usize)
            .map_err(|e| format!("camada {camada}: {e:?}"))?;
        let local = locais.get(especialista as usize).ok_or_else(|| {
            format!("camada {camada}, especialista {especialista}: fora da lista")
        })?;
        // Ordem alternada, para nenhum dos dois ganhar sempre o cache do sistema.
        let mut ler_armario = || -> Result<Vec<u8>, String> {
            let inicio = Instant::now();
            let bytes = armario
                .ler(camada, especialista)
                .map_err(|e| format!("ler camada {camada}, especialista {especialista}: {e}"))?;
            tempo_armario += inicio.elapsed();
            Ok(bytes)
        };
        let mut ler_gguf = || -> Result<Vec<u8>, String> {
            let inicio = Instant::now();
            let bytes =
                ler_bloco_especialista(&mut arquivo, &local.porta, &local.cima, &local.baixo)
                    .map_err(|e| format!("camada {camada}, especialista {especialista}: {e}"))?;
            tempo_gguf += inicio.elapsed();
            Ok(bytes)
        };
        let (do_armario, do_gguf) = if pos % 2 == 0 {
            let a = ler_armario()?;
            (a, ler_gguf()?)
        } else {
            let g = ler_gguf()?;
            (ler_armario()?, g)
        };

        if do_armario != do_gguf {
            return Err(format!(
                "camada {camada}, especialista {especialista}: bytes diferentes entre armário e GGUF"
            ));
        }
    }

    let ms_armario = tempo_armario.as_secs_f64() * 1000.0 / indices.len() as f64;
    let ms_gguf = tempo_gguf.as_secs_f64() * 1000.0 / indices.len() as f64;
    println!(
        "conferir_tudo {}: {:.3} s",
        nome_arquivo(&opcoes.saida),
        tempo_tudo.as_secs_f64()
    );
    println!(
        "amostras: {k} de {total} partes; armário {ms_armario:.3} ms/especialista, GGUF {ms_gguf:.3} ms/especialista"
    );
    println!("OK conferir: {} partes, {k} amostras iguais", total);
    Ok(())
}

fn interromper(opcoes: &Opcoes) -> Result<(), String> {
    let apos_ms = opcoes
        .apos_ms
        .ok_or_else(|| "interromper exige --apos-ms T".to_string())?;

    let mut leitor = abrir_leitor(&opcoes.modelo)?;
    let config = config_de(&mut leitor)?;
    let _ = camadas_alvo(&config, opcoes)?;

    let antes = fs::metadata(&opcoes.saida)
        .map_err(|e| format!("ler metadados de {}: {e}", nome_arquivo(&opcoes.saida)))?
        .modified()
        .map_err(|e| format!("horário de {}: {e}", nome_arquivo(&opcoes.saida)))?;

    let exe = env::current_exe().map_err(|e| format!("executável atual: {e}"))?;
    let mut args: Vec<String> = vec!["gravar".to_string()];
    args.push("--modelo".to_string());
    args.push(opcoes.modelo.to_string_lossy().into_owned());
    args.push("--saida".to_string());
    args.push(opcoes.saida.to_string_lossy().into_owned());
    if let Some(n) = opcoes.camadas {
        args.push("--camadas".to_string());
        args.push(n.to_string());
    }

    let mut filho = Command::new(exe)
        .args(&args)
        .spawn()
        .map_err(|e| format!("disparar gravar: {e}"))?;
    std::thread::sleep(Duration::from_millis(apos_ms));
    let ja_terminou = matches!(filho.try_wait(), Ok(Some(_)));
    let _ = filho.kill();
    let _ = filho.wait();
    if ja_terminou {
        println!("aviso: a gravação terminou antes de {apos_ms} ms; nada foi interrompido");
    }

    let depois = fs::metadata(&opcoes.saida)
        .map_err(|e| format!("ler metadados de {}: {e}", nome_arquivo(&opcoes.saida)))?
        .modified()
        .map_err(|e| format!("horário de {}: {e}", nome_arquivo(&opcoes.saida)))?;
    let novo = depois != antes;

    match armario::conferir_tudo(&opcoes.saida) {
        Ok(()) => {
            let apagados = armario::limpar_sobras(&opcoes.saida)
                .map_err(|e| format!("limpar sobras de {}: {e}", nome_arquivo(&opcoes.saida)))?;
            println!(
                "OK interromper após {apos_ms} ms: armário íntegro ({}), {apagados} temporários apagados",
                if novo { "novo" } else { "antigo" }
            );
            Ok(())
        }
        Err(e) => {
            let _ = armario::limpar_sobras(&opcoes.saida);
            Err(format!("FALHOU interromper após {apos_ms} ms: {e}"))
        }
    }
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let resultado = (|| -> Result<(), String> {
        let (comando, opcoes) = parse_args(&args)?;
        match comando.as_str() {
            "gravar" => {
                let apagados = armario::limpar_sobras(&opcoes.saida).map_err(|e| {
                    format!("limpar sobras de {}: {e}", nome_arquivo(&opcoes.saida))
                })?;
                println!(
                    "limpar_sobras {}: {apagados} temporários apagados",
                    nome_arquivo(&opcoes.saida)
                );
                let _ = gravar_armario(&opcoes)?;
                Ok(())
            }
            "conferir" => conferir(&opcoes),
            "interromper" => interromper(&opcoes),
            _ => Err(erro_uso()),
        }
    })();
    if let Err(e) = resultado {
        eprintln!("erro: {e}");
        process::exit(1);
    }
}

fn amostras(total: usize, k: usize) -> Vec<usize> {
    if total == 0 || k == 0 {
        return Vec::new();
    }
    let k = k.min(total);
    let mut vistos: Vec<bool> = vec![false; total];
    let mut resultado: Vec<usize> = Vec::with_capacity(k);
    let mut i: usize = 0;
    while resultado.len() < k {
        // Espalhado; se cair num já visto, anda até o próximo livre (sempre há um).
        let mut indice = i.wrapping_mul(7919) % total;
        while vistos[indice] {
            indice = (indice + 1) % total;
        }
        vistos[indice] = true;
        resultado.push(indice);
        i += 1;
    }
    resultado
}

#[cfg(test)]
mod testes {
    use super::amostras;

    #[test]
    fn amostras_distintas_dentro_do_intervalo() {
        let r = amostras(100, 10);
        assert_eq!(r.len(), 10);
        let mut vistos = std::collections::HashSet::new();
        for &x in &r {
            assert!(x < 100);
            assert!(vistos.insert(x));
        }
    }

    #[test]
    fn amostras_limita_a_total() {
        let r = amostras(3, 10);
        assert_eq!(r.len(), 3);
        assert_eq!(
            r.iter()
                .copied()
                .collect::<std::collections::HashSet<_>>()
                .len(),
            3
        );
    }

    #[test]
    fn amostras_vazia_quando_total_zero() {
        assert!(amostras(0, 5).is_empty());
        assert!(amostras(5, 0).is_empty());
    }
}
