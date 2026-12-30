//! Os índices guardados na memória: quem monta, quem mantém em dia e quem joga fora.

use super::indice::{Indice, PorId};
use super::ntfs::{abrir_pasta, abrir_pasta_por_id, id_da_pasta, listar_com_id, Volume};
use super::usn::aplicar;
use super::{Busca, ErroBusca, Procura};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

const ESPERA_PELO_INDICE: Duration = Duration::from_secs(20);
const ENTRE_CONFERIDAS: Duration = Duration::from_millis(50);
const VIDA_SEM_USO: Duration = Duration::from_secs(600);

/// O volume e, quando o índice é só de uma pasta, o id dela.
type Chave = (String, Option<u64>);

static GUARDADOS: Mutex<Option<HashMap<Chave, Arc<Guardado>>>> = Mutex::new(None);

struct Guardado {
    volume: Volume,
    /// A pasta do índice, quando ele não é do disco inteiro.
    pasta: Option<u64>,
    estado: Mutex<Estado>,
    terminou: Condvar,
}

struct Estado {
    indice: Indice,
    fase: Fase,
    diario: u64,
    /// Até onde do diário o índice está em dia.
    posicao: i64,
    ultimo_uso: Instant,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fase {
    Montando,
    Pronto,
    Falhou,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Situacao {
    EmDia,
    Refazer,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Montar {
    SeFaltar,
    /// Só serve um índice que já está pronto.
    Nao,
}

fn travar<T>(trava: &Mutex<T>) -> MutexGuard<'_, T> {
    trava.lock().unwrap_or_else(PoisonError::into_inner)
}

/// `None` quando não dá para usar um índice aqui: quem chamou anda pelas pastas.
pub(super) fn achar(
    base: &Path,
    procura: &Procura,
    teto: usize,
    parar: &dyn Fn() -> bool,
    montar: Montar,
    tentar_administrador: bool,
) -> Result<Option<Busca>, ErroBusca> {
    if montar == Montar::Nao && travar(&GUARDADOS).as_ref().is_none_or(HashMap::is_empty) {
        return Ok(None);
    }
    // Um índice que se perdeu do diário é refeito uma vez.
    for _ in 0..2 {
        let volume = match Volume::da_pasta(base, tentar_administrador) {
            Ok(Some(volume)) => volume,
            Ok(None) => return Ok(None),
            Err(erro) => {
                tracing::debug!(%erro, "busca de arquivos sem índice");
                return Ok(None);
            }
        };
        let id_base = id_da_pasta(base)?;
        let Some(guardado) = obter(volume, base, id_base, montar) else {
            return Ok(None);
        };
        if montar == Montar::Nao && travar(&guardado.estado).fase == Fase::Montando {
            return Ok(None);
        }
        let mut estado = esperar(&guardado, parar)?;
        estado.ultimo_uso = Instant::now();
        let em_dia = match estado.fase {
            Fase::Falhou => return Ok(None),
            Fase::Montando => false,
            Fase::Pronto => match por_em_dia(&guardado, &mut estado, base, parar)? {
                Situacao::EmDia => true,
                Situacao::Refazer => {
                    drop(estado);
                    tirar(&guardado);
                    continue;
                }
            },
        };
        let (mut achados, mut total) = estado.indice.buscar(id_base, procura, teto);
        drop(estado);
        // O arquivo pode ter sumido neste instante.
        let citados = achados.len();
        achados.retain(|achado| base.join(&achado.caminho).symlink_metadata().is_ok());
        total -= citados - achados.len();
        return Ok(Some(Busca {
            achados,
            total,
            completa: em_dia,
        }));
    }
    Ok(None)
}

fn obter(volume: Volume, base: &Path, id_base: u64, montar: Montar) -> Option<Arc<Guardado>> {
    let pasta = (!volume.administrador()).then_some(id_base);
    let chave = (volume.nome().to_owned(), pasta);
    let mut guardados = travar(&GUARDADOS);
    let guardados = guardados.get_or_insert_default();
    if let Some(guardado) = guardados.get(&chave) {
        return Some(Arc::clone(guardado));
    }
    if montar == Montar::Nao {
        return None;
    }
    let guardado = Arc::new(Guardado {
        volume,
        pasta,
        estado: Mutex::new(Estado {
            indice: Indice::default(),
            fase: Fase::Montando,
            diario: 0,
            posicao: 0,
            ultimo_uso: Instant::now(),
        }),
        terminou: Condvar::new(),
    });
    let da_thread = Arc::clone(&guardado);
    let base = base.to_owned();
    std::thread::Builder::new()
        .name("indice-de-arquivos".to_owned())
        .spawn(move || cuidar(&da_thread, base))
        .ok()?;
    guardados.insert(chave, Arc::clone(&guardado));
    Some(guardado)
}

fn esta_guardado(guardado: &Arc<Guardado>) -> bool {
    travar(&GUARDADOS)
        .iter()
        .flat_map(HashMap::values)
        .any(|outro| Arc::ptr_eq(outro, guardado))
}

fn tirar(guardado: &Arc<Guardado>) {
    if let Some(guardados) = travar(&GUARDADOS).as_mut() {
        guardados.retain(|_, outro| !Arc::ptr_eq(outro, guardado));
    }
}

/// A vida de um índice, na thread dele: monta, e depois espera ficar sem uso para jogar fora.
fn cuidar(guardado: &Arc<Guardado>, base: PathBuf) {
    let montado = preencher(guardado, base);
    let mut estado = travar(&guardado.estado);
    estado.fase = match montado {
        Ok(()) => Fase::Pronto,
        Err(erro) => {
            tracing::debug!(%erro, "não deu para montar o índice de arquivos");
            Fase::Falhou
        }
    };
    let falhou = estado.fase == Fase::Falhou;
    drop(estado);
    guardado.terminou.notify_all();
    while !falhou
        && esta_guardado(guardado)
        && travar(&guardado.estado).ultimo_uso.elapsed() < VIDA_SEM_USO
    {
        std::thread::sleep(Duration::from_secs(60));
    }
    tirar(guardado);
}

/// Solta a trava entre um bloco e outro, para quem cansou de esperar buscar no que já há.
fn preencher(guardado: &Guardado, base: PathBuf) -> std::io::Result<()> {
    // Antes de começar: o que mudar durante a leitura vem depois, pelo diário.
    let (diario, posicao) = guardado.volume.diario()?;
    {
        let mut estado = travar(&guardado.estado);
        estado.diario = diario;
        estado.posicao = posicao;
    }
    let Some(id_base) = guardado.pasta else {
        return guardado.volume.enumerar(|registros| {
            let mut estado = travar(&guardado.estado);
            for r in registros {
                estado.indice.por(r.id, r.pai, &r.nome, r.pasta);
            }
        });
    };
    let mut fila = vec![(base, id_base)];
    while let Some((pasta, id)) = fila.pop() {
        let itens = match abrir_pasta(&pasta).and_then(|aberta| listar_com_id(&aberta)) {
            Ok(itens) => itens,
            Err(erro) if id == id_base => return Err(erro),
            // Pasta sem permissão de leitura, ou que acabou de sumir.
            Err(_) => continue,
        };
        let mut estado = travar(&guardado.estado);
        for item in itens {
            estado.indice.por(item.id, id, &item.nome, item.pasta);
            if item.pasta && !item.link {
                fila.push((pasta.join(&item.nome), item.id));
            }
        }
    }
    Ok(())
}

/// Volta quando a montagem termina ou quando o tempo de espera acaba.
fn esperar<'g>(
    guardado: &'g Guardado,
    parar: &dyn Fn() -> bool,
) -> Result<MutexGuard<'g, Estado>, ErroBusca> {
    let comeco = Instant::now();
    let mut estado = travar(&guardado.estado);
    while estado.fase == Fase::Montando && comeco.elapsed() < ESPERA_PELO_INDICE {
        if parar() {
            return Err(ErroBusca::Cancelada);
        }
        (estado, _) = guardado
            .terminou
            .wait_timeout(estado, ENTRE_CONFERIDAS)
            .unwrap_or_else(PoisonError::into_inner);
    }
    Ok(estado)
}

