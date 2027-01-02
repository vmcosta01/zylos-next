//! A "forja" é o servidor dos PRs (GitHub). O trait deixa a fila testável sem rede; a
//! implementação de verdade usa a API REST (e uma chamada GraphQL para marcar como pronto,
//! que a REST não tem).

use crate::modelo::{ArquivoMudado, Check, EstadoCheck, Pr, StatusArquivo};
use crate::pedido::Evento;
use crate::seguranca::mascarar;
use async_trait::async_trait;
use serde_json::{json, Value};

/// Erro ao falar com a forja.
#[derive(Debug, thiserror::Error)]
pub enum ErroForja {
    #[error("o GitHub recusou ({status}): {mensagem}")]
    Recusou { status: u16, mensagem: String },
    #[error("falha de rede: {0}")]
    Rede(String),
    #[error("resposta inesperada: {0}")]
    Resposta(String),
}

/// O que a fila precisa do servidor de PRs.
#[async_trait]
pub trait Forja: Send + Sync {
    /// PRs abertos contra qualquer base (a fila filtra).
    async fn prs_abertos(&self) -> Result<Vec<Pr>, ErroForja>;
    /// Arquivos do diff do PR.
    async fn arquivos(&self, numero: u64) -> Result<Vec<ArquivoMudado>, ErroForja>;
    /// Logins de quem fez os commits do PR.
    async fn autores_commits(&self, numero: u64) -> Result<Vec<(String, String)>, ErroForja>;
    /// Checks de um commit.
    async fn checks(&self, sha: &str) -> Result<Vec<Check>, ErroForja>;
    /// Log de um check (pode não existir).
    async fn log_check(&self, check: &Check) -> Result<Option<String>, ErroForja>;
    /// Roda de novo os jobs que falharam de uma execução.
    async fn rodar_de_novo(&self, execucao: u64) -> Result<(), ErroForja>;
    /// Cancela uma execução (79.2). Padrão: nada a fazer.
    async fn cancelar(&self, _execucao: u64) -> Result<(), ErroForja> {
        Ok(())
    }
    /// Tira o PR do rascunho.
    async fn marcar_pronto(&self, numero: u64) -> Result<(), ErroForja>;
    async fn comentar(&self, numero: u64, texto: &str) -> Result<(), ErroForja>;
    /// Merge (squash) do PR, só se a ponta ainda for `sha`. Devolve o commit no master.
    async fn merge(&self, numero: u64, sha: &str, titulo: &str) -> Result<String, ErroForja>;
    async fn apagar_ramo(&self, ramo: &str) -> Result<(), ErroForja>;
    /// Abre um PR. Devolve o número.
    async fn abrir_pr(
        &self,
        ramo: &str,
        titulo: &str,
        corpo: &str,
        rascunho: bool,
    ) -> Result<u64, ErroForja>;
    /// Commit atual do ramo principal.
    async fn sha_principal(&self) -> Result<String, ErroForja>;
    /// Arquivos que mudaram de `base` até `ponta`, só quando `ponta` descende de `base` (push
    /// novo em cima do antigo). `None` quando não dá para saber: história reescrita, lista
    /// grande demais ou forja sem suporte. Usado pela regra da árvore (54.11).
    async fn arquivos_entre(
        &self,
        _base: &str,
        _ponta: &str,
    ) -> Result<Option<Vec<String>>, ErroForja> {
        Ok(None)
    }
    /// 43.1: issues e comentários de issue/PR criados ou editados desde `desde` (RFC 3339),
    /// do mais antigo ao mais novo.
    async fn eventos_desde(&self, _desde: &str) -> Result<Vec<Evento>, ErroForja> {
        Ok(Vec::new())
    }
    /// 48.5: `Some(true)` quando o PR conflita com a base; `None` quando a forja não sabe.
    async fn conflito(&self, _numero: u64) -> Result<Option<bool>, ErroForja> {
        Ok(None)
    }
    /// Corpos dos comentários de uma issue ou PR (para achar o marcador escondido da resposta).
    async fn comentarios(&self, _numero: u64) -> Result<Vec<String>, ErroForja> {
        Ok(Vec::new())
    }
    /// 57.15: comentários de uma issue ou PR com id e autor, em ordem de criação.
    async fn comentarios_com_autor(
        &self,
        _numero: u64,
    ) -> Result<Vec<crate::conversa::Comentario>, ErroForja> {
        Ok(Vec::new())
    }
    /// 57.15: troca o texto de um comentário já publicado.
    async fn editar_comentario(&self, _id: u64, _texto: &str) -> Result<(), ErroForja> {
        Err(ErroForja::Resposta(
            "esta forja não edita comentários".into(),
        ))
    }
    /// Um PR e o corpo dele (a jornada da 48.6 fica no corpo).
    async fn pr(&self, _numero: u64) -> Result<Option<(Pr, String)>, ErroForja> {
        Ok(None)
    }
    /// Corpo (descrição) do PR (F58.11). `None` quando a forja não sabe ler.
    async fn corpo(&self, _numero: u64) -> Result<Option<String>, ErroForja> {
        Ok(None)
    }
    /// Issues abertas (PR não conta).
    async fn issues_abertas(&self) -> Result<Vec<crate::conversa::Issue>, ErroForja> {
        Ok(Vec::new())
    }
    /// Os últimos 300 commits do ramo principal, do mais antigo ao mais novo.
    async fn commits_principal(&self) -> Result<Vec<crate::conversa::Commit>, ErroForja> {
        Ok(Vec::new())
    }
    /// A versão mais antiga, das 10 tags `v*` mais novas, que contém o commit.
    async fn versao_com(&self, _sha: &str) -> Result<Option<String>, ErroForja> {
        Ok(None)
    }
    /// Fecha uma issue como concluída.
    async fn fechar_issue(&self, _numero: u64) -> Result<(), ErroForja> {
        Ok(())
    }
}

