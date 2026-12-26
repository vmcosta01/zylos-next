//! Levar o cérebro embora e trazer de volta (F89.11).
//!
//! - `GET /api/v1/cerebro/exportar`: um `.zip` com as páginas em Markdown e os anexos, nas mesmas
//!   pastas, que abre em qualquer computador sem o zylos. Os textos anteriores e a lixeira não vão.
//! - `POST /api/v1/cerebro/importar` com o `.zip` no corpo: põe de volta o que falta. Página que já
//!   existe com outro texto não é trocada: a que chega entra ao lado, com "(importada)" no nome.

#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::io::{Cursor, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;

use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::header;
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Serialize;
use zylos_cerebro::Erro;

use crate::caderno_api::{do_cerebro, sem_permissao, Cadernos};
use crate::execucoes_api::{Areas, ExecucoesState};
use crate::identidade::Identidade;

const MAX_ZIP: usize = 500 * 1024 * 1024;
/// O que um `.zip` pode ocupar aberto, para um arquivo malfeito não encher o disco.
const MAX_ABERTO: u64 = 2 * 1024 * 1024 * 1024;

pub fn rotas() -> Router<ExecucoesState> {
    Router::new()
        .route("/cerebro/exportar", get(get_exportar))
        .route(
            "/cerebro/importar",
            post(post_importar).layer(DefaultBodyLimit::max(MAX_ZIP)),
        )
}

fn erro(e: impl std::fmt::Display) -> Erro {
    Erro::Invalido(e.to_string())
}

fn arquivos(pasta: &Path, achados: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for item in std::fs::read_dir(pasta)? {
        let item = item?;
        let tipo = item.file_type()?;
        if item.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if tipo.is_dir() {
            arquivos(&item.path(), achados)?;
        } else if tipo.is_file() {
            achados.push(item.path());
        }
    }
    Ok(())
}

fn exportar(raiz: &Path) -> Result<Vec<u8>, Erro> {
    let mut lista = Vec::new();
    arquivos(raiz, &mut lista)?;
    lista.sort();
    let mut zip = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let opcoes = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for arquivo in lista {
        let relativo = arquivo.strip_prefix(raiz).map_err(erro)?;
        let nome = relativo.to_string_lossy().replace('\\', "/");
        zip.start_file(nome, opcoes).map_err(erro)?;
        zip.write_all(&std::fs::read(&arquivo)?)?;
    }
    Ok(zip.finish().map_err(erro)?.into_inner())
}

#[derive(Debug, Default, PartialEq, Eq, Serialize)]
struct Trazidos {
    novos: usize,
    iguais: usize,
    /// Os que entraram ao lado, porque já havia outro com o mesmo nome.
    ao_lado: Vec<String>,
}

fn importar(raiz: &Path, dados: &[u8]) -> Result<Trazidos, Erro> {
    let mut zip = zip::ZipArchive::new(Cursor::new(dados))
        .map_err(|e| erro(format!("o arquivo não é um .zip: {e}")))?;
    // Confere tudo antes de gravar o primeiro.
    let mut total = 0;
    let mut chegam = Vec::new();
    for i in 0..zip.len() {
        let e = zip.by_index(i).map_err(erro)?;
        if e.is_dir() {
            continue;
        }
        let nome = e.name().map_err(erro)?.into_owned();
        let relativo = e
            .enclosed_name()
            .filter(|p| dentro_do_caderno(p))
            .ok_or_else(|| erro(format!("caminho recusado no .zip: {nome}")))?;
        total += e.size();
        chegam.push((i, relativo));
    }
    if total > MAX_ABERTO {
        return Err(erro("o .zip é grande demais depois de aberto"));
    }
    let mut trazidos = Trazidos::default();
    for (i, relativo) in chegam {
        let mut texto = Vec::new();
        let e = zip.by_index(i).map_err(erro)?;
        let tamanho = e.size();
        e.take(tamanho + 1).read_to_end(&mut texto).map_err(erro)?;
        if texto.len() as u64 != tamanho {
            return Err(erro("o .zip está estragado"));
        }
        let mut destino = raiz.join(&relativo);
        if destino.exists() {
            if std::fs::read(&destino)? == texto {
                trazidos.iguais += 1;
                continue;
            }
            match livre(&destino, &texto) {
                Some(ao_lado) => destino = ao_lado,
                None => {
                    trazidos.iguais += 1;
                    continue;
                }
            }
            let nome = destino.strip_prefix(raiz).unwrap_or(&destino);
            trazidos
                .ao_lado
                .push(nome.to_string_lossy().replace('\\', "/"));
        } else {
            trazidos.novos += 1;
        }
        if let Some(pasta) = destino.parent() {
            std::fs::create_dir_all(pasta)?;
        }
        std::fs::write(destino, texto)?;
    }
    Ok(trazidos)
}

/// `<cliente>/…/<arquivo>`, sem nada escondido: `.zylos` tem os bancos.
fn dentro_do_caderno(p: &Path) -> bool {
    p.components().count() >= 2
        && p.components().all(|c| match c {
            Component::Normal(n) => !n.to_string_lossy().starts_with('.'),
            _ => false,
        })
}

/// Um nome livre ao lado de `destino`. `None`: este mesmo texto já entrou ao lado antes.
fn livre(destino: &Path, texto: &[u8]) -> Option<PathBuf> {
    let nome = destino.file_stem().unwrap_or_default().to_string_lossy();
    let fim = destino
        .extension()
        .map(|x| format!(".{}", x.to_string_lossy()))
        .unwrap_or_default();
    let mut n = 1;
    loop {
        let numero = if n == 1 {
            String::new()
        } else {
            format!(" {n}")
        };
        let ao_lado = destino.with_file_name(format!("{nome} (importada{numero}){fim}"));
        match std::fs::read(&ao_lado) {
            Ok(b) if b == texto => return None,
            Ok(_) => n += 1,
            Err(_) => return Some(ao_lado),
        }
    }
}

