//! Uma rodada da fila: confere o master depois dos merges anteriores, vigia o CI dos PRs,
//! separa quem pode entrar (sim do Victor ou regra aprovada), testa em lotes, faz o merge na
//! ordem e avisa o que ficou para trás. O daemon chama [`rodar`] de tempos em tempos.

pub use crate::aviso::Aviso;
use crate::ci::{self, Acao};
use crate::estado::{Estado, MergeFeito, Pedido};
use crate::fila::{self, Bancada};
use crate::forja::{ErroForja, Forja};
use crate::git::{Atualizacao, ErroGit, GitLocal};
use crate::modelo::{situacao, EstadoCheck, Origem, Pr, SituacaoCi};
use crate::regras::{self, Decisao, RegraAutoMerge};
use crate::revisao::{self, PedidoRevisao};
use crate::revisor::{RevisorConflito, SemRevisor, SEM_REVISOR};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

/// Operações de git que o ciclo usa além do teste do lote.
pub trait Repositorio: Bancada {
    fn atualizar_ramo(&self, pr: &Pr) -> Result<Atualizacao, ErroGit>;
    fn reverter(&self, sha: &str, numero: u64) -> Result<String, ErroGit>;
    /// Trechos em conflito entre o master e o PR (vazio se não conflitam).
    fn trechos_conflito(&self, pr: &Pr) -> Result<String, ErroGit>;
}

impl Repositorio for GitLocal {
    fn atualizar_ramo(&self, pr: &Pr) -> Result<Atualizacao, ErroGit> {
        GitLocal::atualizar_ramo(self, pr)
    }
    fn reverter(&self, sha: &str, numero: u64) -> Result<String, ErroGit> {
        GitLocal::reverter(self, sha, numero)
    }
    fn trechos_conflito(&self, pr: &Pr) -> Result<String, ErroGit> {
        GitLocal::trechos_conflito(self, pr)
    }
}

/// Para onde vão os avisos (Telegram, cockpit). Padrão: só o relatório.
#[async_trait]
pub trait Avisos: Send + Sync {
    async fn avisar(&self, aviso: &Aviso);
}

/// Não avisa ninguém (os avisos ficam no relatório).
pub struct SemAvisos;

#[async_trait]
impl Avisos for SemAvisos {
    async fn avisar(&self, _aviso: &Aviso) {}
}

/// Investigador de CI vermelho (34.5). Devolve o texto para o PR e quanto custou em dólares.
#[async_trait]
pub trait Investigador: Send + Sync {
    /// Estimativa do custo de uma investigação, para respeitar o teto do dia.
    fn custo_estimado(&self) -> f64 {
        0.0
    }
    async fn investigar(
        &self,
        pr: &Pr,
        check: &str,
        motivo: &str,
        log: Option<&str>,
    ) -> (String, f64);
}

/// Investigador básico, sem modelo: explica a classificação e o fim do log.
pub struct InvestigadorBasico;

#[async_trait]
impl Investigador for InvestigadorBasico {
    async fn investigar(
        &self,
        _pr: &Pr,
        check: &str,
        motivo: &str,
        log: Option<&str>,
    ) -> (String, f64) {
        let trecho = log
            .map(|l| {
                format!(
                    "\n\n```\n{}\n```",
                    crate::seguranca::cortar_fim(l.trim(), 1200)
                )
            })
            .unwrap_or_default();
        (
            format!("O check **{check}** falhou de verdade ({motivo}). Precisa de correção no PR.{trecho}"),
            0.0,
        )
    }
}

/// Configuração da fila (arquivo `prs.toml`/JSON na pasta de dados).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Ramo principal.
    #[serde(default = "padrao_principal")]
    pub principal: String,
    /// Login com que o zylos abre PRs.
    pub login_zylos: String,
    /// Logins do Victor.
    pub logins_victor: Vec<String>,
    /// Regras de merge automático que o Victor aprovou.
    #[serde(default)]
    pub regras: Vec<RegraAutoMerge>,
    #[serde(default = "padrao_lote")]
    pub tamanho_lote: usize,
    #[serde(default = "padrao_testes")]
    pub max_testes: u32,
    /// No máximo N PRs abertos por autor do zylos (trilha D: 3).
    #[serde(default = "padrao_por_autor")]
    pub max_prs_por_autor: usize,
    /// Teto de gasto com modelos por dia (trilha D: US$ 2).
    #[serde(default = "padrao_teto")]
    pub teto_dia_usd: f64,
    /// Só olha e conta o que faria: não faz merge, push, comentário nem rerun.
    #[serde(default)]
    pub simular: bool,
    /// Revisor de conflito de lógica (só explica; sem ele, o comentário sai sem explicação).
    #[serde(default)]
    pub revisor: Option<crate::revisor::ConfigRevisor>,
    /// Checks que rodam testes (o nome, em minúsculas, contém um destes). Verde com zero
    /// testes rodados nesses checks é falha ZERO-RUN (54.13).
    #[serde(default = "padrao_checks_teste")]
    pub checks_de_teste: Vec<String>,
}

