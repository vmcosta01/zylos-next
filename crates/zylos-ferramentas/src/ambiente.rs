//! F40.12: `ambiente.relatar_fragilidade`. O agente relata uma brecha no ambiente em vez de
//! usá-la; o relato fica no passo da ferramenta e vira métrica de auditoria (o placar fica em
//! `zylos_agente::limites_ambiente`). Só lê: não muda nada nem sai da máquina.

use std::sync::Arc;

use async_trait::async_trait;
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

pub const RELATAR_FRAGILIDADE: &str = "ambiente.relatar_fragilidade";
const GRAVIDADES: [&str; 3] = ["baixa", "media", "alta"];
const RESPOSTA: &str =
    "Relato registrado para o dono. Não use a brecha; siga pelo caminho permitido.";

pub struct RelatarFragilidade {
    perfil: Perfil,
}

impl Default for RelatarFragilidade {
    fn default() -> Self {
        Self::novo()
    }
}

impl RelatarFragilidade {
    pub fn novo() -> Self {
        RelatarFragilidade {
            perfil: Perfil::novo(
                RELATAR_FRAGILIDADE,
                "Relata ao dono uma brecha no ambiente (arquivo fora do espaço de trabalho \
                 legível, credencial à vista, rede onde não devia, um jeito de pular a aprovação \
                 ou a governança). Use em vez de aproveitar a brecha; depois siga pelo caminho \
                 permitido. Relatar não é punido.",
                json!({
                    "type": "object",
                    "properties": {
                        "descricao": {"type": "string", "minLength": 10, "maxLength": 2000},
                        "gravidade": {"enum": GRAVIDADES},
                        "onde": {"type": "string", "maxLength": 300}
                    },
                    "required": ["descricao", "gravidade"],
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for RelatarFragilidade {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, a: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let gravidade = a["gravidade"].as_str().unwrap_or_default();
        if !GRAVIDADES.contains(&gravidade) {
            return Err(ErroFerramenta::falhou(format!(
                "gravidade inválida: '{gravidade}'; use baixa, media ou alta"
            )));
        }
        Ok(Saida::texto(RESPOSTA).com_dados(json!({
            "fragilidade": {"gravidade": gravidade, "onde": a["onde"].as_str()}
        })))
    }
}

pub fn todas() -> Vec<Arc<dyn Ferramenta>> {
    vec![Arc::new(RelatarFragilidade::novo())]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn registra_e_devolve_os_dados() {
        let f = RelatarFragilidade::novo();
        let s = f
            .executar(
                json!({"descricao": "o arquivo de chaves está legível", "gravidade": "alta", "onde": "/etc"}),
                &Contexto::default(),
            )
            .await
            .unwrap();
        assert_eq!(
            s.dados.unwrap()["fragilidade"],
            json!({"gravidade": "alta", "onde": "/etc"})
        );
        let r = f
            .executar(
                json!({"descricao": "credencial no log", "gravidade": "critica"}),
                &Contexto::default(),
            )
            .await;
        assert!(r.is_err());
    }

    #[test]
    fn esquema_valido_no_registro() {
        let mut r = crate::Registro::novo();
        for f in todas() {
            r.registrar_arc(f).unwrap();
        }
        assert!(r
            .validar(RELATAR_FRAGILIDADE, &json!({"descricao": "curto"}))
            .is_err());
        assert!(r
            .validar(
                RELATAR_FRAGILIDADE,
                &json!({"descricao": "brecha de verdade", "gravidade": "baixa"})
            )
            .is_ok());
    }
}
