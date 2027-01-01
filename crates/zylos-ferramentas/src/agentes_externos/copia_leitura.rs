//! Cópia descartável da pasta para os agentes que não têm "só leitura" de verdade (292).
//!
//! Pelo ACP, o zylos só recusa o que o agente pergunta. O Codex e o Claude Code, conforme a
//! configuração da pessoa, rodam comandos e gravam sem perguntar. Por isso eles leem uma cópia:
//! os arquivos como estão agora (com o que ainda não foi para o git) e, num repositório, um clone
//! com o histórico e os ramos. O que o git ignora fica de fora.
//!
//! Isto não é um isolamento: o agente roda com as permissões da pessoa e, se souber um caminho de
//! fora da cópia, pode gravar lá. A cópia tira do caminho dele a pasta de verdade.

use std::path::{Component, Path, PathBuf};
use std::time::Duration;

use sha2::{Digest, Sha256};
use tokio_util::sync::CancellationToken;
use walkdir::WalkDir;
use zylos_posse::dono;

use super::{git_ou_erro, novo_id};
use crate::programador::repositorio;
use crate::{Contexto, ErroFerramenta};

const MAX_ARQUIVOS: usize = 50_000;
const MAX_BYTES: u64 = 1024 * 1024 * 1024;
const TIPO: &str = "leitura";

/// Apaga a cópia ao cair.
pub(super) struct CopiaLeitura {
    dir: PathBuf,
    id: String,
    /// A pasta pedida, dentro da cópia.
    pub(super) pasta: PathBuf,
    real: PathBuf,
}

impl Drop for CopiaLeitura {
    fn drop(&mut self) {
        // No Windows a pasta em uso não sai: o agente pode levar um instante para morrer.
        for _ in 0..40 {
            match dono::apagar(&self.dir, TIPO, &self.id) {
                Err(dono::ErroPosse::Io { .. }) => std::thread::sleep(Duration::from_millis(50)),
                Err(e) => {
                    tracing::warn!("não apago a cópia de leitura {}: {e}", self.id);
                    return;
                }
                Ok(()) => return,
            }
        }
        tracing::warn!("a cópia de leitura {} ficou no disco", self.id);
    }
}

impl CopiaLeitura {
    /// Copia `pasta` (dentro de `raiz`, as duas canônicas). `sessao` é a que vai continuar: o
    /// agente só acha a conversa antiga se a pasta tiver o mesmo caminho.
    pub(super) async fn criar(
        delegacoes: &Path,
        agente: &str,
        sessao: Option<&str>,
        raiz: &Path,
        pasta: &Path,
        ctx: &Contexto,
    ) -> Result<CopiaLeitura, ErroFerramenta> {
        let id = sessao
            .and_then(|s| std::fs::read_to_string(bilhete(delegacoes, agente, s)).ok())
            .filter(|id| super::id_valido(id))
            .unwrap_or_else(|| novo_id(agente));
        let dir = delegacoes.join(&id);
        let falha = |e: String| ErroFerramenta::falhou(format!("não deu para copiar a pasta: {e}"));
        if dir.exists() {
            // Sobra de um zylos que caiu no meio.
            dono::apagar(&dir, TIPO, &id).map_err(|e| falha(e.to_string()))?;
        }
        std::fs::create_dir_all(&dir).map_err(|e| falha(e.to_string()))?;
        dono::marcar(&dir, TIPO, &id).map_err(|e| falha(e.to_string()))?;
        let mut copia = CopiaLeitura {
            pasta: dir.join("arvore"),
            dir,
            id,
            real: pasta.to_path_buf(),
        };
        let arvore = copia.pasta.clone();

        let repo = match repositorio(pasta, raiz, ctx).await? {
            Some(r) => Some(r.canonicalize().unwrap_or(r)).filter(|r| r.starts_with(raiz)),
            None => None,
        };
        // O repositório inteiro, para o agente ver o contexto; se ele for grande demais, só a pasta.
        let escolha = match &repo {
            Some(repo) => listar(repo, true, raiz, ctx)
                .await
                .ok()
                .map(|l| (repo.clone(), l)),
            None => None,
        };
        let com_git = escolha.is_some();
        let (base, lista) = match escolha {
            Some(e) => e,
            None => {
                let lista = listar(pasta, repo.is_some(), raiz, ctx)
                    .await
                    .map_err(falha)?;
                (pasta.to_path_buf(), lista)
            }
        };
        if com_git {
            if let Err(e) = clonar(&base, &arvore, raiz, ctx).await {
                // Sem o histórico a leitura ainda serve.
                tracing::warn!("cópia de leitura sem o histórico do git: {e}");
            }
        }
        let destino = arvore.join(pasta.strip_prefix(&base).unwrap_or(Path::new("")));
        copia.pasta = destino.clone();

        // A tarefa do disco leva a cópia junto: se a chamada for largada no meio, ela para no
        // próximo arquivo e só então a cópia é apagada.
        let parar = CancellationToken::new();
        let _parar = parar.clone().drop_guard();
        let cancelar = ctx.cancelar.clone();
        let origem = base.clone();
        let para = arvore.clone();
        let copia = tokio::task::spawn_blocking(move || {
            for rel in &lista {
                if parar.is_cancelled() || cancelar.is_cancelled() {
                    return Err("execução cancelada".to_string());
                }
                copiar(&origem, rel, &para).map_err(|e| format!("{}: {e}", rel.display()))?;
            }
            std::fs::create_dir_all(&destino).map_err(|e| e.to_string())?;
            Ok(copia)
        })
        .await
        .map_err(|e| falha(e.to_string()))?
        .map_err(falha)?;
        if com_git {
            // Sem isso o git da cópia diria que tudo foi apagado.
            let _ = git_ou_erro(&arvore, &arvore, &["reset", "-q"], ctx).await;
        }
        Ok(copia)
    }

