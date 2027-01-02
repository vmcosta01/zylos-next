//! Esquecer um nome de verdade (F89.11).
//!
//! - `POST /api/v1/cerebro/esquecer/previa` `{nomes}`: tudo o que vai sair, sem mudar nada.
//! - `POST /api/v1/cerebro/esquecer` `{nomes, manter, confirmo: true}`: tira das páginas e dos
//!   anexos, da cópia dos documentos usada na busca, das lembranças, da memória dos projetos, das
//!   conversas, do histórico das execuções terminadas e do que a evolução aprendeu, também nas
//!   versões antigas. `manter`: as chaves da prévia que ficam.
//!   Não tem volta. Devolve os arquivos da pasta de dados em que o nome ainda aparece.
//!
//! Só dono e admin: mexe no que é de todos do tenant.

#![allow(
    clippy::result_large_err,
    reason = "o Err já é a resposta HTTP pronta, devolvida uma vez"
)]

use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::PoisonError;

use axum::extract::State;
use axum::response::Response;
use axum::routing::post;
use axum::{Json, Router};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, OpenFlags};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use zylos_cerebro::esquecer::{enxugar, Nomes};
use zylos_cerebro::Erro;
use zylos_evolucao::conhecimento::{Conhecimento, Trecho};
use zylos_ferramentas::memoria;
use zylos_memory_system::{ContextNode, ContextQuery, MemoryScope};
use zylos_rag::Indice;

use crate::busca_conversas::BuscaConversas;
use crate::caderno_api::{do_cerebro, invalido, sem_permissao};
use crate::cerebro_escrita::texto_do_documento;
use crate::execucoes_api::ExecucoesState;
use crate::identidade::Identidade;
use crate::threads_api::ThreadsStore;

/// Frases de cada item que a prévia mostra.
const FRASES: usize = 5;
/// Arquivo de texto maior que isto a varredura não lê.
const MAX_ARQUIVO: u64 = 20 * 1024 * 1024;
/// Pastas que a varredura não abre: cópias inteiras, trabalho dos bots e o que se baixa de novo.
const NAO_ABRE: [&str; 7] = [
    "backups",
    "espacos",
    "modelos",
    "runtimes",
    "atualizacao",
    "logs",
    "tmp",
];
/// Livros assinados: mudar uma linha quebraria a prova de todas as outras.
const ASSINADOS: [&str; 2] = ["auditoria.db", "evidencias.db"];

#[derive(Clone)]
pub struct Esquecedor {
    pub st: ExecucoesState,
    pub threads: ThreadsStore,
    pub busca: BuscaConversas,
    /// A pasta de dados inteira, que a varredura do fim percorre.
    pub dados: PathBuf,
    /// Onde os bots guardam as lembranças.
    pub memoria: PathBuf,
}

/// Uma coisa que sai, inteira ou em frases.
#[derive(Debug, Serialize)]
struct Item {
    /// `pagina/<id>`, `documento/<coleção>/<nome>`, `lembranca/<id>`,
    /// `projeto/<projeto>/<assunto>`, `conversa/<id>` ou `aprendido/<arquivo>`.
    chave: String,
    titulo: String,
    inteiro: bool,
    frases: Vec<String>,
}

#[derive(Debug, Serialize)]
struct Ficou {
    arquivo: String,
    /// `assinado`, `caderno`, `projeto` ou `outro`.
    tipo: &'static str,
}

fn erro(e: impl std::fmt::Display) -> Erro {
    Erro::Invalido(e.to_string())
}

/// Fora das threads do servidor: lê e grava arquivos e bancos.
async fn no_disco<T: Send + 'static>(
    f: impl FnOnce() -> Result<T, Erro> + Send + 'static,
) -> Result<T, Erro> {
    tokio::task::spawn_blocking(f).await.map_err(erro)?
}

fn primeiras(mut frases: Vec<String>) -> Vec<String> {
    frases.truncate(FRASES);
    frases
}

fn cita_json(nomes: &Nomes, v: &Value) -> bool {
    nomes.limpar_json(&mut v.clone())
}

/// O JSON sem as frases que citam os nomes, ou `None` se não cita. O que liga uma execução ao
/// bot e à conversa fica.
fn json_sem(nomes: &Nomes, texto: &str) -> Option<String> {
    let mut v: Value = serde_json::from_str(texto).ok()?;
    let ligam =
        ["id", "bot", "conversa_id", "tenant", "dono"].map(|campo| (campo, v.get(campo).cloned()));
    if !nomes.limpar_json(&mut v) {
        return None;
    }
    if let Some(campos) = v.as_object_mut() {
        for (campo, valor) in ligam {
            if let Some(valor) = valor {
                campos.insert(campo.into(), valor);
            }
        }
    }
    Some(v.to_string()).filter(|novo| novo != texto)
}

/// O rastro das conversas, que a evolução guarda por execução.
const RASTRO: &str = "bruto/";

/// Cada um mexe no que aprenderam do seu tenant; no que é de todos, só quem cuida da instalação.
fn pode_limpar(quem: &Identidade, arquivo: &str) -> bool {
    match arquivo.split('/').collect::<Vec<_>>().as_slice() {
        ["bruto" | "memoria", dono, _, ..] | ["arquivo", "regras", dono, _, ..] => {
            *dono == zylos_evolucao::memoria::seguro(&quem.tenant)
        }
        _ => quem.administra_a_instalacao(),
    }
}

/// O texto de um arquivo aprendido sem as frases que citam os nomes, ou `None` se não cita.
fn aprendido_sem(nomes: &Nomes, arquivo: &str, texto: &str) -> Option<String> {
    if arquivo.ends_with(".json") && serde_json::from_str::<Value>(texto).is_ok() {
        return json_sem(nomes, texto);
    }
    nomes.cita(texto).then(|| nomes.tirar_frases(texto).0)
}

