//! Os comandos que a página chama. Cada um é uma chamada do núcleo mais o texto do erro.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::{json, Value};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_zylos_celular::CelularExt;
use zylos_celular_nucleo::pareamento::TelaAberta;
use zylos_celular_nucleo::sessao::{
    Celular, ConviteLido, EstadoControle, EstadoVinculo, Pareado, PinConferido, Sondagem,
};
use zylos_celular_nucleo::ErroNucleo;

use crate::PedidoPendente;

type Nucleo<'a> = State<'a, Arc<Celular>>;

/// Diz o que fazer, em português. O detalhe técnico fica no log.
fn texto_do_erro(e: ErroNucleo) -> String {
    match &e {
        ErroNucleo::OutraIdentidade => {
            "O PC respondeu com outra identidade. Gere um QR novo no PC e pareie de novo.".into()
        }
        ErroNucleo::ForaDoAlcance(detalhe) => {
            tracing::info!(detalhe, "PC fora do alcance");
            "O PC não respondeu. Confira se ele está ligado e na mesma rede do celular.".into()
        }
        ErroNucleo::Desconectado => "O PC não reconhece mais este celular. Pareie de novo.".into(),
        ErroNucleo::Codigo => "Código errado ou vencido. Gere outro no PC.".into(),
        ErroNucleo::Espere(s) => format!("Muitas tentativas. Espere {s} segundos."),
        ErroNucleo::Recusado(m) | ErroNucleo::Convite(m) => com_maiuscula(m),
        ErroNucleo::Cofre(detalhe) => {
            tracing::error!(detalhe, "cofre do aparelho");
            "O cofre do celular falhou. Feche o app e abra de novo.".into()
        }
        ErroNucleo::Interno(detalhe) => {
            tracing::error!(detalhe, "falha interna");
            "Algo falhou no app. Feche e abra de novo.".into()
        }
        ErroNucleo::SemPin
        | ErroNucleo::PinInvalido
        | ErroNucleo::PinErrado
        | ErroNucleo::PinTravado => com_maiuscula(&e.to_string()),
    }
}

fn com_maiuscula(m: &str) -> String {
    let mut letras = m.chars();
    match letras.next() {
        Some(l) => format!("{}{}.", l.to_uppercase(), letras.as_str()),
        None => String::new(),
    }
}

/// Roda fora das threads do tokio (o argon2 do PIN e a folha da biometria seguram a thread).
async fn em_bloco<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, ErroNucleo> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .unwrap_or_else(|e| Err(ErroNucleo::Interno(e.to_string())))
        .map_err(texto_do_erro)
}

#[tauri::command]
pub async fn vinculo_estado(nucleo: Nucleo<'_>) -> Result<EstadoVinculo, String> {
    nucleo.vinculo_estado().await.map_err(texto_do_erro)
}

#[tauri::command]
pub async fn convite_ler(nucleo: Nucleo<'_>, texto: String) -> Result<ConviteLido, String> {
    nucleo.convite_ler(&texto).map_err(texto_do_erro)
}

#[tauri::command]
pub async fn convite_sondar(nucleo: Nucleo<'_>, endereco: String) -> Result<Sondagem, String> {
    nucleo
        .convite_sondar(&endereco)
        .await
        .map_err(texto_do_erro)
}

#[tauri::command]
pub async fn parear(
    nucleo: Nucleo<'_>,
    nome: String,
    codigo: Option<String>,
) -> Result<Pareado, String> {
    nucleo
        .parear(&nome, codigo.as_deref())
        .await
        .map_err(texto_do_erro)
}

#[tauri::command]
pub async fn pin_criar(app: AppHandle, nucleo: Nucleo<'_>, pin: String) -> Result<(), String> {
    let nucleo = Arc::clone(&nucleo);
    em_bloco(move || nucleo.pin_criar(&pin)).await?;
    // Fim do pareamento: é quando os avisos de aprovação passam a fazer sentido.
    tauri::async_runtime::spawn(async move {
        if let Err(erro) = app.celular().pedir_notificacoes().await {
            tracing::warn!(%erro, "não pediu a permissão de avisos");
        }
    });
    Ok(())
}

#[tauri::command]
pub async fn pin_conferir(nucleo: Nucleo<'_>, pin: String) -> Result<PinConferido, String> {
    let nucleo = Arc::clone(&nucleo);
    em_bloco(move || nucleo.pin_conferir(&pin)).await
}

/// `{ certo }`; cancelar a folha do Android é `false`, não erro.
#[cfg(target_os = "android")]
#[tauri::command]
pub async fn biometria(app: AppHandle, nucleo: Nucleo<'_>) -> Result<Value, String> {
    use tauri_plugin_biometric::{AuthOptions, BiometricExt};
    let nucleo = Arc::clone(&nucleo);
    em_bloco(move || {
        let opcoes = AuthOptions {
            // O PIN do aparelho não serve: quem o conhece não é, por isso, dono do zylos.
            allow_device_credential: false,
            cancel_title: Some("Usar o PIN".into()),
            title: Some("Zylos".into()),
            ..AuthOptions::default()
        };
        let passou = app
            .biometric()
            .authenticate("Confirme que é você".into(), opcoes);
        if let Err(erro) = &passou {
            tracing::info!(%erro, "sem biometria");
        }
        Ok(json!({ "certo": passou.is_ok() && nucleo.biometria_certa()? }))
    })
    .await
}