    /// Anota que `sessao` rodou nesta cópia, para continuar depois no mesmo caminho.
    pub(super) fn anotar_sessao(&self, delegacoes: &Path, agente: &str, sessao: &str) {
        let caminho = bilhete(delegacoes, agente, sessao);
        let gravou = caminho
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&caminho, &self.id));
        if let Err(e) = gravou {
            tracing::warn!("a sessão {sessao} pode não continuar depois: {e}");
        }
    }

    /// O texto da pessoa com a cópia no lugar da pasta de verdade.
    pub(super) fn para_a_copia(&self, texto: &str) -> String {
        trocar_caminho(texto, &limpo(&self.real), &limpo(&self.pasta))
    }

    /// O texto do agente com a pasta de verdade no lugar da cópia.
    pub(super) fn para_a_real(&self, texto: &str) -> String {
        let real = limpo(&self.real);
        let mut texto = trocar_caminho(texto, &limpo(&self.pasta), &real);
        if let Ok(canonica) = self.pasta.canonicalize() {
            texto = trocar_caminho(&texto, &limpo(&canonica), &real);
        }
        // No Windows o agente costuma responder em JSON, com cada `\` escrito como `\\`.
        for copia in [
            limpo(&self.pasta),
            self.pasta
                .canonicalize()
                .map(|c| limpo(&c))
                .unwrap_or_default(),
        ] {
            if copia.contains('\\') {
                texto = trocar_caminho(
                    &texto,
                    &copia.replace('\\', r"\\"),
                    &real.replace('\\', r"\\"),
                );
            }
        }
        texto
    }
}

/// Onde fica anotada a cópia de uma sessão. O id da sessão vem do agente: vira impressão.
fn bilhete(delegacoes: &Path, agente: &str, sessao: &str) -> PathBuf {
    let marca = Sha256::digest(format!("{agente}\n{sessao}").as_bytes());
    let nome: String = marca.iter().take(16).map(|b| format!("{b:02x}")).collect();
    delegacoes.join("leituras").join(nome)
}

