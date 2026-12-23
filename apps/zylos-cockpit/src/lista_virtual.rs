//! Lista que só desenha o que aparece (F62.6), sem tocar no navegador: a conta fica aqui e
//! o chat só aplica o resultado.
//!
//! - [`Alturas`] guarda a altura medida de cada item (ou a estimada, antes de medir);
//! - [`janela`] diz quais itens desenhar e quanto espaço vazio pôr antes e depois deles;
//! - [`Seguir`] decide se a lista acompanha o fim enquanto a resposta chega (só quando a
//!   pessoa está no fim: quem subiu para ler não é puxado de volta);
//! - [`Ancora`] mantém o que a pessoa lê parado quando um item acima cresce ou é medido.

/// Distância do fim (px) que ainda conta como "no fim".
pub const TOLERANCIA_FIM: f64 = 48.0;

/// Altura de cada item, medida ou estimada.
#[derive(Debug, Clone, PartialEq)]
pub struct Alturas {
    medidas: Vec<Option<f64>>,
    estimada: f64,
}

impl Alturas {
    /// `estimada`: altura usada para os itens ainda não medidos.
    pub fn nova(estimada: f64) -> Self {
        Alturas {
            medidas: Vec::new(),
            estimada: estimada.max(1.0),
        }
    }

    pub fn len(&self) -> usize {
        self.medidas.len()
    }

    pub fn is_empty(&self) -> bool {
        self.medidas.is_empty()
    }

    /// Acompanha a lista: itens novos entram sem medida; se a lista encolheu (conversa
    /// refeita), as medidas que sobraram continuam valendo.
    pub fn ajustar(&mut self, n: usize) {
        self.medidas.resize(n, None);
    }

    /// Guarda a medida de `i`. Devolve quanto a altura mudou em relação ao que se usava.
    pub fn medir(&mut self, i: usize, altura: f64) -> f64 {
        let Some(m) = self.medidas.get_mut(i) else {
            return 0.0;
        };
        let altura = altura.max(0.0);
        let antes = m.unwrap_or(self.estimada);
        *m = Some(altura);
        altura - antes
    }

    pub fn altura(&self, i: usize) -> f64 {
        self.medidas
            .get(i)
            .copied()
            .flatten()
            .unwrap_or(self.estimada)
    }

    /// Distância do topo da lista ao topo do item `i` (`i == len` dá a altura total).
    pub fn topo(&self, i: usize) -> f64 {
        (0..i.min(self.len())).map(|j| self.altura(j)).sum()
    }

    pub fn total(&self) -> f64 {
        self.topo(self.len())
    }

    /// O item que está na posição `y` (a partir do topo da lista) e quanto de `y` cai dentro
    /// dele. `None` com a lista vazia; `y` além do fim dá o último item.
    fn item_em(&self, y: f64) -> Option<(usize, f64)> {
        let mut topo = 0.0;
        for i in 0..self.len() {
            let h = self.altura(i);
            if y < topo + h {
                return Some((i, (y - topo).max(0.0)));
            }
            topo += h;
        }
        let ultimo = self.len().checked_sub(1)?;
        Some((ultimo, self.altura(ultimo)))
    }
}

/// Os itens a desenhar (`inicio..fim`) e o espaço vazio que fica no lugar dos outros.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Janela {
    pub inicio: usize,
    pub fim: usize,
    pub espaco_antes: f64,
    pub espaco_depois: f64,
}

impl Janela {
    /// Desenha tudo (lista curta).
    pub fn toda(alturas: &Alturas) -> Self {
        Janela {
            inicio: 0,
            fim: alturas.len(),
            espaco_antes: 0.0,
            espaco_depois: 0.0,
        }
    }
}

/// Itens que aparecem quando o topo da área visível está a `rolagem` px do topo da lista e a
/// área tem `visivel` px, com `folga` px a mais em cima e embaixo (rolagem sem buraco).
pub fn janela(alturas: &Alturas, rolagem: f64, visivel: f64, folga: f64) -> Janela {
    let Some((inicio, _)) = alturas.item_em((rolagem - folga).max(0.0)) else {
        return Janela::toda(alturas);
    };
    let baixo = rolagem + visivel.max(0.0) + folga;
    let fim = alturas
        .item_em(baixo)
        .map_or(alturas.len(), |(i, _)| i + 1)
        .max(inicio + 1);
    Janela {
        inicio,
        fim,
        espaco_antes: alturas.topo(inicio),
        espaco_depois: alturas.total() - alturas.topo(fim),
    }
}

