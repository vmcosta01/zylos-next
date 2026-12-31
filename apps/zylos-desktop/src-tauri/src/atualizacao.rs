//! Atualizador assinado (19.E1).
//!
//! O `release.yml` assina os pacotes com `TAURI_SIGNING_PRIVATE_KEY` e publica o `latest.json`;
//! a chave pública está no `tauri.conf.json` e o plugin recusa qualquer pacote que não bata com
//! ela. O app procura uma versão nova 30 segundos depois de abrir e a cada 6 horas (se a pessoa
//! não desligou), baixa em segundo plano e avisa. A versão nova entra com "Reiniciar agora" em
//! Preferências ou sozinha quando o app fecha.
//!
//! Canais: o estável lê o `latest.json` do último release; o beta lê o do release fixo
//! `canal-beta`, que o `release.yml` atualiza em toda tag (as de teste e as finais).
//!
//! Desligado na versão de desenvolvimento e no Linux instalado pelo `.deb` (quem atualiza é o
//! gerenciador de pacotes). `ZYLOS_ATUALIZACAO_URL` troca o endereço e liga o atualizador
//! mesmo assim (auditoria e testes).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::config::CanalAtualizacao;

pub const ENDPOINT_ESTAVEL: &str =
    "https://github.com/vmcosta01/zylos-next/releases/latest/download/latest.json";
pub const ENDPOINT_BETA: &str =
    "https://github.com/vmcosta01/zylos-next/releases/download/canal-beta/latest.json";
/// Endereço trocado (auditoria e testes).
pub const VAR_ENDPOINT: &str = "ZYLOS_ATUALIZACAO_URL";
/// Evento com o [`Estado`] novo, para a tela de Preferências.
pub const EVENTO: &str = "zylos:atualizacao";
pub const PRIMEIRA_PROCURA: Duration = Duration::from_secs(30);
pub const INTERVALO: Duration = Duration::from_secs(6 * 60 * 60);

/// O que o atualizador está fazendo.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "fase", rename_all = "snake_case")]
pub enum Estado {
    Desligado {
        motivo: String,
    },
    Parado,
    Procurando,
    EmDia {
        verificado_em: u64,
    },
    Baixando {
        versao: String,
        notas: Option<String>,
        baixado: u64,
        total: Option<u64>,
    },
    Pronta {
        versao: String,
        notas: Option<String>,
    },
    /// Versão pronta, esperando os trabalhos terminarem (79.8).
    Esperando {
        versao: String,
        trabalhos: usize,
    },
    Erro {
        mensagem: String,
    },
}

/// Por que o atualizador não roda neste app, se não roda.
pub fn motivo_desligado(
    desenvolvimento: bool,
    so: &str,
    appimage: bool,
    endereco_trocado: bool,
) -> Option<&'static str> {
    if endereco_trocado {
        return None;
    }
    if desenvolvimento {
        return Some("versão de desenvolvimento: atualize pelo código");
    }
    if so == "linux" && !appimage {
        return Some("instalado pelo pacote .deb: atualize pelo gerenciador de pacotes");
    }
    None
}

/// Endereço do `latest.json` do canal.
pub fn endpoint(canal: CanalAtualizacao, trocado: Option<&str>) -> String {
    if let Some(t) = trocado.filter(|t| !t.trim().is_empty()) {
        return t.trim().to_string();
    }
    match canal {
        CanalAtualizacao::Estavel => ENDPOINT_ESTAVEL,
        CanalAtualizacao::Beta => ENDPOINT_BETA,
    }
    .to_string()
}

fn trocado() -> Option<String> {
    std::env::var(VAR_ENDPOINT)
        .ok()
        .filter(|s| !s.trim().is_empty())
}

fn agora_unix() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Estado do atualizador, guardado no app (`app.manage`).
pub struct Atualizador {
    estado: Mutex<Estado>,
    pronta: Mutex<Option<(Update, Vec<u8>)>>,
    ocupado: AtomicBool,
    esperando: AtomicBool,
}

impl Atualizador {
    pub fn novo() -> Arc<Self> {
        let motivo = motivo_desligado(
            cfg!(debug_assertions),
            std::env::consts::OS,
            std::env::var_os("APPIMAGE").is_some(),
            trocado().is_some(),
        );
        Arc::new(Self {
            estado: Mutex::new(match motivo {
                Some(m) => Estado::Desligado { motivo: m.into() },
                None => Estado::Parado,
            }),
            pronta: Mutex::new(None),
            ocupado: AtomicBool::new(false),
            esperando: AtomicBool::new(false),
        })
    }

