//! Equipe fixa de linhas de execução para as contas curtas de uma passada (81.7).
//!
//! Uma palavra passa por centenas de contas divididas, muitas mais curtas do que o tempo de
//! criar uma linha de execução. Aqui as linhas são criadas uma vez, giram um pouco à espera
//! da próxima conta e só então dormem.

#![allow(
    unsafe_code,
    reason = "a equipe usa a conta por endereço; `cada` só volta quando ninguém mais a usa"
)]

use std::any::Any;
use std::panic::{catch_unwind, resume_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicPtr, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError, TryLockError};
use std::thread::{self, Thread};
use std::time::{Duration, Instant};

/// Quanto uma linha gira à espera antes de dormir. Cobre os trechos entre duas contas da
/// mesma palavra; entre uma palavra e outra a equipe pode dormir.
const GIRO: Duration = Duration::from_micros(200);

/// Marca de porta fechada em [`Equipe::porta`]; os outros bits contam quem está dentro.
const FECHADA: usize = 1 << (usize::BITS - 1);

/// Uma conta dividida em `n` pedaços; cada linha pega o próximo pedaço livre.
struct Conta<'a> {
    f: &'a (dyn Fn(usize) + Sync),
    n: usize,
    proximo: AtomicUsize,
    panico: Mutex<Option<Box<dyn Any + Send>>>,
}

impl Conta<'_> {
    fn trabalhar(&self) {
        let feito = catch_unwind(AssertUnwindSafe(|| loop {
            let i = self.proximo.fetch_add(1, Ordering::Relaxed);
            if i >= self.n {
                break;
            }
            (self.f)(i);
        }));
        if let Err(panico) = feito {
            // Ninguém pega pedaço novo; quem chamou repassa o pânico.
            self.proximo.store(self.n, Ordering::Relaxed);
            *self.panico.lock().unwrap_or_else(PoisonError::into_inner) = Some(panico);
        }
    }
}

struct Membro {
    linha: Thread,
    /// Muda a cada chamada feita a esta linha.
    chamada: Arc<AtomicUsize>,
}

struct Equipe {
    /// Uma conta por vez.
    vez: Mutex<()>,
    membros: Vec<Membro>,
    conta: AtomicPtr<Conta<'static>>,
    porta: AtomicUsize,
}

/// Espera `pronto` girando até [`GIRO`]; devolve se ficou pronto.
fn girar(pronto: impl Fn() -> bool) -> bool {
    let inicio = Instant::now();
    loop {
        for _ in 0..32 {
            if pronto() {
                return true;
            }
            std::hint::spin_loop();
        }
        if inicio.elapsed() > GIRO {
            return false;
        }
    }
}

impl Equipe {
    /// A equipe do processo, com uma linha a menos que a máquina: quem chama também trabalha.
    fn do_processo() -> &'static Self {
        static EQUIPE: OnceLock<Equipe> = OnceLock::new();
        EQUIPE.get_or_init(|| {
            let membros = (1..crate::paralelo::tarefas_da_maquina())
                .map_while(|i| {
                    let chamada = Arc::new(AtomicUsize::new(0));
                    let minha = Arc::clone(&chamada);
                    // Se o sistema negar uma linha, a equipe fica menor.
                    thread::Builder::new()
                        .name(format!("zylos-equipe-{i}"))
                        .spawn(move || Self::membro(&EQUIPE, &minha))
                        .ok()
                        .map(|linha| Membro {
                            linha: linha.thread().clone(),
                            chamada,
                        })
                })
                .collect();
            Self {
                vez: Mutex::new(()),
                membros,
                conta: AtomicPtr::new(std::ptr::null_mut()),
                porta: AtomicUsize::new(FECHADA),
            }
        })
    }

    /// Vida de uma linha da equipe: espera ser chamada e ajuda na conta da vez.
    fn membro(equipe: &OnceLock<Self>, chamada: &AtomicUsize) {
        let mut vista = 0;
        loop {
            let nova = || chamada.load(Ordering::Acquire) != vista;
            if !girar(nova) {
                while !nova() {
                    thread::park();
                }
            }
            vista = chamada.load(Ordering::Acquire);
            if let Some(equipe) = equipe.get() {
                equipe.ajudar();
            }
        }
    }

    fn ajudar(&self) {
        if self.porta.fetch_add(1, Ordering::AcqRel) & FECHADA == 0 {
            // SAFETY: a porta estava aberta quando entramos. `rodar` só a abre com `conta`
            // apontando para uma conta viva, e não volta antes de fechá-la e de todos os que
            // entraram saírem, então a conta vive até o `fetch_sub` abaixo.
            let conta = unsafe { &*self.conta.load(Ordering::Acquire) };
            conta.trabalhar();
        }
        self.porta.fetch_sub(1, Ordering::Release);
    }

    /// Roda a conta com até `linhas` linhas, contando a de quem chama. `vez` prova que não
    /// há outra conta aberta.
    fn rodar(&self, conta: &Conta<'_>, linhas: usize, _vez: &std::sync::MutexGuard<'_, ()>) {
        let endereco = std::ptr::from_ref(conta).cast::<Conta<'static>>();
        self.conta.store(endereco.cast_mut(), Ordering::Release);
        self.porta.fetch_and(!FECHADA, Ordering::AcqRel);
        for membro in self.membros.iter().take(linhas - 1) {
            membro.chamada.fetch_add(1, Ordering::Release);
            membro.linha.unpark();
        }
        // Não entra em pânico: `trabalhar` guarda o pânico na conta.
        conta.trabalhar();
        // Quem ainda não entrou fica de fora; quem entrou termina o pedaço dele.
        self.porta.fetch_or(FECHADA, Ordering::AcqRel);
        let vazia = || self.porta.load(Ordering::Acquire) == FECHADA;
        if !girar(vazia) {
            while !vazia() {
                thread::yield_now();
            }
        }
    }
}

