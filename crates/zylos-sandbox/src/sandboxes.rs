//! Sandboxes de vida longa pela API (F25.1f), no estilo do `vercel/sandbox`: um contêiner
//! Docker por sandbox que fica de pé entre comandos, com arquivos, instantâneos, portas
//! publicadas para pré-visualizar apps, tempo de vida e cota por tenant.
//!
//! O gateway expõe isto em `/api/v1/sandboxes` (`apps/zylos-gateway/src/sandboxes_api.rs`).
//! Aqui fica só o motor, sem HTTP:
//!
//! - [`Gerente::criar`] sobe o contêiner (imagem permitida ou instantâneo do próprio tenant),
//!   com CPU, memória e processos limitados, `no-new-privileges` e as portas pedidas
//!   publicadas só em `127.0.0.1` numa porta livre do host.
//! - [`Gerente::executar`] roda um comando (`sh -lc`) e espera, com prazo; ou deixa rodando
//!   em segundo plano (um servidor de pré-visualização, por exemplo).
//! - [`Gerente::escrever`] e [`Gerente::ler`] mexem em arquivos pelo tar da API do Docker.
//! - [`Gerente::instantaneo`] faz `commit` do contêiner numa imagem `zylos-instantaneo/<tenant>`,
//!   que vira ponto de partida de sandboxes novos do mesmo tenant.
//! - [`Gerente::limpar_expirados`] apaga os que passaram do tempo de vida; na partida,
//!   [`Gerente::limpar_orfaos`] apaga os que sobraram de um gateway anterior (o rótulo
//!   `zylos.sandbox.api` marca os nossos).

use std::collections::{BTreeMap, HashMap};
use std::io::Read;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use bollard::container::{
    Config, CreateContainerOptions, DownloadFromContainerOptions, ListContainersOptions, LogOutput,
    RemoveContainerOptions, UploadToContainerOptions,
};
use bollard::exec::{CreateExecOptions, StartExecOptions, StartExecResults};
use bollard::image::{CommitContainerOptions, CreateImageOptions};
use bollard::models::{HostConfig, PortBinding};
use bollard::Docker;
use chrono::{DateTime, Utc};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};

use crate::saida::limitar;

/// Rótulo que marca os contêineres desta API.
pub const ROTULO: &str = "zylos.sandbox.api";
const ROTULO_TENANT: &str = "zylos.sandbox.tenant";
/// Bytes de stdout e de stderr na resposta de um comando, cada um.
const MAX_SAIDA: usize = 20_000;
/// Repositório das imagens de instantâneo.
pub const REPO_INSTANTANEO: &str = "zylos-instantaneo";

/// Maior arquivo aceito em [`Gerente::escrever`] e devolvido por [`Gerente::ler`].
pub const MAX_ARQUIVO: usize = 50 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum ErroSandbox {
    #[error("sandbox não encontrado")]
    NaoEncontrado,
    #[error("{0}")]
    Invalido(String),
    #[error("{0}")]
    Cota(String),
    #[error("Docker: {0}")]
    Docker(String),
}

fn docker(e: impl std::fmt::Display) -> ErroSandbox {
    ErroSandbox::Docker(e.to_string())
}

/// Limites da instalação. Padrões razoáveis para uma máquina pessoal.
#[derive(Debug, Clone)]
pub struct Limites {
    /// Imagens que qualquer tenant pode usar (os instantâneos do tenant valem também).
    pub imagens: Vec<String>,
    pub imagem_padrao: String,
    pub max_por_tenant: u32,
    pub ttl_padrao: Duration,
    pub ttl_max: Duration,
    pub cpus_max: f64,
    pub memoria_max_mb: u64,
    pub max_processos: i64,
    pub prazo_comando_max: Duration,
    /// Endereço que aparece nas URLs de pré-visualização (o host onde as portas são
    /// publicadas, sempre em `127.0.0.1`).
    pub host_publico: String,
}

