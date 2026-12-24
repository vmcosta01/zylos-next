//! F71 — Amostra estratificada de rastros de execução para o mantenedor da wiki.
//!
//! Ideia: poucos rastros, estratificados por grupo, falhos primeiro, cada log com teto.

use std::collections::BTreeSet;

/// Rastros por iteração.
pub const MAX_RASTROS: usize = MAX_FALHOS + MAX_APROVADOS;
/// Falhos por iteração.
pub const MAX_FALHOS: usize = 5;
/// Aprovados por iteração.
pub const MAX_APROVADOS: usize = 3;
/// Caracteres de cada log.
pub const MAX_LOG: usize = 15_000;

/// O rastro de uma execução.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rastro {
    /// Identificador da execução.
    pub id: String,
    /// Estrato (o tipo de falha ou de tarefa).
    pub grupo: String,
    /// Deu certo?
    pub passou: bool,
    /// O log.
    pub log: String,
}

/// Até 5 falhos e 3 aprovados, os mais novos primeiro (a entrada vem do mais velho ao mais
/// novo), em rodízio entre os grupos e com o log cortado.
pub fn amostrar(rastros: &[Rastro]) -> Vec<Rastro> {
    let mut vistos = BTreeSet::new();
    let unicos: Vec<&Rastro> = rastros
        .iter()
        .rev()
        .filter(|r| vistos.insert(r.id.as_str()))
        .collect();
    escolher(&unicos, false, MAX_FALHOS)
        .into_iter()
        .chain(escolher(&unicos, true, MAX_APROVADOS))
        .map(|r| Rastro {
            log: cortar_log(&r.log),
            ..r.clone()
        })
        .collect()
}

/// Um de cada grupo por rodada, na ordem em que os grupos aparecem.
fn escolher<'a>(unicos: &[&'a Rastro], passou: bool, limite: usize) -> Vec<&'a Rastro> {
    let mut grupos: Vec<(&str, Vec<&Rastro>)> = Vec::new();
    for &r in unicos.iter().filter(|r| r.passou == passou) {
        match grupos.iter_mut().find(|(g, _)| *g == r.grupo) {
            Some((_, v)) => v.push(r),
            None => grupos.push((&r.grupo, vec![r])),
        }
    }
    let rodadas = grupos.iter().map(|(_, v)| v.len()).max().unwrap_or(0);
    (0..rodadas)
        .flat_map(|i| grupos.iter().filter_map(move |(_, v)| v.get(i).copied()))
        .take(limite)
        .collect()
}

/// Corta o meio de um log grande: fica um terço do começo e o resto do fim, onde está o erro.
pub fn cortar_log(log: &str) -> String {
    let total = log.chars().count();
    if total <= MAX_LOG {
        return log.to_string();
    }
    let marca = format!("\n[... {} caracteres cortados ...]\n", total - MAX_LOG);
    let cabem = MAX_LOG.saturating_sub(marca.chars().count());
    let comeco: String = log.chars().take(cabem / 3).collect();
    let fim: String = log.chars().skip(total - (cabem - cabem / 3)).collect();
    format!("{comeco}{marca}{fim}")
}

#[cfg(test)]
mod testes {
    use super::*;

    fn rastro(id: &str, grupo: &str, passou: bool, log: &str) -> Rastro {
        Rastro {
            id: id.to_string(),
            grupo: grupo.to_string(),
            passou,
            log: log.to_string(),
        }
    }

    #[test]
    fn lista_vazia_retorna_vazia() {
        assert!(amostrar(&[]).is_empty());
    }

    #[test]
    fn falhos_primeiro_e_cotas_respeitadas() {
        let mut entrada: Vec<Rastro> = Vec::new();
        for i in 0..10 {
            entrada.push(rastro(&format!("f{}", i), "g1", false, "log"));
        }
        for i in 0..10 {
            entrada.push(rastro(&format!("a{}", i), "g1", true, "log"));
        }
        let saida = amostrar(&entrada);
        assert_eq!(saida.len(), 8);
        assert_eq!(saida.iter().filter(|r| !r.passou).count(), 5);
        assert_eq!(saida.iter().filter(|r| r.passou).count(), 3);
        assert!(!saida[0].passou);
        assert!(saida[5].passou);
    }