/// GitHub pela API REST.
pub struct Github {
    cliente: reqwest::Client,
    api: String,
    dono: String,
    repo: String,
    token: String,
    principal: String,
}

impl std::fmt::Debug for Github {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Github")
            .field("api", &self.api)
            .field("repo", &format!("{}/{}", self.dono, self.repo))
            .field("token", &"***")
            .finish()
    }
}

/// 48.5: `mergeable` de `GET /pulls/{n}`; null (o GitHub ainda calcula) é "não sei".
fn conflito_de(pr: &Value) -> Option<bool> {
    pr["mergeable"].as_bool().map(|pode| !pode)
}

/// Converte o estado de um check run do GitHub.
pub fn estado_check(status: &str, conclusao: Option<&str>) -> EstadoCheck {
    if matches!(status, "queued" | "waiting" | "requested" | "pending") {
        return EstadoCheck::NaFila;
    }
    if status != "completed" {
        return EstadoCheck::Rodando;
    }
    match conclusao.unwrap_or("") {
        "success" => EstadoCheck::Verde,
        "cancelled" => EstadoCheck::Cancelado,
        "timed_out" => EstadoCheck::TempoEsgotado,
        "skipped" | "neutral" | "stale" => EstadoCheck::Neutro,
        _ => EstadoCheck::Vermelho,
    }
}

/// Id da execução do GitHub Actions a partir do `details_url` de um check run deste repositório.
pub fn execucao_do_link(link: &str, dono: &str, repo: &str) -> Option<u64> {
    let prefixo = format!("https://github.com/{dono}/{repo}/actions/runs/");
    let resto = link.strip_prefix(&prefixo)?;
    resto.split('/').next()?.parse().ok()
}

/// Lê um PR do JSON da API.
pub fn pr_do_json(v: &Value) -> Option<Pr> {
    let base_repo = v["base"]["repo"]["full_name"].as_str();
    let head_repo = v["head"]["repo"]["full_name"].as_str();
    Some(Pr {
        numero: v["number"].as_u64()?,
        titulo: v["title"].as_str().unwrap_or("").to_string(),
        ramo: v["head"]["ref"].as_str()?.to_string(),
        base: v["base"]["ref"].as_str()?.to_string(),
        sha: v["head"]["sha"].as_str()?.to_string(),
        autor: v["user"]["login"].as_str().unwrap_or("").to_string(),
        rascunho: v["draft"].as_bool().unwrap_or(false),
        // Sem repositório de origem (fork apagado) também conta como fork.
        de_fork: head_repo.is_none() || head_repo != base_repo,
        criado_em: v["created_at"].as_str().unwrap_or("").to_string(),
    })
}

/// Lê um arquivo do diff do JSON da API.
pub fn arquivo_do_json(v: &Value) -> Option<ArquivoMudado> {
    let status = match v["status"].as_str()? {
        "added" => StatusArquivo::Adicionado,
        "removed" => StatusArquivo::Removido,
        "renamed" => StatusArquivo::Renomeado {
            de: v["previous_filename"]
                .as_str()
                .filter(|d| !d.is_empty())?
                .to_string(),
        },
        _ => StatusArquivo::Modificado,
    };
    Some(ArquivoMudado {
        caminho: v["filename"].as_str()?.to_string(),
        adicionadas: v["additions"].as_u64().unwrap_or(0) as u32,
        removidas: v["deletions"].as_u64().unwrap_or(0) as u32,
        status,
    })
}

