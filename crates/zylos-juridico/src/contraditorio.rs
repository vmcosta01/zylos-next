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

impl Contraditorio {
    /// Divergências sem resposta.
    pub fn pendentes(&self) -> Vec<&Divergencia> {
        self.divergencias
            .iter()
            .filter(|d| d.resposta.is_none())
            .collect()
    }

    /// O que falta, em frases. Vazio = contraditório fechado.
    pub fn falta(&self) -> Vec<String> {
        let mut faltas: Vec<String> = Vec::new();
        if !self.rodadas.iter().any(|r| matches!(r.papel, Papel::Juiz)) {
            faltas.push("o juiz ainda não rodou".to_string());
        }
        if !self
            .rodadas
            .iter()
            .any(|r| matches!(r.papel, Papel::Adversario))
        {
            faltas.push("o adversário ainda não rodou".to_string());
        }
        // O estado vem de JSON editável: as regras de `registrar` são conferidas de novo aqui.
        let mesmo = self.rodadas.iter().any(|j| {
            j.papel == Papel::Juiz
                && self
                    .rodadas
                    .iter()
                    .any(|a| a.papel == Papel::Adversario && mesmo_modelo(&j.modelo, &a.modelo))
        });
        if mesmo {
            faltas.push("juiz e adversário rodaram no mesmo modelo".to_string());
        }
        let mut ids = std::collections::HashSet::new();
        if self.divergencias.iter().any(|d| !ids.insert(d.id.as_str())) {
            faltas.push("divergências com id repetido".to_string());
        }
        let pend = self.pendentes();
        if !pend.is_empty() {
            let ids: Vec<String> = pend.iter().map(|d| d.id.clone()).collect();
            faltas.push(format!(
                "{} divergência(s) sem resposta: {}",
                pend.len(),
                ids.join(", ")
            ));
        }
        faltas
    }

    /// Juiz e adversário rodaram e toda divergência foi respondida.
    pub fn fechado(&self) -> bool {
        self.falta().is_empty()
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn obj(a: &str, o: &str) -> (String, String) {
        (a.to_string(), o.to_string())
    }

    #[test]
    fn modelos_iguais_nos_dois_papeis() -> Result<(), String> {
        let mut c = Contraditorio::default();
        c.registrar(Papel::Juiz, "gpt-6", &[obj("alvo", "objeção do juiz")])?;
        let r = c.registrar(
            Papel::Adversario,
            " GPT-6 ",
            &[obj("alvo2", "outra objeção")],
        );
        if r.is_ok() {
            return Err("esperado erro: mesmo modelo com caixa/espaços diferentes".to_string());
        }
        Ok(())
    }

    #[test]
    fn estado_editado_a_mao_nao_fecha() -> Result<(), String> {
        let mut c = Contraditorio::default();
        c.registrar(Papel::Juiz, "modelo-a", &[])?;
        c.registrar(Papel::Adversario, "modelo-b", &[])?;
        c.rodadas[1].modelo = " MODELO-A".into();
        if c.fechado() {
            return Err("mesmo modelo nos dois papéis não pode fechar".into());
        }
        Ok(())
    }

    #[test]
    fn rodada_sem_objecoes_conta() -> Result<(), String> {
        let mut c = Contraditorio::default();
        c.registrar(Papel::Juiz, "gpt-6", &[])?;
        c.registrar(Papel::Adversario, "gpt-5", &[])?;
        if !c.fechado() {
            return Err(format!(
                "esperado fechado(); falta(): {}",
                c.falta().join(" | ")
            ));
        }
        Ok(())
    }

    #[test]
    fn divergencia_sem_resposta_mantem_aberto() -> Result<(), String> {
        let mut c = Contraditorio::default();
        let ids = c.registrar(Papel::Juiz, "gpt-6", &[obj("alvo", "objeção do juiz")])?;
        if ids.len() != 1 || ids[0] != "d1" {
            return Err(format!("ids inesperados: {:?}", ids));
        }
        c.registrar(Papel::Adversario, "gpt-5", &[])?;
        if c.fechado() {
            return Err("não deveria fechar com divergência sem resposta".to_string());
        }
        let faltas = c.falta().join(" | ");
        if !faltas.contains("d1") {
            return Err(format!("falta() sem d1: {}", faltas));
        }
        Ok(())
    }

    #[test]
    fn resposta_curta_e_erro() -> Result<(), String> {
        let mut c = Contraditorio::default();
        c.registrar(
            Papel::Juiz,
            "modelo-a",
            &[obj("alvo-1", "objeção fundamentada ao juiz")],
        )?;
        if c.responder("d1", true, "curto", "modelo-b").is_ok() {
            return Err("esperava erro: texto menor que 20 caracteres".to_string());
        }
        assert_eq!(
            c.divergencias.len(),
            1,
            "nenhuma resposta deveria ter sido gravada"
        );
        Ok(())
    }

    #[test]
    fn quem_objetou_nao_rebate() -> Result<(), String> {
        let mut c = Contraditorio::default();
        c.registrar(
            Papel::Juiz,
            "modelo-a",
            &[obj("tese-x", "objeção válida e fundamentada")],
        )?;
        if c.responder(
            "d1",
            false,
            "texto de trinta ou mais caracteres para rebater",
            "modelo-a",
        )
        .is_ok()
        {
            return Err("esperava erro: quem objetou não pode rebater".to_string());
        }
        c.responder(
            "d1",
            true,
            "objeção acolhida e respondida ao juiz agora",
            "modelo-a",
        )?;
        assert_eq!(
            c.divergencias[0].resposta.as_ref().map(|r| r.acolhida),
            Some(true),
            "acolhida gravada"
        );
        Ok(())
    }

    #[test]
    fn fechado_com_tudo_respondido() -> Result<(), String> {
        let mut c = Contraditorio::default();
        let ids = c.registrar(
            Papel::Juiz,
            "modelo-a",
            &[
                obj("a1", "objeção um qualquer"),
                obj("a2", "objeção dois quaisquer"),
            ],
        )?;
        assert_eq!(
            ids,
            vec!["d1".to_string(), "d2".to_string()],
            "ids sequenciais"
        );
        c.registrar(
            Papel::Adversario,
            "modelo-b",
            &[obj("a1", "réplica registrada pelo adversário")],
        )?;
        c.responder(
            "d1",
            true,
            "resposta longa suficiente do modelo-c aqui 1",
            "modelo-c",
        )?;
        c.responder(
            "d2",
            false,
            "resposta longa suficiente do modelo-c aqui 2",
            "modelo-c",
        )?;
        c.responder(
            "d3",
            false,
            "resposta longa suficiente do modelo-c aqui 3",
            "modelo-c",
        )?;
        assert!(c.fechado(), "contraditório deveria estar fechado");
        Ok(())
    }

    #[test]
    fn serde_ida_e_volta() -> Result<(), String> {
        let mut c = Contraditorio::default();
        c.registrar(
            Papel::Juiz,
            "modelo-a",
            &[obj("alvo-1", "objeção de exemplo para serde")],
        )?;
        c.registrar(
            Papel::Adversario,
            "modelo-b",
            &[obj("alvo-2", "réplica registrada para serde")],
        )?;
        c.responder(
            "d1",
            true,
            "resposta escrita para teste de serialização",
            "modelo-c",
        )?;
        let bruto = serde_json::to_string(&c).map_err(|e| e.to_string())?;
        let volta: Contraditorio = serde_json::from_str(&bruto).map_err(|e| e.to_string())?;
        assert_eq!(volta, c, "ida e volta devem ser idênticas");
        Ok(())
    }
}
