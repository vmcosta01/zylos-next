//! Conferência antes do `git.enviar` e do `github.abrir_pr`: nada vai direto para o ramo
//! principal, nenhuma chave sai do computador e, onde há o documento de conceitos, o pull request
//! leva o que as regras pedem. O bot não precisa lembrar: sem isto, a ferramenta recusa.

use std::path::Path;

use zylos_prs::conformidade;
use zylos_prs::modelo::{ArquivoMudado, StatusArquivo};
use zylos_prs::vazamento::{varrer_texto, verificar_push, visibilidade, Tipo, Visibilidade};

use crate::programador::git_ok;
use crate::{Contexto, ErroFerramenta};

/// O ramo principal que já existe no remoto; `None` = repositório novo, no primeiro envio.
async fn principal_do_remoto(
    pasta: &Path,
    raiz: &Path,
    remoto: &str,
    ctx: &Contexto,
) -> Option<String> {
    let cabeca = format!("refs/remotes/{remoto}/HEAD");
    if let Ok(nome) = git_ok(pasta, raiz, &["symbolic-ref", "--short", &cabeca], ctx).await {
        if let Some(ramo) = nome.trim().strip_prefix(&format!("{remoto}/")) {
            return Some(ramo.to_string());
        }
    }
    for ramo in ["main", "master"] {
        let alvo = format!("refs/remotes/{remoto}/{ramo}");
        let args = ["rev-parse", "--verify", "--quiet", &alvo];
        if git_ok(pasta, raiz, &args, ctx).await.is_ok() {
            return Some(ramo.to_string());
        }
    }
    None
}

/// Barra o envio direto ao ramo principal e o commit com chave. Caminho pessoal, e-mail e id
/// interno barram só fora de repositório `privado`.
pub(crate) async fn conferir_envio(
    pasta: &Path,
    raiz: &Path,
    remoto: &str,
    ramo: &str,
    privado: bool,
    ctx: &Contexto,
) -> Result<(), ErroFerramenta> {
    let principal = principal_do_remoto(pasta, raiz, remoto, ctx).await;
    if principal.as_deref() == Some(ramo) {
        return Err(ErroFerramenta::falhou(format!(
            "não envio direto para o ramo principal ({ramo}): crie um ramo com git.ramo, faça o \
             commit nele e abra um pull request"
        )));
    }
    let nao_conferi = |e: String| {
        ErroFerramenta::falhou(format!(
            "não consegui conferir se há segredo no que vai ser enviado: {e}"
        ))
    };
    let sha = git_ok(pasta, raiz, &["rev-parse", "HEAD"], ctx).await?;
    // Remoto todo zero: olha os commits que o remoto ainda não tem.
    let linha = format!("{ramo} {} {ramo} {}", sha.trim(), "0".repeat(40));
    let base = principal.unwrap_or_else(|| "master".into());
    let (repo, remoto) = (pasta.to_path_buf(), remoto.to_string());
    let veredito = tokio::task::spawn_blocking(move || {
        let vis = if privado {
            Visibilidade::Privado
        } else {
            visibilidade(&repo)
        };
        verificar_push(&repo, &remoto, &base, &linha, vis)
    })
    .await
    .map_err(|e| nao_conferi(e.to_string()))?
    .map_err(nao_conferi)?;
    if !veredito.barra() {
        return Ok(());
    }
    Err(ErroFerramenta::falhou(format!(
        "não envio: há chave, caminho pessoal, e-mail ou id interno nos commits. Volte ao ramo \
         principal com git.ramo, crie outro ramo e refaça a mudança sem isso (o commit antigo \
         continua com o texto).\n{}",
        veredito.relatorio()
    )))
}

