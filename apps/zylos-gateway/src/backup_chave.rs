//! F110.1: cópia de segurança trancada.
//!
//! - A chave da instalação fica em `<dados>/copia.chave`, só para o dono, e nunca vai na cópia.
//! - Enquanto a pessoa não guarda um código de recuperação, a cópia sai aberta, como antes: se
//!   já saísse trancada e o computador se perdesse, ninguém a abriria.
//! - `POST /sistema/copia/codigo` sorteia um código e o devolve uma vez, sem gravar nada.
//!   `POST /sistema/copia/trancar` `{codigo}` recebe de volta o código que a pessoa guardou e
//!   liga a tranca. As cópias abertas que já existem são trancadas na volta seguinte da agenda.
//! - Um código novo vale para as cópias seguintes; as antigas continuam com o código antigo.

use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use axum::{Json, Router};
use serde::{Deserialize, Serialize};
use serde_json::json;
use zylos_vault::copia::{self, Chave, ErroCopia, Escritor, Fechadura, Leitor};

pub const ARQUIVO: &str = "copia.chave";
/// Final do nome da cópia aberta e da trancada.
pub const ABERTA: &str = ".zip";
pub const TRANCADA: &str = ".zylos";

/// O que `copia.chave` guarda.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guardada {
    pub chave: Chave,
    /// Só existe depois que a pessoa guardou o código de recuperação.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fechadura: Option<Fechadura>,
}

