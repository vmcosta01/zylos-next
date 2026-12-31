//! O núcleo por cima do plugin do Android, e o cofre no Keystore.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use serde_json::Value;
use tauri::{AppHandle, Manager, Runtime};
use tauri_plugin_zylos_celular::{CelularExt, JanelaVista};
use zylos_celular_canal::Acao;
use zylos_celular_nucleo::canal::Executor;
use zylos_celular_nucleo::notificar::Avisador;
use zylos_celular_nucleo::sessao::Aparelho;
use zylos_celular_nucleo::travas::{Janela, TipoJanela};

const TITULO: &str = "Zylos";
const TEXTO_CONTROLE: &str = "Um bot pode usar este celular. Toque em Parar para interromper.";
const AVISO_FORA: &str = "fora";

/// Se o serviço de acessibilidade está ligado: o núcleo pergunta sem esperar.
struct ServicoLigado(Arc<AtomicBool>);

pub struct Ponte<R: Runtime> {
    app: AppHandle<R>,
    servico: Arc<AtomicBool>,
}

impl<R: Runtime> Ponte<R> {
    pub fn nova(app: AppHandle<R>) -> Self {
        let servico = Arc::new(AtomicBool::new(false));
        app.manage(ServicoLigado(Arc::clone(&servico)));
        Self { app, servico }
    }

    pub async fn reler_servico(&self) {
        self.teclado().await;
    }

    fn sem_esperar<F>(&self, f: impl FnOnce(AppHandle<R>) -> F)
    where
        F: std::future::Future<Output = Result<(), String>> + Send + 'static,
    {
        let pedido = f(self.app.clone());
        tauri::async_runtime::spawn(async move {
            if let Err(erro) = pedido.await {
                tracing::warn!(%erro, "aviso do Android");
            }
        });
    }
}

/// Evento `servico {ligado}` do Kotlin.
pub fn servico_mudou<R: Runtime>(app: &AppHandle<R>, v: &Value) {
    if let (Some(ligado), Some(s)) = (v["ligado"].as_bool(), app.try_state::<ServicoLigado>()) {
        s.0.store(ligado, Ordering::SeqCst);
    }
}

/// Pergunta onde guardar e copia para lá. `false` se a pessoa desistiu. Segura a thread.
#[cfg(target_os = "android")]
pub fn guardar(app: &AppHandle, nome: &str, de: &std::path::Path) -> Result<bool, String> {
    use tauri_plugin_dialog::DialogExt;
    use tauri_plugin_fs::{FsExt, OpenOptions};

    let Some(onde) = app.dialog().file().set_file_name(nome).blocking_save_file() else {
        return Ok(false);
    };
    let mut opcoes = OpenOptions::new();
    opcoes.write(true).truncate(true);
    let copiar = || {
        let mut de = std::fs::File::open(de)?;
        let mut para = app.fs().open(onde, opcoes)?;
        std::io::copy(&mut de, &mut para)?;
        para.sync_all()
    };
    copiar().map(|()| true).map_err(|e| e.to_string())
}

#[cfg(not(target_os = "android"))]
pub fn guardar(_: &AppHandle, _: &str, _: &std::path::Path) -> Result<bool, String> {
    Err("só existe no Android".into())
}

/// Janela de tipo desconhecido é erro: sem saber o que está na tela, nada é tocado.
fn janela(v: JanelaVista) -> Result<Janela, String> {
    let tipo = match v.tipo.as_str() {
        "app" => TipoJanela::App,
        "teclado" => TipoJanela::Teclado,
        "sistema" => TipoJanela::Sistema,
        "sobreposicao" => TipoJanela::Sobreposicao,
        outro => return Err(format!("janela de tipo desconhecido: {outro}")),
    };
    Ok(Janela {
        pacote: v.pacote,
        tipo,
    })
}

#[async_trait::async_trait]
impl<R: Runtime> Executor for Ponte<R> {
    fn servico_ligado(&self) -> bool {
        self.servico.load(Ordering::SeqCst)
    }

    async fn janelas(&self) -> Result<Vec<Janela>, String> {
        let vistas = self.app.celular().janelas().await?.janelas;
        vistas.into_iter().map(janela).collect()
    }

