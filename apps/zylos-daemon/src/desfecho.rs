//! F71.9 e F71.10: desfecho tipado por sentinela e detector de travado por impressão.

use std::path::Path;

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Como um processo terminou. Quem chama olha isto ou o código de saída, nunca o texto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Desfecho {
    /// Deu certo.
    Ok,
    /// Já há outro no lugar.
    Conflito,
    /// Tentou o que podia e desistiu.
    TentativasEsgotadas,
    /// O mesmo defeito se repetiu, igual.
    Travado,
    /// O resto.
    Falha,
}

impl Desfecho {
    /// O código de saída do processo.
    pub fn codigo(self) -> i32 {
        match self {
            Desfecho::Ok => 0,
            Desfecho::Falha => 1,
            Desfecho::Conflito => 10,
            Desfecho::TentativasEsgotadas => 11,
            Desfecho::Travado => 12,
        }
    }

    /// O desfecho carregado no erro; sem ele, falha comum.
    pub fn de_erro(e: &anyhow::Error) -> Self {
        e.chain()
            .find_map(|c| c.downcast_ref::<ErroDesfecho>())
            .map_or(Self::Falha, |e| e.desfecho)
    }
}

/// Um erro com desfecho tipado.
#[derive(Debug, thiserror::Error)]
#[error("{mensagem}")]
pub struct ErroDesfecho {
    /// O desfecho.
    pub desfecho: Desfecho,
    /// O texto para pessoas.
    pub mensagem: String,
}

impl ErroDesfecho {
    /// Um erro com este desfecho.
    pub fn novo(desfecho: Desfecho, mensagem: impl Into<String>) -> Self {
        Self {
            desfecho,
            mensagem: mensagem.into(),
        }
    }
}

/// Sondas iguais seguidas para dizer que travou.
pub const REPETICOES_PADRAO: u32 = 3;

/// O que uma sonda viu.
#[derive(Debug, Clone, PartialEq)]
pub enum Sonda {
    /// Tudo certo.
    Livre,
    /// Defeito, com a prova.
    Violacao { evidencia: String },
    /// Não deu para saber: não conta contra nem a favor.
    SemResposta { motivo: String },
}

/// O que o detector lembra entre uma sonda e outra.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct EstadoDetector {
    /// De quem é o estado (o pid do gateway): o de outro processo não vale para este.
    #[serde(default)]
    pub alvo: String,
    /// Impressão da última prova.
    #[serde(default)]
    pub impressao: Option<String>,
    /// Quantas vezes seguidas ela veio igual.
    #[serde(default)]
    pub seguidas: u32,
}

/// O que concluir da sonda.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Veredito {
    /// Livre.
    Livre,
    /// Há defeito ou dúvida, mas ainda muda: esperar.
    Ocupado,
    /// O mesmo defeito, igual, vezes demais.
    Travado,
}

