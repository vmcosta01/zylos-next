//! Conferência antes do `git.enviar` e do `github.abrir_pr`: nada vai direto para o ramo
//! principal, nenhuma chave sai do computador e, onde há o documento de conceitos, o pull request
//! leva o que as regras pedem. O bot não precisa lembrar: sem isto, a ferramenta recusa.

use std::path::Path;

use zylos_prs::conformidade;
use zylos_prs::modelo::{ArquivoMudado, StatusArquivo};
use zylos_prs::vazamento::{varrer_texto, verificar_push, visibilidade, Tipo, Visibilidade};

use crate::programador::git_ok;
use crate::tarefa::{no_plano, Simplificacao, Tarefa};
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
    let mut faltas = conformidade::faltas(&corpo, &arquivos);
    let mut motivos: Vec<String> = Vec::new();
    if let Some(tarefa) = &ctx.tarefa {
        let recusas = recusas_da_tarefa(pasta, raiz, &arquivos, tarefa, ctx).await;
        faltas.extend(recusas);
        motivos.extend(tarefa.pede_sim.iter().cloned());
        if let Simplificacao::SemComo(motivo) = &tarefa.simplificacao {
            if arquivos.iter().any(|a| !eh_documento(&a.caminho)) {
                motivos.push(format!("ninguém simplificou o código: {motivo}"));
            }
        }
    }
    if !faltas.is_empty() {
        return Err(ErroFerramenta::falhou(format!(
            "não abro o pull request: {}. Acerte, faça o commit, envie e chame de novo.",
            faltas.join("; ")
        )));
    }
    if motivos.is_empty() {
        return Ok(Some(corpo));
    }
    Ok(Some(format!(
        "{corpo}\n\n{}",
        conformidade::marcar_pede_sim(&motivos)
    )))
}

/// As recusas da tarefa: subagente, plano, arquivos fora do plano e simplificação.
async fn recusas_da_tarefa(
    pasta: &Path,
    raiz: &Path,
    arquivos: &[ArquivoMudado],
    tarefa: &Tarefa,
    ctx: &Contexto,
) -> Vec<String> {
    let mut recusas = Vec::new();
    if tarefa.subagente {
        recusas
            .push("quem abre o pull request é a conversa principal, que tem o plano".to_string());
    }
    let plano = match &tarefa.arquivos_do_plano {
        Some(plano) => plano,
        None => {
            recusas.push("falta o plano da tarefa: use plano.tarefa".to_string());
            return recusas;
        }
    };
    let prefixo = prefixo_do_repositorio(pasta, raiz, ctx).await;
    let fora: Vec<String> = arquivos
        .iter()
        .filter(|a| !a.caminho.starts_with(conformidade::PASTA_REGISTRO))
        .map(|a| format!("{prefixo}{}", a.caminho))
        .filter(|caminho| !no_plano(caminho, plano))
        .map(|caminho| format!("`{caminho}`"))
        .collect();
    if !fora.is_empty() {
        let mut texto = fora.iter().take(10).cloned().collect::<Vec<_>>().join(", ");
        if fora.len() > 10 {
            texto.push_str(&format!(" e mais {}", fora.len() - 10));
        }
        recusas.push(format!(
            "fora do plano: {texto}; ponha no plano com plano.tarefa ou desfaça"
        ));
    }
    if matches!(tarefa.simplificacao, Simplificacao::Falta)
        && arquivos.iter().any(|a| !eh_documento(&a.caminho))
    {
        recusas.push(
            "falta a passada do `simplificador-codigo` depois da última mudança: chame \
             agente.delegar com esse perfil, rode testes.rodar e faça o commit"
                .to_string(),
        );
    }
    recusas
}

/// O pedaço da pasta de trabalho até o topo do repositório (`repo/`): o diff é relativo ao topo e o
/// plano é relativo à pasta de trabalho. Vazio quando são a mesma pasta.
async fn prefixo_do_repositorio(pasta: &Path, raiz: &Path, ctx: &Contexto) -> String {
    let Ok(topo) = git_ok(pasta, raiz, &["rev-parse", "--show-toplevel"], ctx).await else {
        return String::new();
    };
    let dentro = std::fs::canonicalize(topo.trim())
        .ok()
        .zip(std::fs::canonicalize(raiz).ok())
        .and_then(|(topo, raiz)| topo.strip_prefix(raiz).map(Path::to_path_buf).ok());
    dentro
        .iter()
        .flat_map(|d| d.components())
        .map(|c| format!("{}/", c.as_os_str().to_string_lossy()))
        .collect()
}

/// Documento: `.md`, `.txt` ou dentro de `docs/`.
pub fn eh_documento(caminho: &str) -> bool {
    caminho.ends_with(".md") || caminho.ends_with(".txt") || caminho.starts_with("docs/")
}

