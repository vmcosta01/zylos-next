//! F71: escolhe o tamanho de lote pela latência medida, ajustando T(b) = A * b^(-alfa) e parando no plateau.
use std::collections::BTreeMap;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::arquivo::{gravar_json, ler_json};
use crate::erro::Resultado;

/// Ganho mínimo do próximo lote, como fração da latência inicial, abaixo do qual o lote é considerado no plateau.
pub const TAU_PADRAO: f64 = 0.10;

/// Ajuste da curva de latência T(b) = a * b^(-alfa).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Ajuste {
    /// Coeficiente A da curva.
    pub a: f64,
    /// Expoente alfa da curva.
    pub alfa: f64,
    /// Limiar de redução relativa para parar no plateau.
    pub tau: f64,
}

impl Ajuste {
    /// Latência prevista para o tamanho de lote `b`.
    pub fn latencia(&self, b: u32) -> f64 {
        if b == 0 {
            return f64::INFINITY;
        }
        self.a * (b as f64).powf(-self.alfa)
    }

    /// O menor lote da grade a partir do qual o próximo ganha menos que `tau` da latência
    /// inicial. (O ganho relativo ao lote anterior é constante nesta curva e nunca pararia.)
    pub fn escolher(&self, grade: &[u32]) -> Option<u32> {
        let mut grade: Vec<u32> = grade.iter().copied().filter(|&b| b > 0).collect();
        grade.sort_unstable();
        grade.dedup();
        let piso = self.tau * self.latencia(*grade.first()?);
        grade
            .windows(2)
            .find(|w| self.latencia(w[0]) - self.latencia(w[1]) < piso)
            .map(|w| w[0])
            .or(grade.last().copied())
    }
}

/// Estado persistido do controlador de lote.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EstadoLote {
    /// Último ajuste calculado, se houver medidas suficientes.
    pub ajuste: Option<Ajuste>,
    /// Menor latência vista por tamanho de lote, em segundos.
    pub medidas: BTreeMap<u32, f64>,
}

/// Ajusta T(b) = A * b^(-alfa) por mínimos quadrados em log-log.
pub fn ajustar(medidas: &BTreeMap<u32, f64>, tau: f64) -> Option<Ajuste> {
    let mut pontos: Vec<(f64, f64)> = Vec::new();
    for (&b, &latencia) in medidas {
        if b == 0 || !latencia.is_finite() || latencia <= 0.0 {
            continue;
        }
        pontos.push(((b as f64).ln(), latencia.ln()));
    }
    if pontos.len() < 3 {
        return None;
    }
    let n = pontos.len() as f64;
    let soma_x: f64 = pontos.iter().map(|p| p.0).sum();
    let soma_y: f64 = pontos.iter().map(|p| p.1).sum();
    let media_x = soma_x / n;
    let media_y = soma_y / n;
    let mut soma_xy = 0.0;
    let mut soma_xx = 0.0;
    for &(x, y) in &pontos {
        let dx = x - media_x;
        soma_xy += dx * (y - media_y);
        soma_xx += dx * dx;
    }
    if soma_xx <= 0.0 {
        return None;
    }
    let incl = soma_xy / soma_xx;
    let intercepto = media_y - incl * media_x;
    let a = intercepto.exp();
    if !a.is_finite() || a <= 0.0 {
        return None;
    }
    Some(Ajuste {
        a,
        alfa: -incl,
        tau,
    })
}

impl EstadoLote {
    /// Carrega o estado de um arquivo JSON; arquivo ausente vira estado vazio.
    pub fn carregar(caminho: &Path) -> Resultado<Self> {
        match ler_json::<Self>(caminho)? {
            Some(estado) => Ok(estado),
            None => Ok(Self::default()),
        }
    }

    /// Registra uma medida, guardando a menor latência por lote, e refaz o ajuste.
    pub fn medir(&mut self, b: u32, segundos: f64, tau: f64) {
        if b == 0 || !segundos.is_finite() || segundos <= 0.0 {
            return;
        }
        let entrada = self.medidas.entry(b).or_insert(segundos);
        if segundos < *entrada {
            *entrada = segundos;
        }
        self.ajuste = ajustar(&self.medidas, tau);
    }

    /// Escolhe o lote pela grade usando o ajuste atual, se houver.
    pub fn escolher(&self, grade: &[u32]) -> Option<u32> {
        self.ajuste.as_ref()?.escolher(grade)
    }

