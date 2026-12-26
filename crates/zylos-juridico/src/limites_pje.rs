//! F86.2: o tamanho máximo de cada arquivo no PJe do TJES, com a fonte e a data de cada número.
//! São os achados no estudo de 25/12/2026; nenhum veio do ato que os fixa, por isso a tela
//! mostra a fonte e pede para conferir no PJe antes do primeiro uso.

use serde::{Deserialize, Serialize};

use crate::pasta_protocolo::{Especie, Papel};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limite {
    pub bytes: u64,
    pub fonte: String,
    pub data: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limites {
    pub peticao_pdf: Limite,
    pub anexo_pdf: Limite,
    pub audio: Limite,
    pub video: Limite,
}

impl Limites {
    pub fn tjes() -> Self {
        let limite = |bytes, fonte: &str, data: &str| Limite {
            bytes,
            fonte: fonte.into(),
            data: data.into(),
        };
        const COMUNICADO: &str = "comunicado do TJES aos usuários externos";
        const FAQ: &str = "perguntas frequentes do PJe do TJES";
        // MB decimal: se o tribunal contar em MiB, sobra folga em vez de faltar.
        Self {
            peticao_pdf: limite(1_500_000, COMUNICADO, "13/09/2022"),
            anexo_pdf: limite(3_000_000, COMUNICADO, "13/09/2022"),
            audio: limite(10_000_000, FAQ, "sem data"),
            video: limite(10_000_000, FAQ, "sem data"),
        }
    }

    pub fn de(&self, papel: Papel, especie: Especie) -> &Limite {
        match (especie, papel) {
            (Especie::Pdf, Papel::Peticao) => &self.peticao_pdf,
            (Especie::Pdf, Papel::Anexo) => &self.anexo_pdf,
            (Especie::Audio, _) => &self.audio,
            (Especie::Video, _) => &self.video,
        }
    }
}

/// Os limites que valem para um escritório. Enquanto ninguém os confere na tela do PJe,
/// `conferido_por` é `None` e nenhum protocolo pode ser marcado como conferido.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LimitesEmUso {
    pub limites: Limites,
    pub conferido_por: Option<String>,
    pub quando: Option<String>,
}
