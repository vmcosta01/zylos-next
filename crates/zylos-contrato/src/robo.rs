//! O robô de cada bot (F49.20): forma e cor. O gateway decide qual é o de cada um e a tela
//! desenha; as tabelas ficam aqui para os dois usarem os mesmos ids.

use std::collections::HashSet;

/// Uma forma de robô. O desenho fica no cockpit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Forma {
    /// Id gravado e trocado pela API.
    pub id: &'static str,
    /// Nome em português.
    pub nome: &'static str,
    /// Nome em inglês.
    pub nome_en: &'static str,
}

const fn forma(id: &'static str, nome: &'static str, nome_en: &'static str) -> Forma {
    Forma { id, nome, nome_en }
}

/// As formas, na ordem em que aparecem na tela de escolha.
pub const FORMAS: [Forma; 12] = [
    forma("pinguim", "Pinguim", "Waddle"),
    forma("gota", "Gota", "Drop"),
    forma("nuvem", "Nuvem", "Cloud"),
    forma("feijao", "Feijão", "Bean"),
    forma("onigiri", "Onigiri", "Onigiri"),
    forma("amendoim", "Amendoim", "Peanut"),
    forma("seixo", "Seixo", "Pebble"),
    forma("quadrado", "Quadrado", "Square"),
    forma("gelatina", "Gelatina", "Jelly"),
    forma("gema", "Gema", "Gem"),
    forma("engrenagem", "Engrenagem", "Gear"),
    forma("coracao", "Coração", "Heart"),
];

/// Uma cor de robô.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Cor {
    /// Id gravado e trocado pela API.
    pub id: &'static str,
    /// Nome em português.
    pub nome: &'static str,
    /// Nome em inglês.
    pub nome_en: &'static str,
    /// Cor em `#rrggbb`.
    pub hex: &'static str,
}

const fn cor(
    id: &'static str,
    nome: &'static str,
    nome_en: &'static str,
    hex: &'static str,
) -> Cor {
    Cor {
        id,
        nome,
        nome_en,
        hex,
    }
}

/// As cores, na ordem em que aparecem na tela de escolha.
pub const CORES: [Cor; 11] = [
    cor("claro", "Claro", "Light", "#f5f5f5"),
    cor("marrom", "Marrom", "Brown", "#9a6b3f"),
    cor("vermelho", "Vermelho", "Red", "#e5484d"),
    cor("laranja", "Laranja", "Orange", "#e8702e"),
    cor("amarelo", "Amarelo", "Yellow", "#e9a23b"),
    cor("verde", "Verde", "Green", "#4cc06a"),
    cor("turquesa", "Turquesa", "Teal", "#4fb5a5"),
    cor("azul", "Azul", "Blue", "#3b82f6"),
    cor("roxo", "Roxo", "Purple", "#8b5cf6"),
    cor("rosa", "Rosa", "Pink", "#e64a9c"),
    cor("cinza", "Cinza", "Gray", "#7a7a7a"),
];

/// Quantos robôs diferentes existem.
const TOTAL: usize = FORMAS.len() * CORES.len();

/// O robô de um bot: uma forma e uma cor das tabelas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Robo {
    forma: usize,
    cor: usize,
}

impl Robo {
    /// O robô com estes ids; `None` se algum não existe.
    pub fn novo(forma: &str, cor: &str) -> Option<Self> {
        Some(Self {
            forma: FORMAS.iter().position(|f| f.id == forma)?,
            cor: CORES.iter().position(|c| c.id == cor)?,
        })
    }

    /// A forma.
    pub fn forma(self) -> &'static Forma {
        &FORMAS[self.forma]
    }

    /// A cor.
    pub fn cor(self) -> &'static Cor {
        &CORES[self.cor]
    }

    /// Posição da forma em [`FORMAS`].
    pub fn indice_da_forma(self) -> usize {
        self.forma
    }

    /// O robô de quem não escolheu nenhum: sempre o mesmo para o mesmo nome, em qualquer
    /// máquina (FNV-1a de 64 bits com a mistura final do splitmix64).
    pub fn automatico(nome: &str) -> Self {
        let mut z = nome.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
        });
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^= z >> 31;
        let indice = (z % TOTAL as u64) as usize;
        Self {
            forma: indice % FORMAS.len(),
            cor: indice / FORMAS.len(),
        }
    }

    /// O próximo robô, com outra forma e outra cor. Como 12 e 11 não têm divisor comum, o
    /// ciclo passa por todas as combinações.
    fn seguinte(self) -> Self {
        Self {
            forma: (self.forma + 1) % FORMAS.len(),
            cor: (self.cor + 1) % CORES.len(),
        }
    }
}

