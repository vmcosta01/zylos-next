//! `codigo.executar`: roda Python, Node ou Bash num contêiner Docker descartável.
//!
//! - Rede desligada, CPU, memória e número de processos limitados, tempo-limite com `KILL`.
//! - O espaço de trabalho da execução é montado em `/work`; o que o código criar lá aparece
//!   como artefato e fica disponível para `arquivos.*`.
//! - No Linux e no macOS o contêiner roda com o mesmo usuário dono do espaço (os arquivos
//!   criados não ficam com dono root).
//! - O contêiner é destruído mesmo se a execução for cancelada no meio.

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use async_trait::async_trait;
use serde_json::{json, Value};
use tokio::sync::Semaphore;
use zylos_sandbox::docker_sandbox::{DockerConfig, DockerSandbox, NetworkMode, VolumeMount};

use crate::{arquivos, Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

const MAX_SAIDA: usize = 20_000;

#[derive(Debug, Clone)]
pub struct OpcoesCodigo {
    pub imagem_python: String,
    pub imagem_node: String,
    pub imagem_bash: String,
    pub memoria_bytes: u64,
    pub cpus: f64,
    pub max_processos: i64,
    pub max_simultaneos: usize,
    pub tempo_padrao_s: u64,
    pub tempo_maximo_s: u64,
}

impl Default for OpcoesCodigo {
    fn default() -> Self {
        OpcoesCodigo {
            imagem_python: "python:3.12-slim".into(),
            imagem_node: "node:22-slim".into(),
            imagem_bash: "python:3.12-slim".into(),
            memoria_bytes: 512 * 1024 * 1024,
            cpus: 1.0,
            max_processos: 256,
            max_simultaneos: 2,
            tempo_padrao_s: 60,
            tempo_maximo_s: 300,
        }
    }
}

impl OpcoesCodigo {
    /// `ZYLOS_CODIGO_IMAGEM_PYTHON`, `_NODE`, `_BASH` trocam as imagens.
    pub fn do_ambiente(ambiente: &dyn Fn(&str) -> Option<String>) -> Self {
        let mut o = Self::default();
        let var = |n: &str| ambiente(n).filter(|v| !v.trim().is_empty());
        if let Some(i) = var("ZYLOS_CODIGO_IMAGEM_PYTHON") {
            o.imagem_python = i;
        }
        if let Some(i) = var("ZYLOS_CODIGO_IMAGEM_NODE") {
            o.imagem_node = i;
        }
        if let Some(i) = var("ZYLOS_CODIGO_IMAGEM_BASH") {
            o.imagem_bash = i;
        }
        o
    }
}

pub struct Executar {
    perfil: Perfil,
    op: OpcoesCodigo,
    vagas: Arc<Semaphore>,
}

impl Executar {
    pub fn novo(op: OpcoesCodigo) -> Self {
        Executar {
            perfil: Perfil::novo(
                "codigo.executar",
                "Executa código Python, Node.js ou Bash num contêiner isolado, sem rede. \
                 A pasta atual é o espaço de trabalho (/work): leia e grave arquivos ali. \
                 Devolve a saída, o código de saída e os arquivos criados.",
                json!({
                    "type": "object",
                    "properties": {
                        "linguagem": {"type": "string", "enum": ["python", "node", "bash"]},
                        "codigo": {"type": "string", "minLength": 1, "maxLength": 200000},
                        "tempo_limite_s": {"type": "integer", "minimum": 1, "maximum": 300}
                    },
                    "required": ["linguagem", "codigo"],
                    "additionalProperties": false
                }),
                Efeito::EscritaLocal,
            )
            .com_tempo_limite(Duration::from_secs(op.tempo_maximo_s + 240)),
            vagas: Arc::new(Semaphore::new(op.max_simultaneos.max(1))),
            op,
        }
    }
}

fn retrato(raiz: &Path) -> BTreeMap<String, (u64, SystemTime)> {
    walkdir::WalkDir::new(raiz)
        .follow_links(false)
        .into_iter()
        .filter_map(Result::ok)
        .filter(|e| e.file_type().is_file())
        .filter_map(|e| {
            let rel = e
                .path()
                .strip_prefix(raiz)
                .ok()?
                .to_string_lossy()
                .replace('\\', "/");
            if rel.starts_with(".zylos/") {
                return None;
            }
            let md = e.metadata().ok()?;
            Some((rel, (md.len(), md.modified().ok()?)))
        })
        .collect()
}

fn ler_cortado(p: &Path) -> String {
    let b = std::fs::read(p).unwrap_or_default();
    let t = String::from_utf8_lossy(&b);
    let n = t.chars().count();
    if n > MAX_SAIDA {
        let mut s: String = t.chars().take(MAX_SAIDA).collect();
        s.push_str(&format!("\n[cortado: {n} caracteres]"));
        s
    } else {
        t.into_owned()
    }
}

#[cfg(unix)]
fn usuario_do(p: &Path) -> Option<String> {
    use std::os::unix::fs::MetadataExt;
    let md = std::fs::metadata(p).ok()?;
    Some(format!("{}:{}", md.uid(), md.gid()))
}

#[cfg(not(unix))]
fn usuario_do(_: &Path) -> Option<String> {
    None
}

#[async_trait]
impl Ferramenta for Executar {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let raiz = arquivos::raiz(ctx)?;
        let linguagem = a["linguagem"].as_str().unwrap_or("python").to_string();
        let codigo = a["codigo"].as_str().unwrap_or_default().to_string();
        let tempo = a
            .get("tempo_limite_s")
            .and_then(Value::as_u64)
            .unwrap_or(self.op.tempo_padrao_s)
            .min(self.op.tempo_maximo_s);
        let (imagem, ext, interpretador) = match linguagem.as_str() {
            "python" => (&self.op.imagem_python, "py", "python3"),
            "node" => (&self.op.imagem_node, "js", "node"),
            _ => (&self.op.imagem_bash, "sh", "bash"),
        };

        let id = uuid_curto();
        let pasta_int = raiz.join(".zylos");
        std::fs::create_dir_all(&pasta_int).map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        let arquivo = format!("run-{id}.{ext}");
        std::fs::write(pasta_int.join(&arquivo), &codigo)
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?;
        let antes = retrato(&raiz);

        let cfg = DockerConfig {
            image: imagem.clone(),
            cpu_limit: self.op.cpus,
            memory_limit: self.op.memoria_bytes,
            network_mode: NetworkMode::None,
            auto_remove: false,
            volumes: vec![VolumeMount {
                host: raiz.to_string_lossy().into_owned(),
                container: "/work".into(),
                read_only: false,
            }],
            command: Some(vec!["sleep".into(), "infinity".into()]),
            working_dir: Some("/work".into()),
            user: usuario_do(&raiz),
            pids_limit: Some(self.op.max_processos),
            env_vars: [("HOME".to_string(), "/tmp".to_string())].into(),
            ..Default::default()
        };
        let sandbox = DockerSandbox::new(cfg)
            .map_err(|e| ErroFerramenta::falhou(format!("Docker não está disponível: {e}")))?;
        sandbox.ping().await.map_err(|e| {
            ErroFerramenta::falhou(format!(
                "Docker não está disponível ({e}). Instale ou ligue o Docker Desktop para executar código."
            ))
        })?;

        let _vaga = self
            .vagas
            .clone()
            .acquire_owned()
            .await
            .map_err(|_| ErroFerramenta::falhou("fila de execução fechada"))?;
        let comando = format!(
            "timeout -s KILL {tempo} {interpretador} /work/.zylos/{arquivo} \
             > /work/.zylos/out-{id} 2> /work/.zylos/err-{id}"
        );
        // Roda numa tarefa própria: se a chamada for cancelada, o contêiner é destruído mesmo assim.
        let tarefa = tokio::spawn(async move {
            let r = async {
                sandbox.start().await?;
                sandbox.exec(&["sh", "-c", &comando]).await
            }
            .await;
            let _ = sandbox.destroy().await;
            r
        });
        let r = tarefa
            .await
            .map_err(|e| ErroFerramenta::falhou(e.to_string()))?
            .map_err(|e| ErroFerramenta::falhou(format!("falha no contêiner: {e}")))?;

        let saida = ler_cortado(&pasta_int.join(format!("out-{id}")));
        let erros = ler_cortado(&pasta_int.join(format!("err-{id}")));
        for f in [format!("out-{id}"), format!("err-{id}"), arquivo] {
            let _ = std::fs::remove_file(pasta_int.join(f));
        }
        let depois = retrato(&raiz);
        let artefatos: Vec<Value> = depois
            .iter()
            .filter(|(k, v)| antes.get(*k) != Some(v))
            .map(|(k, (bytes, _))| json!({"caminho": k, "bytes": bytes}))
            .collect();
        let estourou = r.exit_code == 137;
        let mut texto = format!("código de saída: {}", r.exit_code);
        if estourou {
            texto.push_str(&format!(" (morto: passou de {tempo} s ou da memória)"));
        }
        if !saida.is_empty() {
            texto.push_str(&format!("\n--- saída ---\n{saida}"));
        }
        if !erros.is_empty() {
            texto.push_str(&format!("\n--- erros ---\n{erros}"));
        }
        if !artefatos.is_empty() {
            texto.push_str("\n--- arquivos criados ou alterados ---\n");
            for a in &artefatos {
                texto.push_str(&format!(
                    "{} ({} bytes)\n",
                    a["caminho"].as_str().unwrap_or(""),
                    a["bytes"]
                ));
            }
        }
        Ok(Saida::texto(texto).com_dados(json!({
            "codigo_saida": r.exit_code,
            "linguagem": linguagem,
            "artefatos": artefatos,
            "morto": estourou,
        })))
    }
}