impl Esquecedor {
    /// O que a evolução aprendeu, também com ela desligada.
    fn aprendido(&self) -> Result<Option<Conhecimento>, Erro> {
        if let Some(evo) = &self.st.memoria.evolucao {
            return Ok(Some(evo.evolucao().conhecimento().clone()));
        }
        let pasta = self.dados.join("conhecimento");
        if !pasta.join(".git").exists() {
            return Ok(None);
        }
        Conhecimento::abrir(pasta).map(Some).map_err(erro)
    }

    /// Os arquivos aprendidos que citam um dos nomes, com as frases.
    fn aprendidos(
        &self,
        quem: &Identidade,
        nomes: &Nomes,
    ) -> Result<Vec<(String, Vec<String>)>, Erro> {
        let Some(c) = self.aprendido()? else {
            return Ok(Vec::new());
        };
        let mut achados = Vec::new();
        for camada in zylos_evolucao::conhecimento::CAMADAS {
            for arquivo in c.listar(camada).map_err(erro)? {
                if !pode_limpar(quem, &arquivo) {
                    continue;
                }
                // Um arquivo que não é texto não tem frase para tirar.
                let texto = c.ler(&arquivo).ok().flatten().unwrap_or_default();
                if aprendido_sem(nomes, &arquivo, &texto).is_some() {
                    achados.push((arquivo, nomes.tirar_frases(&texto).1));
                }
            }
        }
        Ok(achados)
    }

    async fn lembrancas(&self, tenant: &str, nomes: &Nomes) -> Result<Vec<ContextNode>, Erro> {
        let Some(grafo) = &self.st.memoria.memoria_grafo else {
            return Ok(Vec::new());
        };
        let pedido = ContextQuery {
            scope: Some(MemoryScope::Agent),
            ..Default::default()
        };
        let mut nos = grafo.query(pedido).await.map_err(erro)?;
        nos.retain(|n| {
            crate::cerebro_busca::lembranca_do_tenant(&n.owner_id, tenant)
                && (cita_json(nomes, &n.content) || n.tags.iter().any(|t| nomes.cita(t)))
        });
        Ok(nos)
    }

    /// Os documentos que citam um dos nomes: coleção, nome e as frases.
    fn documentos(
        &self,
        tenant: &str,
        nomes: &Nomes,
    ) -> Result<Vec<(String, String, Vec<String>)>, Erro> {
        let indice = self.st.areas.documentos.indice(tenant).map_err(erro)?;
        let mut achados = Vec::new();
        for c in indice.colecoes().map_err(erro)? {
            for d in indice.documentos(&c.nome).map_err(erro)? {
                let texto = texto_do_documento(&indice, &c.nome, &d.nome).map_err(erro)?;
                let frases = nomes.tirar_frases(&texto).1;
                let no_nome = [&c.nome, &d.nome, &d.origem].iter().any(|t| nomes.cita(t));
                if no_nome || !frases.is_empty() {
                    achados.push((c.nome.clone(), d.nome, frases));
                }
            }
        }
        Ok(achados)
    }

    /// As notas da memória dos projetos que citam um dos nomes: projeto, assunto, o texto sem as
    /// frases e as frases. Texto vazio: sai inteira.
    fn projetos(&self, tenant: &str, nomes: &Nomes) -> Vec<(String, String, String, Vec<String>)> {
        let loja = self.st.areas.empresas.do_tenant(tenant);
        let mut achados = Vec::new();
        for p in loja.listar() {
            for n in loja.memoria(&p.nome) {
                let texto = loja.ler_memoria(&p.nome, &n.assunto).unwrap_or_default();
                let (mut resta, frases) = nomes.tirar_frases(&texto);
                let no_nome = nomes.cita(&n.assunto);
                if !no_nome && frases.is_empty() {
                    continue;
                }
                if no_nome || resta.trim().is_empty() {
                    resta.clear();
                }
                achados.push((p.nome.clone(), n.assunto, resta, frases));
            }
        }
        achados
    }

    fn execucoes(&self, tenant: &str, nomes: &Nomes, aplicar: bool) -> Result<usize, Erro> {
        let troca = |t: &str| json_sem(nomes, t);
        let gravadas = match &self.st.banco {
            Some(b) => b.reescrever(tenant, &troca, aplicar).map_err(erro)?,
            None => 0,
        };
        if !aplicar {
            return Ok(gravadas);
        }
        // As mesmas, na memória do gateway.
        for entrada in self.st.execucoes.iter() {
            let mut e = entrada
                .execucao
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if e.tenant != tenant || !e.estado.terminou() {
                continue;
            }
            let texto = serde_json::to_string(&*e).map_err(erro)?;
            if let Some(novo) = troca(&texto) {
                let (tenant, dono, ficha) = (e.tenant.clone(), e.dono.clone(), e.ficha);
                *e = serde_json::from_str(&novo).map_err(erro)?;
                (e.tenant, e.dono, e.ficha) = (tenant, dono, ficha);
            }
            let mut eventos = entrada
                .eventos
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            for ev in eventos.iter_mut() {
                nomes.limpar_json(ev);
            }
        }
        Ok(gravadas)
    }

