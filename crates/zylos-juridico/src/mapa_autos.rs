//! O mapa dos autos (F92.6): peças, pessoas e fatos ligados, cada um com a página de onde saiu.
//! Sem modelo. A página não é a que o bot anotou: é aquela em que o trecho citado de fato está.
//! O fato cujo trecho não está nos autos fica fora do desenho e entra na lista [`Mapa::sem_origem`].

use std::collections::BTreeMap;

use serde::Serialize;

use crate::caso::ligacoes::{Citado, Ligacoes, Pessoa};
use crate::cobertura::{contem, procuravel, sem_carimbo, PecaAutos};
use crate::normas::sem_acento;

/// Trecho mais curto que isto pode estar em qualquer página.
const PALAVRAS_MINIMAS: usize = 3;

#[cfg(test)]
mod testes;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Tipo {
    Peca,
    Pessoa,
    Fato,
}

/// Onde o texto está: a posição da peça na lista e a página dela.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Origem {
    peca: usize,
    pagina: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Ponto {
    pub tipo: Tipo,
    pub nome: String,
    /// O papel da pessoa ou o trecho do fato.
    pub detalhe: Option<String>,
    /// O id da peça que o ponto abre, e a página dela.
    pub peca: String,
    pub pagina: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Laco {
    /// O fato está na peça.
    Consta,
    /// A pessoa declarou o fato.
    Declarou,
    /// A pessoa sabia do fato.
    Sabia,
    /// Os dois fatos se contradizem.
    Contradiz,
}

/// `de` e `para` são posições em [`Mapa::pontos`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Ligacao {
    pub de: usize,
    pub para: usize,
    pub laco: Laco,
}

/// Um fato do caso cujo trecho não foi achado nos autos.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct SemOrigem {
    pub pessoa: String,
    pub sobre: String,
    pub valor: String,
    pub fonte: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Mapa {
    pub pontos: Vec<Ponto>,
    pub ligacoes: Vec<Ligacao>,
    pub sem_origem: Vec<SemOrigem>,
    /// Peças sem texto para abrir (não baixadas ou digitalizadas).
    pub sem_texto: usize,
    /// Pontos que passaram do limite.
    pub fora: usize,
}

/// Junta as peças e o que os casos dizem delas, com no máximo `limite` pontos: se faltar lugar,
/// saem primeiro as peças sem ligação.
pub fn montar(pecas: &[PecaAutos], casos: &[Ligacoes], limite: usize) -> Mapa {
    let autos = Autos::novo(pecas);
    let mut m = Montagem {
        autos: &autos,
        pontos: Vec::new(),
        ligacoes: Vec::new(),
        ja: BTreeMap::new(),
    };
    let mut sem_origem = Vec::new();
    for caso in casos {
        let mut dos_fatos: BTreeMap<&str, usize> = BTreeMap::new();
        for f in &caso.fatos {
            let Some(o) = autos.achar(&f.citado) else {
                sem_origem.push(SemOrigem {
                    pessoa: f.pessoa.nome.clone(),
                    sobre: f.sobre.clone(),
                    valor: f.valor.clone(),
                    fonte: f.citado.descricao.clone().unwrap_or(f.citado.fonte.clone()),
                });
                continue;
            };
            let nome = format!("{}: {}", f.sobre, f.valor);
            let chave = format!("{nome}\n{}\n{o:?}", f.pessoa.nome);
            let fato = m.ponto(Tipo::Fato, &chave, nome, Some(f.citado.trecho.clone()), o);
            let peca = m.peca(o.peca, o.pagina);
            let pessoa = m.pessoa(&f.pessoa, o);
            m.ligar(fato, peca, Laco::Consta);
            m.ligar(pessoa, fato, Laco::Declarou);
            dos_fatos.insert(&f.id, fato);
        }
        for (a, b) in &caso.contradizem {
            if let (Some(&a), Some(&b)) = (dos_fatos.get(a.as_str()), dos_fatos.get(b.as_str())) {
                m.ligar(a, b, Laco::Contradiz);
            }
        }
        for (quem, fato, citado) in &caso.sabiam {
            if let (Some(&fato), Some(o)) = (dos_fatos.get(fato.as_str()), autos.achar(citado)) {
                let pessoa = m.pessoa(quem, o);
                m.ligar(pessoa, fato, Laco::Sabia);
            }
        }
    }
    let mut sem_texto = 0;
    for i in 0..pecas.len() {
        match autos.primeira(i) {
            Some(pagina) => {
                m.peca(i, pagina);
            }
            None => sem_texto += 1,
        }
    }
    sem_origem.sort();
    sem_origem.dedup();
    let fora = m.pontos.len().saturating_sub(limite);
    m.pontos.truncate(limite);
    m.ligacoes.retain(|l| l.de.max(l.para) < limite);
    m.ligacoes.sort();
    m.ligacoes.dedup();
    Mapa {
        pontos: m.pontos,
        ligacoes: m.ligacoes,
        sem_origem,
        sem_texto,
        fora,
    }
}

struct Montagem<'a> {
    autos: &'a Autos<'a>,
    pontos: Vec<Ponto>,
    ligacoes: Vec<Ligacao>,
    ja: BTreeMap<(Tipo, String), usize>,
}