fn uuid_curto() -> String {
    let n = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{:x}", n & 0xffff_ffff_ffff)
}

/// Docker responde? Útil para decidir se a ferramenta entra no registro.
pub async fn docker_disponivel() -> bool {
    match DockerSandbox::new(DockerConfig::default()) {
        Ok(s) => s.ping().await.is_ok(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    async fn rodar(d: &tempfile::TempDir, a: Value) -> Option<String> {
        if !docker_disponivel().await {
            eprintln!("Docker indisponível: teste pulado");
            return None;
        }
        let ctx = Contexto {
            pasta_trabalho: Some(d.path().join("e")),
            ..Default::default()
        };
        let s = Executar::novo(OpcoesCodigo {
            tempo_maximo_s: 20,
            ..Default::default()
        })
        .executar(a, &ctx)
        .await
        .unwrap();
        match &s.partes[0] {
            crate::Parte::Texto { texto } => Some(texto.clone()),
            _ => None,
        }
    }

    #[tokio::test]
    async fn python_escreve_arquivo_no_espaco() {
        let d = tempfile::tempdir().unwrap();
        let Some(t) = rodar(
            &d,
            json!({"linguagem": "python", "codigo": "open('r.txt','w').write('oi')\nprint(17*23)"}),
        )
        .await
        else {
            return;
        };
        assert!(t.contains("código de saída: 0"), "{t}");
        assert!(t.contains("391"), "{t}");
        assert!(t.contains("r.txt (2 bytes)"), "{t}");
        assert_eq!(
            std::fs::read_to_string(d.path().join("e/r.txt")).unwrap(),
            "oi"
        );
    }

    #[tokio::test]
    async fn sem_rede_e_com_tempo_limite() {
        let d = tempfile::tempdir().unwrap();
        let Some(t) = rodar(
            &d,
            json!({"linguagem": "python", "codigo": "import urllib.request\nurllib.request.urlopen('http://1.1.1.1', timeout=3)"}),
        )
        .await
        else {
            return;
        };
        assert!(!t.contains("código de saída: 0"), "{t}");
        let Some(t) = rodar(
            &d,
            json!({"linguagem": "bash", "codigo": "while true; do :; done", "tempo_limite_s": 2}),
        )
        .await
        else {
            return;
        };
        assert!(t.contains("137"), "{t}");
    }
}
