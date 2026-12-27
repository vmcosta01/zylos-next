//! A busca única (F89.4) ligada aos lugares do gateway: o caderno, os documentos, as lembranças,
//! a memória dos projetos e, só para a pessoa, as conversas.
//!
//! - `cerebro.buscar`, a ferramenta dos bots. Num canal ela não responde
//!   (`zylos_agente::barreira_memoria`), e as conversas nunca entram.
//! - `GET /api/v1/cerebro/buscar?q=&cliente=&limite=`, da pessoa.
//!
//! Só o caderno sabe de que cliente é cada página. Nos outros lugares vale o nome: um trecho que
//! cita outro cliente do caderno (no texto, no nome do documento, da coleção ou do projeto) fica
//! de fora, mesmo que cite também o cliente pedido.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::{Query, State};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::{json, Value};
use zylos_cerebro::busca::{self, mais_parecidos, Achado, Lugar};
use zylos_cerebro::cofre::dobrar;
use zylos_empresa::Loja;
use zylos_ferramentas::{memoria, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};
use zylos_memory_system::{forca, ContextGraph, ContextNode, ContextQuery, MemoryScope};
use zylos_rag::Indice;

use crate::busca_conversas::{self, BuscaConversas};
use crate::execucoes_api::{problema_simples, ExecucoesState};
use crate::identidade::Identidade;
use crate::threads_api::ThreadsStore;

const LIMITE_PADRAO: usize = 5;
const LIMITE: usize = 20;
/// Quantos trechos um lugar lê para cada um que entrega: parte cai por ser de outro cliente.
const FOLGA: usize = 3;
/// Letras de um trecho da memória de projeto.
const PARTE: usize = 800;

/// Os nomes dos clientes do caderno, para reconhecer de quem um texto fala.
pub(crate) struct Clientes(Vec<(String, Vec<String>)>);

fn palavras(texto: &str) -> Vec<String> {
    dobrar(texto)
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect()
}

impl Clientes {
    pub(crate) fn novo(nomes: Vec<String>) -> Self {
        let mut nomes: Vec<_> = nomes
            .into_iter()
            .map(|n| (n.clone(), palavras(&n)))
            .filter(|(_, p)| !p.is_empty())
            .collect();
        // "Silva Souza" antes de "Silva": o nome mais comprido que casa é o citado.
        nomes.sort_by_key(|(_, p)| std::cmp::Reverse(p.len()));
        Self(nomes)
    }

    pub(crate) fn citados(&self, texto: &str) -> BTreeSet<&str> {
        let texto = palavras(texto);
        let mut citados = BTreeSet::new();
        let mut i = 0;
        while i < texto.len() {
            match self.0.iter().find(|(_, p)| texto[i..].starts_with(p)) {
                Some((nome, p)) => {
                    citados.insert(nome.as_str());
                    i += p.len();
                }
                None => i += 1,
            }
        }
        citados
    }

    /// Se um achado pode aparecer para `cliente`.
    fn cabe(&self, a: &Achado, cliente: Option<&str>) -> bool {
        self.so_fala_de(&format!("{} . {}", a.titulo, a.trecho), cliente)
    }

    fn so_fala_de(&self, texto: &str, cliente: Option<&str>) -> bool {
        self.citados(texto).into_iter().all(|c| Some(c) == cliente)
    }

    /// Uma conversa fala do cliente que a troca cita, mesmo que o trecho não diga o nome: ela sai
    /// inteira. O que a pessoa disse depois já pode ser outro assunto, e aí só essa parte sai.
    fn conversa_cabe(&self, a: &mut busca_conversas::Achado, cliente: Option<&str>) -> bool {
        let troca = a.troca.get_or_insert_default();
        let em_volta = [&troca.pergunta, &troca.resposta].into_iter().flatten();
        let cabe = [&a.titulo, &a.texto]
            .into_iter()
            .chain(em_volta.map(|f| &f.texto))
            .all(|t| self.so_fala_de(t, cliente));
        if cabe {
            troca
                .seguinte
                .take_if(|f| !self.so_fala_de(&f.texto, cliente));
        }
        cabe
    }

