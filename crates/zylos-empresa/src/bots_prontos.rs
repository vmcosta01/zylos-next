//! Catálogo de bots prontos: bots completos que o zylos já traz instalados ou prontos para
//! instalar, inspirados nos bots dos concorrentes e reescritos do zero para o zylos.
//!
//! Diferente das [`crate::personas`] (2 a 3 frases cada), cada bot pronto tem:
//! - `bot.toml`: ferramentas permitidas, aprovações, teto de gasto e de passos;
//! - `ALMA.md`: como o bot trabalha, com método, regras, quando parar e como entrega;
//! - `ficha.toml`: título, área, prioridade, origem (de onde veio a ideia e a licença),
//!   o que o nosso faz melhor e os casos de avaliação (formato do F5).
//!
//! Os arquivos ficam em `crates/zylos-empresa/bots-prontos/<id>/` e entram no binário.
//! O portão de regressão (`tests/bots_prontos.rs`) confere cada bot antes do merge.
//! Catálogo e origem: `docs/reverse-engineering/bots-prontos-2026-12-02.md`.

use std::path::{Path, PathBuf};

use serde::Deserialize;
use serde_json::{json, Value};

/// Um bot pronto, como entra no binário.
#[derive(Debug, Clone, Copy)]
pub struct BotPronto {
    pub id: &'static str,
    pub bot_toml: &'static str,
    pub alma: &'static str,
    pub ficha_toml: &'static str,
}

/// A `ficha.toml` de um bot pronto.
#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct Ficha {
    pub id: String,
    pub titulo: String,
    pub area: String,
    /// `P0`, `P1` ou `P2`.
    pub prioridade: String,
    /// Uma frase, em linguagem simples, do que o bot faz.
    pub resumo: String,
    /// De onde veio a ideia: URL do repositório e caminho, ou "criação própria".
    pub origem: Vec<String>,
    /// Licença da origem (MIT, Apache-2.0, AGPL-3.0...). O texto do bot é sempre nosso.
    pub licenca_origem: String,
    /// O que o nosso faz melhor que o original.
    pub como_melhor: String,
    /// Casos de avaliação: pedido e textos que a resposta precisa conter.
    pub avaliacao: Vec<CasoAvaliacao>,
}

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct CasoAvaliacao {
    pub pedido: String,
    /// Cada texto precisa aparecer na resposta (sem diferenciar maiúsculas).
    pub contem: Vec<String>,
}

macro_rules! bots {
    ($($id:literal),* $(,)?) => {
        &[$(BotPronto {
            id: $id,
            bot_toml: include_str!(concat!("../bots-prontos/", $id, "/bot.toml")),
            alma: include_str!(concat!("../bots-prontos/", $id, "/ALMA.md")),
            ficha_toml: include_str!(concat!("../bots-prontos/", $id, "/ficha.toml")),
        }),*]
    };
}

/// Todos os bots prontos. A lista é conferida contra as pastas pelo portão de regressão.
pub const BOTS: &[BotPronto] = include!("../bots-prontos/lista.rs");

impl BotPronto {
    pub fn ficha(&self) -> Result<Ficha, String> {
        toml::from_str(self.ficha_toml).map_err(|e| format!("{}: ficha.toml: {e}", self.id))
    }

    /// Resumo para a tela e a API.
    pub fn resumo_json(&self) -> Value {
        match self.ficha() {
            Ok(f) => json!({
                "id": self.id,
                "titulo": f.titulo,
                "area": f.area,
                "prioridade": f.prioridade,
                "resumo": f.resumo,
                "origem": f.origem,
                "licenca_origem": f.licenca_origem,
                "como_melhor": f.como_melhor,
            }),
            Err(e) => json!({"id": self.id, "erro": e}),
        }
    }

    /// O dataset de avaliação no formato do F5 (`/api/v1/avaliacoes/datasets`).
    pub fn dataset(&self) -> Result<Value, String> {
        let f = self.ficha()?;
        let casos: Vec<Value> = f
            .avaliacao
            .iter()
            .enumerate()
            .map(|(i, c)| {
                let criterios: Vec<Value> = c
                    .contem
                    .iter()
                    .map(|t| json!({"tipo": "contem", "valor": t}))
                    .collect();
                json!({
                    "id": format!("{}-{}", self.id, i + 1),
                    "entrada": c.pedido,
                    "criterios": criterios,
                })
            })
            .collect();
        Ok(json!({
            "id": format!("bot-pronto-{}", self.id),
            "descricao": format!("Avaliação do bot pronto {}.", self.id),
            "casos": casos,
        }))
    }

    /// O `bot.toml` com o provedor e o modelo escolhidos. Os arquivos do catálogo usam
    /// `provedor = "padrao"` (o modelo padrão global).
    pub fn bot_toml_com(&self, provedor: &str, modelo: &str) -> Result<String, String> {
        let mut doc: toml_edit::DocumentMut = self
            .bot_toml
            .parse()
            .map_err(|e| format!("{}: bot.toml: {e}", self.id))?;
        let provedor = provedor.trim();
        let modelo = modelo.trim();
        if provedor.is_empty() || provedor == "padrao" {
            if !modelo.is_empty() {
                return Err("com o modelo padrão, não diga o modelo".into());
            }
            return Ok(self.bot_toml.to_string());
        }
        if modelo.is_empty() {
            return Err("diga o modelo".into());
        }
        doc["provedor"] = toml_edit::value(provedor);
        doc["modelo"] = toml_edit::value(modelo);
        Ok(doc.to_string())
    }
}

pub fn buscar(id: &str) -> Option<&'static BotPronto> {
    BOTS.iter().find(|b| b.id == id)
}

/// Cria `<pasta_bots>/<nome>/{bot.toml, ALMA.md}` a partir do bot pronto. Não sobrescreve
/// um bot existente.
pub fn instalar(
    b: &BotPronto,
    pasta_bots: &Path,
    nome: &str,
    provedor: &str,
    modelo: &str,
) -> Result<PathBuf, String> {
    if !zylos_fluxos::id_valido(nome) {
        return Err("nome do bot: use a-z, 0-9, - e _".into());
    }
    if provedor.contains(['"', '\\', '\n', '\r']) || modelo.contains(['"', '\\', '\n', '\r']) {
        return Err("provedor ou modelo inválido".into());
    }
    let toml = b.bot_toml_com(provedor, modelo)?;
    let d = pasta_bots.join(nome);
    if d.join("bot.toml").exists() {
        return Err(format!("já existe o bot {nome}"));
    }
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    std::fs::write(d.join("bot.toml"), toml).map_err(|e| e.to_string())?;
    std::fs::write(d.join("ALMA.md"), b.alma).map_err(|e| e.to_string())?;
    Ok(d)
}
