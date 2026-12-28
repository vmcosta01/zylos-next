//! `zylos github atender` (F34.5): o zylos dentro do GitHub Actions, em qualquer repositório.
//!
//! Lê o evento que ligou o workflow e atende dois casos: alguém chamou `@zylos` numa issue ou
//! num PR, ou o CI ficou vermelho. O andamento fica num comentário só, editado no lugar, e o
//! resultado sai em `GITHUB_OUTPUT` para os passos seguintes.
//!
//! O bot nunca recebe o token do GitHub: ele só edita arquivos. Quem confere o que mudou, faz o
//! commit e envia é este comando, sempre sem forçar, e nunca para `.github/` nem `.zylos/`.
//! PR de fork é respondido sem trazer o código dele para o disco.

mod evento;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{bail, ensure, Context, Result};
use base64::Engine as _;
use clap::{Args, Subcommand};
use serde::Serialize;
use serde_json::{json, Value};
use zylos_fluxos::gatilhos::embrulhar_ate;
use zylos_prs::forja::{Forja, Github};
use zylos_prs::modelo::{EstadoCheck, Pr};

use crate::sem_tela::{acompanhar, Opcoes, OK, PRECISA_PESSOA};
use evento::{CiVermelho, Passo, Pedido, MAX_DIFF, RODAPE_COMMIT};

/// O começo do comentário que o investigador do CI escreve (`zylos-gateway`, `ci_repair`).
const MARCA_CI: &str = "<!-- zylos-ci -->";
/// Quantos jobs vermelhos vão para o diagnóstico, e quanto do fim de cada log.
const MAX_JOBS: usize = 8;
const MAX_LOG: usize = 200_000;

#[derive(Subcommand)]
pub enum GithubAcao {
    /// Atende o evento que ligou o workflow (`GITHUB_EVENT_NAME` e `GITHUB_EVENT_PATH`)
    Atender(ArgsAtender),
}

#[derive(Args)]
pub struct ArgsAtender {
    /// O bot que responde
    #[arg(long)]
    bot: String,
    /// A palavra que chama o zylos num comentário
    #[arg(long, default_value = "@zylos")]
    gatilho: String,
    /// Deixa o bot mudar arquivos e envia a correção ao ramo do PR
    #[arg(long)]
    corrigir: bool,
    /// Teto de gasto por pedido, em dólar
    #[arg(long, default_value_t = 1.0)]
    max_usd: f64,
    #[arg(long, default_value_t = 40)]
    max_passos: u32,
    #[arg(long, default_value_t = 900)]
    max_segundos: u64,
}

pub async fn rodar(base: &str, acao: GithubAcao) -> Result<()> {
    let GithubAcao::Atender(a) = acao;
    let r = atender(base, &a).await;
    let saida = match &r {
        Ok(s) => s.clone(),
        Err(e) => Saida {
            resultado: "falhou",
            resposta: format!("{e:#}"),
            ..Default::default()
        },
    };
    println!("resultado: {}", saida.resultado);
    if let Ok(arquivo) = std::env::var("GITHUB_OUTPUT") {
        saida.gravar(Path::new(&arquivo))?;
    }
    r.map(|_| ())
}

/// O que os passos seguintes do workflow leem.
#[derive(Debug, Clone, Default, Serialize)]
struct Saida {
    /// `ignorado`, `respondido`, `corrigido`, `diagnosticado` ou `falhou`.
    resultado: &'static str,
    resposta: String,
    commit: String,
    gasto_usd: f64,
}

impl Saida {
    fn ignorado(motivo: &str) -> Self {
        println!("nada a fazer: {motivo}");
        Saida {
            resultado: "ignorado",
            ..Default::default()
        }
    }

    /// Formato de várias linhas do Actions; o delimitador é sorteado para o texto não fechá-lo.
    fn gravar(&self, arquivo: &Path) -> Result<()> {
        use std::io::Write;
        let fim = format!("ZYLOS_{:032x}", rand::random::<u128>());
        let campos = [
            ("resultado", self.resultado.to_string()),
            ("resposta", self.resposta.clone()),
            ("commit", self.commit.clone()),
            ("gasto_usd", self.gasto_usd.to_string()),
            ("json", serde_json::to_string(self)?),
        ];
        let mut f = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(arquivo)
            .context("não deu para abrir o GITHUB_OUTPUT")?;
        for (nome, valor) in campos {
            writeln!(f, "{nome}<<{fim}\n{valor}\n{fim}")?;
        }
        Ok(())
    }
}

