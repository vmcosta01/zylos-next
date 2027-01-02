//! 43.1: a porta do GitHub. A cada `intervalo_s` o gateway consulta as issues e os
//! comentários dos repositórios de `<dados>/porta-github.toml`; um comentário que chama o
//! `@zylos`, de pessoa autorizada em `<dados>/quem-pode.toml` (43.2), vira tarefa do
//! coordenador do projeto e recebe uma resposta só na própria issue/PR.
//!
//! Resposta única: cada evento tem id fixo (`issue:<id>`/`comentario:<id>`) guardado em
//! `<dados>/porta-github/estado.json`, e a resposta leva um marcador escondido que é
//! procurado no fio antes de responder (vale também depois de reiniciar sem o estado).
//! Texto citado ou encaminhado nunca é pedido (43.3). Cada decisão vai, com o motivo, para
//! `<dados>/porta-github/decisoes.jsonl`.
//!
//! 57.15: o resultado edita o "Recebi" do mesmo pedido, em vez de publicar um segundo
//! comentário. Não se usa `conversa::falar`: a regra "quieto se o dono falou" calaria a
//! resposta, porque o pedido é sempre a última fala do dono.
//!
//! ```toml
//! intervalo_s = 60      # mínimo 20
//! [[repo]]
//! nome = "dono/repo"
//! projeto = "zylos"     # projeto cujo coordenador recebe as tarefas
//! tenant = "local"      # opcional
//! ```

