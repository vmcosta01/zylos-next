//! As páginas que se escrevem (F89.7), ligadas às fontes e ao modelo.
//!
//! De 15 em 15 minutos, com a escrita ligada: junta as notas da pessoa, os documentos e as
//! conversas paradas há meia hora, e o bot escolhido lê o que é novo até o teto do dia. Nasce
//! desligada: quem liga escolhe o bot, porque o texto vai para o modelo dele (com a máscara da
//! F89.6). O fato que não é cópia da fonte passa por outro bot antes de entrar (F89.13).
//!
//! - `GET /api/v1/cerebro/escrita`: a configuração, a fila e o gasto de hoje.
//! - `PUT /api/v1/cerebro/escrita` `{ligada, bot, conferente, teto_usd}`.
//! - `POST /api/v1/cerebro/escrita/rodar`: roda agora, sem esperar.
//! - `GET /api/v1/cerebro/mudancas?dias=7`: o que o zylos escreveu.
//! - `POST /api/v1/cerebro/mudancas/:n/desfazer`.
//! - `GET /api/v1/cerebro/paginas/:id/provas`: cada fato da página com o trecho que o prova.
//! - `GET /api/v1/cerebro/donos`: os textos que têm um número da página de um cliente mas podem
//!   ser de outro. Esperam a pessoa dizer, em `POST /api/v1/cerebro/donos` `{fonte, cliente}`.
//! - `/api/v1/cerebro/saude`: a revisão de saúde (F89.9), em `saude.rs`.

#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

mod saude;

use std::collections::HashMap;
use std::path::Path as Caminho;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use axum::response::Response;
use axum::routing::{get, post};
use axum::{Json, Router};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_agente::TENANT_LOCAL;
use zylos_cerebro::cabecalho::Tipo;
use zylos_cerebro::corpo::Corpo;
use zylos_cerebro::escritor::donos::Duvida;
use zylos_cerebro::escritor::sentido::{Conferencia, Conferente};
use zylos_cerebro::escritor::{self, Escritor, Falha, Fonte, Rascunho, Redator, Rodada};
use zylos_cerebro::{quando, Erro};
use zylos_ferramentas::memoria::mascarar_texto;
use zylos_verification::sentido;

use crate::caderno_api::{do_cerebro, invalido, sem_permissao};
use zylos_egress::reservado;

use crate::cerebro_clientes::{Clientes, DeQuem};
use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;
use crate::threads_api::{MessageView, ThreadsStore};

const A_CADA: Duration = Duration::from_secs(15 * 60);
/// Conversa em andamento espera: o combinado ainda pode mudar.
const PARADA_HA_MIN: i64 = 30;
/// Letras por leitura. Texto maior vai em partes.
const PARTE: usize = 12_000;
/// Nota ou conversa menor que isto não tem o que virar fato.
const MINIMO: usize = 40;
const SAIDA_MAXIMA: u64 = 6_000;
/// Modelo sem preço na tabela conta por este valor, para o teto valer também para ele.
const CUSTO_SEM_PRECO_USD: f64 = 0.05;
const TETO_PADRAO_USD: f64 = 0.50;
const TETO_MAXIMO_USD: f64 = 50.0;
const SISTEMA: &str =
    "Você organiza o caderno de quem trabalha com muitos assuntos ao mesmo tempo. Só registra o \
     que está escrito na fonte.";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Ajuste {
    pub ligada: bool,
    pub bot: String,
    /// O bot que confere o que o primeiro escreveu. Vazio: ele mesmo, num pedido à parte.
    pub conferente: String,
    /// Por dia.
    pub teto_usd: f64,
}

impl Default for Ajuste {
    fn default() -> Self {
        Self {
            ligada: false,
            bot: String::new(),
            conferente: String::new(),
            teto_usd: TETO_PADRAO_USD,
        }
    }
}

impl Ajuste {
    fn quem_confere(&self) -> &str {
        match self.conferente.as_str() {
            "" => &self.bot,
            outro => outro,
        }
    }

    fn ler(pasta: &Caminho) -> Result<Self, Erro> {
        match std::fs::read(arquivo(pasta)) {
            Ok(b) => serde_json::from_slice(&b)
                .map_err(|e| Erro::Invalido(format!("ajuste da escrita: {e}"))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(e) => Err(e.into()),
        }
    }

    fn gravar(&self, pasta: &Caminho) -> Result<(), Erro> {
        let texto = serde_json::to_vec_pretty(self).map_err(|e| Erro::Invalido(e.to_string()))?;
        let destino = arquivo(pasta);
        let novo = destino.with_extension("json.novo");
        std::fs::write(&novo, texto)?;
        Ok(std::fs::rename(novo, destino)?)
    }
}

fn arquivo(pasta: &Caminho) -> std::path::PathBuf {
    pasta.join(".zylos").join("escrita.json")
}

#[derive(Clone)]
pub struct Escrita {
    st: ExecucoesState,
    threads: ThreadsStore,
}

impl Escrita {
    pub fn novo(st: ExecucoesState, threads: ThreadsStore) -> Self {
        Self { st, threads }
    }