/// Se a lista acompanha o fim.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Seguir {
    /// A pessoa está no fim: o que chega (resposta crescendo, mensagem nova) desce a lista.
    Fim,
    /// A pessoa subiu para ler: nada a puxa; quem cresce acima não a faz pular ([`Ancora`]).
    Livre,
}

impl Seguir {
    /// Depois de um evento de rolagem: no fim (com [`TOLERANCIA_FIM`]) volta a seguir; só
    /// para de seguir quem subiu. O evento da nossa própria descida pode chegar depois de a
    /// resposta crescer, longe do fim, e isso não é a pessoa saindo do fim.
    pub fn apos_rolar(self, subiu: bool, no_fim: bool) -> Self {
        match (self, subiu, no_fim) {
            (_, _, true) | (Seguir::Fim, false, _) => Seguir::Fim,
            _ => Seguir::Livre,
        }
    }
}

/// Se a lista segue o fim e a última posição conhecida dela, para saber quem subiu.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rolagem {
    pub seguir: Seguir,
    ultima: f64,
}

impl Rolagem {
    pub fn nova() -> Self {
        Rolagem {
            seguir: Seguir::Fim,
            ultima: 0.0,
        }
    }

    /// A lista foi rolada por nós. Anota na hora: o navegador junta num evento só a nossa
    /// descida e a subida da pessoa no mesmo quadro, e sem isto a subida se perdia.
    pub fn rolamos(&mut self, posicao: f64) {
        self.ultima = posicao;
    }

    /// Chegou um evento de rolagem.
    pub fn evento(&mut self, posicao: f64, no_fim: bool) {
        let subiu = posicao < self.ultima - 1.0;
        self.ultima = posicao;
        self.seguir = self.seguir.apos_rolar(subiu, no_fim);
    }
}

/// O item no topo da área visível e quanto dele já passou: é o que fica parado na tela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ancora {
    pub item: usize,
    pub dentro: f64,
}

impl Ancora {
    pub fn de(alturas: &Alturas, rolagem: f64) -> Option<Self> {
        let (item, dentro) = alturas.item_em(rolagem.max(0.0))?;
        Some(Ancora { item, dentro })
    }

    /// A rolagem que põe a âncora de volta no topo, com as alturas de agora.
    pub fn rolagem(&self, alturas: &Alturas) -> f64 {
        alturas.topo(self.item) + self.dentro.min(alturas.altura(self.item))
    }
}