/// O repositório do evento: a API do GitHub e a cópia de trabalho.
struct Repo {
    forja: Github,
    copia: Copia,
    /// A execução do workflow, para quem quiser ver o log.
    link: String,
}

impl Repo {
    fn do_ambiente(evento: &Value) -> Result<Self> {
        let var = |n: &str| std::env::var(n).with_context(|| format!("falta a variável {n}"));
        let nome = var("GITHUB_REPOSITORY")?;
        let (dono, repo) = nome
            .split_once('/')
            .context("GITHUB_REPOSITORY precisa ser dono/repositório")?;
        let servidor = var("GITHUB_SERVER_URL")?;
        let token = var("ZYLOS_GITHUB_TOKEN")?;
        let principal = evento["repository"]["default_branch"]
            .as_str()
            .unwrap_or("main");
        Ok(Repo {
            forja: Github::novo(&var("GITHUB_API_URL")?, dono, repo, &token, principal),
            link: format!("{servidor}/{nome}/actions/runs/{}", var("GITHUB_RUN_ID")?),
            copia: Copia {
                pasta: var("GITHUB_WORKSPACE")?.into(),
                remoto: format!("{servidor}/{nome}.git"),
                servidor,
                token,
            },
        })
    }
}

async fn atender(base: &str, a: &ArgsAtender) -> Result<Saida> {
    let nome = std::env::var("GITHUB_EVENT_NAME").context("falta a variável GITHUB_EVENT_NAME")?;
    let caminho =
        std::env::var("GITHUB_EVENT_PATH").context("falta a variável GITHUB_EVENT_PATH")?;
    let evento: Value = serde_json::from_str(
        &std::fs::read_to_string(caminho).context("não deu para ler o evento do GitHub")?,
    )
    .context("o evento do GitHub não é JSON")?;
    if let Some(p) = evento::pedido_do_evento(&nome, &evento, &a.gatilho) {
        return atender_pedido(base, a, &Repo::do_ambiente(&evento)?, &p).await;
    }
    if let Some(ci) = evento::ci_do_evento(&nome, &evento) {
        return atender_ci(base, a, &Repo::do_ambiente(&evento)?, &ci).await;
    }
    Ok(Saida::ignorado("o evento não chama o zylos"))
}

async fn atender_pedido(base: &str, a: &ArgsAtender, repo: &Repo, p: &Pedido) -> Result<Saida> {
    if zylos_prs::quem_pode::eh_robo(&p.autor, p.robo) {
        return Ok(Saida::ignorado("o comentário é de um robô"));
    }
    // Sem resposta no GitHub: em repositório público, qualquer pessoa faria o zylos comentar.
    let permissao = repo.forja.permissao(&p.autor).await?;
    if !matches!(permissao.as_str(), "admin" | "write") {
        return Ok(Saida::ignorado(
            "quem pediu não pode escrever no repositório",
        ));
    }
    let mut andamento = Andamento::novo(repo, p.numero, &p.marca);
    andamento.passo("Ler o pedido").await?;
    let r = responder(base, a, repo, p, &mut andamento).await;
    match &r {
        Ok(s) => andamento.terminar(Passo::Feito, &s.resposta).await?,
        Err(e) => {
            let texto = format!("Não consegui terminar: {e:#}");
            andamento.terminar(Passo::Falhou, &texto).await?;
        }
    }
    r
}