    /// O cliente pedido, com o nome como está no caderno; sem pedido, o que a pergunta cita.
    fn escolher(&self, pedido: Option<&str>, pergunta: &str) -> Result<Option<String>, String> {
        if let Some(p) = pedido.map(str::trim).filter(|p| !p.is_empty()) {
            let conhecido = self.0.iter().find(|(n, _)| dobrar(n) == dobrar(p));
            return Ok(Some(conhecido.map_or(p, |(n, _)| n).to_string()));
        }
        let citados: Vec<&str> = self.citados(pergunta).into_iter().collect();
        match citados[..] {
            [] => Ok(None),
            [um] => Ok(Some(um.to_string())),
            _ => Err(format!(
                "a pergunta cita mais de um cliente ({}); busque um de cada vez",
                citados.join(", ")
            )),
        }
    }
}

struct Documentos {
    indice: Arc<Indice>,
    clientes: Arc<Clientes>,
}

#[async_trait]
impl Lugar for Documentos {
    fn nome(&self) -> &str {
        "documentos"
    }

    async fn buscar(
        &self,
        pergunta: &str,
        cliente: Option<&str>,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        let mut todos = Vec::new();
        for c in self.indice.colecoes()? {
            let quantos = limite * FOLGA;
            let desta = self.indice.buscar_nesta_maquina(&c.nome, pergunta, quantos);
            let datas: HashMap<String, String> = self
                .indice
                .documentos(&c.nome)?
                .into_iter()
                .map(|d| (d.nome, d.criado_em))
                .collect();
            for a in desta.await? {
                let achado = Achado {
                    lugar: self.nome().into(),
                    id: format!("{}/{}", c.nome, a.documento),
                    titulo: [c.nome.as_str(), &a.documento, &a.secao]
                        .into_iter()
                        .filter(|p| !p.is_empty())
                        .collect::<Vec<_>>()
                        .join(" › "),
                    trecho: a.texto,
                    data: datas.get(&a.documento).cloned(),
                    importante: false,
                    troca: None,
                };
                if self.clientes.cabe(&achado, cliente) {
                    todos.push((a.nota, achado));
                }
            }
        }
        todos.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        todos.truncate(limite);
        Ok(todos.into_iter().map(|(_, a)| a).collect())
    }
}

/// De quem são as lembranças lidas.
enum Lembrador {
    /// As deste bot (o `dono` da memória dele), menos as de outra pessoa.
    Bot {
        dono: String,
        pessoa: Option<String>,
    },
    /// As que qualquer bot do tenant guardou para a pessoa.
    Pessoa { tenant: String, pessoa: String },
}

struct Lembrancas {
    grafo: Arc<ContextGraph>,
    de: Lembrador,
    clientes: Arc<Clientes>,
}

/// Se a lembrança com este dono (o de [`memoria::dono`]) é de um bot do tenant.
pub(crate) fn lembranca_do_tenant(dono: &str, tenant: &str) -> bool {
    if tenant == zylos_agente::TENANT_LOCAL {
        !dono.starts_with("t:")
    } else {
        dono.starts_with(&format!("t:{}/", tenant.escape_default()))
    }
}

fn etiqueta_da_pessoa(pessoa: &str) -> String {
    format!("usuario:{}", memoria::normalizar(pessoa))
}

