//! F49.13: prazo de guarda (LGPD) do que as reuniões deixam no disco.
//!
//! Atas (e, com a F49.14, gravações) ficam em `<casa do zylos>/salas/<sala>/`. **Por padrão
//! nada é apagado** (decisão do Victor, 2026-12-16: as atas ficam guardadas para sempre).
//! Só com `ZYLOS_SALA_GUARDA_DIAS` definido, o arquivo mais velho que esse prazo é apagado e
//! a pasta que fica vazia sai também. Cada exclusão vai para a auditoria (`GET /api/v1/auditoria`) com a ação
//! `sala.guarda.apagar`, o tenant da sala e o caminho relativo. A varredura roda 1 minuto
//! depois da subida e depois a cada [`INTERVALO`].
//!
//! Só olha pastas com nome hexadecimal (ids de sala gerados pelo servidor), nunca segue link
//! e nunca toca na agenda (`salas/agenda.json`), que tem o próprio prazo.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use crate::sala_api::SalasApi;

/// Maior prazo aceito (10 anos).
pub const DIAS_MAXIMO: u64 = 3650;
/// De quanto em quanto tempo a varredura roda.
pub const INTERVALO: Duration = Duration::from_secs(6 * 3600);
/// Arquivo com o tenant da sala (não vence sozinho: sai com a pasta).
pub const ARQUIVO_DONO: &str = "sala.json";
/// Tenant registrado quando a sala não deixou `sala.json`.
const TENANT_DESCONHECIDO: &str = "desconhecido";

/// Prazo de `ZYLOS_SALA_GUARDA_DIAS` (de 1 a [`DIAS_MAXIMO`]). Sem a variável, ou com valor
/// que não presta, `None`: guarda para sempre.
pub fn dias_de(valor: Option<String>) -> Option<u64> {
    valor
        .and_then(|v| v.trim().parse::<u64>().ok())
        .filter(|d| (1..=DIAS_MAXIMO).contains(d))
}

/// Um arquivo apagado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Apagado {
    /// Id da sala.
    pub sala: String,
    /// Tenant da sala (ou `desconhecido`).
    pub tenant: String,
    /// Caminho relativo a `salas/`.
    pub caminho: String,
}

fn id_de_sala(nome: &str) -> bool {
    !nome.is_empty() && nome.len() <= 64 && nome.bytes().all(|c| c.is_ascii_hexdigit())
}

fn tenant_da_pasta(dir: &Path) -> String {
    std::fs::read(dir.join(ARQUIVO_DONO))
        .ok()
        .and_then(|b| serde_json::from_slice::<serde_json::Value>(&b).ok())
        .and_then(|v| v.get("tenant")?.as_str().map(str::to_string))
        .unwrap_or_else(|| TENANT_DESCONHECIDO.to_string())
}

/// Apaga o que venceu em `raiz` (a pasta `salas/`). `agora` e `prazo` vêm de fora para o
/// teste não depender do relógio.
pub fn varrer(raiz: &Path, agora: SystemTime, prazo: Duration) -> Vec<Apagado> {
    let mut apagados = Vec::new();
    let Ok(salas) = std::fs::read_dir(raiz) else {
        return apagados;
    };
    for e in salas.flatten() {
        let nome = e.file_name().to_string_lossy().into_owned();
        let Ok(tipo) = e.file_type() else { continue };
        if !tipo.is_dir() || tipo.is_symlink() || !id_de_sala(&nome) {
            continue;
        }
        let dir = e.path();
        let tenant = tenant_da_pasta(&dir);
        let Ok(arquivos) = std::fs::read_dir(&dir) else {
            continue;
        };
        let mut restam = 0usize;
        for a in arquivos.flatten() {
            let arq = a.file_name().to_string_lossy().into_owned();
            let Ok(t) = a.file_type() else {
                restam += 1;
                continue;
            };
            if !t.is_file() || arq == ARQUIVO_DONO {
                restam += 1;
                continue;
            }
            let velho = a
                .metadata()
                .and_then(|m| m.modified())
                .ok()
                .and_then(|m| agora.duration_since(m).ok())
                .is_some_and(|idade| idade > prazo);
            if !velho {
                restam += 1;
                continue;
            }
            match std::fs::remove_file(a.path()) {
                Ok(()) => apagados.push(Apagado {
                    sala: nome.clone(),
                    tenant: tenant.clone(),
                    caminho: format!("{nome}/{arq}"),
                }),
                Err(err) => {
                    restam += 1;
                    tracing::warn!("prazo de guarda: {nome}/{arq} não foi apagado: {err}");
                }
            }
        }
        if restam == 0 || (restam == 1 && dir.join(ARQUIVO_DONO).is_file()) {
            let _ = std::fs::remove_file(dir.join(ARQUIVO_DONO));
            let _ = std::fs::remove_dir(&dir);
        }
    }
    apagados
}

fn raiz() -> PathBuf {
    zylos_pensar::casa_zylos(&crate::bots_api::ambiente).join("salas")
}