async fn responder(
    base: &str,
    a: &ArgsAtender,
    repo: &Repo,
    p: &Pedido,
    andamento: &mut Andamento<'_>,
) -> Result<Saida> {
    let alvo = preparar(repo, p, a.corrigir).await?;
    let git_antes = retrato_do_git(&repo.copia.pasta)?;
    andamento.passo("Trabalhar no pedido").await?;
    let texto = evento::pedido_ao_bot(p, alvo.diff.as_deref(), alvo.ramo.is_some());
    let (mut resposta, gasto_usd) = perguntar(base, a, texto, alvo.ramo.is_some()).await?;
    let mut commit = String::new();
    if let Some(ramo) = &alvo.ramo {
        andamento.passo("Conferir e enviar a correção").await?;
        if let Some(sha) = repo.copia.enviar(p.numero, ramo, &git_antes).await? {
            resposta.push_str(&format!("\n\nCorreção enviada em {sha}."));
            if !p.eh_pr {
                resposta.push_str(&abrir_pr(repo, p, ramo).await);
            }
            commit = sha;
        }
    }
    if alvo.fork {
        resposta.push_str("\n\nEste PR vem de um fork: respondi pelo diff, sem mudar nada.");
    }
    Ok(Saida {
        resultado: if commit.is_empty() {
            "respondido"
        } else {
            "corrigido"
        },
        resposta,
        commit,
        gasto_usd,
    })
}

/// O que o bot vai ver e onde a correção pode entrar.
#[derive(Default)]
struct Alvo {
    diff: Option<String>,
    /// O ramo que recebe a correção; `None` = só responder.
    ramo: Option<String>,
    fork: bool,
}

async fn preparar(repo: &Repo, p: &Pedido, corrigir: bool) -> Result<Alvo> {
    repo.copia.exigir_sem_token().await?;
    if corrigir {
        repo.copia.exigir_limpa().await?;
    }
    if !p.eh_pr {
        let ramo = format!("zylos/issue-{}", p.numero);
        if corrigir {
            repo.copia.abrir_ramo_da_issue(&ramo).await?;
        }
        return Ok(Alvo {
            ramo: corrigir.then_some(ramo),
            ..Default::default()
        });
    }
    let (pr, _) = repo
        .forja
        .pr(p.numero)
        .await?
        .with_context(|| format!("o PR #{} não foi encontrado", p.numero))?;
    let diff = Some(repo.copia.trazer_pr(&pr).await?);
    Ok(Alvo {
        diff,
        ramo: (corrigir && !pr.de_fork).then_some(pr.ramo),
        fork: pr.de_fork,
    })
}

/// O PR em rascunho com a correção de uma issue, contado numa frase.
async fn abrir_pr(repo: &Repo, p: &Pedido, ramo: &str) -> String {
    let titulo = format!("zylos: {}", p.titulo);
    let corpo = format!("Fecha #{}.", p.numero);
    match repo.forja.abrir_pr(ramo, &titulo, &corpo, true).await {
        Ok(n) => format!(" Abri o PR #{n} em rascunho."),
        // O caso comum é o PR deste ramo já existir: ele recebe o commit novo sozinho.
        Err(e) => format!(" Ela está no ramo `{ramo}`; o PR não foi aberto: {e}."),
    }
}

/// Dá o pedido ao bot e devolve a resposta e o gasto em dólar.
async fn perguntar(
    base: &str,
    a: &ArgsAtender,
    pedido: String,
    corrigir: bool,
) -> Result<(String, f64)> {
    let modo = if corrigir { "sem_perguntar" } else { "plano" };
    let o = Opcoes {
        pedido,
        bot: Some(a.bot.clone()),
        max_usd: Some(a.max_usd),
        max_passos: Some(a.max_passos),
        max_segundos: Some(a.max_segundos),
        modo: Some(modo.into()),
        texto_pronto: true,
        ..Default::default()
    };
    let (codigo, r) = acompanhar(base, o, false).await?;
    ensure!(
        codigo != PRECISA_PESSOA,
        "o bot parou para pedir uma aprovação, e aqui não há quem aprove"
    );
    if codigo != OK {
        let motivo = r["erro"].as_str().or_else(|| r["motivo_fim"].as_str());
        bail!("{}", motivo.unwrap_or("o bot falhou"));
    }
    let resposta = r["resposta"]
        .as_str()
        .context("o bot terminou sem resposta")?;
    let gasto = r["gasto"]["custo_usd"].as_f64().unwrap_or(0.0);
    Ok((resposta.to_string(), gasto))
}

