//! Plano de coleta de uma pesquisa grande em portal que corta a lista num teto (F78.2).
//!
//! Quando a busca passa do teto, o período é dividido ao meio até cada pedaço caber. Aqui não
//! há rede: quem chama faz o pedido de [`Coleta::proximo`], entrega a resposta a
//! [`Coleta::receber`] (ou o erro a [`Coleta::falhar`]) e grava a [`Coleta`] em JSON a cada
//! passo, para continuar de onde parou. O que faltou fica em [`Coleta::falhas`], com o motivo:
//! a coleta nunca se diz completa com resultado de fora.
//!
//! Ideia de jtrecenti/juscraper (MIT, `utils/divisao_por_data.py`), escrita do zero.

use std::collections::{BTreeSet, VecDeque};

use chrono::{Duration, NaiveDate};
use serde::{Deserialize, Serialize};

/// Um período, com o último dia incluído.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Janela {
    pub inicio: NaiveDate,
    pub fim: NaiveDate,
}

impl Janela {
    pub fn nova(inicio: NaiveDate, fim: NaiveDate) -> Option<Self> {
        (inicio <= fim).then_some(Janela { inicio, fim })
    }

    /// As duas metades, sem buraco nem sobreposição; `None` quando é um dia só.
    pub fn metades(self) -> Option<(Janela, Janela)> {
        let dias = (self.fim - self.inicio).num_days();
        let meio = self
            .inicio
            .checked_add_signed(Duration::days((dias - 1) / 2))?;
        let primeira = Janela::nova(self.inicio, meio)?;
        let segunda = Janela::nova(meio.succ_opt()?, self.fim)?;
        Some((primeira, segunda))
    }
}

/// O que o portal deixa ver numa busca.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limites {
    /// Quantos resultados dá para alcançar somando as páginas.
    pub teto: u64,
    pub por_pagina: u32,
}

/// Uma página de um período; a primeira é a 1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Pedido {
    pub janela: Janela,
    pub pagina: u32,
}

/// Por que um pedaço faltou.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Motivo {
    /// Rede, HTTP ou resposta fora do formato.
    Consulta(String),
    /// Um dia só já passa do teto: não há como dividir mais.
    TetoNumDia { total: u64 },
    /// A página veio sem itens antes do fim da lista.
    PaginaVazia,
    /// O total mudou no meio da coleta. É aviso: sozinho não quer dizer que faltou algo.
    ContagemMudou { antes: u64, agora: u64 },
}

impl Motivo {
    pub fn texto(&self) -> String {
        match self {
            Motivo::Consulta(m) => format!("a consulta falhou: {m}"),
            Motivo::TetoNumDia { total } => format!(
                "este dia tem {total} resultados, mais do que o portal deixa ver; o resto não foi baixado"
            ),
            Motivo::PaginaVazia => "a página veio vazia antes do fim da lista".into(),
            Motivo::ContagemMudou { antes, agora } => {
                format!("o total mudou de {antes} para {agora} durante a coleta")
            }
        }
    }