/// O corpo do pull request com o bloco "o que o Victor precisa olhar", onde o documento de
/// conceitos vale; `None` onde não vale. Recusa o que as regras não deixam abrir.
pub(crate) async fn corpo_conforme(
    pasta: &Path,
    raiz: &Path,
    base: &str,
    titulo: &str,
    corpo: &str,
    ctx: &Contexto,
) -> Result<Option<String>, ErroFerramenta> {
    let improprio = varrer_texto("pull request", &format!("{titulo}\n{corpo}"));
    if improprio
        .iter()
        .any(|a| matches!(a.tipo, Tipo::Segredo | Tipo::CaminhoPessoal))
    {
        return Err(ErroFerramenta::falhou(
            "não abro: o título ou a descrição tem chave ou caminho pessoal",
        ));
    }
    let principal = format!("origin/{base}");
    let documento = format!("{principal}:{}", conformidade::DOCUMENTO);
    if git_ok(pasta, raiz, &["cat-file", "-e", &documento], ctx)
        .await
        .is_err()
    {
        return Ok(None);
    }
    let intervalo = format!("{principal}...HEAD");
    let args = ["diff", "--name-status", "--no-renames", &intervalo];
    let arquivos = arquivos_do_diff(&git_ok(pasta, raiz, &args, ctx).await?);
    let corpo = if zylos_prs::olhar::ler(corpo).is_some() {
        corpo.to_string()
    } else {
        let caminhos: Vec<String> = arquivos.iter().map(|a| a.caminho.clone()).collect();
        zylos_prs::olhar::gerar(&caminhos) + corpo
    };
    let faltas = conformidade::faltas(&corpo, &arquivos);
    if faltas.is_empty() {
        return Ok(Some(corpo));
    }
    Err(ErroFerramenta::falhou(format!(
        "não abro o pull request: {}. Acerte, faça o commit, envie e chame de novo.",
        faltas.join("; ")
    )))
}

/// Lê a saída de `git diff --name-status --no-renames`.
fn arquivos_do_diff(saida: &str) -> Vec<ArquivoMudado> {
    saida
        .lines()
        .filter_map(|l| l.split_once('\t'))
        .map(|(letra, caminho)| ArquivoMudado {
            caminho: caminho.to_string(),
            adicionadas: 0,
            removidas: 0,
            status: match letra {
                "A" => StatusArquivo::Adicionado,
                "D" => StatusArquivo::Removido,
                _ => StatusArquivo::Modificado,
            },
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    /// O bloco "o que olhar" entra sozinho; o registro que falta e a chave na descrição recusam.
    #[tokio::test]
    async fn corpo_leva_o_bloco_e_exige_o_registro_onde_ha_o_documento() {
        let d = tempfile::tempdir().unwrap();
        let (pasta, ctx) = (d.path(), Contexto::default());
        let gravar = |caminho: &str| {
            let alvo = pasta.join(caminho);
            std::fs::create_dir_all(alvo.parent().unwrap()).unwrap();
            std::fs::write(alvo, "x\n").unwrap();
        };
        async fn git(pasta: &Path, args: &[&str]) {
            let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
            git_ok(
                pasta,
                pasta,
                &[&id[..], args].concat(),
                &Contexto::default(),
            )
            .await
            .unwrap();
        }
        let caminho = format!("olhe {}:\\Users\\Fulano2\\x", 'C');
        let corpo = |texto| corpo_conforme(pasta, pasta, "main", "t", texto, &ctx);

        git(pasta, &["init", "-q"]).await;
        gravar("a.txt");
        git(pasta, &["add", "-A"]).await;
        git(pasta, &["commit", "-qm", "sem documento"]).await;
        git(pasta, &["update-ref", "refs/remotes/origin/main", "HEAD"]).await;
        assert_eq!(corpo("oi").await.unwrap(), None);
        assert!(corpo(&caminho).await.is_err());

        gravar(conformidade::DOCUMENTO);
        git(pasta, &["add", "-A"]).await;
        git(pasta, &["commit", "-qm", "documento"]).await;
        git(pasta, &["update-ref", "refs/remotes/origin/main", "HEAD"]).await;
        gravar("src/b.rs");
        git(pasta, &["add", "-A"]).await;
        git(pasta, &["commit", "-qm", "muda b"]).await;
        let recusa = corpo("oi").await.unwrap_err().to_string();
        assert!(recusa.contains("docs/trackrecord.d/"), "{recusa}");

        gravar("docs/trackrecord.d/b.md");
        git(pasta, &["add", "-A"]).await;
        git(pasta, &["commit", "-qm", "registro"]).await;
        let pronto = corpo("oi").await.unwrap().unwrap();
        assert!(pronto.starts_with(zylos_prs::olhar::INICIO) && pronto.ends_with("oi"));
    }
}