async fn atender_ci(base: &str, a: &ArgsAtender, repo: &Repo, ci: &CiVermelho) -> Result<Saida> {
    let jobs = jobs_vermelhos(repo, ci).await?;
    if jobs.is_empty() {
        return Ok(Saida::ignorado(
            "nenhum job vermelho com log nesta execução",
        ));
    }
    let d = investigar(base, &jobs, &ci.link).await?;
    let mut saida = Saida {
        resultado: "diagnosticado",
        resposta: d["comentario"].as_str().unwrap_or_default().to_string(),
        ..Default::default()
    };
    let Some(numero) = ci.pr else {
        println!("{}", saida.resposta);
        return Ok(saida);
    };
    if a.corrigir {
        match corrigir_ci(base, a, repo, ci, numero, &d).await {
            Ok(feito) => {
                saida.resposta.push_str(&format!("\n{}\n", feito.resposta));
                saida.gasto_usd = feito.gasto_usd;
                if !feito.commit.is_empty() {
                    saida.resultado = "corrigido";
                    saida.commit = feito.commit;
                }
            }
            Err(e) => saida
                .resposta
                .push_str(&format!("\nNão consegui corrigir: {e:#}\n")),
        }
    }
    publicar(repo, numero, MARCA_CI, &saida.resposta).await?;
    Ok(saida)
}

async fn jobs_vermelhos(repo: &Repo, ci: &CiVermelho) -> Result<Vec<Value>> {
    let mut jobs = Vec::new();
    let checks = repo.forja.checks(&ci.sha).await?;
    let vermelhos = checks.iter().filter(|c| {
        c.execucao == Some(ci.execucao)
            && matches!(c.estado, EstadoCheck::Vermelho | EstadoCheck::TempoEsgotado)
    });
    for c in vermelhos.take(MAX_JOBS) {
        let Some(log) = repo.forja.log_check(c).await? else {
            continue;
        };
        jobs.push(json!({
            "run_id": ci.execucao,
            "job": c.nome,
            "commit": ci.sha,
            "log": evento::cauda(&log, MAX_LOG),
            "conclusao": "failure",
        }));
    }
    Ok(jobs)
}

async fn investigar(base: &str, jobs: &[Value], link: &str) -> Result<Value> {
    let r = crate::http::cliente(Duration::from_secs(60))?
        .post(format!(
            "{}/api/v1/ci/investigar",
            base.trim_end_matches('/')
        ))
        .json(&json!({ "jobs": jobs, "link": link }))
        .send()
        .await
        .context("não deu para falar com o gateway")?;
    ensure!(
        r.status().is_success(),
        "o diagnóstico do CI respondeu HTTP {}",
        r.status()
    );
    r.json().await.context("diagnóstico do CI ilegível")
}

/// Pede a correção ao bot e envia. Quando não é caso de corrigir, devolve o motivo na resposta.
async fn corrigir_ci(
    base: &str,
    a: &ArgsAtender,
    repo: &Repo,
    ci: &CiVermelho,
    numero: u64,
    diagnostico: &Value,
) -> Result<Saida> {
    let sem_corrigir = |motivo: &str| {
        Ok(Saida {
            resposta: format!("Não corrigi: {motivo}."),
            ..Default::default()
        })
    };
    if !matches!(diagnostico["conclusao"].as_str(), Some("codigo" | "misto")) {
        return sem_corrigir("a falha não parece ser do código");
    }
    if ci.mensagem.contains(RODAPE_COMMIT) {
        return sem_corrigir("este commit já é uma correção minha, e uma pessoa precisa olhar");
    }
    let Some((pr, _)) = repo.forja.pr(numero).await? else {
        return sem_corrigir("o PR não foi encontrado");
    };
    if ci.de_fork || pr.de_fork {
        return sem_corrigir("o PR vem de um fork");
    }
    if pr.sha != ci.sha {
        return sem_corrigir("o PR já recebeu outro commit");
    }
    repo.copia.exigir_sem_token().await?;
    repo.copia.exigir_limpa().await?;
    let diff = repo.copia.trazer_pr(&pr).await?;
    let git_antes = retrato_do_git(&repo.copia.pasta)?;
    let mut d = diagnostico.clone();
    d["comentario"] = Value::Null;
    let pedido = format!(
        "O CI do PR #{numero} ficou vermelho. Ache a causa no repositório e corrija com a menor \
         mudança que resolve, sem apagar nem desligar teste. O zylos faz o commit e o envio; você \
         só edita. Se não der para corrigir com segurança, não mude nada e explique.\n\n{}\n\n{}\n{}\n\n\
         Termine com uma resposta curta em português: a causa e o que mudou.",
        evento::AVISO_DADO,
        embrulhar_ate("diagnostico", &d.to_string(), MAX_DIFF),
        embrulhar_ate("diff", &diff, MAX_DIFF),
    );
    let (resposta, gasto_usd) = perguntar(base, a, pedido, true).await?;
    let commit = repo.copia.enviar(numero, &pr.ramo, &git_antes).await?;
    let fim = match &commit {
        Some(sha) => format!("Correção enviada em {sha}."),
        None => "Nenhum arquivo mudou.".to_string(),
    };
    Ok(Saida {
        resultado: "corrigido",
        resposta: format!("{resposta}\n\n{fim}"),
        commit: commit.unwrap_or_default(),
        gasto_usd,
    })
}

