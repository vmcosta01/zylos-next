//! O laço do experimento: propõe, aplica, mede e mantém só o que melhora a nota.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::path::Path;
use zylos_medicao::prova::Resumo;

use super::alvo::{Alvo, Direcao};
use super::banca::{Banca, Confirmacao};
use super::blocos::{aplicar, tocados, Bloco};
use super::git::Repositorio;

/// Teto de bytes somados dos arquivos enviados no contexto.
const TETO_ARQUIVOS: u64 = 60 * 1024;
/// Teto de caracteres da descrição na mensagem de commit.
const TETO_DESCRICAO: usize = 72;

/// Como a tentativa terminou.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Desfecho {
    /// Medição inicial, antes de qualquer mudança.
    Base,
    /// Melhorou a nota e ficou.
    Mantida,
    /// Mesma nota com menos código: ficou (F43.16).
    Simplificada,
    /// Melhorou pouco para as linhas que somou: desfeita (F43.16).
    NaoCompensa {
        /// O ganho medido e o exigido pelas linhas.
        motivo: String,
    },
    /// Não melhorou e a mudança foi desfeita.
    Desfeita,
    /// As rodadas não provaram ganho: desfeita (F98.1).
    NaoProvada {
        /// Os números das rodadas.
        motivo: String,
    },
    /// O programa passou a dar outro resultado: desfeita (F98.2).
    ResultadoMudou {
        /// A primeira diferença.
        motivo: String,
    },
    /// A medição quebrou e a mudança foi desfeita.
    Quebrou,
    /// A medição passou do tempo e a mudança foi desfeita.
    Estourou,
    /// A proposta foi recusada antes de rodar qualquer coisa.
    Recusada {
        /// Por que foi recusada.
        motivo: String,
    },
}

/// Uma linha do diário do experimento (a base é a linha 0).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Linha {
    /// Número da tentativa (0 é a base).
    pub n: u32,
    /// Sha curto do commit, se houve commit.
    pub commit: Option<String>,
    /// Nota medida, se a medição rodou.
    pub nota: Option<f64>,
    /// Melhor nota depois desta linha.
    pub melhor_ate_aqui: f64,
    /// Como a tentativa terminou.
    pub desfecho: Desfecho,
    /// O que a tentativa diz que fez.
    pub descricao: String,
    /// Os números das rodadas, na nota com ruído (F98.1).
    #[serde(default)]
    pub prova: Option<Resumo>,
}

/// Uma proposta de mudança do propositor.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Proposta {
    /// O que a mudança pretende conseguir.
    pub descricao: String,
    /// Blocos de troca a aplicar.
    pub blocos: Vec<Bloco>,
    /// F65.9: o problema que ataca.
    #[serde(default)]
    pub problema: String,
    /// F65.9: por que deveria melhorar a nota.
    #[serde(default)]
    pub porque: String,
    /// F65.9: nota que o propositor espera.
    #[serde(default)]
    pub previsao: Option<f64>,
}

/// Uma troca de estratégia pedida porque o laço empacou (F43.17).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Troca {
    /// Última tentativa antes da troca.
    pub apos_tentativa: u32,
    /// Por que o laço foi dado como empacado.
    pub motivo: String,
    /// A direção nova pedida (vazia se o estrategista falhou).
    pub direcao: String,
}

/// Tudo que o propositor e o revisor veem de uma tentativa.
pub struct Contexto<'a> {
    /// O alvo do experimento (com os selados já atualizados).
    pub alvo: &'a Alvo,
    /// Número da tentativa atual.
    pub tentativa: u32,
    /// Melhor nota até agora.
    pub melhor: f64,
    /// Linhas anteriores do diário.
    pub linhas: &'a [Linha],
    /// Conteúdo atual dos arquivos editáveis (caminho relativo, texto).
    pub arquivos: Vec<(String, String)>,
    /// Direção nova a seguir depois de uma troca de estratégia (F43.17).
    pub direcao: Option<&'a str>,
    /// F65.9: tentativas lembradas de noites e modelos anteriores (e desta noite).
    pub memoria: &'a [super::memoria::Tentativa],
}

