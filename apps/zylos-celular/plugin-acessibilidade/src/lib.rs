//! Ponte entre o app do celular e o Android (F29, etapas E e F): ler e tocar na tela pelo
//! serviço de acessibilidade, teclado do zylos, serviço em primeiro plano e avisos.
//!
//! O Kotlin em `android/` só executa; toda decisão (travas, prazos, PIN) fica no núcleo em
//! Rust. A página não tem acesso a nada daqui. Fora do Android as chamadas devolvem erro,
//! para o app compilar e ser testado no Linux.

use serde::Deserialize;
use serde_json::{json, Value};
use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};
use zylos_celular_canal::Acao;

#[cfg(target_os = "android")]
const PACOTE: &str = "dev.zylos.celular";

/// Situação do que a pessoa liga nos ajustes do Android.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Estado {
    pub servico: bool,
    pub teclado_ligado: bool,
    pub teclado_atual: bool,
    pub notificacoes: bool,
    pub primeiro_plano: bool,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct JanelaVista {
    pub pacote: String,
    /// `app`, `teclado`, `sistema` ou `sobreposicao`.
    pub tipo: String,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Janelas {
    pub janelas: Vec<JanelaVista>,
    #[serde(default)]
    pub titulo_ativo: Option<String>,
}

#[derive(Deserialize)]
struct Dados {
    #[serde(default)]
    dados: Value,
}

pub struct Celular<R: Runtime> {
    #[cfg(target_os = "android")]
    ponte: tauri::plugin::PluginHandle<R>,
    #[cfg(not(target_os = "android"))]
    _runtime: std::marker::PhantomData<fn() -> R>,
}

impl<R: Runtime> Celular<R> {
    #[cfg(target_os = "android")]
    async fn chamar<T: serde::de::DeserializeOwned>(
        &self,
        comando: &str,
        args: Value,
    ) -> Result<T, String> {
        use tauri::plugin::mobile::PluginInvokeError;
        self.ponte
            .run_mobile_plugin_async(comando, args)
            .await
            .map_err(|e| match e {
                // O texto do `reject` do Kotlin já é para a pessoa.
                PluginInvokeError::InvokeRejected(r) => {
                    r.message.unwrap_or_else(|| "o Android recusou".into())
                }
                outro => outro.to_string(),
            })
    }

    #[cfg(not(target_os = "android"))]
    async fn chamar<T: serde::de::DeserializeOwned>(
        &self,
        _comando: &str,
        _args: Value,
    ) -> Result<T, String> {
        Err("só funciona no Android".into())
    }

    pub async fn estado(&self) -> Result<Estado, String> {
        self.chamar("estado", json!({})).await
    }

    pub async fn janelas(&self) -> Result<Janelas, String> {
        self.chamar("janelas", json!({})).await
    }

    /// `dados` da ação, no formato de `zylos-celular-canal` (`null` quando não há o que ler).
    pub async fn executar(&self, acao: &Acao) -> Result<Value, String> {
        let r: Dados = self.chamar("executar", json!({ "acao": acao })).await?;
        Ok(r.dados)
    }

    /// Abre os ajustes do Android: `acessibilidade`, `teclado` ou `avisos`.
    pub async fn abrir_ajustes(&self, qual: &str) -> Result<(), String> {
        self.sem_resposta("abrirAjustes", json!({ "qual": qual }))
            .await
    }

    /// Liga ou desliga o serviço em primeiro plano, com o botão Parar na notificação.
    pub async fn primeiro_plano(
        &self,
        ligar: bool,
        titulo: &str,
        texto: &str,
    ) -> Result<(), String> {
        self.sem_resposta(
            "primeiroPlano",
            json!({ "ligar": ligar, "titulo": titulo, "texto": texto }),
        )
        .await
    }

    /// Mostra um aviso; `false` se a pessoa não permitiu notificações.
    pub async fn avisar(&self, id: &str, titulo: &str, texto: &str) -> Result<bool, String> {
        #[derive(Deserialize)]
        struct Aviso {
            mostrado: bool,
        }
        let args = json!({ "id": id, "titulo": titulo, "texto": texto });
        let r: Aviso = self.chamar("avisar", args).await?;
        Ok(r.mostrado)
    }

    pub async fn retirar_aviso(&self, id: &str) -> Result<(), String> {
        self.sem_resposta("retirarAviso", json!({ "id": id })).await
    }

    /// Pergunta uma vez se o app pode mostrar notificações (Android 13 em diante).
    pub async fn pedir_notificacoes(&self) -> Result<(), String> {
        self.sem_resposta("requestPermissions", json!({})).await
    }

    async fn sem_resposta(&self, comando: &str, args: Value) -> Result<(), String> {
        self.chamar::<Value>(comando, args).await.map(drop)
    }

    /// Ouve um evento do Android (`servico`, `parar`, `abrir`, `compartilhado`) direto no
    /// Rust: o Parar da notificação não pode depender da página estar viva.
    pub async fn ouvir(
        &self,
        evento: &str,
        f: impl FnMut(Value) + Send + 'static,
    ) -> Result<(), String> {
        let f = std::sync::Mutex::new(f);
        let canal = tauri::ipc::Channel::<Value>::new(move |corpo| {
            let v = corpo.deserialize::<Value>()?;
            let mut f = f.lock().unwrap_or_else(|e| e.into_inner());
            (*f)(v);
            Ok(())
        });
        self.sem_resposta(
            "registerListener",
            json!({ "event": evento, "handler": canal }),
        )
        .await
    }
}

/// Acesso ao [`Celular`] a partir do app, da janela ou do `AppHandle`.
pub trait CelularExt<R: Runtime> {
    fn celular(&self) -> &Celular<R>;
}

impl<R: Runtime, T: Manager<R>> CelularExt<R> for T {
    fn celular(&self) -> &Celular<R> {
        self.state::<Celular<R>>().inner()
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("zylos-celular")
        .setup(|app, _api| {
            #[cfg(target_os = "android")]
            let celular = Celular {
                ponte: _api.register_android_plugin(PACOTE, "CelularPlugin")?,
            };
            #[cfg(not(target_os = "android"))]
            let celular = Celular::<R> {
                _runtime: std::marker::PhantomData,
            };
            app.manage(celular);
            Ok(())
        })
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As chaves que o `Plugin.kt` e o `ServicoAcessibilidade.kt` escrevem.
    #[test]
    fn le_as_respostas_do_kotlin() {
        let e: Estado = serde_json::from_value(json!({
            "servico": true, "teclado_ligado": true, "teclado_atual": false,
            "notificacoes": true, "primeiro_plano": false
        }))
        .unwrap();
        assert!(e.servico && !e.teclado_atual);
        let j: Janelas = serde_json::from_value(json!({
            "janelas": [{ "pacote": "com.exemplo.app", "tipo": "app" }]
        }))
        .unwrap();
        assert_eq!(j.janelas[0].tipo, "app");
        assert_eq!(j.titulo_ativo, None);
        let d: Dados = serde_json::from_value(json!({})).unwrap();
        assert_eq!(d.dados, Value::Null);
    }
}
