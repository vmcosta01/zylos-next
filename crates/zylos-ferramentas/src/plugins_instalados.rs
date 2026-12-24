//! `skills.plugin`: usa os plugins que o assimilador instalou (33.10, 33.12, 154).
//!
//! A pessoa aprova o porte e ele fica em `<pasta de skills>/plugins/<nome>/`, com `plugin.wasm`
//! e `plugin.json`. A lista é relida a cada chamada, como a de skills: plugin novo aparece sem
//! reiniciar. Só roda o arquivo cujo SHA-256 é o aprovado, no mesmo sandbox dos plugins
//! embutidos (sem rede, sem pastas, combustível limitado).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use sha2::Digest;
use zylos_sandbox::plugin_skill::PluginSkill;

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Plugins já compilados, pelo SHA.
type Prontos = Arc<Mutex<HashMap<String, Arc<PluginSkill>>>>;

struct Instalado {
    nome: String,
    pasta: PathBuf,
    sha: String,
    exemplos: Value,
}

pub struct PluginsInstalados {
    perfil: Perfil,
    raizes: Vec<PathBuf>,
    prontos: Prontos,
}

impl PluginsInstalados {
    pub fn novo(raizes: Vec<PathBuf>) -> Self {
        let mut perfil = Perfil::novo(
            "skills.plugin",
            "Roda um plugin instalado pelo assimilador, isolado e sem rede. Sem `nome`, lista os instalados com exemplos de `entrada`.",
            json!({
                "type": "object",
                "properties": {
                    "nome": { "type": "string", "description": "O plugin, como aparece na lista" },
                    "entrada": { "type": "object", "description": "Os dados do plugin, no formato dos exemplos da lista" }
                },
                "additionalProperties": false
            }),
            Efeito::Leitura,
        );
        perfil.tempo_limite = Duration::from_secs(120);
        Self {
            perfil,
            raizes,
            prontos: Prontos::default(),
        }
    }

    /// Os instalados, em ordem de nome; o da primeira raiz ganha.
    fn instalados(&self) -> Vec<Instalado> {
        let mut v: Vec<Instalado> = Vec::new();
        for raiz in &self.raizes {
            let Ok(pastas) = std::fs::read_dir(raiz.join("plugins")) else {
                continue;
            };
            for pasta in pastas.flatten().map(|p| p.path()) {
                let manifesto: Value = std::fs::read(pasta.join("plugin.json"))
                    .ok()
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .unwrap_or_default();
                let (Some(nome), Some(sha)) = (
                    manifesto["skill"].as_str(),
                    manifesto["plugin_sha256"].as_str(),
                ) else {
                    continue;
                };
                if v.iter().all(|i| i.nome != nome) {
                    v.push(Instalado {
                        nome: nome.to_string(),
                        sha: sha.to_string(),
                        exemplos: manifesto
                            .get("exemplos")
                            .cloned()
                            .unwrap_or_else(|| json!([])),
                        pasta,
                    });
                }
            }
        }
        v.sort_by(|a, b| a.nome.cmp(&b.nome));
        v
    }
}

/// Confere o arquivo com o SHA aprovado e o compila (uma vez por SHA).
fn carregar(i: &Instalado, prontos: &Prontos) -> Result<Arc<PluginSkill>, ErroFerramenta> {
    let bytes = std::fs::read(i.pasta.join("plugin.wasm"))
        .map_err(|e| ErroFerramenta::falhou(format!("plugin {}: {e}", i.nome)))?;
    if hex::encode(sha2::Sha256::digest(&bytes)) != i.sha {
        return Err(ErroFerramenta::falhou(format!(
            "o arquivo do plugin {} mudou depois da aprovação; instale de novo",
            i.nome
        )));
    }
    let mut prontos = prontos.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(p) = prontos.get(&i.sha) {
        return Ok(p.clone());
    }
    let p = PluginSkill::carregar(&bytes)
        .map(Arc::new)
        .map_err(|e| ErroFerramenta::falhou(format!("plugin {} inválido: {e}", i.nome)))?;
    prontos.insert(i.sha.clone(), p.clone());
    Ok(p)
}

#[async_trait]
impl Ferramenta for PluginsInstalados {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, argumentos: Value, ctx: &Contexto) -> Result<Saida, ErroFerramenta> {
        let instalados = self.instalados();
        let Some(nome) = argumentos["nome"].as_str() else {
            let lista: Vec<Value> = instalados
                .iter()
                .map(|i| json!({"nome": i.nome, "exemplos": i.exemplos}))
                .collect();
            return Ok(resposta(json!({ "plugins": lista })));
        };
        let Some(i) = instalados.into_iter().find(|i| i.nome == nome) else {
            return Err(ErroFerramenta::ArgumentosInvalidos(format!(
                "não há plugin \"{nome}\" instalado; chame sem `nome` para ver a lista"
            )));
        };
        let entrada = match &argumentos["entrada"] {
            Value::Null => json!({}),
            e => e.clone(),
        };
        // Conferir e compilar segura a thread por alguns instantes.
        let prontos = self.prontos.clone();
        let plugin = tokio::task::spawn_blocking(move || carregar(&i, &prontos))
            .await
            .map_err(|e| ErroFerramenta::falhou(format!("plugin interrompido: {e}")))??;
        crate::plugins_wasm::rodar(nome, plugin, &entrada, &ctx.cancelar)
            .await
            .map(resposta)
    }
}

fn resposta(v: Value) -> Saida {
    Saida::texto(serde_json::to_string_pretty(&v).unwrap_or_default()).com_dados(v)
}