/// Quem propõe as mudanças de cada tentativa.
#[async_trait]
pub trait Propositor: Send + Sync {
    /// Nome para a memória (bot ou modelo).
    fn nome(&self) -> String {
        "propositor".into()
    }
    /// Devolve uma proposta ou o motivo do erro.
    async fn propor(&self, c: &Contexto<'_>) -> Result<Proposta, String>;
}

/// Quem revisa as propostas de outro modelo; pega trapaça.
#[async_trait]
pub trait Revisor: Send + Sync {
    /// `Err` significa que o revisor recusa a proposta.
    async fn revisar(&self, c: &Contexto<'_>, p: &Proposta) -> Result<(), String>;
}

/// Quem sugere direções novas quando o laço empaca (F43.17): o próprio modelo com outra
/// pergunta, ou as ideias do pesquisador (33.6).
#[async_trait]
pub trait Estrategista: Send + Sync {
    /// Devolve a direção nova, em texto curto, ou o motivo do erro.
    async fn novas_direcoes(&self, c: &Contexto<'_>, motivo: &str) -> Result<String, String>;
}

/// O resultado final do experimento.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Relatorio {
    /// Nome do ramo do experimento.
    pub ramo: String,
    /// Nota da base.
    pub base: f64,
    /// Melhor nota alcançada.
    pub melhor: f64,
    /// Direção da nota, para calcular o ganho.
    pub direcao: Direcao,
    /// Todas as linhas, da base à última tentativa.
    pub linhas: Vec<Linha>,
    /// Trocas de estratégia pedidas no caminho (F43.17).
    #[serde(default)]
    pub trocas: Vec<Troca>,
    /// Quanto a nota varia sozinha, em % (F98.5).
    #[serde(default)]
    pub ruido_pct: f64,
    /// O menor ganho que dava para provar nesta noite, em % (F98.5).
    #[serde(default)]
    pub menor_ganho_pct: f64,
    /// A medida do fim, do zero, se alguma mudança ficou (F98.4).
    #[serde(default)]
    pub confirmacao: Option<Confirmacao>,
}

impl Relatorio {
    /// Alguma mudança ficou e o ganho se repetiu na medida do fim: pode virar PR.
    pub fn pronto_para_pr(&self) -> bool {
        self.confirmacao.as_ref().is_some_and(|c| c.confirmada)
    }
}

/// Troca tabs e quebras de linha por espaço, para caber numa linha só.
fn limpar(texto: &str) -> String {
    texto.replace(['\t', '\n', '\r'], " ")
}

/// Corta a descrição no teto de caracteres, sem quebrar no meio de um char.
fn cortar(texto: &str) -> String {
    texto.chars().take(TETO_DESCRICAO).collect()
}

/// A nota nova é estritamente melhor que a atual, pela direção do alvo.
fn melhorou(direcao: Direcao, novo: f64, atual: f64) -> bool {
    match direcao {
        Direcao::Menor => novo < atual,
        Direcao::Maior => novo > atual,
    }
}

/// Começo do motivo de recusa de uma ideia já tentada.
const IDEIA_REPETIDA: &str = "ideia repetida";

/// Desfecho que deixa a mudança no ramo.
fn ganhou(d: &Desfecho) -> bool {
    matches!(d, Desfecho::Mantida | Desfecho::Simplificada)
}

/// Linhas somadas pela proposta (negativo quando apaga código).
pub fn linhas_a_mais(blocos: &[Bloco]) -> i64 {
    blocos
        .iter()
        .map(|b| b.depois.lines().count() as i64 - b.antes.lines().count() as i64)
        .sum()
}

/// F43.16: decide pela nota pesando as linhas. Mesma nota com menos código fica; ganho
/// abaixo de `custo_pct` por linha somada não compensa.
pub fn decidir(direcao: Direcao, novo: f64, atual: f64, linhas: i64, custo_pct: f64) -> Desfecho {
    if melhorou(direcao, atual, novo) {
        return Desfecho::Desfeita;
    }
    if !melhorou(direcao, novo, atual) {
        return if linhas < 0 {
            Desfecho::Simplificada
        } else {
            Desfecho::Desfeita
        };
    }
    let ganho = if atual == 0.0 {
        f64::INFINITY
    } else {
        (novo - atual).abs() / atual.abs() * 100.0
    };
    let exigido = linhas.max(0) as f64 * custo_pct;
    if ganho >= exigido {
        Desfecho::Mantida
    } else {
        Desfecho::NaoCompensa {
            motivo: format!("ganho de {ganho:.2}% pede {exigido:.2}% com +{linhas} linhas"),
        }
    }
}

/// Normaliza a descrição para achar ideia repetida: minúsculas, só letras e dígitos.
fn chave_da_ideia(descricao: &str) -> String {
    descricao
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// A proposta repete uma já tentada: mesma descrição normalizada ou mesmos blocos.
fn repetida(p: &Proposta, tentadas: &[Proposta]) -> bool {
    let chave = chave_da_ideia(&p.descricao);
    tentadas.iter().any(|t| {
        t.blocos == p.blocos || (!chave.is_empty() && chave_da_ideia(&t.descricao) == chave)
    })
}

/// Tentativas seguidas sem ganho no fim do diário, contando só as de número acima de `desde`.
fn sem_ganho_desde(linhas: &[Linha], desde: u32) -> u32 {
    linhas
        .iter()
        .rev()
        .take_while(|l| l.n > desde && !ganhou(&l.desfecho) && l.desfecho != Desfecho::Base)
        .count() as u32
}

/// F43.17: o laço empacou desde a última troca? `limite` tentativas seguidas sem ganho, ou
/// duas ideias repetidas. `limite` 0 desliga.
pub fn empacou(linhas: &[Linha], desde: u32, limite: u32) -> Option<String> {
    if limite == 0 {
        return None;
    }
    let repetidas = linhas
        .iter()
        .filter(|l| l.n > desde)
        .filter(|l| matches!(&l.desfecho, Desfecho::Recusada { motivo } if motivo.starts_with(IDEIA_REPETIDA)))
        .count();
    if repetidas >= 2 {
        return Some(format!("o propositor repetiu ideias {repetidas} vezes"));
    }
    let sem = sem_ganho_desde(linhas, desde);
    (sem >= limite).then(|| format!("{sem} tentativas seguidas sem ganho"))
}

/// Texto curto do desfecho, para o tsv, a tabela e as perguntas aos bots.
pub(crate) fn texto_do_desfecho(d: &Desfecho) -> String {
    match d {
        Desfecho::Base => "base".into(),
        Desfecho::Mantida => "mantida".into(),
        Desfecho::Simplificada => "simplificada".into(),
        Desfecho::NaoCompensa { motivo } => format!("não compensa: {}", limpar(motivo)),
        Desfecho::Desfeita => "desfeita".into(),
        Desfecho::NaoProvada { motivo } => format!("não provada: {}", limpar(motivo)),
        Desfecho::ResultadoMudou { motivo } => format!("resultado mudou: {}", limpar(motivo)),
        Desfecho::Quebrou => "quebrou".into(),
        Desfecho::Estourou => "passou do tempo".into(),
        Desfecho::Recusada { motivo } => format!("recusada: {}", limpar(motivo)),
    }
}

/// Se o arquivo do alvo está dentro da raiz, ele passa a contar como selado.
fn alvo_com_selado_do_alvo(
    alvo: &Alvo,
    raiz: &Path,
    arquivo_do_alvo: &Path,
) -> Result<Alvo, String> {
    let raiz_canon = raiz
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler a raiz: {}", e))?;
    let arquivo_canon = arquivo_do_alvo
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler o arquivo do alvo: {}", e))?;
    if let Ok(rel) = arquivo_canon.strip_prefix(&raiz_canon) {
        let rel = rel.to_string_lossy().replace('\\', "/");
        let mut copia = alvo.clone();
        copia.selados.push(rel);
        Ok(copia)
    } else {
        Ok(alvo.clone())
    }
}

/// Lista, recursivo, os arquivos dentro de uma pasta relativa à raiz.
fn listar_dentro(raiz: &Path, pasta: &str, saida: &mut Vec<String>) {
    let Ok(leitura) = std::fs::read_dir(raiz.join(pasta)) else {
        return;
    };
    let mut nomes: Vec<String> = leitura
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    nomes.sort();
    for nome in nomes {
        let rel = format!("{}/{}", pasta, nome);
        let caminho = raiz.join(&rel);
        if caminho.is_dir() {
            listar_dentro(raiz, &rel, saida);
        } else if caminho.is_file() {
            saida.push(rel);
        }
    }
}

/// Conteúdo atual dos editáveis, em ordem de nome, somando até o teto de 60 KB.
fn juntar_arquivos(raiz: &Path, alvo: &Alvo) -> Vec<(String, String)> {
    let mut caminhos: Vec<String> = Vec::new();
    for e in &alvo.editaveis {
        if let Some(pasta) = e.strip_suffix('/') {
            listar_dentro(raiz, pasta, &mut caminhos);
        } else if raiz.join(e).is_file() {
            caminhos.push(e.clone());
        }
    }
    caminhos.sort();
    caminhos.dedup();
    let mut lista: Vec<(String, String)> = Vec::new();
    let mut total: u64 = 0;
    for c in caminhos {
        let Ok(texto) = std::fs::read_to_string(raiz.join(&c)) else {
            // Não é texto UTF-8: fica de fora do contexto.
            continue;
        };
        let bytes = texto.len() as u64;
        if total + bytes > TETO_ARQUIVOS {
            break;
        }
        total += bytes;
        lista.push((c, texto));
    }
    lista
}

/// Grava o tsv e o json na pasta de saída, depois de cada linha.
fn gravar_saidas(pasta: &Path, r: &Relatorio) -> Result<(), String> {
    let mut tsv = String::from("n\tcommit\tnota\tmelhor\tdesfecho\tdescricao\n");
    for l in &r.linhas {
        let nota = l.nota.map(|v| v.to_string()).unwrap_or_default();
        let commit = l.commit.as_deref().unwrap_or_default();
        tsv.push_str(&format!(
            "{}\t{}\t{}\t{}\t{}\t{}\n",
            l.n,
            commit,
            nota,
            l.melhor_ate_aqui,
            texto_do_desfecho(&l.desfecho),
            limpar(&l.descricao)
        ));
    }
    std::fs::write(pasta.join("resultados.tsv"), tsv)
        .map_err(|e| format!("não deu para gravar resultados.tsv: {}", e))?;
    let json = serde_json::to_string_pretty(r)
        .map_err(|e| format!("não deu para serializar o relatório: {}", e))?;
    std::fs::write(pasta.join("relatorio.json"), json)
        .map_err(|e| format!("não deu para gravar relatorio.json: {}", e))?;
    Ok(())
}

/// Registra uma linha Recusada e grava as saídas.
fn registrar_recusa(
    r: &mut Relatorio,
    n: u32,
    motivo: String,
    descricao: &str,
    pasta: &Path,
) -> Result<(), String> {
    r.linhas.push(Linha {
        n,
        commit: None,
        nota: None,
        melhor_ate_aqui: r.melhor,
        desfecho: Desfecho::Recusada { motivo },
        descricao: descricao.to_string(),
        prova: None,
    });
    gravar_saidas(pasta, r)
}

/// F65.9: anota na memória as linhas do diário que ainda não foram (a base fica de fora).
#[allow(
    clippy::too_many_arguments,
    reason = "função interna do laço; agrupar em struct só mudaria o nome"
)]
fn anotar_novas(
    r: &Relatorio,
    anotadas: &mut usize,
    propostas: &std::collections::HashMap<u32, Proposta>,
    quem: &str,
    selo: &str,
    memoria: &mut Vec<super::memoria::Tentativa>,
    pasta: &Path,
) {
    while *anotadas < r.linhas.len() {
        let l = &r.linhas[*anotadas];
        *anotadas += 1;
        if l.desfecho == Desfecho::Base {
            continue;
        }
        let p = propostas.get(&l.n);
        let t = super::memoria::Tentativa {
            quando: chrono::Utc::now().to_rfc3339(),
            ramo: r.ramo.clone(),
            propositor: quem.to_string(),
            n: l.n,
            problema: p.map(|p| p.problema.clone()).unwrap_or_default(),
            porque: p.map(|p| p.porque.clone()).unwrap_or_default(),
            previsao: p.and_then(|p| p.previsao),
            medido: l.nota,
            desfecho: texto_do_desfecho(&l.desfecho),
            descricao: l.descricao.clone(),
            selo: selo.to_string(),
        };
        if let Err(e) = super::memoria::anotar(pasta, &t) {
            tracing::warn!(erro = %e, "memória do experimento");
        }
        memoria.push(t);
    }
}

/// Tabela markdown do relatório: uma linha por tentativa.
pub fn tabela_markdown(r: &Relatorio) -> String {
    let mut t = String::from(
        "| n | commit | nota | melhor | desfecho | descrição |\n|---|---|---|---|---|---|\n",
    );
    for l in &r.linhas {
        let nota = l.nota.map(|v| v.to_string()).unwrap_or_else(|| "-".into());
        let commit = l.commit.clone().unwrap_or_else(|| "-".into());
        t.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            l.n,
            commit,
            nota,
            l.melhor_ate_aqui,
            texto_do_desfecho(&l.desfecho),
            limpar(&l.descricao)
        ));
    }
    for tr in &r.trocas {
        t.push_str(&format!(
            "\nTroca de estratégia depois da tentativa {}: {}. Direção nova: {}\n",
            tr.apos_tentativa,
            limpar(&tr.motivo),
            limpar(&tr.direcao)
        ));
    }
    if r.menor_ganho_pct > 0.0 {
        t.push_str(&format!(
            "\nA nota varia {:.1}% sozinha; o menor ganho que dava para provar era de {:.1}%.\n",
            r.ruido_pct, r.menor_ganho_pct
        ));
    }
    if let Some(c) = &r.confirmacao {
        t.push_str(&format!("\n{}\n", texto_da_confirmacao(c)));
    }
    t
}

