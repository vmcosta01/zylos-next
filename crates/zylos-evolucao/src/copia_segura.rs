//! 63.11 — Cópia de segurança que se recusa a encolher.
//!
//! [`espelhar`] copia uma pasta (o conhecimento, o estado fora do git) para um destino que é
//! sempre a "última cópia boa". Antes de trocar a cópia, mede a origem e compara com a
//! testemunha da cópia anterior: se a origem encolheu muito ou voltou no tempo (o arquivo
//! mais novo ficou mais velho), recusa, porque o mais provável é a origem ter se perdido, e
//! trocar a cópia boa por ela apagaria o que sobrou. A testemunha é gravada **depois** da
//! cópia, com as contagens da origem, e conferida contra o que foi copiado. Testemunha
//! ilegível faz parar: sem ela não dá para saber se a cópia antiga é boa.

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Nome da testemunha dentro do destino.
pub const TESTEMUNHA: &str = ".testemunha.json";

/// O que a origem tinha quando a cópia foi feita.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Testemunha {
    pub feita_em: DateTime<Utc>,
    pub arquivos: usize,
    pub bytes: u64,
    /// Data de modificação do arquivo mais novo da origem.
    pub mais_recente: Option<DateTime<Utc>>,
}

/// Limites de encolhimento aceitos sem `forcar`.
#[derive(Debug, Clone, Copy)]
pub struct Limites {
    /// Fração mínima de arquivos em relação à cópia anterior.
    pub arquivos_min: f64,
    /// Fração mínima de bytes.
    pub bytes_min: f64,
}

impl Default for Limites {
    fn default() -> Self {
        Limites {
            arquivos_min: 0.9,
            bytes_min: 0.8,
        }
    }
}

fn listar(raiz: &Path, dir: &Path, v: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for e in std::fs::read_dir(dir)? {
        let e = e?;
        let t = e.file_type()?;
        let p = e.path();
        if t.is_symlink() {
            continue;
        }
        if t.is_dir() {
            listar(raiz, &p, v)?;
        } else if t.is_file() {
            v.push(p.strip_prefix(raiz).unwrap_or(&p).to_path_buf());
        }
    }
    Ok(())
}

/// Mede uma pasta (sem seguir links e sem a própria testemunha).
pub fn medir(pasta: &Path) -> Result<(Testemunha, Vec<PathBuf>), String> {
    medir_so(pasta, &|_| true)
}

/// [`medir`] só com os arquivos que `so` aceita, pelo caminho dentro da pasta.
fn medir_so(
    pasta: &Path,
    so: &dyn Fn(&Path) -> bool,
) -> Result<(Testemunha, Vec<PathBuf>), String> {
    let mut lista = Vec::new();
    listar(pasta, pasta, &mut lista).map_err(|e| format!("{}: {e}", pasta.display()))?;
    lista.retain(|r| r.as_os_str() != TESTEMUNHA && so(r));
    lista.sort();
    let mut bytes = 0;
    let mut mais_recente: Option<DateTime<Utc>> = None;
    for r in &lista {
        let m = std::fs::metadata(pasta.join(r)).map_err(|e| format!("{}: {e}", r.display()))?;
        bytes += m.len();
        if let Ok(t) = m.modified() {
            let t: DateTime<Utc> = t.into();
            mais_recente = Some(mais_recente.map_or(t, |a| a.max(t)));
        }
    }
    Ok((
        Testemunha {
            feita_em: Utc::now(),
            arquivos: lista.len(),
            bytes,
            mais_recente,
        },
        lista,
    ))
}