impl Default for Limites {
    fn default() -> Self {
        Limites {
            imagens: vec![
                "python:3.12-slim".into(),
                "node:22-slim".into(),
                "alpine:3.19".into(),
            ],
            imagem_padrao: "python:3.12-slim".into(),
            max_por_tenant: 5,
            ttl_padrao: Duration::from_secs(15 * 60),
            ttl_max: Duration::from_secs(2 * 60 * 60),
            cpus_max: 2.0,
            memoria_max_mb: 2048,
            max_processos: 512,
            prazo_comando_max: Duration::from_secs(600),
            host_publico: "127.0.0.1".into(),
        }
    }
}

impl Limites {
    /// Lê `ZYLOS_SANDBOX_IMAGENS` (lista separada por vírgula; a primeira é a padrão),
    /// `ZYLOS_SANDBOX_MAX_POR_TENANT`, `ZYLOS_SANDBOX_TTL_MAX_S` e `ZYLOS_SANDBOX_HOST`.
    pub fn do_ambiente(amb: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut l = Limites::default();
        if let Some(v) = amb("ZYLOS_SANDBOX_IMAGENS") {
            let imgs: Vec<String> = v
                .split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect();
            if let Some(p) = imgs.first() {
                l.imagem_padrao = p.clone();
                l.imagens = imgs;
            }
        }
        if let Some(n) = amb("ZYLOS_SANDBOX_MAX_POR_TENANT").and_then(|v| v.parse().ok()) {
            l.max_por_tenant = n;
        }
        if let Some(n) = amb("ZYLOS_SANDBOX_TTL_MAX_S").and_then(|v| v.parse().ok()) {
            l.ttl_max = Duration::from_secs(n);
        }
        if let Some(h) = amb("ZYLOS_SANDBOX_HOST").filter(|h| !h.trim().is_empty()) {
            l.host_publico = h.trim().to_string();
        }
        l
    }
}

/// O que se pede ao criar.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoSandbox {
    /// Imagem permitida; sem ela, a padrão.
    #[serde(default)]
    pub imagem: Option<String>,
    /// Começar de um instantâneo do mesmo tenant (o `instantaneo` devolvido antes).
    #[serde(default)]
    pub instantaneo: Option<String>,
    /// Rede de saída (instalar pacotes). Padrão: ligada, como no vercel/sandbox.
    #[serde(default)]
    pub rede: Option<bool>,
    /// Portas do contêiner para publicar (pré-visualização). Exige rede.
    #[serde(default)]
    pub portas: Vec<u16>,
    #[serde(default)]
    pub cpus: Option<f64>,
    #[serde(default)]
    pub memoria_mb: Option<u64>,
    /// Tempo de vida em segundos.
    #[serde(default)]
    pub ttl_s: Option<u64>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct PortaPublicada {
    pub porta: u16,
    pub url: String,
}

/// Um sandbox vivo.
#[derive(Debug, Clone, Serialize)]
pub struct InfoSandbox {
    pub id: String,
    pub tenant: String,
    pub dono: String,
    pub imagem: String,
    pub rede: bool,
    pub portas: Vec<PortaPublicada>,
    pub cpus: f64,
    pub memoria_mb: u64,
    pub criado_em: DateTime<Utc>,
    pub expira_em: DateTime<Utc>,
    #[serde(skip)]
    conteiner: String,
}

/// Pedido de comando.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PedidoComando {
    /// Linha de comando, rodada com `sh -lc`.
    pub comando: String,
    /// Pasta; padrão `/work`.
    #[serde(default)]
    pub pasta: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Prazo em segundos (padrão 60).
    #[serde(default)]
    pub prazo_s: Option<u64>,
    /// Não espera: deixa rodando (servidor de pré-visualização).
    #[serde(default)]
    pub segundo_plano: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SaidaComando {
    /// `None` quando ficou em segundo plano ou passou do prazo.
    pub codigo: Option<i64>,
    pub stdout: String,
    pub stderr: String,
    pub ms: u64,
    pub tempo_esgotado: bool,
    pub segundo_plano: bool,
}

/// O gerente dos sandboxes desta instalação.
pub struct Gerente {
    docker: Docker,
    pub limites: Limites,
    ativos: Mutex<HashMap<String, InfoSandbox>>,
}