impl Guardada {
    /// Um arquivo estragado é erro: trocar a chave por outra esconderia que as cópias já feitas
    /// passaram a pedir o código.
    pub fn ler(pasta: &Path) -> Result<Option<Self>, String> {
        let p = pasta.join(ARQUIVO);
        match std::fs::read(&p) {
            Ok(b) => serde_json::from_slice(&b)
                .map(Some)
                .map_err(|_| format!("{} está estragado", p.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", p.display())),
        }
    }

    pub fn gravar(&self, pasta: &Path) -> Result<(), String> {
        let gravar = || -> std::io::Result<()> {
            std::fs::create_dir_all(pasta)?;
            // O arquivo temporário já nasce só para o dono.
            let mut t = tempfile::NamedTempFile::new_in(pasta)?;
            t.write_all(&serde_json::to_vec(self)?)?;
            t.as_file().sync_all()?;
            t.persist(pasta.join(ARQUIVO))?;
            Ok(())
        };
        gravar().map_err(|e| format!("gravar a chave das cópias: {e}"))
    }

    pub fn ler_ou_criar(pasta: &Path) -> Result<Self, String> {
        if let Some(g) = Self::ler(pasta)? {
            return Ok(g);
        }
        let g = Self {
            chave: Chave::nova(),
            fechadura: None,
        };
        g.gravar(pasta)?;
        Ok(g)
    }
}

/// A chave e a fechadura, se as cópias desta pasta saem trancadas.
pub fn tranca(pasta: &Path) -> Result<Option<(Chave, Fechadura)>, String> {
    Ok(Guardada::ler(pasta)?.and_then(|g| g.fechadura.map(|f| (g.chave, f))))
}

/// `destino` com o final certo para uma cópia desta pasta.
pub fn com_o_final_certo(pasta: &Path, destino: &Path) -> Result<PathBuf, String> {
    let trancada = tranca(pasta)?.is_some();
    Ok(match destino.extension().and_then(|x| x.to_str()) {
        Some("zip") if trancada => destino.with_extension("zylos"),
        Some("zylos") if !trancada => destino.with_extension("zip"),
        _ => destino.to_path_buf(),
    })
}

pub trait LerBuscar: Read + Seek {}
impl<T: Read + Seek> LerBuscar for T {}

pub struct Aberta {
    pub zip: zip::ZipArchive<Box<dyn LerBuscar>>,
    /// A chave que abriu e a fechadura, se a cópia estava trancada.
    pub chave: Option<(Chave, Fechadura)>,
}

/// Abre uma cópia, trancada ou não, com a chave de `pasta` ou com o que `codigo` devolver. O
/// `codigo` só é pedido se a chave daqui não servir.
pub fn abrir(
    arquivo: &Path,
    pasta: &Path,
    codigo: &dyn Fn() -> Option<String>,
) -> Result<Aberta, String> {
    let abrir = || std::fs::File::open(arquivo).map_err(|e| format!("{}: {e}", arquivo.display()));
    let mut f = abrir()?;
    let (origem, chave): (Box<dyn LerBuscar>, _) =
        if copia::trancada(&mut f).map_err(|e| e.to_string())? {
            // `copia.chave` estragada não impede: o código ainda abre.
            let daqui = Guardada::ler(pasta).unwrap_or_default().map(|g| g.chave);
            let (l, c, t) = match Leitor::abrir(f, daqui.as_ref(), None) {
                Err(ErroCopia::PrecisaDoCodigo) => {
                    let codigo = codigo().ok_or_else(|| ErroCopia::PrecisaDoCodigo.to_string())?;
                    Leitor::abrir(abrir()?, None, Some(&codigo))
                }
                r => r,
            }
            .map_err(|e| e.to_string())?;
            (Box::new(l), Some((c, t)))
        } else {
            (Box::new(f), None)
        };
    let zip = zip::ZipArchive::new(origem).map_err(|e| format!("não é um backup do zylos: {e}"))?;
    Ok(Aberta { zip, chave })
}

/// Uma cópia de cada vez troca as abertas pelas trancadas.
static TRANCANDO: Mutex<()> = Mutex::new(());

/// Tranca as cópias automáticas abertas de `lugar` (a pasta de cópias ou o espelho). A aberta só
/// sai depois que a trancada foi lida inteira. Devolve quantas trancou.
pub fn trancar_as_abertas(lugar: &Path, pasta: &Path) -> Result<usize, String> {
    let Some((chave, fechadura)) = tranca(pasta)? else {
        return Ok(0);
    };
    let _vez = TRANCANDO.lock().unwrap_or_else(PoisonError::into_inner);
    let mut n = 0;
    for aberta in crate::backup::copias(lugar) {
        if aberta.extension().is_none_or(|x| x != "zip") {
            continue;
        }
        let trancada = aberta.with_extension("zylos");
        let parcial = PathBuf::from(format!("{}.parcial", trancada.display()));
        let trocar = || -> Result<(), String> {
            let txt = |e: std::io::Error| e.to_string();
            let mut de = std::fs::File::open(&aberta).map_err(txt)?;
            let data = de.metadata().and_then(|m| m.modified()).map_err(txt)?;
            let para = crate::backup::criar_arquivo(&parcial).map_err(txt)?;
            let mut e = Escritor::novo(para, &chave, &fechadura).map_err(|e| e.to_string())?;
            let bytes = std::io::copy(&mut de, &mut e).map_err(txt)?;
            let para = e.terminar().map_err(|e| e.to_string())?;
            // O espelho compara datas: a cópia é a mesma, a data também.
            para.set_modified(data).map_err(txt)?;
            para.sync_all().map_err(txt)?;
            let f = std::fs::File::open(&parcial).map_err(txt)?;
            let (mut lida, _, _) =
                Leitor::abrir(f, Some(&chave), None).map_err(|e| e.to_string())?;
            if std::io::copy(&mut lida, &mut std::io::sink()).map_err(txt)? != bytes {
                return Err("a cópia trancada saiu incompleta".into());
            }
            std::fs::rename(&parcial, &trancada).map_err(txt)?;
            std::fs::remove_file(&aberta).map_err(txt)
        };
        if let Err(e) = trocar() {
            let _ = std::fs::remove_file(&parcial);
            return Err(format!("trancar {}: {e}", aberta.display()));
        }
        n += 1;
    }
    Ok(n)
}

/// Liga a tranca com o código que a pessoa guardou, ou troca o código.
pub fn trancar_com(pasta: &Path, codigo: &str) -> Result<(), String> {
    copia::normalizar(codigo).map_err(|e| e.to_string())?;
    let mut g = Guardada::ler_ou_criar(pasta)?;
    g.fechadura = Some(Fechadura::nova(&g.chave, codigo).map_err(|e| e.to_string())?);
    g.gravar(pasta)
}

async fn post_codigo() -> Response {
    let mut r = Json(json!({ "codigo": copia::novo_codigo() })).into_response();
    r.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-store"),
    );
    r
}

#[derive(Deserialize)]
struct Codigo {
    codigo: String,
}

async fn post_trancar(Json(c): Json<Codigo>) -> Response {
    let erro = |s: StatusCode, e: String| (s, Json(json!({ "error": e }))).into_response();
    if let Err(e) = copia::normalizar(&c.codigo) {
        return erro(StatusCode::BAD_REQUEST, e.to_string());
    }
    let pasta = zylos_pensar::casa_zylos(&crate::bots_api::ambiente);
    let feito = tokio::task::spawn_blocking(move || {
        trancar_com(&pasta, &c.codigo)?;
        Ok::<_, String>(pasta)
    })
    .await;
    match feito {
        Ok(Ok(pasta)) => {
            // Pode levar minutos; se cair, a agenda termina.
            tokio::task::spawn_blocking(move || {
                if let Err(e) = trancar_as_abertas(&pasta.join("backups"), &pasta) {
                    tracing::warn!("{e}");
                }
            });
            Json(json!({ "trancada": true })).into_response()
        }
        Ok(Err(e)) => erro(StatusCode::INTERNAL_SERVER_ERROR, e),
        Err(e) => erro(StatusCode::INTERNAL_SERVER_ERROR, e.to_string()),
    }
}

/// Só quem administra a instalação: a camada vem de [`crate::encerramento::rotas`].
pub fn rotas() -> Router {
    Router::new()
        .route("/sistema/copia/codigo", post(post_codigo))
        .route("/sistema/copia/trancar", post(post_trancar))
}

#[cfg(test)]
mod testes {
    use super::*;
    use crate::backup::{fazer, fazer_e_marcar, manifesto, restaurar, rodada, Agenda};
    use crate::backup_lugares::Lugares;

