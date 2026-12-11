//! Humano assumiu (F56.16, ideia do ego-lite): quando a pessoa assume a tela (navegador ou
//! desktop) que um bot usa, o laço do agente para na hora em vez de clicar por cima dela.
//! O gateway marca aqui ao conceder o controle e desmarca ao devolver; a marca vence sozinha
//! junto com a concessão, para um controle esquecido não travar o bot para sempre.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// bot -> (quem assumiu, até quando).
type Assumidos = HashMap<String, (String, Option<Instant>)>;

static ASSUMIDOS: OnceLock<Mutex<Assumidos>> = OnceLock::new();

fn registro() -> &'static Mutex<Assumidos> {
    ASSUMIDOS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// A pessoa `quem` assumiu a tela do `bot`, por `validade` (sem prazo com `None`).
pub fn assumiu(bot: &str, quem: &str, validade: Option<Duration>) {
    let ate = validade.and_then(|v| Instant::now().checked_add(v));
    let mut mapa = registro().lock().unwrap_or_else(|e| e.into_inner());
    mapa.insert(bot.to_string(), (quem.to_string(), ate));
}

/// A pessoa devolveu a tela do `bot`.
pub fn devolveu(bot: &str) {
    registro()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .remove(bot);
}

/// Quem está com a tela do `bot` agora (a marca vencida some).
pub fn quem_assumiu(bot: &str) -> Option<String> {
    let mut mapa = registro().lock().unwrap_or_else(|e| e.into_inner());
    let (quem, ate) = mapa.get(bot)?;
    if ate.is_some_and(|ate| Instant::now() >= ate) {
        mapa.remove(bot);
        return None;
    }
    Some(quem.clone())
}

/// Ferramentas que mexem na tela compartilhada com a pessoa.
pub fn mexe_na_tela(ferramenta: &str) -> bool {
    ferramenta.starts_with("navegador.")
        || ferramenta.starts_with("computador.")
        || ferramenta.starts_with("tela.")
}

/// A resposta honesta do turno que parou.
pub fn texto_parada(quem: &str) -> String {
    format!(
        "Parei: {quem} assumiu o controle da tela. Quando devolver, peça para eu continuar de \
         onde parei."
    )
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn assumir_e_devolver() {
        let bot = "bot-assumir-devolver-01";
        assert_eq!(quem_assumiu(bot), None);
        assumiu(bot, "maria", None);
        assert_eq!(quem_assumiu(bot), Some("maria".to_string()));
        devolveu(bot);
        assert_eq!(quem_assumiu(bot), None);
    }

    #[test]
    fn bot_diferente_nao_afetado() {
        let bot1 = "bot-iso-01-aaaa";
        let bot2 = "bot-iso-02-bbbb";
        assumiu(bot1, "joao", Some(Duration::from_secs(600)));
        assert_eq!(quem_assumiu(bot1), Some("joao".to_string()));
        assert_eq!(quem_assumiu(bot2), None);
        devolveu(bot1);
    }

    #[test]
    fn marca_vencida_some() {
        let bot = "bot-vencido-03";
        assumiu(bot, "ana", Some(Duration::ZERO));
        assert_eq!(quem_assumiu(bot), None);
    }

    #[test]
    fn mexe_na_tela_verdadeiros() {
        assert!(mexe_na_tela("navegador.clicar"));
        assert!(mexe_na_tela("computador.clicar"));
        assert!(mexe_na_tela("tela.digitar"));
    }

    #[test]
    fn mexe_na_tela_falsos() {
        assert!(!mexe_na_tela("arquivos.ler"));
        assert!(!mexe_na_tela("terminal.rodar"));
    }
}