/// Para onde rolar depois que as alturas mudaram (item medido, resposta crescendo, item
/// novo): no fim continua no fim; livre mantém a âncora.
pub fn rolagem_depois(
    seguir: Seguir,
    ancora: Option<Ancora>,
    alturas: &Alturas,
    visivel: f64,
) -> f64 {
    match (seguir, ancora) {
        (Seguir::Livre, Some(a)) => a.rolagem(alturas),
        _ => (alturas.total() - visivel).max(0.0),
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    fn com(alturas: &[f64], estimada: f64) -> Alturas {
        let mut a = Alturas::nova(estimada);
        a.ajustar(alturas.len());
        for (i, h) in alturas.iter().enumerate() {
            a.medir(i, *h);
        }
        a
    }

    #[test]
    fn janela_cobre_so_o_que_aparece_e_a_folga() {
        let a = com(&[100.0; 50], 100.0);
        let j = janela(&a, 1000.0, 300.0, 100.0);
        // Topo em 900 (item 9) até 1400 (item 14 inclusive).
        assert_eq!((j.inicio, j.fim), (9, 15));
        assert_eq!(j.espaco_antes, 900.0);
        assert_eq!(j.espaco_depois, 3500.0);
        assert_eq!(
            j.espaco_antes + a.topo(j.fim) - a.topo(j.inicio) + j.espaco_depois,
            a.total()
        );
    }

    #[test]
    fn janela_nas_pontas() {
        let a = com(&[50.0, 400.0, 50.0], 80.0);
        assert_eq!(
            janela(&a, 0.0, 100.0, 0.0),
            Janela {
                inicio: 0,
                fim: 2,
                espaco_antes: 0.0,
                espaco_depois: 50.0
            }
        );
        let fim = janela(&a, 10_000.0, 100.0, 0.0);
        assert_eq!((fim.inicio, fim.fim), (2, 3));
        assert_eq!(
            janela(&Alturas::nova(80.0), 0.0, 500.0, 0.0),
            Janela::toda(&Alturas::nova(80.0))
        );
    }

    #[test]
    fn so_segue_o_fim_quem_esta_no_fim() {
        // No fim, segue, venha de onde vier.
        assert_eq!(Seguir::Livre.apos_rolar(false, true), Seguir::Fim);
        assert_eq!(Seguir::Fim.apos_rolar(true, true), Seguir::Fim);
        // Subiu e saiu do fim: para de seguir.
        assert_eq!(Seguir::Fim.apos_rolar(true, false), Seguir::Livre);
        // A resposta cresceu antes do evento da nossa descida: continua seguindo.
        assert_eq!(Seguir::Fim.apos_rolar(false, false), Seguir::Fim);
        // Quem já estava lendo acima continua parado.
        assert_eq!(Seguir::Livre.apos_rolar(false, false), Seguir::Livre);
    }

    #[test]
    fn subida_no_mesmo_quadro_da_nossa_descida_conta() {
        // Descemos até 900 e a pessoa subiu ao começo antes do primeiro evento.
        let mut r = Rolagem::nova();
        r.rolamos(900.0);
        r.evento(0.0, false);
        assert_eq!(r.seguir, Seguir::Livre);
        // Só a nossa descida, com a resposta crescendo antes do evento: continua seguindo.
        let mut r = Rolagem::nova();
        r.rolamos(900.0);
        r.evento(900.0, false);
        assert_eq!(r.seguir, Seguir::Fim);
    }

    #[test]
    fn item_acima_que_cresce_nao_faz_a_leitura_pular() {
        let mut a = com(&[100.0; 20], 100.0);
        // A pessoa lê a partir do meio do item 10.
        let ancora = Ancora::de(&a, 1050.0).unwrap();
        assert_eq!(
            ancora,
            Ancora {
                item: 10,
                dentro: 50.0
            }
        );
        // Um item acima foi medido maior (imagem carregou).
        assert_eq!(a.medir(3, 340.0), 240.0);
        let nova = rolagem_depois(Seguir::Livre, Some(ancora), &a, 400.0);
        assert_eq!(nova, 1290.0);
        assert_eq!(Ancora::de(&a, nova), Some(ancora));
    }

    #[test]
    fn no_fim_a_resposta_que_cresce_continua_visivel() {
        let mut a = com(&[100.0; 10], 100.0);
        a.medir(9, 600.0);
        assert_eq!(rolagem_depois(Seguir::Fim, None, &a, 400.0), 1100.0);
        // Lista menor que a tela: rolagem zero.
        assert_eq!(
            rolagem_depois(Seguir::Fim, None, &com(&[10.0], 10.0), 400.0),
            0.0
        );
    }

    #[test]
    fn conversa_refeita_encolhe_e_cresce_sem_perder_medidas() {
        let mut a = com(&[30.0, 40.0, 50.0], 100.0);
        a.ajustar(2);
        assert_eq!(a.total(), 70.0);
        a.ajustar(4);
        assert_eq!(a.total(), 270.0);
        assert_eq!(a.medir(99, 10.0), 0.0);
    }

    /// Propriedade: para qualquer lista, rolagem e tela, a janela começa antes do topo visível,
    /// termina depois do fundo visível e os espaços somam a altura do que ficou de fora.
    #[test]
    fn janela_sempre_cobre_a_tela() {
        let mut semente = 0x9e37_79b9_7f4a_7c15_u64;
        let mut proximo = move |teto: u64| {
            semente ^= semente << 13;
            semente ^= semente >> 7;
            semente ^= semente << 17;
            semente % teto
        };
        for _ in 0..500 {
            let n = proximo(60) as usize + 1;
            let hs: Vec<f64> = (0..n).map(|_| (proximo(500) + 1) as f64).collect();
            let a = com(&hs, 90.0);
            let rolagem = proximo(a.total() as u64 + 1) as f64;
            let visivel = (proximo(900) + 1) as f64;
            let j = janela(&a, rolagem, visivel, 50.0);
            assert!(j.inicio < j.fim && j.fim <= n, "{j:?}");
            assert!(
                a.topo(j.inicio) <= (rolagem - 50.0).max(0.0) + 1e-9,
                "{j:?}"
            );
            let fundo = (rolagem + visivel + 50.0).min(a.total());
            assert!(a.topo(j.fim) >= fundo - 1e-9 || j.fim == n, "{j:?}");
            assert!(
                (j.espaco_antes + a.topo(j.fim) - a.topo(j.inicio) + j.espaco_depois - a.total())
                    .abs()
                    < 1e-6
            );
        }
    }
}