/// O comentário de andamento: um por pedido, editado a cada passo.
struct Andamento<'a> {
    repo: &'a Repo,
    numero: u64,
    marca: &'a str,
    passos: Vec<(&'static str, Passo)>,
}

impl<'a> Andamento<'a> {
    fn novo(repo: &'a Repo, numero: u64, marca: &'a str) -> Self {
        Andamento {
            repo,
            numero,
            marca,
            passos: Vec::new(),
        }
    }

    /// Fecha o passo atual como feito e começa outro.
    async fn passo(&mut self, nome: &'static str) -> Result<()> {
        if let Some((_, p)) = self.passos.last_mut() {
            *p = Passo::Feito;
        }
        self.passos.push((nome, Passo::Agora));
        self.mostrar("").await
    }

    async fn terminar(&mut self, como: Passo, texto: &str) -> Result<()> {
        if let Some((_, p)) = self.passos.last_mut() {
            *p = como;
        }
        self.mostrar(texto).await
    }

    async fn mostrar(&self, corpo: &str) -> Result<()> {
        let texto = evento::texto_do_comentario(self.marca, &self.passos, corpo, &self.repo.link);
        publicar(self.repo, self.numero, self.marca, &texto).await
    }
}

/// Edita o comentário do zylos que começa por `marca`, ou cria um. Só vale comentário de robô:
/// uma pessoa pode copiar a marca, e o texto dela não é nosso para editar.
async fn publicar(repo: &Repo, numero: u64, marca: &str, texto: &str) -> Result<()> {
    let nosso = repo
        .forja
        .comentarios_com_autor(numero)
        .await?
        .into_iter()
        .find(|c| c.autor.ends_with("[bot]") && c.corpo.starts_with(marca));
    match nosso {
        Some(c) => repo.forja.editar_comentario(c.id, texto).await?,
        None => repo.forja.comentar(numero, texto).await?,
    }
    Ok(())
}

/// O que o git lê ou executa em cada `.git` da pasta, menos os objetos e o índice.
type RetratoGit = BTreeMap<PathBuf, Vec<u8>>;

/// O bot escreve na pasta toda, e uma configuração ou um gancho posto no `.git` faria o git
/// rodar um programa com o token na mão. Comparar este retrato antes do envio fecha isso.
fn retrato_do_git(pasta: &Path) -> Result<RetratoGit> {
    let mut retrato = RetratoGit::new();
    let mut pilha = vec![(pasta.to_path_buf(), false)];
    while let Some((atual, dentro)) = pilha.pop() {
        for e in std::fs::read_dir(&atual)
            .with_context(|| format!("não deu para ler {}", atual.display()))?
        {
            let e = e?;
            let (caminho, tipo) = (e.path(), e.file_type()?);
            let dentro = dentro || e.file_name() == ".git";
            if tipo.is_dir() {
                let objetos = dentro && atual.ends_with("objects") && e.file_name() != "info";
                if !objetos {
                    pilha.push((caminho, dentro));
                }
            } else if dentro && !caminho.ends_with(".git/index") {
                let conteudo = if tipo.is_symlink() {
                    std::fs::read_link(&caminho)?
                        .into_os_string()
                        .into_encoded_bytes()
                } else {
                    std::fs::read(&caminho)?
                };
                retrato.insert(caminho, conteudo);
            }
        }
    }
    Ok(retrato)
}