impl Github {
    pub fn novo(api: &str, dono: &str, repo: &str, token: &str, principal: &str) -> Self {
        Github {
            cliente: reqwest::Client::builder()
                .user_agent("zylos-prs")
                .build()
                .unwrap_or_default(),
            api: api.trim_end_matches('/').to_string(),
            dono: dono.to_string(),
            repo: repo.to_string(),
            token: token.to_string(),
            principal: principal.to_string(),
        }
    }

    fn url(&self, caminho: &str) -> String {
        format!("{}/repos/{}/{}/{}", self.api, self.dono, self.repo, caminho)
    }

    /// Endereço de um arquivo num commit, que serve de imagem no corpo do PR.
    pub fn link_do_arquivo(&self, commit: &str, caminho: &str) -> String {
        format!(
            "https://github.com/{}/{}/blob/{commit}/{caminho}?raw=true",
            self.dono, self.repo
        )
    }

    /// O que a pessoa pode fazer no repositório: "admin", "write", "read" ou "none".
    pub async fn permissao(&self, login: &str) -> Result<String, ErroForja> {
        let v = self
            .get(&format!("collaborators/{login}/permission"))
            .await?;
        Ok(v["permission"].as_str().unwrap_or("none").to_string())
    }

    fn esconder(&self, t: &str) -> String {
        mascarar(t, std::slice::from_ref(&self.token))
    }

    /// Grava o recibo de saída antes de enviar dados da pessoa.
    fn recibo_saida(url: &str, corpo: &[u8], chave: &str) -> Result<(), ErroForja> {
        let destino =
            zylos_egress::recibo::Destino::de_url(zylos_egress::recibo::TipoDestino::Conector, url);
        let consentimento = zylos_egress::recibo::Consentimento::Configuracao {
            chave: chave.to_string(),
        };
        zylos_egress::recibo::registrar(&destino, corpo, consentimento)
            .map_err(|b| ErroForja::Rede(format!("saída bloqueada antes do envio: {b:?}")))?;
        Ok(())
    }

    async fn pedir(
        &self,
        metodo: reqwest::Method,
        url: &str,
        corpo: Option<Value>,
    ) -> Result<(u16, Value), ErroForja> {
        let mut r = self
            .cliente
            .request(metodo.clone(), url)
            .bearer_auth(&self.token)
            .header("Accept", "application/vnd.github+json")
            .header("X-GitHub-Api-Version", "2022-11-28");
        if let Some(ref c) = corpo {
            let bytes = serde_json::to_vec(c)
                .map_err(|e| ErroForja::Rede(format!("falha ao serializar corpo: {e}")))?;
            Self::recibo_saida(url, &bytes, "integracao:forja")?;
            r = r.header("content-type", "application/json").body(bytes);
        } else if metodo == reqwest::Method::GET {
            Self::recibo_saida(url, url.as_bytes(), "integracao:forja")?;
        }
        let resp = r
            .send()
            .await
            .map_err(|e| ErroForja::Rede(self.esconder(&e.to_string())))?;
        let status = resp.status().as_u16();
        let texto = resp
            .text()
            .await
            .map_err(|e| ErroForja::Rede(self.esconder(&e.to_string())))?;
        let v: Value = serde_json::from_str(&texto).unwrap_or(Value::String(texto));
        if !(200..300).contains(&status) {
            let m = v["message"].as_str().map(String::from).unwrap_or_else(|| {
                v.as_str()
                    .unwrap_or("sem detalhe")
                    .chars()
                    .take(300)
                    .collect()
            });
            return Err(ErroForja::Recusou {
                status,
                mensagem: self.esconder(&m),
            });
        }
        Ok((status, v))
    }

    async fn get(&self, caminho: &str) -> Result<Value, ErroForja> {
        Ok(self
            .pedir(reqwest::Method::GET, &self.url(caminho), None)
            .await?
            .1)
    }