/// Grava no `git config --local` do repositório que o ramo é da tarefa.
pub(crate) async fn marcar_ramo_da_tarefa(pasta: &Path, raiz: &Path, ramo: &str, ctx: &Contexto) {
    let Some(tarefa) = &ctx.tarefa else {
        return;
    };
    let chave = format!("branch.{ramo}.zylostarefa");
    if let Err(e) = git_ok(pasta, raiz, &["config", "--local", &chave, &tarefa.id], ctx).await {
        tracing::warn!("não marquei o ramo {ramo} da tarefa {}: {e}", tarefa.id);
    }
}

/// Erro se esta conversa já abriu o PR de outro ramo: cada tarefa pede uma conversa nova.
pub(crate) async fn recusar_outra_tarefa(
    pasta: &Path,
    raiz: &Path,
    ramo: &str,
    ctx: &Contexto,
) -> Result<(), ErroFerramenta> {
    match outro_ramo_da_tarefa(pasta, raiz, ramo, ctx).await {
        None => Ok(()),
        Some(outro) => Err(ErroFerramenta::falhou(format!(
            "esta conversa já abriu o pull request do ramo `{outro}`, e cada tarefa pede uma \
             conversa nova. Para continuar aquele, volte ao ramo dele; para outra tarefa, diga \
             à pessoa para abrir uma conversa nova."
        ))),
    }
}