    async fn previa(&self, quem: &Identidade, nomes: &Nomes) -> Result<Value, Erro> {
        let lembrancas = self.lembrancas(&quem.tenant, nomes).await?;
        let (eu, quem, nomes) = (self.clone(), quem.clone(), nomes.clone());
        no_disco(move || {
            let tenant = quem.tenant.clone();
            let paginas = eu
                .st
                .areas
                .cadernos
                .do_tenant(&tenant)?
                .previa_de_esquecer(&nomes)?;
            let mut itens: Vec<Item> = paginas
                .paginas
                .into_iter()
                .map(|p| Item {
                    chave: format!("pagina/{}", p.id),
                    titulo: p.titulo,
                    inteiro: p.frases.is_empty(),
                    frases: primeiras(p.frases),
                })
                .collect();
            itens.extend(paginas.recados.into_iter().map(|(chave, texto)| Item {
                chave: format!("recado/{chave}"),
                titulo: texto,
                inteiro: true,
                frases: Vec::new(),
            }));
            for (colecao, nome, frases) in eu.documentos(&tenant, &nomes)? {
                itens.push(Item {
                    chave: format!("documento/{colecao}/{nome}"),
                    titulo: format!("{colecao} › {nome}"),
                    inteiro: true,
                    frases: primeiras(frases),
                });
            }
            itens.extend(lembrancas.iter().map(|n| Item {
                chave: format!("lembranca/{}", n.id),
                titulo: memoria::mascarar_texto(n.content["texto"].as_str().unwrap_or_default()),
                inteiro: true,
                frases: Vec::new(),
            }));
            for (projeto, assunto, resta, frases) in eu.projetos(&tenant, &nomes) {
                itens.push(Item {
                    chave: format!("projeto/{projeto}/{assunto}"),
                    titulo: format!("{projeto} › {assunto}"),
                    inteiro: resta.is_empty(),
                    frases: primeiras(frases),
                });
            }
            let frases = std::cell::RefCell::new(Vec::<Vec<String>>::new());
            let troca = |t: &str| {
                let (resta, saem) = nomes.tirar_frases(t);
                let cita = !saem.is_empty();
                if cita {
                    frases.borrow_mut().push(saem);
                }
                cita.then_some(resta)
            };
            // Um lote de frases por texto, na ordem das conversas.
            let conversas = eu
                .threads
                .reescrever(&tenant, &HashSet::new(), &troca, false)
                .map_err(|e| erro(format!("conversas: {e:?}")))?;
            let mut frases = frases.into_inner().into_iter();
            for (id, nome, n) in conversas {
                let dela: Vec<String> = frases.by_ref().take(n).flatten().collect();
                itens.push(Item {
                    chave: format!("conversa/{id}"),
                    titulo: nome,
                    inteiro: false,
                    frases: primeiras(dela),
                });
            }
            // O rastro é o histórico das execuções noutro lugar: entra na mesma conta.
            let (rastros, aprendidos): (Vec<_>, Vec<_>) = eu
                .aprendidos(&quem, &nomes)?
                .into_iter()
                .partition(|(arquivo, _)| arquivo.starts_with(RASTRO));
            for (arquivo, frases) in aprendidos {
                itens.push(Item {
                    chave: format!("aprendido/{arquivo}"),
                    titulo: arquivo,
                    inteiro: false,
                    frases: primeiras(frases),
                });
            }
            Ok(json!({
                "itens": itens,
                "anexos": paginas.anexos,
                "antigos": paginas.antigos + eu.projetos_antigos(&tenant, &nomes).len(),
                "execucoes": eu.execucoes(&tenant, &nomes, false)?.max(rastros.len()),
            }))
        })
        .await
    }

    async fn esquecer(
        &self,
        quem: &Identidade,
        nomes: &Nomes,
        manter: &HashSet<String>,
    ) -> Result<(), Erro> {
        let tenant = quem.tenant.as_str();
        let ids = |tipo: &str| -> HashSet<String> {
            let ids = manter.iter().filter_map(|c| c.strip_prefix(tipo));
            ids.map(str::to_string).collect()
        };
        // As fontes antes das páginas: assim o bot da escrita não lê de novo o que está saindo.
        let vetores = self.vetores().await?;
        for no in self.lembrancas(tenant, nomes).await? {
            if let Some(grafo) = &self.st.memoria.memoria_grafo {
                if !manter.contains(&format!("lembranca/{}", no.id)) {
                    memoria::esquecer(grafo, vetores.as_ref(), &no)
                        .await
                        .map_err(erro)?;
                }
            }
        }
        if let Some(grafo) = &self.st.memoria.memoria_grafo {
            let sai = |dono: &str, no: &str| {
                crate::cerebro_busca::lembranca_do_tenant(dono, tenant)
                    && serde_json::from_str(no).is_ok_and(|v| cita_json(nomes, &v))
            };
            grafo.esquecer_lapides(sai).await.map_err(erro)?;
        }
        let conversas = ids("conversa/");
        let (eu, quem, dono, n, ficam) = (
            self.clone(),
            quem.clone(),
            tenant.to_string(),
            nomes.clone(),
            manter.clone(),
        );
        no_disco(move || {
            let indice = eu.st.areas.documentos.indice(&dono).map_err(erro)?;
            for (colecao, nome, _) in eu.documentos(&dono, &n)? {
                if !ficam.contains(&format!("documento/{colecao}/{nome}")) {
                    indice.remover(&colecao, &nome).map_err(erro)?;
                }
            }
            for c in indice.colecoes().map_err(erro)? {
                if c.documentos == 0 && n.cita(&c.nome) {
                    indice.apagar_colecao(&c.nome).map_err(erro)?;
                }
            }
            indice.enxugar().map_err(erro)?;
            if let Some(v) = &vetores {
                v.enxugar().map_err(erro)?;
            }
            let loja = eu.st.areas.empresas.do_tenant(&dono);
            for (projeto, assunto, resta, _) in eu.projetos(&dono, &n) {
                if ficam.contains(&format!("projeto/{projeto}/{assunto}")) {
                    continue;
                }
                loja.esquecer_na_memoria(&projeto, &assunto, &resta)
                    .map_err(erro)?;
            }
            for (chave, arquivo, resta) in eu.projetos_antigos(&dono, &n) {
                if !ficam.contains(&chave) {
                    zylos_empresa::projeto::deixar_so(&arquivo, &resta).map_err(erro)?;
                }
            }
            let troca = |t: &str| n.cita(t).then(|| n.tirar_frases(t).0);
            eu.threads
                .reescrever(&dono, &conversas, &troca, true)
                .map_err(|e| erro(format!("conversas: {e:?}")))?;
            eu.busca.esvaziar().map_err(erro)?;
            eu.execucoes(&dono, &n, true)?;
            // F110.4: a lista dos que não saem do computador também tem o nome.
            let cadernos = &eu.st.areas.cadernos;
            crate::cerebro_reservados::mudar(&cadernos.pasta_do_tenant(&dono), |lista| {
                lista.retain(|c| !n.cita(c));
            })?;
            crate::cerebro_provas::esquecer(&cadernos.pasta_do_tenant(&dono), |t| n.cita(t))?;
            if let Some(c) = eu.aprendido()? {
                let limpar = |trecho: Trecho<'_>, texto: &str| match trecho {
                    Trecho::Arquivo(a) => (pode_limpar(&quem, a)
                        && !ficam.contains(&format!("aprendido/{a}")))
                    .then(|| aprendido_sem(&n, a, texto))
                    .flatten(),
                    Trecho::Motivo => (quem.administra_a_instalacao() && n.cita(texto))
                        .then(|| n.tirar_frases(texto).0),
                };
                c.esquecer(&limpar).map_err(erro)?;
            }
            Ok(())
        })
        .await?;