    const CODIGO: &str = "AAAAA-BBBBB-CCCCC-DDDDD-EEEEE";

    fn dados() -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("cofre.senha"), "senha-do-cofre").unwrap();
        std::fs::write(d.path().join("cliente-ficticio.md"), "Fulano Inventado").unwrap();
        rusqlite::Connection::open(d.path().join("metas.db"))
            .unwrap()
            .execute_batch("CREATE TABLE t(x); INSERT INTO t VALUES (7);")
            .unwrap();
        d
    }

    fn contem(arquivo: &Path, texto: &str) -> bool {
        let b = std::fs::read(arquivo).unwrap();
        b.windows(texto.len()).any(|j| j == texto.as_bytes())
    }

    #[test]
    fn noutro_computador_a_copia_trancada_so_volta_com_o_codigo() {
        let d = dados();
        trancar_com(d.path(), CODIGO).unwrap();
        let (zip, _) =
            fazer_e_marcar(d.path(), &Lugares::default(), &d.path().join("c.zip")).unwrap();
        assert_eq!(zip, d.path().join("c.zylos"));
        for segredo in ["senha-do-cofre", "cliente-ficticio", "cofre.senha"] {
            assert!(!contem(&zip, segredo), "{segredo}");
        }

        let outro = tempfile::tempdir().unwrap();
        let alvo = outro.path().join(".zylos");
        let volta = |c: Option<&str>| {
            restaurar(&zip, &alvo, &Lugares::default(), &|| c.map(str::to_string))
        };
        assert!(volta(None).unwrap_err().contains("código de recuperação"));
        assert!(volta(Some("FFFFF-FFFFF-FFFFF-FFFFF-FFFFF"))
            .unwrap_err()
            .contains("não abre"));
        assert!(!alvo.exists());
        volta(Some(CODIGO)).unwrap();
        for a in ["cofre.senha", "cliente-ficticio.md"] {
            assert_eq!(
                std::fs::read(alvo.join(a)).unwrap(),
                std::fs::read(d.path().join(a)).unwrap()
            );
        }
        // O computador novo segue com a mesma tranca, e abre a cópia sem pedir o código.
        assert_eq!(
            Guardada::ler(&alvo).unwrap(),
            Guardada::ler(d.path()).unwrap()
        );
        manifesto(&zip, &alvo, &|| None).unwrap();
    }

    #[test]
    fn a_chave_nunca_vai_na_copia_e_restaurar_aqui_fica_com_a_daqui() {
        let d = tempfile::tempdir().unwrap();
        let pasta = d.path().join(".zylos");
        std::fs::create_dir(&pasta).unwrap();
        std::fs::write(pasta.join("a.txt"), "a").unwrap();
        let g = Guardada::ler_ou_criar(&pasta).unwrap();
        let zip = d.path().join("c.zip");
        fazer(&pasta, &Lugares::default(), &zip).unwrap();
        let mut a = abrir(&zip, &pasta, &|| None).unwrap();
        assert!(a.zip.by_name(ARQUIVO).is_err());
        drop(a);
        trancar_com(&pasta, CODIGO).unwrap();
        // Cópia aberta, de antes da tranca: continua voltando, e a tranca fica.
        restaurar(&zip, &pasta, &Lugares::default(), &|| None).unwrap();
        let depois = Guardada::ler(&pasta).unwrap().unwrap();
        assert_eq!(depois.chave, g.chave);
        assert!(depois.fechadura.is_some());
    }

    #[test]
    fn ao_ligar_a_tranca_as_copias_abertas_somem_daqui_e_do_espelho() {
        let d = dados();
        let fora = tempfile::tempdir().unwrap();
        let espelho = fora.path().join("espelho");
        let a = Agenda {
            horas: 24,
            manter: 7,
            espelho: Some(espelho.clone()),
        };
        let volta = |dia: u32| {
            let quando =
                chrono::DateTime::parse_from_rfc3339(&format!("2027-01-{dia:02}T10:00:00Z"));
            rodada(d.path(), &Lugares::default(), &a, quando.unwrap().into()).unwrap()
        };
        // Cópia dos bancos que o app faz antes de atualizar: é aberta e só fica aqui.
        let do_app = d.path().join("backups/antes-de-1/metas.db");
        std::fs::create_dir_all(do_app.parent().unwrap()).unwrap();
        std::fs::write(&do_app, "aberto").unwrap();
        volta(1);
        volta(2);
        trancar_com(d.path(), CODIGO).unwrap();
        assert_eq!(volta(2), "backup recente; nada a fazer");
        let abertas = |p: &Path| {
            let nomes = std::fs::read_dir(p).unwrap();
            nomes
                .filter(|e| {
                    e.as_ref()
                        .unwrap()
                        .file_name()
                        .to_string_lossy()
                        .ends_with(ABERTA)
                })
                .count()
        };
        let anterior = fora.path().join("espelho.anterior");
        for p in [&d.path().join("backups"), &espelho, &anterior] {
            assert_eq!(abertas(p), 0, "{}", p.display());
        }
        assert!(volta(3).contains("espelhado (3 arquivos)"));
        assert!(!espelho.join("antes-de-1").exists());
        for c in crate::backup::copias(&espelho) {
            manifesto(&c, d.path(), &|| None).unwrap();
        }
    }

    #[test]
    fn codigo_curto_nao_liga_a_tranca() {
        let d = tempfile::tempdir().unwrap();
        assert!(trancar_com(d.path(), "1234").is_err());
        assert_eq!(Guardada::ler(d.path()).unwrap(), None);
        std::fs::write(d.path().join(ARQUIVO), "{").unwrap();
        assert!(trancar_com(d.path(), CODIGO)
            .unwrap_err()
            .contains("estragado"));
    }

    #[cfg(unix)]
    #[test]
    fn so_o_dono_le_a_chave() {
        use std::os::unix::fs::PermissionsExt;
        let d = tempfile::tempdir().unwrap();
        trancar_com(d.path(), CODIGO).unwrap();
        let m = std::fs::metadata(d.path().join(ARQUIVO)).unwrap();
        assert_eq!(m.permissions().mode() & 0o777, 0o600);
    }
}
