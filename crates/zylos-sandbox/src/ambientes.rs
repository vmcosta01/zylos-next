//! Ambiente do código por conversa (34.23): a pasta pessoal (`/casa`) fica de uma resposta para
//! outra, e o contêiner fica de pé entre as chamadas, descendo de nível conforme o tempo
//! ocioso ([`crate::niveis`]): quente, congelado, parado. O que persiste é a pasta; o
//! contêiner pode sumir a qualquer hora, que a próxima chamada cria outro.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use bollard::container::{ListContainersOptions, RemoveContainerOptions};
use bollard::Docker;
use sha2::{Digest, Sha256};
use tokio::sync::{Mutex as Trava, OwnedMutexGuard};

use crate::docker_sandbox::{
    ContainerStatus, DockerConfig, DockerError, DockerSandbox, ExecResult,
};
use crate::niveis::{Hibernador, Nivel, Politica};
use crate::niveis_docker::MotorDocker;

/// Rótulo dos contêineres de ambiente; o valor identifica a pasta base desta instalação.
pub const ROTULO: &str = "zylos.ambiente";

/// Processo 1 do contêiner: recolhe os processos mortos e obedece ao pedido de parar (o
/// `sleep` sozinho não faz nenhum dos dois).
const COMANDO: [&str; 3] = [
    "sh",
    "-c",
    "trap 'exit 0' TERM; while :; do sleep 3600 & wait; done",
];

#[derive(Debug, Clone)]
pub struct Opcoes {
    /// Onde ficam as pastas pessoais, uma por conversa.
    pub base: PathBuf,
    pub politica: Politica,
    /// Sem uso por este tempo, a pasta da conversa é apagada.
    pub validade: Duration,
}

impl Opcoes {
    /// Lê `ZYLOS_AMBIENTES` (`0` desliga e devolve `None`), `ZYLOS_AMBIENTE_CONGELAR_S`,
    /// `ZYLOS_AMBIENTE_PARAR_S`, `ZYLOS_AMBIENTE_QUENTES` e `ZYLOS_AMBIENTE_DIAS`.
    pub fn do_ambiente(base: PathBuf, amb: &dyn Fn(&str) -> Option<String>) -> Option<Self> {
        let desligado = matches!(
            amb("ZYLOS_AMBIENTES").as_deref().map(str::trim),
            Some("0" | "false" | "nao" | "não" | "off")
        );
        if desligado {
            return None;
        }
        let numero = |nome: &str| amb(nome).and_then(|v| v.trim().parse::<u64>().ok());
        let padrao = Politica::default();
        let congelar_apos_s = numero("ZYLOS_AMBIENTE_CONGELAR_S").unwrap_or(padrao.congelar_apos_s);
        let dias = numero("ZYLOS_AMBIENTE_DIAS").unwrap_or(7).clamp(1, 3650);
        Some(Opcoes {
            base,
            politica: Politica {
                congelar_apos_s,
                instantaneo_apos_s: numero("ZYLOS_AMBIENTE_PARAR_S")
                    .unwrap_or(padrao.instantaneo_apos_s)
                    .max(congelar_apos_s),
                max_quentes: numero("ZYLOS_AMBIENTE_QUENTES")
                    .map_or(padrao.max_quentes, |n| n as usize),
            },
            validade: Duration::from_secs(dias * 24 * 60 * 60),
        })
    }
}

/// O contêiner de pé de uma conversa.
struct Vivo {
    sandbox: DockerSandbox,
    conteiner: String,
    /// A configuração pedida: outra pasta de trabalho, imagem ou limite pede outro contêiner.
    pedida: DockerConfig,
}

/// Contêiner de uma conversa; a trava é de quem está rodando código nele.
type Vaga = Arc<Trava<Option<Vivo>>>;

pub struct Ambientes {
    base: PathBuf,
    validade: Duration,
    hibernador: Hibernador<MotorDocker>,
    /// Por nome de pasta ([`nome_da`]).
    vagas: Mutex<HashMap<String, Vaga>>,
    ligado_em: i64,
}

