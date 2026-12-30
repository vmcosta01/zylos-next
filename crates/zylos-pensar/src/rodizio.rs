//! Rodízio de chaves por provedor (item 56.9 do plano).
//!
//! Cada provedor tem uma chave principal (`nome_chave` da ficha) e até 8 reservas
//! (`{nome}_2` .. `{nome}_9`). Quando uma bate no limite do provedor, o zylos passa
//! à próxima livre. A impressão é um hash em memória do processo (só vive enquanto
//! o processo roda), nunca é impresso em log.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, SystemTime};

use crate::chaves::Segredo;

/// Quantidade máxima de chaves por provedor (principal + 8 reservas).
pub const MAX_CHAVES: usize = 9;
/// Espera inicial quando não vem pedida pelo provedor.
pub const ESPERA_INICIAL: Duration = Duration::from_secs(30);
/// Teto da espera crescente.
pub const ESPERA_MAXIMA: Duration = Duration::from_secs(3600);

/// Monta o nome da reserva: `{nome}_{i}` para `i` em 2..=MAX_CHAVES.
pub fn nome_extra(nome_chave: &str, i: usize) -> String {
    format!("{nome_chave}_{i}")
}

/// Hash do valor do segredo, só para indexar em memória.
pub fn impressao(chave: &Segredo) -> u64 {
    let mut hasher = DefaultHasher::new();
    chave.expor().hash(&mut hasher);
    hasher.finish()
}

static GLOBAL: OnceLock<Rodizio> = OnceLock::new();

/// Instância única do rodízio.
pub fn global() -> &'static Rodizio {
    GLOBAL.get_or_init(Rodizio::default)
}

/// Estado interno de uma chave: até quando está em espera e quantos limites seguidos.
#[derive(Debug, Clone)]
struct Estado {
    ate: SystemTime,
    seguidas: u32,
}

/// Rodízio de chaves: guarda quais estão em espera e até quando.
#[derive(Default)]
pub struct Rodizio {
    estados: Mutex<HashMap<u64, Estado>>,
}

impl Rodizio {
    /// Índice da primeira chave (na ordem dada) que não está em espera em `agora`.
    /// Todas em espera → `Err` com o momento em que a primeira volta.
    pub fn escolher(&self, impressoes: &[u64], agora: SystemTime) -> Result<usize, SystemTime> {
        let estados = self.estados.lock().unwrap_or_else(|e| e.into_inner());
        let em_espera = |imp: &u64| estados.get(imp).map(|e| e.ate).filter(|ate| *ate > agora);
        if let Some(i) = impressoes.iter().position(|imp| em_espera(imp).is_none()) {
            return Ok(i);
        }
        Err(impressoes
            .iter()
            .filter_map(em_espera)
            .min()
            .unwrap_or(agora))
    }

    /// Marca limite na chave: usa `pedida` se veio, senão cresce por chave
    /// (30s → 60s → 120s...) até o teto de 1h. Devolve até quando fica em espera.
    /// `pedida` de zero é como não vir: a chave recusada não pode seguir sendo a da vez (273).
    pub fn marcar_limite(
        &self,
        impressao: u64,
        pedida: Option<Duration>,
        agora: SystemTime,
    ) -> SystemTime {
        let mut estados = self.estados.lock().unwrap_or_else(|e| e.into_inner());
        let estado = estados.entry(impressao).or_insert(Estado {
            ate: agora,
            seguidas: 0,
        });
        let espera = match pedida.filter(|d| !d.is_zero()) {
            Some(d) => d,
            None => {
                estado.seguidas = estado.seguidas.saturating_add(1);
                let vezes = 2u32.saturating_pow(estado.seguidas - 1);
                ESPERA_INICIAL.saturating_mul(vezes).min(ESPERA_MAXIMA)
            }
        };
        estado.ate = agora + espera;
        estado.ate
    }