    /// Fora das threads do servidor: lê e grava arquivos.
    async fn com<T: Send + 'static>(
        &self,
        tenant: &str,
        f: impl FnOnce(&Self, &str, &Escritor) -> Result<T, Erro> + Send + 'static,
    ) -> Result<T, Erro> {
        let (eu, tenant) = (self.clone(), tenant.to_string());
        tokio::task::spawn_blocking(move || {
            let escritor = eu.st.areas.cadernos.escritor(&tenant)?;
            f(&eu, &tenant, &escritor)
        })
        .await
        .map_err(|e| Erro::Invalido(e.to_string()))?
    }

    async fn ajuste(&self, tenant: &str) -> Result<Ajuste, Erro> {
        self.com(tenant, |eu, t, _| {
            Ajuste::ler(&eu.st.areas.cadernos.pasta_do_tenant(t))
        })
        .await
    }

    /// Põe na fila o que é novo e deixa o bot ler até o teto do dia.
    async fn rodar(&self, tenant: &str, ajuste: &Ajuste) -> Result<Rodada, Erro> {
        self.com(tenant, |eu, t, escritor| {
            let c = eu.colher(t, escritor)?;
            for fonte in &c.fontes {
                escritor.enfileirar(fonte)?;
            }
            escritor.guardar_duvidas(&c.duvidas)?;
            Ok(())
        })
        .await?;
        let leitor = self.pelo_bot(tenant, &ajuste.bot).await?;
        let conferente = self.pelo_bot(tenant, ajuste.quem_confere()).await?;
        let escritor = self
            .com(tenant, |eu, t, _| eu.st.areas.cadernos.escritor(t))
            .await?;
        let rodada = escritor
            .rodar(&leitor, &conferente, ajuste.teto_usd, &hoje())
            .await?;
        escritor.julgar(&leitor, ajuste.teto_usd, &hoje()).await?;
        Ok(rodada)
    }

    async fn pelo_bot(&self, tenant: &str, bot: &str) -> Result<PeloModelo, Erro> {
        let modelo = crate::execucoes_api::cerebro_do_bot(&self.st, tenant, bot)
            .await
            .map_err(|e| Erro::Invalido(format!("bot {bot}: {e}")))?;
        Ok(PeloModelo {
            modelo,
            precos: self.st.precos.clone(),
        })
    }

    fn colher(&self, tenant: &str, escritor: &Escritor) -> Result<Colheita, Erro> {
        let cerebro = self.st.areas.cadernos.do_tenant(tenant)?;
        let nomes = cerebro.clientes()?;
        let mut c = Colheita {
            clientes: self.st.areas.cadernos.conhecidos(tenant)?,
            ditos: escritor.donos()?,
            fontes: Vec::new(),
            duvidas: Vec::new(),
        };
        for cliente in nomes.iter().map(|c| Some(c.as_str())).chain([None]) {
            let paginas = cerebro.listar(cliente)?;
            let desta = paginas
                .into_iter()
                .filter(|p| p.tipo == Tipo::Nota && p.cliente.as_deref() == cliente);
            for p in desta {
                let id = format!("nota/{}", p.id);
                let versoes = cerebro.versoes(&p.id)?;
                // A linha é do dia da primeira versão que a tem.
                let escrita = |linha: &str| {
                    let v = versoes.iter().find(|v| v.texto.contains(linha))?;
                    dia_local(&v.quando)
                };
                let texto = Texto {
                    titulo: &p.titulo,
                    quando: &p.mudou_em,
                    corpo: &p.corpo,
                    escrita: &escrita,
                };
                em_partes(&mut c.fontes, &id, p.cliente, &texto);
            }
        }
        self.documentos(tenant, &mut c).map_err(Erro::Invalido)?;
        // Fora da instalação de uma pessoa só, a conversa de um não vira página de todos.
        if tenant == TENANT_LOCAL {
            self.conversas(&mut c)
                .map_err(|e| Erro::Invalido(format!("conversas: {e:?}")))?;
        }
        Ok(c)
    }

    fn documentos(&self, tenant: &str, colheita: &mut Colheita) -> Result<(), String> {
        let indice = self.st.areas.documentos.indice(tenant)?;
        for c in indice.colecoes()? {
            for d in indice.documentos(&c.nome)? {
                let texto = texto_do_documento(&indice, &c.nome, &d.nome)?;
                let titulo = format!("{} › {}", c.nome, d.nome);
                let id = format!("documento/{}/{}", c.nome, d.nome);
                if let Some(cliente) = colheita.de_quem(&id, &titulo, &texto) {
                    // `criado_em` é quando ele entrou no zylos: só vale a data que ele traz.
                    let dele = quando::data_do_documento(&texto);
                    let texto = Texto {
                        titulo: &titulo,
                        quando: &d.criado_em,
                        corpo: &texto,
                        escrita: &|_| dele,
                    };
                    em_partes(&mut colheita.fontes, &id, cliente, &texto);
                }
            }
        }
        Ok(())
    }