/// Nome seguro para tag de imagem a partir do tenant.
fn tenant_na_imagem(t: &str) -> String {
    let s: String = t
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    let s = s.trim_matches('-').to_string();
    if s.is_empty() {
        "t".into()
    } else {
        s.chars().take(60).collect()
    }
}

/// Caminho dentro do contêiner: relativo vira `/work/...`; `..` não passa.
pub fn caminho_no_sandbox(c: &str) -> Result<String, ErroSandbox> {
    let c = c.trim();
    if c.is_empty() || c.contains('\0') {
        return Err(ErroSandbox::Invalido("caminho vazio".into()));
    }
    if c.split('/').any(|p| p == "..") {
        return Err(ErroSandbox::Invalido("caminho com `..`".into()));
    }
    let abs = if c.starts_with('/') {
        c.to_string()
    } else {
        format!("/work/{c}")
    };
    if abs.ends_with('/') {
        return Err(ErroSandbox::Invalido(
            "o caminho é de arquivo, não de pasta".into(),
        ));
    }
    Ok(abs)
}

impl Gerente {
    pub fn novo(limites: Limites) -> Result<Self, ErroSandbox> {
        Ok(Gerente {
            docker: Docker::connect_with_local_defaults().map_err(docker)?,
            limites,
            ativos: Mutex::new(HashMap::new()),
        })
    }

    /// O Docker responde?
    pub async fn disponivel(&self) -> bool {
        matches!(
            tokio::time::timeout(Duration::from_secs(3), self.docker.ping()).await,
            Ok(Ok(_))
        )
    }

