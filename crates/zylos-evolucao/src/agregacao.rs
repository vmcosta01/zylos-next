//! F71.22, F71.23, F71.26: agrega reflexões em fatias, junta os parciais e resgata as raras e contraditórias.

use std::collections::BTreeSet;

use async_trait::async_trait;
use futures::stream::{self, StreamExt};

/// Cópias de cada reflexão antes de fatiar (71.23).
pub const COPIAS: usize = 2;
/// Fatias agregadas ao mesmo tempo.
pub const CONCORRENCIA: usize = 4;

/// Fase de uma chamada ao curador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fase {
    /// Agrega uma fatia de reflexões.
    Lote,
    /// Junta os parciais das fatias.
    Juncao,
    /// Resgata reflexões que se perderam.
    Resgate,
}

/// Curador que junta textos num só.
#[async_trait]
pub trait Curador: Send + Sync {
    /// Junta os textos num só. `Err` = modelo fora.
    async fn agregar(&self, fase: Fase, itens: &[String]) -> Result<String, String>;
}

/// Resultado da agregação.
#[derive(Debug, Clone, PartialEq)]
pub struct Agregado {
    /// Texto final agregado.
    pub texto: String,
    /// Quantidade de chamadas feitas ao curador.
    pub chamadas: u32,
    /// Quantidade de fatias usadas.
    pub fatias: usize,
    /// Reflexões resgatadas.
    pub resgatadas: Vec<String>,
}

/// Quantidade de fatias: piso da raiz de `n`, mínimo 1; `0` vira `0`.
pub fn quantas_fatias(n: usize) -> usize {
    n.isqrt()
}

/// Duplica cada item `copias` vezes e embaralha com splitmix64.
pub fn duplicar_e_embaralhar(itens: &[String], copias: usize, semente: u64) -> Vec<String> {
    let mut vetor: Vec<String> = (0..copias).flat_map(|_| itens.iter().cloned()).collect();
    let mut estado = semente;
    let mut i = vetor.len();
    while i > 1 {
        i -= 1;
        estado = estado.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = estado;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        let j = (z as usize) % (i + 1);
        vetor.swap(i, j);
    }
    vetor
}

/// Palavras de negação.
const NEGACAO: [&str; 5] = ["não", "nunca", "evite", "sem", "jamais"];

fn palavras(texto: &str) -> BTreeSet<String> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .map(str::to_lowercase)
        .collect()
}

/// Palavras com 4 letras ou mais, fora as de negação.
pub(crate) fn significativas(texto: &str) -> BTreeSet<String> {
    palavras(texto)
        .into_iter()
        .filter(|p| p.chars().count() >= 4 && !NEGACAO.contains(&p.as_str()))
        .collect()
}

fn tem_negacao(texto: &str) -> bool {
    let p = palavras(texto);
    NEGACAO.iter().any(|n| p.contains(*n))
}

/// Metade ou mais das palavras em comum (Jaccard). Sem palavra significativa não há parecença.
fn parecidas(a: &BTreeSet<String>, b: &BTreeSet<String>) -> bool {
    let comuns = a.intersection(b).count();
    comuns > 0 && comuns * 2 >= a.union(b).count()
}

/// Reflexões raras: as que ficam sozinhas quando alguma outra se repete 3 vezes ou mais.
pub fn raras(reflexoes: &[String]) -> Vec<String> {
    // (palavras do primeiro membro, texto dele, quantos membros)
    let mut grupos: Vec<(BTreeSet<String>, &String, usize)> = Vec::new();
    for r in reflexoes {
        let p = significativas(r);
        match grupos.iter_mut().find(|(g, _, _)| parecidas(g, &p)) {
            Some((_, _, n)) => *n += 1,
            None => grupos.push((p, r, 1)),
        }
    }
    if !grupos.iter().any(|(_, _, n)| *n >= 3) {
        return Vec::new();
    }
    grupos
        .into_iter()
        .filter(|(_, _, n)| *n == 1)
        .map(|(_, r, _)| r.clone())
        .collect()
}

/// Pares contraditórios: Jaccard >= 0,5 sem negação e só um lado nega.
pub fn contraditorias(reflexoes: &[String]) -> Vec<(String, String)> {
    let vistas: Vec<_> = reflexoes
        .iter()
        .map(|r| (r, significativas(r), tem_negacao(r)))
        .collect();
    let mut pares = Vec::new();
    for (i, (a, pa, na)) in vistas.iter().enumerate() {
        for (b, pb, nb) in &vistas[i + 1..] {
            if na != nb && parecidas(pa, pb) {
                pares.push(((*a).clone(), (*b).clone()));
            }
        }
    }
    pares
}