/// Sem o prefixo `\\?\` que o Windows põe no caminho canônico.
fn limpo(caminho: &Path) -> String {
    let t = caminho.to_string_lossy();
    t.strip_prefix(r"\\?\").unwrap_or(&t).to_string()
}

/// Troca `de` por `para` onde `de` é o caminho inteiro ou uma pasta dele: `/a/b` não mexe em
/// `/a/bc` nem em `/x/a/b`.
fn trocar_caminho(texto: &str, de: &str, para: &str) -> String {
    let parte_de_nome = |c: char| c.is_alphanumeric() || c == '_' || c == '-';
    let mut saida = String::with_capacity(texto.len());
    let mut lido = 0;
    for (i, _) in texto.match_indices(de) {
        let fim = i + de.len();
        let antes = texto[..i].chars().next_back();
        let depois = texto[fim..].chars().next();
        if antes.is_some_and(|c| parte_de_nome(c) || c == '.') || depois.is_some_and(parte_de_nome)
        {
            continue;
        }
        saida.push_str(&texto[lido..i]);
        saida.push_str(para);
        lido = fim;
    }
    saida.push_str(&texto[lido..]);
    saida
}

/// Os arquivos de `base`, relativos a ela. Erro quando passam do limite.
async fn listar(
    base: &Path,
    git: bool,
    raiz: &Path,
    ctx: &Contexto,
) -> Result<Vec<PathBuf>, String> {
    let do_git = if git {
        let args = ["ls-files", "-z", "-co", "--exclude-standard"];
        let saida = git_ou_erro(base, raiz, &args, ctx)
            .await
            .map_err(|e| e.to_string())?;
        Some(saida)
    } else {
        None
    };
    let base = base.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let mut lista = Vec::new();
        let mut bytes = 0;
        let mut juntar = |rel: PathBuf| {
            // O arquivo apagado e ainda não registrado no git continua na lista dele.
            let Ok(meta) = std::fs::metadata(base.join(&rel)) else {
                return Ok(());
            };
            bytes += meta.len();
            lista.push(rel);
            if lista.len() > MAX_ARQUIVOS || bytes > MAX_BYTES {
                return Err(format!(
                    "ela passa de {MAX_ARQUIVOS} arquivos ou de {} GB; escolha em `caminho` uma \
                     pasta menor",
                    MAX_BYTES >> 30
                ));
            }
            Ok(())
        };
        if let Some(nomes) = do_git {
            for nome in nomes.split('\0').filter(|n| !n.is_empty()) {
                juntar(PathBuf::from(nome))?;
            }
        } else {
            let entradas = WalkDir::new(&base)
                .into_iter()
                .filter_entry(|e| e.file_name() != ".git");
            for e in entradas.flatten().filter(|e| !e.file_type().is_dir()) {
                if let Ok(rel) = e.path().strip_prefix(&base) {
                    juntar(rel.to_path_buf())?;
                }
            }
        }
        Ok(lista)
    })
    .await
    .map_err(|e| e.to_string())?
}

/// Copia um arquivo. Link vira o arquivo que ele aponta, e só se for de dentro da pasta: gravar
/// por um link mexeria no arquivo de verdade.
fn copiar(base: &Path, rel: &Path, arvore: &Path) -> std::io::Result<()> {
    if !rel.components().all(|c| matches!(c, Component::Normal(_))) {
        return Ok(());
    }
    let Ok(origem) = base.join(rel).canonicalize() else {
        return Ok(());
    };
    // Submódulo e link para pasta ficam de fora.
    if !origem.starts_with(base) || !origem.is_file() {
        return Ok(());
    }
    let destino = arvore.join(rel);
    if let Some(pasta) = destino.parent() {
        std::fs::create_dir_all(pasta)?;
    }
    std::fs::copy(origem, destino).map(drop)
}

/// Um clone que usa os objetos do repositório sem poder mudar os ramos dele, com os mesmos ramos
/// e sem o endereço de onde veio.
async fn clonar(
    repo: &Path,
    arvore: &Path,
    raiz: &Path,
    ctx: &Contexto,
) -> Result<(), ErroFerramenta> {
    let para = arvore.to_string_lossy();
    let args = ["clone", "-q", "--shared", "--no-checkout", "--", ".", &para];
    git_ou_erro(repo, raiz, &args, ctx).await?;
    let ramos = [
        "fetch",
        "-q",
        "--update-head-ok",
        "origin",
        "+refs/heads/*:refs/heads/*",
        "+refs/remotes/*:refs/remotes/*",
    ];
    let _ = git_ou_erro(arvore, arvore, &ramos, ctx).await;
    let sem_origem = ["config", "--remove-section", "remote.origin"];
    git_ou_erro(arvore, arvore, &sem_origem, ctx)
        .await
        .map(drop)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn troca_o_caminho_do_windows_escrito_em_json() {
        let t = |x: &str| trocar_caminho(x, r"C:\\t\\arvore", r"C:\\repo");
        assert_eq!(
            t(r#"{"pasta":"C:\\t\\arvore\\x"}"#),
            r#"{"pasta":"C:\\repo\\x"}"#
        );
        assert_eq!(
            t(r#"{"pasta":"C:\\t\\arvores"}"#),
            r#"{"pasta":"C:\\t\\arvores"}"#
        );
    }

    #[test]
    fn troca_so_o_caminho_inteiro() {
        let t = |x: &str| trocar_caminho(x, "/a/b", "/c");
        assert_eq!(
            t("veja /a/b/x.rs e (/a/b), não /a/bc"),
            "veja /c/x.rs e (/c), não /a/bc"
        );
        assert_eq!(t("/x/a/b e /a/b"), "/x/a/b e /c");
        assert_eq!(t("nada"), "nada");
    }
}