    pub fn estado(&self) -> Estado {
        self.estado
            .lock()
            .map(|e| e.clone())
            .unwrap_or(Estado::Parado)
    }

    /// Cancela a espera: volta a `Pronta` com a versão e as notas guardadas.
    pub fn cancelar_espera<R: Runtime>(&self, app: &AppHandle<R>) {
        self.esperando.store(false, Ordering::SeqCst);
        if let Some((versao, notas)) = self.versao_pronta() {
            self.mudar(app, Estado::Pronta { versao, notas });
        }
    }

    /// Marca a espera; `false` se já havia uma.
    pub fn comecar_espera(&self) -> bool {
        !self.esperando.swap(true, Ordering::SeqCst)
    }

    /// Volta `true` quando os trabalhos terminarem e `false` se a espera for cancelada.
    pub async fn esperar<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        st: &crate::estado::AppState,
    ) -> bool {
        use crate::andamento::{do_app, Leitura};
        while self.esperando.load(Ordering::SeqCst) {
            // Sem resposta do gateway a espera segue, sem número.
            let trabalhos = match do_app(st).await {
                Leitura::Livre => return self.esperando.swap(false, Ordering::SeqCst),
                Leitura::Ativos(t) => t.len(),
                Leitura::NaoSei(_) => 0,
            };
            if let (true, Some((versao, _))) =
                (self.esperando.load(Ordering::SeqCst), self.versao_pronta())
            {
                self.mudar(app, Estado::Esperando { versao, trabalhos });
            }
            tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        }
        false
    }

    fn versao_pronta(&self) -> Option<(String, Option<String>)> {
        let pronta = self.pronta.lock().ok()?;
        let (u, _) = pronta.as_ref()?;
        Some((u.version.clone(), u.body.clone()))
    }

    fn desligado(&self) -> bool {
        matches!(self.estado(), Estado::Desligado { .. })
    }

    pub(crate) fn mudar<R: Runtime>(&self, app: &AppHandle<R>, novo: Estado) {
        if let Ok(mut e) = self.estado.lock() {
            *e = novo.clone();
        }
        let _ = app.emit(EVENTO, novo);
    }

    /// Procura, baixa e deixa pronta. Um pedido por vez; o segundo só devolve o estado.
    pub async fn procurar<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        canal: CanalAtualizacao,
    ) -> Estado {
        if self.desligado()
            || matches!(
                self.estado(),
                Estado::Pronta { .. } | Estado::Esperando { .. }
            )
        {
            return self.estado();
        }
        if self.ocupado.swap(true, Ordering::SeqCst) {
            return self.estado();
        }
        let fim = self.procurar_dentro(app, canal).await;
        self.mudar(app, fim.clone());
        self.ocupado.store(false, Ordering::SeqCst);
        fim
    }

    async fn procurar_dentro<R: Runtime>(
        &self,
        app: &AppHandle<R>,
        canal: CanalAtualizacao,
    ) -> Estado {
        self.mudar(app, Estado::Procurando);
        let url = endpoint(canal, trocado().as_deref());
        let erro = |e: String| Estado::Erro { mensagem: e };
        let Ok(url) = url.parse() else {
            return erro(format!("endereço de atualização inválido: {url}"));
        };
        let atualizador = match app
            .updater_builder()
            .endpoints(vec![url])
            .and_then(|b| b.timeout(Duration::from_secs(60)).build())
        {
            Ok(a) => a,
            Err(e) => return erro(format!("atualizador: {e}")),
        };
        let update = match atualizador.check().await {
            Ok(Some(u)) => u,
            Ok(None) => {
                return Estado::EmDia {
                    verificado_em: agora_unix(),
                }
            }
            Err(e) => return erro(format!("não deu para procurar atualização: {e}")),
        };
        let (versao, notas) = (update.version.clone(), update.body.clone());
        tracing::info!("atualização {versao} encontrada; baixando");
        let mut baixado = 0u64;
        let mut ultimo_aviso = 0u64;
        let bytes = update
            .download(
                |n, total| {
                    baixado += n as u64;
                    // Um evento a cada 1 MB basta para a barra.
                    if baixado - ultimo_aviso >= 1 << 20 {
                        ultimo_aviso = baixado;
                        self.mudar(
                            app,
                            Estado::Baixando {
                                versao: versao.clone(),
                                notas: notas.clone(),
                                baixado,
                                total,
                            },
                        );
                    }
                },
                || {},
            )
            .await;
        match bytes {
            Ok(b) => {
                if let Ok(mut p) = self.pronta.lock() {
                    *p = Some((update, b));
                }
                avisar_pronta(app, &versao);
                Estado::Pronta { versao, notas }
            }
            // Assinatura que não bate também cai aqui: nada é instalado.
            Err(e) => erro(format!("não deu para baixar a versão {versao}: {e}")),
        }
    }

    /// Há uma versão baixada esperando para instalar.
    pub fn tem_pronta(&self) -> bool {
        self.pronta.lock().map(|p| p.is_some()).unwrap_or(false)
    }

    /// Instala a versão baixada. `false` = não havia nada pronto.
    pub fn instalar(&self) -> Result<bool, String> {
        let Some((u, bytes)) = self.pronta.lock().ok().and_then(|mut p| p.take()) else {
            return Ok(false);
        };
        tracing::info!("instalando a versão {}", u.version);
        u.install(bytes)
            .map_err(|e| format!("não deu para instalar a versão {}: {e}", u.version))?;
        Ok(true)
    }
}

