use std::collections::BTreeSet;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde::{Deserialize, Serialize};
use tokio::sync::watch;

use zylos_celular_canal::{Acao, Motivo};

use crate::cofre::{Cofre, AJUSTES};
use crate::ErroNucleo;

// Pacotes de que se tem certeza: bancos e gerenciadores de senhas comuns no Brasil.
const PADRAO_PROIBIDOS: &[&str] = &[
    "com.nu.production",
    "com.itau",
    "br.com.bb.android",
    "com.bradesco",
    "com.santander.app",
    "br.com.gabba.Caixa",
    "br.com.intermedium",
    "com.mercadopago.wallet",
    "com.picpay",
    "com.google.android.apps.walletnfcrel",
    "com.x8bit.bitwarden",
    "com.onepassword.android",
    "com.lastpass.lpandroid",
    "com.google.android.apps.authenticator2",
    "com.azure.authenticator",
];

// Lista fixa: ninguém edita, nem o usuário.
const FIXOS: &[&str] = &[
    PROPRIO,
    "com.android.packageinstaller",
    "com.google.android.packageinstaller",
    "com.google.android.permissioncontroller",
    "com.android.permissioncontroller",
];

const PROPRIO: &str = "dev.zylos.celular";
const CONFIGURACOES: &str = "com.android.settings";

