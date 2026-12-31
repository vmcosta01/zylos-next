//! O arquivo do modelo visto direto na memória do sistema, sem cópia.
//!
//! O sistema já guarda na RAM o que foi lido do arquivo. Copiar cada especialista dali para
//! um bloco do motor custava mais do que a conta dele: com o arquivo mapeado, a conta lê os
//! pesos onde eles já estão.

use std::fs::File;
use std::ops::{Deref, Range};
use std::sync::Arc;

use memmap2::Mmap;

/// Tamanho da página de memória nos sistemas em que o motor roda (múltiplo dele também serve).
const PAGINA: usize = 4096;

/// Um arquivo inteiro mapeado, só para leitura.
#[derive(Debug)]
pub struct Mapa(Mmap);

impl Mapa {
    /// Mapeia `arquivo`. Nada é lido ainda.
    ///
    /// Se o disco falhar numa página que o sistema já tinha tirado da RAM, o processo cai: não
    /// há como devolver erro no meio da conta.
    #[allow(unsafe_code, reason = "mapear arquivo é unsafe em qualquer biblioteca")]
    pub fn abrir(arquivo: &File) -> std::io::Result<Arc<Self>> {
        // SAFETY: o mapa é só de leitura. O arquivo do modelo não é alterado enquanto o motor
        // roda; o Windows nem deixa encurtá-lo com um mapa aberto.
        let mapa = unsafe { Mmap::map(arquivo)? };
        Ok(Arc::new(Self(mapa)))
    }

    /// Lê `faixa` para a RAM e a devolve. `None` se ela não cabe no arquivo ou se a leitura
    /// falhou.
    pub fn trazer(self: &Arc<Self>, faixa: Range<usize>) -> Option<Fatia> {
        let bytes = self.0.get(faixa.clone())?;
        #[cfg(target_os = "linux")]
        {
            use memmap2::Advice::{PopulateRead, WillNeed};
            // O primeiro pede a leitura toda de uma vez; o segundo espera por ela.
            let _ = self.0.advise_range(WillNeed, faixa.start, bytes.len());
            match self.0.advise_range(PopulateRead, faixa.start, bytes.len()) {
                Ok(()) => {}
                // Núcleo antigo, que não conhece o pedido.
                Err(e) if e.kind() == std::io::ErrorKind::InvalidInput => tocar(bytes),
                Err(_) => return None,
            }
        }
        #[cfg(windows)]
        janelas::pedir(bytes);
        #[cfg(not(target_os = "linux"))]
        tocar(bytes);
        Some(Fatia {
            mapa: Arc::clone(self),
            faixa,
        })
    }

    /// Avisa o sistema que o motor não precisa mais de `faixa` por perto. Os bytes continuam
    /// valendo: se alguém os ler de novo, o sistema os traz de volta.
    fn soltar(&self, faixa: &Range<usize>) {
        // Só páginas inteiras: as das pontas podem ser também do vizinho.
        let inicio = faixa.start.next_multiple_of(PAGINA);
        let fim = faixa.end / PAGINA * PAGINA;
        if inicio >= fim {
            return;
        }
        #[cfg(target_os = "linux")]
        #[allow(unsafe_code, reason = "aviso de uso de memória ao sistema")]
        // SAFETY: num mapa de arquivo só de leitura, a página solta volta com os mesmos bytes.
        let _ = unsafe {
            self.0
                .unchecked_advise_range(memmap2::UncheckedAdvice::DontNeed, inicio, fim - inicio)
        };
        #[cfg(windows)]
        janelas::soltar(&self.0[inicio..fim]);
    }
}

/// Lê um byte de cada página, para o sistema trazê-las todas.
fn tocar(bytes: &[u8]) {
    let soma = bytes
        .iter()
        .step_by(PAGINA)
        .chain(bytes.last())
        .fold(0u8, |soma, b| soma ^ b);
    std::hint::black_box(soma);
}

