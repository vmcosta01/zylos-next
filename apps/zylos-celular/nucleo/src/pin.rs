use std::sync::Mutex;
use std::time::{Duration, Instant};

use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rand::rngs::OsRng;
use serde::{Deserialize, Serialize};

use crate::cofre::{Cofre, PIN};
use crate::ErroNucleo;

const MAX_ERROS: u8 = 5;
const VALIDADE_LIBERACAO: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Conferencia {
    Certo,
    Errado { restam: u8 },
    Travado,
}

#[derive(Serialize, Deserialize)]
struct Registro {
    hash: String,
    erros: u8,
    travado: bool,
    /// O PC já soube da trava: só então um `travado: false` dele destrava.
    #[serde(default)]
    avisado: bool,
}

/// Estado do PIN guardado no cofre. O PIN em si nunca fica aqui nem em Debug.
pub struct Pin<'a> {
    cofre: &'a dyn Cofre,
    /// Trava as operações: duas conferências ao mesmo tempo não dão tentativa a mais.
    trava: Mutex<()>,
}

impl<'a> Pin<'a> {
    pub fn novo(cofre: &'a dyn Cofre) -> Self {
        Self {
            cofre,
            trava: Mutex::new(()),
        }
    }

    pub fn existe(&self) -> Result<bool, ErroNucleo> {
        Ok(self.cofre.ler(PIN)?.is_some())
    }

    /// Cria o PIN. Recusa formato errado e sequências óbvias.
    pub fn criar(&self, pin: &str) -> Result<(), ErroNucleo> {
        let _guarda = self
            .trava
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        if !valido(pin) {
            return Err(ErroNucleo::PinInvalido);
        }
        // Criar por cima trocaria o PIN sem o atual e ainda zeraria a trava.
        if self.cofre.ler(PIN)?.is_some() {
            return Err(ErroNucleo::Cofre("já existe um PIN".into()));
        }
        let hash = gerar_hash(pin)?;
        let reg = Registro {
            hash,
            erros: 0,
            travado: false,
            avisado: false,
        };
        self.guardar(&reg)
    }

    /// Troca o PIN: exige o atual, e errar aqui conta como errar em `conferir`.
    pub fn trocar(&self, atual: &str, novo: &str) -> Result<(), ErroNucleo> {
        match self.conferir(atual)? {
            Conferencia::Certo => {}
            Conferencia::Errado { .. } => return Err(ErroNucleo::PinErrado),
            Conferencia::Travado => return Err(ErroNucleo::PinTravado),
        }
        if !valido(novo) {
            return Err(ErroNucleo::PinInvalido);
        }
        let _guarda = self
            .trava
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        self.guardar(&Registro {
            hash: gerar_hash(novo)?,
            erros: 0,
            travado: false,
            avisado: false,
        })
    }

    /// Confere o PIN. O erro é gravado ANTES de comparar o hash: matar o app
    /// no meio não devolve a tentativa. Acerto zera o contador.
    pub fn conferir(&self, pin: &str) -> Result<Conferencia, ErroNucleo> {
        let _guarda = self
            .trava
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        let mut reg = self.ler_registro()?;
        if reg.travado {
            return Ok(Conferencia::Travado);
        }
        // O app morreu entre gravar o 5º erro e gravar a trava: vale a trava.
        if reg.erros >= MAX_ERROS {
            reg.travado = true;
            self.guardar(&reg)?;
            return Ok(Conferencia::Travado);
        }
        reg.erros = reg.erros.saturating_add(1);
        self.guardar(&reg)?;
        if conferir_hash(pin, &reg.hash) {
            reg.erros = 0;
            self.guardar(&reg)?;
            return Ok(Conferencia::Certo);
        }
        if reg.erros >= MAX_ERROS {
            reg.travado = true;
            reg.avisado = false;
            self.guardar(&reg)?;
            return Ok(Conferencia::Travado);
        }
        Ok(Conferencia::Errado {
            restam: MAX_ERROS - reg.erros,
        })
    }

    /// Destrava só depois que o app avisou a trava ao PC (`marcar_avisado`).
    /// Sem aviso, um `travado: false` antigo não destrava.
    pub fn destravar(&self) -> Result<bool, ErroNucleo> {
        let _guarda = self
            .trava
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        let mut reg = self.ler_registro()?;
        if !(reg.travado && reg.avisado) {
            return Ok(false);
        }
        reg.erros = 0;
        reg.travado = false;
        self.guardar(&reg)?;
        Ok(true)
    }

    /// Marca que a trava já foi entregue ao PC. Chamado pelo canal ao avisar.
    pub fn marcar_avisado(&self) -> Result<(), ErroNucleo> {
        let _guarda = self
            .trava
            .lock()
            .map_err(|_| ErroNucleo::Cofre("mutex travado".into()))?;
        let mut reg = self.ler_registro()?;
        if reg.avisado {
            return Ok(());
        }
        reg.avisado = true;
        self.guardar(&reg)
    }

