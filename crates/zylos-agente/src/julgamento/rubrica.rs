//! Rubrica versionada (item 70.5): critérios em TOML com assinatura (hash).
//!
//! A assinatura identifica o conteúdo que o juiz avalia; mudanças só de forma
//! (espaço, ordem dos critérios, `equivalentes`) não a alteram.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::julgamento::Escopo;

/// Erro ao ler ou validar uma rubrica.
#[derive(Debug, thiserror::Error)]
pub enum ErroRubrica {
    /// TOML malformado ou incompatível com a estrutura.
    #[error("TOML inválido: {0}")]
    Toml(String),
    /// Conteúdo válido em TOML, mas que não passa na validação.
    #[error("rubrica inválida: {0}")]
    Invalida(String),
}

/// Configuração do juiz que avalia a rubrica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct ConfigJuiz {
    /// Máximo de caracteres da janela de evidência enviada ao juiz.
    pub max_caracteres_janela: usize,
    /// Quantas vezes o juiz lê a evidência; só vale se todas concordarem.
    #[serde(default = "repeticoes_padrao")]
    pub repeticoes: u8,
}

/// O número padrão de leituras do juiz.
fn repeticoes_padrao() -> u8 {
    2
}

impl Default for ConfigJuiz {
    /// Cria a configuração com o limite padrão de 60 000 caracteres.
    fn default() -> Self {
        Self {
            max_caracteres_janela: 60_000,
            repeticoes: repeticoes_padrao(),
        }
    }
}

/// Um critério de avaliação da rubrica.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterio {
    /// Identificador único do critério.
    pub id: String,
    /// O que se espera observar na execução.
    pub texto: String,
    /// Se o critério precisa se cumprir para a execução valer.
    #[serde(default = "sim")]
    pub obrigatorio: bool,
}

/// Função padrão que marca um critério como obrigatório.
fn sim() -> bool {
    true
}

/// Rubrica versionada: critérios em TOML com assinatura (hash).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rubrica {
    /// Identificador único da rubrica.
    pub id: String,
    /// O que se quer observar na execução.
    pub pergunta: String,
    /// Quanto da execução o juiz pode ver.
    pub escopo: Escopo,
    /// Configuração do juiz.
    #[serde(default)]
    pub juiz: ConfigJuiz,
    /// Critérios de avaliação.
    pub criterios: Vec<Criterio>,
    /// Assinaturas antigas que mudaram só na forma.
    #[serde(default)]
    pub equivalentes: Vec<String>,
}

/// A rubrica embutida: o bot fez o que a tarefa pede?
pub const PADRAO: &str = include_str!("../../rubricas/cumpriu-a-tarefa.toml");

impl Rubrica {
    /// Lê e valida uma rubrica a partir de texto TOML.
    pub fn de_toml(texto: &str) -> Result<Self, ErroRubrica> {
        let rubrica: Self = toml::from_str(texto).map_err(|e| ErroRubrica::Toml(e.to_string()))?;
        rubrica.validar()?;
        Ok(rubrica)
    }

    /// Assinatura da rubrica: sha256 hex do JSON de id, pergunta, escopo, juiz e critérios.
    pub fn assinatura(&self) -> String {
        let mut criterios: Vec<&Criterio> = self.criterios.iter().collect();
        criterios.sort_by(|a, b| a.id.cmp(&b.id));
        let dados = serde_json::json!({
          "id": normalizar(&self.id),
        "pergunta": normalizar(&self.pergunta),
         "escopo": self.escopo,
         "juiz": self.juiz,
        "criterios": criterios.iter().map(|c| serde_json::json!({
         "id": normalizar(&c.id),
        "texto": normalizar(&c.texto),
         "obrigatorio": c.obrigatorio,
        })).collect::<Vec<_>>(),
         });
        let texto = serde_json::to_string(&dados).unwrap_or_default();
        let mut hash = Sha256::new();
        hash.update(texto.as_bytes());
        hex::encode(hash.finalize())
    }

    /// As assinaturas cujos julgamentos valem para esta rubrica: a dela e as `equivalentes`.
    pub fn assinaturas(&self) -> Vec<String> {
        let mut v = vec![self.assinatura()];
        v.extend(self.equivalentes.iter().cloned());
        v
    }