/// Outro ramo, diferente de `ramo`, com PR aberto por esta mesma tarefa.
async fn outro_ramo_da_tarefa(
    pasta: &Path,
    raiz: &Path,
    ramo: &str,
    ctx: &Contexto,
) -> Option<String> {
    let tarefa = ctx.tarefa.as_ref()?;
    let saida = git_ok(
        pasta,
        raiz,
        &[
            "config",
            "--local",
            "--get-regexp",
            r"^branch\..*\.zylostarefa$",
        ],
        ctx,
    )
    .await
    .ok()?;
    for linha in saida.lines() {
        let Some((chave, id)) = linha.split_once(' ') else {
            continue;
        };
        if id.trim() != tarefa.id {
            continue;
        }
        let Some(nome) = chave
            .strip_prefix("branch.")
            .and_then(|r| r.strip_suffix(".zylostarefa"))
        else {
            continue;
        };
        if nome != ramo {
            return Some(nome.to_string());
        }
    }
    None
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
    use crate::Ferramenta;

    fn gravar(pasta: &Path, caminho: &str) {
        let alvo = pasta.join(caminho);
        std::fs::create_dir_all(alvo.parent().unwrap()).unwrap();
        std::fs::write(alvo, "x\n").unwrap();
    }

    async fn git(pasta: &Path, args: &[&str]) {
        let id = ["-c", "user.name=t", "-c", "user.email=t@t"];
        let args = [&id[..], args].concat();
        git_ok(pasta, pasta, &args, &Contexto::default())
            .await
            .unwrap();
    }

    async fn commitar(pasta: &Path, mensagem: &str) {
        git(pasta, &["add", "-A"]).await;
        git(pasta, &["commit", "-qm", mensagem]).await;
    }

    /// O commit atual vira o `origin/main`.
    async fn publicar_base(pasta: &Path) {
        git(pasta, &["update-ref", "refs/remotes/origin/main", "HEAD"]).await;
    }

    /// O bloco "o que olhar" entra sozinho; o registro que falta e a chave na descrição recusam.
    #[tokio::test]
    async fn corpo_leva_o_bloco_e_exige_o_registro_onde_ha_o_documento() {
        let d = tempfile::tempdir().unwrap();
        let (pasta, ctx) = (d.path(), Contexto::default());
        let caminho = format!("olhe {}:\\Users\\Fulano2\\x", 'C');
        let corpo = |texto| corpo_conforme(pasta, pasta, "main", "t", texto, &ctx);

        git(pasta, &["init", "-q"]).await;
        gravar(pasta, "a.txt");
        commitar(pasta, "sem documento").await;
        publicar_base(pasta).await;
        assert_eq!(corpo("oi").await.unwrap(), None);
        assert!(corpo(&caminho).await.is_err());

        gravar(pasta, conformidade::DOCUMENTO);
        commitar(pasta, "documento").await;
        publicar_base(pasta).await;
        gravar(pasta, "src/b.rs");
        commitar(pasta, "muda b").await;
        let recusa = corpo("oi").await.unwrap_err().to_string();
        assert!(recusa.contains("docs/trackrecord.d/"), "{recusa}");

        gravar(pasta, "docs/trackrecord.d/b.md");
        commitar(pasta, "registro").await;
        let pronto = corpo("oi").await.unwrap().unwrap();
        assert!(pronto.starts_with(zylos_prs::olhar::INICIO) && pronto.ends_with("oi"));
    }

    /// Repositório com o documento na base e um PR que mexe em `mexidos` e traz o registro.
    async fn repo_com_pr(mexidos: &[&str]) -> tempfile::TempDir {
        let d = tempfile::tempdir().unwrap();
        git(d.path(), &["init", "-q"]).await;
        gravar(d.path(), conformidade::DOCUMENTO);
        commitar(d.path(), "base").await;
        publicar_base(d.path()).await;
        for caminho in mexidos.iter().chain(&["docs/trackrecord.d/b.md"]) {
            gravar(d.path(), caminho);
        }
        commitar(d.path(), "muda").await;
        d
    }

    /// Tarefa em ordem: plano com `src/b.rs` e a passada do simplificador feita.
    fn em_ordem() -> Tarefa {
        Tarefa {
            id: "t1".into(),
            arquivos_do_plano: Some(vec!["src/b.rs".into()]),
            simplificacao: Simplificacao::Feita,
            ..Default::default()
        }
    }

    async fn abrir(raiz: &Path, repo: &Path, tarefa: Tarefa) -> Result<String, String> {
        let ctx = Contexto {
            tarefa: Some(std::sync::Arc::new(tarefa)),
            ..Default::default()
        };
        corpo_conforme(repo, raiz, "main", "t", "oi", &ctx)
            .await
            .map(Option::unwrap)
            .map_err(|e| e.to_string())
    }

    #[tokio::test]
    async fn regras_da_tarefa_ao_abrir_o_pr() {
        let d = repo_com_pr(&["src/b.rs"]).await;
        let p = d.path();
        assert!(abrir(p, p, em_ordem()).await.unwrap().ends_with("oi"));

        let recusas = [
            (
                Tarefa {
                    arquivos_do_plano: None,
                    ..em_ordem()
                },
                "falta o plano",
            ),
            (
                Tarefa {
                    arquivos_do_plano: Some(vec!["src/a.rs".into()]),
                    ..em_ordem()
                },
                "fora do plano: `src/b.rs`;",
            ),
            (
                Tarefa {
                    simplificacao: Simplificacao::Falta,
                    ..em_ordem()
                },
                "simplificador-codigo",
            ),
            (
                Tarefa {
                    subagente: true,
                    ..em_ordem()
                },
                "conversa principal",
            ),
        ];
        for (tarefa, esperado) in recusas {
            let recusa = abrir(p, p, tarefa).await.unwrap_err();
            assert!(recusa.contains(esperado), "{recusa}");
        }

        let tarefa = Tarefa {
            simplificacao: Simplificacao::SemComo("não delega".into()),
            pede_sim: vec!["ninguém conferiu o plano".into()],
            ..em_ordem()
        };
        let corpo = abrir(p, p, tarefa).await.unwrap();
        assert_eq!(
            conformidade::pede_sim_do_corpo(&corpo),
            [
                "ninguém conferiu o plano",
                "ninguém simplificou o código: não delega"
            ]
        );
    }

    #[tokio::test]
    async fn so_documento_nao_pede_simplificador() {
        let d = repo_com_pr(&["LEIA.md"]).await;
        let tarefa = Tarefa {
            arquivos_do_plano: Some(vec!["LEIA.md".into()]),
            simplificacao: Simplificacao::Falta,
            ..em_ordem()
        };
        assert!(abrir(d.path(), d.path(), tarefa).await.is_ok());
    }

    /// O plano fala da pasta de trabalho; o repositório pode estar dentro dela.
    #[tokio::test]
    async fn plano_vale_com_o_repositorio_numa_subpasta() {
        let d = repo_com_pr(&["src/b.rs"]).await;
        let repo = d.path().file_name().unwrap().to_str().unwrap().to_string();
        let raiz = d.path().parent().unwrap();
        let com = |arquivo: String| Tarefa {
            arquivos_do_plano: Some(vec![arquivo]),
            ..em_ordem()
        };
        let certo = com(format!("{repo}/src/b.rs"));
        abrir(raiz, d.path(), certo).await.unwrap();
        assert!(abrir(raiz, d.path(), com("src/b.rs".into())).await.is_err());
    }

    #[tokio::test]
    async fn acha_o_outro_ramo_so_da_mesma_tarefa() {
        let d = repo_com_pr(&["src/b.rs"]).await;
        let p = d.path();
        let ctx = |id: &str| Contexto {
            tarefa: Some(std::sync::Arc::new(Tarefa {
                id: id.into(),
                ..em_ordem()
            })),
            ..Default::default()
        };
        marcar_ramo_da_tarefa(p, p, "claude/Ramo.a", &ctx("t1")).await;
        for (ramo, id, esperado) in [
            ("ramo-b", "t1", Some("claude/Ramo.a")),
            ("claude/Ramo.a", "t1", None),
            ("ramo-b", "t2", None),
        ] {
            let outro = outro_ramo_da_tarefa(p, p, ramo, &ctx(id)).await;
            assert_eq!(outro.as_deref(), esperado);
        }

        let criar = |id: &str| {
            let ctx = Contexto {
                pasta_trabalho: Some(p.to_path_buf()),
                ..ctx(id)
            };
            async move {
                let pedido = serde_json::json!({"nome": "ramo-b"});
                crate::repositorio::Ramo::default()
                    .executar(pedido, &ctx)
                    .await
            }
        };
        let recusa = criar("t1").await.unwrap_err().to_string();
        assert!(recusa.contains("conversa nova"), "{recusa}");
        criar("t2").await.unwrap();
    }
}