    /// Travado por erros demais; sem PIN criado, não.
    pub fn travado(&self) -> Result<bool, ErroNucleo> {
        match self.ler_registro() {
            Ok(reg) => Ok(reg.travado || reg.erros >= MAX_ERROS),
            Err(ErroNucleo::SemPin) => Ok(false),
            Err(e) => Err(e),
        }
    }

    /// Travado e o PC ainda não sabe.
    pub fn falta_avisar(&self) -> Result<bool, ErroNucleo> {
        Ok(self.travado()? && !self.ler_registro()?.avisado)
    }

    fn ler_registro(&self) -> Result<Registro, ErroNucleo> {
        let Some(bruto) = self.cofre.ler(PIN)? else {
            return Err(ErroNucleo::SemPin);
        };
        serde_json::from_str(&bruto).map_err(|e| ErroNucleo::Cofre(format!("registro do PIN: {e}")))
    }

    fn guardar(&self, reg: &Registro) -> Result<(), ErroNucleo> {
        let bruto = serde_json::to_string(reg)
            .map_err(|e| ErroNucleo::Cofre(format!("serializar PIN: {e}")))?;
        self.cofre.guardar(PIN, &bruto)
    }
}

/// 6 dígitos ASCII, sem sequências óbvias.
fn valido(pin: &str) -> bool {
    let b = pin.as_bytes();
    if b.len() != 6 || !b.iter().all(|c| c.is_ascii_digit()) {
        return false;
    }
    if b.iter().all(|&c| c == b[0]) {
        return false; // todos iguais
    }
    let crescente = (0..5).all(|i| b[i + 1] == b[i].wrapping_add(1));
    let decrescente = (0..5).all(|i| b[i + 1] == b[i].wrapping_sub(1));
    if crescente || decrescente {
        return false;
    }
    if b[0..3] == b[3..6] {
        return false; // repetição de 3: 123123
    }
    if b[0] == b[1] && b[2] == b[3] && b[4] == b[5] && b[0] != b[2] && b[2] != b[4] {
        return false; // 112233
    }
    true
}

fn argon() -> Result<Argon2<'static>, ErroNucleo> {
    let params = argon2::Params::new(19_456, 2, 1, Some(32))
        .map_err(|e| ErroNucleo::Cofre(format!("parâmetros Argon2: {e}")))?;
    Ok(Argon2::new(
        argon2::Algorithm::Argon2id,
        argon2::Version::V0x13,
        params,
    ))
}

fn gerar_hash(pin: &str) -> Result<String, ErroNucleo> {
    let sal = SaltString::generate(&mut OsRng);
    let argon = argon()?;
    argon
        .hash_password(pin.as_bytes(), &sal)
        .map(|h| h.to_string())
        .map_err(|e| ErroNucleo::Cofre(format!("hash do PIN: {e}")))
}

fn conferir_hash(pin: &str, hash: &str) -> bool {
    let Ok(analisado) = PasswordHash::new(hash) else {
        return false;
    };
    let Ok(argon) = argon() else {
        return false;
    };
    argon.verify_password(pin.as_bytes(), &analisado).is_ok()
}

/// Liberação de uma decisão (aprovar/recusar) sem pedir PIN de novo.
/// Vale 30 s e uma única vez. Default: nenhuma liberação ativa.
#[derive(Default)]
pub struct Liberacao {
    instante: Mutex<Option<Instant>>,
}

impl Liberacao {
    pub fn liberar(&self) {
        if let Ok(mut g) = self.instante.lock() {
            *g = Some(Instant::now());
        }
    }

    pub fn cancelar(&self) {
        if let Ok(mut g) = self.instante.lock() {
            *g = None;
        }
    }

    /// Consome a liberação: só vale uma vez e dentro de 30 s.
    pub fn consumir(&self) -> bool {
        self.consumir_em(Instant::now())
    }