/// Uma varredura com auditoria.
pub async fn girar(
    api: &SalasApi,
    auditoria: &crate::auditoria::Auditoria,
    raiz: PathBuf,
    prazo: Duration,
) -> Vec<Apagado> {
    let apagados =
        match tokio::task::spawn_blocking(move || varrer(&raiz, SystemTime::now(), prazo)).await {
            Ok(v) => v,
            Err(e) => {
                tracing::error!("prazo de guarda: a varredura parou no meio: {e}");
                return Vec::new();
            }
        };
    for a in &apagados {
        api.esquecer_ata(&a.sala);
        tracing::info!(sala = %a.sala, arquivo = %a.caminho, "prazo de guarda: apagado");
        auditoria
            .registrar(&a.tenant, "zylos", "sala.guarda.apagar", &a.caminho, 200)
            .await;
    }
    apagados
}

/// Liga a varredura periódica. Sem a auditoria (gateway sem o motor das execuções) não
/// apaga nada: exclusão sem registro não vale.
pub fn ligar(api: SalasApi) {
    if tokio::runtime::Handle::try_current().is_err() {
        return;
    }
    let Some(auditoria) = api.motor().map(|m| m.seguranca.auditoria.clone()) else {
        tracing::warn!("prazo de guarda desligado: sem auditoria");
        return;
    };
    let Some(dias) = dias_de(std::env::var("ZYLOS_SALA_GUARDA_DIAS").ok()) else {
        tracing::info!("prazo de guarda desligado: atas e gravações ficam guardadas para sempre");
        return;
    };
    let prazo = Duration::from_secs(dias * 24 * 3600);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(60)).await;
        let mut t = tokio::time::interval(INTERVALO);
        loop {
            t.tick().await;
            girar(&api, &auditoria, raiz(), prazo).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn envelhecer(p: &Path, dias: u64) {
        let f = std::fs::File::options().write(true).open(p).unwrap();
        f.set_modified(SystemTime::now() - Duration::from_secs(dias * 24 * 3600))
            .unwrap();
    }

    #[test]
    fn apaga_so_o_que_venceu_e_diz_de_quem_era() {
        let dir = tempfile::tempdir().unwrap();
        let raiz = dir.path();
        let a = raiz.join("ab12");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::write(a.join(ARQUIVO_DONO), r#"{"tenant":"t1"}"#).unwrap();
        std::fs::write(a.join("ata-velha.md"), "x").unwrap();
        std::fs::write(a.join("ata-nova.md"), "y").unwrap();
        envelhecer(&a.join("ata-velha.md"), 31);
        envelhecer(&a.join("ata-nova.md"), 29);
        // Pasta que não é sala e a agenda não são tocadas, mesmo velhas.
        std::fs::create_dir_all(raiz.join("outra-coisa")).unwrap();
        std::fs::write(raiz.join("outra-coisa/x.md"), "z").unwrap();
        envelhecer(&raiz.join("outra-coisa/x.md"), 400);
        std::fs::write(raiz.join("agenda.json"), "{}").unwrap();
        envelhecer(&raiz.join("agenda.json"), 400);

        let prazo = Duration::from_secs(30 * 24 * 3600);
        let v = varrer(raiz, SystemTime::now(), prazo);
        assert_eq!(
            v,
            vec![Apagado {
                sala: "ab12".into(),
                tenant: "t1".into(),
                caminho: "ab12/ata-velha.md".into(),
            }]
        );
        assert!(a.join("ata-nova.md").exists());
        assert!(raiz.join("outra-coisa/x.md").exists());
        assert!(raiz.join("agenda.json").exists());

        // Quando a última vence, a pasta sai inteira (com o sala.json).
        envelhecer(&a.join("ata-nova.md"), 31);
        let v = varrer(raiz, SystemTime::now(), prazo);
        assert_eq!(v.len(), 1);
        assert!(!a.exists());
    }

    #[test]
    fn sem_sala_json_o_tenant_e_desconhecido() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("cd34");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::write(a.join("ata.json"), "{}").unwrap();
        envelhecer(&a.join("ata.json"), 40);
        let v = varrer(
            dir.path(),
            SystemTime::now(),
            Duration::from_secs(30 * 86400),
        );
        assert_eq!(v[0].tenant, "desconhecido");
    }

    #[test]
    fn prazo_do_ambiente() {
        assert_eq!(dias_de(None), None, "padrão: guarda para sempre");
        assert_eq!(dias_de(Some("7".into())), Some(7));
        assert_eq!(dias_de(Some("0".into())), None);
        assert_eq!(dias_de(Some("abc".into())), None);
        assert_eq!(dias_de(Some("99999".into())), None);
    }

    #[tokio::test]
    async fn varredura_registra_na_auditoria() {
        let dir = tempfile::tempdir().unwrap();
        let a = dir.path().join("ef56");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::write(a.join(ARQUIVO_DONO), r#"{"tenant":"t9"}"#).unwrap();
        std::fs::write(a.join("ata.md"), "x").unwrap();
        envelhecer(&a.join("ata.md"), 45);
        let aud = crate::auditoria::Auditoria::novo(dir.path().join("auditoria.db"));
        let v = girar(
            &SalasApi::default(),
            &aud,
            dir.path().to_path_buf(),
            Duration::from_secs(30 * 86400),
        )
        .await;
        assert_eq!(v.len(), 1);
        assert!(!a.exists());
        assert_eq!(
            aud.registros("t9").await,
            vec![("sala.guarda.apagar".to_string(), "ef56/ata.md".to_string())]
        );
    }
}