impl Lembrancas {
    async fn todas(&self) -> Result<Vec<ContextNode>, String> {
        let (owner_id, tags) = match &self.de {
            Lembrador::Bot { dono, .. } => (Some(dono.clone()), vec![]),
            Lembrador::Pessoa { pessoa, .. } => (None, vec![etiqueta_da_pessoa(pessoa)]),
        };
        let pedido = ContextQuery {
            scope: Some(MemoryScope::Agent),
            owner_id,
            tags,
            ..Default::default()
        };
        let mut nos = self.grafo.query(pedido).await.map_err(|e| e.to_string())?;
        nos.retain(|n| match &self.de {
            Lembrador::Bot { pessoa: None, .. } => true,
            Lembrador::Bot {
                pessoa: Some(p), ..
            } => {
                let minha = etiqueta_da_pessoa(p);
                n.tags
                    .iter()
                    .all(|t| !t.starts_with("usuario:") || *t == minha)
            }
            Lembrador::Pessoa { tenant, .. } => lembranca_do_tenant(&n.owner_id, tenant),
        });
        Ok(nos)
    }
}

#[async_trait]
impl Lugar for Lembrancas {
    fn nome(&self) -> &str {
        "lembranças"
    }

    async fn buscar(
        &self,
        pergunta: &str,
        cliente: Option<&str>,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        let agora = chrono::Utc::now();
        let achados = self
            .todas()
            .await?
            .into_iter()
            .filter(|n| !forca::fria(&n.content, &n.created_at, agora))
            .filter_map(|n| {
                Some(Achado {
                    lugar: self.nome().into(),
                    id: n.id.as_str().to_string(),
                    titulo: String::new(),
                    trecho: memoria::mascarar_texto(n.content.get("texto")?.as_str()?),
                    data: Some(n.created_at),
                    importante: false,
                    troca: None,
                })
            })
            .filter(|a| self.clientes.cabe(a, cliente))
            .collect();
        Ok(mais_parecidos(pergunta, achados, limite))
    }
}

struct Projetos {
    loja: Loja,
    clientes: Arc<Clientes>,
}

/// O texto em partes de até [`PARTE`] letras, sem partir parágrafo que caiba inteiro.
fn em_partes(texto: &str) -> Vec<String> {
    let mut partes: Vec<String> = Vec::new();
    for paragrafo in texto.split("\n\n").map(str::trim).filter(|p| !p.is_empty()) {
        match partes.last_mut() {
            Some(p) if p.chars().count() + paragrafo.chars().count() < PARTE => {
                p.push_str("\n\n");
                p.push_str(paragrafo);
            }
            _ => partes.push(paragrafo.to_string()),
        }
    }
    partes
}

#[async_trait]
impl Lugar for Projetos {
    fn nome(&self) -> &str {
        "projetos"
    }

    async fn buscar(
        &self,
        pergunta: &str,
        cliente: Option<&str>,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        let loja = self.loja.clone();
        let notas = tokio::task::spawn_blocking(move || {
            let mut notas = Vec::new();
            for p in loja.listar() {
                for n in loja.memoria(&p.nome) {
                    let Some(texto) = loja.ler_memoria(&p.nome, &n.assunto) else {
                        continue;
                    };
                    notas.extend(em_partes(&texto).into_iter().map(|trecho| Achado {
                        lugar: "projetos".into(),
                        id: format!("{}/{}", p.nome, n.assunto),
                        titulo: format!("{} › {}", p.nome, n.assunto),
                        trecho,
                        data: n.gravada_em.clone(),
                        importante: false,
                        troca: None,
                    }));
                }
            }
            notas
        })
        .await
        .map_err(|e| e.to_string())?;
        let deste = notas
            .into_iter()
            .filter(|a| self.clientes.cabe(a, cliente))
            .collect();
        Ok(mais_parecidos(pergunta, deste, limite))
    }
}

struct Conversas {
    loja: Loja,
    threads: ThreadsStore,
    busca: BuscaConversas,
    quem: Identidade,
    clientes: Arc<Clientes>,
}

#[async_trait]
impl Lugar for Conversas {
    fn nome(&self) -> &str {
        "conversas"
    }