    fn ativos(&self) -> std::sync::MutexGuard<'_, HashMap<String, InfoSandbox>> {
        self.ativos.lock().unwrap_or_else(|p| p.into_inner())
    }

    /// Os sandboxes do tenant.
    pub fn listar(&self, tenant: &str) -> Vec<InfoSandbox> {
        let mut v: Vec<InfoSandbox> = self
            .ativos()
            .values()
            .filter(|i| i.tenant == tenant)
            .cloned()
            .collect();
        v.sort_by_key(|a| a.criado_em);
        v
    }

    /// Um sandbox do tenant (de outro tenant é "não encontrado").
    pub fn info(&self, tenant: &str, id: &str) -> Result<InfoSandbox, ErroSandbox> {
        self.ativos()
            .get(id)
            .filter(|i| i.tenant == tenant)
            .cloned()
            .ok_or(ErroSandbox::NaoEncontrado)
    }

    fn imagem_permitida(&self, tenant: &str, p: &PedidoSandbox) -> Result<String, ErroSandbox> {
        if let Some(inst) = &p.instantaneo {
            let prefixo = format!("{REPO_INSTANTANEO}/{}:", tenant_na_imagem(tenant));
            if !inst.starts_with(&prefixo) {
                return Err(ErroSandbox::Invalido(
                    "instantâneo desconhecido para este tenant".into(),
                ));
            }
            return Ok(inst.clone());
        }
        let img = p
            .imagem
            .clone()
            .unwrap_or_else(|| self.limites.imagem_padrao.clone());
        if !self.limites.imagens.contains(&img) {
            return Err(ErroSandbox::Invalido(format!(
                "imagem não permitida: {img}. Permitidas: {}",
                self.limites.imagens.join(", ")
            )));
        }
        Ok(img)
    }

    async fn garantir_imagem(&self, img: &str) -> Result<(), ErroSandbox> {
        if self.docker.inspect_image(img).await.is_ok() {
            return Ok(());
        }
        if img.starts_with(REPO_INSTANTANEO) {
            return Err(ErroSandbox::Invalido(
                "o instantâneo não existe mais".into(),
            ));
        }
        let mut s = self.docker.create_image(
            Some(CreateImageOptions {
                from_image: img,
                ..Default::default()
            }),
            None,
            None,
        );
        while let Some(r) = s.next().await {
            r.map_err(docker)?;
        }
        Ok(())
    }

    /// Cria e liga um sandbox.
    pub async fn criar(
        &self,
        tenant: &str,
        dono: &str,
        p: PedidoSandbox,
        max_do_tenant: Option<u32>,
    ) -> Result<InfoSandbox, ErroSandbox> {
        let max = max_do_tenant.unwrap_or(self.limites.max_por_tenant);
        if self.listar(tenant).len() as u32 >= max {
            return Err(ErroSandbox::Cota(format!(
                "o tenant já tem {max} sandboxes; apague um antes"
            )));
        }
        let imagem = self.imagem_permitida(tenant, &p)?;
        let rede = p.rede.unwrap_or(true);
        if !rede && !p.portas.is_empty() {
            return Err(ErroSandbox::Invalido(
                "portas publicadas precisam de rede (`rede: true`)".into(),
            ));
        }
        if p.portas.len() > 8 || p.portas.contains(&0) {
            return Err(ErroSandbox::Invalido("até 8 portas, de 1 a 65535".into()));
        }
        let cpus = p.cpus.unwrap_or(1.0).clamp(0.1, self.limites.cpus_max);
        let memoria_mb = p
            .memoria_mb
            .unwrap_or(512)
            .clamp(64, self.limites.memoria_max_mb);
        let ttl = p
            .ttl_s
            .map(Duration::from_secs)
            .unwrap_or(self.limites.ttl_padrao)
            .min(self.limites.ttl_max)
            .max(Duration::from_secs(10));
        for k in p.env.keys() {
            if k.is_empty() || !k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return Err(ErroSandbox::Invalido(format!("variável inválida: {k}")));
            }
        }
        self.garantir_imagem(&imagem).await?;

        let id = format!("sbx_{}", uuid::Uuid::new_v4().simple());
        let mut portas_bind: HashMap<String, Option<Vec<PortBinding>>> = HashMap::new();
        let mut expostas: HashMap<String, HashMap<(), ()>> = HashMap::new();
        for porta in &p.portas {
            let k = format!("{porta}/tcp");
            portas_bind.insert(
                k.clone(),
                Some(vec![PortBinding {
                    host_ip: Some("127.0.0.1".into()),
                    host_port: Some(String::new()),
                }]),
            );
            expostas.insert(k, HashMap::new());
        }
        let mem = (memoria_mb * 1024 * 1024) as i64;
        let host = HostConfig {
            nano_cpus: Some((cpus * 1e9) as i64),
            memory: Some(mem),
            memory_swap: Some(mem),
            pids_limit: Some(self.limites.max_processos),
            network_mode: Some(if rede { "bridge" } else { "none" }.into()),
            port_bindings: (!portas_bind.is_empty()).then_some(portas_bind),
            security_opt: Some(vec!["no-new-privileges".into()]),
            cap_drop: Some(vec!["NET_RAW".into(), "MKNOD".into(), "AUDIT_WRITE".into()]),
            ..Default::default()
        };
        let mut rotulos = HashMap::new();
        rotulos.insert(ROTULO.to_string(), id.clone());
        rotulos.insert(ROTULO_TENANT.to_string(), tenant.to_string());
        let env: Vec<String> = p.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let cfg = Config {
            image: Some(imagem.clone()),
            // Fica de pé até ser apagado; `sh` existe em todas as imagens permitidas.
            cmd: Some(vec![
                "sh".to_string(),
                "-c".to_string(),
                "trap 'exit 0' TERM; while :; do sleep 3600 & wait $!; done".to_string(),
            ]),
            // O Docker cria a pasta antes de ligar o contêiner; feita pelo `sh`, um comando
            // que chegasse logo depois da criação não a encontrava.
            working_dir: Some("/work".to_string()),
            env: (!env.is_empty()).then_some(env),
            labels: Some(rotulos),
            exposed_ports: (!expostas.is_empty()).then_some(expostas),
            host_config: Some(host),
            ..Default::default()
        };
        let criado = self
            .docker
            .create_container(
                Some(CreateContainerOptions {
                    name: format!("zylos-{id}"),
                    platform: None,
                }),
                cfg,
            )
            .await
            .map_err(docker)?;
        let conteiner = criado.id;
        if let Err(e) = self
            .docker
            .start_container::<String>(&conteiner, None)
            .await
        {
            let _ = self.remover(&conteiner).await;
            return Err(docker(e));
        }
        let mut portas = Vec::new();
        if !p.portas.is_empty() {
            let insp = self
                .docker
                .inspect_container(&conteiner, None)
                .await
                .map_err(docker)?;
            let mapa = insp
                .network_settings
                .and_then(|n| n.ports)
                .unwrap_or_default();
            for porta in &p.portas {
                let hp = mapa
                    .get(&format!("{porta}/tcp"))
                    .and_then(|b| b.as_ref())
                    .and_then(|b| b.iter().find_map(|x| x.host_port.clone()));
                if let Some(hp) = hp {
                    portas.push(PortaPublicada {
                        porta: *porta,
                        url: format!("http://{}:{hp}", self.limites.host_publico),
                    });
                }
            }
        }
        let agora = Utc::now();
        let info = InfoSandbox {
            id: id.clone(),
            tenant: tenant.into(),
            dono: dono.into(),
            imagem,
            rede,
            portas,
            cpus,
            memoria_mb,
            criado_em: agora,
            expira_em: agora + chrono::Duration::from_std(ttl).unwrap_or_default(),
            conteiner,
        };
        self.ativos().insert(id, info.clone());
        Ok(info)
    }

    /// Estende o tempo de vida (até o máximo, contado de agora).
    pub fn renovar(&self, tenant: &str, id: &str, ttl_s: u64) -> Result<InfoSandbox, ErroSandbox> {
        let mut a = self.ativos();
        let i = a
            .get_mut(id)
            .filter(|i| i.tenant == tenant)
            .ok_or(ErroSandbox::NaoEncontrado)?;
        let ttl = Duration::from_secs(ttl_s).min(self.limites.ttl_max);
        i.expira_em = Utc::now() + chrono::Duration::from_std(ttl).unwrap_or_default();
        Ok(i.clone())
    }

    /// Roda um comando no sandbox.
    pub async fn executar(
        &self,
        tenant: &str,
        id: &str,
        c: PedidoComando,
    ) -> Result<SaidaComando, ErroSandbox> {
        let info = self.info(tenant, id)?;
        if c.comando.trim().is_empty() {
            return Err(ErroSandbox::Invalido("comando vazio".into()));
        }
        let pasta = c.pasta.clone().unwrap_or_else(|| "/work".into());
        let env: Vec<String> = c.env.iter().map(|(k, v)| format!("{k}={v}")).collect();
        let ini = Instant::now();
        let exec = self
            .docker
            .create_exec(
                &info.conteiner,
                CreateExecOptions {
                    cmd: Some(vec!["sh".to_string(), "-lc".to_string(), c.comando.clone()]),
                    attach_stdout: Some(!c.segundo_plano),
                    attach_stderr: Some(!c.segundo_plano),
                    working_dir: Some(pasta),
                    env: (!env.is_empty()).then_some(env),
                    ..Default::default()
                },
            )
            .await
            .map_err(docker)?;
        if c.segundo_plano {
            self.docker
                .start_exec(
                    &exec.id,
                    Some(StartExecOptions {
                        detach: true,
                        ..Default::default()
                    }),
                )
                .await
                .map_err(docker)?;
            return Ok(SaidaComando {
                codigo: None,
                stdout: String::new(),
                stderr: String::new(),
                ms: ini.elapsed().as_millis() as u64,
                tempo_esgotado: false,
                segundo_plano: true,
            });
        }
        let prazo =
            Duration::from_secs(c.prazo_s.unwrap_or(60).max(1)).min(self.limites.prazo_comando_max);
        let (mut out, mut err) = (String::new(), String::new());
        let mut esgotou = false;
        if let StartExecResults::Attached { mut output, .. } = self
            .docker
            .start_exec(&exec.id, None)
            .await
            .map_err(docker)?
        {
            let ler = async {
                while let Some(parte) = output.next().await {
                    match parte {
                        Ok(LogOutput::StdOut { message }) => {
                            out.push_str(&String::from_utf8_lossy(&message))
                        }
                        Ok(LogOutput::StdErr { message }) => {
                            err.push_str(&String::from_utf8_lossy(&message))
                        }
                        Ok(_) => {}
                        Err(_) => break,
                    }
                }
            };
            esgotou = tokio::time::timeout(prazo, ler).await.is_err();
        }
        let codigo = if esgotou {
            None
        } else {
            self.docker
                .inspect_exec(&exec.id)
                .await
                .ok()
                .and_then(|i| i.exit_code)
        };
        Ok(SaidaComando {
            codigo,
            stdout: limitar(out.as_bytes(), MAX_SAIDA),
            stderr: limitar(err.as_bytes(), MAX_SAIDA),
            ms: ini.elapsed().as_millis() as u64,
            tempo_esgotado: esgotou,
            segundo_plano: false,
        })
    }

    /// Escreve um arquivo (cria as pastas que faltarem).
    pub async fn escrever(
        &self,
        tenant: &str,
        id: &str,
        caminho: &str,
        conteudo: &[u8],
    ) -> Result<String, ErroSandbox> {
        let info = self.info(tenant, id)?;
        if conteudo.len() > MAX_ARQUIVO {
            return Err(ErroSandbox::Invalido("arquivo maior que 50 MB".into()));
        }
        let abs = caminho_no_sandbox(caminho)?;
        let mut tar = tar::Builder::new(Vec::new());
        let mut cab = tar::Header::new_gnu();
        cab.set_size(conteudo.len() as u64);
        cab.set_mode(0o644);
        cab.set_mtime(Utc::now().timestamp().max(0) as u64);
        cab.set_cksum();
        tar.append_data(&mut cab, abs.trim_start_matches('/'), conteudo)
            .map_err(|e| ErroSandbox::Invalido(e.to_string()))?;
        let bytes = tar
            .into_inner()
            .map_err(|e| ErroSandbox::Invalido(e.to_string()))?;
        self.docker
            .upload_to_container(
                &info.conteiner,
                Some(UploadToContainerOptions {
                    path: "/".to_string(),
                    ..Default::default()
                }),
                bytes.into(),
            )
            .await
            .map_err(docker)?;
        Ok(abs)
    }

    /// Lê um arquivo.
    pub async fn ler(&self, tenant: &str, id: &str, caminho: &str) -> Result<Vec<u8>, ErroSandbox> {
        let info = self.info(tenant, id)?;
        let abs = caminho_no_sandbox(caminho)?;
        let mut s = self.docker.download_from_container(
            &info.conteiner,
            Some(DownloadFromContainerOptions { path: abs.clone() }),
        );
        let mut tar_bytes = Vec::new();
        while let Some(p) = s.next().await {
            match p {
                Ok(b) => {
                    tar_bytes.extend_from_slice(&b);
                    if tar_bytes.len() > MAX_ARQUIVO + 1024 * 1024 {
                        return Err(ErroSandbox::Invalido("arquivo maior que 50 MB".into()));
                    }
                }
                Err(bollard::errors::Error::DockerResponseServerError {
                    status_code: 404, ..
                }) => return Err(ErroSandbox::Invalido(format!("{abs} não existe"))),
                Err(e) => return Err(docker(e)),
            }
        }
        let mut a = tar::Archive::new(&tar_bytes[..]);
        for ent in a
            .entries()
            .map_err(|e| ErroSandbox::Invalido(e.to_string()))?
        {
            let mut ent = ent.map_err(|e| ErroSandbox::Invalido(e.to_string()))?;
            if ent.header().entry_type().is_file() {
                let mut v = Vec::new();
                ent.read_to_end(&mut v)
                    .map_err(|e| ErroSandbox::Invalido(e.to_string()))?;
                return Ok(v);
            }
        }
        Err(ErroSandbox::Invalido(format!("{abs} não é um arquivo")))
    }

    /// Guarda o estado do sandbox numa imagem; devolve o nome para `instantaneo`.
    pub async fn instantaneo(&self, tenant: &str, id: &str) -> Result<String, ErroSandbox> {
        let info = self.info(tenant, id)?;
        let repo = format!("{REPO_INSTANTANEO}/{}", tenant_na_imagem(tenant));
        let tag = format!(
            "{}-{}",
            id.trim_start_matches("sbx_"),
            Utc::now().timestamp()
        );
        self.docker
            .commit_container(
                CommitContainerOptions {
                    container: info.conteiner.clone(),
                    repo: repo.clone(),
                    tag: tag.clone(),
                    comment: format!("instantâneo do sandbox {id}"),
                    author: "zylos".to_string(),
                    pause: true,
                    changes: None,
                },
                Config::<String>::default(),
            )
            .await
            .map_err(docker)?;
        Ok(format!("{repo}:{tag}"))
    }

    async fn remover(&self, conteiner: &str) -> Result<(), ErroSandbox> {
        self.docker
            .remove_container(
                conteiner,
                Some(RemoveContainerOptions {
                    force: true,
                    v: true,
                    ..Default::default()
                }),
            )
            .await
            .map_err(docker)
    }

    /// Apaga um sandbox.
    pub async fn apagar(&self, tenant: &str, id: &str) -> Result<(), ErroSandbox> {
        let info = self.info(tenant, id)?;
        self.ativos().remove(id);
        self.remover(&info.conteiner).await
    }

    /// Apaga os que passaram do tempo de vida; devolve quantos.
    pub async fn limpar_expirados(&self) -> usize {
        let agora = Utc::now();
        let vencidos: Vec<InfoSandbox> = {
            let mut a = self.ativos();
            let ids: Vec<String> = a
                .values()
                .filter(|i| i.expira_em <= agora)
                .map(|i| i.id.clone())
                .collect();
            ids.iter().filter_map(|id| a.remove(id)).collect()
        };
        for i in &vencidos {
            let _ = self.remover(&i.conteiner).await;
        }
        vencidos.len()
    }

    /// Apaga contêineres desta API que este processo não conhece e que passaram do tempo de
    /// vida máximo (sobras de um gateway que caiu; os de outro gateway vivo nesta máquina
    /// ainda estão dentro do prazo e ficam).
    pub async fn limpar_orfaos(&self) -> usize {
        let mut filtros = HashMap::new();
        filtros.insert("label".to_string(), vec![ROTULO.to_string()]);
        let Ok(lista) = self
            .docker
            .list_containers(Some(ListContainersOptions {
                all: true,
                filters: filtros,
                ..Default::default()
            }))
            .await
        else {
            return 0;
        };
        let conhecidos: Vec<String> = self
            .ativos()
            .values()
            .map(|i| i.conteiner.clone())
            .collect();
        let limite_criacao = Utc::now().timestamp() - self.limites.ttl_max.as_secs() as i64 - 60;
        let mut n = 0;
        for c in lista {
            let velho = c.created.is_some_and(|t| t < limite_criacao);
            if let (Some(id), true) = (c.id, velho) {
                if !conhecidos.contains(&id) && self.remover(&id).await.is_ok() {
                    n += 1;
                }
            }
        }
        n
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn caminhos() {
        assert_eq!(caminho_no_sandbox("app.py").unwrap(), "/work/app.py");
        assert_eq!(caminho_no_sandbox("/etc/x").unwrap(), "/etc/x");
        assert!(caminho_no_sandbox("../x").is_err());
        assert!(caminho_no_sandbox("a/../../x").is_err());
        assert!(caminho_no_sandbox("pasta/").is_err());
        assert!(caminho_no_sandbox("").is_err());
    }

    #[test]
    fn tenant_vira_nome_de_imagem() {
        assert_eq!(tenant_na_imagem("Acme Ltda"), "acme-ltda");
        assert_eq!(tenant_na_imagem("..."), "t");
    }

    #[test]
    fn limites_do_ambiente() {
        let l = Limites::do_ambiente(&|k| match k {
            "ZYLOS_SANDBOX_IMAGENS" => Some("alpine:3.19, python:3.12-slim".into()),
            "ZYLOS_SANDBOX_MAX_POR_TENANT" => Some("2".into()),
            _ => None,
        });
        assert_eq!(l.imagem_padrao, "alpine:3.19");
        assert_eq!(l.imagens.len(), 2);
        assert_eq!(l.max_por_tenant, 2);
    }
}
