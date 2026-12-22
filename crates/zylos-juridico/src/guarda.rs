//! Prazo de guarda (F66.14): dado de caso e rascunho têm data para sumir;
//! apagar deixa um registro mínimo que prova a exclusão.
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, thiserror::Error)]
pub enum ErroGuarda {
    #[error("E/S: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON: {0}")]
    Json(#[from] serde_json::Error),
    #[error("{0}")]
    Contrato(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Guarda {
    pub criado_em: NaiveDate,
    pub guardar_ate: NaiveDate,
    pub motivo: String,
    #[serde(default)]
    pub rascunhos: Vec<String>,
    #[serde(default)]
    pub dias_rascunho: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Vencidos {
    pub caso_inteiro: bool,
    pub arquivos: Vec<PathBuf>,
}

const ARQUIVO: &str = "guarda.json";
const DIAS_MAX: u32 = 36_500;

pub fn ler(pasta: &Path) -> Result<Option<Guarda>, ErroGuarda> {
    let texto = match std::fs::read_to_string(pasta.join(ARQUIVO)) {
        Ok(t) => t,
        // Sem arquivo: caso ainda não tem prazo declarado.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(ErroGuarda::Io(e)),
    };
    let valor: serde_json::Value = serde_json::from_str(&texto)?;
    // Registro mínimo de exclusão: nada mais vence neste caso.
    if valor.get("apagado_em").is_some() {
        return Ok(None);
    }
    Ok(Some(serde_json::from_value(valor)?))
}

fn gravar_atomico(caminho: &Path, texto: &str) -> Result<(), ErroGuarda> {
    let tmp = caminho.with_extension("json.tmp");
    std::fs::write(&tmp, texto)?;
    std::fs::rename(&tmp, caminho)?;
    Ok(())
}

/// Cria ou troca guarda.json. guardar_ate = hoje + dias.
pub fn definir(
    pasta: &Path,
    hoje: NaiveDate,
    dias: u32,
    motivo: &str,
    rascunhos: &[String],
    dias_rascunho: Option<u32>,
) -> Result<Guarda, ErroGuarda> {
    if dias == 0 || dias > DIAS_MAX {
        return Err(ErroGuarda::Contrato(format!(
            "dias fora do intervalo 1..{DIAS_MAX}"
        )));
    }
    if dias_rascunho.is_some_and(|d| d == 0 || d > DIAS_MAX) {
        return Err(ErroGuarda::Contrato(format!(
            "dias dos rascunhos fora do intervalo 1..{DIAS_MAX}"
        )));
    }
    let motivo = motivo.trim();
    if motivo.is_empty() {
        return Err(ErroGuarda::Contrato("motivo vazio".into()));
    }
    let ate = hoje
        .checked_add_days(chrono::Days::new(u64::from(dias)))
        .ok_or_else(|| ErroGuarda::Contrato("data fora do intervalo".into()))?;
    let guarda = Guarda {
        criado_em: hoje,
        guardar_ate: ate,
        motivo: motivo.to_string(),
        rascunhos: rascunhos.to_vec(),
        dias_rascunho,
    };
    std::fs::create_dir_all(pasta)?; // pasta do caso pode ainda não existir
    gravar_atomico(
        &pasta.join(ARQUIVO),
        &serde_json::to_string_pretty(&guarda)?,
    )?;
    Ok(guarda)
}
fn casa(padrao: &str, nome: &str) -> bool {
    if let Some(p) = padrao.strip_suffix('*') {
        return nome.starts_with(p);
    }
    if let Some(p) = padrao.strip_prefix('*') {
        return nome.ends_with(p);
    }
    padrao == nome
}

// recursivo; symlink não é listado nem seguido
fn arquivos(raiz: &Path, dir: &Path, saida: &mut Vec<PathBuf>) -> Result<(), ErroGuarda> {
    for entrada in std::fs::read_dir(dir)? {
        let entrada = entrada?;
        let caminho = entrada.path();
        let meta = std::fs::symlink_metadata(&caminho)?;
        if meta.file_type().is_symlink() {
            continue;
        }
        // o guarda.json só é pulado no nível da raiz
        if raiz == dir && caminho == raiz.join(ARQUIVO) {
            continue;
        }
        if meta.is_dir() {
            arquivos(raiz, &caminho, saida)?;
        } else {
            saida.push(caminho);
        }
    }
    Ok(())
}

/// O que já venceu em hoje: a pasta inteira se hoje > guardar_ate; senão os
/// rascunhos cuja modificação + dias_rascunho < hoje.
pub fn vencidos(pasta: &Path, hoje: NaiveDate) -> Result<Vencidos, ErroGuarda> {
    let vazio = || Vencidos {
        caso_inteiro: false,
        arquivos: Vec::new(),
    };
    let Some(guarda) = ler(pasta)? else {
        return Ok(vazio());
    };
    if hoje > guarda.guardar_ate {
        let mut arquivos_do_caso = Vec::new();
        arquivos(pasta, pasta, &mut arquivos_do_caso)?;
        arquivos_do_caso.sort();
        return Ok(Vencidos {
            caso_inteiro: true,
            arquivos: arquivos_do_caso,
        });
    }
    // sem dias_rascunho, nenhum rascunho vence
    let Some(dias) = guarda.dias_rascunho else {
        return Ok(vazio());
    };
    // m + dias < hoje equivale a m < hoje - dias
    let Some(limite) = hoje.checked_sub_days(chrono::Days::new(u64::from(dias))) else {
        return Ok(vazio());
    };
    let mut todos = Vec::new();
    arquivos(pasta, pasta, &mut todos)?;
    todos.sort();
    let mut achados = Vec::new();
    for caminho in todos {
        let Some(nome) = caminho
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
        else {
            continue;
        };
        if !guarda.rascunhos.iter().any(|p| casa(p, &nome)) {
            continue;
        }
        let Some(meta) = std::fs::symlink_metadata(&caminho).ok() else {
            continue;
        };
        let Some(t) = meta.modified().ok() else {
            continue;
        };
        let modificado = chrono::DateTime::<chrono::Utc>::from(t).date_naive();
        if modificado < limite {
            achados.push(caminho);
        }
    }
    Ok(Vencidos {
        caso_inteiro: false,
        arquivos: achados,
    })
}
fn dentro(pasta: &Path, alvo: &Path) -> Result<(), ErroGuarda> {
    let md = std::fs::symlink_metadata(alvo)?;
    if md.file_type().is_symlink() {
        return Err(ErroGuarda::Contrato(format!(
            "link simbólico recusado: {}",
            alvo.display()
        )));
    }
    let raiz = pasta.canonicalize()?;
    if !alvo.canonicalize()?.starts_with(&raiz) {
        return Err(ErroGuarda::Contrato(format!(
            "fora da pasta do caso: {}",
            alvo.display()
        )));
    }
    Ok(())
}
fn registro_minimo(pasta: &Path, hoje: NaiveDate, motivo: &str) -> Result<(), ErroGuarda> {
    let texto = serde_json::json!({"apagado_em": hoje.to_string(), "motivo": motivo});
    gravar_atomico(&pasta.join(ARQUIVO), &texto.to_string())
}
// Remove pastas vazias que sobraram; erros são ignorados.
fn limpa_vazias(pasta: &Path) {
    let Ok(rd) = std::fs::read_dir(pasta) else {
        return;
    };
    for e in rd.flatten() {
        let c = e.path();
        let Ok(md) = std::fs::symlink_metadata(&c) else {
            continue;
        };
        if md.is_dir() && !md.file_type().is_symlink() {
            limpa_vazias(&c);
            let _ = std::fs::remove_dir(&c);
        }
    }
}
fn apagar_com(
    pasta: &Path,
    v: &Vencidos,
    hoje: NaiveDate,
    motivo: Option<&str>,
) -> Result<usize, ErroGuarda> {
    for a in &v.arquivos {
        dentro(pasta, a)?;
    } // confere tudo antes de apagar
    let mut n = 0usize;
    for a in &v.arquivos {
        match std::fs::remove_file(a) {
            Ok(()) => n += 1,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(ErroGuarda::Io(e)),
        }
    }
    if v.caso_inteiro {
        let m = match motivo {
            Some(m) => m.to_string(),
            None => ler(pasta)?.map(|g| g.motivo).unwrap_or_default(),
        };
        registro_minimo(pasta, hoje, &m)?;
        // Só o caso inteiro leva as pastas vazias; rascunho apagado não mexe nas pastas do usuário.
        limpa_vazias(pasta);
    }
    Ok(n)
}
/// Apaga os arquivos listados (só dentro da pasta) e devolve quantos apagou; caso inteiro deixa o registro mínimo.
pub fn apagar(pasta: &Path, v: &Vencidos, hoje: NaiveDate) -> Result<usize, ErroGuarda> {
    apagar_com(pasta, v, hoje, None)
}
/// Apagar agora: tudo da pasta, sem olhar prazo, deixando o registro mínimo.
pub fn apagar_agora(pasta: &Path, hoje: NaiveDate, motivo: &str) -> Result<usize, ErroGuarda> {
    if motivo.trim().is_empty() {
        return Err(ErroGuarda::Contrato("motivo vazio".into()));
    }
    let raiz = pasta.canonicalize()?;
    let mut lista = Vec::new();
    arquivos(&raiz, &raiz, &mut lista)?;
    let v = Vencidos {
        caso_inteiro: true,
        arquivos: lista,
    };
    apagar_com(pasta, &v, hoje, Some(motivo))
}

#[cfg(test)]
mod testes {
    use super::*;
    use tempfile::TempDir;
    fn dia(s: &str) -> NaiveDate {
        NaiveDate::parse_from_str(s, "%Y-%m-%d").expect("data valida")
    }
    #[test]
    fn definir_ler_e_recusas() {
        let t = TempDir::new().unwrap();
        let p = dia("2026-01-01");
        let g = definir(
            t.path(),
            p,
            30,
            "prescricao",
            &["rascunho-*".into()],
            Some(5),
        )
        .unwrap();
        assert_eq!(ler(t.path()).unwrap().as_ref(), Some(&g));
        assert!(definir(t.path(), p, 0, "x", &[], None).is_err());
        assert!(definir(t.path(), p, 30, " ", &[], None).is_err());
        assert!(definir(t.path(), p, 36501, "x", &[], None).is_err());
    }
    #[test]
    fn rascunho_vencido_sai_e_pecas_ficam() {
        let t = TempDir::new().unwrap();
        let hoje = chrono::Utc::now().date_naive();
        definir(
            t.path(),
            hoje,
            3650,
            "limpeza",
            &["rascunho-*".into()],
            Some(3),
        )
        .unwrap();
        std::fs::write(t.path().join("rascunho-1.txt"), b"sujo").unwrap();
        std::fs::write(t.path().join("peca.txt"), b"peca").unwrap();
        let d10 = hoje + chrono::Days::new(10);
        let v = vencidos(t.path(), d10).unwrap();
        assert!(!v.caso_inteiro && v.arquivos.len() == 1);
        assert_eq!(apagar(t.path(), &v, d10).unwrap(), 1);
        assert!(t.path().join("peca.txt").exists() && !t.path().join("rascunho-1.txt").exists());
    }
    #[test]
    fn caso_vencido_apaga_inteiro_com_subpasta() {
        let t = TempDir::new().unwrap();
        let d = definir(t.path(), dia("2024-01-01"), 10, "limpo", &[], None).unwrap();
        std::fs::create_dir(t.path().join("sub")).unwrap();
        std::fs::write(t.path().join("sub").join("ata.pdf"), b"ata").unwrap();
        let agora = d.guardar_ate + chrono::Days::new(1);
        let v = vencidos(t.path(), agora).unwrap();
        assert!(
            v.caso_inteiro
                && v.arquivos
                    .iter()
                    .any(|p| p.to_string_lossy().ends_with("ata.pdf"))
        );
        assert!(apagar(t.path(), &v, agora).is_ok());
        assert!(ler(t.path()).unwrap().is_none());
        let reg: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(t.path().join("guarda.json")).unwrap())
                .unwrap();
        assert!(reg.get("apagado_em").is_some());
    }
    #[test]
    fn caminho_fora_da_pasta_e_recusado() {
        let a = TempDir::new().unwrap();
        let b = TempDir::new().unwrap();
        definir(a.path(), dia("2026-01-01"), 30, "x", &[], None).unwrap();
        std::fs::write(b.path().join("peca.txt"), b"peca").unwrap();
        let v = Vencidos {
            caso_inteiro: false,
            arquivos: vec![b.path().join("peca.txt")],
        };
        assert!(apagar(a.path(), &v, dia("2026-01-01")).is_err());
        assert!(b.path().join("peca.txt").exists());
    }
    #[test]
    fn apagar_agora_apaga_tudo() {
        let t = TempDir::new().unwrap();
        std::fs::create_dir(t.path().join("sub")).unwrap();
        std::fs::write(t.path().join("a.txt"), b"1").unwrap();
        std::fs::write(t.path().join("sub").join("b.txt"), b"2").unwrap();
        let n = apagar_agora(t.path(), dia("2026-02-01"), "destruido").unwrap();
        assert!(
            n >= 2
                && !t.path().join("a.txt").exists()
                && !t.path().join("sub").join("b.txt").exists()
        );
    }
}
