//! F52.3: poda de ferramentas por uso real entre execuções de um bot.
//!
//! Ferramenta oferecida em [`SEM_USO_PODA`] execuções seguidas sem nunca ter sido usada sai da
//! lista que vai ao modelo. Usada uma vez, fica para sempre. As categorias de `PROTEGIDAS`
//! (ler, editar, terminal, busca, memória, relógio, esqueleto do agente) nunca saem. A cada
//! [`REAUDITAR_A_CADA`] execuções uma vai com a lista inteira. O modelo vê o nome das podadas em
//! `ferramentas.abrir` e abre a que precisar; se chamar uma sem abrir, o laço volta a mandar
//! todas. Ligada por padrão desde a medição 52.8; `ZYLOS_F52_PODA=sombra` só anuncia, `=0` desliga.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};
use zylos_pensar::conversa::DefinicaoFerramenta;

/// Execuções seguidas oferecida sem uso para podar.
pub const SEM_USO_PODA: u32 = 5;
/// A cada tantas execuções, uma vai com a lista inteira (reauditoria).
pub const REAUDITAR_A_CADA: u64 = 20;

/// Categorias (texto antes do primeiro `.`) que nunca saem.
const PROTEGIDAS: &[&str] = &[
    "arquivos",
    "codigo",
    "web",
    "busca",
    "terminal",
    "plano",
    "agente",
    "humano",
    "matematica",
    "projeto",
    "ferramentas",
    // Sem elas o modelo não falha: diz que guardou, ou inventa a hora (defeito 234).
    "memoria",
    "relogio",
];

/// A ferramenta nunca é podada? (nome sem ponto é a própria categoria)
pub fn protegida(nome: &str) -> bool {
    let cat = nome.split('.').next().unwrap_or(nome);
    PROTEGIDAS.contains(&cat)
}

/// Uso de uma ferramenta no bot.
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Contagem {
    pub usos: u32,
    /// Execuções seguidas em que foi oferecida e não usada.
    pub sem_uso: u32,
}

/// Uso de cada ferramenta no bot (guardado no aprendizado da F52).
#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct Uso {
    pub ferramentas: BTreeMap<String, Contagem>,
}

impl Uso {
    /// Registra o que foi oferecido e o que foi usado numa execução. `existentes` são as
    /// ferramentas do registro (as podadas continuam lembradas mesmo sem oferta).
    pub fn registrar(
        &mut self,
        ofertadas: &[String],
        existentes: &[String],
        usadas: &BTreeSet<String>,
    ) {
        let oferta: BTreeSet<&String> = ofertadas.iter().collect();
        for nome in oferta.iter().copied().chain(usadas.iter()) {
            self.ferramentas.entry(nome.clone()).or_default();
        }
        for (nome, c) in self.ferramentas.iter_mut() {
            if usadas.contains(nome) {
                c.usos = c.usos.saturating_add(1);
                c.sem_uso = 0;
            } else if oferta.contains(nome) {
                c.sem_uso = c.sem_uso.saturating_add(1);
            }
        }
        // Nunca usada e fora do registro agora: esquece.
        self.ferramentas
            .retain(|nome, c| c.usos > 0 || oferta.contains(nome) || existentes.contains(nome));
    }

    /// As ofertadas que saem da lista nesta execução (número `execucao`, a partir de 1).
    pub fn podadas(&self, ofertadas: &[String], execucao: u64) -> Vec<String> {
        if execucao > 0 && execucao.is_multiple_of(REAUDITAR_A_CADA) {
            return Vec::new();
        }
        ofertadas
            .iter()
            .filter(|n| !protegida(n))
            .filter(|n| {
                self.ferramentas
                    .get(*n)
                    .is_some_and(|c| c.usos == 0 && c.sem_uso >= SEM_USO_PODA)
            })
            .cloned()
            .collect()
    }
}

/// Tokens (estimados, 4 caracteres por token) que as definições de `nomes` custam por volta.
pub fn tokens_por_volta(defs: &[DefinicaoFerramenta], nomes: &[String]) -> usize {
    let total: usize = defs
        .iter()
        .filter(|d| nomes.contains(&d.nome))
        .map(|d| d.nome.len() + d.descricao.len() + d.esquema.to_string().len())
        .sum();
    total.div_ceil(4)
}