/// Testemunha da cópia em `destino`. `Ok(None)` = ainda não há cópia; ilegível = erro.
pub fn ler_testemunha(destino: &Path) -> Result<Option<Testemunha>, String> {
    let p = destino.join(TESTEMUNHA);
    match std::fs::read(&p) {
        Ok(b) => serde_json::from_slice(&b)
            .map(Some)
            .map_err(|e| format!("testemunha ilegível em {}: {e}; parei", p.display())),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            let tem_arquivos = match std::fs::read_dir(destino) {
                Ok(mut d) => d.next().is_some(),
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
                Err(e) => return Err(format!("{}: {e}; parei", destino.display())),
            };
            if tem_arquivos {
                Err(format!(
                    "{} tem arquivos mas não tem testemunha; parei",
                    destino.display()
                ))
            } else {
                Ok(None)
            }
        }
        Err(e) => Err(format!("{}: {e}; parei", p.display())),
    }
}

/// A origem de agora pode substituir a cópia que tem esta testemunha?
pub fn conferir(agora: &Testemunha, antes: &Testemunha, l: Limites) -> Result<(), String> {
    let mut motivos = Vec::new();
    if (agora.arquivos as f64) < antes.arquivos as f64 * l.arquivos_min {
        motivos.push(format!(
            "a origem tem {} arquivos e a cópia boa tem {}",
            agora.arquivos, antes.arquivos
        ));
    }
    if (agora.bytes as f64) < antes.bytes as f64 * l.bytes_min {
        motivos.push(format!(
            "a origem tem {} bytes e a cópia boa tem {}",
            agora.bytes, antes.bytes
        ));
    }
    match (agora.mais_recente, antes.mais_recente) {
        (Some(a), Some(b)) if a < b => motivos.push(format!(
            "a origem voltou no tempo: o arquivo mais novo é de {a}, a cópia boa tem de {b}"
        )),
        (None, Some(_)) => {
            motivos.push("não li a data de nenhum arquivo da origem; sem data não troco".into())
        }
        _ => {}
    }
    if motivos.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "recusei trocar a cópia boa: {}",
            motivos.join("; ")
        ))
    }
}

/// Copia `origem` para `destino`, trocando a cópia anterior só se a origem não encolheu nem
/// voltou no tempo (ou com `forcar`). A cópia anterior fica em `<destino>.anterior` até a
/// próxima troca dar certo. Só entram os arquivos que `so` aceita, pelo caminho dentro da origem.
pub fn espelhar(
    origem: &Path,
    destino: &Path,
    l: Limites,
    forcar: bool,
    so: &dyn Fn(&Path) -> bool,
) -> Result<Testemunha, String> {
    let antes = ler_testemunha(destino)?;
    let (t, lista) = medir_so(origem, so)?;
    if let Some(a) = &antes {
        if !forcar {
            conferir(&t, a, l)?;
        }
    }
    let nome = destino
        .file_name()
        .ok_or("destino sem nome")?
        .to_string_lossy()
        .into_owned();
    let pai = destino.parent().ok_or("destino sem pasta de cima")?;
    std::fs::create_dir_all(pai).map_err(|e| e.to_string())?;
    let novo = pai.join(format!(".{nome}.novo"));
    let _ = std::fs::remove_dir_all(&novo);
    let copiar = || -> Result<(), String> {
        for r in &lista {
            let alvo = novo.join(r);
            if let Some(d) = alvo.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::copy(origem.join(r), &alvo).map_err(|e| format!("{}: {e}", r.display()))?;
        }
        Ok(())
    };
    if let Err(e) = copiar() {
        // Cópia pela metade não fica no disco.
        let _ = std::fs::remove_dir_all(&novo);
        return Err(e);
    }
    // A cópia confere com a medição antes de virar a cópia boa.
    let (copiado, _) = medir(&novo)?;
    if copiado.arquivos != t.arquivos || copiado.bytes != t.bytes {
        let _ = std::fs::remove_dir_all(&novo);
        return Err(format!(
            "a cópia não bate com a origem ({} de {} arquivos, {} de {} bytes); a cópia boa ficou como estava",
            copiado.arquivos, t.arquivos, copiado.bytes, t.bytes
        ));
    }
    gravar_testemunha(&novo, &t)?;
    let velho = anterior(destino);
    if destino.exists() {
        let _ = std::fs::remove_dir_all(&velho);
        std::fs::rename(destino, &velho).map_err(|e| e.to_string())?;
    }
    if let Err(e) = std::fs::rename(&novo, destino) {
        // A cópia boa volta para o lugar dela; o destino nunca fica vazio.
        if velho.exists() && !destino.exists() {
            let _ = std::fs::rename(&velho, destino);
        }
        return Err(format!(
            "não troquei a cópia: {e}; a cópia boa ficou como estava"
        ));
    }
    Ok(t)
}