/// Raras e contraditórias que o texto agregado perdeu: menos da metade das palavras aparece.
fn perdidas(reflexoes: &[String], texto: &str) -> Vec<String> {
    let mut casos = raras(reflexoes);
    casos.extend(
        contraditorias(reflexoes)
            .into_iter()
            .flat_map(|(a, b)| [a, b]),
    );
    let no_texto = palavras(texto);
    let mut vistos = BTreeSet::new();
    casos.retain(|r| {
        let p = significativas(r);
        p.intersection(&no_texto).count() * 2 < p.len() && vistos.insert(r.clone())
    });
    casos
}

/// Agrega reflexões em fatias, junta os parciais e resgata as que se perderam.
pub async fn agregar(
    curador: &dyn Curador,
    reflexoes: &[String],
    fatias: Option<usize>,
    semente: u64,
) -> Result<Agregado, String> {
    if reflexoes.is_empty() {
        return Ok(Agregado {
            texto: String::new(),
            chamadas: 0,
            fatias: 0,
            resgatadas: Vec::new(),
        });
    }
    let n = reflexoes.len();
    let k = fatias.unwrap_or_else(|| quantas_fatias(n)).clamp(1, n);
    let embaralhadas = duplicar_e_embaralhar(reflexoes, COPIAS, semente);
    let lotes: Vec<Vec<String>> = embaralhadas
        .chunks(embaralhadas.len().div_ceil(k))
        .map(|c| {
            // As cópias que caíram na mesma fatia entram uma vez.
            let mut vistos = BTreeSet::new();
            c.iter().filter(|r| vistos.insert(*r)).cloned().collect()
        })
        .collect();
    let k = lotes.len();
    let por_lote = &lotes;
    let respostas: Vec<Result<String, String>> = stream::iter(0..k)
        .map(move |i| curador.agregar(Fase::Lote, &por_lote[i]))
        .buffered(CONCORRENCIA)
        .collect()
        .await;
    let mut chamadas = k as u32;
    if respostas.iter().all(Result::is_err) {
        let erro = respostas
            .into_iter()
            .find_map(Result::err)
            .unwrap_or_default();
        return Err(format!("nenhuma fatia foi agregada: {erro}"));
    }
    // Fatia que falhou segue crua para a junção: nada se perde.
    let parciais: Vec<String> = respostas
        .into_iter()
        .zip(&lotes)
        .map(|(r, itens)| r.unwrap_or_else(|_| itens.join("\n")))
        .collect();
    let mut texto = match parciais.as_slice() {
        [unico] => unico.clone(),
        varios => {
            chamadas += 1;
            curador.agregar(Fase::Juncao, varios).await?
        }
    };
    let resgatadas = perdidas(reflexoes, &texto);
    if !resgatadas.is_empty() {
        chamadas += 1;
        let itens: Vec<String> = std::iter::once(texto.clone())
            .chain(resgatadas.iter().cloned())
            .collect();
        texto = match curador.agregar(Fase::Resgate, &itens).await {
            Ok(t) => t,
            Err(_) => itens.join("\n- "),
        };
    }
    Ok(Agregado {
        texto,
        chamadas,
        fatias: k,
        resgatadas,
    })
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::sync::Mutex;

    struct Falso {
        registro: Mutex<Vec<(Fase, Vec<String>)>>,
    }

    impl Falso {
        fn novo() -> Self {
            Self {
                registro: Mutex::new(Vec::new()),
            }
        }
    }

    #[async_trait]
    impl Curador for Falso {
        async fn agregar(&self, fase: Fase, itens: &[String]) -> Result<String, String> {
            self.registro.lock().unwrap().push((fase, itens.to_vec()));
            match fase {
                Fase::Lote => Ok(itens.join(" | ")),
                Fase::Juncao => Ok(itens.join(" || ")),
                Fase::Resgate => Ok(itens.join(" ++ ")),
            }
        }
    }

    fn textos(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("reflexao numero {}", i)).collect()
    }

    #[test]
    fn quantas_fatias_piso_raiz() {
        assert_eq!(quantas_fatias(0), 0);
        assert_eq!(quantas_fatias(1), 1);
        assert_eq!(quantas_fatias(3), 1);
        assert_eq!(quantas_fatias(4), 2);
        assert_eq!(quantas_fatias(99), 9);
        assert_eq!(quantas_fatias(100), 10);
    }

    #[test]
    fn duplicar_e_embaralhar_mesma_semente() {
        let itens = vec!["a".to_string(), "b".to_string(), "c".to_string()];
        let um = duplicar_e_embaralhar(&itens, 2, 42);
        let dois = duplicar_e_embaralhar(&itens, 2, 42);
        assert_eq!(um, dois);
        assert_eq!(um.len(), 6);
        assert_eq!(um.iter().filter(|x| x.as_str() == "a").count(), 2);
        assert_eq!(um.iter().filter(|x| x.as_str() == "b").count(), 2);
        assert_eq!(um.iter().filter(|x| x.as_str() == "c").count(), 2);
    }

    #[test]
    fn raras_detecta_unica() {
        let reflexoes = vec![
            "o trabalho em equipe melhora o resultado".to_string(),
            "o trabalho em equipe melhora o resultado".to_string(),
            "o trabalho em equipe melhora o resultado".to_string(),
            "o gato preto dorme no telhado".to_string(),
        ];
        assert_eq!(
            raras(&reflexoes),
            vec!["o gato preto dorme no telhado".to_string()]
        );
    }

    #[test]
    fn raras_sem_grupo_grande() {
        let reflexoes = vec![
            "o trabalho em equipe melhora o resultado".to_string(),
            "o gato preto dorme no telhado".to_string(),
        ];
        assert!(raras(&reflexoes).is_empty());
    }

    #[test]
    fn contraditorias_detecta_par() {
        let reflexoes = vec![
            "sempre pratique exercicios fisicos diarios".to_string(),
            "nunca pratique exercicios fisicos diarios".to_string(),
        ];
        assert_eq!(
            contraditorias(&reflexoes),
            vec![(
                "sempre pratique exercicios fisicos diarios".to_string(),
                "nunca pratique exercicios fisicos diarios".to_string()
            )]
        );
    }

    #[test]
    fn contraditorias_sem_negacao() {
        let reflexoes = vec![
            "sempre pratique exercicios fisicos diarios".to_string(),
            "pratique exercicios fisicos diarios sempre".to_string(),
        ];
        assert!(contraditorias(&reflexoes).is_empty());
    }

    #[tokio::test]
    async fn agregar_vazio_sem_chamada() {
        let falso = Falso::novo();
        let resultado = agregar(&falso, &[], None, 1).await.unwrap();
        assert_eq!(resultado.texto, "");
        assert_eq!(resultado.chamadas, 0);
        assert_eq!(resultado.fatias, 0);
        assert!(resultado.resgatadas.is_empty());
    }

    #[tokio::test]
    async fn agregar_100_faz_11_chamadas() {
        let falso = Falso::novo();
        let reflexoes = textos(100);
        let resultado = agregar(&falso, &reflexoes, None, 7).await.unwrap();
        assert_eq!(resultado.fatias, 10);
        assert_eq!(resultado.chamadas, 11);
        assert_eq!(falso.registro.lock().unwrap().len(), 11);
    }

    #[tokio::test]
    async fn agregar_uma_fatia_sem_juncao() {
        let falso = Falso::novo();
        let reflexoes = textos(3);
        let resultado = agregar(&falso, &reflexoes, Some(1), 3).await.unwrap();
        assert_eq!(resultado.fatias, 1);
        assert_eq!(resultado.chamadas, 1);
    }

    #[tokio::test]
    async fn agregar_fatias_limitadas() {
        let falso = Falso::novo();
        let reflexoes = textos(3);
        let resultado = agregar(&falso, &reflexoes, Some(99), 3).await.unwrap();
        assert_eq!(resultado.fatias, 3);
    }

    #[tokio::test]
    async fn agregar_resgata_rara_perdida() {
        struct CuradorQuePerdeRara;
        #[async_trait]
        impl Curador for CuradorQuePerdeRara {
            async fn agregar(&self, fase: Fase, itens: &[String]) -> Result<String, String> {
                match fase {
                    Fase::Lote => Ok(itens.join(" | ")),
                    Fase::Juncao => Ok("resumo sem a rara".to_string()),
                    Fase::Resgate => Ok(format!("resgatado: {}", itens.join(" ++ "))),
                }
            }
        }
        let reflexoes = vec![
            "o trabalho em equipe melhora o resultado".to_string(),
            "o trabalho em equipe melhora o resultado".to_string(),
            "o trabalho em equipe melhora o resultado".to_string(),
            "o gato preto dorme no telhado".to_string(),
        ];
        let resultado = agregar(&CuradorQuePerdeRara, &reflexoes, Some(2), 5)
            .await
            .unwrap();
        assert!(resultado.texto.contains("o gato preto dorme no telhado"));
        assert_eq!(
            resultado.resgatadas,
            vec!["o gato preto dorme no telhado".to_string()]
        );
    }
}