fn avisar_pronta<R: Runtime>(app: &AppHandle<R>, versao: &str) {
    use tauri_plugin_notification::NotificationExt;
    crate::bandeja::dica(app, &format!("Zylos {versao} pronta para instalar"));
    let _ = app
        .notification()
        .builder()
        .title("Zylos")
        .body(format!(
            "A versão {versao} foi baixada. Ela entra quando você fechar o Zylos, ou agora em \
             Preferências → Atualizações."
        ))
        .show();
}

/// Procura na partida (depois de 30 s) e a cada 6 horas, se a pessoa deixou.
pub fn iniciar<R: Runtime>(app: AppHandle<R>, atualizador: Arc<Atualizador>) {
    if atualizador.desligado() {
        tracing::info!("atualizador desligado: {:?}", atualizador.estado());
        return;
    }
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(PRIMEIRA_PROCURA).await;
        loop {
            let cfg = app
                .try_state::<crate::estado::AppState>()
                .map(|s| s.config());
            if let Some(cfg) = cfg.filter(|c| c.procurar_atualizacoes) {
                let fim = atualizador.procurar(&app, cfg.canal_atualizacao).await;
                tracing::info!("procura de atualização: {fim:?}");
                if matches!(fim, Estado::Pronta { .. }) {
                    return;
                }
            }
            tokio::time::sleep(INTERVALO).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn so_roda_onde_consegue_instalar() {
        assert!(motivo_desligado(true, "windows", false, false).is_some());
        assert!(motivo_desligado(false, "linux", false, false)
            .unwrap()
            .contains(".deb"));
        assert_eq!(motivo_desligado(false, "linux", true, false), None);
        assert_eq!(motivo_desligado(false, "windows", false, false), None);
        assert_eq!(motivo_desligado(false, "macos", false, false), None);
        // Endereço trocado liga em qualquer caso (auditoria).
        assert_eq!(motivo_desligado(true, "linux", false, true), None);
    }

    #[test]
    fn endereco_por_canal() {
        assert_eq!(endpoint(CanalAtualizacao::Estavel, None), ENDPOINT_ESTAVEL);
        assert_eq!(endpoint(CanalAtualizacao::Beta, None), ENDPOINT_BETA);
        assert_eq!(
            endpoint(CanalAtualizacao::Beta, Some(" http://127.0.0.1:9/l.json ")),
            "http://127.0.0.1:9/l.json"
        );
        assert_eq!(
            endpoint(CanalAtualizacao::Estavel, Some("")),
            ENDPOINT_ESTAVEL
        );
    }

    #[test]
    fn estado_vai_para_a_tela_com_a_fase() {
        let v = serde_json::to_value(Estado::Pronta {
            versao: "1.1.0".into(),
            notas: Some("novidades".into()),
        })
        .unwrap();
        assert_eq!(v["fase"], "pronta");
        assert_eq!(v["versao"], "1.1.0");
    }
}