    /// Só o que a pessoa escreveu: o que o bot disse não prova nada.
    fn conversas(&self, colheita: &mut Colheita) -> Result<(), crate::threads_api::ThreadsError> {
        let quem = Identidade::local();
        let limite = chrono::Utc::now() - chrono::Duration::minutes(PARADA_HA_MIN);
        for t in self.threads.proprias(&quem)? {
            let parada = t
                .last_message_at
                .as_deref()
                .and_then(|d| chrono::DateTime::parse_from_rfc3339(d).ok())
                .is_some_and(|d| d < limite);
            if !parada {
                continue;
            }
            let dela = do_que_a_pessoa_disse(&self.threads, &t.id)?;
            let Some(ultima) = dela.last() else {
                continue;
            };
            let corpo = juntas(&dela);
            let id = format!("conversa/{}", t.id);
            if let Some(cliente) = colheita.de_quem(&id, &t.name, &corpo) {
                // A mesma linha dita em dois dias fica sem dia.
                let escrita = |linha: &str| {
                    let com_ela = dela.iter().filter(|m| m.content.contains(linha));
                    let mut dias = com_ela.map(|m| dia_local(&m.created_at));
                    let primeiro = dias.next()?;
                    primeiro.filter(|_| dias.all(|d| d == primeiro))
                };
                let texto = Texto {
                    titulo: &t.name,
                    quando: &ultima.created_at,
                    corpo: &corpo,
                    escrita: &escrita,
                };
                em_partes(&mut colheita.fontes, &id, cliente, &texto);
            }
        }
        Ok(())
    }
}

pub(crate) fn texto_do_documento(
    indice: &zylos_rag::Indice,
    colecao: &str,
    nome: &str,
) -> Result<String, String> {
    let pedacos = indice.pedacos_de(colecao, nome)?;
    let textos: Vec<String> = pedacos.into_iter().map(|p| p.texto).collect();
    Ok(textos.join("\n"))
}

/// As mensagens dela numa conversa.
fn do_que_a_pessoa_disse(
    threads: &ThreadsStore,
    id: &str,
) -> Result<Vec<MessageView>, crate::threads_api::ThreadsError> {
    let mut dela = threads.messages(&Identidade::local(), id)?;
    dela.retain(|m| m.role == "user");
    Ok(dela)
}

fn juntas(mensagens: &[MessageView]) -> String {
    let textos: Vec<&str> = mensagens.iter().map(|m| m.content.as_str()).collect();
    textos.join("\n\n")
}

struct Colheita {
    clientes: Clientes,
    /// O que a pessoa já disse de cada fonte em dúvida.
    ditos: HashMap<String, Option<String>>,
    fontes: Vec<Fonte>,
    duvidas: Vec<Duvida>,
}

impl Colheita {
    /// O cliente de um texto. `None`: cita mais de um, e não dá para saber de quem é cada parte,
    /// ou só a pessoa sabe dizer de quem é.
    fn de_quem(&mut self, id: &str, titulo: &str, texto: &str) -> Option<Option<String>> {
        match self.clientes.de_quem(&format!("{titulo} . {texto}")) {
            DeQuem::Ninguem => Some(None),
            DeQuem::Um(c) => Some(Some(c.to_string())),
            DeQuem::Varios(_) => None,
            DeQuem::Talvez(candidatos) => {
                self.duvidas.push(Duvida {
                    fonte: id.to_string(),
                    titulo: titulo.to_string(),
                    candidatos: candidatos.into_iter().map(str::to_string).collect(),
                });
                self.ditos.get(id).cloned()
            }
        }
    }
}

struct Texto<'a> {
    titulo: &'a str,
    /// RFC 3339.
    quando: &'a str,
    corpo: &'a str,
    /// O dia em que uma linha do corpo foi escrita, se dá para saber.
    escrita: &'a dyn Fn(&str) -> Option<NaiveDate>,
}

/// O dia de um instante RFC 3339 no relógio desta máquina: "ontem", dito às 22h, não é o ontem de
/// Londres.
fn dia_local(quando: &str) -> Option<NaiveDate> {
    let instante = chrono::DateTime::parse_from_rfc3339(quando).ok()?;
    Some(instante.with_timezone(&chrono::Local).date_naive())
}