/// O modelo chamou uma podada? (sabia dela: na próxima volta vão todas)
pub fn chamou_podada(podadas: &[String], chamadas: &[String]) -> bool {
    chamadas.iter().any(|c| podadas.contains(c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nomes(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn usadas(v: &[&str]) -> BTreeSet<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    fn sem_uso(u: &mut Uso, lista: &[String], vezes: usize) {
        for _ in 0..vezes {
            u.registrar(lista, &[], &BTreeSet::new());
        }
    }

    #[test]
    fn poda_depois_de_5_sem_uso() {
        let lista = nomes(&["calc.pi", "texto.maiusculas"]);
        let mut u = Uso::default();
        sem_uso(&mut u, &lista, 4);
        assert!(u.podadas(&lista, 5).is_empty());
        sem_uso(&mut u, &lista, 1);
        assert_eq!(u.podadas(&lista, 6), lista);
    }

    #[test]
    fn usada_uma_vez_nunca_e_podada() {
        let lista = nomes(&["calc.pi"]);
        let mut u = Uso::default();
        u.registrar(&lista, &[], &usadas(&["calc.pi"]));
        sem_uso(&mut u, &lista, 10);
        assert_eq!(u.ferramentas["calc.pi"].usos, 1, "conta uma vez só");
        assert!(u.podadas(&lista, 11).is_empty());
    }

    #[test]
    fn protegida_nunca_e_podada() {
        let lista = nomes(&[
            "arquivos.ler",
            "terminal",
            "busca.web",
            "memoria.lembrar",
            "relogio.agora",
        ]);
        let mut u = Uso::default();
        sem_uso(&mut u, &lista, 9);
        assert!(u.podadas(&lista, 10).is_empty());
        assert!(!protegida("calc.pi"));
    }

    #[test]
    fn reauditoria_manda_a_lista_inteira() {
        let lista = nomes(&["calc.pi"]);
        let mut u = Uso::default();
        sem_uso(&mut u, &lista, 19);
        assert!(u.podadas(&lista, 20).is_empty());
        assert_eq!(u.podadas(&lista, 21), lista);
    }

    #[test]
    fn chamada_fora_da_oferta_conta_uso_e_salva() {
        let mut u = Uso::default();
        let lista = nomes(&["calc.pi"]);
        sem_uso(&mut u, &lista, 6);
        // Podada (fora da oferta), o modelo chamou mesmo assim: volta e não sai mais.
        u.registrar(&[], &[], &usadas(&["calc.pi"]));
        assert_eq!(u.ferramentas["calc.pi"].usos, 1);
        assert!(u.podadas(&lista, 8).is_empty());
    }

    #[test]
    fn podada_fora_da_oferta_continua_lembrada() {
        let lista = nomes(&["calc.pi"]);
        let mut u = Uso::default();
        sem_uso(&mut u, &lista, 5);
        // Ligada: não foi oferecida, mas continua no registro.
        u.registrar(&[], &lista, &BTreeSet::new());
        assert_eq!(u.podadas(&lista, 7), lista);
    }

    #[test]
    fn nunca_usada_que_sumiu_e_esquecida() {
        let mut u = Uso::default();
        u.registrar(&nomes(&["calc.pi", "x.y"]), &[], &usadas(&["x.y"]));
        u.registrar(&[], &[], &BTreeSet::new());
        assert!(!u.ferramentas.contains_key("calc.pi"));
        assert!(u.ferramentas.contains_key("x.y"));
    }

    #[test]
    fn tokens_e_chamada_de_podada() {
        let defs = vec![DefinicaoFerramenta {
            nome: "abcd".into(),
            descricao: "dois".into(),
            esquema: serde_json::json!({}),
        }];
        assert_eq!(tokens_por_volta(&defs, &nomes(&["abcd"])), 3); // 4+4+2 = 10 → 3
        assert_eq!(tokens_por_volta(&defs, &[]), 0);
        let p = nomes(&["calc.pi"]);
        assert!(chamou_podada(&p, &nomes(&["calc.pi"])));
        assert!(!chamou_podada(&p, &nomes(&["outro.x"])));
    }
}