    #[test]
    fn cota_sobra_nao_vaza_para_o_outro_lado() {
        let entrada: Vec<Rastro> = (0..6)
            .map(|i| rastro(&format!("a{}", i), "g1", true, "log"))
            .collect();
        let saida = amostrar(&entrada);
        assert_eq!(saida.len(), 3);
        assert!(saida.iter().all(|r| r.passou));
    }

    #[test]
    fn mais_novo_primeiro() {
        let entrada = vec![
            rastro("velho", "g1", false, "log"),
            rastro("novo", "g1", false, "log"),
        ];
        let saida = amostrar(&entrada);
        assert_eq!(saida[0].id, "novo");
        assert_eq!(saida[1].id, "velho");
    }

    #[test]
    fn id_repetido_fica_o_mais_novo() {
        let entrada = vec![
            rastro("x", "g1", false, "velho"),
            rastro("x", "g1", false, "novo"),
        ];
        let saida = amostrar(&entrada);
        assert_eq!(saida.len(), 1);
        assert_eq!(saida[0].log, "novo");
    }

    #[test]
    fn rodizio_entre_grupos() {
        let entrada = vec![
            rastro("a1", "g1", false, "log"),
            rastro("a2", "g1", false, "log"),
            rastro("b1", "g2", false, "log"),
            rastro("b2", "g2", false, "log"),
        ];
        let saida = amostrar(&entrada);
        let ids: Vec<&str> = saida.iter().map(|r| r.id.as_str()).collect();
        assert_eq!(ids, vec!["b2", "a2", "b1", "a1"]);
    }

    #[test]
    fn grupos_diferentes_representados() {
        let mut entrada: Vec<Rastro> = Vec::new();
        for i in 0..6 {
            entrada.push(rastro(&format!("g1-{}", i), "g1", false, "log"));
        }
        for i in 0..6 {
            entrada.push(rastro(&format!("g2-{}", i), "g2", false, "log"));
        }
        let saida = amostrar(&entrada);
        let grupos: Vec<&str> = saida.iter().map(|r| r.grupo.as_str()).collect();
        assert!(grupos.contains(&"g1"));
        assert!(grupos.contains(&"g2"));
        assert_eq!(saida.len(), 5);
    }

    #[test]
    fn log_curto_nao_altera() {
        assert_eq!(cortar_log("olá"), "olá");
    }

    #[test]
    fn log_exatamente_no_teto_nao_altera() {
        let log = "a".repeat(MAX_LOG);
        assert_eq!(cortar_log(&log), log);
    }

    #[test]
    fn log_longo_corta_com_marca_e_respeita_teto() {
        let log = "a".repeat(20_000);
        let cortado = cortar_log(&log);
        assert!(cortado.chars().count() <= MAX_LOG);
        assert!(cortado.contains("caracteres cortados"));
        assert!(cortado.starts_with("aaa"));
        assert!(cortado.ends_with("aaa"));
    }

    #[test]
    fn log_com_acentos_corta_sem_estourar() {
        let log = "çãé".repeat(10_000);
        let cortado = cortar_log(&log);
        assert!(cortado.chars().count() <= MAX_LOG);
        assert!(cortado.contains("caracteres cortados"));
    }

    #[test]
    fn amostrar_aplica_corte_no_log() {
        let entrada = vec![rastro("1", "g1", false, &"x".repeat(20_000))];
        let saida = amostrar(&entrada);
        assert_eq!(saida.len(), 1);
        assert!(saida[0].log.chars().count() <= MAX_LOG);
    }

    #[test]
    fn aceite_vinte_misturados() {
        let mut entrada: Vec<Rastro> = Vec::new();
        for i in 0..20 {
            let passou = i % 2 == 0;
            let grupo = if i % 3 == 0 { "g1" } else { "g2" };
            entrada.push(rastro(
                &format!("r{}", i),
                grupo,
                passou,
                &"ç".repeat(20_000),
            ));
        }
        let saida = amostrar(&entrada);
        assert!(saida.len() <= 8);
        assert!(saida.iter().filter(|r| !r.passou).count() <= 5);
        assert!(saida.iter().filter(|r| r.passou).count() <= 3);
        assert!(saida.iter().all(|r| r.log.chars().count() <= MAX_LOG));
        let grupos: Vec<&str> = saida.iter().map(|r| r.grupo.as_str()).collect();
        assert!(grupos.contains(&"g1") && grupos.contains(&"g2"));
    }
}