    /// Deu certo: zera a contagem de limites seguidos da chave.
    pub fn marcar_ok(&self, impressao: u64) {
        let mut estados = self.estados.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(estado) = estados.get_mut(&impressao) {
            estado.seguidas = 0;
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn agora() -> SystemTime {
        SystemTime::now()
    }

    fn segredo(valor: &str) -> Segredo {
        Segredo::de_fora(valor)
    }

    #[test]
    fn escolhe_a_primeira_livre() {
        let r = Rodizio::default();
        let impressoes = vec![
            impressao(&segredo("a")),
            impressao(&segredo("b")),
            impressao(&segredo("c")),
        ];
        assert_eq!(r.escolher(&impressoes, agora()).unwrap(), 0);
    }

    #[test]
    fn limite_na_primeira_passa_para_a_segunda() {
        let r = Rodizio::default();
        let impressoes = vec![impressao(&segredo("a")), impressao(&segredo("b"))];
        let t = agora();
        r.marcar_limite(impressoes[0], None, t);
        assert_eq!(r.escolher(&impressoes, t).unwrap(), 1);
    }

    #[test]
    fn todas_em_espera_devolve_err_com_o_menor_ate() {
        let r = Rodizio::default();
        let impressoes = vec![impressao(&segredo("a")), impressao(&segredo("b"))];
        let t = agora();
        r.marcar_limite(impressoes[0], Some(Duration::from_secs(60)), t);
        r.marcar_limite(impressoes[1], Some(Duration::from_secs(30)), t);
        let err = r.escolher(&impressoes, t).unwrap_err();
        assert_eq!(err, t + Duration::from_secs(30));
    }

    #[test]
    fn espera_pedida_vence_a_crescente() {
        let r = Rodizio::default();
        let imp = impressao(&segredo("x"));
        let t = agora();
        let ate = r.marcar_limite(imp, Some(Duration::from_secs(100)), t);
        assert_eq!(ate, t + Duration::from_secs(100));
    }

    /// Defeito 273: "espere zero segundos" deixava a chave recusada como a da vez.
    #[test]
    fn espera_zero_vale_como_nao_vir() {
        let r = Rodizio::default();
        let impressoes = vec![impressao(&segredo("a")), impressao(&segredo("b"))];
        let t = agora();
        let ate = r.marcar_limite(impressoes[0], Some(Duration::ZERO), t);
        assert_eq!(ate, t + ESPERA_INICIAL);
        assert_eq!(r.escolher(&impressoes, t).unwrap(), 1);
    }

    #[test]
    fn crescente_dobra_a_cada_limite_seguido() {
        let r = Rodizio::default();
        let imp = impressao(&segredo("x"));
        let mut t = agora();
        let ate1 = r.marcar_limite(imp, None, t);
        assert_eq!(ate1, t + ESPERA_INICIAL);
        t = ate1;
        let ate2 = r.marcar_limite(imp, None, t);
        assert_eq!(ate2, t + ESPERA_INICIAL * 2);
        t = ate2;
        let ate3 = r.marcar_limite(imp, None, t);
        assert_eq!(ate3, t + ESPERA_INICIAL * 4);
    }

    #[test]
    fn marcar_ok_zera_a_contagem() {
        let r = Rodizio::default();
        let imp = impressao(&segredo("x"));
        let mut t = agora();
        r.marcar_limite(imp, None, t);
        t += ESPERA_INICIAL;
        r.marcar_limite(imp, None, t);
        t += ESPERA_INICIAL * 2;
        r.marcar_ok(imp);
        let ate = r.marcar_limite(imp, None, t);
        assert_eq!(ate, t + ESPERA_INICIAL);
    }

    #[test]
    fn teto_de_uma_hora() {
        let r = Rodizio::default();
        let imp = impressao(&segredo("x"));
        let mut t = agora();
        for _ in 0..20 {
            t = r.marcar_limite(imp, None, t);
        }
        let ate = r.marcar_limite(imp, None, t);
        assert_eq!(ate, t + ESPERA_MAXIMA);
    }

    #[test]
    fn depois_do_ate_a_chave_volta() {
        let r = Rodizio::default();
        let impressoes = vec![impressao(&segredo("a"))];
        let t = agora();
        r.marcar_limite(impressoes[0], Some(Duration::from_secs(10)), t);
        assert!(r.escolher(&impressoes, t).is_err());
        assert_eq!(
            r.escolher(&impressoes, t + Duration::from_secs(11))
                .unwrap(),
            0
        );
    }
}