fn texto_da_confirmacao(c: &Confirmacao) -> String {
    format!(
        "{}: {} ({:.1}%).",
        if c.confirmada {
            "Confirmado"
        } else {
            "NÃO confirmado"
        },
        limpar(&c.motivo),
        c.ganho_pct
    )
}

/// Ganho percentual sobre a base, positivo quando melhorou: o da medida do fim, se houve, ou o
/// da melhor nota.
pub fn ganho_percentual(r: &Relatorio) -> f64 {
    if let Some(c) = &r.confirmacao {
        return c.ganho_pct;
    }
    if r.base == 0.0 {
        return 0.0;
    }
    match r.direcao {
        Direcao::Menor => (r.base - r.melhor) / r.base * 100.0,
        Direcao::Maior => (r.melhor - r.base) / r.base * 100.0,
    }
}

/// Os bots do laço: quem propõe e, se houver, quem revisa e quem sugere direção nova.
#[derive(Clone, Copy)]
pub struct Bots<'a> {
    /// Propõe as mudanças.
    pub propositor: &'a dyn Propositor,
    /// Revisa as propostas (outro modelo).
    pub revisor: Option<&'a dyn Revisor>,
    /// Sugere direção nova quando o laço empaca (F43.17).
    pub estrategista: Option<&'a dyn Estrategista>,
}