    /// Lê todas as páginas de uma lista (page=N, 100 por página, até 10 páginas). Lista que
    /// não acaba nas 10 páginas é erro: diff, commits ou checks pela metade não valem.
    async fn paginas(&self, caminho: &str, campo: Option<&str>) -> Result<Vec<Value>, ErroForja> {
        let mut tudo = vec![];
        let sep = if caminho.contains('?') { '&' } else { '?' };
        for pagina in 1..=10 {
            let v = self
                .get(&format!("{caminho}{sep}per_page=100&page={pagina}"))
                .await?;
            let lista = match campo {
                Some(c) => v[c].as_array().cloned().unwrap_or_default(),
                None => v.as_array().cloned().unwrap_or_default(),
            };
            let n = lista.len();
            tudo.extend(lista);
            if n < 100 {
                return Ok(tudo);
            }
        }
        Err(ErroForja::Resposta(format!(
            "a lista de {caminho} passa de 1000 itens; não confiro pela metade"
        )))
    }
}

#[async_trait]
impl Forja for Github {
    async fn prs_abertos(&self) -> Result<Vec<Pr>, ErroForja> {
        Ok(self
            .paginas("pulls?state=open", None)
            .await?
            .iter()
            .filter_map(pr_do_json)
            .collect())
    }

    async fn corpo(&self, numero: u64) -> Result<Option<String>, ErroForja> {
        let v = self.get(&format!("pulls/{numero}")).await?;
        Ok(Some(v["body"].as_str().unwrap_or_default().to_string()))
    }

    async fn arquivos(&self, numero: u64) -> Result<Vec<ArquivoMudado>, ErroForja> {
        let v = self.paginas(&format!("pulls/{numero}/files"), None).await?;
        // Uma entrada que não dá para ler derruba a lista inteira: nada de diff parcial.
        let arquivos: Vec<ArquivoMudado> = v
            .iter()
            .map(arquivo_do_json)
            .collect::<Option<_>>()
            .ok_or_else(|| ErroForja::Resposta("arquivo do diff sem nome ou status".into()))?;
        // A API para em 3000 arquivos; diff incompleto não pode valer para regra nenhuma.
        if arquivos.len() >= 3000 {
            return Err(ErroForja::Resposta(
                "diff grande demais para conferir arquivo a arquivo".into(),
            ));
        }
        Ok(arquivos)
    }

    async fn autores_commits(&self, numero: u64) -> Result<Vec<(String, String)>, ErroForja> {
        let v = self
            .paginas(&format!("pulls/{numero}/commits"), None)
            .await?;
        Ok(v.iter()
            .map(|c| {
                let sha = c["sha"].as_str().unwrap_or("").to_string();
                (sha, autor_do_commit(c))
            })
            .collect())
    }

    async fn checks(&self, sha: &str) -> Result<Vec<Check>, ErroForja> {
        let v = self
            .paginas(&format!("commits/{sha}/check-runs"), Some("check_runs"))
            .await?;
        // Statuses antigos (`commits/{sha}/status`) também contam: um vermelho ali barra o PR.
        let st = self.get(&format!("commits/{sha}/status")).await?;
        let statuses = st["statuses"].as_array().cloned().unwrap_or_default();
        let mut lista: Vec<Check> = statuses
            .iter()
            .map(|s| Check {
                id: 0,
                nome: s["context"].as_str().unwrap_or("status").to_string(),
                estado: match s["state"].as_str() {
                    Some("success") => EstadoCheck::Verde,
                    Some("pending") => EstadoCheck::Rodando,
                    _ => EstadoCheck::Vermelho,
                },
                execucao: None,
            })
            .collect();
        lista.extend(crate::modelo::mais_recentes(
            v.iter()
                .map(|c| {
                    let do_actions = c["app"]["slug"].as_str() == Some("github-actions");
                    Check {
                        id: c["id"].as_u64().unwrap_or(0),
                        nome: c["name"].as_str().unwrap_or("").to_string(),
                        estado: estado_check(
                            c["status"].as_str().unwrap_or(""),
                            c["conclusion"].as_str(),
                        ),
                        execucao: if do_actions {
                            c["details_url"]
                                .as_str()
                                .and_then(|l| execucao_do_link(l, &self.dono, &self.repo))
                        } else {
                            None
                        },
                    }
                })
                .collect(),
        ));
        Ok(lista)
    }

    async fn log_check(&self, check: &Check) -> Result<Option<String>, ErroForja> {
        if check.execucao.is_none() {
            return Ok(None);
        }
        match self.get(&format!("actions/jobs/{}/logs", check.id)).await {
            Ok(Value::String(s)) => Ok(Some(self.esconder(&s))),
            Ok(v) => Ok(Some(self.esconder(&v.to_string()))),
            Err(ErroForja::Recusou {
                status: 404 | 410, ..
            }) => Ok(None),
            Err(e) => Err(e),
        }
    }

