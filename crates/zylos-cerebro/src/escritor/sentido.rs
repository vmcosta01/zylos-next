//! O fato que não é cópia da fonte passa por um segundo modelo antes de entrar (F89.13).

pub use zylos_verification::sentido::Juizo;
use zylos_verification::sentido::{e_copia, pedido, Par};

use super::*;

/// Letras da fonte que vão com o trecho, de cada lado: a ressalva costuma estar na frase vizinha.
const EM_VOLTA: usize = 300;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Conferencia {
    /// Um por frase do pedido, na ordem.
    pub juizos: Vec<Juizo>,
    pub custo_usd: f64,
}

/// Diz se cada fato é o que a fonte diz. De preferência, outro modelo que não o [`Redator`].
#[async_trait]
pub trait Conferente: Send + Sync {
    fn custo_maximo(&self, pedido: &str) -> f64;
    async fn conferir(&self, pedido: &str, frases: usize) -> Result<Conferencia, Falha>;
}

/// O que sobrou depois da conferência.
pub(super) enum Conferidas {
    Provadas(Vec<Proposta>),
    NoTeto,
    Falhou(String),
}

impl Escritor {
    pub(super) async fn conferir_sentido(
        &self,
        conferente: &dyn Conferente,
        fonte: &Fonte,
        mut provadas: Vec<Proposta>,
        teto_usd: f64,
        hoje: &str,
    ) -> Result<Conferidas, Erro> {
        let texto = numa_linha(&fonte.texto);
        let pares: Vec<Par> = provadas
            .iter()
            .filter(|p| !e_copia(&p.fato, &texto))
            .map(|p| Par {
                pergunta: None,
                dito: p.fato.clone(),
                fonte: em_volta(&texto, &p.trecho).to_string(),
            })
            .collect();
        if pares.is_empty() {
            return Ok(Conferidas::Provadas(provadas));
        }
        let pedido = pedido(&pares);
        let maximo = conferente.custo_maximo(&pedido).max(0.0);
        if !self.reservar(hoje, maximo, teto_usd)? {
            return Ok(Conferidas::NoTeto);
        }
        let r = conferente.conferir(&pedido, pares.len()).await;
        let custo = match &r {
            Ok(c) => c.custo_usd,
            Err(f) => f.custo_usd,
        };
        self.acertar(hoje, custo.max(0.0) - maximo)?;
        Ok(match r {
            Err(f) => Conferidas::Falhou(f.motivo),
            Ok(c) if c.juizos.len() != pares.len() => {
                Conferidas::Falhou("a conferência não julgou todos os fatos".into())
            }
            Ok(c) => {
                let mut juizos = c.juizos.into_iter();
                provadas
                    .retain(|p| e_copia(&p.fato, &texto) || juizos.next() == Some(Juizo::Confirma));
                Conferidas::Provadas(provadas)
            }
        })
    }
}

/// `trecho` com um pedaço do que vem antes e depois dele em `texto`.
fn em_volta<'a>(texto: &'a str, trecho: &str) -> &'a str {
    let Some(i) = texto.find(trecho) else {
        return texto;
    };
    let fim = i + trecho.len();
    let antes = texto[..i].char_indices().rev().take(EM_VOLTA).last();
    let depois = texto[fim..].char_indices().nth(EM_VOLTA);
    &texto[antes.map_or(i, |(a, _)| a)..depois.map_or(texto.len(), |(d, _)| fim + d)]
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn leva_a_frase_vizinha() {
        assert_eq!(
            em_volta("não é. sim, é. fim", "sim, é."),
            "não é. sim, é. fim"
        );
        let longo = format!("{}meio{}", "é".repeat(500), "ã".repeat(500));
        let v = em_volta(&longo, "meio");
        assert_eq!(v.chars().count(), 2 * EM_VOLTA + 4);
        assert_eq!(em_volta("meio", "meio"), "meio");
    }
}