impl std::fmt::Debug for Ambientes {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ambientes")
            .field("base", &self.base)
            .field("validade", &self.validade)
            .finish_non_exhaustive()
    }
}

static LIGADOS: OnceLock<Arc<Ambientes>> = OnceLock::new();

fn agora() -> i64 {
    chrono::Utc::now().timestamp()
}

/// Nome de pasta que não revela a chave: começo do SHA-256 dela.
fn nome_da(chave: &str) -> String {
    let mut nome = hex::encode(Sha256::digest(chave.as_bytes()));
    nome.truncate(32);
    nome
}

/// Passou de `validade` desde o último uso? Pasta sem `uso` vale pela data dela mesma.
fn venceu(pasta: &Path, validade: Duration) -> bool {
    std::fs::metadata(pasta.join("uso"))
        .or_else(|_| std::fs::metadata(pasta))
        .and_then(|m| m.modified())
        .is_ok_and(|t| t.elapsed().is_ok_and(|d| d > validade))
}

impl Ambientes {
    pub fn novo(o: Opcoes) -> Result<Arc<Self>, String> {
        Ok(Arc::new(Ambientes {
            base: o.base,
            validade: o.validade,
            hibernador: Hibernador::novo(MotorDocker::conectar()?, o.politica),
            vagas: Mutex::new(HashMap::new()),
            ligado_em: agora(),
        }))
    }

    /// Liga os ambientes neste processo. Só o gateway chama: ele vive o bastante para
    /// hibernar e limpar; os outros programas seguem com contêiner descartável.
    pub fn ligar(o: Opcoes) -> Result<Arc<Self>, String> {
        if let Some(a) = Self::ligados() {
            return Ok(a);
        }
        let novo = Self::novo(o)?;
        Ok(LIGADOS.get_or_init(|| novo).clone())
    }

    pub fn ligados() -> Option<Arc<Self>> {
        LIGADOS.get().cloned()
    }

    /// A pasta pessoal da conversa, criada se faltar, com o uso marcado agora.
    pub fn casa(&self, chave: &str) -> std::io::Result<PathBuf> {
        let pasta = self.base.join(nome_da(chave));
        let casa = pasta.join("casa");
        std::fs::create_dir_all(&casa)?;
        std::fs::write(pasta.join("uso"), b"")?;
        Ok(casa)
    }

    fn vagas(&self) -> std::sync::MutexGuard<'_, HashMap<String, Vaga>> {
        self.vagas.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// O contêiner da conversa, pronto para rodar `cfg`; `None` se outra chamada da mesma
    /// conversa está rodando nele. Quem aluga tem de [`Alugado::devolver`].
    pub async fn alugar(
        self: &Arc<Self>,
        chave: &str,
        cfg: DockerConfig,
    ) -> Result<Option<Alugado>, DockerError> {
        let vaga = self.vagas().entry(nome_da(chave)).or_default().clone();
        let Ok(mut vivo) = vaga.try_lock_owned() else {
            return Ok(None);
        };
        if !self.serve(vivo.as_ref(), &cfg).await {
            self.descartar(&mut vivo).await;
            *vivo = Some(self.criar(cfg).await?);
        }
        Ok(Some(Alugado {
            ambientes: self.clone(),
            chave: chave.to_string(),
            vivo,
        }))
    }

    /// Acorda o contêiner e diz se ele serve para `cfg` (o Docker pode ter reiniciado).
    async fn serve(&self, vivo: Option<&Vivo>, cfg: &DockerConfig) -> bool {
        let Some(v) = vivo.filter(|v| v.pedida == *cfg) else {
            return false;
        };
        self.hibernador.acordar(&v.conteiner).await.is_ok()
            && matches!(v.sandbox.status().await, Ok(ContainerStatus::Running))
    }

