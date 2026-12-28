//! `skills.plugin`: usa os plugins que o assimilador instalou (33.10, 33.12, 154).
//!
//! A pessoa aprova o porte e ele fica em `<pasta de skills>/plugins/<nome>/`, com `plugin.wasm`
//! e `plugin.json`. A lista é relida a cada chamada, como a de skills: plugin novo aparece sem
//! reiniciar. Só roda o arquivo cujo SHA-256 é o aprovado, no mesmo sandbox dos plugins
//! embutidos (sem rede, sem pastas, combustível limitado).

use std::borrow::Cow;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use serde_json::{json, Value};
use sha2::Digest;
use zylos_sandbox::plugin_skill::PluginSkill;

use crate::plugins_promovidos::{Promovido, PROMOVIDOS};
use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// Plugins já compilados, pelo SHA.
type Prontos = Arc<Mutex<HashMap<String, Arc<PluginSkill>>>>;

enum Onde {
    /// Embutido no programa (33.12).
    Nucleo(&'static [u8]),
    Pasta(PathBuf),
}

struct Instalado {
    nome: String,
    onde: Onde,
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
        lista(&self.raizes, PROMOVIDOS)
    }
}

/// Os promovidos ao núcleo entram primeiro e ganham do instalado com o mesmo nome.
fn lista(raizes: &[PathBuf], promovidos: &[Promovido]) -> Vec<Instalado> {
    let do_nucleo = promovidos
        .iter()
        .map(|p| (p.manifesto.as_bytes().to_vec(), Onde::Nucleo(p.wasm)));
    let das_pastas = raizes
        .iter()
        .filter_map(|r| std::fs::read_dir(r.join("plugins")).ok())
        .flat_map(|pastas| pastas.flatten())
        .filter_map(|p| {
            let manifesto = std::fs::read(p.path().join("plugin.json")).ok()?;
            Some((manifesto, Onde::Pasta(p.path())))
        });
    let mut v: Vec<Instalado> = Vec::new();
    for (manifesto, onde) in do_nucleo.chain(das_pastas) {
        let manifesto: Value = serde_json::from_slice(&manifesto).unwrap_or_default();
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
                onde,
            });
        }
    }
    v.sort_by(|a, b| a.nome.cmp(&b.nome));
    v
}

/// Confere o arquivo com o SHA aprovado e o compila (uma vez por SHA).
fn carregar(i: &Instalado, prontos: &Prontos) -> Result<Arc<PluginSkill>, ErroFerramenta> {
    let bytes = match &i.onde {
        Onde::Nucleo(b) => Cow::Borrowed(*b),
        Onde::Pasta(p) => std::fs::read(p.join("plugin.wasm"))
            .map(Cow::Owned)
            .map_err(|e| ErroFerramenta::falhou(format!("plugin {}: {e}", i.nome)))?,
    };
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

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn promovido_ganha_do_instalado_com_o_mesmo_nome() {
        let d = tempfile::tempdir().unwrap();
        for nome in ["divisao", "outro"] {
            let pasta = d.path().join("plugins").join(nome);
            std::fs::create_dir_all(&pasta).unwrap();
            let m = json!({"skill": nome, "plugin_sha256": "da-pasta"});
            std::fs::write(pasta.join("plugin.json"), m.to_string()).unwrap();
        }
        let promovidos = [Promovido {
            wasm: b"",
            manifesto: r#"{"skill": "divisao", "plugin_sha256": "do-nucleo"}"#,
        }];
        let v = lista(&[d.path().to_path_buf()], &promovidos);
        let shas: Vec<_> = v
            .iter()
            .map(|i| (i.nome.as_str(), i.sha.as_str()))
            .collect();
        assert_eq!(shas, [("divisao", "do-nucleo"), ("outro", "da-pasta")]);
    }
}
