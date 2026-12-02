//! Ações externas idempotentes (F32.4).
//!
//! Antes, uma queda no meio de uma ferramenta com efeito (mandar e-mail, postar mensagem)
//! deixava duas saídas ruins: repetir e mandar duas vezes, ou parar e perguntar a uma pessoa
//! mesmo quando o efeito já tinha terminado. Agora cada chamada com efeito externo
//! (`escrita_externa` e `irreversivel`) passa por um **livro de efeitos**:
//!
//! 1. A chave da chamada é estável entre quedas: SHA-256 de execução, id da chamada,
//!    ferramenta e argumentos ([`chave`]).
//! 2. Antes de rodar, o laço **reivindica** a chave numa operação atômica
//!    ([`LivroEfeitos::reivindicar`]). Só quem reivindica roda; uma segunda tentativa com a
//!    mesma chave não roda.
//! 3. Quando a ferramenta responde, o resultado fica no livro ([`LivroEfeitos::concluir`]).
//!    Repetir a chamada devolve o resultado gravado, sem tocar no mundo de novo.
//! 4. Se o processo cai entre a reivindicação e o resultado, a chave fica `em_andamento`. Na
//!    volta, ela passa a `resultado_desconhecido`: ninguém sabe se o efeito aconteceu. A
//!    ferramenta que declara [`zylos_ferramentas::Perfil::idempotente`] (o destino deduplica
//!    pela chave) roda de novo com a mesma chave; as outras param para uma pessoa confirmar,
//!    e só a confirmação libera a chave ([`LivroEfeitos::liberar`]).
//!
//! A chave chega à ferramenta por [`zylos_ferramentas::idempotencia::chave_atual`].

use std::collections::HashMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use zylos_ferramentas::{ErroFerramenta, Saida};
use zylos_pensar::conversa::ChamadaFerramenta;

/// Em que pé está um efeito.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EstadoEfeito {
    /// Reivindicado e rodando (ou o processo caiu no meio).
    EmAndamento,
    /// Terminou; o resultado está gravado.
    Concluido,
    /// O processo caiu no meio: não se sabe se o efeito aconteceu.
    ResultadoDesconhecido,
    /// Uma pessoa confirmou (ou a ferramenta é idempotente): pode ser reivindicado de novo.
    Liberado,
}

impl EstadoEfeito {
    pub fn como_texto(self) -> &'static str {
        match self {
            EstadoEfeito::EmAndamento => "em_andamento",
            EstadoEfeito::Concluido => "concluido",
            EstadoEfeito::ResultadoDesconhecido => "resultado_desconhecido",
            EstadoEfeito::Liberado => "liberado",
        }
    }

    pub fn de_texto(s: &str) -> Option<Self> {
        Some(match s {
            "em_andamento" => EstadoEfeito::EmAndamento,
            "concluido" => EstadoEfeito::Concluido,
            "resultado_desconhecido" => EstadoEfeito::ResultadoDesconhecido,
            "liberado" => EstadoEfeito::Liberado,
            _ => return None,
        })
    }
}

/// Uma linha do livro.
#[derive(Debug, Clone, PartialEq)]
pub struct RegistroEfeito {
    pub chave: String,
    pub estado: EstadoEfeito,
    /// `Result<Saida, ErroFerramenta>` em JSON, quando concluído.
    pub resultado: Option<Value>,
    pub tentativas: u32,
}

/// O que a reivindicação devolveu.
#[derive(Debug, Clone, PartialEq)]
pub enum Reivindicacao {
    /// A chave é sua: rode a ferramenta e grave o resultado.
    Nova,
    /// Já rodou: use o resultado gravado.
    Concluida(Result<Saida, ErroFerramenta>),
    /// Outra tentativa está em andamento ou o resultado é desconhecido: não rode.
    Ocupada(EstadoEfeito),
}