/// Uma fonte por parte de até [`PARTE`] letras, cortada em fim de linha. Segredo sai mascarado.
fn em_partes(fontes: &mut Vec<Fonte>, id: &str, cliente: Option<String>, t: &Texto) {
    let texto = mascarar_texto(t.corpo);
    if texto.trim().chars().count() < MINIMO {
        return;
    }
    let mut partes = vec![String::new()];
    let mut letras = 0;
    for linha in texto.split_inclusive('\n') {
        // Linha sem fim, como a de um PDF, também é cortada.
        let mut resto = linha;
        while !resto.is_empty() {
            let corte = resto
                .char_indices()
                .nth(PARTE)
                .map_or(resto.len(), |(i, _)| i);
            let (pedaco, sobra) = resto.split_at(corte);
            let n = pedaco.chars().count();
            if letras > 0 && letras + n > PARTE {
                partes.push(String::new());
                letras = 0;
            }
            if let Some(p) = partes.last_mut() {
                p.push_str(pedaco);
            }
            letras += n;
            resto = sobra;
        }
    }
    let data = t.quando.get(..10).unwrap_or(t.quando);
    let escrito_em = |parte: &str| {
        let linhas = parte.lines().map(str::trim);
        linhas
            .filter(|l| quando::depende_do_dia(l))
            .map(|l| (l.to_string(), (t.escrita)(l)))
            .collect()
    };
    fontes.extend(partes.into_iter().enumerate().map(|(i, texto)| Fonte {
        id: match i {
            0 => id.to_string(),
            _ => format!("{id}#{}", i + 1),
        },
        titulo: t.titulo.to_string(),
        data: data.to_string(),
        cliente: cliente.clone(),
        escrito_em: escrito_em(&texto),
        texto,
    }));
}

fn hoje() -> String {
    chrono::Local::now().format("%Y-%m-%d").to_string()
}

struct PeloModelo {
    modelo: Arc<dyn zylos_agente::Cerebro>,
    precos: Arc<crate::precos::Precos>,
}

impl PeloModelo {
    fn custo(&self, entrada: u64, saida: u64) -> f64 {
        self.precos
            .custo_usd(self.modelo.provedor(), self.modelo.modelo(), entrada, saida)
            .unwrap_or(CUSTO_SEM_PRECO_USD)
    }

    /// A resposta e o que ela custou. Sem a conta do provedor, custou `maximo`.
    async fn perguntar(
        &self,
        sistema: &str,
        pedido: String,
        maximo: f64,
    ) -> Result<(String, f64), Falha> {
        let pedido = zylos_pensar::conversa::Mensagem::usuario(pedido);
        let r = self
            .modelo
            .pensar(sistema, &[pedido], &[])
            .await
            .map_err(|e| Falha {
                motivo: zylos_pensar::erro_do_provedor(e).to_string(),
                custo_usd: 0.0,
            })?;
        let custo = r.uso.as_ref().map(|u| self.custo(u.entrada, u.saida));
        Ok((r.texto(), custo.unwrap_or(maximo)))
    }
}

#[async_trait]
impl Redator for PeloModelo {
    fn custo_maximo(&self, f: &Fonte) -> f64 {
        // Duas letras por token é o pior caso; o resto do pedido cabe na folga.
        self.custo((f.texto.len() / 2 + 4_000) as u64, SAIDA_MAXIMA)
    }

    async fn propor(&self, f: &Fonte, paginas: &[String]) -> Result<Rascunho, Falha> {
        let maximo = Redator::custo_maximo(self, f);
        // F110.4: o texto de um cliente reservado pode não dizer o nome dele.
        let fechada = f.cliente.as_deref().is_some_and(reservado::cita);
        let pedido = self.perguntar(SISTEMA, escritor::pedido(f, paginas), maximo);
        let (texto, custo_usd) = reservado::na_execucao(Arc::new(fechada.into()), pedido).await?;
        match escritor::ler_resposta(&texto) {
            Ok(propostas) => Ok(Rascunho {
                propostas,
                custo_usd,
            }),
            Err(motivo) => Err(Falha { motivo, custo_usd }),
        }
    }
}

#[async_trait]
impl Conferente for PeloModelo {
    fn custo_maximo(&self, pedido: &str) -> f64 {
        self.custo((pedido.len() / 2) as u64, SAIDA_MAXIMA)
    }

    async fn conferir(&self, pedido: &str, frases: usize) -> Result<Conferencia, Falha> {
        let maximo = Conferente::custo_maximo(self, pedido);
        let (texto, custo_usd) = self.perguntar("", pedido.to_string(), maximo).await?;
        match sentido::ler(&texto, frases) {
            Ok(juizos) => Ok(Conferencia { juizos, custo_usd }),
            Err(motivo) => Err(Falha { motivo, custo_usd }),
        }
    }
}

/// Uma rodada a cada 15 minutos, enquanto a escrita estiver ligada.
pub async fn manter(e: Escrita) {
    loop {
        tokio::time::sleep(A_CADA).await;
        if let Err(erro) = e.revisar_na_semana(TENANT_LOCAL).await {
            tracing::warn!(%erro, "as páginas do cérebro não foram revisadas");
        }
        let r = match e.ajuste(TENANT_LOCAL).await {
            Ok(a) if a.ligada => e.rodar(TENANT_LOCAL, &a).await,
            Ok(_) => continue,
            Err(erro) => Err(erro),
        };
        match r {
            Ok(r) if r == Rodada::default() => {}
            Ok(r) => tracing::info!(
                fontes = r.fontes,
                fatos = r.fatos,
                recusados = r.recusados,
                falhas = r.falhas,
                no_teto = r.no_teto,
                "páginas do cérebro"
            ),
            Err(erro) => tracing::warn!(%erro, "as páginas do cérebro não foram escritas"),
        }
    }
}