        let (cadernos, dono) = (self.st.areas.cadernos.clone(), tenant.to_string());
        let escritor = no_disco(move || cadernos.escritor(&dono)).await?;
        let mut ficam = ids("pagina/");
        ficam.extend(ids("recado/"));
        escritor.esquecer(nomes, &ficam).await?;
        let paginas = self.st.areas.cadernos.busca(tenant).map_err(erro)?;
        paginas.enxugar().await.map_err(erro)?;
        self.enxugar(tenant).await
    }

    /// F110.3: aplica de novo, depois de uma restauração, os pedidos que a cópia não conhecia. O
    /// que falha fica para a próxima partida, e a saúde detalhada avisa.
    pub async fn esquecer_de_novo(&self) {
        let aplicar = async {
            let pedidos = crate::esquecidos::pendentes(&self.dados).map_err(erro)?;
            for p in &pedidos {
                let nomes = Nomes::novo(&p.nomes)?;
                self.esquecer(&p.quem, &nomes, &p.manter).await?;
            }
            crate::esquecidos::concluir(&self.dados).map_err(erro)?;
            Ok::<_, Erro>(pedidos.len())
        };
        match aplicar.await {
            Ok(n) => tracing::info!(pedidos = n, "o que foi esquecido saiu de novo"),
            Err(e) => tracing::warn!(erro = %e, "não apliquei de novo o que foi esquecido"),
        }
    }

    async fn vetores(&self) -> Result<Option<Indice>, Erro> {
        let (arquivo, emb) = (
            self.memoria.join(memoria::VETORES),
            self.st.areas.documentos.embeddings(),
        );
        no_disco(move || {
            if !arquivo.is_file() {
                return Ok(None);
            }
            Indice::abrir(&arquivo, emb).map(Some).map_err(erro)
        })
        .await
    }

    /// Reescreve os bancos em que algo foi apagado, para o texto sair também dos bytes.
    async fn enxugar(&self, tenant: &str) -> Result<(), Erro> {
        let caderno = self
            .st
            .areas
            .cadernos
            .pasta_do_tenant(tenant)
            .join(".zylos");
        // `ZYLOS_EXECUCOES_DB` pode pôr este noutra pasta.
        let execucoes = self.st.banco.as_ref().and_then(|b| b.arquivo());
        let bancos = [
            caderno.join("cerebro.db"),
            caderno.join("escritor.db"),
            self.memoria.join("memoria.db"),
            self.dados.join("threads.db"),
            self.dados.join("busca_conversas.db"),
            execucoes.unwrap_or_else(|| self.dados.join("execucoes.db")),
        ];
        no_disco(move || bancos.iter().try_for_each(|b| enxugar(b))).await
    }

    /// As versões anteriores da memória dos projetos que citam um dos nomes: a chave do assunto,
    /// o arquivo e o texto sem as frases. Texto vazio: sai inteira.
    fn projetos_antigos(&self, tenant: &str, nomes: &Nomes) -> Vec<(String, PathBuf, String)> {
        let loja = self.st.areas.empresas.do_tenant(tenant);
        let mut achados = Vec::new();
        for p in loja.listar() {
            for (arquivo, assunto, texto) in loja.memoria_antiga(&p.nome) {
                let (mut resta, frases) = nomes.tirar_frases(&texto);
                if nomes.cita(&assunto) {
                    resta.clear();
                } else if frases.is_empty() {
                    continue;
                }
                achados.push((format!("projeto/{}/{assunto}", p.nome), arquivo, resta));
            }
        }
        achados
    }

    /// Os arquivos da pasta de dados em que um dos nomes ainda aparece.
    fn varrer(&self, nomes: &Nomes) -> Result<Vec<Ficou>, Erro> {
        let mut ficou = Vec::new();
        let mut pastas = vec![self.dados.clone()];
        while let Some(pasta) = pastas.pop() {
            for item in std::fs::read_dir(pasta)? {
                let item = item?;
                let caminho = item.path();
                let relativo = caminho.strip_prefix(&self.dados).unwrap_or(&caminho);
                let relativo = relativo.to_string_lossy().replace('\\', "/");
                let tipo = item.file_type()?;
                if tipo.is_dir() {
                    if !NAO_ABRE.contains(&relativo.as_str()) {
                        pastas.push(caminho);
                    }
                    continue;
                }
                let auxiliar = [".db-wal", ".db-shm", ".db-journal"]
                    .iter()
                    .any(|f| relativo.ends_with(f));
                if !tipo.is_file() || auxiliar {
                    continue;
                }
                let tem = nomes.cita(&relativo)
                    || if relativo.ends_with(".db") {
                        banco_cita(&caminho, nomes)
                    } else {
                        item.metadata()?.len() <= MAX_ARQUIVO
                            && nomes.cita(&String::from_utf8_lossy(&std::fs::read(&caminho)?))
                    };
                if tem {
                    let tipo = match relativo.split('/').next().unwrap_or_default() {
                        nome if ASSINADOS.contains(&nome) => "assinado",
                        "cerebro" => "caderno",
                        "empresas" => "projeto",
                        _ => "outro",
                    };
                    ficou.push(Ficou {
                        arquivo: relativo,
                        tipo,
                    });
                }
            }
        }
        ficou.sort_by(|a, b| a.arquivo.cmp(&b.arquivo));
        Ok(ficou)
    }

    /// As pastas que [`Self::varrer`] não abre e que podem ter o nome.
    fn nao_olhadas(&self) -> Vec<&'static str> {
        let cheia = |p: &&str| {
            std::fs::read_dir(self.dados.join(p)).is_ok_and(|mut itens| itens.next().is_some())
        };
        ["backups", "espacos"].into_iter().filter(cheia).collect()
    }
}

