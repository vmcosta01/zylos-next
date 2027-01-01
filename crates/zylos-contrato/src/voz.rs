//! As vozes que um bot pode ter. O gateway fala com elas e a tela mostra a lista; o id é o que
//! fica gravado no bot e vai na API.

/// O programa que faz a voz. Vozes do mesmo programa dividem o mesmo download.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Programa {
    /// Faber (Piper).
    Faber,
    /// Kitten TTS 2 mini.
    Kitten,
    /// Pokka.
    Pokka,
    /// loudr-1-turbo.
    Loudr,
}

impl Programa {
    /// Quanto se baixa na primeira vez, em MB, sem o motor ONNX que Kitten e loudr dividem.
    pub const fn megabytes(self) -> u32 {
        match self {
            Programa::Faber => 98,
            Programa::Kitten => 90,
            Programa::Pokka => 488,
            Programa::Loudr => 2_438,
        }
    }
}

/// Uma voz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Timbre {
    /// Id gravado e trocado pela API.
    pub id: &'static str,
    /// Nome mostrado, igual nas duas línguas.
    pub nome: &'static str,
    /// Descrição em português.
    pub descricao: &'static str,
    /// Descrição em inglês.
    pub descricao_en: &'static str,
    /// Quem faz a voz.
    pub programa: Programa,
}

const fn homem(id: &'static str, nome: &'static str, programa: Programa) -> Timbre {
    Timbre {
        id,
        nome,
        descricao: "voz de homem",
        descricao_en: "male voice",
        programa,
    }
}

const fn mulher(id: &'static str, nome: &'static str, programa: Programa) -> Timbre {
    Timbre {
        id,
        nome,
        descricao: "voz de mulher",
        descricao_en: "female voice",
        programa,
    }
}

/// A voz de quem não escolheu nenhuma.
pub const PADRAO: Timbre = homem("faber", "Faber", Programa::Faber);

/// Todas as vozes, na ordem da tela.
pub const TIMBRES: [Timbre; 7] = [
    PADRAO,
    mulher("ines", "Inês", Programa::Loudr),
    homem("caio", "Caio", Programa::Loudr),
    homem("rafael", "Rafael", Programa::Loudr),
    homem("pokka", "Pokka", Programa::Pokka),
    mulher("grace", "Grace", Programa::Kitten),
    homem("thiago", "Thiago", Programa::Kitten),
];

/// A voz com esse id.
pub fn timbre(id: &str) -> Option<Timbre> {
    TIMBRES.into_iter().find(|t| t.id == id)
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn ids_unicos_e_o_padrao_na_lista() {
        for (i, t) in TIMBRES.iter().enumerate() {
            assert!(TIMBRES[..i].iter().all(|o| o.id != t.id), "{}", t.id);
            assert_eq!(timbre(t.id), Some(*t));
        }
        assert_eq!(TIMBRES[0], PADRAO);
        assert_eq!(timbre("ninguem"), None);
    }
}