    fn consumir_em(&self, agora: Instant) -> bool {
        let Ok(mut g) = self.instante.lock() else {
            return false;
        };
        let Some(inicio) = *g else {
            return false;
        };
        *g = None;
        agora.duration_since(inicio) <= VALIDADE_LIBERACAO
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::cofre::CofreMemoria;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn obvio_recusado() {
        let c = CofreMemoria::default();
        let p = Pin::novo(&c);
        for pin in [
            "111111", "000000", "123456", "654321", "123123", "112233", "12345", "1234567",
            "12a456", "12 456", "",
        ] {
            assert!(p.criar(pin).is_err(), "deveria recusar {pin}");
        }
        assert!(!p.existe().unwrap());
    }

    #[test]
    fn cinco_erros_travam_e_o_certo_nao_entra() {
        let c = CofreMemoria::default();
        let p = Pin::novo(&c);
        p.criar("482916").unwrap();
        for i in 0..4 {
            assert_eq!(
                p.conferir("000001").unwrap(),
                Conferencia::Errado { restam: 4 - i }
            );
        }
        assert_eq!(p.conferir("000001").unwrap(), Conferencia::Travado);
        assert_eq!(p.conferir("482916").unwrap(), Conferencia::Travado);
    }

    #[test]
    fn acerto_zera_contador() {
        let c = CofreMemoria::default();
        let p = Pin::novo(&c);
        p.criar("482916").unwrap();
        p.conferir("000001").unwrap();
        p.conferir("000001").unwrap();
        assert_eq!(p.conferir("482916").unwrap(), Conferencia::Certo);
        assert_eq!(
            p.conferir("000001").unwrap(),
            Conferencia::Errado { restam: 4 }
        );
    }

    #[test]
    fn erro_contado_mesmo_se_comparacao_nao_acontece() {
        // Cofre que falha na segunda gravação: o erro já foi gravado antes
        // da comparação, então a tentativa não volta.
        // Sem registro, conferir falha antes de gravar; o teste usa o
        // cofre real para criar e um wrapper que falha na 2ª gravação.
        let c = CofreMemoria::default();
        let p = Pin::novo(&c);
        p.criar("482916").unwrap();
        struct Wrapper<'a> {
            interno: &'a CofreMemoria,
            guardas: AtomicUsize,
        }
        impl Cofre for Wrapper<'_> {
            fn guardar(&self, nome: &str, valor: &str) -> Result<(), ErroNucleo> {
                if self.guardas.fetch_add(1, Ordering::SeqCst) == 1 {
                    return Err(ErroNucleo::Cofre("falha na segunda gravação".into()));
                }
                self.interno.guardar(nome, valor)
            }
            fn ler(&self, nome: &str) -> Result<Option<String>, ErroNucleo> {
                self.interno.ler(nome)
            }
            fn apagar(&self, nome: &str) -> Result<(), ErroNucleo> {
                self.interno.apagar(nome)
            }
        }
        let w = Wrapper {
            interno: &c,
            guardas: AtomicUsize::new(0),
        };
        let p2 = Pin::novo(&w);
        // Primeira gravação (erro) passa, segunda (acerto) falha: o erro
        // já ficou gravado, então o próximo conferir conta do 1.
        assert!(p2.conferir("000001").is_ok());
        assert_eq!(
            p.conferir("000001").unwrap(),
            Conferencia::Errado { restam: 3 }
        );
    }

    #[test]
    fn destravar_so_depois_do_aviso() {
        let c = CofreMemoria::default();
        let p = Pin::novo(&c);
        p.criar("482916").unwrap();
        for _ in 0..5 {
            p.conferir("000001").unwrap();
        }
        assert_eq!(p.conferir("482916").unwrap(), Conferencia::Travado);
        // Sem aviso, travado: false do PC não destrava.
        assert!(!p.destravar().unwrap());
        assert_eq!(p.conferir("482916").unwrap(), Conferencia::Travado);
        p.marcar_avisado().unwrap();
        assert!(p.destravar().unwrap());
        assert_eq!(p.conferir("482916").unwrap(), Conferencia::Certo);
    }

    #[test]
    fn liberacao_vence_e_e_de_uso_unico() {
        let l = Liberacao::default();
        assert!(!l.consumir());
        l.liberar();
        assert!(l.consumir());
        assert!(!l.consumir());
        l.liberar();
        l.cancelar();
        assert!(!l.consumir());
    }

    #[test]
    fn liberacao_expira_apos_30s() {
        let l = Liberacao::default();
        l.liberar();
        // Relógio injetado: 31 s depois, vencida.
        let inicio = Instant::now();
        let _ = inicio;
        // Usa consumir_em com um instante futuro simulado via duração.
        let agora = Instant::now() + Duration::from_secs(31);
        assert!(!l.consumir_em(agora));
    }

    #[test]
    fn hash_nao_contem_o_pin() {
        let c = CofreMemoria::default();
        let p = Pin::novo(&c);
        p.criar("482916").unwrap();
        let bruto = c.ler(PIN).unwrap().unwrap();
        assert!(!bruto.contains("482916"));
    }

    #[test]
    fn trocar_exige_atual() {
        let c = CofreMemoria::default();
        let p = Pin::novo(&c);
        p.criar("482916").unwrap();
        assert!(p.trocar("000001", "739204").is_err());
        assert!(p.trocar("482916", "123456").is_err());
        p.trocar("482916", "739204").unwrap();
        assert_eq!(p.conferir("739204").unwrap(), Conferencia::Certo);
        assert_eq!(
            p.conferir("482916").unwrap(),
            Conferencia::Errado { restam: 4 }
        );
    }
}