    /// Dá para tentar de novo com chance de resolver?
    fn repetivel(&self) -> bool {
        matches!(self, Motivo::Consulta(_) | Motivo::PaginaVazia)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Falha {
    pub pedido: Pedido,
    pub motivo: Motivo,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Resumo {
    /// Quantos resultados o portal diz que existem.
    pub esperado: u64,
    pub recebidos: u64,
    pub pendentes: usize,
    pub falhas: usize,
    /// Só com tudo pedido, nada faltando e a conta fechada.
    pub completo: bool,
}

/// O estado da coleta; é o que se grava para retomar.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Coleta {
    limites: Limites,
    pendentes: VecDeque<Pedido>,
    falhas: Vec<Falha>,
    vistos: BTreeSet<String>,
    totais: Vec<(Janela, u64)>,
}

impl Coleta {
    /// `None` se um dos limites for zero.
    pub fn nova(janela: Janela, limites: Limites) -> Option<Self> {
        if limites.teto == 0 || limites.por_pagina == 0 {
            return None;
        }
        Some(Coleta {
            limites,
            pendentes: VecDeque::from([Pedido { janela, pagina: 1 }]),
            falhas: Vec::new(),
            vistos: BTreeSet::new(),
            totais: Vec::new(),
        })
    }

    pub fn proximo(&self) -> Option<Pedido> {
        self.pendentes.front().copied()
    }

    /// A resposta do pedido da frente: o total que o portal declarou e os ids da página.
    /// Devolve as posições dos ids que ainda não tinham vindo.
    pub fn receber(&mut self, total: u64, ids: &[String]) -> Vec<usize> {
        let Some(pedido) = self.pendentes.pop_front() else {
            return Vec::new();
        };
        if pedido.pagina == 1 && total > self.limites.teto {
            if let Some((primeira, segunda)) = pedido.janela.metades() {
                // Os itens desta página voltam com as metades.
                self.esquecer(pedido.janela);
                for janela in [segunda, primeira] {
                    self.pendentes.push_front(Pedido { janela, pagina: 1 });
                }
                return Vec::new();
            }
            self.registrar_teto(pedido, total);
        }
        self.registrar_total(pedido, total);
        let anteriores = u64::from(pedido.pagina - 1) * u64::from(self.limites.por_pagina);
        if ids.is_empty() && total.min(self.limites.teto) > anteriores {
            self.falhas.push(Falha {
                pedido,
                motivo: Motivo::PaginaVazia,
            });
        }
        ids.iter()
            .enumerate()
            .filter(|(_, id)| self.vistos.insert((*id).clone()))
            .map(|(i, _)| i)
            .collect()
    }

    /// O pedido da frente falhou; a coleta segue nos outros.
    pub fn falhar(&mut self, motivo: String) {
        if let Some(pedido) = self.pendentes.pop_front() {
            self.falhas.push(Falha {
                pedido,
                motivo: Motivo::Consulta(motivo),
            });
        }
    }

    /// Volta para a fila o que falhou por consulta ou página vazia.
    pub fn repetir_falhas(&mut self) {
        let (repetir, ficam): (Vec<Falha>, Vec<Falha>) = std::mem::take(&mut self.falhas)
            .into_iter()
            .partition(|f| f.motivo.repetivel());
        self.falhas = ficam;
        for f in repetir {
            if !self.pendentes.contains(&f.pedido) {
                self.pendentes.push_back(f.pedido);
            }
        }
    }

    pub fn falhas(&self) -> &[Falha] {
        &self.falhas
    }

    pub fn resumo(&self) -> Resumo {
        let esperado = self
            .totais
            .iter()
            .fold(0u64, |s, (_, t)| s.saturating_add(*t));
        let recebidos = self.vistos.len() as u64;
        let faltou = self
            .falhas
            .iter()
            .any(|f| !matches!(f.motivo, Motivo::ContagemMudou { .. }));
        Resumo {
            esperado,
            recebidos,
            pendentes: self.pendentes.len(),
            falhas: self.falhas.len(),
            completo: self.pendentes.is_empty() && !faltou && recebidos >= esperado,
        }
    }

    /// O período foi dividido: o total e as falhas dele deixam de valer.
    fn esquecer(&mut self, janela: Janela) {
        self.totais.retain(|(j, _)| *j != janela);
        self.pendentes.retain(|p| p.janela != janela);
        self.falhas.retain(|f| f.pedido.janela != janela);
    }

    fn registrar_teto(&mut self, pedido: Pedido, total: u64) {
        self.falhas
            .retain(|f| f.pedido != pedido || !matches!(f.motivo, Motivo::TetoNumDia { .. }));
        self.falhas.push(Falha {
            pedido,
            motivo: Motivo::TetoNumDia { total },
        });
    }

    /// Guarda o total do período e enfileira as páginas que ele passou a ter.
    fn registrar_total(&mut self, pedido: Pedido, total: u64) {
        let guardado = self.totais.iter_mut().find(|(j, _)| *j == pedido.janela);
        let antes = match guardado {
            Some((_, antes)) if *antes == total => return,
            Some((_, antes)) => {
                let anterior = std::mem::replace(antes, total);
                self.falhas.push(Falha {
                    pedido,
                    motivo: Motivo::ContagemMudou {
                        antes: anterior,
                        agora: total,
                    },
                });
                anterior
            }
            None => {
                self.totais.push((pedido.janela, total));
                0
            }
        };
        let primeira_nova = self.paginas(antes).max(1) + 1;
        for pagina in (primeira_nova..=self.paginas(total)).rev() {
            self.pendentes.push_front(Pedido {
                janela: pedido.janela,
                pagina,
            });
        }
    }

    /// Quantas páginas dá para ver de uma lista com este total.
    fn paginas(&self, total: u64) -> u32 {
        let n = total
            .min(self.limites.teto)
            .div_ceil(u64::from(self.limites.por_pagina));
        u32::try_from(n).unwrap_or(u32::MAX - 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Teste = Result<(), Box<dyn std::error::Error>>;

    fn dia(d: u32) -> Result<NaiveDate, &'static str> {
        NaiveDate::from_ymd_opt(2026, 3, d).ok_or("data")
    }

    /// Portal falso: `por_dia` decisões em cada dia, corta em `limites.teto`.
    fn responder(p: Pedido, l: Limites, por_dia: &[(NaiveDate, u32)]) -> (u64, Vec<String>) {
        let todos: Vec<String> = por_dia
            .iter()
            .filter(|(d, _)| *d >= p.janela.inicio && *d <= p.janela.fim)
            .flat_map(|(d, n)| (0..*n).map(move |i| format!("{d}-{i}")))
            .collect();
        let pular = (p.pagina as usize - 1) * l.por_pagina as usize;
        let visiveis = todos.iter().take(l.teto as usize);
        (
            todos.len() as u64,
            visiveis
                .skip(pular)
                .take(l.por_pagina as usize)
                .cloned()
                .collect(),
        )
    }

    const LIMITES: Limites = Limites {
        teto: 10,
        por_pagina: 4,
    };

    #[test]
    fn portal_que_corta_a_lista_entrega_tudo_dividido_por_data() -> Teste {
        let por_dia = [(dia(1)?, 7), (dia(2)?, 9), (dia(5)?, 3), (dia(6)?, 10)];
        let janela = Janela::nova(dia(1)?, dia(8)?).ok_or("janela")?;
        let mut c = Coleta::nova(janela, LIMITES).ok_or("coleta")?;
        let mut baixados = Vec::new();
        while let Some(p) = c.proximo() {
            let (total, ids) = responder(p, LIMITES, &por_dia);
            for i in c.receber(total, &ids) {
                baixados.extend(ids.get(i).cloned());
            }
            // Cair e voltar a cada passo não muda nada.
            c = serde_json::from_str(&serde_json::to_string(&c)?)?;
        }
        baixados.sort();
        baixados.dedup();
        assert_eq!(baixados.len(), 29);
        assert_eq!(
            c.resumo(),
            Resumo {
                esperado: 29,
                recebidos: 29,
                pendentes: 0,
                falhas: 0,
                completo: true
            }
        );
        Ok(())
    }

    #[test]
    fn um_dia_acima_do_teto_baixa_o_que_da_e_diz_que_faltou() -> Teste {
        let por_dia = [(dia(1)?, 13)];
        let janela = Janela::nova(dia(1)?, dia(1)?).ok_or("janela")?;
        let mut c = Coleta::nova(janela, LIMITES).ok_or("coleta")?;
        while let Some(p) = c.proximo() {
            let (total, ids) = responder(p, LIMITES, &por_dia);
            c.receber(total, &ids);
        }
        let r = c.resumo();
        assert_eq!((r.esperado, r.recebidos, r.completo), (13, 10, false));
        assert_eq!(c.falhas().len(), 1);
        assert!(c.falhas()[0].motivo.texto().contains("13 resultados"));
        Ok(())
    }

    #[test]
    fn falha_no_meio_fica_registrada_e_a_repeticao_completa() -> Teste {
        let por_dia = [(dia(1)?, 9)];
        let janela = Janela::nova(dia(1)?, dia(1)?).ok_or("janela")?;
        let mut c = Coleta::nova(janela, LIMITES).ok_or("coleta")?;
        while let Some(p) = c.proximo() {
            let (total, ids) = responder(p, LIMITES, &por_dia);
            match p.pagina {
                1 => drop(c.receber(total, &[])),
                2 => c.falhar("HTTP 503".into()),
                _ => drop(c.receber(total, &ids)),
            }
        }
        assert_eq!((c.resumo().recebidos, c.resumo().completo), (1, false));
        c.repetir_falhas();
        assert_eq!(c.resumo().pendentes, 2);
        while let Some(p) = c.proximo() {
            let (total, ids) = responder(p, LIMITES, &por_dia);
            c.receber(total, &ids);
        }
        let r = c.resumo();
        assert_eq!((r.esperado, r.recebidos, r.completo), (9, 9, true));
        Ok(())
    }

    #[test]
    fn total_que_cresce_no_meio_pede_a_pagina_nova_e_avisa() -> Teste {
        let janela = Janela::nova(dia(1)?, dia(1)?).ok_or("janela")?;
        let mut c = Coleta::nova(janela, LIMITES).ok_or("coleta")?;
        c.receber(8, &["a", "b", "c", "d"].map(String::from));
        c.receber(9, &["e", "f", "g", "h"].map(String::from));
        assert_eq!(c.proximo(), Some(Pedido { janela, pagina: 3 }));
        assert_eq!(c.receber(9, &["h".into(), "i".into()]), [1]);
        let r = c.resumo();
        assert_eq!((r.esperado, r.recebidos, r.completo), (9, 9, true));
        assert_eq!(
            c.falhas()[0].motivo,
            Motivo::ContagemMudou { antes: 8, agora: 9 }
        );
        Ok(())
    }

    #[test]
    fn metades_nao_deixam_buraco() -> Teste {
        let j = Janela::nova(dia(1)?, dia(4)?).ok_or("janela")?;
        let (a, b) = j.metades().ok_or("metades")?;
        assert_eq!((a.inicio, a.fim), (dia(1)?, dia(2)?));
        assert_eq!((b.inicio, b.fim), (dia(3)?, dia(4)?));
        let dois = Janela::nova(dia(1)?, dia(2)?).ok_or("janela")?;
        let (a, b) = dois.metades().ok_or("metades")?;
        assert_eq!((a.inicio, a.fim, b.inicio), (dia(1)?, dia(1)?, dia(2)?));
        assert!(Janela::nova(dia(1)?, dia(1)?)
            .ok_or("j")?
            .metades()
            .is_none());
        assert!(Janela::nova(dia(2)?, dia(1)?).is_none());
        Ok(())
    }
}