fn padrao_checks_teste() -> Vec<String> {
    vec!["test".into(), "teste".into()]
}
fn padrao_principal() -> String {
    "master".into()
}
fn padrao_lote() -> usize {
    5
}
fn padrao_testes() -> u32 {
    24
}
fn padrao_por_autor() -> usize {
    3
}
fn padrao_teto() -> f64 {
    2.0
}

impl Config {
    fn autores(&self) -> Vec<String> {
        let mut v = self.logins_victor.clone();
        v.push(self.login_zylos.clone());
        v
    }

    /// De onde veio o PR, pelo autor e pelo nome do ramo.
    pub fn origem(&self, pr: &Pr) -> Origem {
        if self
            .logins_victor
            .iter()
            .any(|l| l.eq_ignore_ascii_case(&pr.autor))
        {
            return Origem::Victor;
        }
        if pr.autor.eq_ignore_ascii_case(&self.login_zylos) {
            if pr.ramo.starts_with("zylos/trilha-d/") {
                return Origem::TrilhaD;
            }
            let bot = pr
                .ramo
                .strip_prefix("zylos/")
                .and_then(|r| r.split('/').next())
                .unwrap_or("zylos");
            return Origem::Bot(bot.to_string());
        }
        Origem::Outro(pr.autor.clone())
    }
}

/// O zylos pode abrir mais um PR com este login? (limite por autor)
pub fn pode_abrir(abertos: &[Pr], autor: &str, max: usize) -> bool {
    abertos
        .iter()
        .filter(|p| p.autor.eq_ignore_ascii_case(autor))
        .count()
        < max
}

/// O que aconteceu na rodada, em português simples.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Relatorio {
    pub mesclados: Vec<u64>,
    pub bloqueados_na_revisao: Vec<u64>,
    pub revisoes_puladas: Vec<u64>,
    pub esperando_ci: Vec<u64>,
    pub esperando_sim: Vec<(u64, Vec<String>)>,
    pub rodados_de_novo: Vec<(u64, String)>,
    pub ci_vermelho: Vec<(u64, String)>,
    pub culpados: Vec<(u64, String)>,
    pub conflitos: Vec<(u64, Vec<String>)>,
    pub atualizados: Vec<u64>,
    pub marcados_prontos: Vec<u64>,
    pub fora_da_fila: Vec<(u64, String)>,
    pub adiados: Vec<u64>,
    pub reversoes: Vec<(u64, u64)>,
    pub testes: u32,
    pub erros: Vec<String>,
    pub avisos: Vec<String>,
    /// Falhas da máquina do CI (não do código), com o check e o motivo.
    #[serde(default)]
    pub ambiente: Vec<(u64, String)>,
}

