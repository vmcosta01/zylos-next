//! Núcleo do decisor do zylos-next.
//!
//! Um decisor não escreve texto livre: recebe um [`Caso`] com opções fixas e
//! devolve uma [`Distribuicao`] de probabilidades sobre essas opções.
//! Neste passo só existem os tipos e a trait; ainda não há rede.

use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::OnceLock;
use std::time::{SystemTime, UNIX_EPOCH};

pub mod chat;
pub mod especialistas;
pub mod exemplos;
pub mod exemplos_textos;
pub mod portao;
pub mod previsao;
pub mod registro;
pub mod sombra;

/// Máximo de caracteres aceitos no campo `estado` de um [`Caso`].
pub const LIMITE_ESTADO: usize = 8000;

/// Ponto de decisão do sistema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ponto {
    /// Roteador de mensagens.
    Roteador,
    /// Juiz de qualidade.
    Juiz,
    /// Injeção de contexto.
    Injecao,
    /// Triagem de mensagens.
    TriagemMensagens,
    /// Triagem de pull requests.
    TriagemPrs,
    /// Avaliação de risco de comando.
    RiscoComando,
}

impl Ponto {
    /// Rótulo legível do ponto.
    pub fn rotulo(&self) -> &'static str {
        match self {
            Self::Roteador => "roteador",
            Self::Juiz => "juiz",
            Self::Injecao => "injecao",
            Self::TriagemMensagens => "triagem_mensagens",
            Self::TriagemPrs => "triagem_prs",
            Self::RiscoComando => "risco_comando",
        }
    }

    /// Indica se o decisor pode decidir sozinho neste ponto.
    ///
    /// `false` para Juiz, Injecao e RiscoComando: ali o decisor só soma
    /// opinião, nunca decide sozinho.
    pub fn pode_mandar(&self) -> bool {
        !matches!(self, Self::Juiz | Self::Injecao | Self::RiscoComando)
    }
}

/// Id de um caso novo: o ponto, a partida do programa e um número.
///
/// A partida entra porque o número recomeça a cada vez que o programa sobe, e o desfecho é
/// ligado ao caso só pelo id.
pub fn novo_id(ponto: Ponto) -> String {
    static PARTIDA: OnceLock<u128> = OnceLock::new();
    static NUMERO: AtomicU64 = AtomicU64::new(0);
    let partida = PARTIDA.get_or_init(|| {
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_micros())
            .unwrap_or(0)
    });
    let numero = NUMERO.fetch_add(1, Ordering::Relaxed);
    format!("{}-{partida:x}-{numero}", ponto.rotulo())
}

/// Uma opção fixa oferecida a um [`Caso`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opcao {
    /// Identificador único da opção.
    pub id: String,
    /// Descrição legível da opção.
    pub descricao: String,
}

/// Um caso de decisão: um ponto, um estado e as opções fixas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Caso {
    /// Identificador do caso.
    pub id: String,
    /// Ponto de decisão.
    pub ponto: Ponto,
    /// Estado textual apresentado ao decisor.
    pub estado: String,
    /// Opções fixas entre as quais o decisor escolhe.
    pub opcoes: Vec<Opcao>,
}

impl Caso {
    /// Valida o caso: pelo menos 2 opções, ids não vazios e sem repetir,
    /// e estado com no máximo [`LIMITE_ESTADO`] caracteres.
    pub fn validar(&self) -> Result<(), ErroDecisor> {
        if self.opcoes.len() < 2 {
            return Err(ErroDecisor::CasoInvalido(format!(
                "pelo menos 2 opções são necessárias, recebido {}",
                self.opcoes.len()
            )));
        }
        let mut vistos: Vec<&str> = Vec::with_capacity(self.opcoes.len());
        for opcao in &self.opcoes {
            if opcao.id.is_empty() {
                return Err(ErroDecisor::CasoInvalido(
                    "id de opção não pode ser vazio".to_string(),
                ));
            }
            if vistos.contains(&opcao.id.as_str()) {
                return Err(ErroDecisor::CasoInvalido(format!(
                    "id de opção repetido: {}",
                    opcao.id
                )));
            }
            vistos.push(opcao.id.as_str());
        }
        if self.estado.chars().count() > LIMITE_ESTADO {
            return Err(ErroDecisor::CasoInvalido(format!(
                "estado excede {} caracteres",
                LIMITE_ESTADO
            )));
        }
        Ok(())
    }
}

/// Distribuição de probabilidades sobre as opções de um [`Caso`].
///
/// Invariante: as entradas estão na ordem das opções do caso e as
/// probabilidades somam 1.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Distribuicao(Vec<(String, f64)>);