// Pacotes de sistema que não contam como sobreposição desconhecida.
const SISTEMA_OK: &[&str] = &[
    "android",
    "com.android.systemui",
    "com.google.android.apps.nexuslauncher",
    "com.google.android.launcher3",
    "com.sec.android.launcher",
    "com.motorola.launcher3",
    "com.miui.home",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Ajustes {
    pub controle: bool,
    pub proibidos: Vec<String>,
}

impl Default for Ajustes {
    fn default() -> Self {
        Self {
            controle: false,
            proibidos: PADRAO_PROIBIDOS.iter().map(|s| s.to_string()).collect(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Proibido {
    pub pacote: String,
    pub fixo: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TipoJanela {
    App,
    Teclado,
    Sistema,
    Sobreposicao,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Janela {
    pub pacote: String,
    pub tipo: TipoJanela,
}

struct Estado {
    controle: bool,
    proibidos: BTreeSet<String>,
    parado: bool,
}

/// Decide no celular se um bot pode agir. As mudanças da pessoa ficam no cofre.
pub struct Travas {
    cofre: Arc<dyn Cofre>,
    estado: Mutex<Estado>,
    sinal: watch::Sender<bool>,
}

impl Travas {
    pub fn nova(cofre: Arc<dyn Cofre>) -> Result<Self, ErroNucleo> {
        let ajustes = match cofre.ler(AJUSTES)? {
            Some(texto) => serde_json::from_str::<Ajustes>(&texto)
                .map_err(|e| ErroNucleo::Cofre(format!("ajustes inválidos: {e}")))?,
            None => Ajustes::default(),
        };
        let mut proibidos: BTreeSet<String> = ajustes.proibidos.into_iter().collect();
        proibidos.extend(FIXOS.iter().map(|f| f.to_string()));
        Ok(Self {
            cofre,
            sinal: watch::Sender::new(ajustes.controle),
            estado: Mutex::new(Estado {
                controle: ajustes.controle,
                proibidos,
                parado: false,
            }),
        })
    }

    /// Um pânico com a trava na mão não corrompe o estado (são só atribuições), e desistir aqui
    /// faria o Parar não parar.
    fn estado(&self) -> MutexGuard<'_, Estado> {
        self.estado.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn gravar(&self, e: &Estado) -> Result<(), ErroNucleo> {
        let ajustes = Ajustes {
            controle: e.controle,
            proibidos: e.proibidos.iter().cloned().collect(),
        };
        let texto =
            serde_json::to_string(&ajustes).map_err(|e| ErroNucleo::Cofre(e.to_string()))?;
        self.cofre.guardar(AJUSTES, &texto)
    }

    pub fn ligado(&self) -> bool {
        self.estado().controle
    }

    pub fn parado(&self) -> bool {
        self.estado().parado
    }

    /// A pessoa ligou ou desligou o controle. Ligar também desfaz o Parar.
    pub fn ligar(&self, ligado: bool) -> Result<(), ErroNucleo> {
        let mut e = self.estado();
        if !ligado {
            // Desligar vale já, mesmo que o cofre falhe.
            e.controle = false;
            self.sinal.send_replace(false);
            return self.gravar(&e);
        }
        let antes = e.controle;
        e.controle = true;
        if let Err(erro) = self.gravar(&e) {
            e.controle = antes;
            return Err(erro);
        }
        e.parado = false;
        self.sinal.send_replace(true);
        Ok(())
    }

    /// Para na hora e deixa o controle desligado: religar é decisão da pessoa.
    pub fn parar(&self) {
        let mut e = self.estado();
        e.parado = true;
        e.controle = false;
        self.sinal.send_replace(false);
        if let Err(erro) = self.gravar(&e) {
            tracing::error!(%erro, "parado, mas o cofre não guardou o controle desligado");
        }
    }

    pub fn proibir(&self, pacote: &str) -> Result<(), ErroNucleo> {
        let mut e = self.estado();
        e.proibidos.insert(pacote.to_string());
        self.gravar(&e)
    }

    pub fn permitir(&self, pacote: &str) -> Result<(), ErroNucleo> {
        if FIXOS.contains(&pacote) {
            return Err(ErroNucleo::Recusado(format!(
                "{pacote} é sempre proibido e não sai da lista"
            )));
        }
        let mut e = self.estado();
        let havia = e.proibidos.remove(pacote);
        if let Err(erro) = self.gravar(&e) {
            if havia {
                e.proibidos.insert(pacote.to_string());
            }
            return Err(erro);
        }
        Ok(())
    }

    pub fn lista(&self) -> Vec<Proibido> {
        let e = self.estado();
        e.proibidos
            .iter()
            .map(|p| Proibido {
                pacote: p.clone(),
                fixo: FIXOS.contains(&p.as_str()),
            })
            .collect()
    }

    pub fn sinal(&self) -> watch::Receiver<bool> {
        self.sinal.subscribe()
    }

    pub fn checar(
        &self,
        acao: &Acao,
        servico: bool,
        janelas: &[Janela],
        titulo_ativo: Option<&str>,
    ) -> Result<(), (Motivo, String)> {
        let (parado, controle, proibidos) = {
            let e = self.estado();
            (e.parado, e.controle, e.proibidos.clone())
        };
        if parado {
            return Err((Motivo::Parado, "controle parado".into()));
        }
        if !controle {
            return Err((Motivo::ControleDesligado, "controle desligado".into()));
        }
        if !servico {
            return Err((Motivo::ServicoDesligado, "serviço desligado".into()));
        }
        if matches!(acao, Acao::Tamanho) {
            return Ok(());
        }
        if janelas.is_empty() {
            return Err((
                Motivo::SobreposicaoDesconhecida,
                "não deu para ver as janelas".into(),
            ));
        }
        for j in janelas {
            // O teclado do zylos aparece por baixo do campo em que o bot escreve.
            if j.tipo == TipoJanela::Teclado && j.pacote == PROPRIO {
                continue;
            }
            if proibidos.contains(&j.pacote) {
                return Err((Motivo::AppProibido, j.pacote.clone()));
            }
        }
        for j in janelas {
            // Sem o pacote não dá para saber se é um app proibido.
            if j.pacote.is_empty() && j.tipo != TipoJanela::Teclado {
                return Err((
                    Motivo::SobreposicaoDesconhecida,
                    "janela sem dono conhecido".into(),
                ));
            }
            if j.tipo == TipoJanela::Sobreposicao {
                return Err((Motivo::SobreposicaoDesconhecida, j.pacote.clone()));
            }
            if j.tipo == TipoJanela::Sistema && !sistema_ok(&j.pacote) {
                return Err((Motivo::SobreposicaoDesconhecida, j.pacote.clone()));
            }
        }
        match acao {
            Acao::AbrirApp { pacote } => {
                if proibidos.contains(pacote) {
                    return Err((Motivo::AppProibido, pacote.clone()));
                }
            }
            Acao::AbrirUrl { url } => {
                // `zylos:` abriria o próprio app por fora da lista de proibidos.
                let esquema = url.split(':').next().unwrap_or("");
                if esquema.eq_ignore_ascii_case("zylos") {
                    return Err((Motivo::AppProibido, "o app do zylos".into()));
                }
            }
            _ => {}
        }
        // Configurações pode, menos onde se liga o acesso de um app ao celular inteiro. Sem o
        // título não dá para saber em qual tela está.
        if janelas.iter().any(|j| j.pacote == CONFIGURACOES) {
            match titulo_ativo {
                Some(t) if !titulo_sensivel(t) => {}
                Some(t) => return Err((Motivo::AppProibido, t.to_string())),
                None => {
                    return Err((
                        Motivo::SobreposicaoDesconhecida,
                        "tela de Configurações sem título".into(),
                    ))
                }
            }
        }
        Ok(())
    }
}

fn sistema_ok(pacote: &str) -> bool {
    SISTEMA_OK.contains(&pacote) || pacote.starts_with("com.android.launcher")
}

fn titulo_sensivel(titulo: &str) -> bool {
    let normalizado = normalizar(titulo);
    [
        "acessibilidade",
        "accessibility",
        "seguranca",
        "security",
        "administrador",
        "admin",
        "instalar apps desconhecidos",
        "install unknown",
    ]
    .iter()
    .any(|p| normalizado.contains(p))
}

fn normalizar(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            _ => c,
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex as MutexTeste;

    struct CofreMem {
        dados: MutexTeste<std::collections::HashMap<String, String>>,
        falhar: std::sync::atomic::AtomicBool,
    }

    impl CofreMem {
        fn novo() -> Self {
            Self {
                dados: MutexTeste::new(std::collections::HashMap::new()),
                falhar: false.into(),
            }
        }
    }

    impl Cofre for CofreMem {
        fn guardar(&self, nome: &str, valor: &str) -> Result<(), ErroNucleo> {
            if self.falhar.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(ErroNucleo::Cofre("falhou".into()));
            }
            self.dados
                .lock()
                .map_err(|_| ErroNucleo::Cofre("trava".into()))?
                .insert(nome.to_string(), valor.to_string());
            Ok(())
        }
        fn ler(&self, nome: &str) -> Result<Option<String>, ErroNucleo> {
            if self.falhar.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(ErroNucleo::Cofre("falhou".into()));
            }
            Ok(self
                .dados
                .lock()
                .map_err(|_| ErroNucleo::Cofre("trava".into()))?
                .get(nome)
                .cloned())
        }
        fn apagar(&self, nome: &str) -> Result<(), ErroNucleo> {
            if self.falhar.load(std::sync::atomic::Ordering::SeqCst) {
                return Err(ErroNucleo::Cofre("falhou".into()));
            }
            self.dados
                .lock()
                .map_err(|_| ErroNucleo::Cofre("trava".into()))?
                .remove(nome);
            Ok(())
        }
    }

    fn janela(pacote: &str, tipo: TipoJanela) -> Janela {
        Janela {
            pacote: pacote.to_string(),
            tipo,
        }
    }

    fn travado() -> (Arc<CofreMem>, Travas) {
        let cofre = Arc::new(CofreMem::novo());
        let t = Travas::nova(cofre.clone()).unwrap();
        (cofre, t)
    }

    fn ligado() -> (Arc<CofreMem>, Travas) {
        let (c, t) = travado();
        t.ligar(true).unwrap();
        (c, t)
    }

    #[test]
    fn padrao_controle_desligado_e_bancos_proibidos() {
        let (_c, t) = travado();
        assert!(!t.ligado());
        assert!(t.lista().iter().any(|p| p.pacote == "com.nu.production"));
        assert!(t
            .lista()
            .iter()
            .any(|p| p.pacote == "dev.zylos.celular" && p.fixo));
    }

    #[test]
    fn parado_vence_tudo() {
        let (_c, t) = ligado();
        t.parar();
        assert!(t.parado());
        assert!(!t.ligado());
        let r = t.checar(&Acao::Tela, false, &[], None);
        assert_eq!(r.unwrap_err().0, Motivo::Parado);
    }

    #[test]
    fn controle_desligado() {
        let (_c, t) = travado();
        let r = t.checar(
            &Acao::Tela,
            true,
            &[janela("com.exemplo", TipoJanela::App)],
            None,
        );
        assert_eq!(r.unwrap_err().0, Motivo::ControleDesligado);
    }

    #[test]
    fn servico_desligado() {
        let (_c, t) = ligado();
        let r = t.checar(
            &Acao::Tela,
            false,
            &[janela("com.exemplo", TipoJanela::App)],
            None,
        );
        assert_eq!(r.unwrap_err().0, Motivo::ServicoDesligado);
    }

    #[test]
    fn janelas_vazias_e_sobreposicao_desconhecida() {
        let (_c, t) = ligado();
        let r = t.checar(&Acao::Tela, true, &[], None);
        assert_eq!(r.clone().unwrap_err().0, Motivo::SobreposicaoDesconhecida);
        assert!(r.unwrap_err().1.contains("não deu para ver as janelas"));
    }

    #[test]
    fn banco_em_tela_dividida_recusa() {
        let (_c, t) = ligado();
        let js = vec![
            janela("com.exemplo", TipoJanela::App),
            janela("com.nu.production", TipoJanela::App),
        ];
        let r = t.checar(&Acao::Tela, true, &js, None);
        assert_eq!(r.unwrap_err().0, Motivo::AppProibido);
    }

    #[test]
    fn teclado_nao_e_sobreposicao() {
        let (_c, t) = ligado();
        let js = vec![
            janela("com.exemplo", TipoJanela::App),
            janela("com.google.android.inputmethod.latin", TipoJanela::Teclado),
        ];
        assert!(t
            .checar(&Acao::Digitar { texto: "oi".into() }, true, &js, None)
            .is_ok());
    }

    #[test]
    fn teclado_do_zylos_pode_e_o_app_nao() {
        let (_c, t) = ligado();
        let mut js = vec![
            janela("com.exemplo", TipoJanela::App),
            janela(PROPRIO, TipoJanela::Teclado),
        ];
        assert!(t.checar(&Acao::Tela, true, &js, None).is_ok());
        js.push(janela(PROPRIO, TipoJanela::App));
        let r = t.checar(&Acao::Tela, true, &js, None);
        assert_eq!(r.unwrap_err().0, Motivo::AppProibido);
    }

    #[test]
    fn sobreposicao_e_sistema_estranho_recusam() {
        let (_c, t) = ligado();
        let js = vec![
            janela("com.exemplo", TipoJanela::App),
            janela("com.desconhecido", TipoJanela::Sobreposicao),
        ];
        let r = t.checar(&Acao::Tela, true, &js, None);
        assert_eq!(r.clone().unwrap_err().0, Motivo::SobreposicaoDesconhecida);
        assert!(r.unwrap_err().1.contains("com.desconhecido"));
        let js = vec![
            janela("com.exemplo", TipoJanela::App),
            janela("com.desconhecido", TipoJanela::Sistema),
        ];
        let r = t.checar(&Acao::Tela, true, &js, None);
        assert_eq!(r.unwrap_err().0, Motivo::SobreposicaoDesconhecida);
    }

    #[test]
    fn sistema_android_e_lancador_ok() {
        let (_c, t) = ligado();
        let js = vec![
            janela("com.exemplo", TipoJanela::App),
            janela("com.android.systemui", TipoJanela::Sistema),
            janela("com.google.android.apps.nexuslauncher", TipoJanela::Sistema),
        ];
        assert!(t.checar(&Acao::Tela, true, &js, None).is_ok());
    }

    #[test]
    fn abrir_app_proibido_e_url_do_zylos() {
        let (_c, t) = ligado();
        let js = vec![janela("com.exemplo", TipoJanela::App)];
        let r = t.checar(
            &Acao::AbrirApp {
                pacote: "com.itau".into(),
            },
            true,
            &js,
            None,
        );
        assert_eq!(r.unwrap_err().0, Motivo::AppProibido);
        let r = t.checar(
            &Acao::AbrirUrl {
                url: "zylos://parear?c=x".into(),
            },
            true,
            &js,
            None,
        );
        assert!(r.is_err());
        assert!(t
            .checar(
                &Acao::AbrirUrl {
                    url: "https://exemplo.com".into()
                },
                true,
                &js,
                None
            )
            .is_ok());
        assert!(t
            .checar(
                &Acao::AbrirUrl {
                    url: "tel:123".into()
                },
                true,
                &js,
                None
            )
            .is_ok());
    }

    #[test]
    fn tamanho_so_tres_primeiras() {
        let (_c, t) = ligado();
        assert!(t.checar(&Acao::Tamanho, true, &[], None).is_ok());
        let (_c2, t2) = travado();
        assert_eq!(
            t2.checar(&Acao::Tamanho, true, &[], None).unwrap_err().0,
            Motivo::ControleDesligado
        );
    }

    #[test]
    fn fixo_nao_sai() {
        let (_c, t) = travado();
        assert!(t.permitir("dev.zylos.celular").is_err());
        assert!(t.lista().iter().any(|p| p.pacote == "dev.zylos.celular"));
        assert!(t.permitir("com.nu.production").is_ok());
        assert!(!t.lista().iter().any(|p| p.pacote == "com.nu.production"));
    }

    #[test]
    fn parar_com_cofre_falhando_para_mesmo_assim() {
        let (c, t) = ligado();
        c.falhar.store(true, std::sync::atomic::Ordering::SeqCst);
        t.parar();
        assert!(t.parado());
        assert!(!t.ligado());
    }

    #[test]
    fn configuracoes_acessibilidade_recusada_wifi_permitida() {
        let (_c, t) = ligado();
        let js = vec![janela("com.android.settings", TipoJanela::App)];
        let r = t.checar(&Acao::Tela, true, &js, Some("Acessibilidade"));
        assert_eq!(r.unwrap_err().0, Motivo::AppProibido);
        assert!(t.checar(&Acao::Tela, true, &js, Some("Wi-Fi")).is_ok());
        let r = t.checar(&Acao::Tela, true, &js, Some("Segurança e privacidade"));
        assert_eq!(r.unwrap_err().0, Motivo::AppProibido);
    }

    #[test]
    fn sinal_reflete_pode_agir() {
        let (_c, t) = travado();
        let mut rx = t.sinal();
        assert!(!*rx.borrow());
        t.ligar(true).unwrap();
        assert!(rx.has_changed().unwrap());
        assert!(*rx.borrow());
        t.parar();
        assert!(!*rx.borrow_and_update());
    }

    #[test]
    fn ajustes_voltam_do_cofre_e_o_parar_fica_gravado() {
        let (c, t) = ligado();
        t.permitir("com.nu.production").unwrap();
        let t2 = Travas::nova(c.clone()).unwrap();
        assert!(t2.ligado());
        assert!(!t2.lista().iter().any(|p| p.pacote == "com.nu.production"));
        t2.parar();
        let t3 = Travas::nova(c).unwrap();
        assert!(!t3.ligado());
    }

    #[test]
    fn janela_sem_pacote_e_configuracoes_sem_titulo_recusam() {
        let (_c, t) = ligado();
        let r = t.checar(&Acao::Tela, true, &[janela("", TipoJanela::App)], None);
        assert_eq!(r.unwrap_err().0, Motivo::SobreposicaoDesconhecida);
        let js = [janela("com.android.settings", TipoJanela::App)];
        assert!(t.checar(&Acao::Tela, true, &js, None).is_err());
        assert!(t.checar(&Acao::Tela, true, &js, Some("SEGURANÇA")).is_err());
    }
}
