//! F66.10 — Contraditório adversarial: "juiz" e "adversário" em modelos diferentes atacam o ato antes de ele ficar pronto.
use serde::{Deserialize, Serialize};

/// Papel do ator no contraditório.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Papel {
    Juiz,
    Adversario,
}

/// Rodada de um papel/modelo; `divergencias` traz os ids levantados (vazio = nada a opor).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rodada {
    pub papel: Papel,
    pub modelo: String,
    #[serde(default)]
    pub divergencias: Vec<String>,
}

/// Objeção a tese/seção/argumento (texto livre), com resposta opcional.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Divergencia {
    pub id: String,
    pub papel: Papel,
    pub modelo: String,
    pub alvo: String,
    pub objecao: String,
    #[serde(default)]
    pub resposta: Option<Resposta>,
}

/// Resposta a uma objeção: acolhida (corrigiu a peça) ou rebatida.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resposta {
    pub acolhida: bool,
    pub texto: String,
    pub por: String,
}

/// Acervo de rodadas e divergências do contraditório.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contraditorio {
    #[serde(default)]
    pub rodadas: Vec<Rodada>,
    #[serde(default)]
    pub divergencias: Vec<Divergencia>,
}

/// Compara modelos sem caixa e sem espaços nas pontas.
fn mesmo_modelo(a: &str, b: &str) -> bool {
    a.trim().to_lowercase() == b.trim().to_lowercase()
}

impl Contraditorio {
    /// Registra uma rodada com as objeções (lista de (alvo, objeção)); ids "d1", "d2"... sequenciais
    /// (continuando a numeração existente). Erros: modelo com menos de 2 letras/dígitos; objeção ou alvo
    /// vazio; papel oposto já rodou com o MESMO modelo — juiz e adversário têm de ser modelos diferentes.
    pub fn registrar(
        &mut self,
        papel: Papel,
        modelo: &str,
        objecoes: &[(String, String)],
    ) -> Result<Vec<String>, String> {
        let nome = modelo.trim().to_string();
        if nome.chars().filter(|c| c.is_alphanumeric()).count() < 2 {
            return Err(format!(
                "modelo '{modelo}' inválido: exigem-se ao menos 2 letras ou dígitos"
            ));
        }
        let oposto = match papel {
            Papel::Juiz => Papel::Adversario,
            Papel::Adversario => Papel::Juiz,
        };
        if self
            .rodadas
            .iter()
            .any(|r| r.papel == oposto && mesmo_modelo(&r.modelo, &nome))
        {
            return Err(format!(
                "o papel oposto já rodou com o modelo '{nome}': exigem-se modelos diferentes"
            ));
        }
        for (alvo, objecao) in objecoes {
            if alvo.trim().is_empty() {
                return Err("alvo da objeção vazio".to_string());
            }
            if objecao.trim().is_empty() {
                return Err("objeção vazia".to_string());
            }
        }
        let mut base = self
            .divergencias
            .iter()
            .filter_map(|d| d.id.get(1..).and_then(|s| s.parse::<u32>().ok()))
            .max()
            .unwrap_or(0);
        let mut ids: Vec<String> = Vec::with_capacity(objecoes.len());
        for (alvo, objecao) in objecoes {
            base += 1;
            let id = format!("d{base}");
            self.divergencias.push(Divergencia {
                id: id.clone(),
                papel,
                modelo: nome.clone(),
                alvo: alvo.trim().to_string(),
                objecao: objecao.trim().to_string(),
                resposta: None,
            });
            ids.push(id);
        }
        self.rodadas.push(Rodada {
            papel,
            modelo: nome,
            divergencias: ids.clone(),
        });
        Ok(ids)
    }

    /// Responde uma divergência. Erros: id inexistente; já respondida; texto com menos de 20 caracteres;
    /// `por` vazio; rebater (acolhida = false) com o mesmo modelo que levantou a objeção.
    pub fn responder(
        &mut self,
        id: &str,
        acolhida: bool,
        texto: &str,
        por: &str,
    ) -> Result<(), String> {
        let d = self
            .divergencias
            .iter()
            .find(|d| d.id == id)
            .ok_or_else(|| format!("divergência '{id}' inexistente"))?;
        if d.resposta.is_some() {
            return Err(format!("divergência '{id}' já respondida"));
        }
        let texto = texto.trim();
        if texto.chars().count() < 20 {
            return Err("texto da resposta curto: mínimo de 20 caracteres".to_string());
        }
        let por = por.trim();
        if por.is_empty() {
            return Err("autor da resposta vazio".to_string());
        }
        if !acolhida && mesmo_modelo(&d.modelo, por) {
            return Err(format!(
                "'{por}' não rebate a própria objeção: quem objetou não se responde"
            ));
        }
        let d = self
            .divergencias
            .iter_mut()
            .find(|d| d.id == id)
            .ok_or_else(|| format!("divergência '{id}' inexistente"))?;
        d.resposta = Some(Resposta {
            acolhida,
            texto: texto.to_string(),
            por: por.to_string(),
        });
        Ok(())
    }
}