async fn na_pasta<T: Send + 'static>(
    cadernos: &Arc<Cadernos>,
    tenant: &str,
    f: impl FnOnce(&Path) -> Result<T, Erro> + Send + 'static,
) -> Result<T, Response> {
    let (cadernos, tenant) = (cadernos.clone(), tenant.to_string());
    let feito = tokio::task::spawn_blocking(move || {
        let cerebro = cadernos.do_tenant(&tenant)?;
        let r = f(&cadernos.pasta_do_tenant(&tenant))?;
        // Põe em dia o que o cérebro sabe dos arquivos.
        cerebro.listar(None)?;
        Ok(r)
    });
    feito
        .await
        .map_err(erro)
        .and_then(|r| r)
        .map_err(do_cerebro)
}

async fn get_exportar(State(st): State<Areas>, quem: Identidade) -> Result<Response, Response> {
    let zip = na_pasta(&st.cadernos, &quem.tenant, exportar).await?;
    let nome = format!(
        "attachment; filename=\"caderno-{}.zip\"",
        chrono::Local::now().format("%Y-%m-%d")
    );
    let cabecalhos = [
        (header::CONTENT_TYPE, "application/zip".to_string()),
        (header::CONTENT_DISPOSITION, nome),
    ];
    Ok((cabecalhos, zip).into_response())
}

async fn post_importar(
    State(st): State<Areas>,
    quem: Identidade,
    dados: Bytes,
) -> Result<Response, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let trazidos = na_pasta(&st.cadernos, &quem.tenant, move |raiz| {
        importar(raiz, &dados)
    })
    .await?;
    Ok(Json(trazidos).into_response())
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_cerebro::cabecalho::Tipo;
    use zylos_cerebro::cofre::{Autor, Cerebro, Nova, Pagina};

    fn caderno(pasta: &Path) -> Cerebro {
        let c = Cerebro::abrir(pasta).unwrap();
        for (cliente, caderno, titulo, corpo) in [
            (Some("Alfa"), "", "Contrato: 1ª parte", "Ver [[Semana]]\r\n"),
            (None, "Obra/Telhado", "Semana", "![[foto.png]]"),
        ] {
            let nova = Nova {
                autor: Autor::Pessoa,
                tipo: Tipo::Nota,
                cliente,
                caderno,
                titulo,
                corpo,
            };
            c.criar(&nova).unwrap();
        }
        c.anexar(None, "foto.png", &[0, 159, 146, 150]).unwrap();
        c
    }

    /// Sem a data, que é a do arquivo no disco.
    fn todas(c: &Cerebro) -> Vec<Pagina> {
        let mut paginas = Vec::new();
        for cliente in [None, Some("Alfa")] {
            paginas.extend(c.listar(cliente).unwrap());
        }
        for p in &mut paginas {
            p.mudou_em.clear();
        }
        paginas.sort_by(|a, b| a.arquivo.cmp(&b.arquivo));
        paginas.dedup();
        paginas
    }

    #[test]
    fn exportar_e_importar_devolvem_paginas_iguais() {
        let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let de = caderno(a.path());
        let zip = exportar(a.path()).unwrap();
        let para = Cerebro::abrir(b.path()).unwrap();
        let r = importar(b.path(), &zip).unwrap();
        assert_eq!((r.novos, r.iguais, r.ao_lado.len()), (3, 0, 0));
        assert_eq!(todas(&para), todas(&de));
        assert_eq!(
            para.ler_anexo(None, "geral/anexos/foto.png").unwrap(),
            [0, 159, 146, 150]
        );
        // De novo, não muda nada.
        assert_eq!(importar(b.path(), &zip).unwrap().iguais, 3);
        assert_eq!(todas(&para), todas(&de));
    }

    #[test]
    fn importar_nunca_troca_o_texto_que_ja_existe() {
        let d = tempfile::tempdir().unwrap();
        let c = caderno(d.path());
        let zip = exportar(d.path()).unwrap();
        let semana = c.resolver("Semana", None).unwrap().remove(0);
        c.gravar(&semana.id, "Mudei.", semana.versao, Autor::Pessoa)
            .unwrap();
        for _ in 0..2 {
            importar(d.path(), &zip).unwrap();
            assert_eq!(c.ler(&semana.id).unwrap().corpo, "Mudei.");
            let ao_lado = todas(&c)
                .into_iter()
                .find(|p| p.arquivo.ends_with("Semana (importada).md"))
                .unwrap();
            assert_eq!(ao_lado.corpo, "![[foto.png]]");
            assert_ne!(ao_lado.id, semana.id);
        }
    }

    #[test]
    fn zip_ruim_nao_grava_nada() {
        for nome in [
            "../fora.md",
            ".zylos/cerebro.db",
            "solto.md",
            "geral/../../a.md",
        ] {
            let mut z = zip::ZipWriter::new(Cursor::new(Vec::new()));
            let opcoes = zip::write::SimpleFileOptions::default();
            for n in ["geral/boa.md", nome] {
                z.start_file(n, opcoes).unwrap();
                z.write_all(b"oi").unwrap();
            }
            let dados = z.finish().unwrap().into_inner();
            let d = tempfile::tempdir().unwrap();
            assert!(importar(d.path(), &dados).is_err(), "{nome}");
            assert!(!d.path().join("geral").exists(), "{nome}");
        }
        let d = tempfile::tempdir().unwrap();
        assert!(importar(d.path(), b"nada").is_err());
    }
}