fn por_em_dia(
    guardado: &Guardado,
    estado: &mut Estado,
    base: &Path,
    parar: &dyn Fn() -> bool,
) -> Result<Situacao, ErroBusca> {
    let Ok((diario, fim)) = guardado.volume.diario() else {
        return Ok(Situacao::Refazer);
    };
    if diario != estado.diario {
        return Ok(Situacao::Refazer);
    }
    let mut posicao = estado.posicao;
    let mut mudaram = HashSet::new();
    while posicao < fim {
        if parar() {
            return Err(ErroBusca::Cancelada);
        }
        // Erro aqui é, quase sempre, o Windows já ter apagado o pedaço do diário que faltava ler.
        let Ok((proxima, registros)) = guardado.volume.mudancas(diario, posicao) else {
            return Ok(Situacao::Refazer);
        };
        if proxima <= posicao {
            return Ok(Situacao::Refazer);
        }
        posicao = proxima;
        if guardado.pasta.is_some() {
            mudaram.extend(registros.iter().map(|registro| registro.pai));
        } else {
            for registro in &registros {
                aplicar(&mut estado.indice, registro);
            }
            estado.posicao = posicao;
        }
    }
    if let Some(id_base) = guardado.pasta {
        mudaram.retain(|&id| id == id_base || estado.indice.conhece(id));
        ler_de_novo(&mut estado.indice, base, mudaram, parar)?;
        estado.posicao = posicao;
    }
    Ok(Situacao::EmDia)
}