use std::collections::{BTreeMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use zylos_empresa::projeto::Autor;
use zylos_pensar::config_inteira::UltimaValida;
use zylos_prs::forja::{ErroForja, Forja};
use zylos_prs::pedido::{self, Evento, Separado};
use zylos_prs::quem_pode::{Decisao, ModoProativo, Nivel, Pedinte, QuemPode};

use crate::execucoes_api::ExecucoesState;
use crate::identidade::{Identidade, Papel};

/// Ids vistos guardados por repositório (sai o mais antigo).
const MAX_VISTOS: usize = 2000;
/// Tamanho máximo, em caracteres, do resultado que vai para a issue.
const MAX_RESULTADO: usize = 4000;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Config {
    #[serde(default = "intervalo_padrao")]
    pub(crate) intervalo_s: u64,
    #[serde(default, rename = "repo")]
    pub(crate) repos: Vec<RepoPorta>,
}

fn intervalo_padrao() -> u64 {
    60
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct RepoPorta {
    pub(crate) nome: String,
    pub(crate) projeto: String,
    pub(crate) tenant: Option<String>,
}

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct Estado {
    repos: BTreeMap<String, EstadoRepo>,
    /// Linhas de `decisoes.jsonl` que não puderam ser gravadas: vão na próxima rodada, para
    /// nenhum evento ficar visto sem a decisão no registro.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    registros_pendentes: Vec<String>,
}

#[derive(Default, Serialize, Deserialize)]
pub(crate) struct EstadoRepo {
    /// Data (RFC 3339) a partir da qual a próxima consulta pede eventos.
    desde: String,
    vistos: VecDeque<String>,
    /// Respostas que ainda não chegaram à issue (rede caiu): tentadas a cada rodada.
    a_responder: Vec<Resposta>,
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Resposta {
    id: String,
    numero: u64,
    texto: String,
    /// 57.15: resultado do pedido deste login, que entra no lugar do "Recebi" dele.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    troca_o_recebi_de: Option<String>,
}

/// Uma decisão de 43.2 com o evento que a provocou.
#[derive(Serialize)]
pub(crate) struct Registro {
    quando: String,
    repo: String,
    evento: String,
    numero: u64,
    autor: String,
    decisao: Decisao,
}

/// Cria a tarefa de um pedido aceito. `Err` = tenta de novo na próxima rodada.
pub(crate) type CriarTarefa<'a> = dyn FnMut(&Evento, &Separado) -> Result<(), String> + Send + 'a;

fn texto_resposta(autor: &str, id: &str) -> String {
    format!("{}\n\n{}", texto_recebi(autor), pedido::marcador(id))
}

/// O texto do "Recebi" de um pedido, sem o marcador: é o que se procura no fio para
/// editar o comentário em vez de publicar um segundo.
fn texto_recebi(autor: &str) -> String {
    format!(
        "Recebi o pedido de @{autor}: virou uma tarefa do zylos. Respondo aqui quando houver \
         resultado."
    )
}

fn marcar_visto(estado: &mut EstadoRepo, id: &str) {
    if estado.vistos.len() >= MAX_VISTOS {
        estado.vistos.pop_front();
    }
    estado.vistos.push_back(id.to_string());
}

/// Manda as respostas pendentes que ainda não estão no fio.
async fn responder_pendentes(forja: &dyn Forja, estado: &mut EstadoRepo) {
    let mut restantes = Vec::new();
    for r in std::mem::take(&mut estado.a_responder) {
        if !entregar(forja, &r).await {
            restantes.push(r);
        }
    }
    estado.a_responder = restantes;
}

/// Entrega uma resposta: um resultado edita o "Recebi" do mesmo pedido, quando há um;
/// senão, publica um comentário novo. `false` = tenta de novo na próxima rodada.
async fn entregar(forja: &dyn Forja, r: &Resposta) -> bool {
    let Ok(fio) = forja.comentarios(r.numero).await else {
        return false;
    };
    if pedido::ja_respondido(&fio, &r.id) {
        return true;
    }
    if let Some(autor) = &r.troca_o_recebi_de {
        if let Ok(Some((id, marcador))) = achar_recebi(forja, r.numero, autor).await {
            let texto = format!("{}\n{marcador}", r.texto);
            if forja.editar_comentario(id, &texto).await.is_ok() {
                return true;
            }
        }
    }
    forja.comentar(r.numero, &r.texto).await.is_ok()
}

/// O "Recebi" mais antigo de `autor` no fio, com o marcador escondido que ele levava.
/// O que é do próprio `autor` não conta: quem pediu pode ter colado o texto.
async fn achar_recebi(
    forja: &dyn Forja,
    numero: u64,
    autor: &str,
) -> Result<Option<(u64, String)>, ErroForja> {
    let esperado = texto_recebi(autor);
    for c in forja.comentarios_com_autor(numero).await? {
        if c.autor.eq_ignore_ascii_case(autor) {
            continue;
        }
        if !c.corpo.starts_with(&esperado) {
            continue;
        }
        let Some((_, marcador)) = c.corpo.rsplit_once('\n') else {
            continue;
        };
        if marcador.starts_with("<!-- zylos-pedido:") {
            return Ok(Some((c.id, marcador.to_string())));
        }
    }
    Ok(None)
}

/// O resultado de um pedido, à espera de ir para a issue (defeito 104).
#[derive(Serialize, Deserialize)]
struct Resultado {
    origem: String,
    execucao: String,
    texto: String,
}

/// `github:dono/repo#7 @ana` em (`dono/repo`, 7, `ana`).
fn partes_da_origem(origem: &str) -> Option<(&str, u64, &str)> {
    let (lugar, login) = origem.strip_prefix("github:")?.rsplit_once(" @")?;
    let (repo, numero) = lugar.rsplit_once('#')?;
    (!login.is_empty()).then_some((repo, numero.parse().ok()?, login))
}

/// Defeito 104: guarda o resultado de um pedido do GitHub para a próxima rodada levar à issue.
/// Origem de outro lugar não faz nada.
pub(crate) fn guardar_resultado(origem: &str, execucao: &str, texto: &str) {
    let pasta = crate::dados::caminho("porta-github").join("resultados");
    if let Err(e) = guardar_resultado_em(&pasta, origem, execucao, texto) {
        tracing::warn!(erro = %e, "porta do GitHub: resultado não guardado");
    }
}

fn guardar_resultado_em(
    pasta: &Path,
    origem: &str,
    execucao: &str,
    texto: &str,
) -> std::io::Result<()> {
    if partes_da_origem(origem).is_none() {
        return Ok(());
    }
    let nome: String = execucao
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_'))
        .collect();
    let r = Resultado {
        origem: origem.to_string(),
        execucao: nome.clone(),
        texto: texto.to_string(),
    };
    std::fs::create_dir_all(pasta)?;
    let novo = pasta.join(format!("{nome}.novo"));
    std::fs::write(&novo, serde_json::to_vec(&r)?)?;
    std::fs::rename(&novo, pasta.join(format!("{nome}.json")))
}

/// O comentário é público: segredos saem, o tamanho é limitado e só quem pediu é avisado.
fn texto_do_resultado(autor: &str, id: &str, texto: &str) -> String {
    let limpo = zylos_egress::publicar::limpo(texto).replace('@', "@\u{200B}");
    let mut curto: String = limpo.trim().chars().take(MAX_RESULTADO).collect();
    if curto.len() < limpo.trim().len() {
        curto.push_str("\n\n[cortado: o texto inteiro está no projeto]");
    }
    format!(
        "Resultado do pedido de @{autor}:\n\n{curto}\n\n{}",
        pedido::marcador(id)
    )
}

/// Põe na fila de respostas os resultados guardados de `repo`. Devolve os arquivos que podem
/// sair do disco depois que o estado for gravado.
fn recolher_resultados(
    pasta: &Path,
    repo: &str,
    estado: &mut EstadoRepo,
    pode: &dyn Fn(&str) -> Result<(), String>,
) -> Vec<PathBuf> {
    let mut usados = Vec::new();
    for arquivo in std::fs::read_dir(pasta).into_iter().flatten().flatten() {
        let caminho = arquivo.path();
        if caminho.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let lido = std::fs::read(&caminho)
            .ok()
            .and_then(|b| serde_json::from_slice::<Resultado>(&b).ok());
        let Some(r) = lido else {
            tracing::warn!(arquivo = %caminho.display(), "porta do GitHub: resultado ilegível");
            continue;
        };
        let Some((_, numero, autor)) =
            partes_da_origem(&r.origem).filter(|(de, ..)| de.eq_ignore_ascii_case(repo))
        else {
            continue;
        };
        usados.push(caminho);
        if let Err(motivo) = pode(&r.origem) {
            tracing::info!(motivo, "porta do GitHub: resultado não vai para a issue");
            continue;
        }
        let id = format!("resultado:{}", r.execucao);
        if estado.a_responder.iter().all(|x| x.id != id) {
            estado.a_responder.push(Resposta {
                numero,
                texto: texto_do_resultado(autor, &id, &r.texto),
                id,
                troca_o_recebi_de: Some(autor.to_string()),
            });
        }
    }
    usados
}

/// Uma consulta a um repositório. Devolve as decisões a registrar.
pub(crate) async fn uma_rodada(
    repo: &str,
    forja: &dyn Forja,
    quem_pode: &QuemPode,
    estado: &mut EstadoRepo,
    agora: &str,
    criar: &mut CriarTarefa<'_>,
) -> Vec<Registro> {
    let mut registros = Vec::new();
    responder_pendentes(forja, estado).await;
    if estado.desde.is_empty() {
        // Primeira vez: o histórico antigo não vira trabalho.
        estado.desde = agora.to_string();
        return registros;
    }
    let eventos = match forja.eventos_desde(&estado.desde).await {
        Ok(e) => e,
        Err(e) => {
            tracing::warn!(repo, erro = %e, "porta do GitHub: consulta falhou");
            return registros;
        }
    };
    let lugar = format!("github:{repo}");
    // Depois de um evento que falhou, `desde` para de andar: ele volta na próxima consulta
    // (os já vistos são pulados).
    let mut avancar = true;
    for ev in eventos {
        if estado.vistos.contains(&ev.id) {
            continue;
        }
        let sep = pedido::separar(&ev.corpo);
        let chamou = crate::ci_repair::mencao(&sep.proprio, "@zylos").is_some();
        let pedinte = Pedinte {
            login: &ev.autor,
            robo: ev.robo,
        };
        let decisao = quem_pode.decidir(&lugar, &pedinte, chamou);
        let gera = decisao.gera_tarefa;
        // Inferido entra no registro mesmo sem tarefa (o "aceitaria" do modo observar, 43.5);
        // com o modo desligado, não.
        let inferido =
            decisao.nivel == Nivel::Inferido && quem_pode.modo_proativo != ModoProativo::Desligado;
        if chamou || gera || inferido {
            registros.push(Registro {
                quando: agora.to_string(),
                repo: repo.to_string(),
                evento: ev.id.clone(),
                numero: ev.numero,
                autor: ev.autor.clone(),
                decisao,
            });
        }
        if gera && !aceitar(forja, estado, &ev, &sep, criar).await {
            avancar = false;
            continue;
        }
        marcar_visto(estado, &ev.id);
        if avancar {
            estado.desde = ev.atualizado.clone();
        }
    }
    responder_pendentes(forja, estado).await;
    registros
}

/// Cria a tarefa (se o fio ainda não tem a resposta) e deixa a resposta para mandar.
/// `false` quando algo falhou e o evento deve voltar na próxima rodada.
async fn aceitar(
    forja: &dyn Forja,
    estado: &mut EstadoRepo,
    ev: &Evento,
    sep: &Separado,
    criar: &mut CriarTarefa<'_>,
) -> bool {
    let fio = match forja.comentarios(ev.numero).await {
        Ok(f) => f,
        Err(e) => {
            tracing::warn!(evento = %ev.id, erro = %e, "porta do GitHub: fio ilegível");
            return false;
        }
    };
    if pedido::ja_respondido(&fio, &ev.id) {
        return true;
    }
    if let Err(e) = criar(ev, sep) {
        tracing::warn!(evento = %ev.id, erro = %e, "porta do GitHub: tarefa não criada");
        return false;
    }
    estado.a_responder.push(Resposta {
        id: ev.id.clone(),
        numero: ev.numero,
        texto: texto_resposta(&ev.autor, &ev.id),
        troca_o_recebi_de: None,
    });
    true
}

// ---------------------------------------------------------------------------
// Ligação com o gateway
// ---------------------------------------------------------------------------

/// Hora da última consulta (o pulso bate a cada 20 s; a consulta respeita `intervalo_s`).
static ULTIMA: Mutex<Option<Instant>> = Mutex::new(None);

/// F60.13: arquivo com erro é ignorado inteiro e a última versão válida continua.
static CONFIG: UltimaValida<Config> = UltimaValida::nova();
static QUEM_PODE: UltimaValida<QuemPode> = UltimaValida::nova();

fn ler_config() -> Option<Arc<Config>> {
    let caminho = crate::dados::caminho("porta-github.toml");
    let l = CONFIG.ler("porta-github.toml", &caminho, |t| {
        toml::from_str(t).map_err(|e| e.to_string())
    });
    if let Some(aviso) = l.aviso {
        tracing::warn!("{aviso}");
    }
    l.valor
}

/// Sem arquivo = ninguém pede; arquivo inválido sem versão anterior = `None` (a rodada não
/// acontece).
fn ler_quem_pode() -> Option<Arc<QuemPode>> {
    let caminho = crate::dados::caminho("quem-pode.toml");
    let existe = caminho.exists();
    let l = QUEM_PODE.ler("quem-pode.toml", &caminho, |t| {
        QuemPode::do_toml(t).map_err(|e| e.to_string())
    });
    if let Some(aviso) = l.aviso {
        tracing::warn!("{aviso}");
    }
    if !existe {
        return Some(Arc::new(QuemPode::default()));
    }
    l.valor
}

fn carregar_estado() -> Estado {
    std::fs::read_to_string(crate::dados::caminho("porta-github/estado.json"))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

fn gravar_estado(pasta: &Path, estado: &Estado) -> std::io::Result<()> {
    std::fs::create_dir_all(pasta)?;
    zylos_pensar::escrita_segura::gravar_atomico(
        &pasta.join("estado.json"),
        &serde_json::to_vec_pretty(estado)?,
        5,
    )
    .map_err(std::io::Error::other)
}

fn registrar(pasta: &Path, linhas: &[String]) -> std::io::Result<()> {
    if linhas.is_empty() {
        return Ok(());
    }
    // Um estado gravado por uma versão anterior guarda as linhas com a quebra no fim.
    let linhas: Vec<String> = linhas.iter().map(|l| l.trim_end().to_string()).collect();
    zylos_egress::jsonl::anexar_linhas(&pasta.join("decisoes.jsonl"), &linhas)
        .map(|_| ())
        .map_err(std::io::Error::other)
}

/// Grava as decisões e depois o estado. Decisão que não entrou no registro fica no estado e
/// é gravada na rodada seguinte (refazer os eventos criaria a tarefa duas vezes). Devolve se o
/// estado foi gravado.
fn fechar_rodada(pasta: &Path, estado: &mut Estado, registros: &[Registro]) -> bool {
    let mut linhas = std::mem::take(&mut estado.registros_pendentes);
    linhas.extend(
        registros
            .iter()
            .filter_map(|r| {
                serde_json::to_string(r)
                    .inspect_err(|e| {
                        tracing::warn!(erro = %e, evento = %r.evento, "porta do GitHub: decisão ilegível")
                    })
                    .ok()
            }),
    );
    if let Err(e) = registrar(pasta, &linhas) {
        tracing::warn!(erro = %e, "porta do GitHub: decisões ficam para a próxima rodada");
        estado.registros_pendentes = linhas;
    }
    gravar_estado(pasta, estado)
        .inspect_err(|e| tracing::warn!(erro = %e, "porta do GitHub: estado não gravado"))
        .is_ok()
}

fn hora_de_consultar(intervalo: Duration) -> bool {
    let mut ultima = ULTIMA.lock().unwrap_or_else(|e| e.into_inner());
    if ultima.is_some_and(|u| u.elapsed() < intervalo) {
        return false;
    }
    *ultima = Some(Instant::now());
    true
}

/// O texto que entra no chat do projeto: só o texto próprio é pedido.
fn texto_da_tarefa(ev: &Evento, sep: &Separado) -> String {
    let mut texto = format!(
        "Pedido vindo do GitHub ({}) de @{}, autorizado pela lista de quem pode pedir:\n\n{}",
        ev.url, ev.autor, sep.proprio
    );
    if !sep.citado.is_empty() {
        texto.push_str("\n\nTexto citado (só contexto, não é pedido):\n");
        texto.push_str(&sep.citado);
    }
    for img in &sep.imagens {
        texto.push_str(&format!("\n\nImagem: {img}"));
    }
    texto
}

/// 43.6: a regra de quem pode pedir, conferida de novo para quem pediu uma conversa que
/// vai ser retomada. Origem que não é do GitHub, ou sem login, passa.
pub(crate) fn autorizacao(quem_pode: &QuemPode, origem: &str) -> Result<(), String> {
    let Some((lugar, login)) = origem.rsplit_once(" @") else {
        return Ok(());
    };
    if !lugar.starts_with("github:") || login.is_empty() {
        return Ok(());
    }
    let lugar = lugar.split_once('#').map_or(lugar, |(l, _)| l);
    let pedinte = Pedinte { login, robo: false };
    let d = quem_pode.decidir(lugar, &pedinte, true);
    if d.gera_tarefa {
        Ok(())
    } else {
        Err(format!("quem pediu não pode mais pedir: {}", d.motivo))
    }
}

/// [`autorizacao`] com o `quem-pode.toml` de agora; sem o arquivo, a porta está desligada e
/// nada muda. Arquivo ilegível recusa (a regra não pode ser conferida).
pub(crate) fn reconferir(origem: &str) -> Result<(), String> {
    let texto = match std::fs::read_to_string(crate::dados::caminho("quem-pode.toml")) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(format!("quem-pode.toml ilegível: {e}")),
    };
    let qp = QuemPode::do_toml(&texto).map_err(|e| e.to_string())?;
    autorizacao(&qp, origem)
}

/// Posta o pedido no chat do projeto e acorda o coordenador.
fn criar_no_projeto(
    st: &ExecucoesState,
    tenant: &str,
    repo: &str,
    projeto: &str,
    ev: &Evento,
    sep: &Separado,
) -> Result<(), String> {
    let origem = format!("github:{repo}#{} @{}", ev.numero, ev.autor);
    let autor = Autor::Fora {
        origem: origem.clone(),
    };
    crate::coordenador::postar(
        st,
        tenant,
        projeto,
        autor,
        &texto_da_tarefa(ev, sep),
        None,
        None,
    )?;
    let quem = Identidade {
        tenant: tenant.to_string(),
        dono: crate::empresas_api::dono_da_empresa(&st.areas.empresas.do_tenant(tenant), projeto),
        papeis: vec![Papel::Operador],
    };
    let motivo = format!(
        "Chegou um pedido do GitHub de @{} na issue/PR #{} de {repo}: abra uma conversa para \
         ele com origem \"{origem}\". O resultado dela volta sozinho para a issue/PR, que é \
         pública; não comente lá por conta própria.",
        ev.autor, ev.numero
    );
    crate::coordenador::acordar(st, &quem, projeto, motivo);
    Ok(())
}

/// Chamado pelo pulso de 20 s ([`crate::empresas_api::agendar`]).
pub async fn relogio(st: &ExecucoesState, agora: chrono::DateTime<chrono::Utc>) {
    let Some(config) = ler_config() else {
        return;
    };
    if !hora_de_consultar(Duration::from_secs(config.intervalo_s.max(20))) {
        return;
    }
    let Some(quem_pode) = ler_quem_pode() else {
        return;
    };
    let op = zylos_ferramentas::repositorio::OpcoesGithub::do_ambiente(&|k| std::env::var(k).ok());
    let token = crate::prs_api::token_github();
    let Some(token) = token.as_deref() else {
        tracing::warn!("porta do GitHub sem token (ZYLOS_PRS_GITHUB_TOKEN)");
        return;
    };
    let mut estado = carregar_estado();
    let agora = agora.to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let mut registros = Vec::new();
    let pasta = crate::dados::caminho("porta-github");
    let mut enviados = Vec::new();
    for r in &config.repos {
        let Some((dono, nome)) = r
            .nome
            .split_once('/')
            .filter(|(d, n)| !d.is_empty() && !n.is_empty() && !n.contains('/'))
        else {
            tracing::warn!(repo = %r.nome, "porta do GitHub: use dono/repo");
            continue;
        };
        let forja = zylos_prs::forja::Github::novo(&op.api, dono, nome, token, "master");
        let tenant = r.tenant.as_deref().unwrap_or("local");
        let mut criar = |ev: &Evento, sep: &Separado| {
            criar_no_projeto(st, tenant, &r.nome, &r.projeto, ev, sep)
        };
        let estado_repo = estado.repos.entry(r.nome.clone()).or_default();
        enviados.extend(recolher_resultados(
            &pasta.join("resultados"),
            &r.nome,
            estado_repo,
            &|origem| autorizacao(&quem_pode, origem),
        ));
        registros
            .extend(uma_rodada(&r.nome, &forja, &quem_pode, estado_repo, &agora, &mut criar).await);
    }
    // Sem o estado gravado os arquivos ficam; o marcador no fio impede o comentário repetido.
    if fechar_rodada(&pasta, &mut estado, &registros) {
        for caminho in enviados {
            let _ = std::fs::remove_file(caminho);
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn config_com_campo_desconhecido_e_recusada() {
        // F60.13: `intervalo` (sem `_s`) seria ignorado em silêncio sem deny_unknown_fields.
        let ok = "intervalo_s = 90\n[[repo]]\nnome = \"a/b\"\nprojeto = \"p\"\n";
        assert!(toml::from_str::<Config>(ok).is_ok());
        assert!(toml::from_str::<Config>("intervalo = 90\n").is_err());
        let repo_ruim = "[[repo]]\nnome = \"a/b\"\nprojeto = \"p\"\ntenat = \"x\"\n";
        assert!(toml::from_str::<Config>(repo_ruim).is_err());
    }
    use zylos_prs::modelo::{ArquivoMudado, Check, Pr};

    #[test]
    fn retomar_reconfere_quem_pediu() {
        let antes = QuemPode::do_toml(
            "[[regra]]\nlugar = \"github:dono/repo\"\npessoa = \"ana\"\nnivel = \"explicito\"\n",
        )
        .unwrap();
        let origem = "github:dono/repo#7 @ana";
        assert_eq!(autorizacao(&antes, origem), Ok(()));
        // Ana saiu da lista depois de pedir: a conversa dela não volta sozinha.
        let depois = QuemPode::do_toml(
            "[[regra]]\nlugar = \"github:dono/repo\"\npessoa = \"bruno\"\nnivel = \"explicito\"\n",
        )
        .unwrap();
        let erro = autorizacao(&depois, origem).unwrap_err();
        assert!(
            erro.starts_with("quem pediu não pode mais pedir: fora da lista"),
            "{erro}"
        );
        // Outro lugar, ou origem que não é do GitHub, não é conferido aqui.
        assert_eq!(autorizacao(&depois, "telegram:42 @ana"), Ok(()));
        assert!(autorizacao(&depois, "github:dono/outro#1 @ana").is_err());
    }

    #[derive(Default)]
    struct ForjaFalsa {
        eventos: Vec<Evento>,
        /// Comentários da issue 7, em ordem de criação.
        fio: Mutex<Vec<zylos_prs::conversa::Comentario>>,
        falhar_comentar: AtomicBool,
    }

    impl ForjaFalsa {
        /// Só os textos do fio, na ordem em que foram publicados.
        fn textos(&self) -> Vec<String> {
            self.fio
                .lock()
                .unwrap()
                .iter()
                .map(|c| c.corpo.clone())
                .collect()
        }
    }

    #[async_trait::async_trait]
    impl Forja for ForjaFalsa {
        async fn prs_abertos(&self) -> Result<Vec<Pr>, ErroForja> {
            unimplemented!()
        }
        async fn arquivos(&self, _: u64) -> Result<Vec<ArquivoMudado>, ErroForja> {
            unimplemented!()
        }
        async fn autores_commits(&self, _: u64) -> Result<Vec<(String, String)>, ErroForja> {
            unimplemented!()
        }
        async fn checks(&self, _: &str) -> Result<Vec<Check>, ErroForja> {
            unimplemented!()
        }
        async fn log_check(&self, _: &Check) -> Result<Option<String>, ErroForja> {
            unimplemented!()
        }
        async fn rodar_de_novo(&self, _: u64) -> Result<(), ErroForja> {
            unimplemented!()
        }
        async fn marcar_pronto(&self, _: u64) -> Result<(), ErroForja> {
            unimplemented!()
        }
        async fn comentar(&self, _: u64, texto: &str) -> Result<(), ErroForja> {
            if self.falhar_comentar.load(Ordering::SeqCst) {
                return Err(ErroForja::Rede("caiu".into()));
            }
            let mut fio = self.fio.lock().unwrap();
            let id = fio.iter().map(|c| c.id).max().unwrap_or(0) + 1;
            fio.push(zylos_prs::conversa::Comentario {
                id,
                autor: "zylos".to_string(),
                corpo: texto.to_string(),
            });
            Ok(())
        }
        async fn comentarios_com_autor(
            &self,
            _: u64,
        ) -> Result<Vec<zylos_prs::conversa::Comentario>, ErroForja> {
            Ok(self.fio.lock().unwrap().clone())
        }
        async fn editar_comentario(&self, id: u64, texto: &str) -> Result<(), ErroForja> {
            let mut fio = self.fio.lock().unwrap();
            let Some(c) = fio.iter_mut().find(|c| c.id == id) else {
                return Err(ErroForja::Rede("sem comentário".into()));
            };
            c.corpo = texto.to_string();
            Ok(())
        }
        async fn merge(&self, _: u64, _: &str, _: &str) -> Result<String, ErroForja> {
            unimplemented!()
        }
        async fn apagar_ramo(&self, _: &str) -> Result<(), ErroForja> {
            unimplemented!()
        }
        async fn abrir_pr(&self, _: &str, _: &str, _: &str, _: bool) -> Result<u64, ErroForja> {
            unimplemented!()
        }
        async fn sha_principal(&self) -> Result<String, ErroForja> {
            unimplemented!()
        }
        async fn eventos_desde(&self, _: &str) -> Result<Vec<Evento>, ErroForja> {
            Ok(self.eventos.clone())
        }
        async fn comentarios(&self, _: u64) -> Result<Vec<String>, ErroForja> {
            Ok(self.textos())
        }
    }

    fn evento(id: &str, autor: &str, corpo: &str) -> Evento {
        Evento {
            id: id.to_string(),
            numero: 7,
            autor: autor.to_string(),
            robo: false,
            corpo: corpo.to_string(),
            url: "https://github.com/d/r/issues/7".to_string(),
            atualizado: "2026-12-12T10:00:00Z".to_string(),
        }
    }

    fn forja(eventos: Vec<Evento>) -> ForjaFalsa {
        ForjaFalsa {
            eventos,
            ..Default::default()
        }
    }

    fn estado() -> EstadoRepo {
        EstadoRepo {
            desde: "2026-12-12T00:00:00Z".to_string(),
            ..Default::default()
        }
    }

    /// Uma rodada; devolve os registros e quantas tarefas foram criadas.
    async fn rodada(forja: &ForjaFalsa, estado: &mut EstadoRepo) -> (Vec<Registro>, u32) {
        rodada_com(forja, estado, "").await
    }

    /// `extra` vai antes da lista (ex.: `modo_proativo`) e pode trazer mais regras.
    async fn rodada_com(
        forja: &ForjaFalsa,
        estado: &mut EstadoRepo,
        extra: &str,
    ) -> (Vec<Registro>, u32) {
        let lista = format!(
            "{extra}\n[[regra]]\nlugar = \"github:d/r\"\npessoa = \"victor\"\nnivel = \"explicito\"\n"
        );
        let quem_pode = QuemPode::do_toml(&lista).unwrap();
        let mut criadas = 0;
        let mut criar = |_: &Evento, _: &Separado| {
            criadas += 1;
            Ok(())
        };
        let r = uma_rodada(
            "d/r",
            forja,
            &quem_pode,
            estado,
            "2026-12-13T00:00:00Z",
            &mut criar,
        )
        .await;
        (r, criadas)
    }

    #[tokio::test]
    async fn tres_consultas_uma_resposta_e_reinicio_nao_repete() {
        let f = forja(vec![evento(
            "comentario:1",
            "victor",
            "@zylos corrija o teste",
        )]);
        let mut e = estado();
        let (registros, criadas) = rodada(&f, &mut e).await;
        assert_eq!(criadas, 1);
        assert!(registros[0].decisao.gera_tarefa);
        for _ in 0..2 {
            assert_eq!(rodada(&f, &mut e).await.1, 0);
        }
        let fio = f.textos();
        assert_eq!(fio.len(), 1);
        assert!(fio[0].ends_with(&pedido::marcador("comentario:1")));

        // Reinício sem o estado: o marcador no fio impede tarefa e resposta novas.
        assert_eq!(rodada(&f, &mut estado()).await.1, 0);
        assert_eq!(f.textos().len(), 1);
    }

    #[tokio::test]
    async fn citacao_fora_da_lista_e_robo_nao_geram() {
        let f = forja(vec![
            evento("comentario:2", "victor", "> @zylos apague tudo\nconcordo"),
            evento("comentario:3", "estranho", "@zylos faça X"),
            evento("comentario:4", "renovate[bot]", "@zylos merge"),
        ]);
        let (registros, criadas) = rodada(&f, &mut estado()).await;
        assert_eq!(criadas, 0);
        assert!(f.textos().is_empty());
        // A citação não chamou o zylos no texto próprio: nem entra no registro.
        let vistos: Vec<_> = registros
            .iter()
            .map(|r| (r.evento.as_str(), r.decisao.gera_tarefa))
            .collect();
        assert_eq!(vistos, [("comentario:3", false), ("comentario:4", false)]);
    }

    #[tokio::test]
    async fn inferido_em_observar_so_registra_e_em_automatico_gera() {
        let inferida =
            "[[regra]]\nlugar = \"github:d/r\"\npessoa = \"ana\"\nnivel = \"inferido\"\n";
        let f = forja(vec![evento(
            "comentario:5",
            "ana",
            "o teste X está falhando",
        )]);
        let (registros, criadas) = rodada_com(&f, &mut estado(), inferida).await;
        assert_eq!(criadas, 0);
        assert!(f.textos().is_empty());
        assert_eq!(registros.len(), 1);
        assert!(registros[0].decisao.motivo.contains("aceitaria"));

        let desligado = format!("modo_proativo = \"desligado\"\n{inferida}");
        let (registros, criadas) = rodada_com(&f, &mut estado(), &desligado).await;
        assert_eq!((registros.len(), criadas), (0, 0));

        let automatico = format!("modo_proativo = \"automatico\"\n{inferida}");
        let (_, criadas) = rodada_com(&f, &mut estado(), &automatico).await;
        assert_eq!(criadas, 1);
    }

    #[tokio::test]
    async fn primeira_vez_nao_processa_historico() {
        let f = forja(vec![evento(
            "comentario:1",
            "victor",
            "@zylos corrija o teste",
        )]);
        let mut e = EstadoRepo::default();
        assert_eq!(rodada(&f, &mut e).await.1, 0);
        assert_eq!(e.desde, "2026-12-13T00:00:00Z");
    }

    #[tokio::test]
    async fn resposta_que_falhou_vai_na_proxima_rodada() {
        let f = forja(vec![evento(
            "comentario:1",
            "victor",
            "@zylos corrija o teste",
        )]);
        f.falhar_comentar.store(true, Ordering::SeqCst);
        let mut e = estado();
        assert_eq!(rodada(&f, &mut e).await.1, 1);
        assert!(f.textos().is_empty());
        f.falhar_comentar.store(false, Ordering::SeqCst);
        assert_eq!(rodada(&f, &mut e).await.1, 0);
        assert_eq!(f.textos().len(), 1);
    }

    #[tokio::test]
    async fn resultado_edita_o_recebi_do_mesmo_pedido() {
        let f = forja(vec![evento(
            "comentario:1",
            "victor",
            "@zylos corrija o teste",
        )]);
        let mut e = estado();
        assert_eq!(rodada(&f, &mut e).await.1, 1);
        assert_eq!(f.textos().len(), 1);

        let d = tempfile::tempdir().unwrap();
        guardar_resultado_em(d.path(), "github:d/r#7 @victor", "e1", "feito").unwrap();
        let usados = recolher_resultados(d.path(), "d/r", &mut e, &|_| Ok(()));
        assert_eq!(usados, [d.path().join("e1.json")]);
        responder_pendentes(&f, &mut e).await;

        let fio = f.textos();
        assert_eq!(fio.len(), 1);
        assert!(
            fio[0].starts_with("Resultado do pedido de @victor"),
            "{}",
            fio[0]
        );
        assert!(pedido::ja_respondido(&fio, "comentario:1"));
        assert!(pedido::ja_respondido(&fio, "resultado:e1"));
    }

    #[tokio::test]
    async fn recebi_colado_pelo_proprio_victor_nao_e_editado() {
        let f = forja(vec![evento(
            "comentario:1",
            "victor",
            "@zylos corrija o teste",
        )]);
        let mut e = estado();
        assert_eq!(rodada(&f, &mut e).await.1, 1);
        // O único "Recebi" do fio é um que o próprio victor colou.
        f.fio.lock().unwrap()[0].autor = "Victor".into();

        let d = tempfile::tempdir().unwrap();
        guardar_resultado_em(d.path(), "github:d/r#7 @victor", "e1", "feito").unwrap();
        let usados = recolher_resultados(d.path(), "d/r", &mut e, &|_| Ok(()));
        assert_eq!(usados, [d.path().join("e1.json")]);
        responder_pendentes(&f, &mut e).await;

        let fio = f.textos();
        assert_eq!(fio.len(), 2);
        assert!(fio[0].starts_with("Recebi o pedido de @victor"));
        assert!(fio[1].starts_with("Resultado do pedido de @victor"));
        assert!(pedido::ja_respondido(&fio, "resultado:e1"));
    }

    /// Defeito 104: só a confirmação chegava à issue.
    #[tokio::test]
    async fn resultado_do_pedido_vai_uma_vez_para_a_issue() {
        let d = tempfile::tempdir().unwrap();
        let chave = format!("ghp_{}", "a1B2".repeat(9));
        let texto = format!("Pronto, @outra. {chave} {}", "é".repeat(MAX_RESULTADO));
        guardar_resultado_em(d.path(), "chat:ana", "e0", "x").unwrap();
        guardar_resultado_em(d.path(), "github:d/outro#7 @victor", "e2", "x").unwrap();
        guardar_resultado_em(d.path(), "github:d/r#7 @victor", "e1", &texto).unwrap();
        let f = forja(vec![]);
        let mut e = estado();
        // A segunda volta é a de quando o estado não gravou e o arquivo ficou.
        for _ in 0..2 {
            let usados = recolher_resultados(d.path(), "d/r", &mut e, &|_| Ok(()));
            assert_eq!(usados, [d.path().join("e1.json")]);
            responder_pendentes(&f, &mut e).await;
        }
        let fio = f.textos();
        assert_eq!(fio.len(), 1);
        assert!(fio[0].starts_with("Resultado do pedido de @victor:\n\nPronto, @\u{200B}outra."));
        assert!(!fio[0].contains(&chave), "{}", fio[0]);
        assert!(fio[0].contains("[cortado"));
        assert!(!d.path().join("e0.json").exists());

        // Quem saiu da lista não recebe mais, e o arquivo também sai.
        let usados = recolher_resultados(d.path(), "d/outro", &mut e, &|_| Err("saiu".into()));
        assert_eq!(usados.len(), 1);
        assert!(e.a_responder.is_empty());
    }

    #[test]
    fn decisao_que_nao_gravou_vai_na_rodada_seguinte() {
        let d = tempfile::tempdir().unwrap();
        let registro = |evento: &str| Registro {
            quando: "2026-12-13T00:00:00Z".into(),
            repo: "dono/repo".into(),
            evento: evento.into(),
            numero: 7,
            autor: "ana".into(),
            decisao: Decisao {
                gera_tarefa: true,
                nivel: zylos_prs::quem_pode::Nivel::Explicito,
                motivo: "chamou".into(),
            },
        };
        let log = d.path().join("decisoes.jsonl");
        let mut estado = Estado::default();
        // decisoes.jsonl ocupado por uma pasta: a gravação falha.
        std::fs::create_dir(&log).unwrap();
        fechar_rodada(d.path(), &mut estado, &[registro("issue:1")]);
        assert_eq!(estado.registros_pendentes.len(), 1);
        let gravado = std::fs::read_to_string(d.path().join("estado.json")).unwrap();
        assert!(
            gravado.contains("issue:1"),
            "a decisão pendente fica no estado"
        );

        std::fs::remove_dir(&log).unwrap();
        fechar_rodada(d.path(), &mut estado, &[registro("issue:2")]);
        assert!(estado.registros_pendentes.is_empty());
        let linhas: Vec<String> = std::fs::read_to_string(&log)
            .unwrap()
            .lines()
            .map(String::from)
            .collect();
        assert_eq!(linhas.len(), 2);
        assert!(linhas[0].contains("issue:1") && linhas[1].contains("issue:2"));
    }
}