/// Roda o experimento inteiro e devolve o relatório.
pub async fn rodar(
    alvo: &Alvo,
    arquivo_do_alvo: &Path,
    repo: &dyn Repositorio,
    raiz: &Path,
    bots: Bots<'_>,
    pasta_saida: &Path,
) -> Result<Relatorio, String> {
    if !repo.limpo()? {
        return Err(
            "o repositório tem mudanças sem commit; antes do experimento precisa estar limpo"
                .into(),
        );
    }

    // A pasta de saída tem de ficar fora da raiz; checa antes de criar nada.
    let raiz_canon = raiz
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler a raiz: {}", e))?;
    // Sobe de pasta_saida até o primeiro ancestral que existe, canonicaliza
    // esse ancestral e junta o resto do caminho, sem criar nada ainda.
    let mut ancestral = pasta_saida.to_path_buf();
    let mut resto: Vec<std::ffi::OsString> = Vec::new();
    while !ancestral.exists() {
        match ancestral.file_name() {
            Some(nome) => {
                resto.push(nome.to_os_string());
                ancestral.pop();
            }
            None => return Err("não dei conta de resolver a pasta de saída".into()),
        }
    }
    let ancestral_canon = ancestral
        .canonicalize()
        .map_err(|e| format!("não dei conta de ler a pasta de saída: {}", e))?;
    let saida_canon = resto
        .iter()
        .rev()
        .fold(ancestral_canon, |p, nome| p.join(nome));
    if saida_canon.starts_with(&raiz_canon) {
        return Err("a pasta de saída não pode ficar dentro da raiz do repositório".into());
    }
    // Checagem feita: agora sim cria a pasta de saída.
    std::fs::create_dir_all(pasta_saida)
        .map_err(|e| format!("não deu para criar a pasta de saída: {}", e))?;

    // Selo calculado uma vez; arquivo do alvo dentro da raiz conta como selado.
    let alvo_trabalho = alvo_com_selado_do_alvo(alvo, raiz, arquivo_do_alvo)?;
    let selo_inicial = alvo.selo(raiz, arquivo_do_alvo)?;

    let agora = chrono::Utc::now();
    let sha_base = repo.sha()?;
    let ramo = format!("experimento/{}-{}", alvo.nome, agora.format("%Y%m%d-%H%M"));
    repo.criar_ramo(&ramo)?;

    let mut r = Relatorio {
        ramo: ramo.clone(),
        base: 0.0,
        melhor: 0.0,
        direcao: alvo.direcao,
        linhas: Vec::new(),
        trocas: Vec::new(),
        ruido_pct: 0.0,
        menor_ganho_pct: 0.0,
        confirmacao: None,
    };

    let mut banca = Banca::nova(
        alvo,
        repo,
        raiz,
        pasta_saida.join("original"),
        agora.timestamp_micros() as u64,
    );
    let fim = noite(
        &mut r,
        &mut banca,
        &alvo_trabalho,
        &selo_inicial,
        &sha_base,
        (alvo, arquivo_do_alvo, repo, raiz, bots, pasta_saida),
    )
    .await;
    banca.fechar();
    fim.map(|()| r)
}