/// Se alguma célula de texto do banco cita. Banco que não abre conta como que cita: a pessoa
/// precisa saber que ele não foi conferido.
fn banco_cita(arquivo: &Path, nomes: &Nomes) -> bool {
    let olhar = || -> rusqlite::Result<bool> {
        let c = Connection::open_with_flags(arquivo, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        c.busy_timeout(std::time::Duration::from_secs(5))?;
        let tabelas: Vec<String> = c
            .prepare(
                "SELECT name FROM sqlite_master
                 WHERE type = 'table' AND sql NOT LIKE 'CREATE VIRTUAL%'",
            )?
            .query_map([], |l| l.get(0))?
            .collect::<Result<_, _>>()?;
        for t in tabelas {
            let mut consulta =
                c.prepare(&format!("SELECT * FROM \"{}\"", t.replace('"', "\"\"")))?;
            let colunas = consulta.column_count();
            let mut linhas = consulta.query([])?;
            while let Some(l) = linhas.next()? {
                for i in 0..colunas {
                    if let ValueRef::Text(t) = l.get_ref(i)? {
                        // Num JSON, `\nNome` esconderia o nome atrás do `n`.
                        let t = String::from_utf8_lossy(t).replace("\\n", " ");
                        if nomes.cita(&t) {
                            return Ok(true);
                        }
                    }
                }
            }
        }
        Ok(false)
    };
    olhar().unwrap_or_else(|erro| {
        tracing::warn!(arquivo = %arquivo.display(), %erro, "banco não conferido");
        true
    })
}

pub fn rotas(e: Esquecedor) -> Router {
    Router::new()
        .route("/cerebro/esquecer/previa", post(post_previa))
        .route("/cerebro/esquecer", post(post_esquecer))
        .with_state(e)
}

#[derive(Deserialize)]
struct Pedido {
    nomes: Vec<String>,
    #[serde(default)]
    manter: HashSet<String>,
    #[serde(default)]
    confirmo: bool,
}

async fn post_previa(
    State(e): State<Esquecedor>,
    quem: Identidade,
    Json(p): Json<Pedido>,
) -> Result<Json<Value>, Response> {
    if !quem.papel_amplo() {
        return Err(sem_permissao());
    }
    let nomes = Nomes::novo(&p.nomes).map_err(do_cerebro)?;
    let previa = e.previa(&quem, &nomes).await.map_err(do_cerebro)?;
    Ok(Json(previa))
}

async fn post_esquecer(
    State(e): State<Esquecedor>,
    quem: Identidade,
    Json(p): Json<Pedido>,
) -> Result<Json<Value>, Response> {
    if !quem.papel_amplo() {
        return Err(sem_permissao());
    }
    if !p.confirmo {
        return Err(invalido(
            "esquecer não tem volta: veja a prévia e mande confirmo = true".into(),
        ));
    }
    let nomes = Nomes::novo(&p.nomes).map_err(do_cerebro)?;
    let (dados, pedido) = (
        e.dados.clone(),
        crate::esquecidos::Pedido {
            em: chrono::Utc::now(),
            quem: quem.clone(),
            nomes: p.nomes,
            manter: p.manter.clone(),
        },
    );
    no_disco(move || crate::esquecidos::anotar(&dados, pedido).map_err(erro))
        .await
        .map_err(do_cerebro)?;
    e.esquecer(&quem, &nomes, &p.manter)
        .await
        .map_err(do_cerebro)?;
    // A pasta de dados tem coisa de todos os tenants.
    if !quem.administra_a_instalacao() {
        return Ok(Json(json!({ "ficou": null, "nao_olhadas": [] })));
    }
    let r =
        no_disco(move || Ok(json!({ "ficou": e.varrer(&nomes)?, "nao_olhadas": e.nao_olhadas() })));
    r.await.map(Json).map_err(do_cerebro)
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Arc;
    use tower::ServiceExt;
    use zylos_agente::{EstadoExecucao, Execucao, TENANT_LOCAL};
    use zylos_cerebro::cabecalho::Tipo;
    use zylos_cerebro::cofre::{Autor, Nova};
    use zylos_ferramentas::{Contexto, Registro};

    /// O zylos aberto em `dados`, com o que já estiver lá.
    fn abrir(dados: &Path) -> Esquecedor {
        let pasta = dados.join("memoria");
        let cfg = zylos_pensar::Config {
            pasta_bots: dados.join("bots"),
            ..zylos_pensar::Config::do_ambiente()
        };
        let banco = zylos_agente::duravel::Banco::abrir(&dados.join("execucoes.db")).unwrap();
        let mut st = ExecucoesState::novo(cfg, Default::default(), Registro::novo())
            .com_cadernos(dados.join("cerebro"))
            .com_documentos(dados.join("documentos"))
            .com_empresas(dados.join("empresas"))
            .com_banco(Arc::new(banco));
        st.memoria.memoria_grafo = Some(memoria::grafo_da_pasta(&pasta).unwrap());
        Esquecedor {
            st,
            threads: ThreadsStore::open(dados.join("threads.db").to_str().unwrap()).unwrap(),
            busca: BuscaConversas::open(dados.join("busca_conversas.db").to_str().unwrap())
                .unwrap(),
            dados: dados.to_path_buf(),
            memoria: pasta,
        }
    }

    /// O nome plantado em cada lugar, e em cada lugar também uma coisa que tem de ficar.
    async fn cena(dados: &Path) -> Esquecedor {
        let pasta = dados.join("memoria");
        let emb: Arc<dyn zylos_rag::Embeddings> = Arc::new(zylos_rag::Hash::default());
        let ferramentas = memoria::do_arquivo_com(&pasta, Some(emb), None).unwrap();
        let lembrar = &ferramentas[0];
        let ctx = Contexto {
            bot: Some("ana".into()),
            ..Default::default()
        };
        for texto in ["O Zebulon paga por Pix.", "A luz vence dia dez."] {
            lembrar
                .executar(json!({ "texto": texto }), &ctx)
                .await
                .unwrap();
        }
        let e = abrir(dados);
        let (st, threads, busca) = (&e.st, &e.threads, &e.busca);

        let caderno = st.areas.cadernos.do_tenant(TENANT_LOCAL).unwrap();
        for (cliente, titulo, corpo) in [
            (Some("Zebulon"), "Contrato", "Vence em maio."),
            (None, "Semana", "Pagar a luz. Ligar para o Zebulon."),
        ] {
            let nova = Nova {
                autor: Autor::Pessoa,
                tipo: Tipo::Nota,
                cliente,
                caderno: "",
                titulo,
                corpo,
            };
            caderno.criar(&nova).unwrap();
        }
        let paginas = st.areas.cadernos.busca(TENANT_LOCAL).unwrap();
        paginas.atualizar_tudo().await.unwrap();
        let indice = st.areas.documentos.indice(TENANT_LOCAL).unwrap();
        for (nome, texto) in [
            ("a.pdf", "Contrato com Zebulon de Tal."),
            ("lei.pdf", "O aluguel é anual."),
        ] {
            indice
                .adicionar("geral", nome, "prova", texto)
                .await
                .unwrap();
        }
        let loja = st.areas.empresas.do_tenant(TENANT_LOCAL);
        loja.gravar(&serde_json::from_value(json!({"nome": "obra", "missao": "x"})).unwrap())
            .unwrap();
        // Três versões: as duas primeiras ficam no histórico.
        for texto in [
            "Zebulon.",
            "Entrega em abril. O Zebulon aprova.",
            "Entrega em maio. O Zebulon aprova.",
        ] {
            loja.gravar_memoria("obra", "prazos", texto).unwrap();
        }
        // Sem nada do Zebulon: não pode sair junto.
        loja.gravar_memoria("obra", "vazio", "x").unwrap();
        let vazio = loja.pasta_de("obra").unwrap().join("memoria/vazio.md");
        std::fs::write(vazio, "").unwrap();

        let quem = Identidade::local();
        let t = threads.create(&quem, "Sobre o Zebulon", "ana").unwrap();
        for texto in ["Zebulon ligou.", "Bom dia. O zebulon volta amanhã."] {
            threads.add_message(&quem, &t.id, "user", texto).unwrap();
        }
        busca.buscar(&loja, threads, &quem, "zebulon", 5).unwrap();

        let mut ex = Execucao::nova(zylos_agente::PedidoExecucao {
            bot: "ana".into(),
            tarefa: "Escreva.\nZebulon espera a carta. Seja breve.".into(),
            sistema: String::new(),
            historico: Vec::new(),
            limites: Default::default(),
            aprovacao: Default::default(),
            conversa_id: None,
            espaco_modo: Default::default(),
        });
        ex.estado = EstadoExecucao::Concluida;
        let b = st.banco.clone().unwrap();
        b.salvar(&ex).unwrap();
        b.salvar_eventos(&ex.id, &[(0, json!({"texto": "Oi, Zebulon"}))])
            .unwrap();
        // O que a evolução aprendeu: a versão antiga da lição ainda tem o nome.
        let aprendido = Conhecimento::abrir(dados.join("conhecimento")).unwrap();
        let bruto = json!({ "bot": "ana", "falas": [{ "texto": "Oi.\nZebulon ligou." }] });
        for (motivo, arquivo, texto) in [
            ("Rastro", "bruto/local/2026-12/a.json", bruto.to_string()),
            (
                "Zebulon",
                "wiki/licao.md",
                "Zebulon atrasa.\nConfira a data.\n".into(),
            ),
            ("Lição", "wiki/licao.md", "Confira a data.\n".into()),
            (
                "Memória",
                "memoria/local/memorias.md",
                "- O Zebulon paga em dia\n- A pessoa mora em Serra\n".into(),
            ),
        ] {
            let mudanca = zylos_evolucao::conhecimento::Mudanca {
                origem: zylos_evolucao::conhecimento::Origem::automatica("teste"),
                motivo: motivo.into(),
                acao: None,
                escritas: vec![zylos_evolucao::conhecimento::Escrita::texto(arquivo, texto)],
            };
            aprendido.gravar(&mudanca).unwrap();
        }
        e
    }

    /// Os arquivos com o nome nos bytes ou no caminho.
    fn nos_bytes(pasta: &Path, achados: &mut Vec<String>) {
        for item in std::fs::read_dir(pasta).unwrap() {
            let p = item.unwrap().path();
            let nome = p.to_string_lossy().to_lowercase();
            if p.is_dir() {
                nos_bytes(&p, achados);
            } else if nome.contains("zebulon")
                || String::from_utf8_lossy(&std::fs::read(&p).unwrap())
                    .to_lowercase()
                    .contains("zebulon")
            {
                achados.push(nome);
            }
        }
    }

    fn app(e: &Esquecedor) -> Router {
        Router::new()
            .nest("/api/v1", rotas(e.clone()))
            .layer(axum::middleware::from_fn(crate::identidade::modo_local))
    }

    async fn pedir(app: &Router, uri: &str, corpo: Value) -> (u16, Value) {
        let r = axum::http::Request::builder()
            .method("POST")
            .uri(format!("/api/v1/cerebro/esquecer{uri}"))
            .header("content-type", "application/json")
            .body(axum::body::Body::from(corpo.to_string()))
            .unwrap();
        let r = app.clone().oneshot(r).await.unwrap();
        let s = r.status().as_u16();
        let b = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
        (s, serde_json::from_slice(&b).unwrap_or(Value::Null))
    }

    #[tokio::test]
    async fn depois_de_esquecer_nenhum_byte_tem_o_nome() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let app = app(&e);
        let nomes = json!({ "nomes": ["zebulon"] });
        let (s, previa) = pedir(&app, "/previa", nomes.clone()).await;
        assert_eq!(s, 200, "{previa}");
        let mut itens: Vec<(&str, bool, usize)> = previa["itens"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| {
                (
                    i["chave"].as_str().unwrap().split('/').next().unwrap(),
                    i["inteiro"].as_bool().unwrap(),
                    i["frases"].as_array().unwrap().len(),
                )
            })
            .collect();
        itens.sort_unstable();
        assert_eq!(
            itens,
            [
                ("aprendido", false, 1),
                ("conversa", false, 3),
                ("documento", true, 1),
                ("lembranca", true, 0),
                ("pagina", false, 1),
                ("pagina", true, 0),
                ("projeto", false, 1),
            ]
        );
        assert_eq!(previa["execucoes"], 1);
        // Ver não muda nada, e sem confirmar também não.
        assert_eq!(pedir(&app, "", nomes.clone()).await.0, 422);
        assert_eq!(pedir(&app, "/previa", nomes).await.1, previa);
        for ruins in [json!([]), json!(["a"])] {
            let p = json!({"nomes": ruins, "confirmo": true});
            assert_eq!(pedir(&app, "", p).await.0, 422);
        }

        let (s, r) = pedir(&app, "", json!({"nomes": ["Zebulon"], "confirmo": true})).await;
        assert_eq!((s, &r), (200, &json!({"ficou": [], "nao_olhadas": []})));
        let mut achados = Vec::new();
        nos_bytes(d.path(), &mut achados);
        assert_eq!(achados, [""; 0]);
        // Nem nas versões antigas, que o git guarda comprimidas.
        let git = std::process::Command::new("git")
            .arg("-C")
            .arg(d.path().join("conhecimento"))
            .args(["cat-file", "--batch-all-objects", "--batch"])
            .output()
            .unwrap();
        let versoes = String::from_utf8_lossy(&git.stdout).into_owned();
        assert!(versoes.contains("Confira a data."));
        assert!(!versoes.contains("Zebulon"));

        // O resto ficou.
        let aprendido = e.aprendido().unwrap().unwrap();
        let ler = |a: &str| aprendido.ler(a).unwrap().unwrap();
        assert_eq!(
            ler("memoria/local/memorias.md"),
            "- A pessoa mora em Serra\n"
        );
        assert_eq!(
            ler("bruto/local/2026-12/a.json"),
            json!({ "bot": "ana", "falas": [{ "texto": "Oi.\n" }] }).to_string()
        );
        let caderno = e.st.areas.cadernos.do_tenant(TENANT_LOCAL).unwrap();
        assert_eq!(caderno.listar(None).unwrap()[0].corpo, "Pagar a luz.");
        let indice = e.st.areas.documentos.indice(TENANT_LOCAL).unwrap();
        assert_eq!(indice.buscar("geral", "aluguel", 3).await.unwrap().len(), 1);
        let loja = e.st.areas.empresas.do_tenant(TENANT_LOCAL);
        assert_eq!(
            loja.ler_memoria("obra", "prazos").unwrap(),
            "Entrega em maio."
        );
        assert_eq!(loja.ler_memoria("obra", "vazio").as_deref(), Some(""));
        // Esquecer não guarda cópia do que saiu, e limpa as versões anteriores.
        let antigas = loja.memoria_antiga("obra");
        let antigas: Vec<&str> = antigas.iter().map(|(_, _, t)| t.as_str()).collect();
        assert_eq!(antigas, ["Entrega em abril."]);
        let quem = Identidade::local();
        let t = e.threads.list(&quem).unwrap().remove(0);
        let msgs = e.threads.messages(&quem, &t.id).unwrap();
        let textos: Vec<&str> = msgs.iter().map(|m| m.content.as_str()).collect();
        assert_eq!(
            (t.name.as_str(), textos),
            ("Conversa", vec!["(apagado a pedido)", "Bom dia."])
        );
        let g = e.st.banco.as_ref().unwrap().carregar(1).unwrap().remove(0);
        assert_eq!(
            (g.execucao.bot.as_str(), g.execucao.tarefa.as_str()),
            ("ana", "Escreva.\nSeja breve.")
        );
        let grafo = e.st.memoria.memoria_grafo.as_ref().unwrap();
        assert_eq!(grafo.query(ContextQuery::default()).await.unwrap().len(), 1);
    }

    /// F110.3: esquece, restaura a cópia da véspera e o nome não volta em byte nenhum.
    #[tokio::test]
    async fn restaurar_copia_antiga_nao_traz_o_nome_de_volta() {
        let d = tempfile::tempdir().unwrap();
        let dados = d.path().join(".zylos");
        std::fs::create_dir(&dados).unwrap();
        let lugares = crate::backup_lugares::Lugares::default();
        let (zip, antigo) = (d.path().join("vespera.zip"), d.path().join("antigo"));
        {
            let e = cena(&dados).await;
            crate::backup::fazer(&dados, &lugares, &zip).unwrap();
            // A cópia é de ontem.
            let app = app(&e);
            tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            let p = json!({"nomes": ["Zebulon"], "confirmo": true});
            assert_eq!(pedir(&app, "", p).await.0, 200);
        }
        let voltar = || crate::backup::restaurar(&zip, &dados, &lugares, &|| None).unwrap();
        let (_, postos, aviso) = voltar();
        assert_eq!(aviso, None);
        std::fs::rename(postos[0].antes.as_ref().unwrap(), &antigo).unwrap();
        // A lista não conta o nome.
        for a in ["esquecidos.livro", "esquecer.pendente", "copia.chave"] {
            let b = std::fs::read(dados.join(a)).unwrap();
            assert!(!String::from_utf8_lossy(&b)
                .to_lowercase()
                .contains("zebulon"));
        }
        assert!(crate::esquecidos::ha_pendente(&dados));
        let mut achados = Vec::new();
        nos_bytes(&dados, &mut achados);
        assert!(!achados.is_empty(), "a cópia tinha o nome");

        let e = abrir(&dados);
        e.esquecer_de_novo().await;
        assert!(!crate::esquecidos::ha_pendente(&dados));
        achados.clear();
        nos_bytes(&dados, &mut achados);
        assert_eq!(achados, Vec::<String>::new());
        let loja = e.st.areas.empresas.do_tenant(TENANT_LOCAL);
        assert_eq!(
            loja.ler_memoria("obra", "prazos").unwrap(),
            "Entrega em maio."
        );
    }

    /// O aprendido de outro tenant não é visto nem mudado.
    #[test]
    fn cada_um_limpa_o_que_aprenderam_dele() {
        let eu = Identidade::local();
        assert!(pode_limpar(&eu, "bruto/local/2026-12/a.json"));
        assert!(pode_limpar(&eu, "arquivo/regras/local/x.json"));
        assert!(pode_limpar(&eu, "wiki/licao.md"));
        assert!(!pode_limpar(&eu, "bruto/outro/2026-12/a.json"));
        assert!(!pode_limpar(&eu, "memoria/outro/memorias.md"));
    }

    #[tokio::test]
    async fn o_que_fica_e_dito() {
        let d = tempfile::tempdir().unwrap();
        let e = cena(d.path()).await;
        let app = app(&e);
        std::fs::create_dir_all(d.path().join("backups")).unwrap();
        std::fs::write(d.path().join("backups/a.zip"), "x").unwrap();
        std::fs::write(d.path().join("livre.txt"), "ZEBULON").unwrap();
        let c = Connection::open(d.path().join("evidencias.db")).unwrap();
        c.execute_batch(
            "CREATE TABLE livro (t); INSERT INTO livro VALUES ('{\"a\":\"x\\nZebulon\"}')",
        )
        .unwrap();
        let (_, previa) = pedir(&app, "/previa", json!({"nomes": ["Zebulon"]})).await;
        let chaves: Vec<&Value> = previa["itens"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| &i["chave"])
            .collect();
        let pedido = json!({"nomes": ["Zebulon"], "manter": chaves, "confirmo": true});
        let (_, r) = pedir(&app, "", pedido).await;
        let ficou = r["ficou"].as_array().unwrap();
        let tipo = |arquivo: &str| {
            let f = ficou.iter().find(|f| f["arquivo"] == arquivo);
            f.map(|f| f["tipo"].as_str().unwrap())
        };
        assert_eq!(tipo("evidencias.db"), Some("assinado"));
        assert_eq!(tipo("livre.txt"), Some("outro"));
        assert_eq!(tipo("cerebro/geral/Semana.md"), Some("caderno"));
        assert_eq!(tipo("threads.db"), Some("outro"));
        assert_eq!(r["nao_olhadas"], json!(["backups"]));
        // Tudo o que a pessoa marcou para ficar ficou.
        let (_, de_novo) = pedir(&app, "/previa", json!({"nomes": ["Zebulon"]})).await;
        assert_eq!(de_novo["itens"], previa["itens"]);
    }
}