/// A impressão da prova: provas iguais dão impressões iguais.
pub fn impressao(evidencia: &str) -> String {
    Sha256::digest(evidencia.as_bytes())
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

impl EstadoDetector {
    /// Junta mais uma sonda ao que já se sabe.
    pub fn observar(&mut self, s: &Sonda, repeticoes: u32) -> Veredito {
        match s {
            Sonda::Livre => {
                self.impressao = None;
                self.seguidas = 0;
                Veredito::Livre
            }
            Sonda::SemResposta { .. } => Veredito::Ocupado,
            Sonda::Violacao { evidencia } => {
                let atual = impressao(evidencia);
                if self.impressao.as_deref() == Some(atual.as_str()) {
                    self.seguidas = self.seguidas.saturating_add(1);
                } else {
                    self.impressao = Some(atual);
                    self.seguidas = 1;
                }
                if self.seguidas >= repeticoes.max(1) {
                    Veredito::Travado
                } else {
                    Veredito::Ocupado
                }
            }
        }
    }

    /// O estado guardado; ausente ou estragado, começa do zero.
    pub fn ler(caminho: &Path) -> Self {
        std::fs::read_to_string(caminho)
            .ok()
            .and_then(|texto| serde_json::from_str(&texto).ok())
            .unwrap_or_default()
    }

    /// O estado guardado deste alvo; o de outro alvo começa do zero.
    pub fn ler_de(caminho: &Path, alvo: &str) -> Self {
        let lido = Self::ler(caminho);
        if lido.alvo == alvo {
            return lido;
        }
        Self {
            alvo: alvo.to_string(),
            ..Self::default()
        }
    }

    /// Grava por troca de arquivo, para nunca ficar pela metade.
    pub fn gravar(&self, caminho: &Path) -> std::io::Result<()> {
        let texto = serde_json::to_string(self).map_err(std::io::Error::other)?;
        let mut temporario = caminho.to_path_buf();
        temporario.set_extension("tmp");
        std::fs::write(&temporario, texto)?;
        std::fs::rename(&temporario, caminho)?;
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn codigos_fixos() {
        assert_eq!(Desfecho::Ok.codigo(), 0);
        assert_eq!(Desfecho::Falha.codigo(), 1);
        assert_eq!(Desfecho::Conflito.codigo(), 10);
        assert_eq!(Desfecho::TentativasEsgotadas.codigo(), 11);
        assert_eq!(Desfecho::Travado.codigo(), 12);
    }

    #[test]
    fn de_erro_acha_sentinela_embrulhada() {
        let erro = ErroDesfecho::novo(Desfecho::Conflito, "versão antiga");
        let erro = anyhow::Error::new(erro).context("salvando registro");
        assert_eq!(Desfecho::de_erro(&erro), Desfecho::Conflito);
    }

    #[test]
    fn de_erro_mensagem_livre_nao_importa() {
        let erro = ErroDesfecho::novo(Desfecho::Travado, "qualquer texto");
        let erro = anyhow::Error::new(erro).context("outro contexto");
        assert_eq!(Desfecho::de_erro(&erro), Desfecho::Travado);
    }

    #[test]
    fn de_erro_sem_sentinela_e_falha() {
        let erro = anyhow::anyhow!("falha comum");
        assert_eq!(Desfecho::de_erro(&erro), Desfecho::Falha);
    }

    #[test]
    fn de_erro_primeiro_achado_vale() {
        let erro = ErroDesfecho::novo(Desfecho::Conflito, "primeiro");
        let erro = anyhow::Error::new(erro).context("camada");
        let erro = erro.context("camada externa");
        assert_eq!(Desfecho::de_erro(&erro), Desfecho::Conflito);
    }

    #[test]
    fn impressao_e_sha256_hex() {
        assert_eq!(
            impressao("abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
    }

    #[test]
    fn violacao_igual_tres_vezes_escala() {
        let mut estado = EstadoDetector::default();
        let sonda = Sonda::Violacao {
            evidencia: "mesmo conteúdo".to_string(),
        };
        assert_eq!(
            estado.observar(&sonda, REPETICOES_PADRAO),
            Veredito::Ocupado
        );
        assert_eq!(
            estado.observar(&sonda, REPETICOES_PADRAO),
            Veredito::Ocupado
        );
        assert_eq!(
            estado.observar(&sonda, REPETICOES_PADRAO),
            Veredito::Travado
        );
    }

    #[test]
    fn evidencia_mudando_nunca_escala_em_20() {
        let mut estado = EstadoDetector::default();
        for i in 0..20 {
            let sonda = Sonda::Violacao {
                evidencia: format!("versão {i}"),
            };
            assert_eq!(
                estado.observar(&sonda, REPETICOES_PADRAO),
                Veredito::Ocupado
            );
        }
    }

    #[test]
    fn sem_resposta_no_meio_nao_adianta_nem_atrasa() {
        let mut estado = EstadoDetector::default();
        let sonda = Sonda::Violacao {
            evidencia: "bloqueio".to_string(),
        };
        assert_eq!(
            estado.observar(&sonda, REPETICOES_PADRAO),
            Veredito::Ocupado
        );
        let falha = Sonda::SemResposta {
            motivo: "timeout".to_string(),
        };
        assert_eq!(
            estado.observar(&falha, REPETICOES_PADRAO),
            Veredito::Ocupado
        );
        assert_eq!(
            estado.observar(&sonda, REPETICOES_PADRAO),
            Veredito::Ocupado
        );
        assert_eq!(
            estado.observar(&sonda, REPETICOES_PADRAO),
            Veredito::Travado
        );
    }

    #[test]
    fn livre_zera_estado() {
        let mut estado = EstadoDetector::default();
        let sonda = Sonda::Violacao {
            evidencia: "x".to_string(),
        };
        let _ = estado.observar(&sonda, REPETICOES_PADRAO);
        assert_eq!(
            estado.observar(&Sonda::Livre, REPETICOES_PADRAO),
            Veredito::Livre
        );
        assert_eq!(estado.impressao, None);
        assert_eq!(estado.seguidas, 0);
    }

    #[test]
    fn violacao_diferente_recomeca_em_um() {
        let mut estado = EstadoDetector::default();
        let a = Sonda::Violacao {
            evidencia: "a".to_string(),
        };
        let b = Sonda::Violacao {
            evidencia: "b".to_string(),
        };
        let _ = estado.observar(&a, REPETICOES_PADRAO);
        let _ = estado.observar(&a, REPETICOES_PADRAO);
        assert_eq!(estado.observar(&b, REPETICOES_PADRAO), Veredito::Ocupado);
        assert_eq!(estado.seguidas, 1);
    }

    #[test]
    fn estado_sobrevive_a_gravar_e_ler() {
        let caminho =
            std::env::temp_dir().join(format!("zylos-detector-{}.json", std::process::id()));
        let mut estado = EstadoDetector::default();
        let sonda = Sonda::Violacao {
            evidencia: "persistente".to_string(),
        };
        let _ = estado.observar(&sonda, REPETICOES_PADRAO);
        estado.gravar(&caminho).unwrap();
        let lido = EstadoDetector::ler(&caminho);
        assert_eq!(lido, estado);
        let _ = std::fs::remove_file(&caminho);
    }

    #[test]
    fn estado_de_outro_processo_nao_vale() {
        let pasta = tempfile::tempdir().unwrap();
        let caminho = pasta.path().join("detector.json");
        let mut velho = EstadoDetector::ler_de(&caminho, "10");
        let erro = Sonda::Violacao {
            evidencia: "HTTP 500".to_string(),
        };
        let _ = velho.observar(&erro, REPETICOES_PADRAO);
        velho.gravar(&caminho).unwrap();
        assert_eq!(EstadoDetector::ler_de(&caminho, "10").seguidas, 1);
        assert_eq!(EstadoDetector::ler_de(&caminho, "11").seguidas, 0);
    }

    #[test]
    fn ler_ausente_e_padrao() {
        let caminho = std::env::temp_dir().join("zylos-detector-inexistente.json");
        assert_eq!(EstadoDetector::ler(&caminho), EstadoDetector::default());
    }
}