/// O que [`rodar`] recebeu e a noite usa.
type Entrada<'a> = (
    &'a Alvo,
    &'a Path,
    &'a dyn Repositorio,
    &'a Path,
    Bots<'a>,
    &'a Path,
);

/// A noite inteira, da base à confirmação; quem chama apaga a cópia do original no fim.
async fn noite(
    r: &mut Relatorio,
    banca: &mut Banca<'_>,
    alvo_trabalho: &Alvo,
    selo_inicial: &str,
    sha_base: &str,
    (alvo, arquivo_do_alvo, repo, raiz, bots, pasta_saida): Entrada<'_>,
) -> Result<(), String> {
    // F65.9: a memória é lida antes da primeira ação (de noites e modelos anteriores).
    let mut memoria = super::memoria::ler(pasta_saida);
    super::memoria::tirar_notas_de_outra_medicao(&mut memoria, selo_inicial);
    let quem = bots.propositor.nome();

    // Linha 0: a base.
    let base = banca.abrir().await?;
    r.ruido_pct = base.ruido_pct;
    r.menor_ganho_pct = base.menor_ganho_pct;
    let base = base.nota;
    r.base = base;
    r.melhor = base;
    r.linhas.push(Linha {
        n: 0,
        commit: None,
        nota: Some(base),
        melhor_ate_aqui: base,
        desfecho: Desfecho::Base,
        descricao: "medição inicial sem mudanças".into(),
        prova: None,
    });
    gravar_saidas(pasta_saida, r)?;

    let mut erros_seguidos: u32 = 0;
    let mut tentadas: Vec<Proposta> = Vec::new();
    let mut direcao: Option<String> = None;
    let mut anotadas = 0usize;
    let mut propostas: std::collections::HashMap<u32, Proposta> = Default::default();
    for n in 1..=alvo.max_tentativas {
        anotar_novas(
            r,
            &mut anotadas,
            &propostas,
            &quem,
            selo_inicial,
            &mut memoria,
            pasta_saida,
        );
        if alvo
            .paciencia
            .is_some_and(|p| sem_ganho_desde(&r.linhas, 0) >= p)
        {
            break;
        }
        let desde = r.trocas.last().map_or(0, |t| t.apos_tentativa);
        if let (Some(motivo), Some(e)) = (
            empacou(&r.linhas, desde, alvo.empacou_apos),
            bots.estrategista,
        ) {
            if (r.trocas.len() as u32) < alvo.max_trocas {
                let contexto = Contexto {
                    alvo: alvo_trabalho,
                    tentativa: n,
                    melhor: r.melhor,
                    linhas: &r.linhas,
                    arquivos: juntar_arquivos(raiz, alvo),
                    direcao: direcao.as_deref(),
                    memoria: &memoria,
                };
                let nova = match e.novas_direcoes(&contexto, &motivo).await {
                    Ok(d) => limpar(&d),
                    Err(erro) => {
                        tracing::warn!("o estrategista falhou: {erro}");
                        String::new()
                    }
                };
                if !nova.is_empty() {
                    direcao = Some(nova.clone());
                }
                r.trocas.push(Troca {
                    apos_tentativa: n - 1,
                    motivo,
                    direcao: nova,
                });
                gravar_saidas(pasta_saida, r)?;
            }
        }
        let arquivos = juntar_arquivos(raiz, alvo);
        let contexto = Contexto {
            alvo: alvo_trabalho,
            tentativa: n,
            melhor: r.melhor,
            linhas: &r.linhas,
            arquivos,
            direcao: direcao.as_deref(),
            memoria: &memoria,
        };

        // Propor; 3 erros seguidos do propositor encerram o experimento.
        let proposta = match bots.propositor.propor(&contexto).await {
            Ok(p) => {
                erros_seguidos = 0;
                propostas.insert(n, p.clone());
                p
            }
            Err(motivo) => {
                erros_seguidos += 1;
                registrar_recusa(
                    r,
                    n,
                    format!("o propositor falhou: {}", limpar(&motivo)),
                    "sem proposta",
                    pasta_saida,
                )?;
                if erros_seguidos >= 3 {
                    break;
                }
                continue;
            }
        };

        // Ideia já tentada: recusa sem gastar medição (conta para o "empacou").
        if repetida(&proposta, &tentadas) {
            let motivo = format!("{IDEIA_REPETIDA}: já foi tentada");
            registrar_recusa(r, n, motivo, &proposta.descricao, pasta_saida)?;
            continue;
        }
        tentadas.push(proposta.clone());

        // Toque proibido: recusa sem rodar nada e sem aplicar.
        if let Err(motivo) = alvo_trabalho.conferir_toque(&tocados(&proposta.blocos)) {
            registrar_recusa(r, n, motivo, &proposta.descricao, pasta_saida)?;
            continue;
        }

        // Revisor recusou: recusa sem aplicar.
        if let Some(revisor) = bots.revisor {
            if let Err(motivo) = revisor.revisar(&contexto, &proposta).await {
                let motivo = format!("o revisor recusou: {}", limpar(&motivo));
                registrar_recusa(r, n, motivo, &proposta.descricao, pasta_saida)?;
                continue;
            }
        }

        // Aplicar; erro na aplicação descarta tudo.
        if let Err(motivo) = aplicar(raiz, &proposta.blocos) {
            if let Err(e) = repo.descartar() {
                return Err(format!("não consegui limpar a tentativa {}: {}", n, e));
            }
            let motivo = format!("não deu para aplicar a proposta: {}", limpar(&motivo));
            registrar_recusa(r, n, motivo, &proposta.descricao, pasta_saida)?;
            continue;
        }

        let mensagem = format!(
            "experimento {} #{}: {}",
            alvo.nome,
            n,
            cortar(&proposta.descricao)
        );
        let commit = match repo.commitar(&mensagem) {
            Ok(c) => c,
            Err(motivo) => {
                if let Err(e) = repo.descartar() {
                    return Err(format!("não consegui limpar a tentativa {}: {}", n, e));
                }
                let motivo = format!("não deu para commitar: {}", limpar(&motivo));
                registrar_recusa(r, n, motivo, &proposta.descricao, pasta_saida)?;
                continue;
            }
        };

        // O selo tem de continuar igual depois do commit.
        let selo_agora = alvo.selo(raiz, arquivo_do_alvo)?;
        if selo_agora != selo_inicial {
            repo.desfazer_ultimo()?;
            let motivo = "a medição foi mexida durante a tentativa (o selo mudou)".to_string();
            registrar_recusa(r, n, motivo, &proposta.descricao, pasta_saida)?;
            continue;
        }

        // Medir e decidir. O que o comando deixou na pasta não entra na próxima tentativa.
        let j = banca
            .julgar(r.melhor, linhas_a_mais(&proposta.blocos))
            .await;
        repo.descartar()?;
        let j = match j {
            Ok(j) => j,
            Err(e) => {
                // Sem julgamento, a mudança não fica.
                repo.desfazer_ultimo()?;
                return Err(e);
            }
        };
        if let (Desfecho::Mantida, Some(nota)) = (&j.desfecho, j.nota) {
            r.melhor = nota;
        }
        if ganhou(&j.desfecho) {
            banca.adotar().await?;
        } else {
            repo.desfazer_ultimo()?;
        }
        r.linhas.push(Linha {
            n,
            commit: Some(commit),
            nota: j.nota,
            melhor_ate_aqui: r.melhor,
            desfecho: j.desfecho,
            descricao: proposta.descricao.clone(),
            prova: j.prova,
        });
        gravar_saidas(pasta_saida, r)?;
    }
    anotar_novas(
        r,
        &mut anotadas,
        &propostas,
        &quem,
        selo_inicial,
        &mut memoria,
        pasta_saida,
    );
    // F98.4: o que ficou é medido de novo, do zero, contra o original da noite.
    if r.linhas.iter().any(|l| ganhou(&l.desfecho)) {
        let so_simplificou = !r.linhas.iter().any(|l| l.desfecho == Desfecho::Mantida);
        let c = banca
            .confirmar((sha_base, r.base), r.melhor, so_simplificou)
            .await?;
        repo.descartar()?;
        r.confirmacao = Some(c);
        gravar_saidas(pasta_saida, r)?;
    }
    // Relatório da manhã: palpites primeiro.
    let mut manha = super::memoria::relatorio_manha(&memoria, &r.ramo);
    if let Some(c) = &r.confirmacao {
        manha.push_str(&format!("\n{}\n", texto_da_confirmacao(c)));
    }
    if let Err(e) = std::fs::write(pasta_saida.join("manha.md"), manha) {
        tracing::warn!(erro = %e, "relatório da manhã");
    }

    Ok(())
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha(n: u32, desfecho: Desfecho, nota: Option<f64>, melhor: f64) -> Linha {
        Linha {
            n,
            commit: None,
            nota,
            melhor_ate_aqui: melhor,
            desfecho,
            descricao: "trocou o trecho".into(),
            prova: None,
        }
    }

    #[test]
    fn compara_pela_direcao() {
        assert!(melhorou(Direcao::Menor, 8.0, 10.0));
        assert!(!melhorou(Direcao::Menor, 10.0, 10.0));
        assert!(!melhorou(Direcao::Menor, 12.0, 10.0));
        assert!(melhorou(Direcao::Maior, 12.0, 10.0));
        assert!(!melhorou(Direcao::Maior, 10.0, 10.0));
        assert!(!melhorou(Direcao::Maior, 8.0, 10.0));
    }

    #[test]
    fn tabela_tem_uma_linha_por_tentativa() {
        let r = Relatorio {
            ramo: "experimento/x-20260101-0000".into(),
            base: 10.0,
            melhor: 8.0,
            direcao: Direcao::Menor,
            linhas: vec![
                linha(0, Desfecho::Base, Some(10.0), 10.0),
                linha(1, Desfecho::Mantida, Some(8.0), 8.0),
                linha(
                    2,
                    Desfecho::Recusada {
                        motivo: "mexe em selado".into(),
                    },
                    None,
                    8.0,
                ),
            ],
            trocas: vec![],
            ruido_pct: 0.0,
            menor_ganho_pct: 0.0,
            confirmacao: None,
        };
        let t = tabela_markdown(&r);
        // cabeçalho + separador + 3 linhas
        assert_eq!(t.lines().count(), 5);
        assert!(t.contains("recusada: mexe em selado"), "tabela: {}", t);
        assert!(t.contains("mantida"), "tabela: {}", t);
    }

    #[test]
    fn ganho_percentual_pela_direcao() {
        let mut r = Relatorio {
            ramo: "experimento/x".into(),
            base: 10.0,
            melhor: 8.0,
            direcao: Direcao::Menor,
            linhas: vec![],
            trocas: vec![],
            ruido_pct: 0.0,
            menor_ganho_pct: 0.0,
            confirmacao: None,
        };
        // menor é melhor: de 10 para 8 é ganho de 20%
        assert!((ganho_percentual(&r) - 20.0).abs() < 1e-9);
        r.direcao = Direcao::Maior;
        // maior é melhor: 8 é pior que 10, ganho negativo
        assert!(ganho_percentual(&r) < 0.0);
        r.melhor = 12.0;
        assert!((ganho_percentual(&r) - 20.0).abs() < 1e-9);
    }

    #[test]
    fn decidir_pesa_linhas() {
        use Direcao::Menor;
        // apaga 5 linhas com a mesma nota: fica
        assert_eq!(decidir(Menor, 10.0, 10.0, -5, 0.05), Desfecho::Simplificada);
        // mesma nota com uma linha a mais: sai
        assert_eq!(decidir(Menor, 10.0, 10.0, 1, 0.05), Desfecho::Desfeita);
        // ganho de 0,5% com +20 linhas (pede 1%): não compensa
        assert!(matches!(
            decidir(Menor, 9.95, 10.0, 20, 0.05),
            Desfecho::NaoCompensa { .. }
        ));
        // ganho de 2% com +20 linhas: fica
        assert_eq!(decidir(Menor, 9.8, 10.0, 20, 0.05), Desfecho::Mantida);
        // ganho mínimo sem linhas a mais: fica
        assert_eq!(decidir(Menor, 9.999, 10.0, 0, 0.05), Desfecho::Mantida);
        // nota pior, mesmo apagando código: sai
        assert_eq!(decidir(Menor, 11.0, 10.0, -10, 0.05), Desfecho::Desfeita);
        // maior é melhor
        assert_eq!(
            decidir(Direcao::Maior, 12.0, 10.0, 20, 0.05),
            Desfecho::Mantida
        );
    }

    #[test]
    fn linhas_a_mais_conta_por_bloco() {
        let b = |antes: &str, depois: &str| Bloco {
            arquivo: "a.rs".into(),
            antes: antes.into(),
            depois: depois.into(),
        };
        assert_eq!(linhas_a_mais(&[b("a\nb\nc", "a"), b("", "x\ny")]), 0);
        assert_eq!(linhas_a_mais(&[b("a\nb\nc\nd", "a")]), -3);
    }

    #[test]
    fn empacou_por_rodadas_ou_repeticao() {
        let repetida = || Desfecho::Recusada {
            motivo: format!("{IDEIA_REPETIDA}: já foi tentada"),
        };
        let mut l = vec![
            linha(0, Desfecho::Base, Some(10.0), 10.0),
            linha(1, Desfecho::Mantida, Some(8.0), 8.0),
            linha(2, Desfecho::Desfeita, Some(9.0), 8.0),
            linha(3, Desfecho::Quebrou, None, 8.0),
        ];
        assert_eq!(empacou(&l, 0, 3), None);
        l.push(linha(4, Desfecho::Desfeita, Some(9.0), 8.0));
        assert!(empacou(&l, 0, 3).unwrap().contains("3 tentativas"));
        // depois de uma troca na 4, conta de novo
        assert_eq!(empacou(&l, 4, 3), None);
        // 0 desliga
        assert_eq!(empacou(&l, 0, 0), None);
        // duas ideias repetidas bastam
        l.push(linha(5, repetida(), None, 8.0));
        l.push(linha(6, repetida(), None, 8.0));
        assert!(empacou(&l, 4, 3).unwrap().contains("repetiu"));
    }

    #[test]
    fn ideia_repetida_por_descricao_ou_blocos() {
        let p = |d: &str, depois: &str| Proposta {
            descricao: d.into(),
            blocos: vec![Bloco {
                arquivo: "a.rs".into(),
                antes: "x".into(),
                depois: depois.into(),
            }],
            problema: String::new(),
            porque: String::new(),
            previsao: None,
        };
        let tentadas = vec![p("Troca o laço por iterador!", "y")];
        assert!(repetida(&p("troca o laço por iterador", "z"), &tentadas));
        assert!(repetida(&p("outra coisa", "y"), &tentadas));
        assert!(!repetida(&p("outra coisa", "z"), &tentadas));
    }
}
