//! 334: as imagens de tela que as ferramentas devolvem (navegador, computador, celular): os
//! quadros do visor e a cópia no banco das execuções.
//!
//! De fábrica nenhuma fica depois da tarefa, e as de antes desta versão não são tocadas.
//! `ZYLOS_GUARDAR_IMAGENS_DIAS` é a escolha da pessoa (no desktop, nas Preferências) e vale
//! também para as antigas: quantos dias ficam, `0` = nenhuma, `sempre` = nunca apagar.

use std::path::{Path, PathBuf};
use std::time::Duration;

use zylos_agente::capturas;

use crate::execucoes_api::ExecucoesState;

const HORA: Duration = Duration::from_secs(60 * 60);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Guarda {
    /// Não guarda as novas; as antigas esperam a escolha da pessoa.
    SemEscolha,
    Dias(u32),
    Sempre,
}

/// Valor que não dá para entender não conta como escolha: apagar não tem volta.
fn guarda(valor: Option<&str>) -> Guarda {
    match valor.map(str::trim) {
        Some(v) if v.eq_ignore_ascii_case("sempre") => Guarda::Sempre,
        Some(v) => v.parse().map_or(Guarda::SemEscolha, Guarda::Dias),
        None => Guarda::SemEscolha,
    }
}

fn guarda_do_ambiente() -> Guarda {
    guarda(crate::bots_api::ambiente("ZYLOS_GUARDAR_IMAGENS_DIAS").as_deref())
}

/// As imagens continuam guardadas depois da tarefa?
pub fn guarda_quadros() -> bool {
    !matches!(guarda_do_ambiente(), Guarda::SemEscolha | Guarda::Dias(0))
}

/// As pastas `.capturas`: a do dono local e a de cada tenant.
fn pastas_de_quadros(espacos: &Path) -> Vec<PathBuf> {
    let tenants = std::fs::read_dir(espacos.join(crate::identidade::PASTA_TENANTS));
    std::iter::once(espacos.to_path_buf())
        .chain(tenants.into_iter().flatten().flatten().map(|t| t.path()))
        .map(|p| p.join(".capturas"))
        .collect()
}

/// Aplica a escolha. A limpeza das antigas roda 10 minutos depois de o zylos subir e, daí em diante, a cada hora.
pub fn ligar(st: &ExecucoesState) {
    if let (false, Some(b)) = (guarda_quadros(), &st.banco) {
        b.nao_guardar_imagens();
    }
    let Guarda::Dias(dias) = guarda_do_ambiente() else {
        return;
    };
    let Ok(h) = tokio::runtime::Handle::try_current() else {
        return;
    };
    // Com 0, a última hora fica: a tarefa pode ainda estar usando a imagem.
    let idade = Duration::from_secs(u64::from(dias) * 24 * 60 * 60).max(HORA);
    let (espacos, banco) = (st.espacos.clone(), st.banco.clone());
    h.spawn(async move {
        tokio::time::sleep(HORA / 6).await;
        let mut desde = None;
        loop {
            let ate = chrono::Utc::now() - idade;
            let (espacos, banco) = (espacos.clone(), banco.clone());
            let feito = tokio::task::spawn_blocking(move || {
                let quadros: usize = pastas_de_quadros(&espacos)
                    .iter()
                    .map(|p| capturas::apagar_antigas(p, idade))
                    .sum();
                let execucoes = banco.map_or(Ok(0), |b| b.apagar_imagens(desde, ate));
                (quadros, execucoes)
            })
            .await;
            match feito {
                Ok((quadros, Ok(execucoes))) => {
                    // O que já foi olhado não muda mais: a próxima volta começa daqui.
                    desde = Some(ate);
                    if quadros + execucoes > 0 {
                        tracing::info!(quadros, execucoes, "imagens de tela antigas apagadas");
                    }
                }
                Ok((_, Err(e))) => {
                    tracing::warn!(erro = %e, "imagens antigas não apagadas do banco")
                }
                Err(e) => tracing::warn!(erro = %e, "limpeza das imagens parou"),
            }
            tokio::time::sleep(HORA).await;
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sem_escolha_nao_apaga_as_antigas() {
        assert_eq!(guarda(None), Guarda::SemEscolha);
        assert_eq!(guarda(Some("abc")), Guarda::SemEscolha);
        assert_eq!(guarda(Some("30")), Guarda::Dias(30));
        assert_eq!(guarda(Some("0")), Guarda::Dias(0));
        assert_eq!(guarda(Some(" Sempre ")), Guarda::Sempre);
    }

    #[test]
    fn acha_os_quadros_do_dono_e_de_cada_tenant() {
        let d = tempfile::tempdir().unwrap();
        for tenant in [zylos_agente::TENANT_LOCAL, "acme"] {
            let p = crate::identidade::raiz_do_tenant(d.path(), tenant).join(".capturas");
            std::fs::create_dir_all(&p).unwrap();
            assert!(pastas_de_quadros(d.path()).contains(&p), "{tenant}");
        }
    }
}
