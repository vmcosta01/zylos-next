//! Orçamento automático do cache de especialistas: usa a RAM que sobra na máquina.
//!
//! Quanto mais especialistas ficam na RAM, menos o motor lê do SSD a cada palavra. A
//! memória livre muda enquanto a pessoa usa o computador, então uma tarefa a mede de
//! tempos em tempos: o cache cresce quando sobra e encolhe quando outro programa precisa.

use std::sync::Arc;
use std::time::Duration;

use sysinfo::System;

use crate::sob_demanda::ArquivoEspecialistas;

/// De quanto em quanto tempo a memória livre é medida.
const INTERVALO: Duration = Duration::from_millis(500);

/// O cache nunca encolhe abaixo disto: com menos, o motor quase só leria o SSD.
const MINIMO: usize = 512 << 20;

/// Orçamento que deixa `folga` bytes livres na máquina, dado o que o cache ocupa agora e
/// o que está disponível fora dele.
fn orcamento(em_uso: usize, disponivel: usize, folga: usize) -> usize {
    em_uso
        .saturating_add(disponivel)
        .saturating_sub(folga)
        .max(MINIMO)
}

fn ajustar(sistema: &mut System, arquivo: &ArquivoEspecialistas, folga: usize) -> usize {
    sistema.refresh_memory();
    let disponivel = usize::try_from(sistema.available_memory()).unwrap_or(usize::MAX);
    let em_uso = arquivo.estatisticas().bytes_em_uso;
    let novo = orcamento(em_uso, disponivel, folga);
    arquivo.ajustar_orcamento(novo);
    if novo < em_uso {
        devolver_ao_sistema();
    }
    novo
}

/// Devolve à máquina a memória dos especialistas despejados.
///
/// No Linux com glibc, soltar um bloco de ~600 KB só o deixa livre para o próprio
/// processo: sem isto o cache encolhe e a memória livre da máquina continua a mesma.
#[cfg(all(target_os = "linux", target_env = "gnu"))]
#[allow(unsafe_code, reason = "chamada à glibc, sem ponteiros")]
fn devolver_ao_sistema() {
    unsafe extern "C" {
        fn malloc_trim(sobra: usize) -> i32;
    }
    // SAFETY: função da glibc, sem ponteiros, que pode ser chamada de qualquer linha de
    // execução a qualquer momento.
    unsafe { malloc_trim(0) };
}

#[cfg(not(all(target_os = "linux", target_env = "gnu")))]
fn devolver_ao_sistema() {}

/// Ajusta o cache à memória livre, deixando `folga` bytes livres, e segue ajustando numa
/// tarefa até o arquivo ser solto. Devolve o primeiro orçamento, em bytes.
pub fn acompanhar(arquivo: &Arc<ArquivoEspecialistas>, folga: usize) -> std::io::Result<usize> {
    let mut sistema = System::new();
    let primeiro = ajustar(&mut sistema, arquivo, folga);
    let fraco = Arc::downgrade(arquivo);
    std::thread::Builder::new()
        .name("zylos-memoria-livre".into())
        .spawn(move || loop {
            std::thread::sleep(INTERVALO);
            let Some(arquivo) = fraco.upgrade() else {
                break;
            };
            ajustar(&mut sistema, &arquivo, folga);
        })?;
    Ok(primeiro)
}

#[cfg(test)]
mod testes {
    use super::*;

    const GB: usize = 1 << 30;

    #[test]
    fn usa_o_que_sobra_alem_da_folga() {
        assert_eq!(orcamento(0, 9 * GB, 5 * GB), 4 * GB);
        // Cache já cheio e a máquina no ponto: continua igual.
        assert_eq!(orcamento(4 * GB, 5 * GB, 5 * GB), 4 * GB);
    }

    #[test]
    fn encolhe_quando_outro_programa_pega_memoria() {
        assert_eq!(orcamento(4 * GB, 3 * GB, 5 * GB), 2 * GB);
    }

    #[test]
    fn nao_passa_do_minimo_quando_falta_memoria() {
        assert_eq!(orcamento(GB, GB, 5 * GB), 512 << 20);
        assert_eq!(orcamento(0, 0, 5 * GB), 512 << 20);
    }
}