#[cfg(not(target_os = "android"))]
#[tauri::command]
pub async fn biometria() -> Result<Value, String> {
    Err("A biometria só existe no Android.".into())
}

#[tauri::command]
pub async fn desparear(nucleo: Nucleo<'_>) -> Result<(), String> {
    nucleo.desparear().await.map_err(texto_do_erro)
}

#[tauri::command]
pub async fn controle_estado(nucleo: Nucleo<'_>) -> Result<EstadoControle, String> {
    nucleo.controle_estado().await.map_err(texto_do_erro)
}

#[tauri::command]
pub async fn controle_ligar(nucleo: Nucleo<'_>, ligar: bool) -> Result<EstadoControle, String> {
    nucleo.controle_ligar(ligar).await.map_err(texto_do_erro)
}

#[tauri::command]
pub async fn controle_parar(nucleo: Nucleo<'_>) -> Result<EstadoControle, String> {
    nucleo.controle_parar().await.map_err(texto_do_erro)
}

/// Abre a tela do PC com a liberação que o PIN ou a digital acabou de dar (95.1).
#[tauri::command]
pub async fn tela_abrir(nucleo: Nucleo<'_>, modo: String) -> Result<TelaAberta, String> {
    nucleo.tela_abrir(&modo).await.map_err(texto_do_erro)
}

/// Baixa um arquivo da pasta liberada no PC e pergunta onde guardar (95.4). `false` quando a
/// pessoa desiste de guardar. A cópia privada some nos dois casos.
#[tauri::command]
pub async fn arquivo_baixar(
    app: AppHandle,
    nucleo: Nucleo<'_>,
    arquivo: String,
) -> Result<bool, String> {
    let nome = arquivo.rsplit('/').next().unwrap_or_default().to_string();
    let falhou = |e: &dyn std::fmt::Display| {
        tracing::error!(erro = %e, "guardar o arquivo do PC");
        "Não consegui guardar o arquivo no celular.".to_string()
    };
    let pasta = app.path().app_cache_dir().map_err(|e| falhou(&e))?;
    std::fs::create_dir_all(&pasta).map_err(|e| falhou(&e))?;
    // Um nome por pedido: dois downloads juntos não se misturam.
    static VEZ: AtomicU32 = AtomicU32::new(0);
    let privado = Privado(pasta.join(format!("do-pc-{}", VEZ.fetch_add(1, Ordering::Relaxed))));

    let ultimo = Mutex::new(None::<Instant>);
    let avisar = |feito: u64, total: u64| {
        let Ok(mut ultimo) = ultimo.lock() else {
            return;
        };
        if feito < total && ultimo.is_some_and(|u| u.elapsed() < Duration::from_millis(300)) {
            return;
        }
        *ultimo = Some(Instant::now());
        let andamento = json!({ "feito": feito, "total": total });
        let _ = app.emit_to("main", "zylos:baixando", andamento);
    };
    nucleo
        .arquivo_baixar(&arquivo, &privado.0, avisar)
        .await
        .map_err(texto_do_erro)?;
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        crate::android::guardar(&app, &nome, &privado.0).map_err(|e| falhou(&e))
    })
    .await
    .map_err(|_| "O app parou no meio de guardar o arquivo.".to_string())?
}

/// Arquivo privado que some quando o pedido acaba, bem ou mal.
struct Privado(std::path::PathBuf);

impl Drop for Privado {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[tauri::command]
pub async fn proibidos_mudar(
    nucleo: Nucleo<'_>,
    pacote: String,
    proibir: bool,
) -> Result<EstadoControle, String> {
    nucleo
        .proibidos_mudar(&pacote, proibir)
        .await
        .map_err(texto_do_erro)
}

#[tauri::command]
pub async fn abrir_ajustes(app: AppHandle, qual: String) -> Result<(), String> {
    app.celular().abrir_ajustes(&qual).await
}

#[tauri::command]
pub async fn rascunho_pegar(nucleo: Nucleo<'_>) -> Result<Value, String> {
    Ok(json!({ "texto": nucleo.rascunho_pegar() }))
}

/// O que a notificação ou o botão rápido pediu para abrir, uma vez.
#[tauri::command]
pub async fn pedido_pendente(pedido: State<'_, PedidoPendente>) -> Result<Option<Value>, String> {
    Ok(pedido.0.lock().ok().and_then(|mut p| p.take()))
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn erro_diz_o_que_fazer_sem_detalhe_interno() {
        for e in [
            ErroNucleo::ForaDoAlcance("tcp 10.0.0.2 token=abc".into()),
            ErroNucleo::Cofre("token=abc".into()),
            ErroNucleo::Interno("token=abc".into()),
        ] {
            let t = texto_do_erro(e);
            assert!(!t.contains("abc") && t.ends_with('.'), "{t}");
        }
        let t = texto_do_erro(ErroNucleo::Recusado("este celular já tem um PIN".into()));
        assert_eq!(t, "Este celular já tem um PIN.");
        let t = texto_do_erro(ErroNucleo::PinTravado);
        assert_eq!(t, "PIN travado; destrave no PC.");
    }
}