    async fn rodar_de_novo(&self, execucao: u64) -> Result<(), ErroForja> {
        self.pedir(
            reqwest::Method::POST,
            &self.url(&format!("actions/runs/{execucao}/rerun-failed-jobs")),
            None,
        )
        .await
        .map(|_| ())
    }

    async fn cancelar(&self, execucao: u64) -> Result<(), ErroForja> {
        let url = |sufixo: &str| self.url(&format!("actions/runs/{execucao}/{sufixo}"));
        if self
            .pedir(reqwest::Method::POST, &url("cancel"), None)
            .await
            .is_ok()
        {
            return Ok(());
        }
        self.pedir(reqwest::Method::POST, &url("force-cancel"), None)
            .await
            .map(|_| ())
    }

    async fn marcar_pronto(&self, numero: u64) -> Result<(), ErroForja> {
        let v = self.get(&format!("pulls/{numero}")).await?;
        let Some(id) = v["node_id"].as_str() else {
            return Err(ErroForja::Resposta("PR sem node_id".into()));
        };
        let corpo = json!({
            "query": "mutation($id: ID!) { markPullRequestReadyForReview(input: {pullRequestId: $id}) { pullRequest { isDraft } } }",
            "variables": { "id": id },
        });
        let (_, r) = self
            .pedir(
                reqwest::Method::POST,
                &format!("{}/graphql", self.api),
                Some(corpo),
            )
            .await?;
        if let Some(e) = r["errors"].as_array().and_then(|e| e.first()) {
            return Err(ErroForja::Resposta(self.esconder(&e.to_string())));
        }
        Ok(())
    }

    async fn comentar(&self, numero: u64, texto: &str) -> Result<(), ErroForja> {
        self.pedir(
            reqwest::Method::POST,
            &self.url(&format!("issues/{numero}/comments")),
            Some(json!({ "body": self.esconder(&zylos_egress::publicar::limpo(&zylos_egress::tela::limpar(texto))) })),
        )
        .await
        .map(|_| ())
    }

    async fn merge(&self, numero: u64, sha: &str, titulo: &str) -> Result<String, ErroForja> {
        let (_, v) = self
            .pedir(
                reqwest::Method::PUT,
                &self.url(&format!("pulls/{numero}/merge")),
                Some(json!({
                    "sha": sha,
                    "merge_method": "squash",
                    "commit_title": format!("{titulo} (#{numero})"),
                })),
            )
            .await?;
        v["sha"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| ErroForja::Resposta("merge sem sha".into()))
    }

    async fn apagar_ramo(&self, ramo: &str) -> Result<(), ErroForja> {
        match self
            .pedir(
                reqwest::Method::DELETE,
                &self.url(&format!("git/refs/heads/{ramo}")),
                None,
            )
            .await
        {
            Ok(_)
            | Err(ErroForja::Recusou {
                status: 422 | 404, ..
            }) => Ok(()),
            Err(e) => Err(e),
        }
    }

    async fn abrir_pr(
        &self,
        ramo: &str,
        titulo: &str,
        corpo: &str,
        rascunho: bool,
    ) -> Result<u64, ErroForja> {
        let (_, v) = self
            .pedir(
                reqwest::Method::POST,
                &self.url("pulls"),
                Some(json!({
                    "title": titulo,
                    "body": self.esconder(&zylos_egress::publicar::limpo(&zylos_egress::tela::limpar(corpo))),
                    "head": ramo,
                    "base": self.principal,
                    "draft": rascunho,
                })),
            )
            .await?;
        v["number"]
            .as_u64()
            .ok_or_else(|| ErroForja::Resposta("PR sem número".into()))
    }

    async fn arquivos_entre(
        &self,
        base: &str,
        ponta: &str,
    ) -> Result<Option<Vec<String>>, ErroForja> {
        let v = self.get(&format!("compare/{base}...{ponta}")).await?;
        let arquivos = v["files"].as_array().cloned().unwrap_or_default();
        // A comparação corta em 300 arquivos: lista cortada não serve para a regra da árvore.
        if v["status"].as_str() != Some("ahead") || arquivos.len() >= 300 {
            return Ok(None);
        }
        Ok(Some(
            arquivos
                .iter()
                .filter_map(|a| a["filename"].as_str().map(String::from))
                .collect(),
        ))
    }

    async fn conflito(&self, numero: u64) -> Result<Option<bool>, ErroForja> {
        let v = self.get(&format!("pulls/{numero}")).await?;
        Ok(conflito_de(&v))
    }

