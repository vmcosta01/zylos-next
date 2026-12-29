//! Linhas de `f32` em páginas divididas entre cópias (68.9).
//!
//! O cache KV cresce uma linha por palavra e nunca muda o que já guardou. Aqui as
//! linhas antigas ficam em páginas fechadas de 128 linhas, imutáveis, que as cópias
//! dividem por `Arc`; só o fim aberto é copiado. Guardar um ponto de uma conversa longa,
//! ou começar várias conversas do mesmo texto, deixa de copiar o cache inteiro.

use std::sync::Arc;

use crate::passada::ErroPassada;

/// Linhas por página.
pub const LINHAS_POR_PAGINA: usize = 128;

/// Página fechada: `LINHAS_POR_PAGINA × largura` valores, imutável e dividida entre cópias.
pub type Pagina = Arc<[f32]>;

/// Linhas de mesma largura: páginas fechadas mais um fim aberto.
#[derive(Clone, Debug, Default)]
pub struct Paginas {
    /// Valores por linha; 0 até a primeira linha.
    largura: usize,
    cheias: Vec<Pagina>,
    /// Sempre com menos de `LINHAS_POR_PAGINA` linhas.
    fim: Vec<f32>,
}

fn erro(esperado: usize, recebido: usize) -> ErroPassada {
    ErroPassada::Tamanho { esperado, recebido }
}

impl Paginas {
    /// Sem nenhuma linha.
    pub fn nova() -> Self {
        Self::default()
    }

    /// Quantas linhas há.
    pub fn len(&self) -> usize {
        // Largura 0 só existe com o fim vazio.
        self.cheias.len() * LINHAS_POR_PAGINA + self.fim.len() / self.largura.max(1)
    }

    /// Se não há nenhuma linha.
    pub fn is_empty(&self) -> bool {
        self.cheias.is_empty() && self.fim.is_empty()
    }

    /// Valores por linha (0 até a primeira linha).
    pub fn largura(&self) -> usize {
        self.largura
    }

    /// Páginas fechadas, em ordem.
    pub fn cheias(&self) -> &[Pagina] {
        &self.cheias
    }

    /// Linhas que ainda não fecharam uma página, contíguas.
    pub fn fim(&self) -> &[f32] {
        &self.fim
    }

    /// Acrescenta uma linha. A primeira fixa a largura; linha vazia ou de outra
    /// largura dá erro e não muda nada.
    pub fn empurrar(&mut self, linha: &[f32]) -> Result<(), ErroPassada> {
        let largura = if self.largura == 0 {
            linha.len().max(1)
        } else {
            self.largura
        };
        if linha.len() != largura {
            return Err(erro(largura, linha.len()));
        }
        self.largura = largura;
        self.fim.extend_from_slice(linha);
        if self.fim.len() == LINHAS_POR_PAGINA * largura {
            self.cheias.push(Arc::from(self.fim.as_slice()));
            self.fim.clear();
        }
        Ok(())
    }

    /// A linha `i`.
    ///
    /// # Panics
    ///
    /// Se `i` está fora do limite, como o índice de uma fatia.
    #[inline]
    pub fn linha(&self, i: usize) -> &[f32] {
        let (dados, resto) = match self.cheias.get(i / LINHAS_POR_PAGINA) {
            Some(pagina) => (&pagina[..], i % LINHAS_POR_PAGINA),
            None => (&self.fim[..], i - self.cheias.len() * LINHAS_POR_PAGINA),
        };
        &dados[resto * self.largura..(resto + 1) * self.largura]
    }

    /// Fica com as `n` primeiras linhas (nada muda se já há `n` ou menos).
    ///
    /// Se o corte cai no meio de uma página fechada, a parte que fica é copiada para o
    /// fim aberto; as outras cópias continuam com a página inteira.
    pub fn cortar(&mut self, n: usize) {
        if n >= self.len() {
            return;
        }
        if n == 0 {
            self.limpar();
            return;
        }
        let resto = n % LINHAS_POR_PAGINA * self.largura;
        match self.cheias.get(n / LINHAS_POR_PAGINA) {
            Some(pagina) => self.fim = pagina[..resto].to_vec(),
            None => self.fim.truncate(resto),
        }
        self.cheias.truncate(n / LINHAS_POR_PAGINA);
    }

    /// Volta a não ter nenhuma linha nem largura.
    pub fn limpar(&mut self) {
        *self = Self::nova();
    }

    /// Parte um vetor contíguo de `linhas` linhas.
    pub fn de_vetor(valores: &[f32], linhas: usize) -> Result<Self, ErroPassada> {
        if linhas == 0 && valores.is_empty() {
            return Ok(Self::nova());
        }
        if linhas == 0 || valores.is_empty() || !valores.len().is_multiple_of(linhas) {
            return Err(erro(linhas, valores.len()));
        }
        let largura = valores.len() / linhas;
        let mut partes = valores.chunks_exact(LINHAS_POR_PAGINA * largura);
        let cheias = partes.by_ref().map(Arc::from).collect();
        Self::de_paginas(cheias, partes.remainder().to_vec(), largura)
    }

