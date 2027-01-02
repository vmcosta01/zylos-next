//! Uma rodada da fila: confere o master depois dos merges anteriores, vigia o CI dos PRs,
//! separa quem pode entrar (sim do Victor ou regra aprovada), testa em lotes, faz o merge na
//! ordem e avisa o que ficou para trás. O daemon chama [`rodar`] de tempos em tempos.

pub use crate::aviso::Aviso;
use crate::ci::{self, Acao};
use crate::conformidade;
use crate::estado::{Estado, MergeFeito, Pedido};
use crate::fila::{self, Bancada};
use crate::forja::{ErroForja, Forja};
use crate::git::{Atualizacao, ErroGit, GitLocal};
use crate::modelo::{situacao, EstadoCheck, Origem, Pr, SituacaoCi};
use crate::prova_do_teste::Prova;
use crate::regras::{self, Decisao, RegraAutoMerge};
use crate::revisao::{self, PedidoRevisao};
use crate::revisao_lote::{self, PrDoLote, ResultadoLote};
use crate::revisor::{RevisorConflito, SemRevisor, SEM_REVISOR};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use std::collections::{BTreeMap, BTreeSet};

/// Operações de git que o ciclo usa além do teste do lote.
pub trait Repositorio: Bancada {
    fn atualizar_ramo(&self, pr: &Pr) -> Result<Atualizacao, ErroGit>;
    /// Ramo com a reversão dos merges dados (PR e commit), do mais antigo ao mais novo.
    fn reverter(&self, merges: &[(u64, String)]) -> Result<String, ErroGit>;
    /// Trechos em conflito entre o master e o PR (vazio se não conflitam).
    fn trechos_conflito(&self, pr: &Pr) -> Result<String, ErroGit>;
    /// Defeito 111: publica os PRs aprovados num envio só e devolve o merge de cada um.
    /// `Ok(None)` = não deu; quem chama faz o merge um a um.
    fn publicar_trem(
        &self,
        _antes: &str,
        _prs: &[Pr],
    ) -> Result<Option<Vec<(u64, String)>>, ErroGit> {
        Ok(None)
    }
    /// 54.11: publica o ramo de carimbo dos PRs que entraram (número, título). `Ok(None)`
    /// quando não há nada a carimbar.
    fn carimbar(
        &self,
        prs: &[(u64, String)],
    ) -> Result<Option<crate::carimbo::RamoDeCarimbo>, ErroGit> {
        let _ = prs;
        Ok(None)
    }
    /// F58.9: (commit da base, merge-base, diff) do PR para a revisão de código. `None` quando
    /// não dá para saber: a revisão continua, presa só ao head e sem o diff (o revisor real
    /// responde que não revisou, o que nunca libera).
    fn contexto_revisao(&self, pr: &Pr) -> Option<(String, String, String)> {
        let _ = pr;
        None
    }
    /// 48.1: conteúdo de um arquivo num commit (instruções de revisão da base do PR).
    fn ler_no_commit(&self, sha: &str, caminho: &str) -> Option<String> {
        let _ = (sha, caminho);
        None
    }
    /// F58.3: arquivos que mudaram entre dois commits (caminhos com `/`). `None` quando não
    /// dá para saber.
    fn arquivos_mudados(&self, de: &str, ate: &str) -> Option<Vec<String>> {
        let _ = (de, ate);
        None
    }
    /// 54.8: hash da árvore de um commit; `None` quando não dá para saber.
    fn arvore(&self, sha: &str) -> Option<String> {
        let _ = sha;
        None
    }
    /// Os commits que esta fila fez (pelo sha anotado antes do envio).
    fn commits_feitos(&self) -> BTreeSet<String> {
        BTreeSet::new()
    }
    /// 85.7: desfaz só o conserto e confere que o teste novo falha sem ele e passa com ele.
    fn provar_teste(&self, pr: &Pr) -> Prova {
        let _ = pr;
        Prova::NaoRodou {
            motivo: "este repositório não sabe rodar a prova".into(),
        }
    }
    /// O arquivo existe no commit? Erro = não deu para olhar.
    fn existe_no_commit(&self, sha: &str, caminho: &str) -> Result<bool, ErroGit> {
        Ok(self.ler_no_commit(sha, caminho).is_some())
    }
    /// Mensagens dos commits do PR, para saber se um bot o escreveu, e com que modelo.
    fn mensagens(&self, pr: &Pr) -> Result<String, ErroGit> {
        let _ = pr;
        Ok(String::new())
    }
    /// Chaves, caminhos pessoais e afins nos commits do PR, já mascarados; vazio = limpo.
    fn vazamentos(&self, pr: &Pr) -> Result<String, ErroGit> {
        let _ = pr;
        Ok(String::new())
    }
}