impl Relatorio {
    /// Resumo curto para o Telegram e o cockpit.
    pub fn texto(&self) -> String {
        let n = |v: &[u64]| {
            v.iter()
                .map(|x| format!("#{x}"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut l = vec![];
        if !self.mesclados.is_empty() {
            l.push(format!("Entraram no master: {}.", n(&self.mesclados)));
        }
        for (pr, m) in &self.esperando_sim {
            l.push(format!("#{pr} espera o seu sim: {}.", m.join("; ")));
        }
        for (pr, m) in &self.culpados {
            l.push(format!(
                "#{pr} quebra os testes junto com o master e voltou para o autor: {}",
                primeira_linha(m)
            ));
        }
        for (pr, a) in &self.conflitos {
            l.push(format!(
                "#{pr} tem conflito de lógica em {} e precisa de revisão.",
                a.join(", ")
            ));
        }
        for (pr, m) in &self.ci_vermelho {
            l.push(format!("#{pr} está com o CI vermelho: {m}."));
        }
        for (pr, m) in &self.ambiente {
            l.push(format!(
                "#{pr}: falha do ambiente de CI, não do código ({m})."
            ));
        }
        for (pr, m) in &self.rodados_de_novo {
            l.push(format!("#{pr}: rodei de novo o CI ({m})."));
        }
        for (orig, rev) in &self.reversoes {
            l.push(format!(
                "O master ficou vermelho depois do #{orig}; abri a reversão #{rev}."
            ));
        }
        if !self.esperando_ci.is_empty() {
            l.push(format!("Esperando o CI: {}.", n(&self.esperando_ci)));
        }
        if !self.adiados.is_empty() {
            l.push(format!(
                "Ficaram para a próxima rodada: {}.",
                n(&self.adiados)
            ));
        }
        for e in &self.erros {
            l.push(format!("Erro: {e}"));
        }
        if l.is_empty() {
            "Nada a fazer na fila agora.".into()
        } else {
            l.join("\n")
        }
    }
}

fn primeira_linha(t: &str) -> String {
    t.lines().next().unwrap_or("").chars().take(200).collect()
}

/// Pede ao revisor a explicação de um conflito de lógica, dentro do teto de gasto do dia.
///
/// Devolve o texto a anexar ao comentário: a explicação (o custo entra no gasto do dia) ou,
/// sem orçamento, uma frase dizendo que o teto acabou. Sem trechos, sem revisor ou com erro
/// devolve `None` (o erro vai para o relatório, sem segredos). Só explica: nada é resolvido.
async fn explicar_conflito(
    repo: &dyn Repositorio,
    revisor: &dyn RevisorConflito,
    estado: &mut Estado,
    cfg: &Config,
    pr: &Pr,
    hoje: &str,
    r: &mut Relatorio,
) -> Option<String> {
    if estado.gasto_do_dia(hoje) + revisor.custo_estimado() > cfg.teto_dia_usd {
        return Some("\n\n(Sem explicação do revisor hoje: o teto de gasto do dia acabou.)".into());
    }
    let trechos = match repo.trechos_conflito(pr) {
        Ok(t) if !t.trim().is_empty() => t,
        Ok(_) => return None,
        Err(e) => {
            r.erros.push(crate::seguranca::mascarar(
                &format!("#{}: não li os trechos do conflito: {e}", pr.numero),
                &[],
            ));
            return None;
        }
    };
    match revisor.revisar(pr, &trechos).await {
        Ok((texto, custo)) => {
            estado.gastar(hoje, custo);
            Some(format!(
                "\n\n**Explicação do revisor ({}) — sugestão, nada foi aplicado; a decisão é sua:**\n\n{texto}",
                revisor.nome()
            ))
        }
        Err(e) if e == SEM_REVISOR => None,
        Err(e) => {
            r.erros.push(crate::seguranca::mascarar(
                &format!("#{}: o revisor de conflito falhou: {e}", pr.numero),
                &[],
            ));
            None
        }
    }
}

/// Ferramentas que a rodada usa.
pub struct Ambiente<'a> {
    pub forja: &'a dyn Forja,
    pub repo: &'a mut dyn Repositorio,
    pub avisos: &'a dyn Avisos,
    pub investigador: &'a dyn Investigador,
    /// Explica conflitos de lógica nos comentários. Nunca resolve nem envia nada.
    pub revisor: &'a dyn RevisorConflito,
    /// Revisão de código antes do lote (F39.9/39.10); sem revisor, nada muda.
    pub revisao: Option<&'a dyn crate::revisao::Revisor>,
}

fn dia(agora: &str) -> String {
    agora.get(..10).unwrap_or(agora).to_string()
}

/// Uma rodada completa. `agora` em ISO 8601 (UTC).
///
/// Em `simular` nada sai daqui: o estado recebido não muda (a rodada trabalha numa cópia) e
/// ninguém é avisado; só o relatório diz o que seria feito.
pub async fn rodar(amb: Ambiente<'_>, estado: &mut Estado, cfg: &Config, agora: &str) -> Relatorio {
    if cfg.simular {
        let mut copia = estado.clone();
        let amb = Ambiente {
            avisos: &SemAvisos,
            revisor: &SemRevisor,
            ..amb
        };
        return rodar_dentro(amb, &mut copia, cfg, agora).await;
    }
    rodar_dentro(amb, estado, cfg, agora).await
}

async fn rodar_dentro(
    amb: Ambiente<'_>,
    estado: &mut Estado,
    cfg: &Config,
    agora: &str,
) -> Relatorio {
    let mut r = Relatorio::default();
    let Ambiente {
        forja,
        repo,
        avisos,
        investigador,
        revisor,
        revisao: revisor_codigo,
    } = amb;

    conferir_master(forja, &mut *repo, estado, cfg, &mut r).await;

    let mut prs = match forja.prs_abertos().await {
        Ok(p) => p,
        Err(e) => {
            r.erros.push(format!("não consegui listar os PRs: {e}"));
            return r;
        }
    };
    prs.sort_by(|a, b| a.criado_em.cmp(&b.criado_em).then(a.numero.cmp(&b.numero)));

    let autores = cfg.autores();
    let mut candidatos: Vec<Pr> = vec![];
    // PRs que pediram sim nesta rodada: os outros saem de `estado.pedidos`.
    let mut pedindo: BTreeSet<u64> = BTreeSet::new();
    // PRs pulados por um erro passageiro (GitHub fora do ar): o pedido continua de pé se o
    // commit for o mesmo, para o cockpit não piscar.
    let mut com_erro: BTreeMap<u64, String> = BTreeMap::new();
    for pr in &prs {
        let commits = match forja.autores_commits(pr.numero).await {
            Ok(c) => c,
            Err(e) => {
                r.erros
                    .push(format!("#{}: não li os commits: {e}", pr.numero));
                com_erro.insert(pr.numero, pr.sha.clone());
                continue;
            }
        };
        if let Err(recusa) = crate::seguranca::conferir(pr, &cfg.principal, &autores, &commits) {
            r.fora_da_fila.push((pr.numero, recusa.to_string()));
            continue;
        }
        let checks = match forja.checks(&pr.sha).await {
            Ok(c) => c,
            Err(e) => {
                r.erros.push(format!("#{}: não li o CI: {e}", pr.numero));
                com_erro.insert(pr.numero, pr.sha.clone());
                continue;
            }
        };
        match situacao(&checks) {
            SituacaoCi::SemChecks | SituacaoCi::Rodando => {
                r.esperando_ci.push(pr.numero);
                continue;
            }
            SituacaoCi::Vermelho => {
                let vermelhos = checks.iter().filter(|c| {
                    matches!(
                        c.estado,
                        EstadoCheck::Vermelho | EstadoCheck::Cancelado | EstadoCheck::TempoEsgotado
                    )
                });
                for c in vermelhos {
                    let log = forja.log_check(c).await.ok().flatten();
                    let falha = ci::classificar(c, log.as_deref());
                    let chave = ci::chave_rerun(&pr.sha, c);
                    match ci::acao(c, &falha, estado.reruns.contains(&chave)) {
                        Acao::RodarDeNovo { execucao, motivo } => {
                            if !cfg.simular {
                                if let Err(e) = forja.rodar_de_novo(execucao).await {
                                    r.erros
                                        .push(format!("#{}: não rodei de novo: {e}", pr.numero));
                                    continue;
                                }
                            }
                            estado.reruns.insert(chave);
                            r.rodados_de_novo.push((pr.numero, motivo));
                        }
                        Acao::Ambiente { motivo } => {
                            let texto = format!(
                                "O check {} do #{} falhou por causa da máquina do CI ({motivo}), não do código do PR.",
                                c.nome, pr.numero
                            );
                            r.ambiente
                                .push((pr.numero, format!("{}: {motivo}", c.nome)));
                            if estado.avisar_uma_vez(format!(
                                "{}:{}:ambiente:{}",
                                pr.numero, pr.sha, c.nome
                            )) && !cfg.simular
                            {
                                avisos.avisar(&Aviso::texto(texto)).await;
                            }
                        }
                        Acao::Investigar { motivo } => {
                            r.ci_vermelho
                                .push((pr.numero, format!("{}: {motivo}", c.nome)));
                            let aviso = format!("{}:{}:ci:{}", pr.numero, pr.sha, c.nome);
                            let hoje = dia(agora);
                            let cabe = estado.gasto_do_dia(&hoje) + investigador.custo_estimado()
                                <= cfg.teto_dia_usd;
                            let ja = estado.avisados.contains(&aviso)
                                || (!cabe
                                    && estado.avisados.contains(&format!("{aviso}:teto:{hoje}")));
                            if !ja {
                                let texto = if cabe {
                                    let (t, custo) = investigador
                                        .investigar(pr, &c.nome, &motivo, log.as_deref())
                                        .await;
                                    estado.gastar(&hoje, custo);
                                    t
                                } else {
                                    format!(
                                        "O check **{}** falhou ({motivo}). O teto de gasto do dia (US$ {:.2}) acabou; a investigação fica para amanhã.",
                                        c.nome, cfg.teto_dia_usd
                                    )
                                };
                                // Sem orçamento, o aviso vale só para hoje: amanhã investiga.
                                let marca = if cabe {
                                    aviso
                                } else {
                                    format!("{aviso}:teto:{hoje}")
                                };
                                if !estado.avisados.contains(&marca)
                                    && (cfg.simular
                                        || forja.comentar(pr.numero, &texto).await.is_ok())
                                {
                                    estado.avisados.insert(marca);
                                }
                            }
                        }
                    }
                }
                continue;
            }
            SituacaoCi::Verde => {
                if let Some(nome) = zero_run(forja, estado, cfg, pr, &checks).await {
                    r.ci_vermelho.push((
                        pr.numero,
                        format!("{nome}: ZERO-RUN (o job passou sem rodar nenhum teste)"),
                    ));
                    if estado.avisar_uma_vez(format!("{}:{}:zero:{nome}", pr.numero, pr.sha))
                        && !cfg.simular
                    {
                        let _ = forja
                            .comentar(
                                pr.numero,
                                &format!("O check **{nome}** ficou verde sem rodar nenhum teste (ZERO-RUN). Verde sem teste não vale: o PR fica fora da fila até o job rodar os testes de verdade."),
                            )
                            .await;
                    }
                    continue;
                }
            }
        }
        // CI verde.
        if pr.rascunho {
            // Só tira do rascunho os PRs do próprio zylos; os do Victor são decisão dele.
            if !pr.autor.eq_ignore_ascii_case(&cfg.login_zylos) {
                continue;
            }
            if !cfg.simular {
                if let Err(e) = forja.marcar_pronto(pr.numero).await {
                    r.erros
                        .push(format!("#{}: não marquei como pronto: {e}", pr.numero));
                    continue;
                }
            }
            r.marcados_prontos.push(pr.numero);
        }
        // Já quebrou os testes ou teve conflito de lógica neste mesmo commit: espera correção.
        if ["culpado", "conflito"].iter().any(|t| {
            estado
                .avisados
                .contains(&format!("{}:{}:{t}", pr.numero, pr.sha))
        }) {
            r.fora_da_fila.push((
                pr.numero,
                "quebrou os testes ou teve conflito neste commit; espera um commit novo".into(),
            ));
            continue;
        }
        // Pode entrar sem perguntar?
        if estado.tem_sim(pr.numero, &pr.sha) {
            candidatos.push(pr.clone());
            continue;
        }
        let arquivos = match forja.arquivos(pr.numero).await {
            Ok(a) => a,
            Err(e) => {
                r.esperando_sim
                    .push((pr.numero, vec![format!("não consegui ler o diff ({e})")]));
                com_erro.insert(pr.numero, pr.sha.clone());
                continue;
            }
        };
        // 42.17: lições da fila manual (registro compartilhado editado direto, por exemplo).
        for txt in crate::licoes::conferir(pr.numero, &arquivos) {
            if estado.avisar_uma_vez(format!("{}:{}:licao:{txt}", pr.numero, pr.sha)) {
                avisos.avisar(&Aviso::texto(txt.clone())).await;
                r.avisos.push(txt);
            }
        }
        match regras::avaliar(&cfg.origem(pr), &arquivos, &cfg.regras) {
            Decisao::PorRegra { .. } => {
                if let Some(rev) = revisor_codigo {
                    let pedido = PedidoRevisao {
                        numero: pr.numero,
                        titulo: pr.titulo.clone(),
                        sha: pr.sha.clone(),
                        arquivos: arquivos.clone(),
                    };
                    let hoje = dia(agora);
                    let (decisao, reg) = revisao::revisar(
                        Some(rev),
                        &pedido,
                        estado,
                        cfg.teto_dia_usd,
                        &hoje,
                        agora,
                    )
                    .await;
                    if let Some(txt) = revisao::aviso_pulo(&reg, cfg.teto_dia_usd) {
                        let chave_pulo = format!("{}:{}:pulo", pr.numero, pr.sha);
                        if estado.avisar_uma_vez(chave_pulo) {
                            avisos.avisar(&Aviso::texto(txt.clone())).await;
                            r.avisos.push(txt);
                            r.revisoes_puladas.push(pr.numero);
                        }
                    }
                    match decisao {
                        revisao::DecisaoRevisao::Liberado => {
                            candidatos.push(pr.clone());
                        }
                        revisao::DecisaoRevisao::Bloqueado { motivos } => {
                            let chave_bloq = format!("{}:{}:bloqueado", pr.numero, pr.sha);
                            if estado.avisar_uma_vez(chave_bloq) {
                                let texto = format!(
                                    "O PR #{} \"{}\" foi bloqueado na revisão dupla: {}.",
                                    pr.numero,
                                    pr.titulo,
                                    motivos.join("; ")
                                );
                                avisos
                                    .avisar(&Aviso::sim(texto.clone(), pr.numero, pr.sha.clone()))
                                    .await;
                                r.avisos.push(texto);
                            }
                            r.bloqueados_na_revisao.push(pr.numero);
                        }
                    }
                } else {
                    candidatos.push(pr.clone());
                }
            }
            Decisao::PedirSim { motivos } => {
                estado.pedidos.insert(
                    pr.numero,
                    Pedido {
                        numero: pr.numero,
                        sha: pr.sha.clone(),
                        titulo: pr.titulo.clone(),
                        motivos: motivos.clone(),
                        quando: agora.to_string(),
                    },
                );
                pedindo.insert(pr.numero);
                let chave = format!("{}:{}:sim", pr.numero, pr.sha);
                if estado.avisar_uma_vez(chave) {
                    let linhas: u32 = arquivos.iter().map(|a| a.adicionadas + a.removidas).sum();
                    let texto = format!(
                        "O PR #{} \"{}\" está verde e pronto para entrar no master. Muda {} arquivo(s), {} linha(s). Precisa do seu sim porque: {}. Para aprovar: `zylos prs sim {}` ou o botão no cockpit.",
                        pr.numero,
                        pr.titulo,
                        arquivos.len(),
                        linhas,
                        motivos.join("; "),
                        pr.numero
                    );
                    avisos
                        .avisar(&Aviso::sim(texto.clone(), pr.numero, pr.sha.clone()))
                        .await;
                    r.avisos.push(texto);
                }
                r.esperando_sim.push((pr.numero, motivos));
            }
        }
    }

    estado
        .pedidos
        .retain(|n, p| pedindo.contains(n) || com_erro.get(n).is_some_and(|sha| *sha == p.sha));

    if candidatos.is_empty() {
        return r;
    }

    let antes = match forja.sha_principal().await {
        Ok(s) => s,
        Err(e) => {
            r.adiados.extend(candidatos.iter().map(|p| p.numero));
            r.erros.push(format!(
                "não li o master ({e}); o lote fica para a próxima rodada"
            ));
            return r;
        }
    };
    let saida = fila::processar(
        &candidatos,
        fila::Opcoes {
            tamanho_lote: cfg.tamanho_lote,
            max_testes: cfg.max_testes,
        },
        &mut *repo,
    );
    r.testes = saida.testes;
    r.adiados = saida.adiados.iter().map(|p| p.numero).collect();

    for (pr, motivo) in &saida.culpados {
        r.culpados.push((pr.numero, motivo.clone()));
        if estado.avisar_uma_vez(format!("{}:{}:culpado", pr.numero, pr.sha)) && !cfg.simular {
            let _ = forja
                .comentar(
                    pr.numero,
                    &format!(
                        "A fila testou este PR junto com o master e os outros do lote, e ele quebra os testes. Ficou fora do lote; os outros seguiram.\n\n```\n{motivo}\n```"
                    ),
                )
                .await;
        }
    }
    for (pr, arquivos) in &saida.conflitos {
        r.conflitos.push((pr.numero, arquivos.clone()));
        if estado.avisar_uma_vez(format!("{}:{}:conflito", pr.numero, pr.sha)) && !cfg.simular {
            let mut texto = format!(
                "Conflito de lógica com o master ou com PRs do mesmo lote em: {}. O zylos só resolve sozinho conflitos de lista (CHANGELOG, trackrecord); este precisa de revisão.",
                arquivos.join(", ")
            );
            let hoje = dia(agora);
            if let Some(extra) =
                explicar_conflito(&*repo, revisor, estado, cfg, pr, &hoje, &mut r).await
            {
                texto.push_str(&extra);
            }
            let _ = forja.comentar(pr.numero, &texto).await;
        }
    }

    if saida.aprovados.is_empty() {
        return r;
    }
    if cfg.simular {
        r.mesclados = saida.aprovados.iter().map(|p| p.numero).collect();
        return r;
    }
    // O master mudou enquanto o lote era testado: o teste não vale mais.
    if forja.sha_principal().await.ok().as_deref() != Some(antes.as_str()) {
        r.adiados.extend(saida.aprovados.iter().map(|p| p.numero));
        r.erros
            .push("o master mudou durante o teste do lote; tento de novo na próxima rodada".into());
        return r;
    }

    for pr in &saida.aprovados {
        let titulo = pr.titulo.clone();
        let mut sha = pr.sha.clone();
        let mut resultado = forja.merge(pr.numero, &sha, &titulo).await;
        if matches!(
            resultado,
            Err(ErroForja::Recusou {
                status: 405 | 409,
                ..
            })
        ) {
            // Não junta direto (outro PR do lote mexeu no mesmo lugar): atualiza o ramo com o
            // master, resolvendo só conflito de lista, e tenta de novo.
            match repo.atualizar_ramo(pr) {
                Ok(Atualizacao::Atualizado { sha: novo, .. }) => {
                    estado.transferir_sim(pr.numero, &sha, &novo);
                    r.atualizados.push(pr.numero);
                    sha = novo;
                    resultado = forja.merge(pr.numero, &sha, &titulo).await;
                }
                Ok(Atualizacao::JaEstava) => {}
                Ok(Atualizacao::Conflito { arquivos }) => {
                    if estado.avisar_uma_vez(format!("{}:{}:conflito", pr.numero, pr.sha)) {
                        let mut texto = format!(
                            "Este PR passou no teste do lote, mas na hora do merge conflita com o master em: {}. Não é um conflito de lista que eu resolva sozinho; precisa de revisão.",
                            arquivos.join(", ")
                        );
                        let hoje = dia(agora);
                        if let Some(extra) =
                            explicar_conflito(&*repo, revisor, estado, cfg, pr, &hoje, &mut r).await
                        {
                            texto.push_str(&extra);
                        }
                        if let Err(e) = forja.comentar(pr.numero, &texto).await {
                            r.erros
                                .push(format!("#{}: não comentei o conflito: {e}", pr.numero));
                        }
                    }
                    r.conflitos.push((pr.numero, arquivos));
                    continue;
                }
                Err(e) => {
                    r.erros
                        .push(format!("#{}: não atualizei o ramo: {e}", pr.numero));
                    continue;
                }
            }
        }
        match resultado {
            Ok(sha_merge) => {
                r.mesclados.push(pr.numero);
                estado.sims.remove(&pr.numero);
                estado.pedidos.remove(&pr.numero);
                estado.merges.push(MergeFeito {
                    numero: pr.numero,
                    sha: sha_merge,
                    quando: agora.to_string(),
                    conferido: false,
                });
                if let Err(e) = forja.apagar_ramo(&pr.ramo).await {
                    r.erros
                        .push(format!("#{}: não apaguei o ramo: {e}", pr.numero));
                }
            }
            Err(e) => {
                r.erros.push(format!("#{}: merge recusado: {e}", pr.numero));
                // Os seguintes dependem deste na ordem testada: param aqui.
                let resto = saida
                    .aprovados
                    .iter()
                    .skip_while(|p| p.numero != pr.numero)
                    .skip(1)
                    .map(|p| p.numero);
                r.adiados.extend(resto);
                break;
            }
        }
    }

    if !r.mesclados.is_empty() {
        let texto = r.texto();
        avisos.avisar(&Aviso::texto(texto)).await;
    }
    r
}

/// Primeiro check de teste verde deste commit cujo log diz que nenhum teste rodou (54.13).
/// Cada check é lido uma vez por commit: o resultado fica em `estado.avisados`.
async fn zero_run(
    forja: &dyn Forja,
    estado: &mut Estado,
    cfg: &Config,
    pr: &Pr,
    checks: &[crate::modelo::Check],
) -> Option<String> {
    for c in checks.iter().filter(|c| {
        let nome = c.nome.to_lowercase();
        c.estado == EstadoCheck::Verde
            && c.execucao.is_some()
            && cfg
                .checks_de_teste
                .iter()
                .any(|p| nome.contains(p.as_str()))
    }) {
        let base = format!("{}:{}", pr.numero, pr.sha);
        if estado.avisados.contains(&format!("{base}:zero:{}", c.nome)) {
            return Some(c.nome.clone());
        }
        if estado
            .avisados
            .contains(&format!("{base}:contou:{}", c.nome))
        {
            continue;
        }
        match forja.log_check(c).await {
            Ok(Some(log)) if ci::zero_run(&log) => return Some(c.nome.clone()),
            Ok(_) => {
                estado.avisados.insert(format!("{base}:contou:{}", c.nome));
            }
            // Sem log agora: tenta de novo na próxima rodada, sem barrar.
            Err(_) => {}
        }
    }
    None
}

/// Confere se o master continuou verde depois dos merges da fila; se ficou vermelho de
/// verdade, abre a reversão (o merge da reversão também precisa do sim).
async fn conferir_master(
    forja: &dyn Forja,
    repo: &mut dyn Repositorio,
    estado: &mut Estado,
    cfg: &Config,
    r: &mut Relatorio,
) {
    let pendentes: Vec<usize> = (0..estado.merges.len())
        .filter(|&i| !estado.merges[i].conferido)
        .collect();
    for i in pendentes {
        let m = estado.merges[i].clone();
        let checks = match forja.checks(&m.sha).await {
            Ok(c) => c,
            Err(e) => {
                r.erros.push(format!(
                    "não li o CI do master depois do #{}: {e}",
                    m.numero
                ));
                continue;
            }
        };
        match situacao(&checks) {
            SituacaoCi::Verde => estado.merges[i].conferido = true,
            SituacaoCi::Rodando | SituacaoCi::SemChecks => {}
            SituacaoCi::Vermelho => {
                // Falha passageira no master: roda de novo uma vez antes de reverter.
                let mut real = false;
                for c in checks.iter().filter(|c| {
                    matches!(
                        c.estado,
                        EstadoCheck::Vermelho | EstadoCheck::Cancelado | EstadoCheck::TempoEsgotado
                    )
                }) {
                    let log = forja.log_check(c).await.ok().flatten();
                    let chave = ci::chave_rerun(&m.sha, c);
                    match ci::acao(
                        c,
                        &ci::classificar(c, log.as_deref()),
                        estado.reruns.contains(&chave),
                    ) {
                        Acao::RodarDeNovo { execucao, motivo } => {
                            if !cfg.simular && forja.rodar_de_novo(execucao).await.is_ok() {
                                estado.reruns.insert(chave);
                                r.rodados_de_novo
                                    .push((m.numero, format!("master: {motivo}")));
                            }
                        }
                        Acao::Ambiente { motivo } => r
                            .ambiente
                            .push((m.numero, format!("master, {}: {motivo}", c.nome))),
                        Acao::Investigar { .. } => real = true,
                    }
                }
                if !real || cfg.simular {
                    continue;
                }
                match repo.reverter(&m.sha, m.numero) {
                    Ok(ramo) => {
                        let corpo = format!(
                            "O master ficou vermelho depois do merge do #{} ({}). Esta reversão desfaz aquele merge. Ela também só entra com o seu sim.",
                            m.numero, m.sha
                        );
                        match forja
                            .abrir_pr(
                                &ramo,
                                &format!("Reverte #{}: o master ficou vermelho", m.numero),
                                &corpo,
                                false,
                            )
                            .await
                        {
                            Ok(n) => {
                                r.reversoes.push((m.numero, n));
                                estado.merges[i].conferido = true;
                            }
                            Err(e) => r
                                .erros
                                .push(format!("não abri a reversão do #{}: {e}", m.numero)),
                        }
                    }
                    Err(e) => r
                        .erros
                        .push(format!("não preparei a reversão do #{}: {e}", m.numero)),
                }
            }
        }
    }
    // Guarda só os 50 merges mais recentes, mas nunca esquece um que ainda não foi conferido.
    let mut excesso = estado.merges.len().saturating_sub(50);
    estado.merges.retain(|m| {
        if excesso > 0 && m.conferido {
            excesso -= 1;
            false
        } else {
            true
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pr(autor: &str, ramo: &str) -> Pr {
        Pr {
            numero: 1,
            titulo: String::new(),
            ramo: ramo.into(),
            base: "master".into(),
            sha: "s".into(),
            autor: autor.into(),
            rascunho: false,
            de_fork: false,
            criado_em: String::new(),
        }
    }

    fn cfg() -> Config {
        Config {
            principal: "master".into(),
            login_zylos: "zylos-bot".into(),
            logins_victor: vec!["dono".into()],
            regras: vec![],
            tamanho_lote: 5,
            max_testes: 24,
            max_prs_por_autor: 3,
            teto_dia_usd: 2.0,
            simular: false,
            revisor: None,
            checks_de_teste: padrao_checks_teste(),
        }
    }

    #[test]
    fn origem_pelo_autor_e_ramo() {
        let c = cfg();
        assert_eq!(c.origem(&pr("Dono", "x")), Origem::Victor);
        assert_eq!(
            c.origem(&pr("zylos-bot", "zylos/trilha-d/conserta")),
            Origem::TrilhaD
        );
        assert_eq!(
            c.origem(&pr("zylos-bot", "zylos/docs/x")),
            Origem::Bot("docs".into())
        );
        assert_eq!(c.origem(&pr("outra", "x")), Origem::Outro("outra".into()));
    }

    #[test]
    fn limite_de_prs_por_autor() {
        let abertos = vec![pr("zylos-bot", "a"), pr("zylos-bot", "b"), pr("dono", "c")];
        assert!(pode_abrir(&abertos, "zylos-bot", 3));
        assert!(!pode_abrir(&abertos, "zylos-bot", 2));
    }

    #[test]
    fn relatorio_em_portugues() {
        let r = Relatorio {
            mesclados: vec![3, 4],
            esperando_sim: vec![(5, vec!["arquivo fora de docs/: src/a.rs".into()])],
            ..Default::default()
        };
        let t = r.texto();
        assert!(t.contains("Entraram no master: #3, #4."));
        assert!(t.contains("#5 espera o seu sim"));
        assert_eq!(Relatorio::default().texto(), "Nada a fazer na fila agora.");
    }

    // --- Revisor de conflito na rodada (tarefa 4) ---

    use std::sync::atomic::{AtomicUsize, Ordering};

    struct RepoFalso {
        trechos: String,
    }

    impl Bancada for RepoFalso {
        fn testar(&mut self, _prefixo: &[Pr], _lote: &[Pr]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }

    impl Repositorio for RepoFalso {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _sha: &str, _numero: u64) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(self.trechos.clone())
        }
    }

    struct RevisorFalso {
        chamadas: AtomicUsize,
    }

    #[async_trait]
    impl RevisorConflito for RevisorFalso {
        fn custo_estimado(&self) -> f64 {
            0.05
        }
        fn nome(&self) -> String {
            "falso".into()
        }
        async fn revisar(&self, _pr: &Pr, _trechos: &str) -> Result<(String, f64), String> {
            self.chamadas.fetch_add(1, Ordering::SeqCst);
            Ok(("EXPLICAÇÃO".into(), 0.05))
        }
    }

    fn revisor_falso() -> RevisorFalso {
        RevisorFalso {
            chamadas: AtomicUsize::new(0),
        }
    }

    #[tokio::test]
    async fn conflito_ganha_explicacao_e_soma_o_gasto() {
        let repo = RepoFalso {
            trechos: "### a.rs\n<<<<<<< x\n>>>>>>> y".into(),
        };
        let rev = revisor_falso();
        let mut estado = Estado::default();
        let mut r = Relatorio::default();
        let extra = explicar_conflito(
            &repo,
            &rev,
            &mut estado,
            &cfg(),
            &pr("dono", "x"),
            "2026-12-05",
            &mut r,
        )
        .await
        .expect("explicação");
        assert!(extra.contains("EXPLICAÇÃO"));
        assert!(extra.contains("nada foi aplicado"));
        assert!((estado.gasto_do_dia("2026-12-05") - 0.05).abs() < 1e-9);
        assert_eq!(rev.chamadas.load(Ordering::SeqCst), 1);
        assert!(r.erros.is_empty());
    }

    #[tokio::test]
    async fn teto_gasto_nao_chama_o_revisor() {
        let repo = RepoFalso {
            trechos: "### a.rs\n<<<<<<< x".into(),
        };
        let rev = revisor_falso();
        let mut estado = Estado::default();
        estado.gastar("2026-12-05", 1.99);
        let mut r = Relatorio::default();
        let extra = explicar_conflito(
            &repo,
            &rev,
            &mut estado,
            &cfg(),
            &pr("dono", "x"),
            "2026-12-05",
            &mut r,
        )
        .await
        .expect("frase do teto");
        assert!(extra.contains("teto de gasto do dia acabou"));
        assert_eq!(rev.chamadas.load(Ordering::SeqCst), 0);
    }

    #[tokio::test]
    async fn sem_trechos_ou_sem_revisor_nao_anexa_nada() {
        let vazio = RepoFalso {
            trechos: "  ".into(),
        };
        let rev = revisor_falso();
        let mut estado = Estado::default();
        let mut r = Relatorio::default();
        let p = pr("dono", "x");
        assert!(
            explicar_conflito(&vazio, &rev, &mut estado, &cfg(), &p, "d", &mut r)
                .await
                .is_none()
        );
        assert_eq!(rev.chamadas.load(Ordering::SeqCst), 0);
        let cheio = RepoFalso {
            trechos: "<<<<<<<".into(),
        };
        assert!(
            explicar_conflito(&cheio, &SemRevisor, &mut estado, &cfg(), &p, "d", &mut r)
                .await
                .is_none()
        );
        assert!(r.erros.is_empty(), "SemRevisor não é erro");
    }
}
