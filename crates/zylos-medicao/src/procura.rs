//! Qual mudança deixou lento (F98.9): procura, entre uma versão boa e uma lenta, a primeira lenta,
//! cortando o intervalo ao meio. Só diz qual medir; quem mede é o comando.

use std::collections::BTreeSet;
use std::ops::Range;

/// O que a medida de uma versão disse.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Achado {
    /// Não ficou provado que é mais lenta que a boa.
    Boa,
    /// Provadamente mais lenta que a boa.
    Lenta,
    /// Não compila ou não dá nota.
    NaoMede,
}

/// A procura entre as versões `0` (boa) e `n - 1` (lenta), da mais antiga para a mais nova.
pub struct Procura {
    boa: usize,
    lenta: usize,
    puladas: BTreeSet<usize>,
}

impl Procura {
    /// `versoes` conta a boa e a lenta, já conferidas.
    pub fn nova(versoes: usize) -> Result<Procura, String> {
        if versoes < 2 {
            return Err("a versão boa e a lenta têm de ser diferentes".into());
        }
        Ok(Procura {
            boa: 0,
            lenta: versoes - 1,
            puladas: BTreeSet::new(),
        })
    }

    /// A próxima versão a medir: a mais perto do meio que ainda não foi pulada.
    pub fn proxima(&self) -> Option<usize> {
        let meio = self.boa + (self.lenta - self.boa) / 2;
        (self.boa + 1..self.lenta)
            .filter(|i| !self.puladas.contains(i))
            .min_by_key(|i| i.abs_diff(meio))
    }

    /// Anota o que a medida da versão `i` disse.
    pub fn anotar(&mut self, i: usize, achado: Achado) {
        match achado {
            Achado::Boa => self.boa = i,
            Achado::Lenta => self.lenta = i,
            Achado::NaoMede => {
                self.puladas.insert(i);
            }
        }
    }

    /// As versões que podem ter trazido a lentidão. No fim é uma só, mais as vizinhas que não
    /// deram para medir.
    pub fn suspeitas(&self) -> Range<usize> {
        self.boa + 1..self.lenta + 1
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn procurar(n: usize, culpada: usize, quebradas: &[usize]) -> (Range<usize>, usize) {
        let mut p = Procura::nova(n).unwrap();
        let mut medidas = 0;
        while let Some(i) = p.proxima() {
            medidas += 1;
            let achado = if quebradas.contains(&i) {
                Achado::NaoMede
            } else if i >= culpada {
                Achado::Lenta
            } else {
                Achado::Boa
            };
            p.anotar(i, achado);
        }
        (p.suspeitas(), medidas)
    }

    #[test]
    fn acha_a_culpada_em_qualquer_lugar_com_poucas_medidas() {
        for culpada in 1..100 {
            let (s, medidas) = procurar(100, culpada, &[]);
            assert_eq!(s, culpada..culpada + 1);
            assert!(medidas <= 7, "{medidas}");
        }
    }

    #[test]
    fn versao_que_nao_compila_vira_suspeita_so_se_for_vizinha() {
        assert_eq!(procurar(10, 5, &[4]).0, 4..6);
        assert_eq!(procurar(10, 5, &[2, 8]).0, 5..6);
    }

    #[test]
    fn a_mesma_versao_dos_dois_lados_e_recusada() {
        assert!(Procura::nova(1).is_err());
    }
}
