use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use async_trait::async_trait;
use serde::Serialize;
use tracing;

use crate::aprovacao::{self, Aprovacoes, Situacao};
use crate::caixa::{CaixaMod, ClienteHttp, Contexto, EstadoMod};
use crate::pacote;
use zylos_assinatura::{Confianca, Vistos};
use zylos_ganchos::{Entrada, Evento, ExecutorWasm, Gancho, Tipo};

mod acoes;
mod telas;
mod temas;
pub use acoes::{
    desligados, gravar_desligados, nativo_ligado, nativos, ComandoInfo, FerramentaInfo, Nativo,
    StatusMod, ARQUIVO_DESLIGADOS, NATIVOS,
};
pub use telas::TelaMod;
pub use temas::{EstiloMod, TemaMod};

pub struct Opcoes {
    pub casa: PathBuf,
    pub projeto: Option<PathBuf>,
    pub modo_seguro: bool,
    pub http: Arc<dyn ClienteHttp>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Escopo {
    Usuario,
    Projeto,
}

#[derive(Debug, Clone, Serialize)]
pub struct InfoMod {
    pub nome: String,
    pub versao: u64,
    pub escopo: Escopo,
    pub pasta: PathBuf,
    pub permissoes: Vec<String>,
    pub ganchos: usize,
}

struct Carregado {
    caixa: Arc<CaixaMod>,
    pasta: PathBuf,
    escopo: Escopo,
    digest: String,
    estado: Mutex<EstadoMod>,
}

pub struct Gerente {
    opcoes: Opcoes,
    seguro: AtomicBool,
    mods: RwLock<BTreeMap<String, Arc<Carregado>>>,
}

/// Modo seguro pedido por quem chamou, pela variável `ZYLOS_MODS_MODO_SEGURO` ou pelo arquivo
/// `<casa>/mods-modo-seguro`.
fn seguro_pedido(o: &Opcoes) -> bool {
    o.modo_seguro
        || matches!(
            std::env::var("ZYLOS_MODS_MODO_SEGURO").as_deref(),
            Ok("1") | Ok("sim") | Ok("true")
        )
        || o.casa.join("mods-modo-seguro").exists()
}

/// Onde ficam as versões já aceitas. Cada pasta de projeto tem a sua conta: a v2 de um mod num
/// projeto não pode fazer a v1 geral parecer uma volta atrás nos outros lugares.
fn arquivo_de_vistos(casa: &Path, pasta: &Path, escopo: Escopo) -> PathBuf {
    match escopo {
        Escopo::Usuario => casa.join("mods-vistos.json"),
        Escopo::Projeto => {
            let pasta = pasta.canonicalize().unwrap_or_else(|_| pasta.to_path_buf());
            let id = hex::encode(Sha256::digest(pasta.to_string_lossy().as_bytes()));
            casa.join("mods-vistos-projetos").join(format!("{id}.json"))
        }
    }
}

impl Gerente {
    pub fn carregar(o: Opcoes) -> (Gerente, Vec<String>) {
        let mut avisos = Vec::new();
        let seguro_efetivo = seguro_pedido(&o);

        if seguro_efetivo {
            avisos.push("modo seguro: nenhum mod carregado".to_string());
            return (
                Gerente {
                    opcoes: o,
                    seguro: AtomicBool::new(true),
                    mods: RwLock::new(BTreeMap::new()),
                },
                avisos,
            );
        }

        let mut mapa_usuario: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut mapa_projeto: BTreeMap<String, PathBuf> = BTreeMap::new();

        let pasta_mods_usuario = o.casa.join("mods");
        if pasta_mods_usuario.is_dir() {
            if let Ok(entries) = fs::read_dir(&pasta_mods_usuario) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        if let Some(nome) = p.file_name().and_then(|n| n.to_str()) {
                            mapa_usuario.insert(nome.to_string(), p);
                        }
                    }
                }
            }
        }

        if let Some(ref proj) = o.projeto {
            let pasta_mods_projeto = proj.join(".zylos/mods");
            if pasta_mods_projeto.is_dir() {
                if let Ok(entries) = fs::read_dir(&pasta_mods_projeto) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            if let Some(nome) = p.file_name().and_then(|n| n.to_str()) {
                                mapa_projeto.insert(nome.to_string(), p);
                            }
                        }
                    }
                }
            }
        }

        let mut todos: BTreeMap<String, (PathBuf, Escopo)> = BTreeMap::new();
        for (nome, pasta) in mapa_usuario {
            todos.insert(nome, (pasta, Escopo::Usuario));
        }
        for (nome, pasta) in mapa_projeto {
            if todos.contains_key(&nome) {
                avisos.push(format!("o mod {} do projeto substitui o do usuário", nome));
            }
            todos.insert(nome, (pasta, Escopo::Projeto));
        }

        let lista_desligados = desligados(&o.casa);
        todos.retain(|nome, _| !lista_desligados.contains(nome.as_str()));

        let caminho_confianca = o.casa.join("mods-chaves.txt");
        let caminho_aprovacoes = o.casa.join(aprovacao::ARQUIVO_APROVACOES);

        let confianca = Confianca::de_arquivo(&caminho_confianca);
        let aprovacoes = Aprovacoes::do_arquivo(&caminho_aprovacoes);

        let mut mods_carregados: BTreeMap<String, Arc<Carregado>> = BTreeMap::new();

        for (nome, (pasta, escopo)) in &todos {
            let pacote_res = pacote::ler_pasta(pasta);
            let pacote = match pacote_res {
                Ok(p) => p,
                Err(e) => {
                    avisos.push(format!("mod {}: {}", pasta.display(), e));
                    continue;
                }
            };
            if pacote.nome != *nome {
                avisos.push(format!(
                    "mod {}: a pasta precisa ter o nome do mod ({})",
                    pasta.display(),
                    pacote.nome
                ));
                continue;
            }

            let mut vistos = Vistos::do_arquivo(&arquivo_de_vistos(&o.casa, pasta, *escopo));
            if let Err(e) =
                aprovacao::conferir_tudo(pasta, &pacote, &confianca, &mut vistos, &aprovacoes)
            {
                avisos.push(format!("mod {}: {}", pasta.display(), e));
                continue;
            }

            let caixa_res = CaixaMod::carregar(pasta, pacote);
            let caixa = match caixa_res {
                Ok(c) => c,
                Err(e) => {
                    avisos.push(format!("mod {}: {}", pasta.display(), e));
                    continue;
                }
            };

            let digest = zylos_assinatura::digest_pasta(pasta).unwrap_or_default();

            let caminho_estado = o.casa.join("mods-estado").join(format!("{}.json", nome));
            let estado = ler_estado(&caminho_estado, nome, &mut avisos);

            mods_carregados.insert(
                nome.clone(),
                Arc::new(Carregado {
                    caixa: Arc::new(caixa),
                    pasta: pasta.clone(),
                    escopo: *escopo,
                    digest,
                    estado: Mutex::new(estado),
                }),
            );
        }

        (
            Gerente {
                opcoes: o,
                seguro: AtomicBool::new(false),
                mods: RwLock::new(mods_carregados),
            },
            avisos,
        )
    }

    pub fn modo_seguro(&self) -> bool {
        self.seguro.load(Ordering::SeqCst)
    }

    pub fn lista(&self) -> Vec<InfoMod> {
        let guarda = self.mods.read().expect("lock envenenado");
        guarda
            .iter()
            .map(|(nome, c)| {
                let pacote = c.caixa.pacote();
                InfoMod {
                    nome: nome.clone(),
                    versao: pacote.versao,
                    escopo: c.escopo,
                    pasta: c.pasta.clone(),
                    permissoes: pacote.permissoes.resumo(),
                    ganchos: pacote.gancho.len(),
                }
            })
            .collect()
    }

    pub fn ganchos(&self) -> Vec<Gancho> {
        let guarda = self.mods.read().expect("lock envenenado");
        ganchos_de(&guarda)
    }

    /// Fotografia dos mods carregados agora, para uma execução (F59.7): recarregar ou
    /// atualizar um mod depois disso não muda o que esta execução usa; a versão nova vale da
    /// próxima execução.
    pub fn fixar(self: &Arc<Self>) -> GerenteFixo {
        let mods = self.mods.read().expect("lock envenenado").clone();
        GerenteFixo {
            gerente: Arc::clone(self),
            mods,
        }
    }

    pub fn recarregar(&self) -> (Vec<String>, Vec<(String, &'static str)>) {
        let mut avisos = Vec::new();
        let mut acoes = Vec::new();

        // O modo seguro vale na hora, mesmo para um gerente já carregado (o gateway guarda o
        // gerente entre execuções): ligou, descarrega tudo; desligou, volta a carregar.
        let seguro = seguro_pedido(&self.opcoes);
        self.seguro.store(seguro, Ordering::SeqCst);
        if seguro {
            if let Ok(mut m) = self.mods.write() {
                for nome in std::mem::take(&mut *m).into_keys() {
                    acoes.push((nome, "removido"));
                }
            }
            avisos.push("modo seguro: nenhum mod carregado".to_string());
            return (avisos, acoes);
        }

        let mut mapa_usuario: BTreeMap<String, PathBuf> = BTreeMap::new();
        let mut mapa_projeto: BTreeMap<String, PathBuf> = BTreeMap::new();

        let pasta_mods_usuario = self.opcoes.casa.join("mods");
        if pasta_mods_usuario.is_dir() {
            if let Ok(entries) = fs::read_dir(&pasta_mods_usuario) {
                for entry in entries.flatten() {
                    let p = entry.path();
                    if p.is_dir() {
                        if let Some(nome) = p.file_name().and_then(|n| n.to_str()) {
                            mapa_usuario.insert(nome.to_string(), p);
                        }
                    }
                }
            }
        }

        if let Some(ref proj) = self.opcoes.projeto {
            let pasta_mods_projeto = proj.join(".zylos/mods");
            if pasta_mods_projeto.is_dir() {
                if let Ok(entries) = fs::read_dir(&pasta_mods_projeto) {
                    for entry in entries.flatten() {
                        let p = entry.path();
                        if p.is_dir() {
                            if let Some(nome) = p.file_name().and_then(|n| n.to_str()) {
                                mapa_projeto.insert(nome.to_string(), p);
                            }
                        }
                    }
                }
            }
        }

        let mut todos: BTreeMap<String, (PathBuf, Escopo)> = BTreeMap::new();
        for (nome, pasta) in mapa_usuario {
            todos.insert(nome, (pasta, Escopo::Usuario));
        }
        for (nome, pasta) in mapa_projeto {
            if todos.contains_key(&nome) {
                avisos.push(format!("o mod {} do projeto substitui o do usuário", nome));
            }
            todos.insert(nome, (pasta, Escopo::Projeto));
        }

        let lista_desligados = desligados(&self.opcoes.casa);
        todos.retain(|nome, _| !lista_desligados.contains(nome.as_str()));

        let caminho_confianca = self.opcoes.casa.join("mods-chaves.txt");
        let caminho_aprovacoes = self.opcoes.casa.join(aprovacao::ARQUIVO_APROVACOES);
        let confianca = Confianca::de_arquivo(&caminho_confianca);
        let aprovacoes = Aprovacoes::do_arquivo(&caminho_aprovacoes);

        let mut novos_mods: BTreeMap<String, Arc<Carregado>> = BTreeMap::new();
        let antigos = {
            let guarda = self.mods.read().expect("lock envenenado");
            guarda.clone()
        };

        for (nome, (pasta, escopo)) in &todos {
            let digest_atual = zylos_assinatura::digest_pasta(pasta).unwrap_or_default();

            if let Some(c) = antigos.get(nome) {
                if c.digest == digest_atual && c.pasta == *pasta && c.escopo == *escopo {
                    novos_mods.insert(nome.clone(), Arc::clone(c));
                    continue;
                }
            }

            let pacote_res = pacote::ler_pasta(pasta);
            let pacote = match pacote_res {
                Ok(p) => p,
                Err(e) => {
                    avisos.push(format!("mod {}: {}", pasta.display(), e));
                    continue;
                }
            };
            if pacote.nome != *nome {
                avisos.push(format!(
                    "mod {}: a pasta precisa ter o nome do mod ({})",
                    pasta.display(),
                    pacote.nome
                ));
                continue;
            }

            let mut vistos =
                Vistos::do_arquivo(&arquivo_de_vistos(&self.opcoes.casa, pasta, *escopo));
            if let Err(e) =
                aprovacao::conferir_tudo(pasta, &pacote, &confianca, &mut vistos, &aprovacoes)
            {
                avisos.push(format!("mod {}: {}", pasta.display(), e));
                continue;
            }

            let caixa_res = CaixaMod::carregar(pasta, pacote);
            let caixa = match caixa_res {
                Ok(c) => c,
                Err(e) => {
                    avisos.push(format!("mod {}: {}", pasta.display(), e));
                    continue;
                }
            };

            let caminho_estado = self
                .opcoes
                .casa
                .join("mods-estado")
                .join(format!("{}.json", nome));
            let estado = ler_estado(&caminho_estado, nome, &mut avisos);

            let acao = if antigos.contains_key(nome) {
                avisos.push(format!(
                    "mod {nome}: versão nova carregada; execuções que já estão rodando terminam \
                     com a anterior, a nova vale da próxima"
                ));
                "recarregado"
            } else {
                "carregado"
            };
            acoes.push((nome.clone(), acao));

            novos_mods.insert(
                nome.clone(),
                Arc::new(Carregado {
                    caixa: Arc::new(caixa),
                    pasta: pasta.clone(),
                    escopo: *escopo,
                    digest: digest_atual,
                    estado: Mutex::new(estado),
                }),
            );
        }

        for nome in antigos.keys() {
            if !novos_mods.contains_key(nome) {
                acoes.push((nome.clone(), "removido"));
            }
        }

        {
            let mut guarda = self.mods.write().expect("lock envenenado");
            *guarda = novos_mods;
        }

        (avisos, acoes)
    }

    pub fn desligar_todos(&self) -> std::io::Result<()> {
        // Modo seguro já, em memória, e no arquivo (que `recarregar` também respeita).
        self.seguro.store(true, Ordering::SeqCst);
        {
            let mut guarda = self.mods.write().expect("lock envenenado");
            guarda.clear();
        }
        let caminho = self.opcoes.casa.join("mods-modo-seguro");
        if let Some(pai) = caminho.parent() {
            fs::create_dir_all(pai)?;
        }
        fs::write(&caminho, b"1")?;
        Ok(())
    }

    pub fn evento(&self, nome: &str, tipo: &str, entrada: &str) -> Result<String, String> {
        let carregado = {
            let guarda = self.mods.read().expect("lock envenenado");
            Arc::clone(
                guarda
                    .get(nome)
                    .ok_or_else(|| format!("o mod {} não está carregado", nome))?,
            )
        };
        self.evento_em(&carregado, nome, tipo, entrada)
    }

    fn evento_em(
        &self,
        carregado: &Carregado,
        nome: &str,
        tipo: &str,
        entrada: &str,
    ) -> Result<String, String> {
        let mut ctx = Contexto {
            pasta_projeto: self.opcoes.projeto.clone(),
            estado: {
                let e = carregado.estado.lock().expect("lock envenenado");
                e.clone()
            },
            http: Arc::clone(&self.opcoes.http),
            logs: Vec::new(),
        };

        let res = carregado.caixa.evento(tipo, entrada, &mut ctx);

        for log in &ctx.logs {
            tracing::info!(mod_nome = nome, "{}", log);
        }

        let saida = res.map_err(|e| e.to_string())?;

        let mudou = {
            let mut estado_guarda = carregado.estado.lock().expect("lock envenenado");
            if *estado_guarda != ctx.estado {
                *estado_guarda = ctx.estado.clone();
                true
            } else {
                false
            }
        };

        if mudou {
            let pasta_estado = self.opcoes.casa.join("mods-estado");
            if fs::create_dir_all(&pasta_estado).is_ok() {
                let caminho_final = pasta_estado.join(format!("{}.json", nome));
                let caminho_tmp = pasta_estado.join(format!("{}.tmp", nome));
                if let Ok(json) = serde_json::to_string(&ctx.estado) {
                    if fs::write(&caminho_tmp, json.as_bytes()).is_ok() {
                        let _ = fs::rename(&caminho_tmp, &caminho_final);
                    }
                }
            }
        }

        Ok(saida)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Relatorio {
    pub nome: Option<String>,
    pub versao: Option<u64>,
    pub permissoes: Vec<String>,
    /// `None` significa sucesso, `Some(msg)` contém o erro.
    pub pacote: Option<String>,
    /// `None` significa sucesso, `Some(msg)` contém o erro.
    pub assinatura: Option<String>,
    /// `None` significa sucesso, `Some(msg)` contém o erro.
    pub codigo: Option<String>,
    pub aprovacao: String,
}

impl Relatorio {
    pub fn ok(&self) -> bool {
        self.pacote.is_none() && self.assinatura.is_none() && self.codigo.is_none()
    }
}

pub fn validar_pasta(pasta: &Path, casa: &Path) -> Relatorio {
    let caminho_confianca = casa.join("mods-chaves.txt");
    let caminho_aprovacoes = casa.join(aprovacao::ARQUIVO_APROVACOES);

    let confianca = Confianca::de_arquivo(&caminho_confianca);
    let aprovacoes = Aprovacoes::do_arquivo(&caminho_aprovacoes);
    let mut vistos = Vistos::em_memoria();

    let pacote_res = pacote::ler_pasta(pasta);
    let pacote = match pacote_res {
        Ok(p) => p,
        Err(e) => {
            return Relatorio {
                nome: None,
                versao: None,
                permissoes: vec![],
                pacote: Some(e.to_string()),
                assinatura: None,
                codigo: None,
                aprovacao: String::new(),
            };
        }
    };

    let nome = pacote.nome.clone();
    let versao = pacote.versao;
    let permissoes = pacote.permissoes.resumo();

    // Só a assinatura: a aprovação aparece à parte em `aprovacao`.
    let assinatura_err = aprovacao::conferir_assinatura(pasta, &pacote, &confianca, &mut vistos)
        .err()
        .map(|e| e.to_string());

    let codigo_err = CaixaMod::carregar(pasta, pacote.clone())
        .err()
        .map(|e| e.to_string());

    let situacao = aprovacoes.situacao(&pacote);
    let aprovacao_txt = match situacao {
        Situacao::Aprovado => "aprovado".to_string(),
        Situacao::NuncaAprovado { pede } => {
            format!("nunca aprovado: {}", pede.join(", "))
        }
        Situacao::PermissoesMudaram { novas } => {
            format!("permissões novas: {}", novas.join(", "))
        }
    };

    Relatorio {
        nome: Some(nome),
        versao: Some(versao),
        permissoes,
        pacote: None,
        assinatura: assinatura_err,
        codigo: codigo_err,
        aprovacao: aprovacao_txt,
    }
}

pub struct GerenteCompartilhado(pub Arc<Gerente>);

/// Os mods de uma execução, fixos desde o começo dela (ver [`Gerente::fixar`]).
pub struct GerenteFixo {
    gerente: Arc<Gerente>,
    mods: BTreeMap<String, Arc<Carregado>>,
}

impl GerenteFixo {
    /// Os ganchos dos mods fixados (os mesmos que [`ExecutorWasm::chamar`] vai rodar).
    pub fn ganchos(&self) -> Vec<Gancho> {
        ganchos_de(&self.mods)
    }

    /// Versão de cada mod fixado.
    pub fn versoes(&self) -> BTreeMap<String, u64> {
        self.mods
            .iter()
            .map(|(n, c)| (n.clone(), c.caixa.pacote().versao))
            .collect()
    }
}

#[async_trait]
impl ExecutorWasm for GerenteFixo {
    async fn chamar(&self, g: &Gancho, entrada: &Entrada) -> Result<String, String> {
        let nome = g
            .modulo
            .clone()
            .ok_or_else(|| "gancho sem módulo definido".to_string())?;
        let carregado =
            Arc::clone(self.mods.get(&nome).ok_or_else(|| {
                format!("o mod {nome} não estava carregado no começo da execução")
            })?);
        let json = serde_json::to_string(entrada).map_err(|e| e.to_string())?;
        let gerente = Arc::clone(&self.gerente);
        tokio::task::spawn_blocking(move || gerente.evento_em(&carregado, &nome, "gancho", &json))
            .await
            .map_err(|e| format!("falha no spawn_blocking: {}", e))?
    }
}

#[async_trait]
impl ExecutorWasm for GerenteCompartilhado {
    async fn chamar(&self, g: &Gancho, entrada: &Entrada) -> Result<String, String> {
        let nome = g
            .modulo
            .as_deref()
            .ok_or_else(|| "gancho sem módulo definido".to_string())?;
        let json = serde_json::to_string(entrada).map_err(|e| e.to_string())?;
        let gerente = Arc::clone(&self.0);
        let nome_owned = nome.to_string();

        tokio::task::spawn_blocking(move || gerente.evento(&nome_owned, "gancho", &json))
            .await
            .map_err(|e| format!("falha no spawn_blocking: {}", e))?
    }
}

fn ganchos_de(mods: &BTreeMap<String, Arc<Carregado>>) -> Vec<Gancho> {
    let mut resultado = Vec::new();
    for (nome, c) in mods.iter() {
        let pacote = c.caixa.pacote();
        for g in &pacote.gancho {
            let valor_evento = serde_json::Value::String(g.evento.clone());
            let evento: Evento = match serde_json::from_value(valor_evento) {
                Ok(e) => e,
                Err(_) => {
                    tracing::warn!(mod_nome = %nome, evento = %g.evento, "evento inválido no mod");
                    continue;
                }
            };
            resultado.push(Gancho {
                nome: format!("{}: {}", nome, g.nome),
                evento,
                ferramentas: g.ferramentas.clone(),
                tipo: Tipo::Wasm,
                comando: None,
                url: None,
                instrucao: None,
                bot: None,
                tempo_limite_s: Some(g.tempo_limite_s.unwrap_or(10)),
                se_falhar: None,
                modulo: Some(nome.clone()),
                pausa: false,
                fonte: format!("mod:{}", nome),
            });
        }
    }
    resultado
}

/// Estado guardado do mod. Ilegível começa vazio, mas avisa: senão o mod perde o que tinha
/// guardado sem ninguém saber.
fn ler_estado(caminho: &Path, nome: &str, avisos: &mut Vec<String>) -> EstadoMod {
    if !caminho.exists() {
        return EstadoMod::default();
    }
    match fs::read_to_string(caminho)
        .map_err(|e| e.to_string())
        .and_then(|s| serde_json::from_str(&s).map_err(|e| e.to_string()))
    {
        Ok(e) => e,
        Err(e) => {
            avisos.push(format!(
                "mod {nome}: estado em {} ilegível ({e}); começou vazio",
                caminho.display()
            ));
            EstadoMod::default()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn estado_ilegivel_avisa_e_comeca_vazio() {
        let d = tempfile::tempdir().unwrap();
        let mut avisos = Vec::new();
        let p = d.path().join("x.json");
        assert_eq!(ler_estado(&p, "x", &mut avisos), EstadoMod::default());
        assert!(avisos.is_empty(), "arquivo ausente não é problema");
        std::fs::write(&p, "{quebrado").unwrap();
        assert_eq!(ler_estado(&p, "x", &mut avisos), EstadoMod::default());
        assert_eq!(avisos.len(), 1);
        assert!(avisos[0].contains("ilegível"), "{}", avisos[0]);
    }
}