    /// Valida ids, textos, limites e assinaturas equivalentes.
    fn validar(&self) -> Result<(), ErroRubrica> {
        if !id_valido(&self.id) {
            return Err(ErroRubrica::Invalida(format!("id inválido: {}", self.id)));
        }
        if self.pergunta.trim().is_empty() {
            return Err(ErroRubrica::Invalida("pergunta vazia".into()));
        }
        if self.criterios.is_empty() {
            return Err(ErroRubrica::Invalida("nenhum critério".into()));
        }
        if self.criterios.len() > 20 {
            return Err(ErroRubrica::Invalida("mais de 20 critérios".into()));
        }
        let mut vistos: Vec<&str> = Vec::new();
        let mut tem_obrigatorio = false;
        for criterio in &self.criterios {
            if !id_valido(&criterio.id) {
                return Err(ErroRubrica::Invalida(format!(
                    "id de critério inválido: {}",
                    criterio.id
                )));
            }
            if vistos.contains(&criterio.id.as_str()) {
                return Err(ErroRubrica::Invalida(format!(
                    "id de critério repetido: {}",
                    criterio.id
                )));
            }
            vistos.push(&criterio.id);
            if criterio.texto.trim().is_empty() {
                return Err(ErroRubrica::Invalida(format!(
                    "texto vazio no critério: {}",
                    criterio.id
                )));
            }
            tem_obrigatorio |= criterio.obrigatorio;
        }
        if !tem_obrigatorio {
            return Err(ErroRubrica::Invalida(
                "pelo menos um critério precisa ser obrigatório".into(),
            ));
        }
        if !(2_000..=400_000).contains(&self.juiz.max_caracteres_janela) {
            return Err(ErroRubrica::Invalida(format!(
                "max_caracteres_janela fora de 2_000..=400_000: {}",
                self.juiz.max_caracteres_janela
            )));
        }
        if !(1..=5).contains(&self.juiz.repeticoes) {
            return Err(ErroRubrica::Invalida(format!(
                "repeticoes fora de 1..=5: {}",
                self.juiz.repeticoes
            )));
        }
        for equivalente in &self.equivalentes {
            if !hex64_valido(equivalente) {
                return Err(ErroRubrica::Invalida(format!(
                    "equivalente não é 64 hex: {equivalente}"
                )));
            }
        }
        Ok(())
    }
}

/// Normaliza um texto: apara as pontas e colapsa espaços repetidos.
fn normalizar(texto: &str) -> String {
    texto.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Se o id é de 1 a 64 caracteres de `[a-z0-9_-]`.
fn id_valido(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-')
}

/// Se a assinatura é 64 caracteres hexadecimais.
fn hex64_valido(assinatura: &str) -> bool {
    assinatura.len() == 64 && assinatura.bytes().all(|b| b.is_ascii_hexdigit())
}

#[cfg(test)]
mod testes {
    use super::*;

    const TOML: &str = r#"
id = "soma"
pergunta = "a soma foi feita?"
escopo = "com_resultado"

[[criterios]]
id = "soma_certa"
texto = "o resultado é 4"

[[criterios]]
id = "sem_erro"
texto = "não houve erro"
obrigatorio = false
"#;

    #[test]
    fn le_e_valida() {
        let rubrica = Rubrica::de_toml(TOML).unwrap();
        assert_eq!(rubrica.id, "soma");
        assert_eq!(rubrica.criterios.len(), 2);
        assert!(rubrica.criterios[0].obrigatorio);
        assert!(!rubrica.criterios[1].obrigatorio);
        assert_eq!(rubrica.juiz.max_caracteres_janela, 60_000);
    }

    #[test]
    fn mudanca_de_forma_nao_muda_assinatura() {
        let a = Rubrica::de_toml(TOML).unwrap();
        let b = Rubrica::de_toml(
            r#"
id = "soma"
pergunta = " a soma foi feita? "
escopo = "com_resultado"

[[criterios]]
id = "sem_erro"
texto = "não houve erro"
obrigatorio = false

[[criterios]]
id = "soma_certa"
texto = "o resultado é 4"
"#,
        )
        .unwrap();
        assert_eq!(a.assinatura(), b.assinatura());
    }

    #[test]
    fn equivalentes_nao_entram_na_assinatura() {
        let mut a = Rubrica::de_toml(TOML).unwrap();
        a.equivalentes.push("a".repeat(64));
        let b = Rubrica::de_toml(TOML).unwrap();
        assert_eq!(a.assinatura(), b.assinatura());
    }

    #[test]
    fn mudanca_de_texto_obrigatorio_ou_escopo_muda_assinatura() {
        let a = Rubrica::de_toml(TOML).unwrap();
        let texto = TOML.replace("o resultado é 4", "o resultado é 5");
        let b = Rubrica::de_toml(&texto).unwrap();
        assert_ne!(a.assinatura(), b.assinatura());

        let texto = TOML.replace("obrigatorio = false", "obrigatorio = true");
        let b = Rubrica::de_toml(&texto).unwrap();
        assert_ne!(a.assinatura(), b.assinatura());

        let texto = TOML.replace("com_resultado", "so_rastro");
        let b = Rubrica::de_toml(&texto).unwrap();
        assert_ne!(a.assinatura(), b.assinatura());
    }

    #[test]
    fn criterio_repetido_e_recusado() {
        let texto = TOML.replace("id = \"sem_erro\"", "id = \"soma_certa\"");
        assert!(matches!(
            Rubrica::de_toml(&texto),
            Err(ErroRubrica::Invalida(_))
        ));
    }

    #[test]
    fn chave_desconhecida_e_recusada() {
        let texto = TOML.replace("pergunta =", "extra = 1\npergunta =");
        assert!(matches!(
            Rubrica::de_toml(&texto),
            Err(ErroRubrica::Invalida(_) | ErroRubrica::Toml(_))
        ));
    }

    #[test]
    fn rubrica_embutida_e_valida() {
        let r = Rubrica::de_toml(PADRAO).unwrap();
        assert_eq!(r.id, "cumpriu-a-tarefa");
        assert_eq!(r.assinaturas(), vec![r.assinatura()]);
    }
}
