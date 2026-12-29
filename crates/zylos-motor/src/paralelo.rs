//! Divide contas independentes entre linhas de execução, sem mudar resultado (81.7).

use std::num::NonZeroUsize;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread;

use crate::passada::ErroPassada;

/// Quantas linhas de execução a máquina oferece (1 se o sistema não souber dizer).
pub fn tarefas_da_maquina() -> usize {
    thread::available_parallelism().map_or(1, NonZeroUsize::get)
}

/// Espera a linha terminar e repassa o pânico dela, se houve.
fn juntar<T>(linha: thread::ScopedJoinHandle<'_, T>) -> T {
    linha
        .join()
        .unwrap_or_else(|panico| std::panic::resume_unwind(panico))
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
    let mut partes = itens.chunks(itens.len().div_ceil(linhas));
    let primeira = partes.next().unwrap_or_default();
    thread::scope(|escopo| {
        let outras: Vec<_> = partes
            .map(|parte| escopo.spawn(|| conferida(parte)))
            .collect();
        // Quem chamou também trabalha.
        let mut saidas = conferida(primeira)?;
        for linha in outras {
            saidas.extend(juntar(linha)?);
        }
        Ok(saidas)
    })
}

/// Calcula `f(i)` para `i` em `0..n`, com até `tarefas` linhas de execução; cada uma pega
/// o próximo `i` livre. As saídas vêm na ordem de `i`. Depois de um erro, ninguém pega
/// índice novo.
pub fn por_indice<S, F>(n: usize, tarefas: usize, f: F) -> Result<Vec<S>, ErroPassada>
where
    S: Send,
    F: Fn(usize) -> Result<S, ErroPassada> + Sync,
{
    let linhas = tarefas.clamp(1, n.max(1));
    if linhas == 1 {
        return (0..n).map(f).collect();
    }
    let proximo = AtomicUsize::new(0);
    let parar = AtomicBool::new(false);
    let trabalhar = || -> Result<Vec<(usize, S)>, ErroPassada> {
        let mut feitas = Vec::new();
        while !parar.load(Ordering::Relaxed) {
            let i = proximo.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                break;
            }
            let saida = f(i).inspect_err(|_| parar.store(true, Ordering::Relaxed))?;
            feitas.push((i, saida));
        }
        Ok(feitas)
    };
    let mut feitas = thread::scope(|escopo| {
        let outras: Vec<_> = (1..linhas).map(|_| escopo.spawn(trabalhar)).collect();
        let mut feitas = trabalhar()?;
        for linha in outras {
            feitas.extend(juntar(linha)?);
        }
        Ok::<_, ErroPassada>(feitas)
    })?;
    feitas.sort_unstable_by_key(|&(i, _)| i);
    Ok(feitas.into_iter().map(|(_, saida)| saida).collect())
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
    let trabalhar = &trabalhar;
    let mut partes = dados.chunks_mut(por_linha * largura).enumerate();
    let primeira = partes.next();
    thread::scope(|escopo| {
        let outras: Vec<_> = partes
            .map(|parte| escopo.spawn(move || trabalhar(parte)))
            .collect();
        let mut saidas = primeira.map(trabalhar).unwrap_or_default();
        for linha in outras {
            saidas.extend(juntar(linha));
        }
        saidas
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;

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