    async fn buscar(
        &self,
        pergunta: &str,
        cliente: Option<&str>,
        limite: usize,
    ) -> Result<Vec<Achado>, String> {
        let (loja, threads) = (self.loja.clone(), self.threads.clone());
        let (busca, quem) = (self.busca.clone(), self.quem.clone());
        let pergunta = pergunta.to_string();
        let vetor = busca.vetor_da_pergunta(&pergunta).await;
        let achadas = tokio::task::spawn_blocking(move || {
            let (vetor, limite) = (vetor.as_deref(), limite * FOLGA);
            busca.buscar_pergunta(&loja, &threads, &quem, &pergunta, vetor, limite)
        })
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
        // Depois da consulta, que é quem indexa as conversas novas.
        self.busca.por_vetores_em_dia();
        let deste_cliente = achadas
            .into_iter()
            .filter_map(|mut a| self.clientes.conversa_cabe(&mut a, cliente).then_some(a))
            .collect();
        Ok(busca_conversas::para_mostrar(deste_cliente)
            .into_iter()
            .map(|a| Achado {
                lugar: self.nome().into(),
                id: a.endereco(),
                titulo: a.titulo,
                trecho: a.trecho,
                data: Some(a.em),
                importante: false,
                troca: a.troca,
            })
            .take(limite)
            .collect())
    }
}

/// Os lugares do tenant que bots e pessoa consultam, e os clientes do caderno dele.
async fn lugares(
    st: &ExecucoesState,
    tenant: &str,
    de: Lembrador,
) -> Result<(Vec<Arc<dyn Lugar>>, Arc<Clientes>), String> {
    let (cadernos, dono) = (st.areas.cadernos.clone(), tenant.to_string());
    let nomes = tokio::task::spawn_blocking(move || cadernos.do_tenant(&dono)?.clientes())
        .await
        .map_err(|e| e.to_string())?
        .map_err(|e| e.to_string())?;
    let clientes = Arc::new(Clientes::novo(nomes));
    let mut lugares: Vec<Arc<dyn Lugar>> = vec![
        st.areas.cadernos.busca(tenant)?,
        Arc::new(Documentos {
            indice: st.areas.documentos.indice(tenant)?,
            clientes: clientes.clone(),
        }),
        Arc::new(Projetos {
            loja: st.areas.empresas.do_tenant(tenant),
            clientes: clientes.clone(),
        }),
    ];
    if let Some(grafo) = st.memoria.memoria_grafo.clone() {
        let clientes = clientes.clone();
        lugares.push(Arc::new(Lembrancas {
            grafo,
            de,
            clientes,
        }));
    }
    Ok((lugares, clientes))
}

struct Buscar {
    perfil: Perfil,
    st: ExecucoesState,
}

/// `cerebro.buscar`, com o que o tenant do contexto da execução pode ver.
pub(crate) fn ferramenta(st: &ExecucoesState) -> Arc<dyn Ferramenta> {
    let perfil = Perfil::novo(
        "cerebro.buscar",
        busca::DESCRICAO,
        json!({
            "type": "object",
            "properties": {
                "pergunta": {"type": "string", "minLength": 1, "maxLength": 1000},
                "cliente": {"type": "string", "maxLength": 200},
                "limite": {"type": "integer", "minimum": 1, "maximum": LIMITE}
            },
            "required": ["pergunta"],
            "additionalProperties": false
        }),
        Efeito::Leitura,
    )
    .com_conteudo_externo();
    Arc::new(Buscar {
        perfil,
        st: st.clone(),
    })
}

#[async_trait]
impl Ferramenta for Buscar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let pergunta = a["pergunta"].as_str().unwrap_or_default();
        let limite = a["limite"].as_u64().map_or(LIMITE_PADRAO, |l| l as usize);
        let tenant = ctx.tenant.as_deref().unwrap_or(zylos_agente::TENANT_LOCAL);
        let de = Lembrador::Bot {
            dono: memoria::dono(ctx),
            pessoa: ctx.dono.clone(),
        };
        let (lugares, clientes) = lugares(&self.st, tenant, de)
            .await
            .map_err(ErroFerramenta::falhou)?;
        let cliente = clientes
            .escolher(a["cliente"].as_str(), pergunta)
            .map_err(ErroFerramenta::ArgumentosInvalidos)?;
        let r = busca::buscar(&lugares, pergunta, cliente.as_deref(), limite).await;
        Ok(Saida::texto(r.em_texto(pergunta, cliente.as_deref()))
            .com_dados(r.dados(cliente.as_deref())))
    }
}