pub fn rotas(e: Escrita) -> Router {
    Router::new()
        .route("/cerebro/escrita", get(get_escrita).put(put_escrita))
        .route("/cerebro/escrita/rodar", post(post_rodar))
        .route("/cerebro/mudancas", get(get_mudancas))
        .route("/cerebro/mudancas/:n/desfazer", post(post_desfazer))
        .route("/cerebro/paginas/:id/provas", get(get_provas))
        .route("/cerebro/donos", get(get_donos).post(post_dono))
        .merge(saude::rotas())
        .with_state(e)
}

async fn situacao(e: &Escrita, quem: &Identidade) -> Result<Json<Value>, Response> {
    e.com(&quem.tenant, |eu, t, escritor| {
        let ajuste = Ajuste::ler(&eu.st.areas.cadernos.pasta_do_tenant(t))?;
        Ok(Json(json!({
            "ajuste": ajuste,
            "situacao": escritor.situacao(&hoje())?,
        })))
    })
    .await
    .map_err(do_cerebro)
}

async fn get_escrita(State(e): State<Escrita>, quem: Identidade) -> Result<Json<Value>, Response> {
    situacao(&e, &quem).await
}

async fn put_escrita(
    State(e): State<Escrita>,
    quem: Identidade,
    Json(a): Json<Ajuste>,
) -> Result<Json<Value>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    if !(0.0..=TETO_MAXIMO_USD).contains(&a.teto_usd) {
        return Err(invalido(format!(
            "o teto por dia vai de 0 a {TETO_MAXIMO_USD} dólares"
        )));
    }
    if a.ligada {
        for bot in [&a.bot, a.quem_confere()] {
            crate::execucoes_api::cerebro_do_bot(&e.st, &quem.tenant, bot)
                .await
                .map_err(|m| invalido(format!("escolha um bot que funcione: {m}")))?;
        }
    }
    e.com(&quem.tenant, move |eu, t, _| {
        a.gravar(&eu.st.areas.cadernos.pasta_do_tenant(t))
    })
    .await
    .map_err(do_cerebro)?;
    situacao(&e, &quem).await
}

async fn post_rodar(State(e): State<Escrita>, quem: Identidade) -> Result<Json<Rodada>, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    let ajuste = e.ajuste(&quem.tenant).await.map_err(do_cerebro)?;
    if !ajuste.ligada {
        return Err(problema_simples(
            StatusCode::CONFLICT,
            "escrita-desligada",
            "Escrita desligada",
            "ligue as páginas automáticas e escolha o bot antes".into(),
        ));
    }
    let rodada = e.rodar(&quem.tenant, &ajuste).await.map_err(do_cerebro)?;
    Ok(Json(rodada))
}

#[derive(Deserialize)]
struct Desde {
    dias: Option<u32>,
}

async fn get_mudancas(
    State(e): State<Escrita>,
    quem: Identidade,
    Query(q): Query<Desde>,
) -> Result<Json<Value>, Response> {
    let dias = i64::from(q.dias.unwrap_or(7).clamp(1, 366));
    let desde = (chrono::Utc::now() - chrono::Duration::days(dias)).to_rfc3339();
    e.com(&quem.tenant, move |_, _, escritor| {
        Ok(Json(json!({ "mudancas": escritor.escritas(&desde)? })))
    })
    .await
    .map_err(do_cerebro)
}

async fn post_desfazer(
    State(e): State<Escrita>,
    quem: Identidade,
    Path(n): Path<i64>,
) -> Result<StatusCode, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    e.com(&quem.tenant, move |_, _, escritor| escritor.desfazer(n))
        .await
        .map_err(do_cerebro)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_donos(State(e): State<Escrita>, quem: Identidade) -> Result<Json<Value>, Response> {
    e.com(&quem.tenant, |_, _, escritor| {
        Ok(Json(json!({ "duvidas": escritor.duvidas_de_dono()? })))
    })
    .await
    .map_err(do_cerebro)
}

#[derive(Deserialize)]
struct Dono {
    fonte: String,
    /// Ausente ou nulo: de cliente nenhum.
    cliente: Option<String>,
}

