//! 53.3: a última árvore boa da tela. O `uiautomator` que falha por "idle state" leva ~11 s;
//! com um retrato recente da mesma tela, a leitura responde logo e diz que é de antes.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use super::Elemento;

/// Por quanto tempo, contado da leitura boa, o retrato substitui a árvore que não saiu.
pub const VALIDADE: Duration = Duration::from_millis(750);

/// Uma leitura boa da árvore.
#[derive(Debug, Clone)]
pub struct Retrato {
    serial: String,
    foco: String,
    pub elementos: Vec<Elemento>,
    lido: Instant,
}

impl Retrato {
    pub fn idade(&self) -> Duration {
        self.lido.elapsed()
    }

    /// Quanto ainda falta para vencer.
    pub fn resta(&self) -> Duration {
        VALIDADE.saturating_sub(self.idade())
    }

    /// A tela de agora ainda é a do retrato? Sem foco conhecido, não dá para afirmar.
    pub fn mesma_tela(&self, foco: Option<&str>) -> bool {
        foco == Some(self.foco.as_str())
    }
}

/// O último retrato bom, dividido entre os clones do mesmo `Dispositivo`.
#[derive(Debug, Default)]
pub struct UltimoRetrato(Mutex<Option<Retrato>>);

impl UltimoRetrato {
    /// Sem foco conhecido não guarda: depois não daria para saber se a tela é a mesma.
    pub fn guardar(&self, serial: &str, foco: Option<&str>, elementos: &[Elemento], lido: Instant) {
        *self.trava() = foco.map(|f| Retrato {
            serial: serial.into(),
            foco: f.into(),
            elementos: elementos.to_vec(),
            lido,
        });
    }

    /// O retrato deste aparelho, se ainda vale.
    pub fn valido(&self, serial: &str) -> Option<Retrato> {
        self.trava()
            .as_ref()
            .filter(|r| r.serial == serial && !r.resta().is_zero())
            .cloned()
    }

    /// Uma ação mudou a tela: o retrato não serve mais.
    pub fn esquecer(&self) {
        *self.trava() = None;
    }

    fn trava(&self) -> std::sync::MutexGuard<'_, Option<Retrato>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// `mCurrentFocus=Window{abc u0 com.app/com.app.Tela}` → `com.app/com.app.Tela`.
pub fn foco_do_dumpsys(saida: &str) -> Option<String> {
    saida.lines().find_map(|l| {
        let janela = l.split_once("mCurrentFocus=Window{")?.1;
        let dentro = janela.split_once('}')?.0;
        // Precisa do código, do usuário e do nome: sem nome, não identifica a tela.
        dentro.split_whitespace().nth(2).map(str::to_string)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FOCO: Option<&str> = Some("com.app/com.app.Tela");

    #[test]
    fn vale_so_para_o_mesmo_aparelho_e_a_mesma_tela() {
        let u = UltimoRetrato::default();
        u.guardar("a", FOCO, &[], Instant::now());
        assert!(u.valido("b").is_none());
        let r = u.valido("a").unwrap();
        assert!(r.mesma_tela(FOCO));
        assert!(!r.mesma_tela(Some("com.app/com.app.Outra")));
        assert!(!r.mesma_tela(None));
    }

    #[test]
    fn vence_contando_da_leitura() {
        let u = UltimoRetrato::default();
        let Some(velho) = Instant::now().checked_sub(VALIDADE) else {
            return;
        };
        u.guardar("a", FOCO, &[], velho);
        assert!(u.valido("a").is_none());
    }

    #[test]
    fn sem_foco_nao_guarda_e_acao_esquece() {
        let u = UltimoRetrato::default();
        u.guardar("a", FOCO, &[], Instant::now());
        u.guardar("a", None, &[], Instant::now());
        assert!(u.valido("a").is_none());
        u.guardar("a", FOCO, &[], Instant::now());
        u.esquecer();
        assert!(u.valido("a").is_none());
    }

    #[test]
    fn le_o_foco_do_dumpsys() {
        assert_eq!(
            foco_do_dumpsys("  x\n  mCurrentFocus=Window{abc u0 com.app/com.app.Tela}\n")
                .as_deref(),
            FOCO
        );
        assert_eq!(foco_do_dumpsys("  mCurrentFocus=null\n"), None);
        assert_eq!(foco_do_dumpsys("  mCurrentFocus=Window{abc u0}\n"), None);
        assert_eq!(foco_do_dumpsys("nada"), None);
    }
}