/// Onde [`espelhar`] guarda a cópia que foi trocada.
pub fn anterior(destino: &Path) -> PathBuf {
    let nome = destino.file_name().unwrap_or_default().to_string_lossy();
    destino.with_file_name(format!("{nome}.anterior"))
}

/// Troca a testemunha de um destino que foi mudado de propósito, contando o que `so` aceita.
pub fn medir_de_novo(destino: &Path, so: &dyn Fn(&Path) -> bool) -> Result<(), String> {
    gravar_testemunha(destino, &medir_so(destino, so)?.0)
}

fn gravar_testemunha(pasta: &Path, t: &Testemunha) -> Result<(), String> {
    let texto = serde_json::to_vec_pretty(t).map_err(|e| e.to_string())?;
    std::fs::write(pasta.join(TESTEMUNHA), texto).map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn escrever(p: &Path, n: usize) {
        std::fs::create_dir_all(p.join("sub")).unwrap();
        for i in 0..n {
            std::fs::write(p.join("sub").join(format!("{i}.md")), "x".repeat(100)).unwrap();
        }
    }

    #[test]
    fn origem_que_encolheu_nao_troca_a_copia_boa() {
        let d = tempfile::tempdir().unwrap();
        let (origem, destino) = (d.path().join("o"), d.path().join("copia"));
        escrever(&origem, 10);
        let t = espelhar(&origem, &destino, Limites::default(), false, &|_| true).unwrap();
        assert_eq!(t.arquivos, 10);
        assert_eq!(ler_testemunha(&destino).unwrap().unwrap().arquivos, 10);

        // A origem perdeu metade: recusa, e a cópia boa continua com 10.
        for i in 0..5 {
            std::fs::remove_file(origem.join("sub").join(format!("{i}.md"))).unwrap();
        }
        let e = espelhar(&origem, &destino, Limites::default(), false, &|_| true).unwrap_err();
        assert!(e.contains("recusei"), "{e}");
        assert_eq!(medir(&destino).unwrap().0.arquivos, 10);
        // Com forcar (a pessoa apagou de propósito), troca e guarda a anterior.
        espelhar(&origem, &destino, Limites::default(), true, &|_| true).unwrap();
        assert_eq!(medir(&destino).unwrap().0.arquivos, 5);
        assert_eq!(
            medir(&d.path().join("copia.anterior")).unwrap().0.arquivos,
            10
        );
    }

    #[test]
    fn voltar_no_tempo_e_testemunha_ilegivel_param() {
        let antes = Testemunha {
            feita_em: Utc::now(),
            arquivos: 10,
            bytes: 1000,
            mais_recente: Some(Utc::now()),
        };
        let mut agora = antes.clone();
        agora.mais_recente = Some(Utc::now() - chrono::Duration::days(3));
        assert!(conferir(&agora, &antes, Limites::default())
            .unwrap_err()
            .contains("voltou no tempo"));
        agora.mais_recente = antes.mais_recente;
        agora.arquivos = 11;
        assert!(conferir(&agora, &antes, Limites::default()).is_ok());
        agora.mais_recente = None;
        assert!(conferir(&agora, &antes, Limites::default())
            .unwrap_err()
            .contains("sem data"));

        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join(TESTEMUNHA), "{meio").unwrap();
        assert!(ler_testemunha(d.path()).unwrap_err().contains("parei"));
        let d2 = tempfile::tempdir().unwrap();
        std::fs::write(d2.path().join("algo"), "x").unwrap();
        assert!(ler_testemunha(d2.path())
            .unwrap_err()
            .contains("não tem testemunha"));
    }
}
