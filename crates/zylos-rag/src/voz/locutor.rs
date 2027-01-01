//! As sete vozes atrás de uma porta só: o que baixar, o que já está pronto e quem fala.

use std::path::{Path, PathBuf};

use zylos_contrato::voz::{Programa, Timbre};

use super::{cortar, fonemas, kitten, loudr, nao_baixada, onnx, pokka, por_extenso, wav};
use super::{ErroVoz, Voz, TAXA_NOVAS};
use crate::embeddings_onnx::{garantir_arquivos, pasta_modelos, ArquivoModelo};

/// Um download: a pasta (também o id), o endereço e os arquivos.
type Pacote = (&'static str, &'static str, &'static [ArquivoModelo]);

/// `None` é a Faber, que tem o seu próprio download.
fn pacote(programa: Programa) -> Option<Pacote> {
    match programa {
        Programa::Faber => None,
        Programa::Kitten => Some(("voz-kitten", kitten::URL, &kitten::ARQUIVOS)),
        Programa::Pokka => Some(("voz-pokka", pokka::URL, &pokka::ARQUIVOS)),
        Programa::Loudr => Some(("voz-loudr", loudr::URL, &loudr::ARQUIVOS)),
    }
}

fn usa_onnx(programa: Programa) -> bool {
    matches!(programa, Programa::Kitten | Programa::Loudr)
}

/// Onde ficam os arquivos do programa.
pub fn pasta(programa: Programa, ambiente: &dyn Fn(&str) -> Option<String>) -> PathBuf {
    match pacote(programa) {
        Some((id, ..)) => pasta_modelos(ambiente).join(id),
        None => super::pasta(ambiente),
    }
}

/// Tudo o que o programa precisa já foi baixado?
pub fn presente(programa: Programa, ambiente: &dyn Fn(&str) -> Option<String>) -> bool {
    let pasta = pasta(programa, ambiente);
    let Some((_, _, arquivos)) = pacote(programa) else {
        return super::presente(&pasta);
    };
    let inteiro = |a: &ArquivoModelo| {
        std::fs::metadata(pasta.join(a.nome)).is_ok_and(|m| m.is_file() && m.len() == a.bytes)
    };
    arquivos.iter().all(inteiro) && (!usa_onnx(programa) || onnx::presente(&onnx::pasta(ambiente)))
}

/// Quantos MB do programa já estão no disco, contando o arquivo que ainda está chegando.
pub fn megabytes_no_disco(programa: Programa, ambiente: &dyn Fn(&str) -> Option<String>) -> u32 {
    let Some((_, _, arquivos)) = pacote(programa) else {
        return 0;
    };
    let pasta = pasta(programa, ambiente);
    let tamanho = |p: &Path| std::fs::metadata(p).ok().map(|m| m.len());
    let bytes: u64 = arquivos
        .iter()
        .map(|a| pasta.join(a.nome))
        .filter_map(|p| tamanho(&p).or_else(|| tamanho(&p.with_extension("parcial"))))
        .sum();
    (bytes / 1_000_000) as u32
}

/// Baixa o que falta, conferindo o SHA-256 de cada arquivo.
pub async fn baixar(
    programa: Programa,
    ambiente: &(dyn Fn(&str) -> Option<String> + Sync),
) -> Result<(), String> {
    let pasta = pasta(programa, ambiente);
    let Some((id, url, arquivos)) = pacote(programa) else {
        return super::baixar(&pasta).await;
    };
    if usa_onnx(programa) {
        onnx::baixar(&onnx::pasta(ambiente)).await?;
    }
    garantir_arquivos(id, &pasta, url, true, arquivos).await
}

/// Um programa de voz carregado.
pub enum Locutor {
    Faber(Box<Voz>),
    Kitten(Box<kitten::Kitten>),
    Pokka(Box<pokka::Pokka>),
    Loudr(Box<loudr::Loudr>),
}

impl Locutor {
    /// Lê o programa do disco. Leva de um a cinco segundos.
    pub fn carregar(
        programa: Programa,
        ambiente: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Locutor, ErroVoz> {
        if !presente(programa, ambiente) {
            return Err(nao_baixada());
        }
        if usa_onnx(programa) {
            onnx::ligar(&onnx::pasta(ambiente))?;
        }
        let pasta = pasta(programa, ambiente);
        let espeak = || super::programa_espeak(ambiente);
        Ok(match programa {
            Programa::Faber => Locutor::Faber(Box::new(Voz::carregar(&pasta, espeak())?)),
            Programa::Kitten => {
                Locutor::Kitten(Box::new(kitten::Kitten::carregar(&pasta, espeak())?))
            }
            Programa::Pokka => Locutor::Pokka(Box::new(pokka::Pokka::carregar(&pasta)?)),
            Programa::Loudr => Locutor::Loudr(Box::new(loudr::Loudr::carregar(&pasta)?)),
        })
    }

    /// Fala um texto comum em português: devolve um WAV mono de 16 bits. Bloqueia a thread.
    /// O timbre tem de ser do programa carregado.
    pub fn falar(&mut self, timbre: Timbre, texto: &str) -> Result<Vec<u8>, ErroVoz> {
        if let Locutor::Faber(voz) = self {
            return voz.falar(texto);
        }
        let texto = por_extenso::por_extenso(texto);
        let texto = cortar(&texto);
        if !texto.contains(char::is_alphanumeric) {
            return Err(ErroVoz::Falhou("não há texto para falar".into()));
        }
        let som = match self {
            Locutor::Kitten(k) => k.falar(timbre.id, &fonemas::frases(texto)),
            Locutor::Loudr(l) => l.falar(timbre.id, texto),
            Locutor::Pokka(p) => p.falar(texto),
            Locutor::Faber(_) => Ok(Vec::new()),
        }?;
        Ok(wav(&som, TAXA_NOVAS))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use zylos_contrato::voz::TIMBRES;

    #[test]
    fn sem_baixar_nada_esta_pronto_e_o_erro_diz_o_que_falta() {
        let d = tempfile::tempdir().unwrap();
        let onde = d.path().display().to_string();
        let ambiente = |n: &str| (n == "ZYLOS_MODELOS_DIR").then(|| onde.clone());
        for t in TIMBRES {
            assert!(!presente(t.programa, &ambiente), "{}", t.id);
            assert!(matches!(
                Locutor::carregar(t.programa, &ambiente),
                Err(ErroVoz::Falta(_))
            ));
        }
    }

    #[test]
    fn o_tamanho_mostrado_na_tela_e_o_do_download() {
        for t in TIMBRES {
            let Some((_, _, arquivos)) = pacote(t.programa) else {
                continue;
            };
            let bytes: u64 = arquivos.iter().map(|a| a.bytes).sum();
            assert_eq!(u64::from(t.programa.megabytes()), bytes.div_ceil(1_000_000));
        }
    }
}