impl Montagem<'_> {
    /// O ponto com esta chave, criado na primeira vez.
    fn ponto(
        &mut self,
        tipo: Tipo,
        chave: &str,
        nome: String,
        detalhe: Option<String>,
        o: Origem,
    ) -> usize {
        let novo = self.pontos.len();
        let i = *self.ja.entry((tipo, sem_acento(chave))).or_insert(novo);
        if i == novo {
            self.pontos.push(Ponto {
                tipo,
                nome,
                detalhe,
                peca: self.autos.pecas[o.peca].id.clone(),
                pagina: o.pagina,
            });
        }
        i
    }

    /// A peça abre na primeira página que tem o que ler.
    fn peca(&mut self, i: usize, pagina: usize) -> usize {
        let p = &self.autos.pecas[i];
        let nome = p.titulo.clone().unwrap_or(p.id.clone());
        let pagina = self.autos.primeira(i).unwrap_or(pagina);
        let data = p.data.as_ref().map(|d| d.get(..10).unwrap_or(d).into());
        self.ponto(Tipo::Peca, &p.id, nome, data, Origem { peca: i, pagina })
    }

    fn pessoa(&mut self, p: &Pessoa, o: Origem) -> usize {
        self.ponto(Tipo::Pessoa, &p.nome, p.nome.clone(), p.papel.clone(), o)
    }

    fn ligar(&mut self, de: usize, para: usize, laco: Laco) {
        self.ligacoes.push(Ligacao { de, para, laco });
    }
}

/// O texto das peças, pronto para procurar.
struct Autos<'a> {
    pecas: &'a [PecaAutos],
    /// Por peça e página. Vazio na peça que não tem como ser lida.
    folhas: Vec<Vec<[String; 2]>>,
}

impl<'a> Autos<'a> {
    fn novo(pecas: &'a [PecaAutos]) -> Self {
        let folhas = pecas
            .iter()
            .map(|p| match p.impedimento() {
                Some(_) => Vec::new(),
                None => p
                    .paginas
                    .iter()
                    .map(|t| procuravel(&sem_carimbo(t)))
                    .collect(),
            })
            .collect();
        Self { pecas, folhas }
    }

    /// A primeira página com texto da peça.
    fn primeira(&self, peca: usize) -> Option<usize> {
        let i = self.folhas[peca]
            .iter()
            .position(|f| !f[0].trim().is_empty())?;
        Some(self.pecas[peca].pagina_inicio + i)
    }

    /// Onde o trecho está. Sem saber de que peça o bot fala, só vale o trecho que existe numa só.
    fn achar(&self, c: &Citado) -> Option<Origem> {
        let palavras = c.trecho.split_whitespace();
        if palavras
            .filter(|p| p.chars().any(char::is_alphanumeric))
            .count()
            < PALAVRAS_MINIMAS
        {
            return None;
        }
        if let Some(peca) = self.indicada(c) {
            return self.na_peca(peca, c);
        }
        let mut achadas = (0..self.pecas.len()).filter_map(|i| self.na_peca(i, c));
        achadas.next().filter(|_| achadas.next().is_none())
    }

    /// A peça que a fonte nomeia pelo id ou pelo número do documento.
    fn indicada(&self, c: &Citado) -> Option<usize> {
        if let Some(i) = self.pecas.iter().position(|p| p.tem_id(c.fonte.trim())) {
            return Some(i);
        }
        let dita = format!("{} {}", c.fonte, c.descricao.as_deref().unwrap_or_default());
        let numeros: Vec<&str> = dita
            .split(|c: char| !c.is_ascii_digit())
            .filter(|n| !n.is_empty())
            .collect();
        let mut achadas = (0..self.pecas.len()).filter(|&i| {
            let mut ids = self.pecas[i].ids();
            ids.any(|id| id.rsplit('-').next().is_some_and(|n| numeros.contains(&n)))
        });
        achadas.next().filter(|_| achadas.next().is_none())
    }

    /// A página da peça que tem o trecho: a que o bot anotou, se for uma delas, ou a primeira.
    fn na_peca(&self, peca: usize, c: &Citado) -> Option<Origem> {
        let folhas = &self.folhas[peca];
        let inicio = self.pecas[peca].pagina_inicio;
        let tem = |i: usize| folhas[i].iter().any(|f| contem(f, &c.trecho));
        let achadas: Vec<usize> = (0..folhas.len()).filter(|&i| tem(i)).collect();
        let anotada = c.pagina.and_then(|p| p.checked_sub(inicio));
        let i = anotada
            .filter(|p| achadas.contains(p))
            .or(achadas.first().copied())
            // O trecho que começa numa página e termina na outra.
            .or_else(|| {
                (1..folhas.len()).map(|i| i - 1).find(|&i| {
                    (0..2).any(|v| {
                        let juntas = format!("{}{}", folhas[i][v].trim_end(), folhas[i + 1][v]);
                        contem(&juntas, &c.trecho)
                    })
                })
            })?;
        Some(Origem {
            peca,
            pagina: inicio + i,
        })
    }
}