    async fn criar(&self, pedida: DockerConfig) -> Result<Vivo, DockerError> {
        let mut cfg = pedida.clone();
        cfg.command = Some(COMANDO.map(String::from).to_vec());
        cfg.labels.insert(ROTULO.into(), self.rotulo());
        let sandbox = DockerSandbox::new(cfg)?;
        let conteiner = sandbox.start().await?;
        self.hibernador.registrar(&conteiner, agora()).await;
        let acordou = self.hibernador.acordar(&conteiner).await;
        let vivo = Vivo {
            sandbox,
            conteiner,
            pedida,
        };
        if let Err(e) = acordou {
            self.descartar(&mut Some(vivo)).await;
            return Err(DockerError::ExecutionFailed(e.to_string()));
        }
        Ok(vivo)
    }

    async fn descartar(&self, vivo: &mut Option<Vivo>) {
        let Some(v) = vivo.take() else { return };
        self.hibernador.esquecer(&v.conteiner).await;
        if let Err(e) = v.sandbox.destroy().await {
            tracing::warn!("contêiner de ambiente não foi apagado: {e}");
        }
    }

    fn rotulo(&self) -> String {
        nome_da(&self.base.to_string_lossy())
    }

    /// Nível de cada contêiner de pé.
    pub async fn niveis(&self) -> Vec<Nivel> {
        let estados = self.hibernador.estados().await;
        estados.into_iter().map(|e| e.nivel).collect()
    }

    /// Desce de nível os contêineres ociosos e apaga os ambientes vencidos.
    pub async fn varrer(&self) {
        for m in self.hibernador.varrer(agora()).await {
            tracing::debug!("ambiente {}: {:?} -> {:?}", m.id, m.de, m.para);
        }
        let Ok(pastas) = std::fs::read_dir(&self.base) else {
            return;
        };
        for pasta in pastas.flatten() {
            if venceu(&pasta.path(), self.validade) {
                self.apagar(&pasta.file_name().to_string_lossy()).await;
            }
        }
    }

    /// Apaga o contêiner e a pasta de uma conversa que não está rodando agora.
    async fn apagar(&self, nome: &str) {
        let vaga = self.vagas().entry(nome.to_string()).or_default().clone();
        let Ok(mut vivo) = vaga.try_lock_owned() else {
            return;
        };
        // Pode ter sido usado entre a leitura da pasta e a reserva.
        if !venceu(&self.base.join(nome), self.validade) {
            return;
        }
        self.descartar(&mut vivo).await;
        if let Err(e) = tokio::fs::remove_dir_all(self.base.join(nome)).await {
            tracing::warn!("ambiente vencido {nome} não foi apagado: {e}");
        }
        self.vagas().remove(nome);
    }

    /// Apaga os contêineres que um gateway anterior, com a mesma pasta base, deixou para
    /// trás. As pastas ficam: a conversa continua de onde estava.
    pub async fn limpar_sobras(&self) -> usize {
        let Ok(docker) = Docker::connect_with_local_defaults() else {
            return 0;
        };
        let filtro = format!("{ROTULO}={}", self.rotulo());
        let Ok(lista) = docker
            .list_containers(Some(ListContainersOptions {
                all: true,
                filters: HashMap::from([("label".to_string(), vec![filtro])]),
                ..Default::default()
            }))
            .await
        else {
            return 0;
        };
        let mut apagados = 0;
        for c in lista {
            let anterior = c.created.is_some_and(|t| t < self.ligado_em);
            let (Some(id), true) = (c.id, anterior) else {
                continue;
            };
            let forcar = RemoveContainerOptions {
                force: true,
                ..Default::default()
            };
            if docker.remove_container(&id, Some(forcar)).await.is_ok() {
                apagados += 1;
            }
        }
        apagados
    }

    /// Apaga os contêineres que não estão rodando código agora. As pastas ficam.
    pub async fn encerrar(&self) {
        let vagas: Vec<Vaga> = self.vagas().values().cloned().collect();
        for vaga in vagas {
            if let Ok(mut vivo) = vaga.try_lock_owned() {
                self.descartar(&mut vivo).await;
            }
        }
    }
}