#[derive(Clone)]
struct Estado {
    execucoes: ExecucoesState,
    threads: ThreadsStore,
    busca: BuscaConversas,
}

#[derive(Deserialize)]
struct Pedido {
    #[serde(default)]
    q: String,
    cliente: Option<String>,
    limite: Option<usize>,
}

async fn get_buscar(
    State(st): State<Estado>,
    quem: Identidade,
    Query(p): Query<Pedido>,
) -> Response {
    let de = Lembrador::Pessoa {
        tenant: quem.tenant.clone(),
        pessoa: quem.dono.clone(),
    };
    let (mut lugares, clientes) = match lugares(&st.execucoes, &quem.tenant, de).await {
        Ok(l) => l,
        Err(erro) => {
            tracing::error!(erro, "busca única");
            return problema_simples(
                StatusCode::INTERNAL_SERVER_ERROR,
                "erro-busca",
                "Não deu",
                "a busca não conseguiu abrir o caderno ou os documentos".into(),
            );
        }
    };
    let cliente = match clientes.escolher(p.cliente.as_deref(), &p.q) {
        Ok(c) => c,
        Err(motivo) => {
            return problema_simples(
                StatusCode::UNPROCESSABLE_ENTITY,
                "mais-de-um-cliente",
                "Mais de um cliente",
                motivo,
            )
        }
    };
    lugares.push(Arc::new(Conversas {
        loja: st.execucoes.areas.empresas.do_tenant(&quem.tenant),
        threads: st.threads,
        busca: st.busca,
        quem,
        clientes,
    }));
    let limite = p.limite.unwrap_or(LIMITE_PADRAO).clamp(1, LIMITE);
    let r = busca::buscar(&lugares, &p.q, cliente.as_deref(), limite).await;
    Json(json!({
        "cliente": cliente,
        "achados": r.achados,
        "sem_resposta": r.sem_resposta,
    }))
    .into_response()
}

/// Router de `/cerebro/buscar` (montado dentro de `/api/v1`).
pub fn router(execucoes: ExecucoesState, threads: ThreadsStore, busca: BuscaConversas) -> Router {
    Router::new()
        .route("/cerebro/buscar", get(get_buscar))
        .with_state(Estado {
            execucoes,
            threads,
            busca,
        })
}

#[cfg(test)]
mod testes {
    use super::*;
    use zylos_cerebro::busca::{Fala, Troca};
    use zylos_cerebro::cabecalho::Tipo;
    use zylos_cerebro::cofre::{Autor, Nova};
    use zylos_ferramentas::Registro;
    use zylos_pensar::Config;

    #[test]
    fn reconhece_de_quem_o_texto_fala() {
        let c = Clientes::novo(vec!["Silva".into(), "Silva Souza".into(), "Alfa".into()]);
        let v = |t: &str| c.citados(t).into_iter().collect::<Vec<_>>();
        assert_eq!(v("contrato da SILVA SOUZA, de 2024"), ["Silva Souza"]);
        assert_eq!(v("o Silva ligou"), ["Silva"]);
        assert!(v("alfabeto").is_empty());
        assert_eq!(c.escolher(Some("alfa"), "x").unwrap().unwrap(), "Alfa");
        assert_eq!(c.escolher(None, "boleto da Alfa").unwrap().unwrap(), "Alfa");
        assert_eq!(c.escolher(None, "boleto").unwrap(), None);
        assert!(c.escolher(None, "Alfa ou Silva?").is_err());
    }