/// A cópia de trabalho do repositório.
struct Copia {
    pasta: PathBuf,
    remoto: String,
    servidor: String,
    token: String,
}

impl Copia {
    async fn git(&self, args: &[&str]) -> Result<String> {
        self.rodar_git(args, false).await
    }

    /// `rede`: o git recebe o token, só pelo ambiente deste processo e só para este servidor.
    async fn rodar_git(&self, args: &[&str], rede: bool) -> Result<String> {
        let mut c = tokio::process::Command::new("git");
        c.args(["-c", "core.hooksPath=/dev/null"])
            .args(args)
            .current_dir(&self.pasta)
            .env("GIT_TERMINAL_PROMPT", "0")
            .env_remove("ZYLOS_GITHUB_TOKEN");
        if rede {
            let senha = base64::engine::general_purpose::STANDARD
                .encode(format!("x-access-token:{}", self.token));
            c.env("GIT_CONFIG_COUNT", "1")
                .env(
                    "GIT_CONFIG_KEY_0",
                    format!("http.{}/.extraheader", self.servidor),
                )
                .env(
                    "GIT_CONFIG_VALUE_0",
                    format!("AUTHORIZATION: basic {senha}"),
                );
        }
        let s = c.output().await.context("não deu para rodar o git")?;
        ensure!(
            s.status.success(),
            "git {}: {}",
            args.first().unwrap_or(&""),
            String::from_utf8_lossy(&s.stderr).trim()
        );
        Ok(String::from_utf8_lossy(&s.stdout).into_owned())
    }

    /// O envio leva tudo que está diferente: o que já estava solto na pasta iria junto.
    async fn exigir_limpa(&self) -> Result<()> {
        let soltos = self.git(&["status", "--porcelain"]).await?;
        ensure!(
            soltos.trim().is_empty(),
            "a pasta já tinha arquivos mudados antes do pedido; use um checkout limpo"
        );
        Ok(())
    }

    /// O bot lê a pasta toda: o token que o checkout guarda no `.git` poderia acabar na resposta.
    async fn exigir_sem_token(&self) -> Result<()> {
        let config = self.git(&["config", "--list", "--name-only"]).await?;
        ensure!(
            !config.lines().any(|n| n.ends_with(".extraheader")),
            "o checkout deixou o token do GitHub na pasta; ponha `persist-credentials: false` no \
             actions/checkout"
        );
        Ok(())
    }

    /// Busca o PR e devolve o diff dele. O código só vai para o disco se não for de um fork.
    async fn trazer_pr(&self, pr: &Pr) -> Result<String> {
        let cabeca = format!("+refs/pull/{}/head:refs/zylos/pr", pr.numero);
        let base = format!("+refs/heads/{}:refs/zylos/base", pr.base);
        let mut busca = vec!["fetch", "--no-tags"];
        // O checkout do Actions traz só um commit; sem a história não há com o que comparar.
        let rasa = self.git(&["rev-parse", "--is-shallow-repository"]).await?;
        if rasa.trim() == "true" {
            busca.push("--unshallow");
        }
        busca.extend([self.remoto.as_str(), &cabeca, &base]);
        self.rodar_git(&busca, true).await?;
        if !pr.de_fork {
            self.git(&["checkout", "--detach", "refs/zylos/pr"]).await?;
        }
        self.git(&[
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "refs/zylos/base...refs/zylos/pr",
        ])
        .await
    }