    async fn sha_principal(&self) -> Result<String, ErroForja> {
        let v = self.get(&format!("branches/{}", self.principal)).await?;
        v["commit"]["sha"]
            .as_str()
            .map(String::from)
            .ok_or_else(|| ErroForja::Resposta("ramo principal sem commit".into()))
    }

    async fn eventos_desde(&self, desde: &str) -> Result<Vec<Evento>, ErroForja> {
        let desde = desde.replace(':', "%3A").replace('+', "%2B");
        let filtro = format!("sort=updated&direction=asc&per_page={POR_PAGINA}&since={desde}");
        let issues = self.get(&format!("issues?state=all&{filtro}")).await?;
        let comentarios = self.get(&format!("issues/comments?{filtro}")).await?;
        let issues: Vec<Evento> = lista(&issues).iter().filter_map(evento_de_issue).collect();
        let comentarios: Vec<Evento> = lista(&comentarios)
            .iter()
            .filter_map(evento_de_comentario)
            .collect();
        Ok(juntar_eventos(issues, comentarios))
    }

    async fn pr(&self, numero: u64) -> Result<Option<(Pr, String)>, ErroForja> {
        let v = self.get(&format!("pulls/{numero}")).await?;
        Ok(pr_do_json(&v).map(|p| (p, v["body"].as_str().unwrap_or("").to_string())))
    }

    async fn comentarios(&self, numero: u64) -> Result<Vec<String>, ErroForja> {
        let v = self
            .get(&format!("issues/{numero}/comments?per_page=100"))
            .await?;
        Ok(v.as_array()
            .map(|l| {
                l.iter()
                    .map(|c| c["body"].as_str().unwrap_or("").to_string())
                    .collect()
            })
            .unwrap_or_default())
    }

