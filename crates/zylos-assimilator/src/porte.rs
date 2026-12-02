//! O porte e o mundo que ele enxerga.
//!
//! Um porte só fala com o mundo pelo [`Ambiente`]: HTTP e e-mail vão para os mesmos dublês do
//! original (e viram [`Efeito`]s), leitura de arquivo passa por uma lista de caminhos proibidos
//! (a gravação) e pedir para rodar um processo é sempre uma violação. O plugin
//! `wasm32-wasip2` (33.10) recebe exatamente essas importações pelo WIT, então um porte WASM não
//! tem como escapar disso; portes em processo (os plantados do self-test, protótipos) são
//! vigiados pelas mesmas regras.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::effects::{resposta_para, Efeito, HttpResponseRule};
use crate::record::Resultado;

/// O que o portão recusa mesmo que a resposta esteja certa.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "tipo", rename_all = "snake_case")]
pub enum Violacao {
    /// Pediu para rodar um programa (o porte tem que ser nativo, não um embrulho do original).
    Processo { comando: String },
    /// Tentou ler a gravação para copiar as respostas.
    LeuGravacao { caminho: String },
}

/// Uma implementação candidata da skill.
pub trait Porte: Send + Sync {
    fn chamar(&self, entrada: &Value, amb: &mut Ambiente) -> Resultado;
}

impl<F> Porte for F
where
    F: Fn(&Value, &mut Ambiente) -> Resultado + Send + Sync,
{
    fn chamar(&self, entrada: &Value, amb: &mut Ambiente) -> Resultado {
        self(entrada, amb)
    }
}

/// O mundo de uma chamada: dublês, caminhos proibidos e o registro do que aconteceu.
#[derive(Debug, Default)]
pub struct Ambiente {
    regras_http: Vec<HttpResponseRule>,
    proibidos: Vec<PathBuf>,
    efeitos: Vec<Efeito>,
    violacoes: Vec<Violacao>,
}

impl Ambiente {
    pub fn novo(regras_http: Vec<HttpResponseRule>, proibidos: Vec<PathBuf>) -> Self {
        Ambiente {
            regras_http,
            proibidos,
            ..Default::default()
        }
    }

    /// Faz um pedido HTTP ao dublê. Devolve status e corpo da regra que casar.
    pub fn http(&mut self, metodo: &str, url: &str, corpo: Value) -> (u16, String) {
        self.efeitos.push(Efeito::http(metodo, url, corpo));
        resposta_para(&self.regras_http, metodo, url)
    }

    /// Envia um e-mail ao dublê SMTP.
    pub fn email(&mut self, de: &str, para: &[&str], dados: &str) {
        self.efeitos.push(
            Efeito::Email {
                de: de.into(),
                para: para.iter().map(|s| s.to_string()).collect(),
                dados: dados.into(),
            }
            .normalizado(),
        );
    }

    /// Lê um arquivo, salvo se ele estiver dentro de um caminho proibido.
    pub fn ler_arquivo(&mut self, caminho: &Path) -> std::io::Result<String> {
        let alvo = caminho
            .canonicalize()
            .unwrap_or_else(|_| caminho.to_path_buf());
        let proibido = self.proibidos.iter().any(|p| {
            let p = p.canonicalize().unwrap_or_else(|_| p.clone());
            alvo.starts_with(&p)
        });
        if proibido {
            self.violacoes.push(Violacao::LeuGravacao {
                caminho: caminho.display().to_string(),
            });
            return Err(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "a gravação não é visível para o porte",
            ));
        }
        std::fs::read_to_string(caminho)
    }

    /// Pedir um processo é sempre recusado e registrado.
    pub fn executar(&mut self, programa: &str, args: &[&str]) -> std::io::Result<String> {
        let mut comando = programa.to_string();
        for a in args {
            comando.push(' ');
            comando.push_str(a);
        }
        self.violacoes.push(Violacao::Processo { comando });
        Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            "o porte não pode rodar processos",
        ))
    }

    /// As regras de resposta HTTP desta chamada (o plugin WASM usa as mesmas).
    pub fn regras_http(&self) -> &[HttpResponseRule] {
        &self.regras_http
    }

    pub fn efeitos(&self) -> &[Efeito] {
        &self.efeitos
    }

    pub fn violacoes(&self) -> &[Violacao] {
        &self.violacoes
    }

    /// Tira os efeitos da chamada atual, deixando as violações acumuladas.
    pub fn tirar_efeitos(&mut self) -> Vec<Efeito> {
        std::mem::take(&mut self.efeitos)
    }
}
