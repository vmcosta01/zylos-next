//! Nenhuma norma do caso esquecida (F82.6): toda norma levantada na análise é citada na peça ou
//! recebe um motivo para não se aplicar.

use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::extrair::Tipo;
use crate::normas::{normalizar_artigo, sem_acento};
use crate::verificar::{verificar, Acervo};

/// Menor motivo aceito para afastar uma norma, em caracteres.
const MOTIVO_MINIMO: usize = 15;

/// Uma norma levantada na análise.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Norma {
    pub citacao: String,
    /// Por que ela não se aplica ao caso, quando não vai para a peça.
    #[serde(default)]
    pub nao_se_aplica: Option<String>,
}

impl Norma {
    fn afastada(&self) -> bool {
        self.nao_se_aplica
            .as_deref()
            .is_some_and(|m| m.trim().chars().count() >= MOTIVO_MINIMO)
    }
}

/// (chave, citação) de cada norma do texto. A chave é a mesma para grafias diferentes
/// ("art. 186 do Código Civil" e "artigo 186 do CC").
fn chaves(texto: &str, acervo: &Acervo) -> Vec<(String, String)> {
    verificar(texto, acervo)
        .itens
        .into_iter()
        .filter_map(|i| {
            let norma = i.citacao.norma.as_deref().map(sem_acento);
            let norma = norma.unwrap_or_default();
            let numero = i.citacao.artigo.as_deref().unwrap_or_default();
            let chave = match i.citacao.tipo {
                Tipo::Generica => return None,
                Tipo::Artigo => format!(
                    "{}#{}",
                    i.norma_id.unwrap_or(norma),
                    normalizar_artigo(numero)
                ),
                Tipo::Sumula if i.citacao.vinculante => format!("sumula#v#{numero}"),
                Tipo::Sumula => format!("sumula#{norma}#{numero}"),
            };
            Some((chave, i.citacao.texto))
        })
        .collect()
}

/// Põe a norma na lista (uma vez só) e devolve o lugar dela.
fn posicao(lista: &mut Vec<Norma>, citacao: &str, acervo: &Acervo) -> Result<usize, String> {
    let achadas = chaves(citacao, acervo);
    let [(chave, _)] = achadas.as_slice() else {
        return Err(
            "cite uma norma por vez, com artigo e norma, como \"art. 186 do Código Civil\"".into(),
        );
    };
    let existente = lista
        .iter()
        .position(|n| chaves(&n.citacao, acervo).iter().any(|(c, _)| c == chave));
    Ok(existente.unwrap_or_else(|| {
        lista.push(Norma {
            citacao: citacao.trim().into(),
            nao_se_aplica: None,
        });
        lista.len() - 1
    }))
}

/// Registra uma norma levantada na análise.
pub fn levantar(lista: &mut Vec<Norma>, citacao: &str, acervo: &Acervo) -> Result<(), String> {
    posicao(lista, citacao, acervo).map(|_| ())
}

/// Registra por que uma norma levantada não se aplica ao caso.
pub fn afastar(
    lista: &mut Vec<Norma>,
    citacao: &str,
    motivo: &str,
    acervo: &Acervo,
) -> Result<(), String> {
    let motivo = motivo.trim();
    if motivo.chars().count() < MOTIVO_MINIMO {
        return Err("diga por que a norma não se aplica ao caso".into());
    }
    let i = posicao(lista, citacao, acervo)?;
    if let Some(n) = lista.get_mut(i) {
        n.nao_se_aplica = Some(motivo.into());
    }
    Ok(())
}

/// As normas levantadas (na lista ou citadas nos textos da análise) que a peça não cita e que
/// não têm motivo para não se aplicar.
pub fn esquecidas(lista: &[Norma], analise: &[&str], peca: &str, acervo: &Acervo) -> Vec<String> {
    let mut resolvidas: HashSet<String> =
        chaves(peca, acervo).into_iter().map(|(c, _)| c).collect();
    let mut levantadas = Vec::new();
    for n in lista {
        let achadas = chaves(&n.citacao, acervo);
        if n.afastada() {
            resolvidas.extend(achadas.into_iter().map(|(c, _)| c));
        } else if achadas.is_empty() {
            // Item mexido à mão que não dá para ler: não some calado.
            levantadas.push((n.citacao.clone(), n.citacao.clone()));
        } else {
            levantadas.extend(achadas);
        }
    }
    levantadas.extend(analise.iter().flat_map(|t| chaves(t, acervo)));
    let mut vistas = HashSet::new();
    levantadas
        .into_iter()
        .filter(|(c, _)| !resolvidas.contains(c) && vistas.insert(c.clone()))
        .map(|(_, texto)| texto)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CITACAO: &str = "art. 186 do Código Civil";

    fn acervo() -> Acervo {
        Acervo::de_memoria(vec![("codigo-civil", vec![("186", "texto")])])
    }

    #[test]
    fn norma_fora_da_peca_aparece_venha_da_lista_ou_da_analise() {
        let a = acervo();
        let mut lista = Vec::new();
        assert!(levantar(&mut lista, CITACAO, &a).is_ok());
        assert!(levantar(&mut lista, "artigo 186 do CC", &a).is_ok());
        assert_eq!(lista.len(), 1);
        assert_eq!(esquecidas(&lista, &[], "sem norma", &a), [CITACAO]);
        // Apagada da lista, a análise ainda a cita.
        assert_eq!(esquecidas(&[], &[CITACAO], "sem norma", &a), [CITACAO]);
        // Nos dois lugares, aparece uma vez só.
        assert_eq!(esquecidas(&lista, &[CITACAO], "sem norma", &a), [CITACAO]);
    }

    #[test]
    fn outra_grafia_conta_como_usada_e_artigo_vizinho_nao() {
        let a = acervo();
        assert!(esquecidas(&[], &[CITACAO], "Pelo artigo 186 do CC, há dano.", &a).is_empty());
        let vizinho = "Pelo art. 187 do Código Civil, há dano.";
        assert_eq!(esquecidas(&[], &[CITACAO], vizinho, &a), [CITACAO]);
    }

    #[test]
    fn motivo_afasta_a_norma_e_motivo_vazio_nao() {
        let a = acervo();
        let mut lista = Vec::new();
        assert!(afastar(&mut lista, CITACAO, "não", &a).is_err());
        assert!(lista.is_empty());
        let motivo = "a responsabilidade aqui é contratual";
        assert!(afastar(&mut lista, CITACAO, motivo, &a).is_ok());
        assert!(esquecidas(&lista, &[CITACAO], "sem norma", &a).is_empty());
    }

    #[test]
    fn citacao_ilegivel_e_recusada_e_nao_some_da_lista() {
        let a = acervo();
        let mut lista = Vec::new();
        assert!(levantar(&mut lista, "a lei civil", &a).is_err());
        assert!(levantar(&mut lista, "arts. 186 e 187 do Código Civil", &a).is_err());
        lista.push(Norma {
            citacao: "a lei civil".into(),
            nao_se_aplica: None,
        });
        assert_eq!(esquecidas(&lista, &[], "peça", &a), ["a lei civil"]);
    }

    #[test]
    fn funciona_sem_acervo() {
        let vazio = Acervo::de_memoria(Vec::new());
        assert!(esquecidas(&[], &[CITACAO], "Pelo artigo 186 do CC.", &vazio).is_empty());
        assert_eq!(esquecidas(&[], &[CITACAO], "nada", &vazio), [CITACAO]);
    }
}