    /// Continua do ramo que um pedido anterior da mesma issue deixou, se ele existe.
    async fn abrir_ramo_da_issue(&self, ramo: &str) -> Result<()> {
        let alvo = format!("refs/heads/{ramo}");
        let existe = self
            .rodar_git(&["ls-remote", &self.remoto, &alvo], true)
            .await?;
        if existe.trim().is_empty() {
            return Ok(());
        }
        let busca = format!("+{alvo}:refs/zylos/issue");
        self.rodar_git(&["fetch", "--no-tags", &self.remoto, &busca], true)
            .await?;
        self.git(&["checkout", "--detach", "refs/zylos/issue"])
            .await?;
        Ok(())
    }

    /// Commita o que o bot mudou e envia ao `ramo`, sem forçar. `None` = nada mudou.
    async fn enviar(
        &self,
        numero: u64,
        ramo: &str,
        git_antes: &RetratoGit,
    ) -> Result<Option<String>> {
        ensure!(
            retrato_do_git(&self.pasta)? == *git_antes,
            "não envio: a pasta .git mudou durante o trabalho do bot"
        );
        self.git(&["add", "--all"]).await?;
        let mudados = self
            .git(&["diff", "--cached", "--name-only", "--no-renames", "-z"])
            .await?;
        if mudados.is_empty() {
            return Ok(None);
        }
        let proibido = mudados
            .split('\0')
            .find(|c| c.starts_with(".github/") || c.starts_with(".zylos/"));
        if let Some(c) = proibido {
            bail!("não envio mudança em {c}: workflow e configuração do zylos só uma pessoa muda");
        }
        // `--text`: um `.gitattributes` do bot não esconde o conteúdo da busca por segredo.
        let varredura = [
            "diff",
            "--cached",
            "--text",
            "--no-ext-diff",
            "--no-textconv",
            "-U0",
        ];
        let diff = self.git(&varredura).await?;
        if let Some(a) = zylos_prs::vazamento::varrer_diff("correção", &diff).first() {
            bail!(
                "não envio: {} parece ter um segredo na linha {} ({})",
                a.arquivo,
                a.linha,
                a.tipo
            );
        }
        let mensagem = format!("zylos: correção pedida em #{numero}\n\n{RODAPE_COMMIT}");
        self.git(&[
            "-c",
            "user.name=zylos",
            "-c",
            "user.email=zylos@users.noreply.github.com",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "--quiet",
            "-m",
            &mensagem,
        ])
        .await?;
        let destino = format!("HEAD:refs/heads/{ramo}");
        self.rodar_git(&["push", &self.remoto, &destino], true)
            .await?;
        let sha = self.git(&["rev-parse", "HEAD"]).await?;
        Ok(Some(sha.trim().to_string()))
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    /// Um repositório no disco no lugar do GitHub, com o ramo `main` já enviado.
    async fn copia() -> (tempfile::TempDir, Copia) {
        let raiz = tempfile::tempdir().unwrap();
        let remoto = raiz.path().join("remoto.git");
        let pasta = raiz.path().join("copia");
        std::fs::create_dir_all(&pasta).unwrap();
        let c = Copia {
            pasta,
            remoto: remoto.display().to_string(),
            servidor: "https://github.exemplo".into(),
            token: "token-de-teste".into(),
        };
        c.git(&["init", "--quiet", "--bare", &c.remoto])
            .await
            .unwrap();
        c.git(&["init", "--quiet"]).await.unwrap();
        std::fs::write(c.pasta.join("a.txt"), "um\n").unwrap();
        enviar(&c, 1, "main").await.unwrap().unwrap();
        (raiz, c)
    }

    /// Envia como se o bot não tivesse mexido no `.git`.
    async fn enviar(c: &Copia, numero: u64, ramo: &str) -> Result<Option<String>> {
        c.enviar(numero, ramo, &retrato_do_git(&c.pasta)?).await
    }

    #[tokio::test]
    async fn envia_a_mudanca_com_o_rodape_que_evita_o_laco() {
        let (_raiz, c) = copia().await;
        assert_eq!(enviar(&c, 7, "conserto").await.unwrap(), None);
        std::fs::write(c.pasta.join("a.txt"), "dois\n").unwrap();
        assert!(c.exigir_limpa().await.is_err());
        let sha = enviar(&c, 7, "conserto").await.unwrap().unwrap();
        let no_remoto = c
            .git(&["ls-remote", &c.remoto, "refs/heads/conserto"])
            .await
            .unwrap();
        assert!(no_remoto.starts_with(&sha));
        let mensagem = c.git(&["log", "-1", "--format=%B"]).await.unwrap();
        assert!(mensagem.contains("#7") && mensagem.contains(RODAPE_COMMIT));
    }

    #[tokio::test]
    async fn nao_passa_por_cima_do_que_outra_pessoa_enviou() {
        let (_raiz, c) = copia().await;
        let base = c.git(&["rev-parse", "HEAD"]).await.unwrap();
        std::fs::write(c.pasta.join("a.txt"), "de outra pessoa\n").unwrap();
        enviar(&c, 1, "main").await.unwrap();
        c.git(&["checkout", "--quiet", "--detach", base.trim()])
            .await
            .unwrap();
        std::fs::write(c.pasta.join("a.txt"), "do bot\n").unwrap();
        assert!(enviar(&c, 7, "main").await.is_err());
    }

    #[tokio::test]
    async fn nao_roda_o_git_que_o_bot_preparou() {
        let (_raiz, c) = copia().await;
        let antes = retrato_do_git(&c.pasta).unwrap();
        std::fs::write(c.pasta.join("a.txt"), "dois\n").unwrap();
        c.git(&["status"]).await.unwrap();
        assert!(retrato_do_git(&c.pasta).unwrap() == antes);

        std::fs::create_dir_all(c.pasta.join("lib/.git")).unwrap();
        std::fs::write(c.pasta.join("lib/.git/config"), "[core]\n").unwrap();
        assert!(c.enviar(7, "main", &antes).await.is_err());
        std::fs::remove_dir_all(c.pasta.join("lib")).unwrap();
        c.git(&["config", "core.fsmonitor", "touch invadido"])
            .await
            .unwrap();
        let erro = c.enviar(7, "main", &antes).await.unwrap_err().to_string();
        assert!(erro.contains(".git"), "{erro}");
        assert!(!c.pasta.join("invadido").exists());
    }

    #[tokio::test]
    async fn recusa_o_token_guardado_pelo_checkout() {
        let (_raiz, c) = copia().await;
        c.exigir_sem_token().await.unwrap();
        c.git(&["config", "http.https://github.exemplo/.extraheader", "x"])
            .await
            .unwrap();
        assert!(c.exigir_sem_token().await.is_err());
    }

    #[tokio::test]
    async fn recusa_workflow_e_segredo_sem_mostrar_o_trecho() {
        let (_raiz, c) = copia().await;
        std::fs::create_dir_all(c.pasta.join(".github/workflows")).unwrap();
        std::fs::write(c.pasta.join(".github/workflows/ci.yml"), "on: push\n").unwrap();
        let erro = enviar(&c, 7, "main").await.unwrap_err().to_string();
        assert!(erro.contains(".github/workflows/ci.yml"), "{erro}");
        std::fs::remove_dir_all(c.pasta.join(".github")).unwrap();

        let segredo = format!("ghp_{}", "a1B2".repeat(9));
        // Marcar o arquivo como binário tiraria o conteúdo dele do diff.
        std::fs::write(c.pasta.join(".gitattributes"), "b.txt -diff\n").unwrap();
        std::fs::write(c.pasta.join("b.txt"), format!("token = {segredo}\n")).unwrap();
        let erro = enviar(&c, 7, "main").await.unwrap_err().to_string();
        assert!(erro.contains("b.txt"), "{erro}");
        assert!(!erro.contains(&segredo));
    }

    #[test]
    fn saida_nao_deixa_a_resposta_criar_outro_campo() {
        let d = tempfile::tempdir().unwrap();
        let arq = d.path().join("saida");
        let s = Saida {
            resultado: "respondido",
            resposta: "linha\ncommit<<X\nfalso\nX".into(),
            ..Default::default()
        };
        s.gravar(&arq).unwrap();
        let t = std::fs::read_to_string(&arq).unwrap();
        let fim = t.lines().next().unwrap().split_once("<<").unwrap().1;
        assert!(fim.len() > 30);
        assert_eq!(t.lines().filter(|l| *l == fim).count(), 5);
    }
}