/// O contêiner de uma conversa, reservado para uma chamada.
pub struct Alugado {
    ambientes: Arc<Ambientes>,
    chave: String,
    vivo: OwnedMutexGuard<Option<Vivo>>,
}

impl Alugado {
    pub async fn exec(&self, cmd: &[&str]) -> Result<ExecResult, DockerError> {
        match self.vivo.as_ref() {
            Some(v) => v.sandbox.exec(cmd).await,
            None => Err(DockerError::ExecutionFailed(
                "ambiente sem contêiner".into(),
            )),
        }
    }

    /// Mata o que o código deixou em segundo plano (tudo menos o processo 1) e libera o
    /// contêiner para a próxima chamada.
    pub async fn devolver(mut self) {
        let limpou = self.exec(&["sh", "-c", "kill -KILL -1"]).await;
        match (limpou, self.vivo.as_ref()) {
            (Ok(_), Some(v)) => {
                // Só falha para contêiner desconhecido, e este foi registrado ao nascer.
                let _ = self
                    .ambientes
                    .hibernador
                    .soltar(&v.conteiner, agora())
                    .await;
            }
            _ => self.ambientes.descartar(&mut self.vivo).await,
        }
        if let Err(e) = self.ambientes.casa(&self.chave) {
            tracing::warn!("uso do ambiente não foi marcado: {e}");
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn amb<'a>(valores: &'a [(&'a str, &'a str)]) -> impl Fn(&str) -> Option<String> + 'a {
        let mapa: HashMap<&str, &str> = valores.iter().copied().collect();
        move |nome| mapa.get(nome).map(|v| (*v).to_string())
    }

    #[test]
    fn do_ambiente_desligado() {
        for valor in ["0", "false", "nao", "não", "off"] {
            let o = Opcoes::do_ambiente(PathBuf::from("/tmp"), &amb(&[("ZYLOS_AMBIENTES", valor)]));
            assert!(o.is_none(), "valor {valor}");
        }
    }

    #[test]
    fn do_ambiente_valores() {
        let o = Opcoes::do_ambiente(
            PathBuf::from("/tmp"),
            &amb(&[
                ("ZYLOS_AMBIENTE_CONGELAR_S", "10"),
                ("ZYLOS_AMBIENTE_PARAR_S", "5"),
                ("ZYLOS_AMBIENTE_QUENTES", "2"),
                ("ZYLOS_AMBIENTE_DIAS", "0"),
            ]),
        )
        .unwrap();
        assert_eq!(o.politica.congelar_apos_s, 10);
        assert_eq!(o.politica.instantaneo_apos_s, 10);
        assert_eq!(o.politica.max_quentes, 2);
        assert_eq!(o.validade, Duration::from_secs(24 * 60 * 60));
    }

    #[test]
    fn do_ambiente_nao_numero_usa_padrao() {
        let o = Opcoes::do_ambiente(
            PathBuf::from("/tmp"),
            &amb(&[("ZYLOS_AMBIENTE_CONGELAR_S", "abc")]),
        )
        .unwrap();
        assert_eq!(o.politica.congelar_apos_s, 120);
    }

    #[test]
    fn casa_cria_pasta_e_nome_nao_traz_chave() {
        let base = tempfile::tempdir().unwrap();
        let a = match Ambientes::novo(Opcoes {
            base: base.path().to_path_buf(),
            politica: Politica::default(),
            validade: Duration::from_secs(60),
        }) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("sem cliente Docker, pulado: {e}");
                return;
            }
        };
        let c1 = a.casa("conversa-secreta").unwrap();
        let c2 = a.casa("outra-conversa").unwrap();
        assert_ne!(c1, c2);
        assert!(c1.is_dir());
        assert!(!c1.to_string_lossy().contains("conversa-secreta"));
        assert!(c1.with_file_name("uso").exists());
    }
}