    #[test]
    fn parte_o_texto_por_paragrafo() {
        let longo = "a".repeat(PARTE);
        let partes = em_partes(&format!("um\n\ndois\n\n{longo}\n\n\n\ntrês"));
        assert_eq!(partes, ["um\n\ndois", &longo, "três"]);
    }

    /// O mesmo assunto em cada lugar: um trecho de Alfa, um de Beta e, onde dá, um de ninguém.
    async fn cena(pasta: &std::path::Path) -> ExecucoesState {
        let grafo = Arc::new(ContextGraph::in_memory().unwrap());
        let ctx = |dono: &str| Contexto {
            bot: Some("assistente".into()),
            dono: Some(dono.into()),
            ..Default::default()
        };
        let lembrar = memoria::ferramentas(grafo.clone())
            .into_iter()
            .find(|f| f.perfil().nome == "memoria.lembrar")
            .unwrap();
        for (dono, texto) in [
            ("ana", "o reajuste da Alfa foi negado por carta"),
            ("ana", "o reajuste da Beta foi aceito por carta"),
            ("rui", "o reajuste do salário de Rui é segredo"),
        ] {
            lembrar
                .executar(json!({ "texto": texto }), &ctx(dono))
                .await
                .unwrap();
        }
        let cfg = Config {
            pasta_bots: pasta.to_path_buf(),
            ..Config::do_ambiente()
        };
        let mut st = ExecucoesState::novo(cfg, Default::default(), Registro::com_embutidas())
            .com_cadernos(pasta.join("cerebro"))
            .com_documentos(pasta.join("documentos"))
            .com_empresas(pasta.join("empresas"));
        st.memoria.memoria_grafo = Some(grafo);
        let caderno = st.areas.cadernos.do_tenant("local").unwrap();
        for (cliente, corpo) in [
            (Some("Alfa"), "Reajuste de 4% pedido em março."),
            (Some("Beta"), "Reajuste de 9% pedido em abril."),
        ] {
            let nova = Nova {
                autor: Autor::Pessoa,
                tipo: Tipo::Nota,
                cliente,
                caderno: "",
                titulo: "Reajuste",
                corpo,
            };
            caderno.criar(&nova).unwrap();
        }
        let indice = st.areas.documentos.indice("local").unwrap();
        for (colecao, nome, texto) in [
            ("alfa", "aditivo.pdf", "O reajuste anual segue o IPCA."),
            ("beta", "aditivo.pdf", "O reajuste anual segue o IGP-M."),
            ("leis", "lei.pdf", "O reajuste de aluguel é anual."),
        ] {
            indice
                .adicionar(colecao, nome, "prova", texto)
                .await
                .unwrap();
        }
        let loja = st.areas.empresas.do_tenant("local");
        for nome in ["alfa", "beta"] {
            let cargo = "[[cargos]]\nid = 'dona'\ntitulo = 'Dona'\nbot = 'dona'";
            let projeto = format!("nome = '{nome}'\nmissao = 'cuidar da conta'\n{cargo}");
            loja.gravar(&toml::from_str(&projeto).unwrap()).unwrap();
            let texto = format!("Decisão: responder o reajuste em {nome} por escrito.");
            loja.gravar_memoria(nome, "decisoes", &texto).unwrap();
        }
        st
    }