/// Um robô para cada bot (nome, robô escolhido pela pessoa), na ordem da entrada.
///
/// O escolhido vale sempre, mesmo repetido. Os outros recebem o automático do nome ou, se
/// ele já é de alguém, o próximo livre; só repete com mais bots do que robôs.
pub fn distribuir<'a>(bots: impl IntoIterator<Item = (&'a str, Option<Robo>)>) -> Vec<Robo> {
    let bots: Vec<_> = bots.into_iter().collect();
    let mut usados: HashSet<Robo> = bots
        .iter()
        .filter_map(|(_, escolhido)| *escolhido)
        .collect();
    bots.into_iter()
        .map(|(nome, escolhido)| {
            escolhido.unwrap_or_else(|| {
                let primeiro = Robo::automatico(nome);
                let robo = std::iter::successors(Some(primeiro), |r| Some(r.seguinte()))
                    .take(TOTAL)
                    .find(|r| !usados.contains(r))
                    .unwrap_or(primeiro);
                usados.insert(robo);
                robo
            })
        })
        .collect()
}

#[cfg(test)]
mod testes {
    use super::*;

    fn nomes(n: usize) -> Vec<String> {
        (0..n).map(|i| format!("bot-{i}")).collect()
    }

    fn sem_escolha(nomes: &[String]) -> Vec<Robo> {
        distribuir(nomes.iter().map(|n| (n.as_str(), None)))
    }

    #[test]
    fn ids_sao_unicos_e_o_desconhecido_e_recusado() {
        let formas: HashSet<_> = FORMAS.iter().map(|f| f.id).collect();
        let cores: HashSet<_> = CORES.iter().map(|c| c.id).collect();
        assert_eq!((formas.len(), cores.len()), (12, 11));
        let r = Robo::novo("gota", "azul").unwrap();
        assert_eq!((r.forma().id, r.cor().id), ("gota", "azul"));
        assert_eq!(Robo::novo("dragao", "azul"), None);
        assert_eq!(Robo::novo("gota", "dourado"), None);
    }

    #[test]
    fn o_automatico_nao_muda_de_uma_versao_para_outra() {
        // Valores gravados: se mudarem, todos os bots trocam de robô.
        let ids = |n: &str| {
            let r = Robo::automatico(n);
            (r.forma().id, r.cor().id)
        };
        assert_eq!(ids(""), ("feijao", "turquesa"));
        assert_eq!(ids("zylos"), ("gema", "roxo"));
    }

    #[test]
    fn o_ciclo_passa_por_todos() {
        let inicio = Robo::automatico("x");
        let vistos: HashSet<_> = std::iter::successors(Some(inicio), |r| Some(r.seguinte()))
            .take(TOTAL)
            .collect();
        assert_eq!(vistos.len(), TOTAL);
    }

    #[test]
    fn cada_bot_tem_o_seu_ate_acabarem_os_robos() {
        let unicos = |n| {
            sem_escolha(&nomes(n))
                .into_iter()
                .collect::<HashSet<_>>()
                .len()
        };
        assert_eq!(unicos(TOTAL), TOTAL);
        assert_eq!(sem_escolha(&nomes(200)).len(), 200);
        assert_eq!(unicos(200), TOTAL);
    }

    #[test]
    fn o_escolhido_vale_mesmo_repetido_e_ninguem_mais_o_recebe() {
        let meu = Robo::automatico("a");
        let r = distribuir([("a", None), ("b", Some(meu)), ("c", Some(meu))]);
        assert_eq!(r[1..], [meu, meu]);
        assert_ne!(r[0], meu);
    }
}
