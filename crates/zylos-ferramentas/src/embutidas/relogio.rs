use async_trait::async_trait;
use chrono::{FixedOffset, Utc};
use serde_json::{json, Value};

use crate::{Contexto, Efeito, ErroFerramenta, Ferramenta, Perfil, Saida};

/// `relogio.agora`: data e hora atuais, em UTC ou num deslocamento pedido.
pub struct Relogio {
    perfil: Perfil,
}

impl Default for Relogio {
    fn default() -> Self {
        Relogio {
            perfil: Perfil::novo(
                "relogio.agora",
                "Data e hora atuais. Use antes de responder qualquer coisa que dependa de hoje.",
                json!({
                    "type": "object",
                    "properties": {
                        "deslocamento_horas": {
                            "type": "number",
                            "minimum": -14,
                            "maximum": 14,
                            "description": "Fuso em horas a partir de UTC (ex.: -3 para Brasília). Padrão 0."
                        }
                    },
                    "additionalProperties": false
                }),
                Efeito::Leitura,
            ),
        }
    }
}

#[async_trait]
impl Ferramenta for Relogio {
    fn perfil(&self) -> &Perfil {
        &self.perfil
    }

    async fn executar(&self, args: Value, _: &Contexto) -> Result<Saida, ErroFerramenta> {
        let horas = args
            .get("deslocamento_horas")
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let segundos = (horas * 3600.0).round() as i32;
        let fuso = FixedOffset::east_opt(segundos).ok_or_else(|| {
            ErroFerramenta::ArgumentosInvalidos("deslocamento fora do intervalo".into())
        })?;
        let agora = Utc::now().with_timezone(&fuso);
        let texto = agora.to_rfc3339();
        Ok(Saida::texto(texto.clone()).com_dados(json!({
            "iso": texto,
            "unix": agora.timestamp(),
            "dia_da_semana": agora.format("%A").to_string(),
        })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn devolve_iso_com_fuso() {
        let r = Relogio::default();
        let s = r
            .executar(json!({"deslocamento_horas": -3}), &Contexto::default())
            .await
            .unwrap();
        let iso = s.dados.unwrap()["iso"].as_str().unwrap().to_string();
        assert!(iso.ends_with("-03:00"), "{iso}");
    }
}