/// Lê de novo as pastas que mudaram, e tudo o que há nas que entraram. O índice só muda no fim:
/// quem cancela no meio deixa tudo para a próxima busca.
fn ler_de_novo(
    indice: &mut Indice,
    base: &Path,
    mudaram: HashSet<u64>,
    parar: &dyn Fn() -> bool,
) -> Result<(), ErroBusca> {
    if mudaram.is_empty() {
        return Ok(());
    }
    let vizinha = abrir_pasta(base)?;
    let mut lidas = PorId::default();
    let mut fila = Vec::from_iter(mudaram);
    while let Some(id) = fila.pop() {
        if parar() {
            return Err(ErroBusca::Cancelada);
        }
        if lidas.contains_key(&id) {
            continue;
        }
        // Se a pasta sumiu, a lista da mãe dela já conta isso.
        let Ok(itens) = abrir_pasta_por_id(&vizinha, id).and_then(|aberta| listar_com_id(&aberta))
        else {
            continue;
        };
        let novas = itens
            .iter()
            .filter(|item| item.pasta && !item.link && !indice.conhece(item.id));
        fila.extend(novas.map(|item| item.id));
        lidas.insert(id, itens);
    }
    indice.trocar_conteudo(&lidas);
    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::fs;

    /// Os caminhos achados pelo índice, montado se faltar, em ordem alfabética.
    fn achados(base: &Path, texto: &str, administrador: bool) -> Vec<String> {
        let procura = Procura::nova(texto).unwrap();
        let comeco = Instant::now();
        let busca = loop {
            let busca = achar(
                base,
                &procura,
                100,
                &|| false,
                Montar::SeFaltar,
                administrador,
            )
            .unwrap()
            .expect("a pasta temporária fica num NTFS com diário");
            // Sem otimização, a tabela de um disco grande passa da espera de uma busca.
            if busca.completa || comeco.elapsed() > Duration::from_secs(180) {
                break busca;
            }
        };
        assert!(busca.completa);
        assert_eq!(busca.total, busca.achados.len());
        let mut caminhos: Vec<_> = busca.achados.into_iter().map(|a| a.caminho).collect();
        caminhos.sort();
        caminhos
    }

    /// O índice nasce na primeira busca; daí em diante, só o diário conta o que mudou.
    fn acompanha_as_mudancas(administrador: bool) {
        let fora = tempfile::tempdir().unwrap();
        let pasta = tempfile::tempdir().unwrap();
        let base = pasta.path();
        fs::create_dir_all(base.join("casos/2026")).unwrap();
        fs::write(base.join("casos/2026/alvo 1.txt"), "").unwrap();
        fs::create_dir(fora.path().join("vinda")).unwrap();
        fs::write(fora.path().join("vinda/alvo 3.txt"), "").unwrap();
        assert_eq!(
            achados(base, "alvo", administrador),
            ["casos/2026/alvo 1.txt"]
        );

        fs::write(base.join("casos/alvo 2.txt"), "").unwrap();
        fs::rename(base.join("casos/2026"), base.join("casos/antigos")).unwrap();
        assert_eq!(
            achados(base, "alvo", administrador),
            ["casos/alvo 2.txt", "casos/antigos/alvo 1.txt"]
        );

        fs::remove_file(base.join("casos/alvo 2.txt")).unwrap();
        fs::rename(
            base.join("casos/antigos/alvo 1.txt"),
            base.join("casos/antigos/outro.txt"),
        )
        .unwrap();
        fs::rename(fora.path().join("vinda"), base.join("vinda")).unwrap();
        assert_eq!(achados(base, "alvo", administrador), ["vinda/alvo 3.txt"]);

        fs::rename(base.join("vinda"), fora.path().join("vinda")).unwrap();
        assert!(achados(base, "alvo", administrador).is_empty());
    }

    #[test]
    fn com_administrador_acompanha_as_mudancas() {
        acompanha_as_mudancas(true);
    }

    #[test]
    fn sem_administrador_acompanha_as_mudancas() {
        acompanha_as_mudancas(false);
    }

    /// Mostra só contagens e tempos: os nomes dos arquivos não saem daqui.
    #[test]
    #[ignore = "medida numa pasta de verdade: diga qual em ZYLOS_MEDIR_PASTA"]
    fn medir_numa_pasta_de_verdade() {
        let base = PathBuf::from(std::env::var_os("ZYLOS_MEDIR_PASTA").unwrap());
        for administrador in [false, true] {
            let buscar = |texto: &str| {
                let procura = Procura::nova(texto).unwrap();
                let comeco = Instant::now();
                let busca = achar(
                    &base,
                    &procura,
                    200,
                    &|| false,
                    Montar::SeFaltar,
                    administrador,
                )
                .unwrap()
                .expect("sem índice nesta pasta");
                (comeco.elapsed(), busca)
            };
            let (primeira, mut busca) = buscar("?");
            while !busca.completa {
                (_, busca) = buscar("?");
            }
            let todos = buscar("?*").1.total;
            println!("tentar administrador {administrador}: {todos} itens, primeira {primeira:?}");
            let mut todos = Vec::new();
            for texto in [
                "a",
                "*.txt",
                "relatorio",
                "nada disso existe",
                "copia final",
            ] {
                let mut tempos: Vec<_> = (0..40).map(|_| buscar(texto).0).collect();
                tempos.sort_unstable();
                println!("  {texto}: p50 {:?}, p95 {:?}", tempos[20], tempos[38]);
                todos.extend(tempos);
            }
            todos.sort_unstable();
            println!(
                "  as 200 buscas: p50 {:?}, p95 {:?}",
                todos[100], todos[190]
            );
            travar(&GUARDADOS).take();
        }
    }
}