impl Repositorio for GitLocal {
    fn atualizar_ramo(&self, pr: &Pr) -> Result<Atualizacao, ErroGit> {
        GitLocal::atualizar_ramo(self, pr)
    }
    fn commits_feitos(&self) -> BTreeSet<String> {
        GitLocal::commits_feitos(self)
    }
    fn reverter(&self, merges: &[(u64, String)]) -> Result<String, ErroGit> {
        GitLocal::reverter(self, merges)
    }
    fn trechos_conflito(&self, pr: &Pr) -> Result<String, ErroGit> {
        GitLocal::trechos_conflito(self, pr)
    }
    fn publicar_trem(
        &self,
        antes: &str,
        prs: &[Pr],
    ) -> Result<Option<Vec<(u64, String)>>, ErroGit> {
        GitLocal::publicar_trem(self, antes, prs)
    }
    fn carimbar(
        &self,
        prs: &[(u64, String)],
    ) -> Result<Option<crate::carimbo::RamoDeCarimbo>, ErroGit> {
        GitLocal::carimbar(self, prs)
    }
    fn contexto_revisao(&self, pr: &Pr) -> Option<(String, String, String)> {
        GitLocal::contexto_revisao(self, pr, crate::revisao::TETO_DIFF).ok()
    }
    fn ler_no_commit(&self, sha: &str, caminho: &str) -> Option<String> {
        GitLocal::ler_no_commit(self, sha, caminho)
    }
    fn arquivos_mudados(&self, de: &str, ate: &str) -> Option<Vec<String>> {
        GitLocal::arquivos_mudados(self, de, ate)
    }
    fn arvore(&self, sha: &str) -> Option<String> {
        GitLocal::arvore(self, sha)
    }
    fn provar_teste(&self, pr: &Pr) -> Prova {
        GitLocal::provar_teste(self, pr)
    }
    fn existe_no_commit(&self, sha: &str, caminho: &str) -> Result<bool, ErroGit> {
        GitLocal::existe_no_commit(self, sha, caminho)
    }
    fn mensagens(&self, pr: &Pr) -> Result<String, ErroGit> {
        GitLocal::mensagens(self, pr)
    }
    fn vazamentos(&self, pr: &Pr) -> Result<String, ErroGit> {
        GitLocal::vazamentos(self, pr)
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
    /// Revisão de código por dois modelos diferentes antes do lote (F39.9, F58.9/58.13). Sem
    /// ela, o PR aprovado por regra entra sem revisão de código, como antes.
    #[serde(default)]
    pub revisao_codigo: Option<crate::revisor_codigo::ConfigRevisaoCodigo>,
    /// Checks que rodam testes (o nome, em minúsculas, contém um destes). Verde com zero
    /// testes rodados nesses checks é falha ZERO-RUN (54.13).
    #[serde(default = "padrao_checks_teste")]
    pub checks_de_teste: Vec<String>,
    /// Regra da árvore (54.11): commit novo que só mexe nestes arquivos ("carimbo": CHANGELOG,
    /// registro de progresso) reaproveita o verde do commit anterior do PR, sem esperar CI novo.
    /// Item que termina em `/` vale para a pasta inteira.
    #[serde(default = "padrao_carimbo")]
    pub arquivos_carimbo: Vec<String>,
    /// 54.11: depois de cada lote, abrir o PR de carimbo (TRACKRECORD + CHANGELOG).
    #[serde(default = "padrao_sim")]
    pub carimbar_no_merge: bool,
    /// 48.5: uma vez por dia, manda pelos avisos a triagem dos PRs abertos.
    #[serde(default = "padrao_sim")]
    pub triagem_diaria: bool,
    /// 54.16: PR de conserto do próprio zylos precisa de `.zylos/reproducao/<ramo>.json`.
    #[serde(default = "padrao_sim")]
    pub exigir_reproducao: bool,
    /// 85.7: o teste novo de um PR de conserto do próprio zylos tem de falhar sem o conserto.
    #[serde(default = "padrao_sim")]
    pub exigir_prova_do_teste: bool,
    /// 79.2: minutos que um CI pode ficar na fila sem começar antes de ser cancelado e rodado
    /// de novo uma vez; vencendo outra vez, vira aviso. 0 desliga.
    #[serde(default = "padrao_prazo_ci_fila")]
    pub prazo_ci_fila_min: u32,
    /// F57.15: comenta nas issues repetidas ou corrigidas e fecha a corrigida quando a versão
    /// sai. Desligado por padrão, porque fala e fecha em público.
    #[serde(default)]
    pub cuidar_issues: bool,
}

fn padrao_checks_teste() -> Vec<String> {
    vec!["test".into(), "teste".into()]
}

fn padrao_sim() -> bool {
    true
}

fn padrao_carimbo() -> Vec<String> {
    vec![
        "CHANGELOG.md".into(),
        "docs/TRACKRECORD.md".into(),
        "docs/trackrecord.d/".into(),
    ]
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
fn padrao_prazo_ci_fila() -> u32 {
    120
}

impl Config {
    fn autores(&self) -> Vec<String> {
        let mut v = self.logins_victor.clone();
        v.push(self.login_zylos.clone());
        v
    }

    /// PR aberto por um bot do zylos. Quando o zylos usa o login da pessoa, valem o ramo e a
    /// marca que o programa deixa nos commits do bot.
    fn de_bot(&self, pr: &Pr, mensagens: &str) -> bool {
        let e_login = |l: &String| l.eq_ignore_ascii_case(&pr.autor);
        let pelo_login = e_login(&self.login_zylos)
            && (!self.logins_victor.iter().any(e_login) || pr.ramo.starts_with("zylos/"));
        pelo_login || conformidade::escrito_por_bot(mensagens)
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
    /// Motivo de a fila estar congelada: o master está vermelho de verdade (54.14).
    #[serde(default)]
    pub congelada: Option<String>,
    /// Falhas da máquina do CI (não do código), com o check e o motivo.
    #[serde(default)]
    pub ambiente: Vec<(u64, String)>,
    /// 79.2: CI parado na fila sem começar, com o número do PR (0 = master) e o texto.
    #[serde(default)]
    pub ci_parado: Vec<(u64, String)>,
    /// PRs cujo commit novo só mudou carimbo e herdaram o verde do anterior (54.11).
    #[serde(default)]
    pub verde_reusado: Vec<u64>,
    /// Testes que falharam e passaram na única nova tentativa desta rodada (54.12).
    #[serde(default)]
    pub instaveis: Vec<String>,
    /// Número do PR de carimbo aberto depois do lote (54.11).
    #[serde(default)]
    pub carimbo: Option<u64>,
    /// 54.12: o pior teste instável do registro, quando foi avisado nesta rodada (uma vez por
    /// dia), com quantas vezes falhou e passou na nova tentativa. O gateway leva para a lista
    /// de melhorias da trilha D.
    #[serde(default)]
    pub pior_instavel: Option<(String, u32)>,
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
        if let Some(m) = &self.congelada {
            l.push(format!(
                "Fila congelada: o master está vermelho ({m}). Nada entra até ele voltar ao verde."
            ));
        }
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
        for (pr, m) in &self.ci_parado {
            let rotulo = if *pr == 0 {
                "master".to_string()
            } else {
                format!("#{pr}")
            };
            l.push(format!("{rotulo}: {m}."));
        }
        for (pr, m) in &self.rodados_de_novo {
            l.push(format!("#{pr}: rodei de novo o CI ({m})."));
        }
        for (orig, rev) in &self.reversoes {
            l.push(format!(
                "O master ficou vermelho depois do #{orig}; abri a reversão #{rev}."
            ));
        }
        if let Some(n) = self.carimbo {
            l.push(format!(
                "Abri o PR de carimbo #{n} (registro e CHANGELOG do lote)."
            ));
        }
        if !self.instaveis.is_empty() {
            l.push(format!(
                "Testes instáveis (falharam e passaram na nova tentativa): {}.",
                self.instaveis.join(", ")
            ));
        }
        if !self.verde_reusado.is_empty() {
            l.push(format!(
                "Só mudou CHANGELOG/registro, reaproveitei o verde anterior: {}.",
                n(&self.verde_reusado)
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
        for (pr, m) in &self.fora_da_fila {
            l.push(format!("#{pr} está fora da fila: {m}."));
        }
        if !self.bloqueados_na_revisao.is_empty() {
            l.push(format!(
                "A revisão bloqueou: {}. O motivo está no comentário do PR.",
                n(&self.bloqueados_na_revisao)
            ));
        }
        if !self.revisoes_puladas.is_empty() {
            l.push(format!(
                "Sem revisão, não entram sozinhos: {}.",
                n(&self.revisoes_puladas)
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

/// 48.5: o resumo da triagem, uma vez por dia (só monta quando ainda não foi mandado hoje).
async fn triagem_do_dia(
    forja: &dyn Forja,
    avisos: &dyn Avisos,
    estado: &mut Estado,
    cfg: &Config,
    prs: &[Pr],
    agora: &str,
    r: &mut Relatorio,
) {
    let hoje = dia(agora);
    let chave = crate::triagem::chave_do_dia(&hoje);
    if !cfg.triagem_diaria || estado.avisados.contains(&chave) {
        return;
    }
    let situacoes = crate::triagem::montar(forja, prs, estado, cfg).await;
    let mut texto = crate::triagem::resumo(&crate::triagem::ordenar(situacoes), &hoje);
    // 51.6: só PR de risco alto ou parado além do histórico entra no "o que precisa de você".
    let fila = crate::auditavel::avisos(&estado.medidas, agora);
    if !fila.is_empty() {
        texto.push_str("\nPrecisa de você na fila de revisão:\n- ");
        texto.push_str(&fila.join("\n- "));
    }
    estado.avisar_uma_vez(chave);
    avisos.avisar(&Aviso::texto(texto.clone())).await;
    r.avisos.push(texto);
}

/// 51.6: atualiza a vida de cada PR na fila de revisão. O risco sai dos arquivos na primeira
/// vez que o PR aparece; os comentários só são lidos enquanto o 1º ainda não chegou.
async fn medir(forja: &dyn Forja, estado: &mut Estado, prs: &[Pr], agora: &str) {
    use crate::auditavel::{risco_dos_caminhos, Medida};
    for pr in prs {
        if let std::collections::btree_map::Entry::Vacant(vaga) = estado.medidas.entry(pr.numero) {
            let Ok(arquivos) = forja.arquivos(pr.numero).await else {
                continue;
            };
            let caminhos: Vec<String> = arquivos.into_iter().map(|a| a.caminho).collect();
            vaga.insert(Medida::nova(risco_dos_caminhos(&caminhos), &pr.criado_em));
        }
        let falta_comentario = estado
            .medidas
            .get(&pr.numero)
            .is_some_and(|m| m.primeiro_comentario_em.is_none());
        let tem_comentario = falta_comentario
            && forja
                .comentarios(pr.numero)
                .await
                .is_ok_and(|c| !c.is_empty());
        if let Some(m) = estado.medidas.get_mut(&pr.numero) {
            m.observar(pr.rascunho, &pr.sha, tem_comentario, agora);
        }
    }
    for (numero, m) in estado.medidas.iter_mut() {
        if m.saiu_em.is_none() && !prs.iter().any(|p| p.numero == *numero) {
            m.saiu_em = Some(agora.to_string());
        }
    }
    crate::auditavel::podar(&mut estado.medidas);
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
    let Ambiente { forja, repo, .. } = amb;
    let dentro = Ambiente {
        repo: &mut *repo,
        ..amb
    };
    let mut r = rodar_dentro(dentro, estado, cfg, agora).await;
    // Com merge nesta rodada, o carimbo já foi tentado lá dentro.
    if cfg.carimbar_no_merge && r.mesclados.is_empty() {
        abrir_carimbo(forja, &*repo, estado, &mut r).await;
    }
    r
}

/// O pedido de revisão de um PR e os achados das regras de sintaxe da base (48.4).
fn pedido_de_revisao(
    repo: &dyn Repositorio,
    estado: &mut Estado,
    pr: &Pr,
    arquivos: &[crate::modelo::ArquivoMudado],
) -> (PedidoRevisao, Vec<crate::achados::Achado>) {
    let (base, merge_base, diff) = repo.contexto_revisao(pr).unwrap_or_default();
    // F58.3: push que mexeu na superfície reabre achados já resolvidos.
    for m in crate::revisao::reabrir_por_superficie(estado, pr.numero, &pr.sha, &|de| {
        repo.arquivos_mudados(de, &pr.sha)
    }) {
        tracing::info!("#{}: {m}", pr.numero);
    }
    let abertos = estado
        .achados_abertos
        .get(&pr.numero)
        .map(|m| m.iter().map(|(id, a)| (id.clone(), a.clone())).collect())
        .unwrap_or_default();
    // Lidas da base (master), não do head: um PR não afrouxa a própria revisão.
    let caminhos: Vec<&str> = arquivos.iter().map(|a| a.caminho.as_str()).collect();
    let instrucoes = crate::instrucoes::montar(&|c| repo.ler_no_commit(&base, c), &caminhos);
    // 48.4: regras da base, rodadas no código do head do PR.
    let sintaxe = match repo
        .ler_no_commit(&base, crate::sintaxe::ARQUIVO)
        .map(|t| crate::sintaxe::ler_toml(&t))
    {
        Some(Ok(regras)) => {
            crate::sintaxe::rodar_em(&regras, &|c| repo.ler_no_commit(&pr.sha, c), &caminhos)
        }
        Some(Err(e)) => {
            tracing::warn!("{} inválido: {e}", crate::sintaxe::ARQUIVO);
            Vec::new()
        }
        None => Vec::new(),
    };
    let proibidos = repo
        .ler_no_commit(&base, revisao::PROIBIDOS)
        .unwrap_or_default();
    let pedido = PedidoRevisao {
        proibidos,
        numero: pr.numero,
        titulo: pr.titulo.clone(),
        sha: pr.sha.clone(),
        base,
        merge_base,
        arvore: repo.arvore(&pr.sha).unwrap_or_default(),
        arquivos: arquivos.to_vec(),
        diff,
        abertos,
        instrucoes,
        // 54.7: o head lido para conferir âncoras e citações dos achados.
        conteudos: arquivos
            .iter()
            .filter_map(|a| {
                let t = repo.ler_no_commit(&pr.sha, &a.caminho)?;
                Some((a.caminho.clone(), t))
            })
            .collect(),
    };
    (pedido, sintaxe)
}

/// D.10: o rascunho que o zylos abriu para melhorar a si mesmo (linha `Melhoria: <id>` no corpo)
/// só fica pronto com o sim neste commit ou com três revisões limpas. `Err` diz o que falta.
async fn rascunho_pode_sair(
    forja: &dyn Forja,
    repo: &dyn Repositorio,
    revisor: Option<&dyn revisao::Revisor>,
    estado: &mut Estado,
    cfg: &Config,
    pr: &Pr,
    agora: &str,
) -> Result<(), String> {
    let corpo = forja
        .corpo(pr.numero)
        .await
        .map_err(|e| format!("não li a descrição do PR ({e})"))?
        .unwrap_or_default();
    let melhoria = corpo.lines().any(|l| l.trim().starts_with("Melhoria: "));
    if !melhoria || estado.tem_sim(pr.numero, &pr.sha) {
        return Ok(());
    }
    let Some(rev) = revisor else {
        return Err("faltam 3 revisões limpas, e não há revisor de código configurado".into());
    };
    let arquivos = forja
        .arquivos(pr.numero)
        .await
        .map_err(|e| format!("não consegui ler o diff ({e})"))?;
    let (pedido, _) = pedido_de_revisao(repo, estado, pr, &arquivos);
    revisao::pode_sair_de_rascunho(rev, &pedido, estado, cfg.teto_dia_usd, &dia(agora), agora).await
}

/// A revisão de um PR pelos dois modelos, com a prova no PR e os avisos à pessoa.
#[allow(
    clippy::too_many_arguments,
    reason = "portas e estado do ciclo, usados num só lugar"
)]
async fn revisar_pr(
    forja: &dyn Forja,
    repo: &dyn Repositorio,
    avisos: &dyn Avisos,
    rev: &dyn revisao::Revisor,
    estado: &mut Estado,
    cfg: &Config,
    pr: &Pr,
    arquivos: &[crate::modelo::ArquivoMudado],
    agora: &str,
    r: &mut Relatorio,
) -> revisao::DecisaoRevisao {
    let (pedido, sintaxe) = pedido_de_revisao(repo, estado, pr, arquivos);
    let hoje = dia(agora);
    let (mut decisao, mut reg) =
        revisao::revisar(Some(rev), &pedido, estado, cfg.teto_dia_usd, &hoje, agora).await;
    crate::sintaxe::juntar(&mut decisao, &mut reg, sintaxe);
    // F56.6: a prova da revisão fica no PR, para o check de CI conferir.
    if estado.avisar_uma_vez(format!("{}:{}:marcador", pr.numero, pr.sha)) {
        let caminhos: Vec<String> = arquivos.iter().map(|a| a.caminho.clone()).collect();
        let texto = crate::marcador::renderizar(&crate::marcador::de_registro(&reg, &caminhos));
        if let Err(e) = forja.comentar(pr.numero, &texto).await {
            tracing::warn!("#{}: marcador de revisão não foi comentado: {e}", pr.numero);
        }
    }
    // F50.3/50.4: o laço da revisão ou uma contestação pede o Victor.
    if let Some(pergunta) = &reg.pergunta {
        if estado.avisar_uma_vez(format!("{}:{}:laco", pr.numero, pr.sha)) {
            let txt = format!(
                "A revisão do PR #{} \"{}\" precisa de você: {pergunta}.",
                pr.numero, pr.titulo
            );
            avisos.avisar(&Aviso::texto(txt.clone())).await;
            r.avisos.push(txt);
        }
    }
    if let Some(txt) = revisao::aviso_pulo(&reg, cfg.teto_dia_usd) {
        let chave_pulo = format!("{}:{}:pulo", pr.numero, pr.sha);
        if estado.avisar_uma_vez(chave_pulo) {
            avisos.avisar(&Aviso::texto(txt.clone())).await;
            r.avisos.push(txt);
            r.revisoes_puladas.push(pr.numero);
        }
    }
    decisao
}

/// O que o PR do bot não pode ter ou esqueceu, em texto para o comentário. `segue_documento`: o
/// repositório tem o documento de conceitos.
async fn falta_ao_bot(
    forja: &dyn Forja,
    repo: &dyn Repositorio,
    cfg: &Config,
    pr: &Pr,
    segue_documento: bool,
) -> Result<Option<String>, String> {
    let vazou = repo
        .vazamentos(pr)
        .map_err(|e| format!("não conferi se há segredo nos commits: {e}"))?;
    if !vazou.is_empty() {
        return Ok(Some(format!(
            "há chave, caminho pessoal, e-mail ou id interno nos commits:\n{vazou}"
        )));
    }
    if !segue_documento {
        return Ok(None);
    }
    let arquivos = forja
        .arquivos(pr.numero)
        .await
        .map_err(|e| format!("não consegui ler o diff ({e})"))?;
    let so_carimbo = arquivos
        .iter()
        .all(|a| crate::carimbo::arquivo_de_carimbo(&a.caminho, &cfg.arquivos_carimbo));
    if so_carimbo {
        return Ok(None);
    }
    let corpo = forja
        .corpo(pr.numero)
        .await
        .map_err(|e| format!("não li a descrição ({e})"))?
        .unwrap_or_default();
    let faltas = conformidade::faltas(&corpo, &arquivos);
    Ok((!faltas.is_empty()).then(|| faltas.join("; ")))
}

/// O revisor configurado que também escreveu o PR, se houver.
fn quem_se_revisaria(rev: &dyn revisao::Revisor, escreveram: &[String]) -> Option<String> {
    [revisao::Papel::Autor, revisao::Papel::Auditor]
        .into_iter()
        .map(|papel| rev.modelo(papel))
        .find(|m| escreveram.iter().any(|e| conformidade::mesmo_modelo(e, m)))
}

/// Soma motivos à decisão: com algum motivo, nenhuma regra deixa entrar sem o sim.
fn com_motivos(decisao: Decisao, novos: Vec<String>) -> Decisao {
    if novos.is_empty() {
        return decisao;
    }
    let mut motivos = match decisao {
        Decisao::PedirSim { motivos } => motivos,
        Decisao::PorRegra { .. } => Vec::new(),
    };
    motivos.extend(novos);
    Decisao::PedirSim { motivos }
}

/// F57.15: uma volta pelas issues por commit do principal e por dia.
async fn cuidar_das_issues(
    forja: &dyn Forja,
    estado: &mut Estado,
    cfg: &Config,
    master_sha: &str,
    agora: &str,
    r: &mut Relatorio,
) {
    let marca = format!("issues:{master_sha}:{}", dia(agora));
    if !cfg.cuidar_issues || cfg.simular || estado.avisados.contains(&marca) {
        return;
    }
    match crate::issues::cuidar(forja, &cfg.logins_victor).await {
        Ok(feitos) => {
            r.avisos.extend(feitos);
            estado.avisados.insert(marca);
        }
        Err(e) => r.erros.push(format!("não cuidei das issues: {e}")),
    }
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
    congelar_se_master_vermelho(forja, avisos, estado, cfg, agora, &mut r).await;

    let mut prs = match forja.prs_abertos().await {
        Ok(p) => p,
        Err(e) => {
            r.erros.push(format!("não consegui listar os PRs: {e}"));
            return r;
        }
    };
    if !cfg.simular {
        for m in &mut estado.merges {
            if prs.iter().any(|p| p.numero == m.numero) {
                continue;
            }
            if let Some(ramo) = m.ramo_a_apagar.take() {
                if let Err(e) = forja.apagar_ramo(&ramo).await {
                    r.erros
                        .push(format!("#{}: não apaguei o ramo: {e}", m.numero));
                }
            }
        }
    }
    let master_sha = forja.sha_principal().await.ok();
    let mut shas_vivos: BTreeSet<String> = prs.iter().map(|p| p.sha.clone()).collect();
    if let Some(m) = &master_sha {
        shas_vivos.insert(m.clone());
    }
    if master_sha.is_some() {
        let vivo = |k: &String| {
            k.split(':')
                .next()
                .is_some_and(|sha| shas_vivos.contains(sha))
        };
        estado.ci_parado.retain(|k, _| vivo(k));
        estado.canceladas.retain(|k| vivo(k));
    }
    prs.sort_by(|a, b| a.criado_em.cmp(&b.criado_em).then(a.numero.cmp(&b.numero)));
    medir(forja, estado, &prs, agora).await;
    // Defeito 108: PR que já entrou ou foi fechado não tem o que vigiar.
    estado
        .vigias
        .retain(|n, _| prs.iter().any(|p| p.numero == *n));
    triagem_do_dia(forja, avisos, estado, cfg, &prs, agora, &mut r).await;
    if let Some(sha) = &master_sha {
        cuidar_das_issues(forja, estado, cfg, sha, agora, &mut r).await;
    }

    let autores = cfg.autores();
    let feitos = repo.commits_feitos();
    // Lido do principal, não do PR: um bot não desliga as regras apagando o documento.
    let tem_documento = match &master_sha {
        Some(sha) => repo
            .existe_no_commit(sha, conformidade::DOCUMENTO)
            .map_err(|e| e.to_string()),
        None => Err("não li o ramo principal".into()),
    };
    let mut candidatos: Vec<Pr> = vec![];
    // PRs que pediram sim nesta rodada: os outros saem de `estado.pedidos`.
    let mut pedindo: BTreeSet<u64> = BTreeSet::new();
    // PRs pulados por um erro passageiro (GitHub fora do ar): o pedido continua de pé se o
    // commit for o mesmo, para o cockpit não piscar.
    let mut com_erro: BTreeMap<u64, String> = BTreeMap::new();
    for pr in &prs {
        let commits = match forja.autores_commits(pr.numero).await {
            // Commit que esta fila fez (carimbo, reversão, atualização do ramo) não tem conta do
            // GitHub; vale como do zylos pelo sha, que ninguém de fora consegue imitar.
            Ok(c) => c
                .into_iter()
                .map(|(sha, autor)| {
                    if feitos.contains(&sha) {
                        cfg.login_zylos.clone()
                    } else {
                        autor
                    }
                })
                .collect::<Vec<_>>(),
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
                vigiar_fila_do_ci(
                    forja, avisos, estado, cfg, pr.numero, &pr.sha, &checks, agora, &mut r,
                )
                .await;
                if !so_carimbo(forja, estado, cfg, pr).await {
                    r.esperando_ci.push(pr.numero);
                    continue;
                }
                r.verde_reusado.push(pr.numero);
            }
            SituacaoCi::Vermelho => {
                let vermelhos = checks.iter().filter(|c| {
                    matches!(
                        c.estado,
                        EstadoCheck::Vermelho | EstadoCheck::Cancelado | EstadoCheck::TempoEsgotado
                    )
                });
                let mut repetidas: BTreeSet<u64> = BTreeSet::new();
                for c in vermelhos {
                    let log = forja.log_check(c).await.ok().flatten();
                    let falha = ci::classificar(c, log.as_deref());
                    let chave = ci::chave_rerun(&pr.sha, c);
                    match ci::acao(c, &falha, estado.reruns.contains(&chave)) {
                        Acao::RodarDeNovo { execucao, motivo } => {
                            // Um pedido repete todos os checks que falharam na execução.
                            if repetidas.contains(&execucao) {
                                estado.reruns.insert(chave);
                                continue;
                            }
                            if !cfg.simular {
                                if let Err(e) = forja.rodar_de_novo(execucao).await {
                                    r.erros
                                        .push(format!("#{}: não rodei de novo: {e}", pr.numero));
                                    continue;
                                }
                            }
                            repetidas.insert(execucao);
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
                                        || crate::conversa::falar(
                                            forja,
                                            pr.numero,
                                            &cfg.logins_victor,
                                            &texto,
                                        )
                                        .await
                                        .is_ok())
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
                        let _ = crate::conversa::falar(
                                forja,
                                pr.numero,
                                &cfg.logins_victor,
                                &format!("O check **{nome}** ficou verde sem rodar nenhum teste (ZERO-RUN). Verde sem teste não vale: o PR fica fora da fila até o job rodar os testes de verdade."),
                            )
                            .await;
                    }
                    continue;
                }
            }
        }
        // 54.16: conserto do próprio zylos só entra com o erro reproduzido 2× antes e 2× depois.
        if cfg.exigir_reproducao
            && pr.autor.eq_ignore_ascii_case(&cfg.login_zylos)
            && crate::reproducao::e_conserto(pr)
        {
            let caminho = crate::reproducao::caminho(&pr.ramo);
            let registro = repo.ler_no_commit(&pr.sha, &caminho);
            if let Err(m) = crate::reproducao::conferir(registro.as_deref()) {
                r.ci_vermelho.push((pr.numero, m.clone()));
                if estado.avisar_uma_vez(format!("{}:{}:reproducao", pr.numero, pr.sha))
                    && !cfg.simular
                {
                    let _ = forja
                        .comentar(
                            pr.numero,
                            &format!("{m}. Grave em `{}` duas rodadas do comando com o erro (antes) e duas sem o erro (depois); o PR fica fora da fila até lá.", caminho),
                        )
                        .await;
                }
                continue;
            }
        }
        // Sem saber quem escreveu ou que regras valem, o PR espera a próxima rodada.
        let lido = repo
            .mensagens(pr)
            .map_err(|e| e.to_string())
            .and_then(|m| Ok((m, tem_documento.clone()?)));
        let (mensagens, tem_documento) = match lido {
            Ok(l) => l,
            Err(e) => {
                r.erros
                    .push(format!("#{}: não conferi as regras: {e}", pr.numero));
                com_erro.insert(pr.numero, pr.sha.clone());
                continue;
            }
        };
        let de_bot = cfg.de_bot(pr, &mensagens);
        let escreveram = conformidade::modelos_dos_commits(&mensagens);
        let segue_documento = tem_documento && de_bot && !estado.reversoes.contains(&pr.numero);
        // Registrado antes das outras regras: um PR que ainda não pode entrar também conta.
        let mut outros_prs = std::collections::BTreeSet::new();
        if segue_documento {
            for execucao in conformidade::execucoes_dos_commits(&mensagens) {
                outros_prs.extend(estado.outro_pr_da_execucao(&execucao, pr.numero));
            }
        }
        let corpo = if segue_documento {
            match forja.corpo(pr.numero).await {
                Ok(c) => c.unwrap_or_default(),
                Err(e) => {
                    r.erros
                        .push(format!("#{}: não li o corpo do PR: {e}", pr.numero));
                    com_erro.insert(pr.numero, pr.sha.clone());
                    continue;
                }
            }
        } else {
            String::new()
        };
        if de_bot {
            let falta = match falta_ao_bot(forja, &*repo, cfg, pr, segue_documento).await {
                Ok(f) => f,
                Err(e) => {
                    r.erros.push(format!("#{}: {e}", pr.numero));
                    com_erro.insert(pr.numero, pr.sha.clone());
                    continue;
                }
            };
            if let Some(falta) = falta {
                if estado.avisar_uma_vez(format!("{}:{}:regras", pr.numero, pr.sha)) && !cfg.simular
                {
                    let texto = format!("Este PR não entra na fila: {falta}");
                    let _ =
                        crate::conversa::falar(forja, pr.numero, &cfg.logins_victor, &texto).await;
                }
                r.fora_da_fila.push((pr.numero, falta));
                continue;
            }
        }
        // As regras dos bots vêm antes da prova do teste: são baratas e barram segredo e falta de
        // registro sem compilar nada; a prova compila o projeto duas vezes.
        if let Some(motivo) = falta_a_prova_do_teste(forja, &*repo, estado, cfg, pr, agora).await {
            r.ci_vermelho.push((pr.numero, motivo));
            continue;
        }
        // CI verde (ou herdado pela regra da árvore).
        estado.verdes.insert(pr.numero, pr.sha.clone());
        if pr.rascunho {
            // Só tira do rascunho os PRs do próprio zylos; os do Victor são decisão dele.
            if !pr.autor.eq_ignore_ascii_case(&cfg.login_zylos) {
                continue;
            }
            if let Err(falta) =
                rascunho_pode_sair(forja, &*repo, revisor_codigo, estado, cfg, pr, agora).await
            {
                let texto = format!("rascunho de melhoria do zylos: {falta}");
                if estado.avisar_uma_vez(format!("{}:{}:rascunho", pr.numero, pr.sha))
                    && !cfg.simular
                {
                    let aviso = format!("PR #{} \"{}\" fica em {texto}.", pr.numero, pr.titulo);
                    avisos
                        .avisar(&Aviso::sim(aviso, pr.numero, pr.sha.clone()))
                        .await;
                }
                r.fora_da_fila.push((pr.numero, texto));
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
        // Quebrou junto com outro PR neste commit: espera um commit novo ou o sim.
        if estado.avisados.contains(&marca_do_lote(pr)) && !estado.tem_sim(pr.numero, &pr.sha) {
            r.fora_da_fila.push((
                pr.numero,
                "quebra junto com outro PR neste commit; espera um commit novo ou o seu sim".into(),
            ));
            continue;
        }
        // Pode entrar sem perguntar? O sim dado antes de a pessoa saber se outro modelo revisou o
        // PR do bot espera a revisão.
        let tem_sim = estado.tem_sim(pr.numero, &pr.sha);
        let ja_soube = ["sim", "bloqueado"].iter().any(|t| {
            estado
                .avisados
                .contains(&format!("{}:{}:{t}", pr.numero, pr.sha))
        });
        if tem_sim && (!segue_documento || ja_soube) {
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
        let origem = cfg.origem(pr);
        let mut decisao = regras::avaliar(&origem, &arquivos, &cfg.regras);
        // F58.11: PR de bot que afrouxa teste não entra por regra; pede o sim com o motivo.
        let mexe_em_spec = arquivos
            .iter()
            .any(|a| crate::eco::e_spec_ou_skill(&a.caminho));
        if (segue_documento || matches!(decisao, Decisao::PorRegra { .. }))
            && de_bot
            && (mexe_em_spec || arquivos.iter().any(|a| a.caminho.ends_with(".rs")))
        {
            let diff = repo
                .contexto_revisao(pr)
                .map(|(_, _, d)| d)
                .unwrap_or_default();
            let (classe, afrouxos) = crate::eco::classificar(&diff);
            let mut motivos: Vec<String> = Vec::new();
            if classe == crate::eco::Mudanca::Afrouxamento {
                motivos.extend(
                    afrouxos
                        .into_iter()
                        .map(|m| format!("afrouxa teste escrito por bot (F58.11): {m}")),
                );
            }
            motivos.extend(
                crate::eco::polaridade(&diff)
                    .into_iter()
                    .map(|m| format!("teste escrito por bot (F58.11): {m}")),
            );
            if mexe_em_spec {
                let corpo = forja
                    .corpo(pr.numero)
                    .await
                    .ok()
                    .flatten()
                    .unwrap_or_default();
                let mudados: Vec<String> = arquivos.iter().map(|a| a.caminho.clone()).collect();
                motivos
                    .extend(crate::eco::fontes(&corpo, &mudados).map(|m| format!("(F58.11) {m}")));
            }
            decisao = com_motivos(decisao, motivos);
        }
        if segue_documento {
            let diff = if crate::excecoes::mudou(&arquivos) {
                repo.contexto_revisao(pr).map(|(_, _, diff)| diff)
            } else {
                None
            };
            let mut motivos = conformidade::motivos_para_o_sim(&arquivos, diff.as_deref());
            if escreveram.is_empty() {
                motivos.push("os commits não dizem que modelo escreveu o PR, então não sei se outro o revisou".into());
            }
            motivos.extend(outros_prs.iter().map(|n| {
                format!(
                    "a mesma conversa também fez o PR #{n}; a regra é uma conversa nova por tarefa"
                )
            }));
            motivos.extend(conformidade::pede_sim_do_corpo(&corpo));
            decisao = com_motivos(decisao, motivos);
        }
        let por_regra = matches!(decisao, Decisao::PorRegra { .. });
        let revisado =
            match revisor_codigo {
                Some(rev) if por_regra || segue_documento => {
                    match quem_se_revisaria(rev, &escreveram) {
                    Some(m) => Some(revisao::DecisaoRevisao::Bloqueado {
                        motivos: vec![format!(
                            "o modelo que revisaria ({m}) é o mesmo que escreveu o PR; configure outro em `revisao_codigo`"
                        )],
                    }),
                    None => Some(
                        revisar_pr(
                            forja, &*repo, avisos, rev, estado, cfg, pr, &arquivos, agora, &mut r,
                        )
                        .await,
                    ),
                }
                }
                _ => None,
            };
        if let Some(revisao::DecisaoRevisao::Bloqueado { motivos }) = revisado {
            estado.sims.remove(&pr.numero);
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
            continue;
        }
        if segue_documento && revisado.is_none() {
            let motivo = "nenhum outro modelo revisou este PR, porque a revisão de código não está configurada (`revisao_codigo`)";
            decisao = com_motivos(decisao, vec![motivo.into()]);
            // O sim de antes não sabia disto: vale o que vier depois deste pedido.
            estado.sims.remove(&pr.numero);
        } else if tem_sim {
            candidatos.push(pr.clone());
            continue;
        }
        match decisao {
            Decisao::PorRegra { .. } => candidatos.push(pr.clone()),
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
    estado
        .verdes
        .retain(|n, _| prs.iter().any(|p| p.numero == *n));

    if candidatos.is_empty() {
        return r;
    }
    if r.congelada.is_some() {
        // O CI dos PRs continua sendo vigiado; só o teste do lote e os merges esperam.
        r.adiados.extend(candidatos.iter().map(|p| p.numero));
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
    if let Some(rev) = revisor_codigo {
        let mut seguem: Vec<Pr> = Vec::new();
        for lote in candidatos.chunks(cfg.tamanho_lote.max(1)) {
            if lote.len() < 2 {
                seguem.extend_from_slice(lote);
                continue;
            }
            seguem.extend(
                revisar_lote(forja, repo, avisos, rev, lote, estado, cfg, agora, &mut r).await,
            );
        }
        candidatos = seguem;
    }
    if candidatos.is_empty() {
        return r;
    }
    let saida = fila::processar(
        &candidatos,
        fila::Opcoes {
            tamanho_lote: cfg.tamanho_lote,
            max_testes: cfg.max_testes,
        },
        &mut *repo,
    );
    r.testes = saida.testes;
    r.instaveis = saida.instaveis.clone();
    for t in &saida.instaveis {
        *estado.instaveis.entry(t.clone()).or_default() += 1;
    }
    r.pior_instavel = avisar_pior_instavel(avisos, estado, cfg, agora).await;
    r.adiados = saida.adiados.iter().map(|p| p.numero).collect();

    for (pr, motivo) in &saida.culpados {
        r.culpados.push((pr.numero, motivo.clone()));
        if estado.avisar_uma_vez(format!("{}:{}:culpado", pr.numero, pr.sha)) && !cfg.simular {
            let _ = crate::conversa::falar(
                    forja,
                    pr.numero,
                    &cfg.logins_victor,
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
            let _ = crate::conversa::falar(forja, pr.numero, &cfg.logins_victor, &texto).await;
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

    let trem = if saida.aprovados.len() > 1 {
        repo.publicar_trem(&antes, &saida.aprovados)
            .unwrap_or_else(|e| {
                tracing::warn!(erro = %e, "trem não publicado, vai um a um");
                None
            })
            .unwrap_or_default()
    } else {
        vec![]
    };
    for pr in &saida.aprovados {
        let titulo = pr.titulo.clone();
        let mut sha = pr.sha.clone();
        let mut resultado = match trem.iter().find(|(n, _)| *n == pr.numero) {
            Some((_, sha_merge)) => Ok(sha_merge.clone()),
            None => forja.merge(pr.numero, &sha, &titulo).await,
        };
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
                        if let Err(e) =
                            crate::conversa::falar(forja, pr.numero, &cfg.logins_victor, &texto)
                                .await
                        {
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
                if cfg.carimbar_no_merge && !crate::carimbo::e_carimbo(&pr.ramo) {
                    estado.sem_carimbo.insert(pr.numero, pr.titulo.clone());
                }
                estado.sims.remove(&pr.numero);
                estado.pedidos.remove(&pr.numero);
                estado.vigias.remove(&pr.numero);
                // Defeito 109: sem isto o painel pedia atenção para ele até a rodada seguinte.
                if let Some(m) = estado.medidas.get_mut(&pr.numero) {
                    m.saiu_em = Some(agora.to_string());
                }
                estado.merges.push(MergeFeito {
                    numero: pr.numero,
                    sha: sha_merge,
                    quando: agora.to_string(),
                    conferido: false,
                    commit_do_ci: trem.last().map(|(_, sha)| sha.clone()),
                    // Sem o ramo, a forja podia fechar o PR antes de ver que ele entrou.
                    ramo_a_apagar: (!trem.is_empty()).then(|| pr.ramo.clone()),
                });
                if trem.is_empty() {
                    if let Err(e) = forja.apagar_ramo(&pr.ramo).await {
                        r.erros
                            .push(format!("#{}: não apaguei o ramo: {e}", pr.numero));
                    }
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

    if cfg.carimbar_no_merge {
        abrir_carimbo(forja, &*repo, estado, &mut r).await;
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

/// 85.7: num conserto do próprio zylos, o motivo de o PR não ter provado que o teste novo pega o
/// defeito. O resultado vale para o commit; uma prova que não rodou é tentada de novo no dia
/// seguinte, porque cada uma compila o projeto duas vezes.
async fn falta_a_prova_do_teste(
    forja: &dyn Forja,
    repo: &dyn Repositorio,
    estado: &mut Estado,
    cfg: &Config,
    pr: &Pr,
    agora: &str,
) -> Option<String> {
    if !cfg.exigir_prova_do_teste
        || !pr.autor.eq_ignore_ascii_case(&cfg.login_zylos)
        || !crate::reproducao::e_conserto(pr)
    {
        return None;
    }
    let base = format!("{}:{}:prova", pr.numero, pr.sha);
    let provado = format!("{base}:provado");
    let recusado = format!("{base}:recusado");
    let nao_rodou = format!("{base}:nao-rodou:{}", dia(agora));
    if estado.avisados.contains(&provado) {
        return None;
    }
    if estado.avisados.contains(&recusado) {
        return Some(
            "o teste novo não provou que pega o defeito; espera um commit novo (85.7)".into(),
        );
    }
    if estado.avisados.contains(&nao_rodou) {
        return Some("a prova do teste não rodou hoje; tento de novo amanhã (85.7)".into());
    }
    if cfg.simular {
        return Some("falta rodar a prova do teste (85.7)".into());
    }
    let (marca, motivo) = match repo.provar_teste(pr) {
        Prova::Provado { testes } => {
            tracing::info!(numero = pr.numero, ?testes, "o teste pega o defeito");
            estado.avisados.insert(provado);
            return None;
        }
        Prova::Recusado { motivo } => (recusado, format!("{motivo} (85.7)")),
        Prova::NaoRodou { motivo } => (
            nao_rodou,
            format!("a prova do teste não rodou, e isso não conta como aprovada: {motivo} (85.7)"),
        ),
    };
    estado.avisados.insert(marca);
    let texto = format!("{motivo}\n\nO PR fica fora da fila até o teste novo falhar sem o conserto e passar com ele.");
    let _ = crate::conversa::falar(forja, pr.numero, &cfg.logins_victor, &texto).await;
    Some(motivo)
}

/// 54.11: abre o PR de carimbo dos PRs que entraram e ainda não têm um. Se não der, eles ficam
/// em `estado.sem_carimbo` para a rodada seguinte (defeito 251).
async fn abrir_carimbo(
    forja: &dyn Forja,
    repo: &dyn Repositorio,
    estado: &mut Estado,
    r: &mut Relatorio,
) {
    let mut prs: Vec<(u64, String)> = estado.sem_carimbo.clone().into_iter().collect();
    if prs.is_empty() {
        return;
    }
    let mut feito = repo.carimbar(&prs);
    if let Err(e) = &feito {
        r.erros.push(erro_do_carimbo(&prs, e));
        // Um PR antigo que nunca passa (recusado por vazamento, por exemplo) não segura os novos.
        let total = prs.len();
        prs.retain(|(n, _)| r.mesclados.contains(n));
        if !prs.is_empty() && prs.len() < total {
            feito = repo.carimbar(&prs);
            if let Err(e) = &feito {
                r.erros.push(erro_do_carimbo(&prs, e));
            }
        }
    }
    let Ok(feito) = feito else { return };
    if let Some((ramo, arquivos)) = feito {
        let numeros: Vec<u64> = prs.iter().map(|p| p.0).collect();
        let titulo = crate::carimbo::titulo(&numeros);
        let corpo = corpo_do_carimbo(&numeros, &arquivos);
        match forja.abrir_pr(&ramo, &titulo, &corpo, false).await {
            Ok(n) => r.carimbo = Some(n),
            Err(e) => {
                r.erros.push(format!("não abri o PR de carimbo: {e}"));
                // O nome do ramo vem do master: se ele ficasse, a próxima tentativa seria recusada.
                if let Err(e) = forja.apagar_ramo(&ramo).await {
                    r.erros
                        .push(format!("não apaguei o ramo do carimbo `{ramo}`: {e}"));
                }
                return;
            }
        }
    }
    for (n, _) in &prs {
        estado.sem_carimbo.remove(n);
    }
}

fn erro_do_carimbo(prs: &[(u64, String)], e: &ErroGit) -> String {
    let lista: Vec<String> = prs.iter().map(|(n, _)| format!("#{n}")).collect();
    format!(
        "não publiquei o carimbo de {}; tento de novo na próxima rodada: {e}",
        lista.join(", ")
    )
}

/// O corpo do PR de carimbo, com plano, hash da evidência e risco (51.6, defeito 109), como
/// todo PR que o zylos abre.
fn corpo_do_carimbo(numeros: &[u64], arquivos: &[(String, String)]) -> String {
    let tocados: Vec<String> = arquivos.iter().map(|(c, _)| c.clone()).collect();
    let lista: Vec<String> = numeros.iter().map(|n| format!("#{n}")).collect();
    crate::olhar::gerar(&tocados)
        + &crate::auditavel::gerar_para(&crate::carimbo::titulo(numeros), arquivos)
        + &format!(
            "Carimbo da fila (54.11): junta no fim do `docs/TRACKRECORD.md` os registros de `docs/trackrecord.d/` dos PRs {} e põe uma linha para cada um na seção \"Não lançado\" do `CHANGELOG.md`. Só mexe nesses arquivos.",
            lista.join(", ")
        )
}

/// 54.12: uma vez por dia, avisa o teste mais instável do registro, para alguém corrigir a
/// causa em vez de contar com a nova tentativa para sempre.
async fn avisar_pior_instavel(
    avisos: &dyn Avisos,
    estado: &mut Estado,
    cfg: &Config,
    agora: &str,
) -> Option<(String, u32)> {
    let (nome, vezes) = estado
        .instaveis
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then(b.0.cmp(a.0)))
        .map(|(n, v)| (n.clone(), *v))?;
    if !estado.avisar_uma_vez(format!("instaveis:{}", dia(agora))) || cfg.simular {
        return None;
    }
    avisos
        .avisar(&Aviso::texto(format!(
            "Teste mais instável da fila: {nome} (falhou e passou na nova tentativa {vezes} vez(es)). Vale corrigir a causa: a fila só dá uma nova tentativa."
        )))
        .await;
    Some((nome, vezes))
}

/// Marca do PR que quebra junto com outro neste commit.
fn marca_do_lote(pr: &Pr) -> String {
    format!("{}:{}:lote", pr.numero, pr.sha)
}

/// Revisão conjunta do lote (79.1), só quando dois PRs mexem no mesmo arquivo. Devolve quem
/// segue para o teste: com defeito confirmado, o último PR envolvido fica para depois.
#[allow(
    clippy::too_many_arguments,
    reason = "portas e estado do ciclo, usados num só lugar"
)]
async fn revisar_lote(
    forja: &dyn Forja,
    repo: &mut dyn Repositorio,
    avisos: &dyn Avisos,
    rev: &dyn revisao::Revisor,
    lote: &[Pr],
    estado: &mut Estado,
    cfg: &Config,
    agora: &str,
    r: &mut Relatorio,
) -> Vec<Pr> {
    let commits: Vec<String> = lote
        .iter()
        .map(|p| format!("{}:{}", p.numero, p.sha))
        .collect();
    let chave = format!("lote:{}:revisado", commits.join(","));
    if estado.avisados.contains(&chave) {
        return lote.to_vec();
    }
    let mut itens: Vec<PrDoLote> = Vec::new();
    for pr in lote {
        let arquivos = forja.arquivos(pr.numero).await;
        let (Ok(arquivos), Some((_, _, diff))) = (arquivos, repo.contexto_revisao(pr)) else {
            r.erros.push(format!(
                "não li o PR #{} para a revisão conjunta; o lote segue sem ela",
                pr.numero
            ));
            return lote.to_vec();
        };
        itens.push(PrDoLote {
            pr: pr.clone(),
            arquivos,
            diff,
        });
    }
    let mapa = revisao_lote::compartilhados(&itens, &cfg.arquivos_carimbo);
    if mapa.is_empty() {
        return lote.to_vec();
    }
    let mut conteudos: Vec<(String, String)> = Vec::new();
    for (caminho, numeros) in &mapa {
        for pr in lote.iter().filter(|p| numeros.contains(&p.numero)) {
            // Sem texto: o PR apagou o arquivo; o diff já mostra isso.
            if let Some(texto) = repo.ler_no_commit(&pr.sha, caminho) {
                conteudos.push((caminho.clone(), texto));
            }
        }
    }
    let mut pedido = revisao_lote::montar_pedido(&itens, &mapa, &lote[0].base, conteudos);
    // Os achados viram comentário público: vale a lista geral, lida da base.
    pedido.proibidos = repo
        .contexto_revisao(&lote[0])
        .and_then(|(base, _, _)| repo.ler_no_commit(&base, revisao::PROIBIDOS))
        .unwrap_or_default();
    let achados =
        match revisao_lote::revisar(rev, &pedido, estado, cfg.teto_dia_usd, &dia(agora)).await {
            ResultadoLote::SemDefeito => {
                estado.avisados.insert(chave);
                return lote.to_vec();
            }
            ResultadoLote::NaoRevisado(motivo) => {
                r.erros.push(format!(
                    "a revisão conjunta do lote não foi feita: {motivo}"
                ));
                return lote.to_vec();
            }
            ResultadoLote::Defeitos(achados) => achados,
        };
    estado.avisados.insert(chave);

    let com_defeito = |numero: &u64| {
        achados
            .iter()
            .filter_map(|a| mapa.get(a.arquivo.as_deref()?))
            .any(|numeros| numeros.contains(numero))
    };
    let envolvidos: Vec<&Pr> = lote.iter().filter(|p| com_defeito(&p.numero)).collect();
    let nomes: Vec<String> = envolvidos
        .iter()
        .map(|p| format!("#{}", p.numero))
        .collect();
    let lista: Vec<String> = achados
        .iter()
        .map(|a| format!("- {}", crate::achados::resumo(a)))
        .collect();
    let texto = format!(
        "Os PRs {} quebram quando entram juntos:\n\n{}\n\nCorrija todos os pontos num envio só.",
        nomes.join(", "),
        lista.join("\n")
    );
    if !cfg.simular {
        for pr in &envolvidos {
            if let Err(e) =
                crate::conversa::falar(forja, pr.numero, &cfg.logins_victor, &texto).await
            {
                r.erros
                    .push(format!("não comentei no PR #{}: {e}", pr.numero));
            }
        }
        avisos.avisar(&Aviso::texto(texto)).await;
    }
    let fora = envolvidos
        .last()
        .filter(|p| !estado.tem_sim(p.numero, &p.sha))
        .map(|p| (*p).clone());
    if let Some(p) = &fora {
        estado.avisados.insert(marca_do_lote(p));
        r.fora_da_fila.push((
            p.numero,
            format!("quebra junto com outro PR do lote ({})", nomes.join(", ")),
        ));
    }
    lote.iter()
        .filter(|p| fora.as_ref().is_none_or(|f| f.numero != p.numero))
        .cloned()
        .collect()
}

/// Regra da árvore (54.11): o PR tinha um commit verde e o commit novo, feito em cima dele, só
/// mexe em arquivos de carimbo. Então o verde vale para o commit novo.
async fn so_carimbo(forja: &dyn Forja, estado: &Estado, cfg: &Config, pr: &Pr) -> bool {
    let Some(antigo) = estado.verdes.get(&pr.numero) else {
        return false;
    };
    if *antigo == pr.sha {
        return false;
    }
    let carimbo = |a: &str| crate::carimbo::arquivo_de_carimbo(a, &cfg.arquivos_carimbo);
    match forja.arquivos_entre(antigo, &pr.sha).await {
        Ok(Some(a)) => !a.is_empty() && a.iter().all(|x| carimbo(x)),
        _ => false,
    }
}

/// 79.2: vigia os checks na fila sem começar; cancela e repete uma vez, depois avisa.
#[allow(
    clippy::too_many_arguments,
    reason = "portas e estado do ciclo, usados num só lugar"
)]
async fn vigiar_fila_do_ci(
    forja: &dyn Forja,
    avisos: &dyn Avisos,
    estado: &mut Estado,
    cfg: &Config,
    numero: u64,
    sha: &str,
    checks: &[crate::modelo::Check],
    agora: &str,
    r: &mut Relatorio,
) {
    for grupo in crate::ci_parado::grupos(checks) {
        let ja_repetida = match grupo.0 {
            Some(e) => estado
                .canceladas
                .contains(&crate::ci_parado::chave(sha, Some(e))),
            None => false,
        };
        match crate::ci_parado::passo(
            &mut estado.ci_parado,
            sha,
            &grupo,
            agora,
            cfg.prazo_ci_fila_min,
            ja_repetida,
        ) {
            crate::ci_parado::Passo::Esperar => {}
            crate::ci_parado::Passo::Cancelar { execucao, nome } => {
                if !cfg.simular {
                    if let Err(e) = forja.cancelar(execucao).await {
                        r.erros
                            .push(format!("#{}: não cancelei o CI na fila: {e}", numero));
                        continue;
                    }
                }
                estado
                    .canceladas
                    .insert(crate::ci_parado::chave(sha, Some(execucao)));
                r.ci_parado.push((
                    numero,
                    format!(
                        "«{nome}» passou {} min na fila sem começar; cancelei e vou rodar de novo uma vez",
                        cfg.prazo_ci_fila_min
                    ),
                ));
            }
            crate::ci_parado::Passo::Avisar { nome } => {
                let chave = format!("{numero}:{sha}:ci-parado:{nome}");
                if estado.avisar_uma_vez(chave) && !cfg.simular {
                    let alvo = if numero == 0 {
                        "master".to_string()
                    } else {
                        format!("#{numero}")
                    };
                    let texto = format!(
                        "O CI do {alvo} não começou (check «{nome}» na fila há mais de {} min). Não é teste reprovado, é falta de máquina no GitHub/runner; nada entra sem ele.",
                        cfg.prazo_ci_fila_min
                    );
                    avisos.avisar(&Aviso::texto(texto)).await;
                }
                r.ci_parado
                    .push((numero, format!("{nome} não começou na fila")));
            }
        }
    }
}

/// 54.14: se o master está vermelho por uma falha real (não passageira nem da máquina do CI),
/// a fila congela e avisa uma vez por commit; quando ele volta ao verde, avisa que destravou.
/// Sem conseguir ler o master, não congela: o teste do lote já confere o master de novo.
async fn congelar_se_master_vermelho(
    forja: &dyn Forja,
    avisos: &dyn Avisos,
    estado: &mut Estado,
    cfg: &Config,
    agora: &str,
    r: &mut Relatorio,
) {
    let Ok(sha) = forja.sha_principal().await else {
        return;
    };
    let Ok(checks) = forja.checks(&sha).await else {
        return;
    };
    let mut motivo = None;
    match situacao(&checks) {
        SituacaoCi::Vermelho => {
            let mut repetidas: BTreeSet<u64> = BTreeSet::new();
            for c in checks.iter().filter(|c| {
                matches!(
                    c.estado,
                    EstadoCheck::Vermelho | EstadoCheck::Cancelado | EstadoCheck::TempoEsgotado
                )
            }) {
                let log = forja.log_check(c).await.ok().flatten();
                let chave = ci::chave_rerun(&sha, c);
                match ci::acao(
                    c,
                    &ci::classificar(c, log.as_deref()),
                    estado.reruns.contains(&chave),
                ) {
                    Acao::Investigar { motivo: m } => {
                        motivo = Some(format!("{}: {m}", c.nome));
                        break;
                    }
                    // Um pedido repete todos os checks que falharam na execução.
                    Acao::RodarDeNovo { execucao, .. } => {
                        let repetida = repetidas.contains(&execucao)
                            || (!cfg.simular && forja.rodar_de_novo(execucao).await.is_ok());
                        if repetida {
                            repetidas.insert(execucao);
                            estado.reruns.insert(chave);
                        }
                    }
                    Acao::Ambiente { .. } => {}
                }
            }
        }
        // Rodando: mantém como está até o CI do master terminar.
        SituacaoCi::Rodando | SituacaoCi::SemChecks => {
            vigiar_fila_do_ci(forja, avisos, estado, cfg, 0, &sha, &checks, agora, r).await;
            if let Some(antigo) = &estado.congelada {
                r.congelada = Some(format!("esperando o CI do master depois de {antigo}"));
            }
            return;
        }
        SituacaoCi::Verde => {}
    }
    match motivo {
        Some(m) => {
            let curto = sha.get(..8).unwrap_or(&sha).to_string();
            let texto = format!(
                "O master ({curto}) está vermelho: {m}. Congelei a fila de merge: nada entra até ele voltar ao verde."
            );
            if estado.avisar_uma_vez(format!("master:{sha}:congelada")) && !cfg.simular {
                avisos.avisar(&Aviso::texto(texto)).await;
            }
            estado.congelada = Some(sha);
            r.congelada = Some(m);
        }
        None => {
            if estado.congelada.take().is_some() && !cfg.simular {
                avisos
                    .avisar(&Aviso::texto(
                        "O master voltou ao verde; a fila de merge andou de novo.",
                    ))
                    .await;
            }
        }
    }
}

/// Corpo do PR de reversão (F58.3): como todo PR do zylos, começa pelo bloco "o que o Victor
/// precisa olhar". Sem a lista de arquivos, o bloco pede a leitura do diff inteiro.
fn corpo_da_reversao(prs: &str, sha: &str, mudados: Option<&[String]>) -> String {
    let bloco = match mudados {
        Some(m) => crate::olhar::gerar(m),
        None => format!(
            "{}\n### O que o Victor precisa olhar\n- `*`: não consegui listar os arquivos desta reversão; leia o diff inteiro antes do sim.\n{}\n\n",
            crate::olhar::INICIO,
            crate::olhar::FIM
        ),
    };
    format!(
        "{bloco}O master ficou vermelho depois do merge de {prs} ({sha}). Esta reversão desfaz isso. Ela também só entra com o seu sim."
    )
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
    let mut vistos: BTreeSet<String> = BTreeSet::new();
    for i in pendentes {
        let m = estado.merges[i].clone();
        let commit = m.commit_do_ci.clone().unwrap_or_else(|| m.sha.clone());
        if !vistos.insert(commit.clone()) {
            continue;
        }
        // Um trem inteiro é conferido, e revertido, de uma vez.
        let do_mesmo_ci =
            |x: &MergeFeito| x.commit_do_ci.as_ref().unwrap_or(&x.sha) == &commit && !x.conferido;
        let grupo: Vec<(u64, String)> = estado
            .merges
            .iter()
            .filter(|x| do_mesmo_ci(x))
            .map(|x| (x.numero, x.sha.clone()))
            .collect();
        let conferir = |merges: &mut Vec<MergeFeito>| {
            merges
                .iter_mut()
                .filter(|x| do_mesmo_ci(x))
                .for_each(|x| x.conferido = true)
        };
        let nomes: Vec<String> = grupo.iter().map(|(n, _)| format!("#{n}")).collect();
        let nomes = nomes.join(", ");
        let checks = match forja.checks(&commit).await {
            Ok(c) => c,
            Err(e) => {
                r.erros
                    .push(format!("não li o CI do master depois de {nomes}: {e}"));
                continue;
            }
        };
        match situacao(&checks) {
            SituacaoCi::Verde => conferir(&mut estado.merges),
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
                    let chave = ci::chave_rerun(&commit, c);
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
                // Primeiro pai: vale para o squash da fila e para merge feito à mão.
                let mudados = repo.arquivos_mudados(&format!("{}^1", m.sha), &commit);
                match repo.reverter(&grupo) {
                    Ok(ramo) => {
                        let corpo = corpo_da_reversao(&nomes, &commit, mudados.as_deref());
                        match forja
                            .abrir_pr(
                                &ramo,
                                &format!("Reverte {nomes}: o master ficou vermelho"),
                                &corpo,
                                false,
                            )
                            .await
                        {
                            Ok(n) => {
                                r.reversoes.extend(grupo.iter().map(|(m, _)| (*m, n)));
                                estado.reversoes.insert(n);
                                conferir(&mut estado.merges);
                            }
                            Err(e) => r.erros.push(format!("não abri a reversão de {nomes}: {e}")),
                        }
                    }
                    Err(e) => r
                        .erros
                        .push(format!("não preparei a reversão de {nomes}: {e}")),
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
            revisao_codigo: None,
            checks_de_teste: padrao_checks_teste(),
            arquivos_carimbo: padrao_carimbo(),
            carimbar_no_merge: false,
            triagem_diaria: false,
            exigir_reproducao: true,
            exigir_prova_do_teste: true,
            prazo_ci_fila_min: 120,
            cuidar_issues: false,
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

    #[test]
    fn o_relatorio_conta_quem_ficou_de_fora() {
        let r = Relatorio {
            fora_da_fila: vec![(5, "ainda é rascunho".into())],
            bloqueados_na_revisao: vec![6],
            revisoes_puladas: vec![7],
            ..Default::default()
        };
        let texto = r.texto();
        for parte in ["#5", "ainda é rascunho", "bloqueou: #6", "#7"] {
            assert!(texto.contains(parte), "{parte}: {texto}");
        }
    }

    impl Repositorio for RepoFalso {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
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

    #[test]
    fn reversao_traz_o_bloco_olhar() {
        let mudados = vec![
            ".github/workflows/ci.yml".to_string(),
            "crates/a/src/lib.rs".to_string(),
        ];
        let corpo = corpo_da_reversao("#7", "abc123", Some(&mudados));
        assert!(
            crate::olhar::conferir(&corpo, &mudados, true).is_empty(),
            "{corpo}"
        );
        assert!(corpo.contains("ci.yml") && corpo.contains("#7"));
        let corpo = corpo_da_reversao("#9", "abc123", None);
        assert!(
            crate::olhar::conferir(&corpo, &[], true).is_empty(),
            "{corpo}"
        );
        assert!(corpo.contains("leia o diff inteiro"));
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

/// Fila em trem (F54: 54.13, 54.14, 54.11): a rodada inteira com uma forja falsa.
#[cfg(test)]
mod testes_trem {
    use super::*;
    use crate::estado::Sim;
    use crate::forja::ErroForja;
    use crate::modelo::{ArquivoMudado, Check, StatusArquivo};
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct ForjaFalsa {
        prs: Vec<Pr>,
        master: String,
        checks: HashMap<String, Vec<Check>>,
        logs: HashMap<u64, String>,
        entre: Option<Vec<String>>,
        arquivos: Vec<ArquivoMudado>,
        merges: Mutex<Vec<u64>>,
        comentarios: Mutex<Vec<(u64, String)>>,
        cancelados: Mutex<Vec<u64>>,
        repetidos: Mutex<Vec<u64>>,
        corpo: String,
        apagados: Mutex<Vec<String>>,
        abertos: Mutex<Vec<String>>,
        nao_abre: std::sync::atomic::AtomicBool,
        /// (sha, autor) do commit dos PRs; sem nada, é do dono.
        commit: Option<(String, String)>,
    }

    #[async_trait]
    impl Forja for ForjaFalsa {
        async fn corpo(&self, _n: u64) -> Result<Option<String>, ErroForja> {
            Ok(Some(self.corpo.clone()))
        }
        async fn prs_abertos(&self) -> Result<Vec<Pr>, ErroForja> {
            Ok(self.prs.clone())
        }
        async fn arquivos(&self, _n: u64) -> Result<Vec<ArquivoMudado>, ErroForja> {
            Ok(self.arquivos.clone())
        }
        async fn autores_commits(&self, _n: u64) -> Result<Vec<(String, String)>, ErroForja> {
            let dono = ("c1".to_string(), "dono".to_string());
            Ok(vec![self.commit.clone().unwrap_or(dono)])
        }
        async fn checks(&self, sha: &str) -> Result<Vec<Check>, ErroForja> {
            Ok(self.checks.get(sha).cloned().unwrap_or_default())
        }
        async fn log_check(&self, c: &Check) -> Result<Option<String>, ErroForja> {
            Ok(self.logs.get(&c.id).cloned())
        }
        async fn rodar_de_novo(&self, e: u64) -> Result<(), ErroForja> {
            self.repetidos.lock().unwrap().push(e);
            Ok(())
        }
        async fn cancelar(&self, e: u64) -> Result<(), ErroForja> {
            self.cancelados.lock().unwrap().push(e);
            Ok(())
        }
        async fn marcar_pronto(&self, _n: u64) -> Result<(), ErroForja> {
            Ok(())
        }
        async fn comentar(&self, n: u64, t: &str) -> Result<(), ErroForja> {
            self.comentarios.lock().unwrap().push((n, t.into()));
            Ok(())
        }
        async fn merge(&self, n: u64, _sha: &str, _t: &str) -> Result<String, ErroForja> {
            self.merges.lock().unwrap().push(n);
            Ok(format!("m{n}"))
        }
        async fn apagar_ramo(&self, r: &str) -> Result<(), ErroForja> {
            self.apagados.lock().unwrap().push(r.into());
            Ok(())
        }
        async fn abrir_pr(&self, _r: &str, t: &str, _c: &str, _d: bool) -> Result<u64, ErroForja> {
            if self.nao_abre.load(std::sync::atomic::Ordering::Relaxed) {
                return Err(ErroForja::Resposta("fora do ar".into()));
            }
            self.abertos.lock().unwrap().push(t.into());
            Ok(0)
        }
        async fn sha_principal(&self) -> Result<String, ErroForja> {
            Ok(self.master.clone())
        }
        async fn arquivos_entre(
            &self,
            _base: &str,
            _ponta: &str,
        ) -> Result<Option<Vec<String>>, ErroForja> {
            Ok(self.entre.clone())
        }
    }

    #[tokio::test]
    async fn medir_guarda_risco_fila_e_saida() {
        let p = Pr {
            numero: 7,
            titulo: "t".into(),
            ramo: "x".into(),
            base: "master".into(),
            sha: "a".into(),
            autor: "dono".into(),
            rascunho: false,
            de_fork: false,
            criado_em: "2026-12-01T00:00:00Z".into(),
        };
        let forja = ForjaFalsa {
            prs: vec![p.clone()],
            arquivos: vec![ArquivoMudado {
                caminho: ".github/workflows/ci.yml".into(),
                adicionadas: 1,
                removidas: 0,
                status: crate::modelo::StatusArquivo::Modificado,
            }],
            ..Default::default()
        };
        let mut estado = Estado::default();
        medir(
            &forja,
            &mut estado,
            std::slice::from_ref(&p),
            "2026-12-01T02:00:00Z",
        )
        .await;
        let m = &estado.medidas[&7];
        assert_eq!(m.risco, crate::auditavel::Risco::Alto);
        assert_eq!(m.pronto_em.as_deref(), Some("2026-12-01T02:00:00Z"));
        assert_eq!(m.rodadas, 1);
        // Sem comentários na forja falsa: o 1º comentário segue em aberto.
        assert_eq!(m.primeiro_comentario_em, None);
        medir(&forja, &mut estado, &[], "2026-12-01T05:00:00Z").await;
        assert_eq!(
            estado.medidas[&7].saiu_em.as_deref(),
            Some("2026-12-01T05:00:00Z")
        );
    }

    #[derive(Default)]
    struct AvisosFalsos(Mutex<Vec<String>>);

    #[async_trait]
    impl Avisos for AvisosFalsos {
        async fn avisar(&self, a: &Aviso) {
            self.0.lock().unwrap().push(a.texto.clone());
        }
    }

    /// Bancada verde que publica o trem de uma vez só.
    struct RepoTrem {
        publica: bool,
    }
    impl Bancada for RepoTrem {
        fn testar(&mut self, _p: &[Pr], _l: &[Pr]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }
    impl Repositorio for RepoTrem {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn publicar_trem(
            &self,
            _antes: &str,
            prs: &[Pr],
        ) -> Result<Option<Vec<(u64, String)>>, ErroGit> {
            let merges = prs.iter().map(|p| (p.numero, format!("t{}", p.numero)));
            Ok(self.publica.then(|| merges.collect()))
        }
    }

    /// Defeito 111: cada PR do trem entrava num envio próprio e abria um CI no master.
    #[tokio::test]
    async fn trem_entra_num_envio_so_e_sem_ele_vai_um_a_um() {
        for (publica, um_a_um) in [(true, vec![]), (false, vec![1, 2, 3, 4])] {
            let prs: Vec<Pr> = (1..=4)
                .map(|n| Pr {
                    numero: n,
                    ramo: format!("ramo-{n}"),
                    ..pr1(&format!("s{n}"))
                })
                .collect();
            let mut estado = Estado::default();
            let mut forja = ForjaFalsa {
                master: "m0".into(),
                prs: prs.clone(),
                ..Default::default()
            };
            for p in &prs {
                forja.checks.insert(
                    p.sha.clone(),
                    vec![check(p.numero, "Clippy", EstadoCheck::Verde)],
                );
                let sim = Sim {
                    numero: p.numero,
                    sha: p.sha.clone(),
                    canal: "cli".into(),
                    quando: String::new(),
                };
                estado.sims.insert(p.numero, sim);
            }
            let mut repo = RepoTrem { publica };
            let amb = Ambiente {
                forja: &forja,
                repo: &mut repo,
                avisos: &SemAvisos,
                investigador: &InvestigadorBasico,
                revisor: &SemRevisor,
                revisao: None,
            };
            let cfg = Config {
                max_prs_por_autor: 9,
                ..config()
            };
            let r = rodar(amb, &mut estado, &cfg, "2026-12-12T03:00:00Z").await;
            assert_eq!(r.mesclados, [1, 2, 3, 4], "{:?}", r.erros);
            assert_eq!(*forja.merges.lock().unwrap(), um_a_um);
            let sha = if publica { "t4" } else { "m4" };
            assert_eq!(estado.merges.last().unwrap().sha, sha);
            assert!(estado.sims.is_empty());
        }
    }

    /// Repositório verde que recusa o carimbo quando a lista tem um dos PRs de `recusa`.
    struct RepoCarimbo {
        recusa: Vec<u64>,
    }
    impl Bancada for RepoCarimbo {
        fn testar(&mut self, _p: &[Pr], _l: &[Pr]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }
    impl Repositorio for RepoCarimbo {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn commits_feitos(&self) -> BTreeSet<String> {
            BTreeSet::from(["da-fila".to_string()])
        }
        fn carimbar(
            &self,
            prs: &[(u64, String)],
        ) -> Result<Option<crate::carimbo::RamoDeCarimbo>, ErroGit> {
            if prs.iter().any(|(n, _)| self.recusa.contains(n)) {
                return Err(ErroGit::Falhou {
                    args: "publicar_ramo".into(),
                    saida: "fora dos prefixos que a concessão permite".into(),
                });
            }
            Ok(Some((crate::carimbo::ramo_do_carimbo("m0"), vec![])))
        }
    }

    async fn rodada_com_carimbo(
        f: &mut ForjaFalsa,
        estado: &mut Estado,
        recusa: &[u64],
        entra: Option<u64>,
    ) -> Relatorio {
        f.prs = entra
            .map(|numero| Pr {
                numero,
                titulo: format!("PR {numero}"),
                ramo: format!("ramo-{numero}"),
                ..pr1("p1")
            })
            .into_iter()
            .collect();
        if let Some(numero) = entra {
            let sim = Sim {
                numero,
                sha: "p1".into(),
                canal: "cli".into(),
                quando: String::new(),
            };
            estado.sims.insert(numero, sim);
        }
        let amb = Ambiente {
            forja: f,
            repo: &mut RepoCarimbo {
                recusa: recusa.to_vec(),
            },
            avisos: &SemAvisos,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: None,
        };
        let cfg = Config {
            carimbar_no_merge: true,
            ..config()
        };
        let r = rodar(amb, estado, &cfg, "2026-12-12T03:00:00Z").await;
        assert_eq!(r.mesclados, Vec::from_iter(entra), "{:?}", r.erros);
        r
    }

    /// Defeito 349: a fila recusava o próprio PR de registro. Vale o sha que ela anotou, e não
    /// o nome do autor, que qualquer um escreve.
    #[tokio::test]
    async fn commit_da_propria_fila_entra_e_o_imitado_nao() {
        for (sha, entra) in [("da-fila", true), ("de-outro", false)] {
            let mut f = base();
            f.prs[0].autor = "zylos-bot".into();
            f.commit = Some((sha.into(), "zylos (sem conta do GitHub)".into()));
            let amb = Ambiente {
                forja: &f,
                repo: &mut RepoCarimbo { recusa: vec![] },
                avisos: &SemAvisos,
                investigador: &InvestigadorBasico,
                revisor: &SemRevisor,
                revisao: None,
            };
            let r = rodar(
                amb,
                &mut Estado::default(),
                &config(),
                "2026-12-12T03:00:00Z",
            )
            .await;
            let de_fora = r
                .fora_da_fila
                .iter()
                .any(|(_, m)| m.contains("lista de autores"));
            assert_eq!(de_fora, !entra, "{sha}: {r:?}");
        }
    }

    /// Defeito 251: o PR cujo carimbo não saiu ficava para sempre fora do CHANGELOG.
    #[tokio::test]
    async fn carimbo_que_falhou_e_refeito_na_rodada_seguinte() {
        let mut f = base();
        let mut estado = Estado::default();
        let r = rodada_com_carimbo(&mut f, &mut estado, &[31], Some(31)).await;
        assert!(r.erros.iter().any(|e| e.contains("#31")), "{:?}", r.erros);
        assert!(f.abertos.lock().unwrap().is_empty());

        // Sem nada para juntar, a rodada seguinte refaz o carimbo, uma vez só.
        for _ in 0..2 {
            rodada_com_carimbo(&mut f, &mut estado, &[], None).await;
        }
        let um = ["carimbo: registro e CHANGELOG de #31"];
        assert_eq!(*f.abertos.lock().unwrap(), um);
        assert!(estado.sem_carimbo.is_empty());
    }

    #[tokio::test]
    async fn carimbo_atrasado_vai_com_o_novo_e_nao_o_segura() {
        for (recusa, titulo, sobra) in [
            (vec![], "#31, #32", vec![]),
            // O 31 nunca passa: o 32 sai sozinho e o 31 continua anotado.
            (vec![31], "#32", vec![31]),
        ] {
            let mut f = base();
            let mut estado = Estado::default();
            rodada_com_carimbo(&mut f, &mut estado, &[31], Some(31)).await;
            rodada_com_carimbo(&mut f, &mut estado, &recusa, Some(32)).await;
            let esperado = format!("carimbo: registro e CHANGELOG de {titulo}");
            assert_eq!(*f.abertos.lock().unwrap(), [esperado]);
            assert_eq!(Vec::from_iter(estado.sem_carimbo.into_keys()), sobra);
        }
    }

    #[tokio::test]
    async fn pr_de_carimbo_que_nao_abriu_apaga_o_ramo_e_tenta_de_novo() {
        let mut f = base();
        let mut estado = Estado::default();
        *f.nao_abre.get_mut() = true;
        rodada_com_carimbo(&mut f, &mut estado, &[], Some(31)).await;
        let ramo = crate::carimbo::ramo_do_carimbo("m0");
        assert!(f.apagados.lock().unwrap().contains(&ramo));
        assert!(estado.sem_carimbo.contains_key(&31));

        *f.nao_abre.get_mut() = false;
        rodada_com_carimbo(&mut f, &mut estado, &[], None).await;
        assert_eq!(f.abertos.lock().unwrap().len(), 1);
        assert!(estado.sem_carimbo.is_empty());
    }

    /// Só o último commit do trem tem CI: o resultado vale para todos, e o vermelho reverte tudo
    /// num PR só.
    #[tokio::test]
    async fn trem_e_conferido_pelo_ci_do_ultimo_commit() {
        for (estado_ci, reversoes) in [
            (EstadoCheck::Verde, vec![]),
            (EstadoCheck::Vermelho, vec![(1, 0), (2, 0)]),
        ] {
            let mut forja = ForjaFalsa {
                master: "t2".into(),
                ..Default::default()
            };
            forja
                .checks
                .insert("t2".into(), vec![check(9, "Testes", estado_ci)]);
            forja.logs.insert(
                9,
                "test x ... FAILED\ntest result: FAILED. 3 passed; 1 failed".into(),
            );
            let entrou = |n: u64| MergeFeito {
                numero: n,
                sha: format!("t{n}"),
                quando: String::new(),
                conferido: false,
                commit_do_ci: Some("t2".into()),
                ramo_a_apagar: None,
            };
            let mut estado = Estado {
                merges: vec![entrou(1), entrou(2)],
                ..Default::default()
            };
            let mut r = Relatorio::default();
            for _ in 0..2 {
                conferir_master(
                    &forja,
                    &mut RepoTrem { publica: true },
                    &mut estado,
                    &config(),
                    &mut r,
                )
                .await;
            }
            assert_eq!(r.reversoes, reversoes, "{r:?}");
            assert!(estado.merges.iter().all(|m| m.conferido));
        }
    }

    struct RepoVerde;
    impl Bancada for RepoVerde {
        fn testar(&mut self, _p: &[Pr], _l: &[Pr]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }
    impl Repositorio for RepoVerde {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(String::new())
        }
    }

    fn check(id: u64, nome: &str, estado: EstadoCheck) -> Check {
        Check {
            id,
            nome: nome.into(),
            estado,
            execucao: Some(100 + id),
        }
    }

    fn pr1(sha: &str) -> Pr {
        Pr {
            numero: 1,
            titulo: "PR 1".into(),
            ramo: "ramo-1".into(),
            base: "master".into(),
            sha: sha.into(),
            autor: "dono".into(),
            rascunho: false,
            de_fork: false,
            criado_em: "2026-12-12T00:00:00Z".into(),
        }
    }

    fn config() -> Config {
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
            revisao_codigo: None,
            checks_de_teste: padrao_checks_teste(),
            arquivos_carimbo: padrao_carimbo(),
            carimbar_no_merge: false,
            triagem_diaria: false,
            exigir_reproducao: true,
            exigir_prova_do_teste: true,
            prazo_ci_fila_min: 120,
            cuidar_issues: false,
        }
    }

    fn com_sim(sha: &str) -> Estado {
        let mut e = Estado::default();
        e.sims.insert(
            1,
            Sim {
                numero: 1,
                sha: sha.into(),
                canal: "cli".into(),
                quando: String::new(),
            },
        );
        e
    }

    async fn rodada(f: &ForjaFalsa, estado: &mut Estado, av: &AvisosFalsos) -> Relatorio {
        rodada_em(f, estado, av, "2026-12-12T03:00:00Z").await
    }

    async fn rodada_em(
        f: &ForjaFalsa,
        estado: &mut Estado,
        av: &AvisosFalsos,
        agora: &str,
    ) -> Relatorio {
        let mut repo = RepoVerde;
        let amb = Ambiente {
            forja: f,
            repo: &mut repo,
            avisos: av,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: None,
        };
        rodar(amb, estado, &config(), agora).await
    }

    fn base() -> ForjaFalsa {
        let mut f = ForjaFalsa {
            prs: vec![pr1("p1")],
            master: "m0".into(),
            ..Default::default()
        };
        f.checks
            .insert("m0".into(), vec![check(1, "Testes", EstadoCheck::Verde)]);
        f.checks
            .insert("p1".into(), vec![check(2, "Testes", EstadoCheck::Verde)]);
        f.logs
            .insert(1, "test result: ok. 12 passed; 0 failed".into());
        f.logs
            .insert(2, "test result: ok. 7 passed; 0 failed".into());
        f
    }

    /// 42.17: quem edita o registro compartilhado direto recebe o aviso da fila, uma vez só.
    #[tokio::test]
    async fn editar_o_trackrecord_direto_recebe_o_aviso_da_fila() {
        let mut f = base();
        let n = f.prs[0].numero;
        f.arquivos = vec![ArquivoMudado {
            caminho: crate::licoes::REGISTRO_COMPARTILHADO.into(),
            status: StatusArquivo::Modificado,
            adicionadas: 1,
            removidas: 0,
        }];
        let (mut e, av) = (Estado::default(), AvisosFalsos::default());
        let certo = format!("docs/trackrecord.d/{n}.md");
        let r = rodada(&f, &mut e, &av).await;
        assert!(
            r.avisos.iter().any(|a| a.contains(&certo)),
            "{:?}",
            r.avisos
        );
        let r = rodada(&f, &mut e, &av).await;
        assert!(
            !r.avisos.iter().any(|a| a.contains(&certo)),
            "{:?}",
            r.avisos
        );
    }

    /// Repositório verde que devolve um diff fixo para a revisão e o anti-eco.
    struct RepoComDiff(String);
    impl Bancada for RepoComDiff {
        fn testar(&mut self, _p: &[Pr], _l: &[Pr]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }
    impl Repositorio for RepoComDiff {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn contexto_revisao(&self, _pr: &Pr) -> Option<(String, String, String)> {
            Some(("b".into(), "mb".into(), self.0.clone()))
        }
    }

    /// Três modelos que aprovam; o terceiro só existe com `terceiro`, e responde o que ele diz.
    struct TresRevisores {
        terceiro: Option<&'static str>,
    }

    #[async_trait]
    impl revisao::Revisor for TresRevisores {
        fn modelo(&self, papel: revisao::Papel) -> String {
            match papel {
                revisao::Papel::Autor => "gpt-6-astra".into(),
                revisao::Papel::Auditor => "claude-opus-5-6".into(),
                revisao::Papel::Terceiro => "z-ai/glm-5.3".into(),
            }
        }
        fn tem_terceiro(&self) -> bool {
            self.terceiro.is_some()
        }
        fn custo_estimado(&self, _papel: revisao::Papel) -> f64 {
            0.0
        }
        async fn parecer(
            &self,
            papel: revisao::Papel,
            _pedido: &PedidoRevisao,
        ) -> (revisao::Parecer, f64) {
            let achados = match papel {
                revisao::Papel::Terceiro => self.terceiro.unwrap_or_default(),
                _ => "",
            };
            let resposta = format!(r#"{{"revisado":true,"achados":[{achados}]}}"#);
            let leitura = crate::achados::ler_resposta(&resposta, crate::achados::Fim::Completo);
            let parecer = revisao::Parecer::de_leitura(papel, self.modelo(papel), leitura);
            (parecer, 0.0)
        }
    }

    /// Repositório que tem o documento de conceitos: commits escritos por `modelo`, e `vazou` é o
    /// que a conferência de segredos acha.
    struct RepoComRegras {
        modelo: &'static str,
        vazou: &'static str,
    }
    impl Bancada for RepoComRegras {
        fn testar(&mut self, _p: &[Pr], _l: &[Pr]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }
    impl Repositorio for RepoComRegras {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn contexto_revisao(&self, _pr: &Pr) -> Option<(String, String, String)> {
            Some(("b".into(), "mb".into(), "+x\n".into()))
        }
        fn ler_no_commit(&self, _sha: &str, caminho: &str) -> Option<String> {
            (caminho == conformidade::DOCUMENTO).then(|| "regras".into())
        }
        fn mensagens(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(format!("muda x\n\nExecucao: 1\nModelo: {}\n", self.modelo))
        }
        fn vazamentos(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(self.vazou.into())
        }
    }

    const LIMPO: RepoComRegras = RepoComRegras {
        modelo: "deepseek-ai/DeepSeek-V4.1",
        vazou: "",
    };

    /// PR de bot em ordem: bloco "o que olhar" no corpo e registro no diff.
    fn forja_de_bot() -> ForjaFalsa {
        let mut f = base();
        f.prs[0].autor = "zylos-bot".into();
        f.corpo = crate::olhar::gerar(&[]);
        f.arquivos = vec![
            ArquivoMudado {
                caminho: "docs/trackrecord.d/1.md".into(),
                adicionadas: 1,
                removidas: 0,
                status: StatusArquivo::Adicionado,
            },
            ArquivoMudado {
                caminho: "src/a.rs".into(),
                adicionadas: 1,
                removidas: 0,
                status: StatusArquivo::Modificado,
            },
        ];
        f
    }

    async fn rodada_com_regras(
        f: &ForjaFalsa,
        mut repo: RepoComRegras,
        rev: Option<&dyn revisao::Revisor>,
        estado: &mut Estado,
    ) -> Relatorio {
        let mut cfg = config();
        cfg.regras = vec![RegraAutoMerge {
            nome: "tudo".into(),
            caminhos: vec!["**".into()],
            max_linhas: None,
            origens: vec![],
            aprovada_em: "2026-12-01".into(),
        }];
        let amb = Ambiente {
            forja: f,
            repo: &mut repo,
            avisos: &AvisosFalsos::default(),
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: rev,
        };
        rodar(amb, estado, &cfg, "2026-12-13T03:00:00Z").await
    }

    #[tokio::test]
    async fn pr_de_bot_com_segredo_ou_sem_registro_fica_fora_mesmo_com_o_sim() {
        let revisores = TresRevisores { terceiro: None };
        let com_chave = RepoComRegras {
            vazou: "a.md:1 segredo ghp_***",
            ..LIMPO
        };
        let r = rodada_com_regras(
            &forja_de_bot(),
            com_chave,
            Some(&revisores),
            &mut com_sim("p1"),
        )
        .await;
        assert!(r.mesclados.is_empty());
        assert!(r.fora_da_fila[0].1.contains("a.md:1 segredo"), "{r:?}");

        let mut sem_registro = forja_de_bot();
        sem_registro.arquivos.remove(0);
        let r = rodada_com_regras(&sem_registro, LIMPO, Some(&revisores), &mut com_sim("p1")).await;
        assert!(r.mesclados.is_empty());
        assert!(r.fora_da_fila[0].1.contains("docs/trackrecord.d/"), "{r:?}");

        // Com o login da pessoa e outro nome de ramo, a marca nos commits diz que é de bot.
        sem_registro.prs[0].autor = "dono".into();
        let r = rodada_com_regras(&sem_registro, LIMPO, Some(&revisores), &mut com_sim("p1")).await;
        assert!(r.fora_da_fila[0].1.contains("docs/trackrecord.d/"), "{r:?}");
    }

    /// O que o bot deixou marcado no corpo do PR (como o simplificador que falhou) pede o sim.
    #[tokio::test]
    async fn marca_no_corpo_do_pr_pede_o_sim() {
        let revisores = TresRevisores { terceiro: None };
        let mut f = forja_de_bot();
        f.corpo += &conformidade::marcar_pede_sim(&["o simplificador falhou".into()]);
        let r = rodada_com_regras(&f, LIMPO, Some(&revisores), &mut Estado::default()).await;
        assert!(r.mesclados.is_empty(), "{r:?}");
        assert!(
            r.esperando_sim[0].1[0].contains("simplificador falhou"),
            "{r:?}"
        );
    }

    /// A exceção de fase segura, sozinha, um PR que sem ela entra por regra (o de
    /// `pr_de_bot_so_entra_revisado_por_outro_modelo`).
    #[tokio::test]
    async fn excecao_de_fase_segura_sozinha_o_pr_que_entraria_por_regra() {
        let revisores = TresRevisores { terceiro: None };
        let mut f = forja_de_bot();
        f.arquivos.push(ArquivoMudado {
            caminho: "docs/deriva/trackrecord-base.txt".into(),
            adicionadas: 1,
            removidas: 0,
            status: StatusArquivo::Modificado,
        });
        let r = rodada_com_regras(&f, LIMPO, Some(&revisores), &mut Estado::default()).await;
        assert!(r.mesclados.is_empty(), "{r:?}");
        let motivos = &r.esperando_sim[0].1;
        assert_eq!(motivos.len(), 1, "{r:?}");
        assert!(motivos[0].contains("só fecha fase com auditoria"), "{r:?}");
    }

    /// Um PR barrado por falta de registro já conta: a mesma conversa não abre outro sem o sim.
    #[tokio::test]
    async fn segundo_pr_da_mesma_conversa_pede_o_sim() {
        let revisores = TresRevisores { terceiro: None };
        let mut estado = Estado::default();
        let mut barrado = forja_de_bot();
        barrado.arquivos.remove(0);
        barrado.prs[0].numero = 7;
        let r = rodada_com_regras(&barrado, LIMPO, Some(&revisores), &mut estado).await;
        assert_eq!(r.fora_da_fila[0].0, 7, "{r:?}");

        let r = rodada_com_regras(&forja_de_bot(), LIMPO, Some(&revisores), &mut estado).await;
        assert!(r.mesclados.is_empty(), "{r:?}");
        assert!(r.esperando_sim[0].1[0].contains("PR #7"), "{r:?}");
    }

    #[tokio::test]
    async fn pr_de_bot_so_entra_revisado_por_outro_modelo() {
        let revisores = TresRevisores { terceiro: None };
        let r = rodada_com_regras(
            &forja_de_bot(),
            LIMPO,
            Some(&revisores),
            &mut Estado::default(),
        )
        .await;
        assert_eq!(r.mesclados, [1], "{r:?}");

        // O modelo que escreveu não revisa o próprio trabalho.
        let mesmo = RepoComRegras {
            modelo: "claude-opus-5-6[1m]",
            ..LIMPO
        };
        let r = rodada_com_regras(
            &forja_de_bot(),
            mesmo,
            Some(&revisores),
            &mut Estado::default(),
        )
        .await;
        assert_eq!(r.bloqueados_na_revisao, [1], "{r:?}");

        // Sem saber quem escreveu, a revisão limpa não basta.
        let anonimo = RepoComRegras {
            modelo: "",
            ..LIMPO
        };
        let r = rodada_com_regras(
            &forja_de_bot(),
            anonimo,
            Some(&revisores),
            &mut Estado::default(),
        )
        .await;
        assert!(
            r.esperando_sim[0].1[0].contains("que modelo escreveu"),
            "{r:?}"
        );
    }

    /// Sem revisor configurado nada entra por regra, e o sim dado antes de a pessoa saber disso
    /// não vale; o que ela dá depois do pedido vale.
    #[tokio::test]
    async fn sem_revisor_o_sim_so_vale_depois_de_a_pessoa_saber() {
        let mut estado = com_sim("p1");
        let r = rodada_com_regras(&forja_de_bot(), LIMPO, None, &mut estado).await;
        assert!(r.mesclados.is_empty());
        assert!(
            r.esperando_sim[0].1[0].contains("nenhum outro modelo revisou"),
            "{r:?}"
        );

        estado.sims = com_sim("p1").sims;
        let r = rodada_com_regras(&forja_de_bot(), LIMPO, None, &mut estado).await;
        assert_eq!(r.mesclados, [1], "{r:?}");
    }

    /// D.10 (defeito 106): o rascunho de melhoria do zylos espera três revisões limpas ou o sim.
    #[tokio::test]
    async fn rascunho_de_melhoria_so_sai_com_tres_revisoes_limpas_ou_o_sim() {
        let rodada = |corpo: &'static str, terceiro: Option<&'static str>, sim: bool| async move {
            let mut forja = base();
            forja.prs[0].rascunho = true;
            forja.prs[0].autor = "zylos-bot".into();
            forja.corpo = corpo.into();
            let mut estado = Estado::default();
            if sim {
                estado.sims.insert(
                    1,
                    crate::estado::Sim {
                        numero: 1,
                        canal: "cli".into(),
                        sha: "p1".into(),
                        quando: "2026-12-13T02:00:00Z".into(),
                    },
                );
            }
            let amb = Ambiente {
                forja: &forja,
                repo: &mut RepoComDiff("+x\n".into()),
                avisos: &AvisosFalsos::default(),
                investigador: &InvestigadorBasico,
                revisor: &SemRevisor,
                revisao: Some(&TresRevisores { terceiro }),
            };
            let r = rodar(amb, &mut estado, &config(), "2026-12-13T03:00:00Z").await;
            let motivo = r.fora_da_fila.first().map(|f| f.1.clone());
            (r.marcados_prontos, motivo.unwrap_or_default())
        };
        const MELHORIA: &str = "Conserta o relógio.\n\nMelhoria: abc123";
        const ERRO: &str = r#"{"gravidade":"maior","texto":"apaga o arquivo errado"}"#;
        assert_eq!(rodada(MELHORIA, Some(""), false).await.0, [1]);
        let (prontos, motivo) = rodada(MELHORIA, None, false).await;
        assert!(
            prontos.is_empty() && motivo.contains("modelo_terceiro"),
            "{motivo}"
        );
        let (prontos, motivo) = rodada(MELHORIA, Some(ERRO), false).await;
        assert!(
            prontos.is_empty() && motivo.contains("apontou problema"),
            "{motivo}"
        );
        assert_eq!(rodada(MELHORIA, Some(ERRO), true).await.0, [1]);
        assert_eq!(rodada("Outro PR do zylos.", None, false).await.0, [1]);
    }

    /// Aprova cada PR sozinho e dá `resposta` na revisão de lote (número 0), que conta.
    struct RevisorDeLote {
        resposta: String,
        lotes: Mutex<u32>,
    }

    #[async_trait]
    impl revisao::Revisor for RevisorDeLote {
        fn modelo(&self, papel: revisao::Papel) -> String {
            match papel {
                revisao::Papel::Autor => "gpt-6-astra".into(),
                revisao::Papel::Auditor => "claude-opus-5-6".into(),
                revisao::Papel::Terceiro => "z-ai/glm-5.3".into(),
            }
        }
        fn custo_estimado(&self, _papel: revisao::Papel) -> f64 {
            0.0
        }
        async fn parecer(
            &self,
            papel: revisao::Papel,
            pedido: &PedidoRevisao,
        ) -> (revisao::Parecer, f64) {
            let mut resposta = r#"{"revisado":true,"achados":[]}"#;
            if pedido.numero == 0 {
                *self.lotes.lock().unwrap() += 1;
                resposta = &self.resposta;
            }
            let leitura = crate::achados::ler_resposta(resposta, crate::achados::Fim::Completo);
            let parecer = revisao::Parecer::de_leitura(papel, self.modelo(papel), leitura);
            (parecer, 0.0)
        }
    }

    /// Dois PRs que entram por regra e mexem no mesmo `arquivo`; na revisão do lote, os dois
    /// modelos apontam `evidencia` nele.
    struct CasoDeLote {
        forja: ForjaFalsa,
        revisor: RevisorDeLote,
        avisos: AvisosFalsos,
        estado: Estado,
    }

    impl CasoDeLote {
        fn novo(arquivo: &str, evidencia: &str) -> Self {
            let mut forja = base();
            forja.prs.push(Pr {
                numero: 2,
                ramo: "ramo-2".into(),
                criado_em: "2026-12-12T01:00:00Z".into(),
                ..pr1("p2")
            });
            forja
                .checks
                .insert("p2".into(), vec![check(3, "Testes", EstadoCheck::Verde)]);
            forja
                .logs
                .insert(3, "test result: ok. 7 passed; 0 failed".into());
            forja.arquivos = vec![ArquivoMudado {
                caminho: arquivo.into(),
                adicionadas: 1,
                removidas: 0,
                status: crate::modelo::StatusArquivo::Modificado,
            }];
            let achado = format!(
                r#"{{"gravidade":"maior","arquivo":"{arquivo}","linha":1,"evidencia":"{evidencia}","texto":"os dois criam a mesma função"}}"#
            );
            Self {
                forja,
                revisor: RevisorDeLote {
                    resposta: format!(r#"{{"revisado":true,"achados":[{achado}]}}"#),
                    lotes: Mutex::new(0),
                },
                avisos: AvisosFalsos::default(),
                estado: Estado::default(),
            }
        }

        async fn rodar(&mut self) -> Relatorio {
            let caminho = &self.forja.arquivos[0].caminho;
            let mut repo = RepoComDiff(format!(
                "diff --git a/{caminho} b/{caminho}\n@@ -0,0 +1 @@\n+fn nova() {{}}\n"
            ));
            let mut cfg = config();
            cfg.regras = vec![RegraAutoMerge {
                nome: "tudo".into(),
                caminhos: vec!["**".into()],
                max_linhas: None,
                origens: vec![],
                aprovada_em: "2026-12-13".into(),
            }];
            let amb = Ambiente {
                forja: &self.forja,
                repo: &mut repo,
                avisos: &self.avisos,
                investigador: &InvestigadorBasico,
                revisor: &SemRevisor,
                revisao: Some(&self.revisor),
            };
            rodar(amb, &mut self.estado, &cfg, "2026-12-13T03:00:00Z").await
        }

        fn mesclados(&self) -> Vec<u64> {
            self.forja.merges.lock().unwrap().clone()
        }
    }

    #[tokio::test]
    async fn prs_que_quebram_juntos_nao_entram_juntos() {
        let mut caso = CasoDeLote::novo("src/lib.rs", "fn nova() {}");
        let r = caso.rodar().await;
        assert_eq!(caso.mesclados(), [1], "{r:?}");
        assert!(r.fora_da_fila.iter().any(|(n, _)| *n == 2), "{r:?}");
        let comentarios = caso.forja.comentarios.lock().unwrap().clone();
        for numero in [1, 2] {
            assert!(
                comentarios
                    .iter()
                    .any(|(n, t)| *n == numero && t.contains("os dois criam a mesma função")),
                "{comentarios:?}"
            );
        }
        assert_eq!(*caso.revisor.lotes.lock().unwrap(), 2);
        // Mesmo commit: o segundo continua de fora e nada é revisado de novo.
        caso.forja.prs.remove(0);
        let r = caso.rodar().await;
        assert_eq!(caso.mesclados(), [1], "{r:?}");
        assert_eq!(*caso.revisor.lotes.lock().unwrap(), 2);
    }

    #[tokio::test]
    async fn achado_do_lote_sem_evidencia_no_codigo_nao_segura_ninguem() {
        let mut caso = CasoDeLote::novo("src/lib.rs", "fn inventada() {}");
        let r = caso.rodar().await;
        assert_eq!(caso.mesclados(), [1, 2], "{r:?}");
        assert_eq!(*caso.revisor.lotes.lock().unwrap(), 2);
    }

    #[tokio::test]
    async fn lote_sem_codigo_em_comum_nao_gasta_revisao() {
        let mut caso = CasoDeLote::novo("CHANGELOG.md", "fn nova() {}");
        let r = caso.rodar().await;
        assert_eq!(caso.mesclados(), [1, 2], "{r:?}");
        assert_eq!(*caso.revisor.lotes.lock().unwrap(), 0);
    }

    async fn rodada_de_bot(diff: &str) -> Relatorio {
        let mut f = base();
        f.prs[0].autor = "zylos-bot".into();
        f.prs[0].ramo = "zylos/codigo/conserto".into();
        f.arquivos = vec![ArquivoMudado {
            caminho: "src/lib.rs".into(),
            adicionadas: 1,
            removidas: 1,
            status: crate::modelo::StatusArquivo::Modificado,
        }];
        let mut cfg = config();
        cfg.regras = vec![RegraAutoMerge {
            nome: "código pequeno".into(),
            caminhos: vec!["src/**".into()],
            max_linhas: None,
            origens: vec![],
            aprovada_em: "2026-12-13".into(),
        }];
        let mut repo = RepoComDiff(diff.into());
        let amb = Ambiente {
            forja: &f,
            repo: &mut repo,
            avisos: &AvisosFalsos::default(),
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: None,
        };
        rodar(amb, &mut Estado::default(), &cfg, "2026-12-13T03:00:00Z").await
    }

    #[tokio::test]
    async fn pr_de_bot_que_afrouxa_teste_pede_o_sim() {
        let tira = "diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1 +1 @@\n-    assert_eq!(soma(2, 2), 4);\n+    let _ = soma(2, 2);\n";
        let r = rodada_de_bot(tira).await;
        assert!(r.mesclados.is_empty(), "{r:?}");
        let (n, motivos) = &r.esperando_sim[0];
        assert_eq!(*n, 1);
        assert!(
            motivos[0].contains("afrouxa teste escrito por bot"),
            "{motivos:?}"
        );
        // O mesmo PR apertando o teste entra pela regra.
        let aperta = "diff --git a/src/lib.rs b/src/lib.rs\n--- a/src/lib.rs\n+++ b/src/lib.rs\n@@ -1 +1,2 @@\n+    assert_eq!(soma(2, 3), 5);\n";
        let r = rodada_de_bot(aperta).await;
        assert_eq!(r.mesclados, vec![1], "{r:?}");
    }

    #[tokio::test]
    async fn caminho_feliz_entra() {
        let f = base();
        let mut e = com_sim("p1");
        // Defeito 108: o #1 entra nesta rodada e o #9 já não está aberto.
        e.vigiar(1, "2027-01-01T00:00:00Z", true);
        e.vigiar(9, "2027-01-01T00:00:00Z", false);
        let r = rodada(&f, &mut e, &AvisosFalsos::default()).await;
        assert_eq!(r.mesclados, vec![1]);
        assert!(r.congelada.is_none());
        assert!(e.vigias.is_empty(), "{:?}", e.vigias);
        // Defeito 109: o que entrou não pede mais atenção no painel.
        let mut medida = e.medidas[&1].clone();
        medida.risco = crate::auditavel::Risco::Alto;
        assert!(crate::auditavel::avisos(&[(1, medida)].into(), "2026-12-13T03:00:00Z").is_empty());
    }

    #[test]
    fn corpo_do_carimbo_traz_plano_hash_e_risco() {
        let arquivos = [("CHANGELOG.md".to_string(), "novo".to_string())];
        let corpo = corpo_do_carimbo(&[7, 8], &arquivos);
        let bloco = crate::auditavel::ler(&corpo).expect("bloco completo");
        assert_eq!(bloco.plano, "carimbo: registro e CHANGELOG de #7, #8");
        assert_eq!(bloco.hash, crate::auditavel::hash_evidencia(&arquivos));
    }

    /// Repositório verde que devolve a reprodução gravada (54.16) e a prova do teste (85.7).
    struct RepoComReproducao(Option<String>, Prova, std::cell::Cell<u32>);
    impl Bancada for RepoComReproducao {
        fn testar(&mut self, _p: &[Pr], _l: &[Pr]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }
    impl Repositorio for RepoComReproducao {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn ler_no_commit(&self, _sha: &str, caminho: &str) -> Option<String> {
            (caminho == ".zylos/reproducao/fix-pid.json")
                .then(|| self.0.clone())
                .flatten()
        }
        fn provar_teste(&self, _pr: &Pr) -> Prova {
            self.2.set(self.2.get() + 1);
            self.1.clone()
        }
    }

    #[tokio::test]
    async fn conserto_do_zylos_sem_as_quatro_rodadas_fica_fora_da_fila() {
        let mut f = base();
        f.prs[0].autor = "zylos-bot".into();
        f.prs[0].ramo = "fix/pid".into();
        let quatro = r#"{"antes":[{"comando":"c","codigo":1},{"comando":"c","codigo":1}],
                         "depois":[{"comando":"c","codigo":0},{"comando":"c","codigo":0}]}"#;
        for (registro, barra) in [(None, true), (Some(quatro.to_string()), false)] {
            let provado = Prova::Provado { testes: vec![] };
            let mut repo = RepoComReproducao(registro, provado, Default::default());
            let amb = Ambiente {
                forja: &f,
                repo: &mut repo,
                avisos: &AvisosFalsos::default(),
                investigador: &InvestigadorBasico,
                revisor: &SemRevisor,
                revisao: None,
            };
            let r = rodar(amb, &mut com_sim("p1"), &config(), "2026-12-12T03:00:00Z").await;
            let barrado = r.ci_vermelho.iter().any(|(_, m)| m.contains("54.16"));
            assert_eq!(barrado, barra, "{r:?}");
        }
    }

    #[tokio::test]
    async fn conserto_so_entra_com_a_prova_de_que_o_teste_pega_o_defeito() {
        let quatro = r#"{"antes":[{"comando":"c","codigo":1},{"comando":"c","codigo":1}],
                         "depois":[{"comando":"c","codigo":0},{"comando":"c","codigo":0}]}"#;
        let m = || String::from("motivo");
        // (prova, entra na fila, quantas vezes roda em duas rodadas no mesmo dia e uma no outro)
        let casos = [
            (Prova::Provado { testes: vec![] }, true, 1),
            (Prova::Recusado { motivo: m() }, false, 1),
            (Prova::NaoRodou { motivo: m() }, false, 2),
        ];
        for (prova, entra, vezes) in casos {
            let mut f = base();
            f.prs[0].autor = "zylos-bot".into();
            f.prs[0].ramo = "fix/pid".into();
            let mut repo = RepoComReproducao(Some(quatro.into()), prova, Default::default());
            // Sem o sim, um PR provado fica aberto e volta a cada rodada.
            let mut e = Estado::default();
            for agora in [
                "2026-12-12T03:00:00Z",
                "2026-12-12T04:00:00Z",
                "2026-12-13T03:00:00Z",
            ] {
                let amb = Ambiente {
                    forja: &f,
                    repo: &mut repo,
                    avisos: &AvisosFalsos::default(),
                    investigador: &InvestigadorBasico,
                    revisor: &SemRevisor,
                    revisao: None,
                };
                let r = rodar(amb, &mut e, &config(), agora).await;
                let barrado = r.ci_vermelho.iter().any(|(_, m)| m.contains("85.7"));
                assert_eq!(barrado, !entra, "{r:?}");
            }
            assert_eq!(repo.2.get(), vezes);
        }
    }

    #[tokio::test]
    async fn verde_com_zero_testes_bloqueia_com_zero_run() {
        let mut f = base();
        f.logs.insert(
            2,
            "test result: ok. 0 passed; 0 failed; 0 ignored; 5 filtered out".into(),
        );
        let mut e = com_sim("p1");
        let r = rodada(&f, &mut e, &AvisosFalsos::default()).await;
        assert!(r.mesclados.is_empty());
        assert!(r.ci_vermelho[0].1.contains("ZERO-RUN"));
        assert_eq!(f.comentarios.lock().unwrap().len(), 1);
        // A segunda rodada não comenta de novo nem relê o log como novo.
        let r = rodada(&f, &mut e, &AvisosFalsos::default()).await;
        assert!(r.mesclados.is_empty());
        assert_eq!(f.comentarios.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn tentativa_nova_vermelha_veta_verde_antigo() {
        let mut f = base();
        f.checks.insert(
            "p1".into(),
            crate::modelo::mais_recentes(vec![
                check(2, "Testes", EstadoCheck::Verde),
                check(3, "Testes", EstadoCheck::Vermelho),
            ]),
        );
        f.logs.insert(3, "error[E0308]: mismatched types".into());
        let mut e = com_sim("p1");
        let r = rodada(&f, &mut e, &AvisosFalsos::default()).await;
        assert!(r.mesclados.is_empty());
        assert_eq!(r.ci_vermelho.len(), 1);
    }

    #[tokio::test]
    async fn falha_do_ambiente_nao_culpa_o_pr() {
        let mut f = base();
        f.checks
            .insert("p1".into(), vec![check(2, "Testes", EstadoCheck::Vermelho)]);
        f.logs
            .insert(2, "No space left on device (os error 28)".into());
        let mut e = com_sim("p1");
        let av = AvisosFalsos::default();
        let r = rodada(&f, &mut e, &av).await;
        assert!(r.mesclados.is_empty());
        assert!(r.ci_vermelho.is_empty());
        assert_eq!(r.ambiente.len(), 1);
        assert!(f.comentarios.lock().unwrap().is_empty());
        assert_eq!(av.0.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn master_vermelho_congela_e_volta() {
        let mut f = base();
        f.checks
            .insert("m0".into(), vec![check(1, "Testes", EstadoCheck::Vermelho)]);
        f.logs
            .insert(1, "test result: FAILED. 3 passed; 1 failed".into());
        let mut e = com_sim("p1");
        let av = AvisosFalsos::default();
        let r = rodada(&f, &mut e, &av).await;
        assert!(r.congelada.is_some());
        assert!(r.mesclados.is_empty());
        assert_eq!(r.adiados, vec![1]);
        assert!(r.texto().contains("Fila congelada"));
        // Segunda rodada vermelha: não repete o aviso.
        rodada(&f, &mut e, &av).await;
        assert_eq!(av.0.lock().unwrap().len(), 1);
        // Master consertado (commit novo e verde): descongela, avisa e o PR entra.
        f.master = "m1".into();
        f.checks
            .insert("m1".into(), vec![check(4, "Testes", EstadoCheck::Verde)]);
        let r = rodada(&f, &mut e, &av).await;
        assert!(r.congelada.is_none());
        assert_eq!(r.mesclados, vec![1]);
        assert!(e.congelada.is_none());
        assert!(av.0.lock().unwrap()[1].contains("voltou ao verde"));
    }

    #[tokio::test]
    async fn master_vermelho_passageiro_nao_congela() {
        let mut f = base();
        f.checks.insert(
            "m0".into(),
            vec![check(1, "Testes", EstadoCheck::Cancelado)],
        );
        let mut e = com_sim("p1");
        let r = rodada(&f, &mut e, &AvisosFalsos::default()).await;
        assert!(r.congelada.is_none());
    }

    #[tokio::test]
    async fn so_changelog_reaproveita_o_verde() {
        let mut f = base();
        let av = AvisosFalsos::default();
        // Rodada 1: p1 verde, sem sim ainda → fica esperando o sim, mas o verde é lembrado.
        let mut e = Estado::default();
        rodada(&f, &mut e, &av).await;
        assert_eq!(e.verdes.get(&1).map(String::as_str), Some("p1"));
        // Push novo (p2) só no CHANGELOG, CI ainda rodando.
        f.prs = vec![pr1("p2")];
        f.checks
            .insert("p2".into(), vec![check(5, "Testes", EstadoCheck::Rodando)]);
        f.entre = Some(vec![
            "CHANGELOG.md".into(),
            "docs/trackrecord.d/1.md".into(),
        ]);
        e.sims.insert(
            1,
            Sim {
                numero: 1,
                sha: "p2".into(),
                canal: "cli".into(),
                quando: String::new(),
            },
        );
        let r = rodada(&f, &mut e, &av).await;
        assert_eq!(r.verde_reusado, vec![1]);
        assert_eq!(r.mesclados, vec![1]);
    }

    #[tokio::test]
    async fn ci_na_fila_cancela_repete_e_avisa() {
        let mut f = base();
        f.checks
            .insert("p1".into(), vec![check(2, "Testes", EstadoCheck::NaFila)]);
        let mut e = com_sim("p1");
        let av = AvisosFalsos::default();
        let r = rodada_em(&f, &mut e, &av, "2026-12-12T03:00:00Z").await;
        assert!(r.ci_vermelho.is_empty());
        assert!(r.mesclados.is_empty());
        assert!(f.cancelados.lock().unwrap().is_empty());
        let r = rodada_em(&f, &mut e, &av, "2026-12-12T05:01:00Z").await;
        assert!(r.ci_vermelho.is_empty());
        assert_eq!(*f.cancelados.lock().unwrap(), vec![102]);
        assert_eq!(r.ci_parado.len(), 1);
        // Check cancelado: repete uma vez.
        f.checks.insert(
            "p1".into(),
            vec![check(2, "Testes", EstadoCheck::Cancelado)],
        );
        let r = rodada_em(&f, &mut e, &av, "2026-12-12T05:06:00Z").await;
        assert!(r.ci_vermelho.is_empty());
        assert_eq!(*f.repetidos.lock().unwrap(), vec![102]);
        // Check novo (id maior, mesma execução) na fila: não cancela de novo.
        let novo = Check {
            execucao: Some(102),
            ..check(3, "Testes", EstadoCheck::NaFila)
        };
        f.checks.insert("p1".into(), vec![novo]);
        let r = rodada_em(&f, &mut e, &av, "2026-12-12T05:10:00Z").await;
        assert!(r.ci_vermelho.is_empty());
        assert_eq!(*f.cancelados.lock().unwrap(), vec![102]);
        // Vencido de novo: avisa.
        let r = rodada_em(&f, &mut e, &av, "2026-12-12T07:11:00Z").await;
        assert!(r.ci_vermelho.is_empty());
        assert_eq!(av.0.lock().unwrap().len(), 1);
        assert!(av.0.lock().unwrap()[0].contains("não começou"));
        // Nada novo depois.
        let r = rodada_em(&f, &mut e, &av, "2026-12-12T09:30:00Z").await;
        assert!(r.ci_vermelho.is_empty());
        assert!(r.mesclados.is_empty());
        assert_eq!(*f.cancelados.lock().unwrap(), vec![102]);
        assert_eq!(*f.repetidos.lock().unwrap(), vec![102]);
        assert_eq!(av.0.lock().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn codigo_novo_espera_o_ci() {
        let mut f = base();
        let mut e = Estado::default();
        rodada(&f, &mut e, &AvisosFalsos::default()).await;
        f.prs = vec![pr1("p2")];
        f.entre = Some(vec!["CHANGELOG.md".into(), "src/lib.rs".into()]);
        let mut e2 = e.clone();
        e2.sims.insert(
            1,
            Sim {
                numero: 1,
                sha: "p2".into(),
                canal: "cli".into(),
                quando: String::new(),
            },
        );
        let r = rodada(&f, &mut e2, &AvisosFalsos::default()).await;
        assert!(r.verde_reusado.is_empty());
        assert_eq!(r.esperando_ci, vec![1]);
        // História reescrita (a forja não sabe dizer): também espera.
        f.entre = None;
        let r = rodada(&f, &mut e, &AvisosFalsos::default()).await;
        assert_eq!(r.esperando_ci, vec![1]);
    }

    struct RepoInstavel(u32);
    impl Bancada for RepoInstavel {
        fn testar(&mut self, _p: &[Pr], _l: &[Pr]) -> fila::ResultadoTeste {
            self.0 += 1;
            fila::ResultadoTeste::Falharam {
                motivo: "t_x falhou".into(),
                testes: vec!["t_x".into()],
            }
        }
        fn testar_so(&mut self, _p: &[Pr], _l: &[Pr], _t: &[String]) -> fila::ResultadoTeste {
            fila::ResultadoTeste::Verde
        }
    }
    impl Repositorio for RepoInstavel {
        fn atualizar_ramo(&self, _pr: &Pr) -> Result<Atualizacao, ErroGit> {
            Ok(Atualizacao::JaEstava)
        }
        fn reverter(&self, _m: &[(u64, String)]) -> Result<String, ErroGit> {
            Ok(String::new())
        }
        fn trechos_conflito(&self, _pr: &Pr) -> Result<String, ErroGit> {
            Ok(String::new())
        }
    }

    #[tokio::test]
    async fn instavel_entra_no_registro_e_o_pior_e_avisado_uma_vez_por_dia() {
        let mut f = base();
        let mut p2 = pr1("q1");
        p2.numero = 2;
        f.prs.push(p2);
        f.checks
            .insert("q1".into(), vec![check(6, "Testes", EstadoCheck::Verde)]);
        f.logs
            .insert(6, "test result: ok. 4 passed; 0 failed".into());
        let mut e = com_sim("p1");
        e.sims.insert(
            2,
            Sim {
                numero: 2,
                sha: "q1".into(),
                canal: "cli".into(),
                quando: String::new(),
            },
        );
        let av = AvisosFalsos::default();
        let mut repo = RepoInstavel(0);
        let amb = Ambiente {
            forja: &f,
            repo: &mut repo,
            avisos: &av,
            investigador: &InvestigadorBasico,
            revisor: &SemRevisor,
            revisao: None,
        };
        let r = rodar(amb, &mut e, &config(), "2026-12-12T03:00:00Z").await;
        assert_eq!(r.mesclados, vec![1, 2]);
        assert_eq!(r.instaveis, vec!["t_x".to_string()]);
        assert_eq!(e.instaveis.get("t_x"), Some(&1));
        let avisos = av.0.lock().unwrap();
        assert_eq!(
            avisos
                .iter()
                .filter(|t| t.contains("mais instável"))
                .count(),
            1
        );
    }
}