    /// Salva o estado em um arquivo JSON.
    pub fn salvar(&self, caminho: &Path) -> Resultado<()> {
        gravar_json(caminho, self)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    fn grade() -> Vec<u32> {
        vec![1, 2, 4, 8, 16]
    }

    fn latencia_simulada(b: u32) -> f64 {
        let base = 100.0 * (b as f64).powi(-1);
        base.max(0.5)
    }

    fn caminho_temporario(nome: &str) -> PathBuf {
        let dir = tempfile::tempdir().unwrap();
        let _ = dir;
        std::env::temp_dir().join(format!("zylos-f71-{nome}.json"))
    }

    #[test]
    fn escolhe_plateau_com_piso() {
        let mut estado = EstadoLote::default();
        for b in grade() {
            estado.medir(b, latencia_simulada(b), TAU_PADRAO);
        }
        let ajuste = estado.ajuste.expect("ajuste esperado");
        assert!(ajuste.a > 0.0);
        assert!(ajuste.alfa > 0.0);
        assert_eq!(estado.escolher(&grade()), Some(8));
    }

    #[test]
    fn salvar_e_carregar_preserva_ajuste() {
        let mut estado = EstadoLote::default();
        for b in grade() {
            estado.medir(b, latencia_simulada(b), TAU_PADRAO);
        }
        let antes = estado.ajuste;
        let caminho = caminho_temporario("salvar-carregar");
        let _ = std::fs::remove_file(&caminho);
        estado.salvar(&caminho).unwrap();
        let carregado = EstadoLote::carregar(&caminho).unwrap();
        assert_eq!(carregado.ajuste, antes);
        assert_eq!(carregado.escolher(&grade()), Some(8));
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn carregar_inexistente_da_estado_vazio() {
        let caminho = caminho_temporario("inexistente");
        let _ = std::fs::remove_file(&caminho);
        let estado = EstadoLote::carregar(&caminho).unwrap();
        assert!(estado.ajuste.is_none());
        assert!(estado.medidas.is_empty());
        assert_eq!(estado.escolher(&grade()), None);
    }

    #[test]
    fn ajustar_precisa_de_tres_tamanhos() {
        let mut medidas = BTreeMap::new();
        medidas.insert(1, 100.0);
        medidas.insert(2, 70.0);
        assert_eq!(ajustar(&medidas, TAU_PADRAO), None);
        medidas.insert(4, 50.0);
        assert!(ajustar(&medidas, TAU_PADRAO).is_some());
    }

    #[test]
    fn ajustar_ignora_latencia_invalida() {
        let mut medidas = BTreeMap::new();
        medidas.insert(1, 100.0);
        medidas.insert(2, f64::NAN);
        medidas.insert(4, -1.0);
        medidas.insert(8, 30.0);
        assert_eq!(ajustar(&medidas, TAU_PADRAO), None);
    }

    #[test]
    fn medir_ignora_zero_e_invalido() {
        let mut estado = EstadoLote::default();
        estado.medir(0, 1.0, TAU_PADRAO);
        estado.medir(2, f64::INFINITY, TAU_PADRAO);
        estado.medir(4, 0.0, TAU_PADRAO);
        assert!(estado.medidas.is_empty());
        assert!(estado.ajuste.is_none());
    }

    #[test]
    fn medir_guarda_a_menor_latencia() {
        let mut estado = EstadoLote::default();
        estado.medir(4, 10.0, TAU_PADRAO);
        estado.medir(4, 8.0, TAU_PADRAO);
        estado.medir(4, 12.0, TAU_PADRAO);
        assert_eq!(estado.medidas.get(&4), Some(&8.0));
    }

    #[test]
    fn escolher_grade_vazia_retorna_none() {
        let ajuste = Ajuste {
            a: 100.0,
            alfa: 0.5,
            tau: TAU_PADRAO,
        };
        assert_eq!(ajuste.escolher(&[]), None);
    }

    #[test]
    fn escolher_alfa_nao_positivo_retorna_menor() {
        let ajuste = Ajuste {
            a: 100.0,
            alfa: 0.0,
            tau: TAU_PADRAO,
        };
        assert_eq!(ajuste.escolher(&grade()), Some(1));
        let ajuste_neg = Ajuste {
            a: 100.0,
            alfa: -1.0,
            tau: TAU_PADRAO,
        };
        assert_eq!(ajuste_neg.escolher(&grade()), Some(1));
    }

    #[test]
    fn escolher_sem_plateau_retorna_maior() {
        let ajuste = Ajuste {
            a: 100.0,
            alfa: 0.5,
            tau: 0.01,
        };
        assert_eq!(ajuste.escolher(&grade()), Some(16));
    }

    #[test]
    fn escolher_ordena_e_deduplica_grade() {
        let ajuste = Ajuste {
            a: 100.0,
            alfa: 1.0,
            tau: TAU_PADRAO,
        };
        assert_eq!(ajuste.escolher(&[16, 1, 8, 8, 4, 2]), Some(8));
    }

    #[test]
    fn latencia_prevista_segue_curva() {
        let ajuste = Ajuste {
            a: 100.0,
            alfa: 0.5,
            tau: TAU_PADRAO,
        };
        assert!((ajuste.latencia(1) - 100.0).abs() < 1e-9);
        assert!((ajuste.latencia(4) - 50.0).abs() < 1e-9);
        assert!(ajuste.latencia(0).is_infinite());
    }
}