    async fn comentarios_com_autor(
        &self,
        numero: u64,
    ) -> Result<Vec<crate::conversa::Comentario>, ErroForja> {
        let todos = self
            .paginas(&format!("issues/{numero}/comments"), None)
            .await?;
        Ok(todos
            .iter()
            .filter_map(|c| {
                Some(crate::conversa::Comentario {
                    id: c["id"].as_u64()?,
                    autor: c["user"]["login"].as_str().unwrap_or("").to_string(),
                    corpo: c["body"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect())
    }

    async fn editar_comentario(&self, id: u64, texto: &str) -> Result<(), ErroForja> {
        self.pedir(
            reqwest::Method::PATCH,
            &self.url(&format!("issues/comments/{id}")),
            Some(json!({ "body": self.esconder(&zylos_egress::tela::limpar(texto)) })),
        )
        .await
        .map(|_| ())
    }

    async fn issues_abertas(&self) -> Result<Vec<crate::conversa::Issue>, ErroForja> {
        let todos = self.paginas("issues?state=open", None).await?;
        Ok(todos
            .iter()
            .filter(|v| v.get("pull_request").is_none())
            .filter_map(|v| {
                Some(crate::conversa::Issue {
                    numero: v["number"].as_u64()?,
                    titulo: v["title"].as_str().unwrap_or("").to_string(),
                    corpo: v["body"].as_str().unwrap_or("").to_string(),
                })
            })
            .collect())
    }

    async fn commits_principal(&self) -> Result<Vec<crate::conversa::Commit>, ErroForja> {
        let mut commits = Vec::new();
        for pagina in 1..=3 {
            let v = self
                .get(&format!(
                    "commits?sha={}&per_page=100&page={pagina}",
                    self.principal
                ))
                .await?;
            let n = lista(&v).len();
            commits.extend(lista(&v).iter().filter_map(|c| {
                Some(crate::conversa::Commit {
                    sha: c["sha"].as_str()?.to_string(),
                    mensagem: c["commit"]["message"].as_str()?.to_string(),
                })
            }));
            if n < 100 {
                break;
            }
        }
        commits.reverse();
        Ok(commits)
    }

    async fn versao_com(&self, sha: &str) -> Result<Option<String>, ErroForja> {
        let tags = self.get("tags?per_page=100").await?;
        let tags = lista(&tags);
        let versoes = tags
            .iter()
            .filter_map(|t| t["name"].as_str())
            .filter(|n| n.starts_with('v'));
        let mut achada = None;
        for nome in versoes.take(10) {
            let v = self.get(&format!("compare/{sha}...{nome}")).await?;
            if !matches!(v["status"].as_str(), Some("ahead" | "identical")) {
                break;
            }
            achada = Some(nome.to_string());
        }
        Ok(achada)
    }

    async fn fechar_issue(&self, numero: u64) -> Result<(), ErroForja> {
        self.pedir(
            reqwest::Method::PATCH,
            &self.url(&format!("issues/{numero}")),
            Some(json!({ "state": "closed", "state_reason": "completed" })),
        )
        .await
        .map(|_| ())
    }
}

/// Itens por página nas consultas de eventos.
const POR_PAGINA: usize = 100;

fn lista(v: &Value) -> Vec<Value> {
    v.as_array().cloned().unwrap_or_default()
}

/// Junta as duas listas em ordem de atualização. Uma lista que veio cheia pode ter mais
/// eventos depois do último dela: os da outra lista mais novos que esse ficam para a próxima
/// consulta, senão `desde` passaria por cima dos que faltam.
fn juntar_eventos(issues: Vec<Evento>, comentarios: Vec<Evento>) -> Vec<Evento> {
    let corte = [&issues, &comentarios]
        .into_iter()
        .filter(|l| l.len() >= POR_PAGINA)
        .filter_map(|l| l.last().map(|e| e.atualizado.clone()))
        .min();
    let mut eventos: Vec<Evento> = issues
        .into_iter()
        .chain(comentarios)
        .filter(|e| corte.as_ref().is_none_or(|c| e.atualizado <= *c))
        .collect();
    eventos.sort_by(|a, b| a.atualizado.cmp(&b.atualizado));
    eventos
}

/// Uma issue (ou PR) da lista `issues` como pedido possível (43.1).
pub fn evento_de_issue(v: &Value) -> Option<Evento> {
    let titulo = v["title"].as_str().unwrap_or("");
    let corpo = v["body"].as_str().unwrap_or("");
    evento(
        v,
        "issue",
        v["number"].as_u64()?,
        format!("{titulo}\n\n{corpo}"),
    )
}

/// Um comentário de issue/PR como pedido possível (43.1); o número sai do fim de `issue_url`.
pub fn evento_de_comentario(v: &Value) -> Option<Evento> {
    let numero = v["issue_url"].as_str()?.rsplit('/').next()?.parse().ok()?;
    evento(
        v,
        "comentario",
        numero,
        v["body"].as_str().unwrap_or("").to_string(),
    )
}

fn evento(v: &Value, tipo: &str, numero: u64, corpo: String) -> Option<Evento> {
    Some(Evento {
        id: format!("{tipo}:{}", v["id"].as_u64()?),
        numero,
        autor: v["user"]["login"].as_str()?.to_string(),
        robo: v["user"]["type"].as_str() == Some("Bot"),
        corpo,
        url: v["html_url"].as_str().unwrap_or("").to_string(),
        atualizado: v["updated_at"].as_str().unwrap_or("").to_string(),
    })
}

/// O login de quem fez o commit. Sem conta do GitHub ligada sobra só o nome, que qualquer um
/// escreve: vai com a observação, para nunca bater com a lista de autores.
fn autor_do_commit(c: &Value) -> String {
    match c["author"]["login"].as_str() {
        Some(login) => login.to_string(),
        None => format!(
            "{} (sem conta do GitHub)",
            c["commit"]["author"]["name"]
                .as_str()
                .unwrap_or("desconhecido")
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nome_sem_conta_nunca_passa_por_login() {
        let c = |login: Value| json!({"author": login, "commit": {"author": {"name": "dono"}}});
        assert_eq!(autor_do_commit(&c(json!({"login": "dono"}))), "dono");
        assert_eq!(
            autor_do_commit(&c(Value::Null)),
            "dono (sem conta do GitHub)"
        );
    }

    #[test]
    fn conflito_pelo_mergeable() {
        assert_eq!(
            conflito_de(&serde_json::json!({"mergeable": false})),
            Some(true)
        );
        assert_eq!(
            conflito_de(&serde_json::json!({"mergeable": true})),
            Some(false)
        );
        assert_eq!(conflito_de(&serde_json::json!({"mergeable": null})), None);
    }

    #[test]
    fn le_pr_e_detecta_fork() {
        let v = json!({
            "number": 12, "title": "docs", "draft": true, "created_at": "2026-12-03T00:00:00Z",
            "user": {"login": "zylos-bot"},
            "head": {"ref": "zylos/x", "sha": "abc", "repo": {"full_name": "d/r"}},
            "base": {"ref": "master", "repo": {"full_name": "d/r"}},
        });
        let p = pr_do_json(&v).unwrap();
        assert_eq!(p.numero, 12);
        assert!(p.rascunho);
        assert!(!p.de_fork);
        let mut f = v.clone();
        f["head"]["repo"] = json!({"full_name": "outro/r"});
        assert!(pr_do_json(&f).unwrap().de_fork);
        f["head"]["repo"] = Value::Null;
        assert!(pr_do_json(&f).unwrap().de_fork);
    }

    #[test]
    fn le_arquivo_renomeado() {
        let a = arquivo_do_json(&json!({
            "filename": "docs/b.md", "status": "renamed", "previous_filename": ".github/a.yml",
            "additions": 3, "deletions": 1
        }))
        .unwrap();
        assert_eq!(
            a.status,
            StatusArquivo::Renomeado {
                de: ".github/a.yml".into()
            }
        );
    }

    #[test]
    fn estados_e_execucao() {
        assert_eq!(estado_check("in_progress", None), EstadoCheck::Rodando);
        assert_eq!(estado_check("queued", None), EstadoCheck::NaFila);
        assert_eq!(estado_check("waiting", None), EstadoCheck::NaFila);
        assert_eq!(estado_check("requested", None), EstadoCheck::NaFila);
        assert_eq!(estado_check("pending", None), EstadoCheck::NaFila);
        assert_eq!(
            estado_check("completed", Some("success")),
            EstadoCheck::Verde
        );
        assert_eq!(
            estado_check("completed", Some("cancelled")),
            EstadoCheck::Cancelado
        );
        assert_eq!(
            estado_check("completed", Some("skipped")),
            EstadoCheck::Neutro
        );
        assert_eq!(
            estado_check("completed", Some("failure")),
            EstadoCheck::Vermelho
        );
        assert_eq!(
            execucao_do_link("https://github.com/d/r/actions/runs/42/job/7", "d", "r"),
            Some(42)
        );
        assert_eq!(
            execucao_do_link("https://github.com/outro/r/actions/runs/42/job/7", "d", "r"),
            None
        );
    }

    #[test]
    fn debug_nao_mostra_token() {
        let g = Github::novo(
            "https://api.github.com",
            "d",
            "r",
            "ghp_segredo1234567890",
            "master",
        );
        assert!(!format!("{g:?}").contains("segredo"));
    }

    #[test]
    fn eventos_de_issue_e_de_comentario() {
        let issue = json!({
            "id": 100, "number": 10, "title": "Arrumar bug", "body": null,
            "html_url": "https://github.com/d/r/issues/10",
            "updated_at": "2026-12-13T10:00:00Z",
            "user": {"login": "paulo", "type": "User"}
        });
        let e = evento_de_issue(&issue).unwrap();
        assert_eq!(
            (
                e.id.as_str(),
                e.numero,
                e.autor.as_str(),
                e.robo,
                e.corpo.as_str()
            ),
            ("issue:100", 10, "paulo", false, "Arrumar bug\n\n")
        );
        let comentario = json!({
            "id": 200, "body": "atualize as deps",
            "html_url": "https://github.com/d/r/issues/5#issuecomment-200",
            "updated_at": "2026-12-13T11:00:00Z",
            "issue_url": "https://api.github.com/repos/d/r/issues/5",
            "user": {"login": "renovate[bot]", "type": "Bot"}
        });
        let e = evento_de_comentario(&comentario).unwrap();
        assert_eq!(
            (e.id.as_str(), e.numero, e.robo, e.corpo.as_str()),
            ("comentario:200", 5, true, "atualize as deps")
        );
        assert_eq!(evento_de_comentario(&json!({"id": 1, "body": "x"})), None);
    }

    #[test]
    fn pagina_cheia_segura_os_eventos_mais_novos_da_outra_lista() {
        let ev = |id: &str, hora: &str| Evento {
            id: id.into(),
            numero: 1,
            autor: "a".into(),
            robo: false,
            corpo: String::new(),
            url: String::new(),
            atualizado: format!("2026-12-12T{hora}Z"),
        };
        let issues = vec![ev("issue:1", "10:00:00"), ev("issue:2", "12:00:00")];
        let comentarios: Vec<Evento> = (0..POR_PAGINA)
            .map(|i| ev(&format!("comentario:{i}"), "11:00:00"))
            .collect();
        let juntos = juntar_eventos(issues.clone(), comentarios);
        assert_eq!(juntos.len(), POR_PAGINA + 1);
        assert_eq!(juntos[0].id, "issue:1");
        assert!(juntos.iter().all(|e| e.id != "issue:2"));
        // Sem lista cheia, nada fica de fora.
        assert_eq!(juntar_eventos(issues, vec![]).len(), 2);
    }
}