    async fn titulo_ativo(&self) -> Option<String> {
        self.app.celular().janelas().await.ok()?.titulo_ativo
    }

    async fn executar(&self, a: &Acao) -> Result<Value, String> {
        self.app.celular().executar(a).await
    }
}

#[async_trait::async_trait]
impl<R: Runtime> Aparelho for Ponte<R> {
    async fn teclado(&self) -> &'static str {
        match self.app.celular().estado().await {
            Ok(e) => {
                self.servico.store(e.servico, Ordering::SeqCst);
                match (e.teclado_atual, e.teclado_ligado) {
                    (true, _) => "atual",
                    (false, true) => "ligado",
                    (false, false) => "desligado",
                }
            }
            Err(erro) => {
                tracing::warn!(%erro, "estado do Android");
                "desligado"
            }
        }
    }

    async fn primeiro_plano(&self, ligar: bool) -> Result<(), String> {
        self.app
            .celular()
            .primeiro_plano(ligar, TITULO, TEXTO_CONTROLE)
            .await
    }
}

impl<R: Runtime> Avisador for Ponte<R> {
    fn aprovacao(&self, bot: &str, id: &str) {
        let (texto, id) = (format!("O bot {bot} espera sua resposta"), id.to_string());
        self.sem_esperar(
            |app| async move { app.celular().avisar(&id, TITULO, &texto).await.map(drop) },
        );
    }

    fn retirar(&self, id: &str) {
        let id = id.to_string();
        self.sem_esperar(|app| async move { app.celular().retirar_aviso(&id).await });
    }

    fn fora_do_alcance(&self) {
        self.sem_esperar(|app| async move {
            let texto = "Seu PC não responde há mais de 5 minutos";
            app.celular()
                .avisar(AVISO_FORA, TITULO, texto)
                .await
                .map(drop)
        });
    }
}

#[cfg(target_os = "android")]
mod keystore {
    use std::sync::Arc;

    use android_native_keyring_store::by_store::Store;
    use keyring_core::api::CredentialStoreApi;
    use keyring_core::{Entry, Error};
    use zylos_celular_nucleo::cofre::Cofre;
    use zylos_celular_nucleo::ErroNucleo;

    const SERVICO: &str = "dev.zylos.celular";

    /// Cada valor é cifrado com uma chave que não sai do Keystore. Se ele falhar, o app falha:
    /// nunca há cópia em arquivo comum.
    pub struct CofreKeystore(Arc<Store>);

    fn erro(e: Error) -> ErroNucleo {
        ErroNucleo::Cofre(e.to_string())
    }

    impl CofreKeystore {
        pub fn abrir() -> Result<Self, ErroNucleo> {
            Store::new().map(Self).map_err(erro)
        }

        fn entrada(&self, nome: &str) -> Result<Entry, ErroNucleo> {
            self.0.build(SERVICO, nome, None).map_err(erro)
        }
    }

    impl Cofre for CofreKeystore {
        fn guardar(&self, nome: &str, valor: &str) -> Result<(), ErroNucleo> {
            self.entrada(nome)?.set_password(valor).map_err(erro)
        }

        fn ler(&self, nome: &str) -> Result<Option<String>, ErroNucleo> {
            match self.entrada(nome)?.get_password() {
                Ok(v) => Ok(Some(v)),
                Err(Error::NoEntry) => Ok(None),
                Err(e) => Err(erro(e)),
            }
        }

        fn apagar(&self, nome: &str) -> Result<(), ErroNucleo> {
            match self.entrada(nome)?.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => Ok(()),
                Err(e) => Err(erro(e)),
            }
        }
    }
}
#[cfg(target_os = "android")]
pub use keystore::CofreKeystore;

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn janela_de_tipo_desconhecido_e_erro() {
        let vista = |tipo: &str| JanelaVista {
            pacote: "com.exemplo.app".into(),
            tipo: tipo.into(),
        };
        assert_eq!(janela(vista("sistema")).unwrap().tipo, TipoJanela::Sistema);
        assert!(janela(vista("ampliacao")).is_err());
    }
}
