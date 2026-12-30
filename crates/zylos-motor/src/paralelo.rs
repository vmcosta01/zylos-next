//! Divide contas independentes entre linhas de execução, sem mudar resultado (81.7).

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::thread;

use crate::equipe;
use crate::passada::ErroPassada;

/// Quantas linhas de execução usar: uma por núcleo físico (1 se o sistema não souber dizer).
///
/// Duas no mesmo núcleo disputam a mesma conta: num i5 de 8 núcleos e 12 linhas, escrever com
/// 12 foi de 7% a 14% mais lento que com 8.
pub fn tarefas_da_maquina() -> usize {
    static QUANTAS: OnceLock<usize> = OnceLock::new();
    *QUANTAS.get_or_init(|| {
        let linhas = thread::available_parallelism().map_or(1, NonZeroUsize::get);
        sysinfo::System::physical_core_count().map_or(linhas, |n| n.clamp(1, linhas))
    })
}

/// Aplica `f` a partes seguidas de `itens`, com até `tarefas` linhas de execução, e junta
/// as saídas na ordem. `f` tem de devolver uma saída por item da parte.
pub fn em_partes<T, S, F>(itens: &[T], tarefas: usize, f: F) -> Result<Vec<S>, ErroPassada>
where
    T: Sync,
    S: Send,
    F: Fn(&[T]) -> Result<Vec<S>, ErroPassada> + Sync,
{
    let conferida = |parte: &[T]| {
        let saidas = f(parte)?;
        if saidas.len() != parte.len() {
            return Err(ErroPassada::Tamanho {
                esperado: parte.len(),
                recebido: saidas.len(),
            });
        }
        Ok(saidas)
    };
    let linhas = tarefas.clamp(1, itens.len().max(1));
    if linhas == 1 {
        return conferida(itens);
    }
    let partes: Vec<&[T]> = itens.chunks(itens.len().div_ceil(linhas)).collect();
    let mut saidas = Vec::with_capacity(itens.len());
    for parte in equipe::cada(partes.len(), linhas, |i| conferida(partes[i])) {
        saidas.extend(parte?);
    }
    Ok(saidas)
}

/// Calcula `f(i)` para `i` em `0..n`, com até `tarefas` linhas de execução; cada uma pega
/// o próximo `i` livre. As saídas vêm na ordem de `i`. Depois de um erro, ninguém pega
/// índice novo.
pub fn por_indice<S, F>(n: usize, tarefas: usize, f: F) -> Result<Vec<S>, ErroPassada>
where
    S: Send,
    F: Fn(usize) -> Result<S, ErroPassada> + Sync,
{
    if tarefas.min(n) <= 1 {
        return (0..n).map(f).collect();
    }
    let parar = AtomicBool::new(false);
    let saidas = equipe::cada(n, tarefas, |i| {
        if parar.load(Ordering::Relaxed) {
            return None;
        }
        Some(f(i).inspect_err(|_| parar.store(true, Ordering::Relaxed)))
    });
    // Só há `None` se houve erro, e é o erro que volta.
    let feitas: Vec<S> = saidas.into_iter().flatten().collect::<Result<_, _>>()?;
    Ok(feitas)
}

/// Aplica `f(i, fatia)` a cada fatia de `largura` valores de `dados`, com até `tarefas`
/// linhas de execução, e devolve os resultados na ordem das fatias.
///
/// `largura` zero não tem fatia nenhuma e devolve vazio.
pub fn em_fatias<S, F>(dados: &mut [f32], largura: usize, tarefas: usize, f: F) -> Vec<S>
where
    S: Send,
    F: Fn(usize, &mut [f32]) -> S + Sync,
{
    let fatias = dados.len().checked_div(largura).unwrap_or(0);
    if fatias == 0 {
        return Vec::new();
    }
    let por_linha = fatias.div_ceil(tarefas.clamp(1, fatias));
    let trabalhar = |(l, parte): (usize, &mut [f32])| -> Vec<S> {
        parte
            .chunks_exact_mut(largura)
            .enumerate()
            .map(|(i, fatia)| f(l * por_linha + i, fatia))
            .collect()
    };
    // Cada parte é retirada uma vez, por quem pegou o índice dela.
    let partes: Vec<_> = dados
        .chunks_mut(por_linha * largura)
        .enumerate()
        .map(|parte| Mutex::new(Some(parte)))
        .collect();
    let saidas = equipe::cada(partes.len(), partes.len(), |i| {
        let parte = partes[i]
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        parte.map(trabalhar).unwrap_or_default()
    });
    saidas.into_iter().flatten().collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn erro() -> ErroPassada {
        ErroPassada::Tamanho {
            esperado: 0,
            recebido: 0,
        }
    }

    #[test]
    fn saidas_na_ordem_com_qualquer_numero_de_tarefas() {
        for n in [0usize, 1, 7, 100] {
            let itens: Vec<usize> = (0..n).collect();
            let dobro: Vec<usize> = (0..n).map(|i| 2 * i).collect();
            for tarefas in [0, 1, 2, 3, 8] {
                let partes = em_partes(&itens, tarefas, |p| Ok(p.iter().map(|i| 2 * i).collect()));
                assert_eq!(partes.unwrap(), dobro, "{n} itens, {tarefas} tarefas");
                let indices = por_indice(n, tarefas, |i| Ok(2 * i));
                assert_eq!(indices.unwrap(), dobro, "{n} itens, {tarefas} tarefas");
            }
        }
    }

    #[test]
    fn erro_e_saida_de_tamanho_errado_sao_devolvidos() {
        let itens: Vec<usize> = (0..10).collect();
        for tarefas in [1, 4] {
            let com_erro = em_partes(&itens, tarefas, |p| {
                if p.contains(&9) {
                    return Err(erro());
                }
                Ok(p.to_vec())
            });
            assert!(com_erro.is_err());
            assert!(em_partes(&itens, tarefas, |p| Ok(p[1..].to_vec())).is_err());
            let com_erro = por_indice(10, tarefas, |i| if i == 5 { Err(erro()) } else { Ok(i) });
            assert!(com_erro.is_err());
        }
    }

    #[test]
    fn cada_indice_e_calculado_uma_vez() {
        let vistos = Mutex::new(Vec::new());
        por_indice(50, 4, |i| {
            vistos.lock().unwrap().push(i);
            Ok(())
        })
        .unwrap();
        let mut vistos = vistos.into_inner().unwrap();
        vistos.sort_unstable();
        assert_eq!(vistos, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn em_fatias_passa_cada_fatia_uma_vez_na_ordem() {
        for tarefas in [0, 1, 2, 3, 9] {
            let mut dados: Vec<f32> = (0..10).map(|v| v as f32).collect();
            let saidas = em_fatias(&mut dados, 2, tarefas, |i, fatia| {
                fatia[0] += 100.0;
                (i, fatia[1])
            });
            assert_eq!(saidas, [(0, 1.0), (1, 3.0), (2, 5.0), (3, 7.0), (4, 9.0)]);
            assert_eq!(dados[..4], [100.0, 1.0, 102.0, 3.0]);
            assert_eq!(dados[8..], [108.0, 9.0]);
        }
        assert!(em_fatias(&mut [1.0], 0, 2, |i, _| i).is_empty());
    }
}