#[cfg(windows)]
#[allow(unsafe_code, reason = "avisos de uso de memória ao Windows")]
mod janelas {
    use windows_sys::Win32::System::Memory::{
        PrefetchVirtualMemory, VirtualUnlock, WIN32_MEMORY_RANGE_ENTRY,
    };
    use windows_sys::Win32::System::Threading::GetCurrentProcess;

    /// Pede ao Windows a leitura de `bytes` toda de uma vez, sem esperar.
    pub(super) fn pedir(bytes: &[u8]) {
        let trecho = WIN32_MEMORY_RANGE_ENTRY {
            VirtualAddress: bytes.as_ptr().cast_mut().cast(),
            NumberOfBytes: bytes.len(),
        };
        // SAFETY: `trecho` descreve memória mapeada e viva; o pedido não escreve nela.
        unsafe { PrefetchVirtualMemory(GetCurrentProcess(), 1, &trecho, 0) };
    }

    /// Tira `bytes` da memória em uso pelo processo. Destravar páginas que não estão
    /// travadas devolve erro, mas tem esse efeito.
    pub(super) fn soltar(bytes: &[u8]) {
        // SAFETY: a faixa é memória mapeada e viva; os bytes dela não mudam.
        unsafe { VirtualUnlock(bytes.as_ptr().cast_mut().cast(), bytes.len()) };
    }
}

/// Parte de um [`Mapa`]. Quando a última é solta, a memória dela volta para o sistema.
#[derive(Clone, Debug)]
pub struct Fatia {
    mapa: Arc<Mapa>,
    faixa: Range<usize>,
}

impl Fatia {
    /// Avisa o sistema que esta parte pode sair da RAM agora (por exemplo,
    /// porque já está na placa de vídeo). Ela continua valendo: se for lida
    /// de novo, volta do arquivo.
    pub fn soltar(&self) {
        self.mapa.soltar(&self.faixa);
    }
}

impl Deref for Fatia {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        &self.mapa.0[self.faixa.clone()]
    }
}

impl Drop for Fatia {
    fn drop(&mut self) {
        self.mapa.soltar(&self.faixa);
    }
}

/// Bytes de uma matriz: um bloco próprio ou uma parte do arquivo mapeado.
#[derive(Clone, Debug)]
pub enum Dados {
    /// Bloco próprio na memória.
    Proprios(Vec<u8>),
    /// Parte do arquivo mapeado.
    DoArquivo(Fatia),
}

impl From<Vec<u8>> for Dados {
    fn from(bytes: Vec<u8>) -> Self {
        Self::Proprios(bytes)
    }
}

impl Deref for Dados {
    type Target = [u8];

    fn deref(&self) -> &[u8] {
        match self {
            Self::Proprios(bytes) => bytes,
            Self::DoArquivo(fatia) => fatia,
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;

    #[test]
    fn fatia_tem_os_bytes_do_arquivo_e_volta_igual_depois_de_solta() {
        let caminho = std::env::temp_dir().join(format!("zylos-mapa-{}", std::process::id()));
        let bytes: Vec<u8> = (0..5 * PAGINA + 7).map(|i| (i * 31 % 251) as u8).collect();
        std::fs::write(&caminho, &bytes).unwrap();
        let mapa = Mapa::abrir(&File::open(&caminho).unwrap()).unwrap();
        for faixa in [0..bytes.len(), 5..3 * PAGINA + 1, 10..20, 7..7] {
            let fatia = mapa.trazer(faixa.clone()).unwrap();
            let outra = fatia.clone();
            drop(fatia);
            assert_eq!(*outra, bytes[faixa.clone()]);
            drop(outra);
            assert_eq!(*mapa.trazer(faixa.clone()).unwrap(), bytes[faixa]);
        }
        assert!(mapa.trazer(1..bytes.len() + 1).is_none());
        drop(mapa);
        std::fs::remove_file(&caminho).unwrap();
    }
}