/// Onde os efeitos ficam gravados. A implementação de produção é o SQLite das execuções
/// ([`crate::duravel::Banco`]); [`LivroMemoria`] serve para testes e para quem roda sem banco.
pub trait LivroEfeitos: Send + Sync {
    /// Reivindica a chave numa operação atômica. `Nova` para no máximo um chamador por vez.
    fn reivindicar(
        &self,
        chave: &str,
        execucao: &str,
        id_chamada: &str,
        ferramenta: &str,
    ) -> Result<Reivindicacao, String>;
    /// Grava o resultado de quem reivindicou.
    fn concluir(
        &self,
        chave: &str,
        resultado: &Result<Saida, ErroFerramenta>,
    ) -> Result<(), String>;
    /// A ferramenta terminou sem dizer se o efeito aconteceu (cancelada, tempo esgotado).
    fn marcar_desconhecido(&self, chave: &str) -> Result<(), String>;
    /// Permite reivindicar de novo uma chave que não está concluída.
    fn liberar(&self, chave: &str) -> Result<(), String>;
    fn consultar(&self, chave: &str) -> Result<Option<RegistroEfeito>, String>;
}

/// Chave de idempotência de uma chamada: estável entre quedas, porque execução, id da chamada
/// e argumentos ficam gravados no histórico.
pub fn chave(execucao: &str, c: &ChamadaFerramenta) -> String {
    let mut h = Sha256::new();
    for parte in [execucao, &c.id, &c.nome] {
        h.update(parte.as_bytes());
        h.update([0u8]);
    }
    h.update(canonico(&c.argumentos).as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// JSON com as chaves dos objetos em ordem, para a mesma chamada dar a mesma chave.
fn canonico(v: &Value) -> String {
    match v {
        Value::Object(m) => {
            let mut chaves: Vec<&String> = m.keys().collect();
            chaves.sort();
            let itens: Vec<String> = chaves
                .into_iter()
                .map(|k| format!("{}:{}", Value::String(k.clone()), canonico(&m[k])))
                .collect();
            format!("{{{}}}", itens.join(","))
        }
        Value::Array(a) => format!("[{}]", a.iter().map(canonico).collect::<Vec<_>>().join(",")),
        outro => outro.to_string(),
    }
}

/// O resultado dá certeza sobre o efeito? Cancelada e tempo esgotado não dão: a ferramenta
/// pode ter feito o envio e morrido antes de responder.
pub fn resultado_certo(r: &Result<Saida, ErroFerramenta>) -> bool {
    !matches!(
        r,
        Err(ErroFerramenta::Cancelada) | Err(ErroFerramenta::TempoEsgotado(_))
    )
}

pub fn resultado_para_json(r: &Result<Saida, ErroFerramenta>) -> Value {
    match r {
        Ok(s) => serde_json::json!({"ok": s}),
        Err(e) => serde_json::json!({"erro": e}),
    }
}

pub fn resultado_de_json(v: &Value) -> Option<Result<Saida, ErroFerramenta>> {
    if let Some(s) = v.get("ok") {
        return serde_json::from_value(s.clone()).ok().map(Ok);
    }
    v.get("erro")
        .and_then(|e| serde_json::from_value(e.clone()).ok())
        .map(Err)
}

/// Livro em memória (testes e execuções sem banco). Não sobrevive à queda do processo.
#[derive(Default)]
pub struct LivroMemoria(Mutex<HashMap<String, RegistroEfeito>>);

impl LivroEfeitos for LivroMemoria {
    fn reivindicar(&self, chave: &str, _: &str, _: &str, _: &str) -> Result<Reivindicacao, String> {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        match m.get_mut(chave) {
            None => {
                m.insert(
                    chave.to_string(),
                    RegistroEfeito {
                        chave: chave.to_string(),
                        estado: EstadoEfeito::EmAndamento,
                        resultado: None,
                        tentativas: 1,
                    },
                );
                Ok(Reivindicacao::Nova)
            }
            Some(r) => Ok(match r.estado {
                EstadoEfeito::Liberado => {
                    r.estado = EstadoEfeito::EmAndamento;
                    r.tentativas += 1;
                    Reivindicacao::Nova
                }
                EstadoEfeito::Concluido => match r.resultado.as_ref().and_then(resultado_de_json) {
                    Some(x) => Reivindicacao::Concluida(x),
                    None => Reivindicacao::Ocupada(EstadoEfeito::ResultadoDesconhecido),
                },
                outro => Reivindicacao::Ocupada(outro),
            }),
        }
    }

    fn concluir(&self, chave: &str, r: &Result<Saida, ErroFerramenta>) -> Result<(), String> {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = m.get_mut(chave) {
            x.estado = EstadoEfeito::Concluido;
            x.resultado = Some(resultado_para_json(r));
        }
        Ok(())
    }

    fn marcar_desconhecido(&self, chave: &str) -> Result<(), String> {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = m.get_mut(chave) {
            if x.estado != EstadoEfeito::Concluido {
                x.estado = EstadoEfeito::ResultadoDesconhecido;
            }
        }
        Ok(())
    }

    fn liberar(&self, chave: &str) -> Result<(), String> {
        let mut m = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(x) = m.get_mut(chave) {
            if x.estado != EstadoEfeito::Concluido {
                x.estado = EstadoEfeito::Liberado;
            }
        }
        Ok(())
    }

    fn consultar(&self, chave: &str) -> Result<Option<RegistroEfeito>, String> {
        Ok(self
            .0
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(chave)
            .cloned())
    }
}

#[cfg(test)]
pub(crate) mod testes {
    use super::*;
    use serde_json::json;

    fn c(args: Value) -> ChamadaFerramenta {
        ChamadaFerramenta {
            id: "c1".into(),
            nome: "email.enviar".into(),
            argumentos: args,
        }
    }

    #[test]
    fn chave_estavel_e_independe_da_ordem_dos_campos() {
        let a = chave("e1", &c(json!({"para": "x", "assunto": "y"})));
        let b = chave("e1", &c(json!({"assunto": "y", "para": "x"})));
        assert_eq!(a, b);
        assert_eq!(a.len(), 64);
        assert_ne!(a, chave("e2", &c(json!({"para": "x", "assunto": "y"}))));
        assert_ne!(a, chave("e1", &c(json!({"para": "z", "assunto": "y"}))));
    }

    /// O contrato que toda implementação cumpre (o SQLite roda o mesmo em `duravel`).
    pub(crate) fn contrato(l: &dyn LivroEfeitos) {
        assert_eq!(
            l.reivindicar("k", "e", "c", "f").unwrap(),
            Reivindicacao::Nova
        );
        assert_eq!(
            l.reivindicar("k", "e", "c", "f").unwrap(),
            Reivindicacao::Ocupada(EstadoEfeito::EmAndamento)
        );
        l.marcar_desconhecido("k").unwrap();
        assert_eq!(
            l.reivindicar("k", "e", "c", "f").unwrap(),
            Reivindicacao::Ocupada(EstadoEfeito::ResultadoDesconhecido)
        );
        l.liberar("k").unwrap();
        assert_eq!(
            l.reivindicar("k", "e", "c", "f").unwrap(),
            Reivindicacao::Nova
        );
        assert_eq!(l.consultar("k").unwrap().unwrap().tentativas, 2);
        let r = Ok(Saida::texto("enviado"));
        l.concluir("k", &r).unwrap();
        assert_eq!(
            l.reivindicar("k", "e", "c", "f").unwrap(),
            Reivindicacao::Concluida(r)
        );
        // Concluído não volta atrás.
        l.liberar("k").unwrap();
        l.marcar_desconhecido("k").unwrap();
        assert_eq!(
            l.consultar("k").unwrap().unwrap().estado,
            EstadoEfeito::Concluido
        );
        let erro: Result<Saida, ErroFerramenta> = Err(ErroFerramenta::falhou("caixa cheia"));
        assert_eq!(
            l.reivindicar("k2", "e", "c2", "f").unwrap(),
            Reivindicacao::Nova
        );
        l.concluir("k2", &erro).unwrap();
        assert_eq!(
            l.reivindicar("k2", "e", "c2", "f").unwrap(),
            Reivindicacao::Concluida(erro)
        );
    }

    #[test]
    fn livro_em_memoria_cumpre_o_contrato() {
        contrato(&LivroMemoria::default());
    }

    #[test]
    fn so_cancelada_e_tempo_esgotado_deixam_duvida() {
        assert!(!resultado_certo(&Err(ErroFerramenta::Cancelada)));
        assert!(!resultado_certo(&Err(ErroFerramenta::TempoEsgotado(1.0))));
        assert!(resultado_certo(&Err(ErroFerramenta::falhou("x"))));
        assert!(resultado_certo(&Ok(Saida::texto("x"))));
    }
}