/// Calcula `f(i)` para `i` em `0..n`, com até `linhas` linhas de execução, e devolve na
/// ordem de `i`. O pânico de `f` chega a quem chamou.
///
/// Com a equipe já ocupada (outra conversa, ou uma conta dentro de outra), usa linhas
/// criadas na hora.
pub fn cada<S: Send>(n: usize, linhas: usize, f: impl Fn(usize) -> S + Sync) -> Vec<S> {
    let linhas = linhas.min(n);
    if linhas <= 1 {
        return (0..n).map(f).collect();
    }
    let saidas: Vec<Mutex<Option<S>>> = (0..n).map(|_| Mutex::new(None)).collect();
    let guardar = |i: usize| {
        let saida = f(i);
        *saidas[i].lock().unwrap_or_else(PoisonError::into_inner) = Some(saida);
    };
    let conta = Conta {
        f: &guardar,
        n,
        proximo: AtomicUsize::new(0),
        panico: Mutex::new(None),
    };
    let equipe = Equipe::do_processo();
    let vez = match equipe.vez.try_lock() {
        Ok(vez) => Some(vez),
        Err(TryLockError::Poisoned(vez)) => Some(vez.into_inner()),
        Err(TryLockError::WouldBlock) => None,
    };
    if let Some(vez) = vez {
        equipe.rodar(&conta, linhas, &vez);
    } else {
        thread::scope(|escopo| {
            for _ in 1..linhas {
                escopo.spawn(|| conta.trabalhar());
            }
            conta.trabalhar();
        });
    }
    let panico = conta.panico.into_inner();
    if let Some(panico) = panico.unwrap_or_else(PoisonError::into_inner) {
        resume_unwind(panico);
    }
    // Sem pânico, todo pedaço foi feito.
    saidas
        .into_iter()
        .filter_map(|s| s.into_inner().unwrap_or_else(PoisonError::into_inner))
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn faz_tudo_uma_vez_e_na_ordem_em_muitas_contas_seguidas() {
        for volta in 0..5000usize {
            let (n, linhas) = (volta % 13, 1 + volta % 9);
            let esperado: Vec<usize> = (0..n).map(|i| i * volta).collect();
            assert_eq!(cada(n, linhas, |i| i * volta), esperado);
        }
    }

    #[test]
    fn conta_dentro_de_conta_e_varios_donos_ao_mesmo_tempo() {
        thread::scope(|s| {
            for dono in 0..4usize {
                s.spawn(move || {
                    for _ in 0..200 {
                        let somas =
                            cada(5, 3, |i| cada(4, 2, |j| i * j + dono).iter().sum::<usize>());
                        let esperado: Vec<usize> = (0..5).map(|i| 6 * i + 4 * dono).collect();
                        assert_eq!(somas, esperado);
                    }
                });
            }
        });
    }

    #[test]
    fn panico_chega_a_quem_chamou_e_a_equipe_continua() {
        for _ in 0..50 {
            let caiu = catch_unwind(|| cada(8, 4, |i| assert_ne!(i, 5, "pedaço cinco")));
            assert!(caiu.is_err());
            assert_eq!(cada(8, 4, |i| i), (0..8).collect::<Vec<_>>());
        }
    }

    #[test]
    fn acorda_depois_de_dormir() {
        for _ in 0..5 {
            thread::sleep(2 * GIRO);
            assert_eq!(cada(6, 6, |i| i + 1), vec![1, 2, 3, 4, 5, 6]);
        }
    }
}