async fn post_dono(
    State(e): State<Escrita>,
    quem: Identidade,
    Json(d): Json<Dono>,
) -> Result<StatusCode, Response> {
    if !quem.pode_executar() {
        return Err(sem_permissao());
    }
    e.com(&quem.tenant, move |eu, t, escritor| {
        if let Some(c) = &d.cliente {
            if !eu.st.areas.cadernos.do_tenant(t)?.clientes()?.contains(c) {
                return Err(Erro::NaoExiste(c.clone()));
            }
        }
        escritor.dizer_dono(&d.fonte, d.cliente.as_deref())
    })
    .await
    .map_err(do_cerebro)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_provas(
    State(e): State<Escrita>,
    quem: Identidade,
    Path(id): Path<String>,
) -> Result<Json<Value>, Response> {
    e.com(&quem.tenant, move |eu, t, escritor| {
        let pagina = eu.st.areas.cadernos.do_tenant(t)?.ler(&id)?;
        let hoje = chrono::Local::now().date_naive();
        let mut provas = Vec::new();
        for f in Corpo::ler(&pagina.corpo).fatos {
            // Sem trecho: a pessoa escreveu ou mudou o fato.
            let trecho = escritor.prova(&id, &f)?;
            provas.push(json!({
                "data": f.data,
                "fato": f.texto,
                "origem": f.origem,
                "trecho": trecho,
                "terminou": quando::terminou(&f.texto, hoje),
            }));
        }
        Ok(Json(json!({ "versao": pagina.versao, "provas": provas })))
    })
    .await
    .map_err(do_cerebro)
}

#[cfg(test)]
mod testes {
    use super::*;
    use tower::ServiceExt;
    use zylos_agente::Cerebro as Modelo;
    use zylos_cerebro::cofre::{Autor, Nova};
    use zylos_pensar::conversa::{
        DefinicaoFerramenta, Mensagem, MotivoParada, Parte, RespostaConversa,
    };
    use zylos_pensar::linguas::ErroProvedor;

    /// Responde sempre o mesmo e guarda o que leu.
    struct Fixo(String);

    #[async_trait]
    impl Modelo for Fixo {
        fn provedor(&self) -> &str {
            "falso"
        }
        fn modelo(&self) -> &str {
            "m"
        }
        async fn pensar(
            &self,
            _: &str,
            _: &[Mensagem],
            _: &[DefinicaoFerramenta],
        ) -> Result<RespostaConversa, ErroProvedor> {
            Ok(RespostaConversa {
                partes: vec![Parte::texto(&self.0)],
                chamadas: vec![],
                motivo_parada: MotivoParada::Fim,
                uso: None,
            })
        }
    }

    pub(super) async fn cena(d: &Caminho) -> Escrita {
        let cfg = zylos_pensar::Config {
            pasta_bots: d.join("bots"),
            arquivo_chaves: d.join(".env"),
            provedores_extra: None,
            tempo_limite: Duration::from_secs(5),
        };
        let st = ExecucoesState::novo(
            cfg,
            crate::precos::Precos::de_json("{\"modelos\":{}}").unwrap(),
            zylos_ferramentas::Registro::novo(),
        )
        .com_espacos(d.join("espacos"))
        .com_rastreios(d.join("rastreios"), true)
        .com_cadernos(d.join("cerebro"))
        .com_documentos(d.join("documentos"))
        .com_empresas(d.join("empresas"));
        let caderno = st.areas.cadernos.do_tenant(TENANT_LOCAL).unwrap();
        for cliente in ["Alfa", "Beta"] {
            let nova = Nova {
                autor: Autor::Pessoa,
                tipo: Tipo::Nota,
                cliente: Some(cliente),
                caderno: "",
                titulo: "Reajuste",
                corpo: "O reajuste do aluguel ficou em 5% a partir de abril de 2026.",
            };
            caderno.criar(&nova).unwrap();
        }
        let indice = st.areas.documentos.indice(TENANT_LOCAL).unwrap();
        for (nome, texto) in [
            (
                "a.pdf",
                "Contrato da Alfa: a multa por atraso é de 10% do valor.",
            ),
            (
                "b.pdf",
                "A Alfa e a Beta assinam juntas o contrato de 12 meses.",
            ),
        ] {
            indice
                .adicionar("geral", nome, "prova", texto)
                .await
                .unwrap();
        }
        let threads = ThreadsStore::open(":memory:").unwrap();
        let quem = Identidade::local();
        let t = threads.create(&quem, "Conversa", "bot").unwrap();
        for (papel, texto) in [
            (
                "user",
                "A Beta pediu para receber tudo por e-mail até dia 5.",
            ),
            ("assistant", "Anotado: a Beta paga 900 reais por mês."),
        ] {
            threads.add_message(&quem, &t.id, papel, texto).unwrap();
        }
        Escrita::novo(st, threads)
    }

    fn colher(e: &Escrita) -> Colheita {
        let escritor = e.st.areas.cadernos.escritor(TENANT_LOCAL).unwrap();
        e.colher(TENANT_LOCAL, &escritor).unwrap()
    }

    #[tokio::test]
    async fn numero_de_outra_pessoa_espera_a_resposta_da_pessoa() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let caderno = e.st.areas.cadernos.do_tenant(TENANT_LOCAL).unwrap();
        let nova = Nova {
            autor: Autor::Pessoa,
            tipo: Tipo::Nota,
            cliente: Some("Alfa"),
            caderno: "",
            titulo: "Contatos",
            corpo: "Alfa, cobranca@alfa.example\nRéu: Rui Lemos, rui@correio.example",
        };
        caderno.criar(&nova).unwrap();
        let documentos = e.st.areas.documentos.indice(TENANT_LOCAL).unwrap();
        for (nome, de) in [
            ("dela", "cobranca@alfa.example"),
            ("dele", "rui@correio.example"),
        ] {
            let texto = format!("De: {de}. O pagamento da terceira parcela sai na sexta-feira.");
            let guardar = documentos.adicionar("cartas", nome, nome, &texto);
            guardar.await.unwrap();
        }
        let de_quem_e = |nome: &str| {
            let id = format!("documento/cartas/{nome}");
            let c = colher(&e);
            let achada = c.fontes.into_iter().find(|f| f.id == id);
            achada.map(|f| f.cliente)
        };
        assert_eq!(de_quem_e("dela"), Some(Some("Alfa".to_string())));
        assert_eq!(de_quem_e("dele"), None);

        let escritor = e.st.areas.cadernos.escritor(TENANT_LOCAL).unwrap();
        escritor.guardar_duvidas(&colher(&e).duvidas).unwrap();
        let app = rotas(e.clone()).layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let pedir = |metodo: &str, corpo: Value| {
            let r = axum::http::Request::builder()
                .method(metodo)
                .uri("/cerebro/donos")
                .header("content-type", "application/json")
                .body(axum::body::Body::from(corpo.to_string()))
                .unwrap();
            let app = app.clone();
            async move {
                let r = app.oneshot(r).await.unwrap();
                let s = r.status().as_u16();
                let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
                (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
            }
        };
        let fonte = "documento/cartas/dele";
        let (_, v): (_, Value) = pedir("GET", Value::Null).await;
        assert_eq!(
            v["duvidas"],
            json!([{"fonte": fonte, "titulo": "cartas › dele", "candidatos": ["Alfa"]}])
        );
        let dizer = |cliente: Value| pedir("POST", json!({"fonte": fonte, "cliente": cliente}));
        assert_eq!(dizer(json!("Gama")).await.0, 404);
        assert_eq!(dizer(json!("Alfa")).await.0, 204);
        assert_eq!(de_quem_e("dele"), Some(Some("Alfa".to_string())));
        assert_eq!(dizer(Value::Null).await.0, 204);
        assert_eq!(de_quem_e("dele"), Some(None));
        // Respondida, não volta a perguntar.
        escritor.guardar_duvidas(&colher(&e).duvidas).unwrap();
        assert_eq!(pedir("GET", Value::Null).await.1["duvidas"], json!([]));
        assert_eq!(de_quem_e("dele"), Some(None));
        // A fonte saiu da dúvida: a resposta vai embora com ela.
        escritor.guardar_duvidas(&[]).unwrap();
        assert!(escritor.donos().unwrap().is_empty());
    }

    #[tokio::test]
    async fn colhe_cada_fonte_para_o_seu_cliente() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let fontes = colher(&e).fontes;
        let de = |inicio: &str| -> Vec<&Fonte> {
            fontes.iter().filter(|f| f.id.starts_with(inicio)).collect()
        };
        assert_eq!(de("nota/").len(), 2);
        let documentos = de("documento/");
        // O documento dos dois clientes não vai para nenhum.
        assert_eq!(documentos.len(), 1, "{documentos:?}");
        assert_eq!(documentos[0].cliente.as_deref(), Some("Alfa"));
        // A conversa é de agora: ainda pode mudar.
        assert!(de("conversa/").is_empty());

        let conversa = e.threads.proprias(&Identidade::local()).unwrap().remove(0);
        e.threads.envelhecer(&conversa.id);
        let mut fontes = colher(&e).fontes;
        fontes.retain(|f| f.id.starts_with("conversa/"));
        assert_eq!(fontes.len(), 1);
        assert_eq!(fontes[0].cliente.as_deref(), Some("Beta"));
        assert!(!fontes[0].texto.contains("900"), "{}", fontes[0].texto);
    }

    #[tokio::test]
    async fn a_linha_que_depende_do_dia_leva_o_dia_dela() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let hoje = Some(chrono::Local::now().date_naive());
        let cerebro = e.st.areas.cadernos.do_tenant(TENANT_LOCAL).unwrap();
        let corpo = "A Lúcia pagou ontem a segunda parcela do acordo.\nO acordo tem dez parcelas.";
        let nova = zylos_cerebro::cofre::Nova {
            autor: zylos_cerebro::cofre::Autor::Pessoa,
            tipo: Tipo::Nota,
            cliente: None,
            caderno: "",
            titulo: "Acordo",
            corpo,
        };
        cerebro.criar(&nova).unwrap();
        let documentos = e.st.areas.documentos.indice(TENANT_LOCAL).unwrap();
        for (nome, fim) in [("carta", "Vitória, 15 de março de 2023."), ("sem-data", "")] {
            let texto = format!("O contrato foi assinado no ano passado pelas partes.\n{fim}");
            let guardar = documentos.adicionar("geral", nome, nome, &texto);
            guardar.await.unwrap();
        }
        let fontes = colher(&e).fontes;
        let dias = |titulo: &str| {
            let f = fontes.iter().find(|f| f.titulo == titulo).unwrap();
            f.escrito_em.iter().map(|(_, d)| *d).collect::<Vec<_>>()
        };
        assert_eq!(dias("Acordo"), [hoje]);
        assert_eq!(
            dias("geral › carta"),
            [NaiveDate::from_ymd_opt(2023, 3, 15)]
        );
        assert_eq!(dias("geral › sem-data"), [None]);
    }

    #[test]
    fn texto_grande_vai_em_partes_sem_perder_letra() {
        let mut fontes = Vec::new();
        let texto = format!("{}\n{}", "é".repeat(PARTE + 10), "linha\n".repeat(3000));
        let t = Texto {
            titulo: "t",
            quando: "2026-01-02T03:04:05Z",
            corpo: &texto,
            escrita: &|_| None,
        };
        em_partes(&mut fontes, "x", None, &t);
        assert!(fontes.len() > 2);
        assert!(fontes.iter().all(|f| f.texto.chars().count() <= PARTE));
        assert_eq!(
            fontes.iter().map(|f| f.texto.as_str()).collect::<String>(),
            texto
        );
        assert_eq!((fontes[0].id.as_str(), fontes[1].id.as_str()), ("x", "x#2"));
        assert_eq!(fontes[0].data, "2026-01-02");
    }

    #[tokio::test]
    async fn o_modelo_escreve_a_pagina_e_a_pessoa_desfaz() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let app = Router::new()
            .nest("/api/v1", rotas(e.clone()))
            .layer(axum::middleware::from_fn(crate::identidade::modo_local));
        let pedir = |metodo: &str, uri: String, corpo: Value| {
            let r = axum::http::Request::builder()
                .method(metodo)
                .uri(format!("/api/v1/cerebro/{uri}"))
                .header("content-type", "application/json")
                .body(axum::body::Body::from(corpo.to_string()))
                .unwrap();
            let app = app.clone();
            async move {
                let r = app.oneshot(r).await.unwrap();
                let s = r.status();
                let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
                (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
            }
        };
        // Nasce desligada, e não liga com um bot que não existe.
        let (_, v): (_, Value) = pedir("GET", "escrita".into(), Value::Null).await;
        assert_eq!(v["ajuste"]["ligada"], false);
        assert_eq!(
            pedir("POST", "escrita/rodar".into(), Value::Null).await.0,
            409
        );
        let ligar = json!({"ligada": true, "bot": "nenhum", "teto_usd": 1.0});
        assert_eq!(pedir("PUT", "escrita".into(), ligar).await.0, 422);
        let caro = json!({"ligada": false, "teto_usd": 1000.0});
        assert_eq!(pedir("PUT", "escrita".into(), caro).await.0, 422);
        let guardar = json!({"bot": "ana", "teto_usd": 0.1});
        let (s, v) = pedir("PUT", "escrita".into(), guardar).await;
        assert_eq!((s.as_u16(), &v["ajuste"]["teto_usd"]), (200, &json!(0.1)));

        let frase = "O reajuste do aluguel ficou em 5% a partir de abril de 2026.";
        let resposta =
            json!([{"pagina": "Aluguel", "tipo": "assunto", "fato": frase, "trecho": frase}]);
        let redator = PeloModelo {
            modelo: Arc::new(Fixo(resposta.to_string())),
            precos: e.st.precos.clone(),
        };
        let escritor = e.st.areas.cadernos.escritor(TENANT_LOCAL).unwrap();
        for f in colher(&e).fontes {
            escritor.enfileirar(&f).unwrap();
        }
        // Sem preço na tabela, cada leitura conta 5 centavos: cabem duas das três.
        let r = escritor
            .rodar(&redator, &redator, 0.1, &hoje())
            .await
            .unwrap();
        assert!(r.no_teto && r.fontes == 2 && r.fatos == 2, "{r:?}");

        let (_, v) = pedir("GET", "mudancas".into(), Value::Null).await;
        let mudanca = &v["mudancas"][0];
        assert_eq!(mudanca["titulo"], "Aluguel");
        let provas = format!("paginas/{}/provas", mudanca["pagina"].as_str().unwrap());
        let (_, v) = pedir("GET", provas.clone(), Value::Null).await;
        assert_eq!(v["provas"][0]["trecho"], frase);
        let desfazer = format!("mudancas/{}/desfazer", mudanca["n"]);
        assert_eq!(pedir("POST", desfazer.clone(), Value::Null).await.0, 204);
        assert_eq!(pedir("POST", desfazer, Value::Null).await.0, 404);
        assert_eq!(pedir("GET", provas, Value::Null).await.0, 404);
    }
}