    /// Junta páginas fechadas e um fim aberto, conferindo os tamanhos.
    pub fn de_paginas(
        cheias: Vec<Pagina>,
        fim: Vec<f32>,
        largura: usize,
    ) -> Result<Self, ErroPassada> {
        if largura == 0 {
            if cheias.is_empty() && fim.is_empty() {
                return Ok(Self::nova());
            }
            return Err(erro(1, 0));
        }
        let por_pagina = LINHAS_POR_PAGINA * largura;
        if let Some(ruim) = cheias.iter().find(|p| p.len() != por_pagina) {
            return Err(erro(por_pagina, ruim.len()));
        }
        if fim.len() >= por_pagina || !fim.len().is_multiple_of(largura) {
            return Err(erro(por_pagina, fim.len()));
        }
        Ok(Self {
            largura,
            cheias,
            fim,
        })
    }

    /// Todas as linhas numa cópia contígua.
    pub fn para_vec(&self) -> Vec<f32> {
        let mut saida = Vec::with_capacity(self.len() * self.largura);
        for pagina in &self.cheias {
            saida.extend_from_slice(pagina);
        }
        saida.extend_from_slice(&self.fim);
        saida
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn linha_de(i: usize) -> Vec<f32> {
        vec![i as f32, (i + 1) as f32, (i + 2) as f32]
    }

    fn encher(n: usize) -> Paginas {
        let mut p = Paginas::nova();
        for i in 0..n {
            p.empurrar(&linha_de(i)).unwrap();
        }
        p
    }

    #[test]
    fn trezentas_linhas_de_volta() {
        let p = encher(300);
        assert_eq!(p.len(), 300);
        assert_eq!(p.largura(), 3);
        assert!(!p.is_empty());
        for i in 0..300 {
            assert_eq!(p.linha(i), &linha_de(i)[..]);
        }
        let esperado: Vec<f32> = (0..300).flat_map(|i| linha_de(i)).collect();
        assert_eq!(p.para_vec(), esperado);
    }

    #[test]
    fn clone_divide_paginas() {
        let original = encher(200);
        let mut copia = original.clone();
        assert!(Arc::ptr_eq(&original.cheias[0], &copia.cheias[0]));
        copia.empurrar(&linha_de(200)).unwrap();
        assert_eq!(original.len(), 200);
        assert_eq!(copia.len(), 201);
        assert_eq!(original.linha(199), &linha_de(199)[..]);
        assert_eq!(copia.linha(200), &linha_de(200)[..]);
    }

    #[test]
    fn cortar_e_continuar() {
        for corte in [0, 1, 127, 128, 129, 200, 255, 256, 257, 299] {
            let original = encher(300);
            let mut cortada = original.clone();
            cortada.cortar(corte);
            assert_eq!(cortada.len(), corte);
            for i in 0..corte {
                assert_eq!(cortada.linha(i), &linha_de(i)[..]);
            }
            for i in corte..300 {
                cortada.empurrar(&linha_de(i)).unwrap();
            }
            assert_eq!(cortada.len(), 300);
            for i in 0..300 {
                assert_eq!(cortada.linha(i), &linha_de(i)[..]);
            }
            assert_eq!(original.len(), 300);
            for i in 0..300 {
                assert_eq!(original.linha(i), &linha_de(i)[..]);
            }
        }
    }

    #[test]
    fn largura_errada_recusada_sem_mudar() {
        let mut p = Paginas::nova();
        assert!(p.empurrar(&[]).is_err());
        assert_eq!(p.len(), 0);
        assert_eq!(p.largura(), 0);
        p.empurrar(&linha_de(0)).unwrap();
        let antes = p.para_vec();
        assert!(p.empurrar(&[1.0, 2.0]).is_err());
        assert!(p.empurrar(&[1.0, 2.0, 3.0, 4.0]).is_err());
        assert_eq!(p.para_vec(), antes);
        assert_eq!(p.len(), 1);
        assert_eq!(p.largura(), 3);
    }

    #[test]
    fn de_vetor_recusa_e_ida_e_volta() {
        assert!(Paginas::de_vetor(&[], 0).is_ok());
        assert!(Paginas::de_vetor(&[1.0], 0).is_err());
        assert!(Paginas::de_vetor(&[], 3).is_err());
        assert!(Paginas::de_vetor(&[1.0, 2.0], 3).is_err());
        let valores: Vec<f32> = (0..300).flat_map(|i| linha_de(i)).collect();
        let p = Paginas::de_vetor(&valores, 300).unwrap();
        assert_eq!(p.len(), 300);
        assert_eq!(p.largura(), 3);
        assert_eq!(p.para_vec(), valores);
        for i in 0..300 {
            assert_eq!(p.linha(i), &linha_de(i)[..]);
        }
    }

    #[test]
    fn de_paginas_recusa_e_ida_e_volta() {
        let p = encher(300);
        let reconstruida =
            Paginas::de_paginas(p.cheias().to_vec(), p.fim().to_vec(), p.largura()).unwrap();
        assert_eq!(reconstruida.len(), 300);
        assert_eq!(reconstruida.para_vec(), p.para_vec());
        assert!(Paginas::de_paginas(vec![], vec![], 0).is_ok());
        assert!(Paginas::de_paginas(vec![], vec![1.0], 0).is_err());
        assert!(Paginas::de_paginas(vec![Arc::from(vec![0.0; 383])], vec![], 3).is_err());
        assert!(Paginas::de_paginas(vec![], vec![1.0, 2.0], 3).is_err());
        let fim_cheio: Vec<f32> = (0..128 * 3).map(|v| v as f32).collect();
        assert!(Paginas::de_paginas(vec![], fim_cheio, 3).is_err());
    }
}