    #[tokio::test]
    async fn o_bot_ve_todos_os_lugares_de_um_cliente_so() {
        let d = tempfile::tempdir().unwrap();
        let f = ferramenta(&cena(d.path()).await);
        let ctx = Contexto {
            bot: Some("assistente".into()),
            dono: Some("ana".into()),
            ..Default::default()
        };
        let pedido = json!({"pergunta": "como ficou o reajuste da Alfa?", "limite": 20});
        let s = f.executar(pedido, &ctx).await.unwrap();
        let texto = format!("{:?}", s.partes);
        let dados = s.dados.unwrap();
        assert_eq!(dados["cliente"], "Alfa");
        // F89.5: a marca que o modelo lê é a que a conferência conhece.
        let mut origens = zylos_agente::origens::Origens::default();
        origens.guardar(&dados);
        assert_eq!(
            origens.trechos.len(),
            dados["itens"].as_array().unwrap().len()
        );
        for t in &origens.trechos {
            assert!(texto.contains(&format!("[{}]", t.marca)), "{texto}");
        }
        let itens = dados["itens"].as_array().unwrap();
        let lugares: BTreeSet<&str> = itens.iter().filter_map(|i| i["lugar"].as_str()).collect();
        let todos = ["caderno", "documentos", "lembranças", "projetos"];
        assert_eq!(lugares, BTreeSet::from(todos));
        let tudo = dobrar(&dados.to_string());
        assert!(tudo.contains("lei.pdf"), "{tudo}");
        for alheio in ["beta", "igp-m", "9%", "salario"] {
            assert!(!tudo.contains(alheio), "{alheio}: {tudo}");
        }
    }

    #[test]
    fn a_troca_diz_de_que_cliente_e_a_conversa() {
        let c = Clientes::novo(vec!["Alfa".into(), "Beta".into()]);
        let fala = |t: &str| {
            Some(Fala {
                mensagem: "m".into(),
                texto: t.into(),
            })
        };
        let achado = |pergunta: &str, seguinte: &str| busca_conversas::Achado {
            projeto: None,
            titulo: "Chat".into(),
            conversa: None,
            thread: Some("t".into()),
            mensagem: "m".into(),
            papel: "bot".into(),
            em: String::new(),
            trecho: "São R$ 5 mil.".into(),
            texto: "São R$ 5 mil.".into(),
            troca: Some(Troca {
                pergunta: fala(pergunta),
                resposta: None,
                seguinte: fala(seguinte),
            }),
        };
        let mut a = achado("Quanto deve a Beta?", "ok");
        assert!(!c.conversa_cabe(&mut a, Some("Alfa")));
        assert!(!c.conversa_cabe(&mut a, None));
        assert!(c.conversa_cabe(&mut a, Some("Beta")));
        // O nome está na mensagem, fora do trecho.
        let mut a = achado("Quanto deve?", "ok");
        a.texto.push_str(" É o que a Beta deve.");
        assert!(!c.conversa_cabe(&mut a, Some("Alfa")));
        // O assunto seguinte é de outro cliente: some só ele.
        let mut a = achado("Quanto deve a Beta?", "E a Alfa?");
        assert!(c.conversa_cabe(&mut a, Some("Beta")));
        let t = a.troca.unwrap();
        assert!(t.pergunta.is_some() && t.seguinte.is_none());
    }

    #[tokio::test]
    async fn conversa_so_aparece_para_a_pessoa() {
        let d = tempfile::tempdir().unwrap();
        let st = cena(d.path()).await;
        let quem = Identidade::local();
        let threads = ThreadsStore::open(":memory:").unwrap();
        let t = threads.create(&quem, "Ligação", "bot").unwrap();
        threads
            .add_message(&quem, &t.id, "user", "Combinei o reajuste por telefone.")
            .unwrap();
        let pedido = |cliente: Option<&str>| Pedido {
            q: "reajuste por telefone".into(),
            cliente: cliente.map(str::to_string),
            limite: Some(20),
        };
        let estado = Estado {
            execucoes: st.clone(),
            threads,
            busca: BuscaConversas::open(":memory:").unwrap(),
        };
        let r = get_buscar(State(estado), quem, Query(pedido(None))).await;
        let corpo = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        let corpo: Value = serde_json::from_slice(&corpo).unwrap();
        assert_eq!(corpo["achados"][0]["lugar"], "conversas", "{corpo}");

        let ctx = Contexto {
            bot: Some("assistente".into()),
            ..Default::default()
        };
        let s = ferramenta(&st)
            .executar(json!({"pergunta": "reajuste por telefone"}), &ctx)
            .await
            .unwrap();
        assert!(!s.dados.unwrap().to_string().contains("telefone."));
    }
}