impl Distribuicao {
    /// Constrói uma distribuição a partir de pares `(id, probabilidade)`.
    ///
    /// Rejeita NaN, infinito, valores negativos, ids fora das opções e
    /// soma zero. Opções ausentes valem 0. Normaliza para somar 1 e
    /// guarda na ordem de `opcoes`.
    pub fn nova(pares: Vec<(String, f64)>, opcoes: &[Opcao]) -> Result<Self, ErroDecisor> {
        let mut soma = 0.0_f64;
        let mut vistos: Vec<&str> = Vec::with_capacity(pares.len());
        for (id, prob) in &pares {
            if vistos.contains(&id.as_str()) {
                return Err(ErroDecisor::RespostaInvalida(format!(
                    "id de opção repetido: {id}"
                )));
            }
            vistos.push(id.as_str());
            if prob.is_nan() {
                return Err(ErroDecisor::RespostaInvalida(format!(
                    "probabilidade NaN para a opção {id}"
                )));
            }
            if prob.is_infinite() {
                return Err(ErroDecisor::RespostaInvalida(format!(
                    "probabilidade infinita para a opção {id}"
                )));
            }
            if *prob < 0.0 {
                return Err(ErroDecisor::RespostaInvalida(format!(
                    "probabilidade negativa para a opção {id}: {prob}"
                )));
            }
            if !opcoes.iter().any(|opcao| opcao.id == *id) {
                return Err(ErroDecisor::RespostaInvalida(format!(
                    "opção desconhecida: {id}"
                )));
            }
            soma += *prob;
        }
        if soma == 0.0 {
            return Err(ErroDecisor::RespostaInvalida(
                "soma das probabilidades é zero".to_string(),
            ));
        }
        let mut normalizada = Vec::with_capacity(opcoes.len());
        for opcao in opcoes {
            let prob = pares
                .iter()
                .find(|(id, _)| id == &opcao.id)
                .map(|(_, p)| *p)
                .unwrap_or(0.0);
            normalizada.push((opcao.id.clone(), prob / soma));
        }
        Ok(Self(normalizada))
    }

    /// Id da opção com maior probabilidade; em empate, a primeira.
    pub fn escolha(&self) -> &str {
        let mut melhor: Option<&(String, f64)> = None;
        for entrada in &self.0 {
            match melhor {
                None => melhor = Some(entrada),
                Some(atual) if entrada.1 > atual.1 => melhor = Some(entrada),
                _ => {}
            }
        }
        match melhor {
            Some((id, _)) => id.as_str(),
            None => "",
        }
    }

    /// Probabilidade de uma opção; 0 se o id não estiver presente.
    pub fn prob(&self, id: &str) -> f64 {
        self.0
            .iter()
            .find(|(opcao_id, _)| opcao_id == id)
            .map(|(_, prob)| *prob)
            .unwrap_or(0.0)
    }

    /// Pares `(id, probabilidade)` na ordem das opções.
    pub fn pares(&self) -> &[(String, f64)] {
        &self.0
    }
}

/// Erros do decisor.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ErroDecisor {
    /// O caso é inválido.
    CasoInvalido(String),
    /// A resposta do decisor é inválida.
    RespostaInvalida(String),
    /// O decisor está indisponível.
    Indisponivel(String),
}

impl fmt::Display for ErroDecisor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CasoInvalido(msg) => write!(f, "caso inválido: {msg}"),
            Self::RespostaInvalida(msg) => write!(f, "resposta inválida: {msg}"),
            Self::Indisponivel(msg) => write!(f, "decisor indisponível: {msg}"),
        }
    }
}

impl std::error::Error for ErroDecisor {}

/// Um decisor: escolhe entre opções fixas e devolve probabilidades.
#[async_trait]
pub trait Decisor: Send + Sync {
    /// Nome do decisor.
    fn nome(&self) -> &str;

    /// Decide o caso, devolvendo uma distribuição sobre suas opções.
    async fn decidir(&self, caso: &Caso) -> Result<Distribuicao, ErroDecisor>;
}

/// Modo de operação do decisor.
///
/// Ainda não existe modo "manda": trocar uma regra só depois do portão
/// (77.4).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modo {
    /// Desligado.
    #[default]
    Desligado,
    /// Sombra: registra o que decidiria, sem aplicar.
    Sombra,
}

impl Modo {
    /// Converte texto em modo, sem diferenciar maiúsculas.
    ///
    /// Aceita "desligado", "off" e "0" para [`Modo::Desligado`], e
    /// "sombra" para [`Modo::Sombra`].
    pub fn de_texto(texto: &str) -> Option<Self> {
        match texto.to_ascii_lowercase().as_str() {
            "desligado" | "off" | "0" => Some(Self::Desligado),
            "sombra" => Some(Self::Sombra),
            _ => None,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn id_novo_nunca_repete() {
        let (a, b) = (novo_id(Ponto::Juiz), novo_id(Ponto::Juiz));
        assert!(a.starts_with("juiz-"));
        assert_ne!(a, b);
    }
}
