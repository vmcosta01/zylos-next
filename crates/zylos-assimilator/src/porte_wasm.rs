//! O porte como plugin `wasm32-wasip2` (F33.10).
//!
//! Carrega o componente pelo wasmtime do `zylos-sandbox` ([`PluginSkill`]) e o expõe como
//! [`Porte`], para o portão tratar um plugin igual a qualquer outro porte. O plugin não tem
//! pasta, rede nem processo: os únicos efeitos possíveis são `http` e `email` do WIT, que
//! recebem as mesmas respostas do original e são repassados ao [`Ambiente`] para o diff.

use std::path::Path;
use std::sync::{Arc, Mutex};

use serde_json::Value;
use zylos_sandbox::plugin_skill::{ErroPlugin, HostSkill, PluginSkill};

use crate::effects::{corpo_como_valor, resposta_para, Efeito, HttpResponseRule};
use crate::original::ler_saida;
use crate::porte::{Ambiente, Porte};
use crate::record::Resultado;
use crate::{ErroAssimilador, Res};

pub struct PorteWasm {
    plugin: PluginSkill,
    /// SHA-256 do `.wasm` (vai para o cartão de aprovação e para o ledger).
    pub sha256: String,
}

impl PorteWasm {
    pub fn de_bytes(bytes: &[u8]) -> Res<Self> {
        use sha2::Digest;
        let plugin =
            PluginSkill::carregar(bytes).map_err(|e| ErroAssimilador::Gravacao(e.to_string()))?;
        Ok(PorteWasm {
            plugin,
            sha256: hex::encode(sha2::Sha256::digest(bytes)),
        })
    }

    pub fn de_arquivo(caminho: &Path) -> Res<Self> {
        Self::de_bytes(&std::fs::read(caminho)?)
    }
}

struct Gravador {
    regras: Vec<HttpResponseRule>,
    efeitos: Arc<Mutex<Vec<Efeito>>>,
}

impl HostSkill for Gravador {
    fn http(&mut self, metodo: &str, url: &str, corpo: &str) -> (u16, String) {
        if let Ok(mut e) = self.efeitos.lock() {
            e.push(Efeito::http(
                metodo,
                url,
                corpo_como_valor(corpo.as_bytes()),
            ));
        }
        resposta_para(&self.regras, metodo, url)
    }
    fn email(&mut self, de: &str, para: &[String], dados: &str) {
        if let Ok(mut e) = self.efeitos.lock() {
            e.push(Efeito::Email {
                de: de.into(),
                para: para.to_vec(),
                dados: dados.into(),
            });
        }
    }
    fn log(&mut self, mensagem: &str) {
        eprintln!("[plugin] {mensagem}");
    }
}

impl Porte for PorteWasm {
    fn chamar(&self, entrada: &Value, amb: &mut Ambiente) -> Resultado {
        let efeitos = Arc::new(Mutex::new(Vec::new()));
        let host = Box::new(Gravador {
            regras: amb.regras_http().to_vec(),
            efeitos: efeitos.clone(),
        });
        let (r, _host) = self.plugin.chamar(&entrada.to_string(), host);
        // Repassa ao ambiente na ordem em que aconteceram.
        for e in efeitos.lock().map(|e| e.clone()).unwrap_or_default() {
            match e {
                Efeito::Http { metodo, url, corpo } => {
                    amb.http(&metodo, &url, corpo);
                }
                Efeito::Email { de, para, dados } => {
                    let p: Vec<&str> = para.iter().map(String::as_str).collect();
                    amb.email(&de, &p, &dados);
                }
            }
        }
        match r {
            Ok(Ok(json)) => Resultado::ok(ler_saida(&json)),
            Ok(Err((tipo, mensagem))) => Resultado::Erro {
                erro: tipo,
                mensagem,
            },
            Err(ErroPlugin::Armadilha(m)) => Resultado::erro("PluginTrap", &m),
            Err(e) => Resultado::erro("PluginInvalido", &e.to_string()),
        }
    }
}
