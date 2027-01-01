//! As grades que os riscos de uma página de PDF formam: tabelas com bordas.

use crate::pdf_xml::Caixa;

/// Riscos a essa distância se tocam ou são o mesmo.
const FOLGA: f32 = 4.0;
/// Acima disto é desenho, não tabela; o custo cresce com o quadrado.
const MAX_RISCOS: usize = 4_000;
const MAX_COLUNAS: usize = 40;

/// Uma tabela com bordas: onde ficam as divisas, da esquerda para a direita e de cima para baixo.
#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    pub caixa: Caixa,
    xs: Vec<f32>,
    ys: Vec<f32>,
    /// Os riscos em pé: célula que ocupa mais de uma coluna não tem todos.
    em_pe: Vec<Caixa>,
}

impl Grade {
    pub fn colunas(&self) -> usize {
        self.xs.len() - 1
    }

    pub fn fileiras(&self) -> usize {
        self.ys.len() - 1
    }

    /// Se o meio da linha de texto, na altura, e parte da largura caem na grade.
    pub fn contem(&self, c: &Caixa) -> bool {
        (self.caixa.y0..self.caixa.y1).contains(&c.centro_y())
            && c.x0 < self.caixa.x1
            && c.x1 > self.caixa.x0
    }

    /// As divisas que passam mesmo por esta linha de texto.
    pub fn cortes(&self, c: &Caixa) -> Vec<f32> {
        let y = c.centro_y();
        let mut xs: Vec<f32> = self
            .em_pe
            .iter()
            .filter(|r| r.y0 <= y && y <= r.y1)
            .map(centro_x)
            .filter(|x| c.x0 < *x && *x < c.x1)
            .collect();
        xs.sort_by(f32::total_cmp);
        xs
    }

    /// Fileira e coluna em que a linha de texto começa.
    pub fn celula(&self, c: &Caixa) -> Option<(usize, usize)> {
        // Texto encostado na borda pode começar um pouco antes dela.
        let x = c.x0 + FOLGA.min(c.largura() / 2.0);
        let entre = |divisas: &[f32], v: f32| {
            let i = divisas.partition_point(|d| *d <= v);
            (1..divisas.len()).contains(&i).then(|| i - 1)
        };
        Some((entre(&self.ys, c.centro_y())?, entre(&self.xs, x)?))
    }

    pub fn estreita(&self, coluna: usize) -> bool {
        self.xs[coluna + 1] - self.xs[coluna] < 3.0 * FOLGA
    }
}

fn centro_x(c: &Caixa) -> f32 {
    (c.x0 + c.x1) / 2.0
}

fn em_pe(c: &Caixa) -> bool {
    c.altura() > c.largura()
}

fn encostam(a: &Caixa, b: &Caixa) -> bool {
    a.x0 - FOLGA < b.x1 && b.x0 - FOLGA < a.x1 && a.y0 - FOLGA < b.y1 && b.y0 - FOLGA < a.y1
}

/// Os grupos de riscos que se tocam e fazem pelo menos duas fileiras e duas colunas.
pub fn achar(riscos: &[Caixa]) -> Vec<Grade> {
    if riscos.len() > MAX_RISCOS {
        return Vec::new();
    }
    let mut livres: Vec<Caixa> = riscos.to_vec();
    let mut out = Vec::new();
    while let Some(primeiro) = livres.pop() {
        let mut grupo = vec![primeiro];
        let mut i = 0;
        while i < grupo.len() {
            let deste = grupo[i];
            let (tocam, resto): (Vec<Caixa>, Vec<Caixa>) =
                livres.into_iter().partition(|r| encostam(&deste, r));
            grupo.extend(tocam);
            livres = resto;
            i += 1;
        }
        out.extend(grade(&grupo));
    }
    out.sort_by(|a, b| a.caixa.y0.total_cmp(&b.caixa.y0));
    out
}

fn grade(grupo: &[Caixa]) -> Option<Grade> {
    let caixa = grupo.iter().copied().reduce(|a, b| a.unir(&b))?;
    let (em_pe, deitados): (Vec<Caixa>, Vec<Caixa>) = grupo.iter().copied().partition(em_pe);
    if em_pe.is_empty() || deitados.is_empty() {
        return None;
    }
    // As pontas valem de borda: muita tabela só tem as divisas de dentro.
    let xs = divisas(em_pe.iter().map(centro_x), (caixa.x0, caixa.x1));
    let ys = divisas(deitados.iter().map(Caixa::centro_y), (caixa.y0, caixa.y1));
    let serve = xs.len() > 2 && ys.len() > 2 && xs.len() <= MAX_COLUNAS + 1;
    serve.then_some(Grade {
        caixa,
        xs,
        ys,
        em_pe,
    })
}

fn divisas(meios: impl Iterator<Item = f32>, pontas: (f32, f32)) -> Vec<f32> {
    let mut v: Vec<f32> = meios.chain([pontas.0, pontas.1]).collect();
    v.sort_by(f32::total_cmp);
    v.dedup_by(|b, a| *b - *a < FOLGA);
    v
}

#[cfg(test)]
mod testes {
    use super::*;

    fn risco(x0: f32, y0: f32, x1: f32, y1: f32) -> Caixa {
        Caixa { x0, y0, x1, y1 }
    }

    #[test]
    fn celula_larga_nao_e_cortada() {
        // Três fileiras; o risco do meio só desce até a segunda.
        let riscos = [
            risco(0.0, 0.0, 200.0, 1.0),
            risco(0.0, 20.0, 200.0, 21.0),
            risco(0.0, 40.0, 200.0, 41.0),
            risco(0.0, 60.0, 200.0, 61.0),
            risco(0.0, 0.0, 1.0, 60.0),
            risco(200.0, 0.0, 201.0, 60.0),
            risco(100.0, 0.0, 101.0, 40.0),
        ];
        let gs = achar(&riscos);
        assert_eq!(gs.len(), 1);
        assert_eq!((gs[0].fileiras(), gs[0].colunas()), (3, 2));
        assert_eq!(gs[0].cortes(&risco(50.0, 5.0, 150.0, 15.0)), [100.5]);
        assert!(gs[0].cortes(&risco(50.0, 45.0, 150.0, 55.0)).is_empty());
        assert_eq!(gs[0].celula(&risco(50.0, 45.0, 150.0, 55.0)), Some((2, 0)));
        assert_eq!(gs[0].celula(&risco(50.0, 70.0, 150.0, 80.0)), None);
    }

    #[test]
    fn moldura_e_sublinhados_nao_sao_grade() {
        let moldura = [
            risco(0.0, 0.0, 200.0, 1.0),
            risco(0.0, 90.0, 200.0, 91.0),
            risco(0.0, 0.0, 1.0, 90.0),
            risco(200.0, 0.0, 201.0, 90.0),
            risco(20.0, 40.0, 90.0, 41.0),
        ];
        assert!(achar(&moldura).is_empty());
    }
}
